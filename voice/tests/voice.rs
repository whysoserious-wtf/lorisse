//! The service as a hearing script meets it: started on a free port with the fake engine,
//! spoken to in HTTP. The fake reads the sound's first sample to choose a voice and a text.

use lorisse_voice::fake::{Fake, Given, TONE};
use lorisse_voice::options;
use lorisse_voice::server::{self, Learn, Log, Settings};
use lorisse_voice::voices::Voices;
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
const LEARNED: f32 = 0.6;
const NO_PRINT: f32 = 0.7;

struct Running {
    address: SocketAddr,
    printed: Arc<Mutex<Vec<String>>>,
    asked: Arc<AtomicUsize>,
    learned: Arc<Mutex<Voices>>,
    given: Arc<Mutex<Vec<Given>>>,
}

fn settings(only: &[&str], seconds: u64) -> Settings {
    Settings { only: only.iter().map(|s| s.to_string()).collect(), seconds, same: 0.5, learn: None }
}

fn start_with(fake: Fake, settings: Settings) -> Running {
    let listener = server::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let printed = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&printed);
    let log: Log = Arc::new(move |line: &str| keep.lock().unwrap().push(line.to_string()));
    let asked = Arc::clone(&fake.asked);
    let learned = Arc::clone(&fake.learned);
    let given = Arc::clone(&fake.given);
    std::thread::spawn(move || server::run(listener, Box::new(fake), settings, log));
    Running { address, printed, asked, learned, given }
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
    assert_eq!(answer.text(), "heard 17600 samples from anna");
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

// C-4.6

