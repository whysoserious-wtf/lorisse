//! The routes, the token and the origin; one sentence at a time, one sound at a time.

use crate::ask::{self, Outcome};
use crate::http::{self, Fault, Reply, Request};
use crate::options::{host_of, origin, Options, Serve};
use crate::apps::{declaration, site};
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

/// Where a request may come from.
pub struct Door {
    /// From `--origin`; empty: the page's own origin, read from `Host`.
    origins: Vec<String>,
    /// The address bound, as a `Host` header names it.
    listening: String,
}

/// What one page, or one app, speaks with: its scripts, its token, its turns.
pub struct Talk {
    /// None: no line, `/say` or `/ask` not found.
    pub script: Option<PathBuf>,
    seconds: u64,
    pub token: String,
    conversations: Mutex<HashSet<String>>,
    busy: AtomicBool,
    /// None: no voice, `/hear` not found.
    pub hear: Option<PathBuf>,
    hear_seconds: u64,
    hearing: AtomicBool,
}

impl Talk {
    pub fn new(script: Option<PathBuf>, seconds: u64, hear: Option<PathBuf>, hear_seconds: u64) -> Talk {
        Talk {
            script,
            seconds,
            token: random::token(),
            conversations: Mutex::new(HashSet::new()),
            busy: AtomicBool::new(false),
            hear,
            hear_seconds,
            hearing: AtomicBool::new(false),
        }
    }
}

struct State {
    talk: Talk,
    door: Door,
    page: String,
}

enum Served {
    One(State),
    Apps(site::Site),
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
    let found = match &options.serve {
        Serve::Apps(folder) => {
            let found = declaration::load(folder, options.seconds, options.hear_seconds)?;
            if let Some(home) = &options.home {
                site::check_home(home, &found)?;
            }
            Some(found)
        }
        Serve::One(_) => None,
    };
    let listener = TcpListener::bind(&options.listen)
        .map_err(|e| format!("lorisse-page: cannot listen on {}: {e}", options.listen))?;
    let address = listener.local_addr().map_err(|e| format!("lorisse-page: {e}"))?;
    let door = Door { origins: options.origins, listening: address.to_string() };
    let served = match (options.serve, found) {
        (Serve::Apps(_), found) => {
            let found = found.unwrap_or_default();
            Served::Apps(site::Site::new(door, &options.title, options.home, found))
        }
        (Serve::One(script), _) => {
            let talk = Talk::new(Some(script), options.seconds, options.hear, options.hear_seconds);
            let page = render(&options.title, &talk.token, talk.hear.is_some());
            Served::One(State { talk, door, page })
        }
    };
    print_line(&format!("listening on http://{address}"));
    let served = Arc::new(served);
    for connection in listener.incoming() {
        let Ok(stream) = connection else { continue };
        let served = Arc::clone(&served);
        thread::spawn(move || serve(stream, &served));
    }
    Ok(())
}

