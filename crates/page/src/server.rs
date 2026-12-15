//! The routes, the token and the origin; one sentence at a time, one sound at a time.

use crate::ask::{self, Outcome};
use crate::http::{self, Fault, Reply, Request};
use crate::options::{host_of, origin, Options};
use crate::random;
use std::collections::HashSet;
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// The largest request body taken.
pub const MAX_BODY: usize = 64 * 1024;
/// The time a client has to send its whole request.
const READ_LIMIT: Duration = Duration::from_secs(10);
/// The largest sound taken, and the time to send it.
pub const MAX_SOUND: usize = 4 * 1024 * 1024;
const SOUND_READ_LIMIT: Duration = Duration::from_secs(60);
const WRITE_LIMIT: Duration = Duration::from_secs(30);
const TOKEN_HEADER: &str = "x-page-token";

const PAGE: &str = include_str!("page.html");
const VOICE_STYLE: &str = include_str!("voice.css");
const VOICE_LINE: &str = include_str!("voice_line.html");
const VOICE_BUTTON: &str = include_str!("voice_button.html");
const VOICE_SCRIPT: &str = include_str!("voice.js");
const PAGE_POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; \
     connect-src 'self'; img-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

struct State {
    script: PathBuf,
    seconds: u64,
    token: String,
    page: String,
    conversations: Mutex<HashSet<String>>,
    busy: AtomicBool,
    /// From `--origin`; empty: the page's own origin, read from `Host`.
    origins: Vec<String>,
    /// The address bound, as a `Host` header names it.
    listening: String,
    /// From `--hear`; none: no voice, `/hear` not found.
    hear: Option<PathBuf>,
    hear_seconds: u64,
    hearing: AtomicBool,
}

/// The page, with the voice's parts only when there is a hearing script.
fn render(title: &str, token: &str, voice: bool) -> String {
    let pick = |piece: &'static str| if voice { piece } else { "" };
    PAGE.replace("{{VOICE_STYLE}}", pick(VOICE_STYLE))
        .replace("{{FOOTER_CLASS}}", pick(" class=\"voice\""))
        .replace("{{VOICE_LINE}}", pick(VOICE_LINE))
        .replace("{{VOICE_BUTTON}}", pick(VOICE_BUTTON))
        .replace("{{VOICE_SCRIPT}}", pick(VOICE_SCRIPT))
        .replace("{{TITLE}}", &escape(title))
        .replace("{{TOKEN}}", token)
}

pub fn run(options: Options) -> Result<(), String> {
    let listener = TcpListener::bind(&options.listen)
        .map_err(|e| format!("lorisse-page: cannot listen on {}: {e}", options.listen))?;
    let address = listener.local_addr().map_err(|e| format!("lorisse-page: {e}"))?;
    let token = random::token();
    let page = render(&options.title, &token, options.hear.is_some());
    let state = Arc::new(State {
        script: options.ask,
        seconds: options.seconds,
        token,
        page,
        conversations: Mutex::new(HashSet::new()),
        busy: AtomicBool::new(false),
        origins: options.origins,
        listening: address.to_string(),
        hear: options.hear,
        hear_seconds: options.hear_seconds,
        hearing: AtomicBool::new(false),
    });
    print_line(&format!("listening on http://{address}"));
    for connection in listener.incoming() {
        let Ok(stream) = connection else { continue };
        let state = Arc::clone(&state);
        thread::spawn(move || serve(stream, &state));
    }
    Ok(())
}