/// A WAV of these samples, their peak `level`, the marker first as the fake reads it.
fn wav_samples(marker: f32, level: f32, samples: &[f32]) -> Vec<u8> {
    let spec = hound::WavSpec { channels: 1, sample_rate: 16_000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut out = Cursor::new(Vec::new());
    let mut w = hound::WavWriter::new(&mut out, spec).unwrap();
    for (i, s) in samples.iter().enumerate() {
        let s = if i == 0 { marker * level / TONE } else { *s };
        w.write_sample((s * 32768.0) as i16).unwrap();
    }
    w.finalize().unwrap();
    out.into_inner()
}

fn sine(hz: f32, seconds: f32, level: f32) -> Vec<f32> {
    let n = (seconds * 16_000.0) as usize;
    (0..n).map(|i| level * (std::f32::consts::TAU * hz * i as f32 / 16_000.0).sin()).collect()
}

/// Noise with no pitch in it, the same at each run.
fn noise(seconds: f32, level: f32) -> Vec<f32> {
    let mut x: u64 = 0x2545_f491_4f6c_dd1d;
    let n = (seconds * 16_000.0) as usize;
    (0..n)
        .map(|_| {
            x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            level * ((x >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0)
        })
        .collect()
}

const TONE_HEADERS: [&str; 5] = ["x-voice-rate", "x-voice-pause", "x-voice-pitch", "x-voice-pitch-range", "x-voice-loud"];

fn number(answer: &Answer, header: &str) -> f32 {
    answer.header(header).unwrap_or_else(|| panic!("no {header}")).parse().unwrap()
}

#[test]
fn a_tone_of_150_hz_gives_its_pitch_and_a_range_near_nothing() {
    let voice = start(&[]);
    let answer = voice.hear(&wav_samples(ANNA, 0.25, &sine(150.0, 2.0, 0.25)));
    assert_eq!(answer.status, 200);
    assert!((number(&answer, "x-voice-pitch") - 150.0).abs() <= 3.0, "{}", answer.head);
    assert!(number(&answer, "x-voice-pitch-range") <= 0.2, "{}", answer.head);
    assert_eq!(answer.header("x-voice-pause").as_deref(), Some("0.00"));
}

#[test]
fn two_gaps_of_half_a_second_give_two_pauses_and_their_part() {
    let voice = start(&[]);
    let mut sound = sine(200.0, 1.0, 0.25);
    for _ in 0..2 {
        sound.extend(vec![0.0; 8_000]);
        sound.extend(sine(200.0, 1.0, 0.25));
    }
    let (answer, line) = voice.numbers_of(&wav_samples(ANNA, 0.25, &sound));
    assert_eq!(answer.header("x-voice-pause").as_deref(), Some("0.25"));
    assert!(line.contains(", pause 0.25 (2), "), "{line}");
    let rate = format!("{:.1}", answer.text().chars().count() as f32 / 3.0);
    assert_eq!(answer.header("x-voice-rate"), Some(rate));
}

#[test]
fn a_tenth_of_the_level_reads_20_db_lower_and_the_same_pitch() {
    let voice = start(&[]);
    let loud = voice.hear(&wav_samples(ANNA, 0.25, &sine(150.0, 1.5, 0.25)));
    let quiet = voice.hear(&wav_samples(ANNA, 0.025, &sine(150.0, 1.5, 0.025)));
    assert_eq!(number(&loud, "x-voice-loud"), -15.0, "{}", loud.head);
    assert_eq!(number(&quiet, "x-voice-loud"), -35.0, "{}", quiet.head);
    assert_eq!(loud.header("x-voice-pitch"), quiet.header("x-voice-pitch"));
}

#[test]
fn noise_has_no_pitch() {
    let voice = start(&[]);
    let (answer, line) = voice.numbers_of(&wav_samples(ANNA, 0.3, &noise(1.5, 0.3)));
    assert_eq!(answer.status, 200);
    assert_eq!(answer.header("x-voice-pitch").as_deref(), Some("-"));
    assert_eq!(answer.header("x-voice-pitch-range").as_deref(), Some("-"));
    assert!(line.contains(", pitch -, loud "), "{line}");
}

#[test]
fn the_numbers_come_on_a_sound_heard_and_on_no_other() {
    let voice = start(&["anna"]);
    let heard = voice.hear(&speech(ANNA));
    for header in TONE_HEADERS {
        let value = heard.header(header).unwrap_or_else(|| panic!("no {header}"));
        assert!(value == "-" || value.parse::<f32>().is_ok(), "{header}: {value}");
    }
    let nothing = voice.hear(&speech(NOTHING_SAID));
    assert_eq!(nothing.header("x-voice-rate").as_deref(), Some("-"));
    assert!(nothing.header("x-voice-loud").is_some());
    let refused = voice.hear(&speech(BOB));
    let silence = voice.hear(&wav_of(0.0, 1.0, 16_000, 1));
    let (learning, _) = start_learning("tone");
    let learned = learning.hear(&long(LEARNED));
    for (what, answer) in [("refused", &refused), ("silence", &silence), ("learned", &learned)] {
        assert!(TONE_HEADERS.iter().all(|h| answer.header(h).is_none()), "{what}: {}", answer.head);
    }
    assert!(!learning.printed().last().unwrap().contains(", rate "));
    assert!(!voice.printed().last().unwrap().contains(", rate "));
}

#[test]
fn the_line_holds_the_numbers_after_the_outcome_and_their_own_time() {
    let voice = start(&[]);
    let (answer, line) = voice.numbers_of(&wav_samples(ANNA, 0.25, &sine(150.0, 1.5, 0.25)));
    holds_nothing_said(&line, &answer);
    let rate = answer.header("x-voice-rate").unwrap();
    let pitch = answer.header("x-voice-pitch").unwrap();
    let range = answer.header("x-voice-pitch-range").unwrap();
    let said = format!(", open, rate {rate}, pause 0.00 (0), pitch {pitch} Hz ±{range} st, loud -15 dB, voice ");
    assert!(line.contains(&said), "{line}");
    let took = line.split(", tone ").nth(1).expect("no time of the numbers");
    assert!(took.split(' ').next().unwrap().parse::<u64>().is_ok() && took.ends_with(" ms, 29 chars"), "{line}");
}

/// Words that name a mood, in English and in French; none is anywhere in the crate but here.
const MOODS: [&str; 33] = ["happy", "sad", "angry", "calm", "tired", "content", "stressed", "nervous", "anxious", "excited", "bored", "upset", "joyful", "cheerful", "annoyed", "irritated", "worried", "agacé", "pressé", "heureux", "heureuse", "triste", "fâché", "énervé", "calme", "fatigué", "stressé", "joyeux", "inquiet", "serein", "colère", "contente", "détendu"];

#[test]
fn no_word_anywhere_names_a_mood() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<PathBuf> = std::fs::read_dir(root.join("src")).unwrap().map(|e| e.unwrap().path()).collect();
    files.extend(["tests/voice.rs", "README.md", "VALIDATION.md", "CONTRACT.md"].map(|f| root.join(f)));
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for line in text.lines().filter(|l| !l.starts_with("const MOODS")) {
            let words = line.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'));
            // HTTP's own reason phrases (`Content Too Large`) are no mood; nor is an atomic's `Relaxed`, left off the list.
            for word in words.filter(|w| *w != "Content") {
                assert!(!MOODS.contains(&word.to_lowercase().as_str()), "{}: {line}", file.display());
            }
        }
    }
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

// C-4.5

/// A WAV of `seconds` whose tone peaks at `level`, its marker scaled with it as the fake reads it.
fn wav_at(marker: f32, seconds: f32, level: f32) -> Vec<u8> {
    let spec = hound::WavSpec { channels: 1, sample_rate: 16_000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut out = Cursor::new(Vec::new());
    let mut w = hound::WavWriter::new(&mut out, spec).unwrap();
    for i in 0..(seconds * 16_000.0) as usize {
        let s = if i == 0 { marker * level / TONE } else { level * ((i as f32) * 0.07).sin() };
        w.write_sample((s * 32768.0) as i16).unwrap();
    }
    w.finalize().unwrap();
    out.into_inner()
}

impl Running {
    fn given(&self) -> Vec<Given> {
        self.given.lock().unwrap().clone()
    }

    /// The line printed right after the last line that starts with `first`.
    fn line_after(&self, first: &str) -> String {
        let printed = self.printed();
        let at = printed.iter().rposition(|l| l.starts_with(first)).expect("no such line");
        printed.get(at + 1).cloned().unwrap_or_default()
    }
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.002
}

#[test]
fn a_quiet_sound_and_the_same_loud_reach_the_engine_at_the_same_peak() {
    let voice = start(&[]);
    let quiet = voice.hear(&wav_at(ANNA, 1.2, 0.05));
    assert_eq!(quiet.text(), "heard 19200 samples from anna");
    let quiet_line = voice.line_after("POST /hear ");
    let loud = voice.hear(&wav_at(ANNA, 1.2, 0.5));
    assert_eq!(loud.text(), "heard 19200 samples from anna");
    let loud_line = voice.line_after("POST /hear ");
    let given = voice.given();
    assert_eq!(given.len(), 4, "{given:?}");
    assert!(given.iter().all(|g| near(g.peak, 0.9)), "{given:?}");
    assert!(quiet_line.starts_with("sound 1.2 s, peak 0.05, mean 0.04, gain x18.0, score 0.90, open,"), "{quiet_line}");
    assert!(loud_line.starts_with("sound 1.2 s, peak 0.50, mean 0.35, gain x1.8, score 0.90, open,"), "{loud_line}");
}

#[test]
fn a_sound_is_raised_twenty_times_at_most() {
    let voice = start(&[]);
    assert_eq!(voice.hear(&wav_at(ANNA, 1.2, 0.02)).status, 200);
    assert!(voice.line_after("POST /hear ").contains(", peak 0.02, mean 0.01, gain x20.0, "));
    assert!(voice.given().iter().all(|g| near(g.peak, 0.4)), "{:?}", voice.given());
}

#[test]
fn silence_is_not_amplified() {
    let voice = start(&[]);
    let faint = voice.hear(&wav_at(ANNA, 1.2, 0.008));
    assert_eq!((faint.status, faint.text().as_str()), (200, ""));
    let line = voice.line_after("POST /hear ");
    assert!(line.contains(", gain x1.0, score -, silence,"), "{line}");
    assert!(voice.given().is_empty(), "silence was given to the engine");
}

#[test]
fn a_voice_is_learned_from_a_sound_brought_to_one_level() {
    let (voice, _) = start_learning("level");
    assert_eq!(voice.hear(&wav_at(LEARNED, 8.0, 0.05)).header("x-voice").as_deref(), Some("learned"));
    let given = voice.given();
    assert_eq!(given.len(), 1, "{given:?}");
    assert_eq!((given[0].question, given[0].samples), ("print", 128_000));
    assert!(near(given[0].peak, 0.9), "{given:?}");
    assert!(voice.line_after("POST /hear ").contains(", gain x7.5, "));
}

#[test]
fn a_short_sound_reaches_the_speech_hearing_at_one_second_and_a_tenth() {
    let voice = start(&[]);
    voice.hear(&speech(ANNA));
    voice.hear(&wav_at(ANNA, 1.2, 0.25));
    let heard: Vec<(&str, usize)> = voice.given().iter().map(|g| (g.question, g.samples)).collect();
    assert_eq!(heard, [("whose", 8_000), ("said", 17_600), ("whose", 19_200), ("said", 19_200)]);
}

fn eight_bits(seconds: f32) -> Vec<u8> {
    let spec = hound::WavSpec { channels: 1, sample_rate: 16_000, bits_per_sample: 8, sample_format: hound::SampleFormat::Int };
    let mut out = Cursor::new(Vec::new());
    let mut w = hound::WavWriter::new(&mut out, spec).unwrap();
    for i in 0..(seconds * 16_000.0) as usize {
        w.write_sample((i % 100) as i8).unwrap();
    }
    w.finalize().unwrap();
    out.into_inner()
}

/// The request's line, then `refused:` and its reason; the answer says the same reason.
fn says_why(voice: &Running, body: &[u8], status: u16, answer_starts: &str, line: &str) {
    let answer = voice.hear(body);
    assert_eq!(answer.status, status, "{line}");
    one_line(&answer.text());
    assert!(answer.text().starts_with(answer_starts), "{}", answer.text());
    let first = if status == 413 && line == "refused: too large" { "- - 413 " } else { "POST /hear " };
    assert_eq!(voice.line_after(first), line);
    assert!(line.bytes().all(|b| b.is_ascii_graphic() || b == b' '), "{line}");
}

#[test]
fn each_refusal_prints_its_reason_and_no_byte_of_the_sound() {
    let voice = start(&[]);
    let plain = |s: &str| format!("16000 Hz, 1 channel(s), 16 bits, {s} s");
    let mut cut = speech(ANNA);
    cut.truncate(cut.len() - 100);
    let damaged = {
        let mut d = speech(ANNA);
        d[0] = b'X';
        d
    };
    let text = b"hello, I am not a sound".to_vec();
    for (body, reason, found) in [
        (wav_of(ANNA, 0.5, 8_000, 1), "not 16 kHz", Some("8000 Hz, 1 channel(s), 16 bits, 0.5 s".to_string())),
        (wav_of(ANNA, 0.5, 16_000, 2), "not one channel", Some("16000 Hz, 2 channel(s), 16 bits, 0.5 s".to_string())),
        (eight_bits(0.5), "not 16 bits", Some("16000 Hz, 1 channel(s), 8 bits, 0.5 s".to_string())),
        (cut, "cut or damaged", Some(plain("0.5"))),
        (damaged, "not a WAV", None),
        (text, "not a WAV", None),
        (Vec::new(), "empty body", None),
    ] {
        let mut line = format!("refused: {reason}; {} bytes", body.len());
        if let Some(found) = found {
            line.push_str(&format!("; {found}"));
        }
        says_why(&voice, &body, 400, &format!("Refused, {reason}: "), &line);
    }
    let mut big = speech(ANNA);
    big.resize(server::MAX_BODY + 1, 0);
    says_why(&voice, &big, 413, "Refused, too large: ", "refused: too large");
    let short = start_with(Fake::new(), settings(&[], 2));
    let too_long = wav_of(ANNA, 3.0, 16_000, 1);
    let line = format!("refused: too long; {} bytes; {}", too_long.len(), plain("3.0"));
    says_why(&short, &too_long, 413, "Refused, too long: ", &line);
    let (learning, _) = start_learning("refusals");
    for (body, reason, seconds) in [
        (wav_of(LEARNED, 7.5, 16_000, 1), "too short to learn", "7.5"),
        (wav_of(0.0, 9.0, 16_000, 1), "silent", "9.0"),
        (long(NO_PRINT), "no voice print", "8.0"),
    ] {
        let line = format!("refused: {reason}; {} bytes; {}", body.len(), plain(seconds));
        says_why(&learning, &body, 422, &format!("Not learned, {reason}: "), &line);
    }
    assert_eq!(voice.asked() + short.asked() + learning.asked(), 0);
}

// C-5.2

#[test]
fn started_for_some_names_only_their_voices_get_text() {
    let voice = start(&["anna"]);
    assert_eq!(voice.hear(&speech(ANNA)).text(), "heard 17600 samples from anna");
    for other in [BOB, STRANGER] {
        let answer = voice.hear(&speech(other));
        assert_eq!(answer.status, 403);
        one_line(&answer.text());
        assert!(answer.text().contains("another's"));
        assert!(!answer.text().contains("heard"));
    }
    let both = start(&["anna", "bob"]);
    assert_eq!(both.hear(&speech(BOB)).text(), "heard 17600 samples from bob");
    assert_eq!(both.hear(&speech(STRANGER)).status, 403);
}

// C-5.3

#[test]
fn started_for_no_name_any_voice_gets_text_and_its_name() {
    let voice = start(&[]);
    let stranger = voice.hear(&speech(STRANGER));
    assert_eq!(stranger.status, 200);
    assert_eq!(stranger.text(), "heard 17600 samples from a stranger");
    assert_eq!(stranger.header("x-voice").as_deref(), Some("unknown"));
    let bob = voice.hear(&speech(BOB));
    assert_eq!((bob.status, bob.header("x-voice").as_deref()), (200, Some("bob")));
}

// C-5.4

fn long(marker: f32) -> Vec<u8> {
    wav_of(marker, 8.0, 16_000, 1)
}

/// Started to learn `cecile` from the next sound, for `cecile` only, with anna already in the file.
fn start_learning(folder: &str) -> (Running, PathBuf) {
    let file = scratch(folder).join("voix.txt");
    std::fs::write(&file, "anna\t0 1 0\n").unwrap();
    let mut learning = settings(&["cecile"], 60);
    learning.learn = Some(Learn { name: "cecile".into(), file: file.clone() });
    (start_with(Fake::new(), learning), file)
}

#[test]
fn the_first_long_sound_is_learned_then_sounds_are_heard_as_usual() {
    let (voice, file) = start_learning("learn");
    let learned = voice.hear(&long(LEARNED));
    assert_eq!(learned.status, 200);
    one_line(&learned.text());
    assert_eq!(learned.text(), "Voice learned; the next sound is heard as usual.");
    assert_eq!(learned.header("x-voice").as_deref(), Some("learned"));
    assert_eq!(voice.asked(), 0, "the speech hearing ran on the sound learned");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "anna\t0 1 0\ncecile\t1 0 0\n");
    let after = voice.hear(&speech(LEARNED));
    assert_eq!(after.status, 200);
    assert_eq!(after.text(), "heard 17600 samples from the voice learned");
    assert_eq!(after.header("x-voice").as_deref(), Some("cecile"));
    assert_eq!(after.header("x-voice-score").as_deref(), Some("1.00"));
    assert!(voice.printed().last().unwrap().contains(", accepted,"));
    let again = voice.hear(&long(LEARNED));
    assert_eq!((again.status, again.header("x-voice").as_deref()), (200, Some("cecile")));
    assert_eq!(voice.learned.lock().unwrap().len(), 1, "a second sound was learned");
    assert_eq!(voice.hear(&speech(ANNA)).status, 403, "--only was not kept as given");
}

#[test]
fn a_short_sound_is_not_learned_and_the_learning_still_waits() {
    let (voice, file) = start_learning("short");
    for body in [wav_of(LEARNED, 7.5, 16_000, 1), wav_of(0.0, 9.0, 16_000, 1), long(NO_PRINT)] {
        let short = voice.hear(&body);
        assert_eq!(short.status, 422);
        one_line(&short.text());
        assert!(short.text().contains("still the one to learn"), "{}", short.text());
        assert_eq!(short.header("x-voice"), None);
    }
    assert!(voice.hear(&wav_of(LEARNED, 2.0, 16_000, 1)).text().contains("8 seconds"));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "anna\t0 1 0\n");
    assert!(voice.learned.lock().unwrap().is_empty());
    assert_eq!(voice.hear(&long(LEARNED)).header("x-voice").as_deref(), Some("learned"));
}