/// Prints one line; a closed output is no reason to stop.
pub fn print_line(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

fn serve(mut stream: TcpStream, served: &Served) {
    let _ = stream.set_write_timeout(Some(WRITE_LIMIT));
    let body_rule = |request: &Request| {
        let sound = match served {
            Served::One(state) => {
                state.talk.hear.is_some() && request.method == "POST" && route_path(request) == "/hear"
            }
            Served::Apps(site) => site.takes_a_sound(request),
        };
        if sound {
            (MAX_SOUND, SOUND_READ_LIMIT)
        } else {
            (MAX_BODY, READ_LIMIT)
        }
    };
    let (what, reply) = match http::read_request(&mut stream, READ_LIMIT, body_rule) {
        Ok(request) => {
            let reply = match served {
                Served::One(state) => route(&request, state),
                Served::Apps(site) => site.route(&request),
            };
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
pub fn printable(path: &str) -> String {
    path.chars().filter(|c| c.is_ascii_graphic()).take(100).collect()
}

pub fn route_path(request: &Request) -> &str {
    request.path.split('?').next().unwrap_or("")
}

fn route(request: &Request, state: &State) -> Reply {
    match (request.method.as_str(), route_path(request)) {
        ("GET", "/") if state.door.served_under_its_name(request) => page(state),
        ("POST", "/new") => new_conversation(request, &state.talk, &state.door),
        ("POST", "/say") => say(request, &state.talk, &state.door),
        ("POST", "/hear") if state.talk.hear.is_some() => hear(request, &state.talk, &state.door),
        _ => not_found(),
    }
}

pub fn not_found() -> Reply {
    Reply::text(404, "Not found.")
}

fn page(state: &State) -> Reply {
    Reply {
        status: 200,
        kind: "text/html; charset=utf-8",
        headers: vec![
            ("Content-Security-Policy", PAGE_POLICY.to_string()),
            ("Referrer-Policy", "no-referrer".to_string()),
        ],
        body: state.page.as_bytes().to_vec(),
    }
}

impl Door {
    /// With `--origin` given, a page is served only under the name of an allowed
    /// origin, or under the address bound, so a page reached by another name never gets a token.
    pub fn served_under_its_name(&self, request: &Request) -> bool {
        if self.origins.is_empty() {
            return true;
        }
        let named = request.header("x-forwarded-host").or(request.header("host")).unwrap_or("");
        let named = named.split(',').next().unwrap_or("").trim();
        if named.is_empty() {
            return false;
        }
        let host = host_of(named).to_ascii_lowercase();
        named.eq_ignore_ascii_case(&self.listening) || self.origins.iter().any(|o| host_of(o) == host)
    }

    /// An origin a request says it comes from: with `--origin`, one of those,
    /// always given; without, the request's own `Host`, when given.
    pub fn allows(&self, given: Option<&str>, request: &Request) -> bool {
        if self.origins.is_empty() {
            match (given, request.header("host")) {
                (None, _) => true,
                (Some(origin), Some(host)) => origin == format!("http://{host}") || origin == format!("https://{host}"),
                (Some(_), None) => false,
            }
        } else {
            given.is_some_and(|given| self.origins.contains(&origin(given)))
        }
    }
}

/// The token of the page it served, and the page's origin.
fn from_the_page(request: &Request, talk: &Talk, door: &Door) -> bool {
    let token = request.header(TOKEN_HEADER).is_some_and(|t| same(t.as_bytes(), talk.token.as_bytes()));
    token && door.allows(request.header("origin"), request)
}

pub fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

const NOT_FROM_THE_PAGE: &str = "Refused: this request does not come from the page.";

pub fn new_conversation(request: &Request, talk: &Talk, door: &Door) -> Reply {
    if !from_the_page(request, talk, door) {
        return Reply::text(403, NOT_FROM_THE_PAGE);
    }
    let id = random::uuid();
    match talk.conversations.lock() {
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

pub fn say(request: &Request, talk: &Talk, door: &Door) -> Reply {
    let Some(script) = &talk.script else {
        return not_found();
    };
    if !from_the_page(request, talk, door) {
        return Reply::text(403, NOT_FROM_THE_PAGE);
    }
    let id = request.header("x-conversation").unwrap_or("");
    let known = talk.conversations.lock().map(|made| made.contains(id)).unwrap_or(false);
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
    if talk.busy.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return Reply::text(409, "Wait: the agent is still answering the last sentence.");
    }
    let _turn = Turn(&talk.busy);
    let word = if first { "new" } else { "continue" };
    match ask::run(script, &[word, id], sentence.as_bytes(), Duration::from_secs(talk.seconds)) {
        Outcome::Answer(answer) => Reply::text(200, answer),
        Outcome::Failed(_) => Reply::text(502, "The agent failed on this sentence."),
        Outcome::NotStarted => Reply::text(502, "The agent could not be started."),
        Outcome::TimedOut => {
            Reply::text(504, format!("The agent took longer than {} seconds and was stopped.", talk.seconds))
        }
    }
}

/// The hearing script's code for a voice that is not the person's.
const ANOTHER_VOICE: i32 = 3;

pub fn hear(request: &Request, talk: &Talk, door: &Door) -> Reply {
    let Some(script) = &talk.hear else {
        return not_found();
    };
    if !from_the_page(request, talk, door) {
        return Reply::text(403, NOT_FROM_THE_PAGE);
    }
    if request.body.is_empty() {
        return Reply::text(400, "An empty sound: nothing was run.");
    }
    if talk.hearing.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return Reply::text(409, "Wait: the last sound is still being heard.");
    }
    let _turn = Turn(&talk.hearing);
    match ask::run(script, &[], &request.body, Duration::from_secs(talk.hear_seconds)) {
        Outcome::Answer(text) => Reply::text(200, text),
        Outcome::Failed(Some(ANOTHER_VOICE)) => Reply::text(422, "Another voice: nothing written."),
        Outcome::Failed(_) => Reply::text(502, "The hearing failed on this sound."),
        Outcome::NotStarted => Reply::text(502, "The hearing could not be started."),
        Outcome::TimedOut => {
            Reply::text(504, format!("The hearing took longer than {} seconds and was stopped.", talk.hear_seconds))
        }
    }
}

/// The title as HTML text.
pub fn escape(text: &str) -> String {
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