/// Prints one line; a closed output is no reason to stop.
fn print_line(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

fn serve(mut stream: TcpStream, state: &State) {
    let _ = stream.set_write_timeout(Some(WRITE_LIMIT));
    let body_rule = |request: &Request| {
        if state.hear.is_some() && request.method == "POST" && route_path(request) == "/hear" {
            (MAX_SOUND, SOUND_READ_LIMIT)
        } else {
            (MAX_BODY, READ_LIMIT)
        }
    };
    let (what, reply) = match http::read_request(&mut stream, READ_LIMIT, body_rule) {
        Ok(request) => {
            let reply = route(&request, state);
            (format!("{} {}", request.method, printable(&request.path)), reply)
        }
        Err(Fault::Malformed) => ("-".to_string(), Reply::text(400, "This request cannot be read.")),
        Err(Fault::TooLarge) => ("-".to_string(), Reply::text(413, "This request is over the size taken.")),
        Err(Fault::Gone) => return,
    };
    print_line(&format!("{what} {}", reply.status));
    let _ = http::write_reply(&mut stream, &reply);
    http::close(stream);
}

/// The path as printed: printable ASCII only, cut short.
fn printable(path: &str) -> String {
    path.chars().filter(|c| c.is_ascii_graphic()).take(100).collect()
}

fn route_path(request: &Request) -> &str {
    request.path.split('?').next().unwrap_or("")
}

fn route(request: &Request, state: &State) -> Reply {
    match (request.method.as_str(), route_path(request)) {
        ("GET", "/") if served_under_its_name(request, state) => page(state),
        ("POST", "/new") => new_conversation(request, state),
        ("POST", "/say") => say(request, state),
        ("POST", "/hear") if state.hear.is_some() => hear(request, state),
        _ => Reply::text(404, "Not found."),
    }
}

fn page(state: &State) -> Reply {
    Reply {
        status: 200,
        kind: "text/html; charset=utf-8",
        headers: vec![
            ("Content-Security-Policy", PAGE_POLICY.to_string()),
            ("Referrer-Policy", "no-referrer".to_string()),
        ],
        body: state.page.clone().into_bytes(),
    }
}

/// With `--origin` given, the page is served only under the name of an allowed
/// origin, or under the address bound, so a page reached by another name never gets the token.
fn served_under_its_name(request: &Request, state: &State) -> bool {
    if state.origins.is_empty() {
        return true;
    }
    let named = request.header("x-forwarded-host").or(request.header("host")).unwrap_or("");
    let named = named.split(',').next().unwrap_or("").trim();
    if named.is_empty() {
        return false;
    }
    let host = host_of(named).to_ascii_lowercase();
    named.eq_ignore_ascii_case(&state.listening) || state.origins.iter().any(|o| host_of(o) == host)
}

/// The token of the page it served, and the page's origin: with `--origin`,
/// one of those, always sent; without, the request's own `Host`, when sent.
fn from_the_page(request: &Request, state: &State) -> bool {
    let token = request.header(TOKEN_HEADER).is_some_and(|t| same(t.as_bytes(), state.token.as_bytes()));
    let allowed = if state.origins.is_empty() {
        match (request.header("origin"), request.header("host")) {
            (None, _) => true,
            (Some(origin), Some(host)) => origin == format!("http://{host}") || origin == format!("https://{host}"),
            (Some(_), None) => false,
        }
    } else {
        request.header("origin").is_some_and(|given| state.origins.contains(&origin(given)))
    };
    token && allowed
}

fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

const NOT_FROM_THE_PAGE: &str = "Refused: this request does not come from the page.";

fn new_conversation(request: &Request, state: &State) -> Reply {
    if !from_the_page(request, state) {
        return Reply::text(403, NOT_FROM_THE_PAGE);
    }
    let id = random::uuid();
    match state.conversations.lock() {
        Ok(mut made) => {
            made.insert(id.clone());
            Reply::text(200, id)
        }
        Err(_) => Reply::text(502, "The program cannot make a conversation now."),
    }
}

/// Frees a turn (the sentence's, or the sound's) when it ends, whatever happened.
struct Turn<'a>(&'a AtomicBool);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn say(request: &Request, state: &State) -> Reply {
    if !from_the_page(request, state) {
        return Reply::text(403, NOT_FROM_THE_PAGE);
    }
    let id = request.header("x-conversation").unwrap_or("");
    let known = state.conversations.lock().map(|made| made.contains(id)).unwrap_or(false);
    if !known {
        return Reply::text(403, "Refused: this conversation was not made by this program.");
    }
    let first = match request.header("x-first") {
        Some("yes") => true,
        Some("no") => false,
        _ => return Reply::text(400, "Refused: whether the sentence opens the conversation is not said."),
    };
    let Ok(sentence) = std::str::from_utf8(&request.body) else {
        return Reply::text(400, "Refused: the sentence is not UTF-8 text.");
    };
    if sentence.trim().is_empty() {
        return Reply::text(400, "An empty sentence: nothing was run.");
    }
    if state.busy.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return Reply::text(409, "Wait: the agent is still answering the last sentence.");
    }
    let _turn = Turn(&state.busy);
    let word = if first { "new" } else { "continue" };
    match ask::run(&state.script, &[word, id], sentence.as_bytes(), Duration::from_secs(state.seconds)) {
        Outcome::Answer(answer) => Reply::text(200, answer),
        Outcome::Failed(_) => Reply::text(502, "The agent failed on this sentence."),
        Outcome::NotStarted => Reply::text(502, "The agent could not be started."),
        Outcome::TimedOut => {
            Reply::text(504, format!("The agent took longer than {} seconds and was stopped.", state.seconds))
        }
    }
}

