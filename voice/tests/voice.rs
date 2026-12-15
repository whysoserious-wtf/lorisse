//! The service as a hearing script meets it: started on a free port with the fake engine,
//! spoken to in HTTP. The fake reads the sound's first sample to choose a voice and a text.

use lorisse_voice::fake::Fake;
use lorisse_voice::options;
use lorisse_voice::server::{self, Log, Settings};
use std::io::{Cursor, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const PROGRAM: &str = env!("CARGO_BIN_EXE_lorisse-voice");

const ANNA: f32 = 0.1;
const BOB: f32 = 0.2;
const STRANGER: f32 = 0.3;
const NOTHING_SAID: f32 = 0.4;
const SLOW: f32 = 0.5;

struct Running {
    address: SocketAddr,
    printed: Arc<Mutex<Vec<String>>>,
    asked: Arc<AtomicUsize>,
}

fn settings(only: &[&str], seconds: u64) -> Settings {
    Settings { only: only.iter().map(|s| s.to_string()).collect(), seconds, same: 0.5 }
}

fn start_with(fake: Fake, settings: Settings) -> Running {
    let listener = server::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let printed = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&printed);
    let log: Log = Arc::new(move |line: &str| keep.lock().unwrap().push(line.to_string()));
    let asked = Arc::clone(&fake.asked);
    std::thread::spawn(move || server::run(listener, Box::new(fake), settings, log));
    Running { address, printed, asked }
}

fn start(only: &[&str]) -> Running {
    start_with(Fake::new(), settings(only, 60))
}

/// A WAV of `seconds`: the marker first, then a tone loud enough to be speech, or silence.
fn wav_of(marker: f32, seconds: f32, rate: u32, channels: u16) -> Vec<u8> {
    let spec = hound::WavSpec { channels, sample_rate: rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut out = Cursor::new(Vec::new());
    let mut w = hound::WavWriter::new(&mut out, spec).unwrap();
    let n = (seconds * rate as f32) as usize * channels as usize;
    for i in 0..n {
        let s = if i == 0 { marker } else if marker == 0.0 { 0.0 } else { 0.25 * ((i as f32) * 0.07).sin() };
        w.write_sample((s * 32768.0) as i16).unwrap();
    }
    w.finalize().unwrap();
    out.into_inner()
}

fn speech(marker: f32) -> Vec<u8> {
    wav_of(marker, 0.5, 16_000, 1)
}

struct Answer {
    status: u16,
    head: String,
    body: Vec<u8>,
}

impl Answer {
    fn text(&self) -> String {
        String::from_utf8(self.body.clone()).unwrap()
    }

    fn header(&self, name: &str) -> Option<String> {
        self.head.split("\r\n").skip(1).find_map(|line| {
            let (n, v) = line.split_once(':')?;
            n.eq_ignore_ascii_case(name).then(|| v.trim().to_string())
        })
    }
}

fn exchange(address: SocketAddr, raw: &[u8]) -> Answer {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let _ = stream.write_all(raw);
    let mut all = Vec::new();
    let _ = stream.read_to_end(&mut all);
    let split = all.windows(4).position(|w| w == b"\r\n\r\n").expect("an answer with a head");
    let head = String::from_utf8(all[..split].to_vec()).unwrap();
    let status = head[9..12].parse().unwrap();
    Answer { status, head, body: all[split + 4..].to_vec() }
}

impl Running {
    fn send(&self, method: &str, path: &str, body: &[u8]) -> Answer {
        let mut raw = format!("{method} {path} HTTP/1.1\r\nHost: {}\r\nContent-Length: {}\r\n\r\n", self.address, body.len())
            .into_bytes();
        raw.extend_from_slice(body);
        exchange(self.address, &raw)
    }

    fn hear(&self, body: &[u8]) -> Answer {
        self.send("POST", "/hear", body)
    }

    fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }

    fn printed(&self) -> Vec<String> {
        self.printed.lock().unwrap().clone()
    }
}

fn one_line(text: &str) {
    assert!(!text.is_empty() && !text.contains('\n'), "not one line: {text:?}");
}

// C-4.1

#[test]
fn a_sound_is_answered_with_its_text_as_plain_text_only() {
    let voice = start(&[]);
    let answer = voice.hear(&speech(ANNA));
    assert_eq!(answer.status, 200);
    assert_eq!(answer.header("content-type").as_deref(), Some("text/plain; charset=utf-8"));
    assert_eq!(answer.text(), "heard 8000 samples from anna");
}

// C-4.2

#[test]
fn the_voice_is_named_with_its_score_or_said_unknown() {
    let voice = start(&[]);
    let anna = voice.hear(&speech(ANNA));
    assert_eq!(anna.header("x-voice").as_deref(), Some("anna"));
    assert_eq!(anna.header("x-voice-score").as_deref(), Some("0.90"));
    let bob = voice.hear(&speech(BOB));
    assert_eq!(bob.header("x-voice").as_deref(), Some("bob"));
    assert_eq!(bob.header("x-voice-score").as_deref(), Some("0.80"));
    let stranger = voice.hear(&speech(STRANGER));
    assert_eq!(stranger.header("x-voice").as_deref(), Some("unknown"));
    assert_eq!(stranger.header("x-voice-score").as_deref(), Some("0.20"));
}

