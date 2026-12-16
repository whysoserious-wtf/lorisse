//! The two routes, one sound heard at a time, one printed line a request and nothing of what was said;
//! for a sound heard, a second line of its numbers.

use crate::engine::Engine;
use crate::http::{self, Fault, Reply, Request};
use crate::options::TEACH_SECONDS;
use crate::voices;
use crate::wav::{self, Refusal, RATE};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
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
    /// Set only at the start: the next sound long enough is learned under this name.
    pub learn: Option<Learn>,
}

#[derive(Debug, Clone)]
pub struct Learn {
    pub name: String,
    /// The voices' file the print is added to.
    pub file: PathBuf,
}

struct State {
    engine: Mutex<Box<dyn Engine>>,
    /// Taken when the voice is learned: no request sets it.
    learn: Mutex<Option<Learn>>,
    settings: Settings,
    log: Log,
}

/// Binds the address given and no other.
pub fn bind(listen: &str) -> Result<TcpListener, String> {
    TcpListener::bind(listen).map_err(|e| format!("lorisse-voice: cannot listen on {listen}: {e}"))
}

/// Serves until the program stops: one thread a connection, one sound heard at a time.
pub fn run(listener: TcpListener, engine: Box<dyn Engine>, settings: Settings, log: Log) {
    let learn = Mutex::new(settings.learn.clone());
    let state = Arc::new(State { engine: Mutex::new(engine), learn, settings, log });
    for connection in listener.incoming() {
        let Ok(stream) = connection else { continue };
        let state = Arc::clone(&state);
        thread::spawn(move || serve(stream, &state));
    }
}

fn serve(mut stream: TcpStream, state: &State) {
    let _ = stream.set_write_timeout(Some(WRITE_LIMIT));
    let started = Instant::now();
    let (what, reply, numbers) = match http::read_request(&mut stream, MAX_BODY, READ_LIMIT) {
        Ok(request) => {
            let (reply, numbers) = route(&request, state);
            (format!("{} {}", request.method, printable(&request.path)), reply, numbers)
        }
        Err(Fault::Malformed) => ("- -".to_string(), Reply::text(400, "This request cannot be read."), None),
        Err(Fault::TooLarge) => {
            ("- -".to_string(), Reply::text(413, "This request is over the size taken: 4 MiB."), None)
        }
        Err(Fault::Gone) => return,
    };
    (state.log)(&format!("{what} {} {} ms", reply.status, started.elapsed().as_millis()));
    if let Some(numbers) = numbers {
        (state.log)(&numbers.line());
    }
    let _ = http::write_reply(&mut stream, &reply);
    http::close(stream);
}

/// The path as printed: printable ASCII only, cut short.
fn printable(path: &str) -> String {
    path.chars().filter(|c| c.is_ascii_graphic()).take(100).collect()
}

fn route(request: &Request, state: &State) -> (Reply, Option<Numbers>) {
    let path = request.path.split('?').next().unwrap_or("");
    match (request.method.as_str(), path) {
        ("POST", "/hear") => hear(&request.body, state),
        ("GET", "/ready") => (Reply::text(200, "ready"), None),
        _ => (Reply::text(404, "Not found."), None),
    }
}

/// What one sound was and how it went: numbers and plain words, never a text, a name or a sample.
pub struct Numbers {
    pub seconds: f32,
    /// The largest sample, and the root of the mean square, as a part of full scale.
    pub peak: f32,
    pub mean: f32,
    /// The closest voice's score; none when none is taught or no print could be drawn.
    pub score: Option<f32>,
    pub outcome: &'static str,
    pub voice_ms: u128,
    pub speech_ms: u128,
    pub chars: usize,
}

impl Numbers {
    pub fn of(sound: &[f32]) -> Numbers {
        let peak = sound.iter().fold(0f32, |m, s| m.max(s.abs()));
        let square: f64 = sound.iter().map(|s| f64::from(*s) * f64::from(*s)).sum();
        let mean = if sound.is_empty() { 0.0 } else { (square / sound.len() as f64).sqrt() as f32 };
        let seconds = sound.len() as f32 / RATE as f32;
        Numbers { seconds, peak, mean, score: None, outcome: "silence", voice_ms: 0, speech_ms: 0, chars: 0 }
    }

