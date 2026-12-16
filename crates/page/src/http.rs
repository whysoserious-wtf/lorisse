//! Just enough HTTP/1.1 for three routes: read one request, write one answer, close.

use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::time::{Duration, Instant};

/// The request line and the headers together, at most.
pub const MAX_HEAD: usize = 16 * 1024;

#[derive(Debug)]
pub struct Request {
    pub method: String,
    pub path: String,
    headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    /// The first header of that name, capitals ignored.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
}

#[derive(Debug, PartialEq)]
pub enum Fault {
    /// Not a request this program reads: 400.
    Malformed,
    /// Over the size taken: 413.
    TooLarge,
    /// Closed, or too slow: nothing to answer.
    Gone,
}

/// Reads one request: its head within `limit`; then `body_rule`, given the head,
/// says the largest body taken and the time the whole request has, from its start.
pub fn read_request(
    stream: &mut TcpStream,
    limit: Duration,
    body_rule: impl Fn(&Request) -> (usize, Duration),
) -> Result<Request, Fault> {
    let start = Instant::now();
    let mut deadline = start + limit;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let head_end = loop {
        if let Some(at) = find(&buf, b"\r\n\r\n") {
            break at;
        }
        if buf.len() > MAX_HEAD {
            return Err(Fault::TooLarge);
        }
        let n = read_some(stream, &mut chunk, deadline)?;
        if n == 0 {
            return Err(if buf.is_empty() { Fault::Gone } else { Fault::Malformed });
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    if head_end > MAX_HEAD {
        return Err(Fault::TooLarge);
    }
    let mut request = parse_head(&buf[..head_end])?;
    let length = body_length(&request)?;
    let (max_body, whole) = body_rule(&request);
    if length > max_body {
        return Err(Fault::TooLarge);
    }
    deadline = start + whole;
    let mut body = buf[head_end + 4..].to_vec();
    while body.len() < length {
        let n = read_some(stream, &mut chunk, deadline)?;
        if n == 0 {
            return Err(Fault::Malformed);
        }
        body.extend_from_slice(&chunk[..n]);
    }
    if body.len() != length {
        return Err(Fault::Malformed);
    }
    request.body = body;
    Ok(request)
}

fn read_some(stream: &mut TcpStream, chunk: &mut [u8], deadline: Instant) -> Result<usize, Fault> {
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(Fault::Gone);
        }
        stream.set_read_timeout(Some(left)).map_err(|_| Fault::Gone)?;
        match stream.read(chunk) {
            Ok(n) => return Ok(n),
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return Err(Fault::Gone),
        }
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// The request line and the headers, without the blank line that ends them.
pub fn parse_head(head: &[u8]) -> Result<Request, Fault> {
    let text = std::str::from_utf8(head).map_err(|_| Fault::Malformed)?;
    let mut lines = text.split("\r\n");
    let first = lines.next().unwrap_or("");
    let mut parts = first.split(' ');
    let (method, path, version) = match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(m), Some(p), Some(v), None) => (m, p, v),
        _ => return Err(Fault::Malformed),
    };
    let method_ok = !method.is_empty() && method.bytes().all(|b| b.is_ascii_uppercase());
    let path_ok = path.starts_with('/') && path.bytes().all(|b| b > 0x20 && b != 0x7f);
    if !method_ok || !path_ok || !(version == "HTTP/1.1" || version == "HTTP/1.0") {
        return Err(Fault::Malformed);
    }
    let mut headers = Vec::new();
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(Fault::Malformed)?;
        if name.is_empty() || !name.bytes().all(is_token_byte) {
            return Err(Fault::Malformed);
        }
        if value.bytes().any(|b| b < 0x20 && b != b'\t') {
            return Err(Fault::Malformed);
        }
        headers.push((name.to_string(), value.trim_matches([' ', '\t']).to_string()));
    }
    Ok(Request { method: method.to_string(), path: path.to_string(), headers, body: Vec::new() })
}

fn is_token_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
}

fn body_length(request: &Request) -> Result<usize, Fault> {
    if request.header("transfer-encoding").is_some() {
        return Err(Fault::Malformed);
    }
    let mut found: Option<usize> = None;
    for (name, value) in &request.headers {
        if !name.eq_ignore_ascii_case("content-length") {
            continue;
        }
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Fault::Malformed);
        }
        let n: usize = value.parse().map_err(|_| Fault::TooLarge)?;
        if found.is_some_and(|f| f != n) {
            return Err(Fault::Malformed);
        }
        found = Some(n);
    }
    Ok(found.unwrap_or(0))
}