// C-4.3

#[test]
fn a_second_sound_while_one_is_heard_is_refused_in_one_line() {
    let (started_tx, started_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel();
    let mut fake = Fake::new();
    fake.started = Some(started_tx);
    fake.go = Some(go_rx);
    let voice = Arc::new(start_with(fake, settings(&[], 60)));
    let first = {
        let voice = Arc::clone(&voice);
        std::thread::spawn(move || voice.hear(&speech(SLOW)))
    };
    started_rx.recv_timeout(Duration::from_secs(20)).expect("the slow sound never started");
    let asked = voice.asked();
    let second = voice.hear(&speech(ANNA));
    assert_eq!(second.status, 409);
    one_line(&second.text());
    assert!(second.text().contains("Wait"));
    assert_eq!(voice.asked(), asked, "the second sound was heard");
    go_tx.send(()).unwrap();
    assert_eq!(first.join().unwrap().status, 200);
    assert_eq!(voice.hear(&speech(ANNA)).status, 200);
}

// C-4.4

#[test]
fn a_sound_in_another_format_is_refused_and_not_heard() {
    let voice = start(&[]);
    let mut cut = speech(ANNA);
    cut.truncate(cut.len() - 100);
    let damaged = {
        let mut d = speech(ANNA);
        d[0] = b'X';
        d
    };
    for (what, body) in [
        ("8 kHz", wav_of(ANNA, 0.5, 8_000, 1)),
        ("44.1 kHz", wav_of(ANNA, 0.5, 44_100, 1)),
        ("two channels", wav_of(ANNA, 0.5, 16_000, 2)),
        ("cut", cut),
        ("not a RIFF", damaged),
        ("text", b"hello, I am not a sound".to_vec()),
        ("empty", Vec::new()),
    ] {
        let answer = voice.hear(&body);
        assert_eq!(answer.status, 400, "{what}");
        one_line(&answer.text());
        assert_eq!(answer.header("x-voice"), None, "{what}");
    }
    assert_eq!(voice.asked(), 0);
}

#[test]
fn a_sound_longer_than_the_time_set_is_refused_and_not_heard() {
    let voice = start_with(Fake::new(), settings(&[], 2));
    let long = voice.hear(&wav_of(ANNA, 3.0, 16_000, 1));
    assert_eq!(long.status, 413);
    one_line(&long.text());
    assert!(long.text().contains("2 seconds"));
    assert_eq!(voice.asked(), 0);
    assert_eq!(voice.hear(&wav_of(ANNA, 2.0, 16_000, 1)).status, 200);
}

#[test]
fn a_body_over_four_mebibytes_is_refused_and_not_heard() {
    let voice = start_with(Fake::new(), settings(&[], 120));
    let mut big = wav_of(ANNA, 0.5, 16_000, 1);
    big.resize(server::MAX_BODY + 1, 0);
    let answer = voice.hear(&big);
    assert_eq!(answer.status, 413);
    one_line(&answer.text());
    assert_eq!(voice.asked(), 0);
    assert_eq!(voice.hear(&speech(ANNA)).status, 200);
}

// C-5.2

#[test]
fn started_for_some_names_only_their_voices_get_text() {
    let voice = start(&["anna"]);
    assert_eq!(voice.hear(&speech(ANNA)).text(), "heard 8000 samples from anna");
    for other in [BOB, STRANGER] {
        let answer = voice.hear(&speech(other));
        assert_eq!(answer.status, 403);
        one_line(&answer.text());
        assert!(answer.text().contains("another's"));
        assert!(!answer.text().contains("heard"));
    }
    let both = start(&["anna", "bob"]);
    assert_eq!(both.hear(&speech(BOB)).text(), "heard 8000 samples from bob");
    assert_eq!(both.hear(&speech(STRANGER)).status, 403);
}

// C-5.3

#[test]
fn started_for_no_name_any_voice_gets_text_and_its_name() {
    let voice = start(&[]);
    let stranger = voice.hear(&speech(STRANGER));
    assert_eq!(stranger.status, 200);
    assert_eq!(stranger.text(), "heard 8000 samples from a stranger");
    assert_eq!(stranger.header("x-voice").as_deref(), Some("unknown"));
    let bob = voice.hear(&speech(BOB));
    assert_eq!((bob.status, bob.header("x-voice").as_deref()), (200, Some("bob")));
}

// C-6.1

/// An address of this machine that is not its own loopback, when it has one.
fn another_address() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

#[test]
fn it_listens_on_the_address_given_and_on_no_other() {
    let Ok(options::Command::Serve(s)) = options::parse(["serve", "--model", "m.bin"].map(String::from)) else {
        panic!("the start line was not read");
    };
    assert_eq!(s.listen, "127.0.0.1:8788");
    let given = s.listen.replace(":8788", ":0");
    let listener = server::bind(&given).unwrap();
    let port = listener.local_addr().unwrap().port();
    assert!(listener.local_addr().unwrap().ip().is_loopback());
    std::thread::spawn(move || server::run(listener, Box::new(Fake::new()), settings(&[], 60), Arc::new(|_: &str| {})));
    let here = SocketAddr::from(([127, 0, 0, 1], port));
    assert_eq!(exchange(here, b"GET /ready HTTP/1.1\r\n\r\n").status, 200);
    let Some(ip) = another_address() else {
        println!("skipped: this machine has no address but its own loopback");
        return;
    };
    let elsewhere = SocketAddr::new(ip, port);
    assert!(TcpStream::connect_timeout(&elsewhere, Duration::from_secs(2)).is_err(), "it answered on {elsewhere}");
}

// C-6.2

fn entries(folder: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(folder).unwrap().filter_map(|e| e.ok().map(|e| e.path())).collect();
    all.retain(|p| p.file_name().is_some_and(|n| n != "target" && n != "Cargo.lock"));
    all.sort();
    all
}

#[test]
fn nothing_heard_is_written_or_printed() {
    let here = std::env::current_dir().unwrap();
    let before = entries(&here);
    let voice = start(&["anna"]);
    let bodies = [speech(ANNA), speech(BOB), speech(NOTHING_SAID), wav_of(0.0, 0.5, 16_000, 1), b"junk".to_vec()];
    for body in &bodies {
        voice.hear(body);
    }
    voice.send("GET", "/ready", b"");
    exchange(voice.address, b"NOT HTTP\r\n\r\n");
    assert_eq!(entries(&here), before, "a file appeared in {}", here.display());
    let printed = voice.printed();
    assert_eq!(printed.len(), bodies.len() + 2, "{printed:?}");
    for line in &printed {
        let words: Vec<&str> = line.split(' ').collect();
        assert_eq!(words.len(), 5, "{line}");
        assert!(["POST", "GET", "-"].contains(&words[0]), "{line}");
        assert!(words[2].len() == 3 && words[2].parse::<u16>().is_ok(), "{line}");
        assert!(words[3].parse::<u64>().is_ok() && words[4] == "ms", "{line}");
        assert!(!line.contains("heard") && !line.contains("anna") && !line.contains("bob"), "{line}");
    }
}

// C-6.3

#[test]
fn it_answers_a_sound_and_ready_and_nothing_else() {
    let voice = start(&[]);
    let ready = voice.send("GET", "/ready", b"");
    assert_eq!((ready.status, ready.text().as_str()), (200, "ready"));
    for (method, path) in [("GET", "/"), ("GET", "/hear"), ("POST", "/ready"), ("PUT", "/hear"), ("POST", "/hear/x"), ("GET", "/voices")] {
        let answer = voice.send(method, path, &speech(ANNA));
        assert_eq!(answer.status, 404, "{method} {path}");
        one_line(&answer.text());
    }
    assert_eq!(exchange(voice.address, b"GARBAGE\r\n\r\n").status, 400);
    assert_eq!(exchange(voice.address, b"POST /hear HTTP/1.1\r\nContent-Length: 1, 2\r\n\r\n").status, 400);
    assert_eq!(voice.asked(), 0);
    assert_eq!(voice.hear(&speech(ANNA)).status, 200);
}

// Behaviour

#[test]
fn a_sound_with_nothing_said_gets_an_empty_text_and_no_voice() {
    let voice = start(&["anna"]);
    let silence = voice.hear(&wav_of(0.0, 1.0, 16_000, 1));
    assert_eq!((silence.status, silence.text().as_str()), (200, ""));
    assert_eq!(silence.header("x-voice").as_deref(), Some("unknown"));
    assert_eq!(voice.asked(), 0, "silence was given to the engines");
    let nothing = voice.hear(&speech(NOTHING_SAID));
    assert_eq!((nothing.status, nothing.text().as_str()), (200, ""));
    assert_eq!(nothing.header("x-voice").as_deref(), Some("unknown"));
}

fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("voice-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn a_model_not_there_stops_the_program_and_is_named() {
    let folder = scratch("models");
    let speech_model = folder.join("ggml-speech.bin");
    let missing = Command::new(PROGRAM).args(["serve", "--model"]).arg(&speech_model).output().unwrap();
    assert!(!missing.status.success());
    let said = String::from_utf8_lossy(&missing.stderr).to_string();
    assert!(said.contains(&speech_model.display().to_string()), "{said}");
    one_line(said.trim_end());
    std::fs::write(&speech_model, b"not a model").unwrap();
    let voice_model = folder.join(options::VOICE_MODEL);
    let missing = Command::new(PROGRAM).args(["serve", "--model"]).arg(&speech_model).output().unwrap();
    assert!(!missing.status.success());
    let said = String::from_utf8_lossy(&missing.stderr).to_string();
    assert!(said.contains(&voice_model.display().to_string()), "{said}");
    let elsewhere = folder.join("elsewhere.onnx");
    let missing = Command::new(PROGRAM)
        .args(["hear", "x.wav", "--model"])
        .arg(&speech_model)
        .arg("--voice-model")
        .arg(&elsewhere)
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&missing.stderr).contains(&elsewhere.display().to_string()));
}