    pub fn line(&self) -> String {
        let score = self.score.map_or_else(|| "-".to_string(), |s| format!("{s:.2}"));
        format!(
            "sound {:.1} s, peak {:.2}, mean {:.2}, score {score}, {}, voice {} ms, speech {} ms, {} chars",
            self.seconds, self.peak, self.mean, self.outcome, self.voice_ms, self.speech_ms, self.chars
        )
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

fn hear(body: &[u8], state: &State) -> (Reply, Option<Numbers>) {
    let sound = match wav::read(body, state.settings.seconds) {
        Ok(sound) => sound,
        Err(Refusal::Format(line)) => return (Reply::text(400, line), None),
        Err(Refusal::TooLong) => {
            let line = format!("Refused: this sound is longer than {} seconds.", state.settings.seconds);
            return (Reply::text(413, line), None);
        }
    };
    let mut engine = match state.engine.try_lock() {
        Ok(engine) => engine,
        Err(TryLockError::WouldBlock) => return (Reply::text(409, "Wait: another sound is being heard."), None),
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
    };
    let mut numbers = Numbers::of(&sound);
    let mut learn = state.learn.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(wanted) = learn.as_ref() {
        let (reply, learned) = learn_from(&sound, wanted, &mut **engine, &mut numbers);
        if learned {
            *learn = None;
        }
        return (reply, Some(numbers));
    }
    drop(learn);
    if wav::is_silent(&sound) {
        return (with_voice(Reply::text(200, ""), UNKNOWN, 0.0), Some(numbers));
    }
    let started = Instant::now();
    let found = engine.whose(&sound);
    numbers.voice_ms = started.elapsed().as_millis();
    let (best, score) = match found {
        Ok(Some((name, score))) => (Some(name), score),
        Ok(None) | Err(_) => (None, 0.0),
    };
    numbers.score = best.as_ref().map(|_| score);
    let known = best.filter(|_| score >= state.settings.same);
    let voice = known.clone().unwrap_or_else(|| UNKNOWN.to_string());
    let only = &state.settings.only;
    if only.is_empty() {
        numbers.outcome = "open";
    } else if known.as_ref().is_some_and(|name| only.contains(name)) {
        numbers.outcome = "accepted";
    } else {
        numbers.outcome = "refused";
        let reply = Reply::text(403, "Refused: this voice is another's; no text is given.");
        return (with_voice(reply, &voice, score), Some(numbers));
    }
    let started = Instant::now();
    let said = engine.said(&sound);
    numbers.speech_ms = started.elapsed().as_millis();
    let reply = match said {
        Ok(text) if text.trim().is_empty() => with_voice(Reply::text(200, ""), UNKNOWN, 0.0),
        Ok(text) => {
            numbers.chars = text.trim().chars().count();
            with_voice(Reply::text(200, text.trim().to_string()), &voice, score)
        }
        Err(_) => Reply::text(500, "The speech model failed on this sound."),
    };
    (reply, Some(numbers))
}

/// The sound learned as one more print of the voice wanted: true when it was kept.
fn learn_from(sound: &[f32], wanted: &Learn, engine: &mut dyn Engine, numbers: &mut Numbers) -> (Reply, bool) {
    numbers.outcome = "not-learned";
    let still = "the next sound is still the one to learn.";
    if sound.len() < TEACH_SECONDS * RATE as usize || wav::is_silent(sound) {
        let line = format!("Not learned: a voice is learned from {TEACH_SECONDS} seconds of speech at least; {still}");
        return (Reply::text(422, line), false);
    }
    let started = Instant::now();
    let print = engine.print(sound);
    numbers.voice_ms = started.elapsed().as_millis();
    let Ok(print) = print else {
        return (Reply::text(422, format!("Not learned: no voice print could be drawn from this sound; {still}")), false);
    };
    let mut taught = voices::load(&wanted.file);
    taught.push((wanted.name.clone(), print.clone()));
    if voices::save(&wanted.file, &taught).is_err() {
        return (Reply::text(500, format!("Not learned: the voices' file cannot be written; {still}")), false);
    }
    engine.learn(&wanted.name, print);
    numbers.outcome = "learned";
    let mut reply = Reply::text(200, "Voice learned; the next sound is heard as usual.");
    reply.headers.push(("X-Voice", "learned".to_string()));
    (reply, true)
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

    #[test]
    fn the_numbers_of_a_sound_are_its_length_and_loudness() {
        let mut numbers = Numbers::of(&[0.5, -0.5].repeat(8_000));
        assert_eq!((numbers.seconds, numbers.peak, numbers.mean), (1.0, 0.5, 0.5));
        assert_eq!(numbers.line(), "sound 1.0 s, peak 0.50, mean 0.50, score -, silence, voice 0 ms, speech 0 ms, 0 chars");
        numbers.score = Some(0.734);
        assert!(numbers.line().contains("score 0.73,"));
        assert_eq!(Numbers::of(&[]).line(), "sound 0.0 s, peak 0.00, mean 0.00, score -, silence, voice 0 ms, speech 0 ms, 0 chars");
    }
}