#[test]
fn no_request_can_teach_a_voice_to_a_program_started_without_the_option() {
    let voice = start(&[]);
    let sound = long(LEARNED);
    for (path, extra) in [
        ("/hear", ""),
        ("/hear?teach-next=cecile", ""),
        ("/hear", "X-Teach-Next: cecile\r\n"),
        ("/hear?learn=1", "X-Voice: learned\r\n"),
        ("/teach", ""),
        ("/learn?name=cecile", ""),
        ("/teach-next/cecile", ""),
    ] {
        let mut raw = format!("POST {path} HTTP/1.1\r\n{extra}Content-Length: {}\r\n\r\n", sound.len()).into_bytes();
        raw.extend_from_slice(&sound);
        let answer = exchange(voice.address, &raw);
        assert_ne!(answer.header("x-voice").as_deref(), Some("learned"), "{path}");
        assert!([200, 404].contains(&answer.status), "{path}: {}", answer.status);
    }
    assert!(voice.learned.lock().unwrap().is_empty(), "a request taught a voice");
    assert_eq!(voice.hear(&speech(LEARNED)).header("x-voice").as_deref(), Some("unknown"));
}

#[test]
fn teach_next_with_a_bad_name_does_not_start() {
    for bad in ["a b", "", "x/../y", &"x".repeat(41)] {
        let refused = Command::new(PROGRAM).args(["serve", "--model", "m.bin", "--teach-next", bad]).output().unwrap();
        assert_eq!(refused.status.code(), Some(2), "{bad:?}");
        let said = String::from_utf8_lossy(&refused.stderr).to_string();
        assert!(said.contains("--teach-next"), "{said}");
        one_line(said.trim_end());
    }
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
    let (refusals, printed): (Vec<String>, Vec<String>) = printed.into_iter().partition(|l| l.starts_with("refused: "));
    assert_eq!(refusals, ["refused: not a WAV; 4 bytes", "refused: unreadable request"], "{printed:?}");
    let (numbers, requests): (Vec<&String>, Vec<&String>) = printed.iter().partition(|l| l.starts_with("sound "));
    assert_eq!(requests.len(), bodies.len() + 2, "{printed:?}");
    assert_eq!(numbers.len(), 4, "one line of numbers a sound read: {printed:?}");
    for line in &numbers {
        assert!(!line.contains("heard") && !line.contains("anna") && !line.contains("bob"), "{line}");
    }
    for line in &requests {
        let words: Vec<&str> = line.split(' ').collect();
        assert_eq!(words.len(), 5, "{line}");
        assert!(["POST", "GET", "-"].contains(&words[0]), "{line}");
        assert!(words[2].len() == 3 && words[2].parse::<u16>().is_ok(), "{line}");
        assert!(words[3].parse::<u64>().is_ok() && words[4] == "ms", "{line}");
        assert!(!line.contains("heard") && !line.contains("anna") && !line.contains("bob"), "{line}");
    }
}