/// The hearing script's code for a voice that is not the person's.
const ANOTHER_VOICE: i32 = 3;

fn hear(request: &Request, state: &State) -> Reply {
    let Some(script) = &state.hear else {
        return Reply::text(404, "Not found.");
    };
    if !from_the_page(request, state) {
        return Reply::text(403, NOT_FROM_THE_PAGE);
    }
    if request.body.is_empty() {
        return Reply::text(400, "An empty sound: nothing was run.");
    }
    if state.hearing.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return Reply::text(409, "Wait: the last sound is still being heard.");
    }
    let _turn = Turn(&state.hearing);
    match ask::run(script, &[], &request.body, Duration::from_secs(state.hear_seconds)) {
        Outcome::Answer(text) => Reply::text(200, text),
        Outcome::Failed(Some(ANOTHER_VOICE)) => Reply::text(422, "Another voice: nothing written."),
        Outcome::Failed(_) => Reply::text(502, "The hearing failed on this sound."),
        Outcome::NotStarted => Reply::text(502, "The hearing could not be started."),
        Outcome::TimedOut => {
            Reply::text(504, format!("The hearing took longer than {} seconds and was stopped.", state.hear_seconds))
        }
    }
}

/// The title as HTML text.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_is_put_in_the_page_as_text() {
        assert_eq!(escape("<b>Cave & \"vin\"</b>'"), "&lt;b&gt;Cave &amp; &quot;vin&quot;&lt;/b&gt;&#39;");
    }

    #[test]
    fn tokens_are_compared_whole() {
        assert!(same(b"abcd", b"abcd"));
        assert!(!same(b"abcd", b"abce"));
        assert!(!same(b"abc", b"abcd"));
        assert!(!same(b"", b"a"));
    }

    #[test]
    fn a_printed_path_holds_nothing_but_printable_ascii() {
        assert_eq!(printable("/a\u{7}b\u{e9}c"), "/abc");
        assert_eq!(printable(&"/x".repeat(200)).len(), 100);
    }

    #[test]
    fn the_page_has_its_places_to_fill_and_fills_them_all() {
        for place in ["{{TITLE}}", "{{TOKEN}}", "{{VOICE_STYLE}}", "{{FOOTER_CLASS}}", "{{VOICE_LINE}}", "{{VOICE_BUTTON}}", "{{VOICE_SCRIPT}}"] {
            assert!(PAGE.contains(place), "{place}");
        }
        for voice in [false, true] {
            assert!(!render("t", "abc", voice).contains("{{"));
        }
    }
}
