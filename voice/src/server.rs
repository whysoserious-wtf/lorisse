//! The two routes, one sound heard at a time, one printed line a request and nothing of what was said.

use crate::engine::Engine;
use crate::http::{self, Fault, Reply, Request};
use crate::wav::{self, Refusal};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, TryLockError};
use std::thread;
use std::time::{Duration, Instant};

/// The largest sound taken.
pub const MAX_BODY: usize = 4 * 1024 * 1024;
/// The time a client has to send its whole request.
const READ_LIMIT: Duration = Duration::from_secs(30);
const WRITE_LIMIT: Duration = Duration::from_secs(30);

/// Where the lines of the requests go: the standard output, or a test's list.
pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

#[derive(Debug, Clone)]
pub struct Settings {
    /// The names whose voice gets its text; empty: any voice.
    pub only: Vec<String>,
    pub seconds: u64,
    /// The score at or above which a voice is the one known.
    pub same: f32,
}

struct State {
    engine: Mutex<Box<dyn Engine>>,
    settings: Settings,
    log: Log,
}

/// Binds the address given and no other.
pub fn bind(listen: &str) -> Result<TcpListener, String> {
    TcpListener::bind(listen).map_err(|e| format!("lorisse-voice: cannot listen on {listen}: {e}"))
}

/// Serves until the program stops: one thread a connection, one sound heard at a time.
pub fn run(listener: TcpListener, engine: Box<dyn Engine>, settings: Settings, log: Log) {
    let state = Arc::new(State { engine: Mutex::new(engine), settings, log });
    for connection in listener.incoming() {
        let Ok(stream) = connection else { continue };
        let state = Arc::clone(&state);
        thread::spawn(move || serve(stream, &state));
    }
}

fn serve(mut stream: TcpStream, state: &State) {
    let _ = stream.set_write_timeout(Some(WRITE_LIMIT));
    let started = Instant::now();
    let (what, reply) = match http::read_request(&mut stream, MAX_BODY, READ_LIMIT) {
        Ok(request) => {
            let reply = route(&request, state);
            (format!("{} {}", request.method, printable(&request.path)), reply)
        }
        Err(Fault::Malformed) => ("- -".to_string(), Reply::text(400, "This request cannot be read.")),
        Err(Fault::TooLarge) => ("- -".to_string(), Reply::text(413, "This request is over the size taken: 4 MiB.")),
        Err(Fault::Gone) => return,
    };
    (state.log)(&format!("{what} {} {} ms", reply.status, started.elapsed().as_millis()));
    let _ = http::write_reply(&mut stream, &reply);
    http::close(stream);
}

/// The path as printed: printable ASCII only, cut short.
fn printable(path: &str) -> String {
    path.chars().filter(|c| c.is_ascii_graphic()).take(100).collect()
}

fn route(request: &Request, state: &State) -> Reply {
    let path = request.path.split('?').next().unwrap_or("");
    match (request.method.as_str(), path) {
        ("POST", "/hear") => hear(&request.body, state),
        ("GET", "/ready") => Reply::text(200, "ready"),
        _ => Reply::text(404, "Not found."),
    }
}

/// A header value: printable ASCII kept, every other byte written `%XX`.
fn header_safe(name: &str) -> String {
    name.bytes()
        .map(|b| if b.is_ascii_graphic() && b != b'%' { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

fn with_voice(mut reply: Reply, voice: &str, score: f32) -> Reply {
    reply.headers.push(("X-Voice", header_safe(voice)));
    reply.headers.push(("X-Voice-Score", format!("{score:.2}")));
    reply
}

const UNKNOWN: &str = "unknown";

fn hear(body: &[u8], state: &State) -> Reply {
    let sound = match wav::read(body, state.settings.seconds) {
        Ok(sound) => sound,
        Err(Refusal::Format(line)) => return Reply::text(400, line),
        Err(Refusal::TooLong) => {
            return Reply::text(413, format!("Refused: this sound is longer than {} seconds.", state.settings.seconds));
        }
    };
    let mut engine = match state.engine.try_lock() {
        Ok(engine) => engine,
        Err(TryLockError::WouldBlock) => return Reply::text(409, "Wait: another sound is being heard."),
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
    };
    if wav::is_silent(&sound) {
        return with_voice(Reply::text(200, ""), UNKNOWN, 0.0);
    }
    let (best, score) = match engine.whose(&sound) {
        Ok(Some((name, score))) => (Some(name), score),
        Ok(None) | Err(_) => (None, 0.0),
    };
    let known = best.filter(|_| score >= state.settings.same);
    let voice = known.clone().unwrap_or_else(|| UNKNOWN.to_string());
    let only = &state.settings.only;
    if !only.is_empty() && !known.as_ref().is_some_and(|name| only.contains(name)) {
        return with_voice(Reply::text(403, "Refused: this voice is another's; no text is given."), &voice, score);
    }
    match engine.said(&sound) {
        Ok(text) if text.trim().is_empty() => with_voice(Reply::text(200, ""), UNKNOWN, 0.0),
        Ok(text) => with_voice(Reply::text(200, text.trim().to_string()), &voice, score),
        Err(_) => Reply::text(500, "The speech model failed on this sound."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_printed_path_holds_nothing_but_printable_ascii() {
        assert_eq!(printable("/a\u{7}b\u{e9}c"), "/abc");
        assert_eq!(printable(&"/x".repeat(200)).len(), 100);
    }

    #[test]
    fn a_name_is_made_safe_for_a_header() {
        assert_eq!(header_safe("anna"), "anna");
        assert_eq!(header_safe("Cécile"), "C%C3%A9cile");
        assert_eq!(header_safe("a\r\nb%"), "a%0D%0Ab%25");
    }
}