// C-6.4

impl Running {
    /// The line of numbers printed for one sound, after its request's line.
    fn numbers_of(&self, body: &[u8]) -> (Answer, String) {
        let answer = self.hear(body);
        let printed = self.printed();
        let n = printed.len();
        assert!(printed[n - 2].starts_with("POST /hear "), "{printed:?}");
        (answer, printed[n - 1].clone())
    }
}

fn holds_nothing_said(line: &str, answer: &Answer) {
    assert!(line.starts_with("sound ") && !line.contains('\n'), "{line}");
    for word in ["anna", "bob", "cecile", "heard", "stranger", "learned"] {
        assert!(!line.contains(word), "{line}");
    }
    if !answer.text().is_empty() {
        assert!(!line.contains(&answer.text()), "{line}");
    }
}

#[test]
fn each_sound_gets_a_line_of_numbers_and_nothing_said() {
    let voice = start(&["anna"]);
    let (answer, accepted) = voice.numbers_of(&speech(ANNA));
    holds_nothing_said(&accepted, &answer);
    assert!(accepted.starts_with("sound 0.5 s, peak 0.25, mean 0.18, gain x3.6, score 0.90, accepted, rate "), "{accepted}");
    assert!(accepted.ends_with(" ms, 29 chars"), "{accepted}");
    let (answer, refused) = voice.numbers_of(&speech(BOB));
    holds_nothing_said(&refused, &answer);
    assert!(refused.contains(", score 0.80, refused, ") && refused.ends_with(", speech 0 ms, 0 chars"), "{refused}");
    let (answer, silence) = voice.numbers_of(&wav_of(0.0, 1.0, 16_000, 1));
    holds_nothing_said(&silence, &answer);
    assert_eq!(silence, "sound 1.0 s, peak 0.00, mean 0.00, gain x1.0, score -, silence, voice 0 ms, speech 0 ms, 0 chars");
    let (_, no_print) = voice.numbers_of(&speech(NO_PRINT));
    assert!(no_print.contains(", score -, refused, "), "{no_print}");
    let open = start(&[]);
    let (_, none_taught) = open.numbers_of(&speech(LEARNED));
    assert!(none_taught.contains(", score -, open, ") && none_taught.ends_with(", 42 chars"), "{none_taught}");
    let mut told = Fake::new();
    told.score = Some(0.734);
    let (_, told) = start_with(told, settings(&[], 60)).numbers_of(&speech(ANNA));
    assert!(told.contains(", score 0.73, open, "), "{told}");
    assert_eq!(voice.hear(b"junk").status, 400);
    assert!(!voice.printed().last().unwrap().starts_with("sound "), "a sound not read has no numbers");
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