/// One answer: its code, its type, a few headers of its own, its body.
pub struct Reply {
    pub status: u16,
    pub kind: &'static str,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn text(status: u16, body: impl Into<String>) -> Reply {
        Reply { status, kind: "text/plain; charset=utf-8", headers: Vec::new(), body: body.into().into_bytes() }
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        302 => "Found",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        413 => "Content Too Large",
        422 => "Unprocessable Content",
        502 => "Bad Gateway",
        504 => "Gateway Timeout",
        _ => "Unknown",
    }
}

pub fn write_reply(out: &mut impl Write, reply: &Reply) -> std::io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\
         Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n",
        reply.status,
        reason(reply.status),
        reply.kind,
        reply.body.len()
    );
    for (name, value) in &reply.headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    out.write_all(head.as_bytes())?;
    out.write_all(&reply.body)?;
    out.flush()
}

/// Ends the connection after the answer, taking what the client still sends
/// for a moment, so a refused body does not reset the answer before it is read.
pub fn close(mut stream: TcpStream) {
    let _ = stream.shutdown(Shutdown::Write);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let until = Instant::now() + Duration::from_secs(3);
    let mut sink = [0u8; 16 * 1024];
    let mut taken = 0usize;
    while taken < 8 << 20 && Instant::now() < until {
        match stream.read(&mut sink) {
            Ok(0) | Err(_) => break,
            Ok(n) => taken += n,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_request_is_read() {
        let head = b"POST /say HTTP/1.1\r\nHost: 127.0.0.1:8787\r\nX-Page-Token:  abc \r\nContent-Length: 5";
        let request = parse_head(head).unwrap();
        assert_eq!(request.method, "POST");
        assert_eq!(request.path, "/say");
        assert_eq!(request.header("x-page-token"), Some("abc"));
        assert_eq!(request.header("HOST"), Some("127.0.0.1:8787"));
        assert_eq!(body_length(&request), Ok(5));
    }

    #[test]
    fn a_malformed_head_is_refused_without_a_panic() {
        let bad: &[&[u8]] = &[
            b"",
            b"GET",
            b"GET /",
            b"GET / HTTP/2",
            b"get / HTTP/1.1",
            b"GET nopath HTTP/1.1",
            b"GET / HTTP/1.1 extra",
            b"GET /a\x01b HTTP/1.1",
            b"GET / HTTP/1.1\r\nno colon here",
            b"GET / HTTP/1.1\r\n: empty name",
            b"GET / HTTP/1.1\r\nbad name: x",
            b"GET / HTTP/1.1\r\n folded: x",
            b"GET / HTTP/1.1\r\nHost: \xff\xfe",
        ];
        for head in bad {
            assert_eq!(parse_head(head).unwrap_err(), Fault::Malformed, "{:?}", String::from_utf8_lossy(head));
        }
    }

    #[test]
    fn a_body_length_is_read_with_care() {
        let length = |head: &[u8]| body_length(&parse_head(head).unwrap());
        assert_eq!(length(b"POST / HTTP/1.1"), Ok(0));
        assert_eq!(length(b"POST / HTTP/1.1\r\nContent-Length: -1"), Err(Fault::Malformed));
        assert_eq!(length(b"POST / HTTP/1.1\r\nContent-Length: 1, 2"), Err(Fault::Malformed));
        assert_eq!(length(b"POST / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2"), Err(Fault::Malformed));
        assert_eq!(length(b"POST / HTTP/1.1\r\nContent-Length: 99999999999999999999999"), Err(Fault::TooLarge));
        assert_eq!(length(b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked"), Err(Fault::Malformed));
    }

    #[test]
    fn an_answer_closes_its_connection() {
        let mut out = Vec::new();
        write_reply(&mut out, &Reply::text(404, "Not found.")).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(text.contains("\r\nConnection: close\r\n"));
        assert!(text.contains("\r\nContent-Length: 10\r\n"));
        assert!(text.ends_with("\r\n\r\nNot found."));
    }
}
