//! The program as the page meets it: started on a free port, spoken to in HTTP,
//! with a stand-in script that echoes, sleeps or fails by what the sentence says.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const PROGRAM: &str = env!("CARGO_BIN_EXE_lorisse-page");
const SCRIPT: &str = env!("CARGO_BIN_EXE_page-test-script");

fn fresh_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("page-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

struct Running {
    child: Child,
    address: SocketAddr,
    printed: Arc<Mutex<Vec<String>>>,
    runs: PathBuf,
    home: PathBuf,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start(name: &str, extra: &[&str]) -> Running {
    let runs = fresh_folder(&format!("{name}-runs"));
    let home = fresh_folder(&format!("{name}-home"));
    let mut child = Command::new(PROGRAM)
        .args(["--ask", SCRIPT, "--listen", "127.0.0.1:0"])
        .args(extra)
        .env("PAGE_TEST_RUNS", &runs)
        .current_dir(&home)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let first = lines.next().expect("the program printed nothing").unwrap();
    let address = first.strip_prefix("listening on http://").expect(&first).parse().unwrap();
    let printed = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&printed);
    std::thread::spawn(move || {
        for line in lines.map_while(Result::ok) {
            keep.lock().unwrap().push(line);
        }
    });
    Running { child, address, printed, runs, home }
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
    fn send(&self, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> Answer {
        self.send_as(&self.address.to_string(), method, path, headers, body)
    }

    /// The same, under the `Host` given.
    fn send_as(&self, host: &str, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> Answer {
        self.send_bytes(host, method, path, headers, body.as_bytes())
    }

    fn send_bytes(&self, host: &str, method: &str, path: &str, headers: &[(&str, &str)], body: &[u8]) -> Answer {
        let mut raw = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nContent-Length: {}\r\n", body.len());
        for (name, value) in headers {
            raw.push_str(&format!("{name}: {value}\r\n"));
        }
        raw.push_str("\r\n");
        let mut raw = raw.into_bytes();
        raw.extend_from_slice(body);
        exchange(self.address, &raw)
    }

    /// A sound to `/hear`, with the token.
    fn hear(&self, token: &str, sound: &[u8]) -> Answer {
        self.send_bytes(&self.address.to_string(), "POST", "/hear", &[("X-Page-Token", token)], sound)
    }

    fn page(&self) -> Answer {
        self.send("GET", "/", &[], "")
    }

    fn token(&self) -> String {
        let page = self.page().text();
        let from = page.find("name=\"page-token\" content=\"").unwrap() + 27;
        page[from..from + 64].to_string()
    }

    fn conversation(&self, token: &str) -> String {
        let answer = self.send("POST", "/new", &[("X-Page-Token", token)], "");
        assert_eq!(answer.status, 200);
        answer.text()
    }

    fn say(&self, token: &str, id: &str, first: bool, sentence: &str) -> Answer {
        let first = if first { "yes" } else { "no" };
        let headers = [("X-Page-Token", token), ("X-Conversation", id), ("X-First", first)];
        self.send("POST", "/say", &headers, sentence)
    }

    fn runs(&self) -> usize {
        std::fs::read_dir(&self.runs).unwrap().count()
    }
}

fn one_line(text: &str) {
    assert!(!text.trim().is_empty() && !text.trim().contains('\n'), "not one line: {text:?}");
}

#[test]
fn the_page_shows_its_title_the_conversation_a_field_and_a_way_to_start_again() {
    let page = start("title", &["--title", "Cave <à> vin"]);
    let answer = page.page();
    assert_eq!(answer.status, 200);
    assert!(answer.header("content-type").unwrap().starts_with("text/html"));
    let html = answer.text();
    assert!(html.contains("<title>Cave &lt;à&gt; vin</title>"));
    assert!(html.contains("<h1>Cave &lt;à&gt; vin</h1>"));
    assert!(!html.contains("<à>"));
    assert!(html.contains("<main id=\"log\""));
    assert!(html.contains("<textarea id=\"field\""));
    assert!(html.contains("<button id=\"send\""));
    assert!(html.contains("New conversation"));
    assert!(!html.contains("{{"));
    let plain = start("title-default", &[]);
    assert!(plain.page().text().contains("<title>Lorisse</title>"));
}

#[test]
fn the_page_fetches_nothing_from_elsewhere() {
    let page = start("elsewhere", &[]);
    let answer = page.page();
    let html = answer.text();
    for word in ["http:", "https:", "src=", "href=", "url(", "@import", "<link", "<img", "<iframe"] {
        assert!(!html.contains(word), "the page holds {word}");
    }
    let policy = answer.header("content-security-policy").unwrap();
    assert!(policy.contains("default-src 'none'"));
    assert!(policy.contains("connect-src 'self'"));
}

#[test]
fn an_answer_holding_html_comes_back_as_text_and_is_put_in_as_text() {
    let page = start("html", &[]);
    let token = page.token();
    let id = page.conversation(&token);
    let answer = page.say(&token, &id, true, "<script>alert(1)</script><img src=x onerror=alert(2)>");
    assert_eq!(answer.status, 200);
    assert!(answer.header("content-type").unwrap().starts_with("text/plain"));
    assert_eq!(answer.header("x-content-type-options").as_deref(), Some("nosniff"));
    assert!(answer.text().ends_with("input:<script>alert(1)</script><img src=x onerror=alert(2)>"));
    let html = page.page().text();
    assert!(html.contains(".textContent = text"));
    for word in ["innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "eval("] {
        assert!(!html.contains(word), "the page's code holds {word}");
    }
}

#[test]
fn a_sentence_reaches_the_script_on_its_input_and_changes_no_argument() {
    let page = start("input", &[]);
    let token = page.token();
    let id = page.conversation(&token);
    let sentence = "say \"hi\" 'there'; rm -rf / && echo $(whoami) `id` | more %PATH% > out\nsecond line";
    let answer = page.say(&token, &id, true, sentence);
    assert_eq!(answer.status, 200);
    assert_eq!(answer.text(), format!("argc:2\narg:new\narg:{id}\ninput:{sentence}"));
    let unicode = "un vin rouge, épicé — 🍷";
    assert_eq!(page.say(&token, &id, false, unicode).text(), format!("argc:2\narg:continue\narg:{id}\ninput:{unicode}"));
}

#[test]
fn the_script_is_told_whether_a_sentence_opens_or_goes_on_and_which_conversation() {
    let page = start("words", &[]);
    let token = page.token();
    let one = page.conversation(&token);
    let two = page.conversation(&token);
    assert_ne!(one, two);
    assert!(page.say(&token, &one, true, "a").text().starts_with(&format!("argc:2\narg:new\narg:{one}\n")));
    assert!(page.say(&token, &one, false, "b").text().starts_with(&format!("argc:2\narg:continue\narg:{one}\n")));
    assert!(page.say(&token, &two, true, "c").text().starts_with(&format!("argc:2\narg:new\narg:{two}\n")));
    let unsaid = page.send("POST", "/say", &[("X-Page-Token", &token), ("X-Conversation", &one)], "d");
    assert_eq!(unsaid.status, 400);
    assert_eq!(page.runs(), 3);
}

#[test]
fn an_identifier_the_program_did_not_make_is_refused() {
    let page = start("identifier", &[]);
    let token = page.token();
    let _made = page.conversation(&token);
    for id in ["0b7e4a52-3c1d-4f6a-9e2b-5d8c7f1a2b3c", "", "--help", "new; rm -rf /", "../../x"] {
        let answer = page.say(&token, id, true, "hello");
        assert_eq!(answer.status, 403, "{id}");
        one_line(&answer.text());
    }
    let missing = page.send("POST", "/say", &[("X-Page-Token", &token), ("X-First", "yes")], "hello");
    assert_eq!(missing.status, 403);
    assert_eq!(page.runs(), 0);
}

#[test]
fn a_second_sentence_while_one_runs_is_refused_in_one_line() {
    let page = Arc::new(start("busy", &[]));
    let token = page.token();
    let id = page.conversation(&token);
    let (first_page, first_token, first_id) = (Arc::clone(&page), token.clone(), id.clone());
    let first = std::thread::spawn(move || first_page.say(&first_token, &first_id, true, "sleep 3").text());
    let since = Instant::now();
    while page.runs() == 0 {
        assert!(since.elapsed() < Duration::from_secs(20), "the first sentence never ran");
        std::thread::sleep(Duration::from_millis(20));
    }
    let second = page.say(&token, &id, false, "hello");
    assert_eq!(second.status, 409);
    one_line(&second.text());
    assert_eq!(page.runs(), 1);
    assert_eq!(first.join().unwrap(), "slept");
    assert_eq!(page.say(&token, &id, false, "again").status, 200);
}

#[test]
fn a_script_over_its_time_is_stopped_and_the_page_is_told() {
    let page = start("time", &["--seconds", "1"]);
    let token = page.token();
    let id = page.conversation(&token);
    let since = Instant::now();
    let answer = page.say(&token, &id, true, "sleep 30");
    assert!(since.elapsed() < Duration::from_secs(10), "stopped only after {:?}", since.elapsed());
    assert_eq!(answer.status, 504);
    one_line(&answer.text());
    assert!(!answer.text().contains("slept"));
    let next = page.say(&token, &id, false, "goes on");
    assert_eq!(next.status, 200);
    assert!(next.text().ends_with("input:goes on"));
}

#[test]
fn a_failing_script_gives_one_line_and_nothing_it_printed() {
    let page = start("fail", &[]);
    let token = page.token();
    let id = page.conversation(&token);
    let answer = page.say(&token, &id, true, "fail");
    assert_eq!(answer.status, 502);
    one_line(&answer.text());
    assert!(!answer.text().contains("SECRET"));
    assert_eq!(page.say(&token, &id, false, "after").status, 200);
}

#[test]
fn an_answer_that_is_not_utf8_has_those_bytes_replaced() {
    let page = start("bytes", &[]);
    let token = page.token();
    let id = page.conversation(&token);
    let answer = page.say(&token, &id, true, "bytes");
    assert_eq!(answer.status, 200);
    assert_eq!(answer.text(), "ok \u{FFFD}\u{FFFD} end");
}

fn another_address() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

#[test]
fn the_program_answers_on_its_own_address_only() {
    let page = start("address", &[]);
    assert!(page.address.ip().is_loopback());
    assert_eq!(page.page().status, 200);
    let Some(ip) = another_address() else {
        println!("skipped: this machine has no address but its own loopback");
        return;
    };
    let elsewhere = SocketAddr::new(ip, page.address.port());
    assert!(TcpStream::connect_timeout(&elsewhere, Duration::from_secs(2)).is_err(), "it answered on {elsewhere}");
}

#[test]
fn a_request_without_the_token_or_from_another_page_runs_nothing() {
    let page = start("origin", &[]);
    let token = page.token();
    let id = page.conversation(&token);
    let wrong = "0".repeat(64);
    let say = [("X-Conversation", id.as_str()), ("X-First", "yes")];
    assert_eq!(page.send("POST", "/new", &[], "").status, 403);
    assert_eq!(page.send("POST", "/new", &[("X-Page-Token", &wrong)], "").status, 403);
    assert_eq!(page.send("POST", "/say", &say, "hello").status, 403);
    assert_eq!(page.send("POST", "/say", &[say[0], say[1], ("X-Page-Token", &wrong)], "hello").status, 403);
    assert_eq!(page.send("POST", "/say", &[say[0], say[1], ("X-Page-Token", &token[..63])], "hello").status, 403);
    for origin in ["http://evil.example", "null", "http://127.0.0.1", "http://localhost:1"] {
        let headers = [say[0], say[1], ("X-Page-Token", &token), ("Origin", origin)];
        let answer = page.send("POST", "/say", &headers, "hello");
        assert_eq!(answer.status, 403, "{origin}");
        one_line(&answer.text());
        let new = page.send("POST", "/new", &[("X-Page-Token", &token), ("Origin", origin)], "");
        assert_eq!(new.status, 403, "{origin}");
    }
    assert_eq!(page.runs(), 0);
    let own = format!("http://{}", page.address);
    let headers = [say[0], say[1], ("X-Page-Token", &token), ("Origin", &own)];
    assert_eq!(page.send("POST", "/say", &headers, "hello").status, 200);
    assert_eq!(page.runs(), 1);
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, b| (hash ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

/// A sound as the page makes it: a WAV head, then every byte value, many times.
fn a_sound(size: usize) -> Vec<u8> {
    let mut sound = b"RIFF\x24\x7d\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x01\x00\x80\x3e\x00\x00".to_vec();
    sound.extend((0..size.saturating_sub(sound.len())).map(|i| (i % 256) as u8));
    sound.truncate(size);
    sound
}

fn start_hearing(name: &str, extra: &[&str]) -> Running {
    let mut words = vec!["--hear", SCRIPT];
    words.extend_from_slice(extra);
    start(name, &words)
}

#[test]
fn without_a_hearing_script_there_is_no_button_and_no_route() {
    let page = start("no-voice", &[]);
    let token = page.token();
    let html = page.page().text();
    for word in ["mic", "<svg", "getUserMedia", "Recording", "/hear", "voice", "72px"] {
        assert!(!html.contains(word), "the page holds {word}");
    }
    assert_eq!(page.hear(&token, &a_sound(1000)).status, 404);
    assert_eq!(page.runs(), 0);
}

#[test]
fn with_a_hearing_script_the_page_holds_one_large_button_and_its_lines() {
    let page = start_hearing("voice-page", &[]);
    let html = page.page().text();
    assert_eq!(html.matches("id=\"mic\"").count(), 1);
    for word in ["<svg", "min-width: 72px", "min-height: 72px", "<footer class=\"voice\">", "\"mic field send\"", "\"field mic\" \"field send\""] {
        assert!(html.contains(word), "the page lacks {word}");
    }
    for word in ["Recording…", "Waiting for the text…", "Another voice: nothing written.", "refuses the microphone"] {
        assert!(html.contains(word), "the page lacks {word}");
    }
    for word in ["getUserMedia", "OfflineAudioContext(1, frames, 16000)", "setUint16(34, 16, true)", "MOST_MILLISECONDS = 60000"] {
        assert!(html.contains(word), "the page lacks {word}");
    }
    assert!(html.contains("field.value = field.value === \"\" ? text : field.value + \" \" + text"));
    for word in ["http:", "https:", "src=", "href=", "url(", "innerHTML", "outerHTML", "insertAdjacentHTML"] {
        assert!(!html.contains(word), "the page holds {word}");
    }
    let hearing = html.split("async function hearSound").nth(1).unwrap();
    assert!(!hearing.contains("say()") && !hearing.contains("\"/say\""), "the text heard is sent by itself");
}

/// The paths the page's script posts to, in the order they are written.
fn posted_paths(script: &str) -> Vec<&str> {
    script.split("post(\"").skip(1).map(|rest| &rest[..rest.find('"').unwrap()]).collect()
}

#[test]
fn while_it_records_the_page_shows_a_guess_heard_on_the_same_route_and_no_new_one() {
    let page = start_hearing("voice-guess", &[]);
    let html = page.page().text();
    assert!(html.contains("#heard .guess { color: var(--muted)"), "the guess has no lighter tone");
    assert!(html.contains("guessed.className = \"guess\""));
    for word in ["GUESS_EVERY_MILLISECONDS = 1500", "GUESS_LEAST_SECONDS = 1", "guessing !== null", "field.readOnly = true", "field.readOnly = false"] {
        assert!(html.contains(word), "the page lacks {word}");
    }
    let paths = posted_paths(&html);
    assert!(paths.iter().all(|p| ["/new", "/say", "/hear"].contains(p)), "{paths:?}");
    assert_eq!(paths.iter().filter(|p| **p == "/hear").count(), 2, "{paths:?}");
    assert_eq!(html.matches("fetch(").count(), 1);
    let mut headers: Vec<&str> = html.split("\"X-").skip(1).map(|rest| &rest[..rest.find('"').unwrap()]).collect();
    headers.sort_unstable();
    headers.dedup();
    assert_eq!(headers, ["Conversation", "First", "Page-Token"]);
    let guess = html.split("async function guessSound").nth(1).unwrap().split("async function startRecording").next().unwrap();
    assert!(!guess.contains("voiceSays") && !guess.contains("field.value ="), "a guess says or changes something");
    let hearing = html.split("async function hearSound").nth(1).unwrap();
    assert_eq!(hearing.matches("guessOff()").count(), 2, "the stop's answer does not take the guess's place");
    let stop = html.split("async function stopRecording").nth(1).unwrap().split("async function toWav").next().unwrap();
    assert!(stop.find("await guessing").unwrap() < stop.find("toWav(").unwrap(), "the stop does not wait for the guess");
    let plain = start("no-guess", &[]).page().text();
    assert!(!plain.contains("guess") && !plain.contains("heard"));
}

#[test]
fn a_sound_reaches_the_hearing_script_unchanged_and_its_text_comes_back() {
    let page = start_hearing("voice-heard", &[]);
    let token = page.token();
    let sound = a_sound(300_000);
    let answer = page.hear(&token, &sound);
    assert_eq!(answer.status, 200);
    assert_eq!(answer.text(), format!("heard 300000 bytes {:016x}", fnv(&sound)));
    assert_eq!(page.runs(), 1);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(std::fs::read_dir(&page.home).unwrap().count(), 0, "a file was written");
    let printed = page.printed.lock().unwrap().clone();
    assert_eq!(printed, vec!["GET / 200", "POST /hear 200"]);
}

#[test]
fn another_voice_a_failure_and_a_hearing_past_its_time_give_one_line_and_nothing_printed() {
    let page = start_hearing("voice-fail", &["--hear-seconds", "1"]);
    let token = page.token();
    let other = page.hear(&token, b"VOICE-OTHER and then some");
    assert_eq!(other.status, 422);
    assert_eq!(other.text(), "Another voice: nothing written.");
    let failed = page.hear(&token, b"VOICE-FAIL");
    assert_eq!(failed.status, 502);
    let since = Instant::now();
    let late = page.hear(&token, b"VOICE-SLEEP");
    assert!(since.elapsed() < Duration::from_secs(3), "stopped only after {:?}", since.elapsed());
    assert_eq!(late.status, 504);
    for answer in [&other, &failed, &late] {
        one_line(&answer.text());
        assert!(!answer.text().contains("SECRET") && !answer.text().contains("heard"));
    }
    assert_eq!(page.hear(&token, &a_sound(100)).status, 200);
    let id = page.conversation(&token);
    assert_eq!(page.say(&token, &id, true, "still here").status, 200);
}

#[test]
fn a_sound_over_its_size_is_refused_and_a_sentence_keeps_its_own() {
    let page = start_hearing("voice-size", &[]);
    let token = page.token();
    let over = page.hear(&token, &a_sound(4 * 1024 * 1024 + 1));
    assert_eq!(over.status, 413);
    one_line(&over.text());
    assert_eq!(page.runs(), 0);
    let just = page.hear(&token, &a_sound(4 * 1024 * 1024));
    assert_eq!(just.status, 200);
    assert!(just.text().starts_with("heard 4194304 bytes"));
    let id = page.conversation(&token);
    assert_eq!(page.say(&token, &id, true, &"a".repeat(64 * 1024 + 1)).status, 413);
    assert_eq!(page.hear(&token, b"").status, 400);
    assert_eq!(page.runs(), 1);
}

#[test]
fn a_sound_without_the_token_or_from_another_page_runs_nothing() {
    let page = start_hearing("voice-origin", &[]);
    let token = page.token();
    let host = page.address.to_string();
    let sound = a_sound(1000);
    let wrong = "0".repeat(64);
    let refused = [
        page.send_bytes(&host, "POST", "/hear", &[], &sound),
        page.send_bytes(&host, "POST", "/hear", &[("X-Page-Token", &wrong)], &sound),
        page.send_bytes(&host, "POST", "/hear", &[("X-Page-Token", &token), ("Origin", "http://evil.example")], &sound),
        page.send_bytes(&host, "POST", "/hear", &[("X-Page-Token", &token), ("Origin", "null")], &sound),
    ];
    for answer in refused {
        assert_eq!(answer.status, 403);
        one_line(&answer.text());
    }
    assert_eq!(page.runs(), 0);
    let own = format!("http://{host}");
    let from_page = page.send_bytes(&host, "POST", "/hear", &[("X-Page-Token", &token), ("Origin", &own)], &sound);
    assert_eq!(from_page.status, 200);
    let allowed = start_hearing("voice-origins", &["--origin", ALLOWED]);
    let token = allowed.token();
    let headers = |origin| [("X-Page-Token", token.clone()), ("Origin", String::from(origin))];
    for (origin, status) in [(ALLOWED, 200), ("http://evil.example", 403)] {
        let h = headers(origin);
        let h: Vec<(&str, &str)> = h.iter().map(|(n, v)| (*n, v.as_str())).collect();
        assert_eq!(allowed.send_bytes("anything", "POST", "/hear", &h, &sound).status, status, "{origin}");
    }
    assert_eq!(allowed.hear(&token, &sound).status, 403);
    assert_eq!(allowed.runs(), 1);
}

#[test]
fn a_second_sound_while_one_is_heard_is_refused_while_a_sentence_still_passes() {
    let page = Arc::new(start_hearing("voice-busy", &[]));
    let token = page.token();
    let id = page.conversation(&token);
    let (first_page, first_token) = (Arc::clone(&page), token.clone());
    let first = std::thread::spawn(move || first_page.hear(&first_token, b"VOICE-SLEEP").text());
    let since = Instant::now();
    while page.runs() == 0 {
        assert!(since.elapsed() < Duration::from_secs(20), "the first sound was never heard");
        std::thread::sleep(Duration::from_millis(20));
    }
    let second = page.hear(&token, &a_sound(100));
    assert_eq!(second.status, 409);
    one_line(&second.text());
    let sentence = page.say(&token, &id, true, "meanwhile");
    assert_eq!(sentence.status, 200);
    assert!(sentence.text().ends_with("input:meanwhile"));
    assert_eq!(page.runs(), 2);
    assert!(first.join().unwrap().starts_with("heard 11 bytes"));
}

#[test]
fn a_missing_hearing_script_stops_the_program_and_names_it() {
    let folder = fresh_folder("missing-hearing");
    let missing = folder.join("no-such-hearing");
    let output = Command::new(PROGRAM)
        .args(["--ask", SCRIPT, "--listen", "127.0.0.1:0", "--hear"])
        .arg(&missing)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(output.status.code().is_some_and(|c| c != 0));
    let said = String::from_utf8(output.stderr).unwrap();
    one_line(&said);
    assert!(said.contains(&missing.display().to_string()), "{said}");
    assert!(output.stdout.is_empty());
}

const ALLOWED: &str = "https://lorisse-vps.example.ts.net";

#[test]
fn with_origins_given_a_sentence_from_one_of_them_passes_whatever_its_host() {
    let page = start("origins-pass", &["--origin", "HTTPS://Lorisse-VPS.example.ts.net/", "--origin", "http://100.64.0.9:80"]);
    let token = page.token();
    let new = [("X-Page-Token", token.as_str()), ("Origin", "https://lorisse-vps.example.ts.net")];
    let made = page.send_as("127.0.0.1:8787", "POST", "/new", &new, "");
    assert_eq!(made.status, 200);
    let id = made.text();
    for (host, origin) in [("127.0.0.1:1", "https://LORISSE-vps.example.ts.net/"), ("anything", "http://100.64.0.9:80")] {
        let say = [("X-Page-Token", token.as_str()), ("Origin", origin), ("X-Conversation", &id), ("X-First", "yes")];
        let answer = page.send_as(host, "POST", "/say", &say, "hello");
        assert_eq!(answer.status, 200, "{host} {origin}");
        assert!(answer.text().ends_with("input:hello"));
    }
    assert_eq!(page.runs(), 2);
}

#[test]
fn with_origins_given_a_wrong_or_missing_origin_runs_nothing() {
    let page = start("origins-refuse", &["--origin", ALLOWED]);
    let token = page.token();
    let own = format!("http://{}", page.address);
    let made = page.send("POST", "/new", &[("X-Page-Token", &token), ("Origin", ALLOWED)], "");
    assert_eq!(made.status, 200);
    let id = made.text();
    for origin in [None, Some(own.as_str()), Some("https://evil.example"), Some("null"), Some("http://lorisse-vps.example.ts.net")] {
        let mut say = vec![("X-Page-Token", token.as_str()), ("X-Conversation", &id), ("X-First", "yes")];
        let mut new = vec![("X-Page-Token", token.as_str())];
        if let Some(origin) = origin {
            say.push(("Origin", origin));
            new.push(("Origin", origin));
        }
        let host = "lorisse-vps.example.ts.net";
        assert_eq!(page.send_as(host, "POST", "/say", &say, "hello").status, 403, "{origin:?}");
        assert_eq!(page.send_as(host, "POST", "/new", &new, "").status, 403, "{origin:?}");
    }
    let tokenless = [("X-Conversation", id.as_str()), ("X-First", "yes"), ("Origin", ALLOWED)];
    assert_eq!(page.send("POST", "/say", &tokenless, "hello").status, 403);
    assert_eq!(page.runs(), 0);
}

#[test]
fn with_origins_given_the_page_is_served_under_their_names_and_the_address_only() {
    let page = start("origins-host", &["--origin", ALLOWED]);
    let own = page.page();
    assert_eq!(own.status, 200);
    assert!(own.text().contains("name=\"page-token\""));
    let token = page.token();
    let allowed = page.send_as("lorisse-vps.example.ts.net", "GET", "/", &[], "");
    assert_eq!(allowed.status, 200);
    let proxied = page.send_as("127.0.0.1:9", "GET", "/", &[("X-Forwarded-Host", "lorisse-vps.example.ts.net")], "");
    assert_eq!(proxied.status, 200);
    let refused = [
        page.send_as("evil.example", "GET", "/", &[], ""),
        page.send_as("evil.example:8787", "GET", "/", &[], ""),
        page.send_as("127.0.0.1:9", "GET", "/", &[], ""),
        page.send_as("", "GET", "/", &[], ""),
        page.send("GET", "/", &[("X-Forwarded-Host", "evil.example")], ""),
    ];
    for answer in refused {
        assert_eq!(answer.status, 404);
        assert!(!answer.text().contains(&token));
        assert!(!answer.text().contains("page-token"));
    }
}

#[test]
fn any_other_request_gets_not_found_and_runs_nothing() {
    let page = start("other", &[]);
    let token = page.token();
    let id = page.conversation(&token);
    let headers = [("X-Page-Token", token.as_str()), ("X-Conversation", &id), ("X-First", "yes")];
    for (method, path) in [
        ("GET", "/nothing"),
        ("GET", "/index.html"),
        ("GET", "/say"),
        ("GET", "/new"),
        ("POST", "/"),
        ("PUT", "/say"),
        ("DELETE", "/"),
        ("OPTIONS", "/say"),
        ("HEAD", "/"),
        ("POST", "/say/"),
        ("POST", "//say"),
    ] {
        let answer = page.send(method, path, &headers, "hello");
        assert_eq!(answer.status, 404, "{method} {path}");
    }
    assert_eq!(page.runs(), 0);
}

#[test]
fn a_request_over_the_size_is_refused_and_runs_nothing() {
    let page = start("size", &[]);
    let token = page.token();
    let id = page.conversation(&token);
    let over = "a".repeat(64 * 1024 + 1);
    let answer = page.say(&token, &id, true, &over);
    assert_eq!(answer.status, 413);
    one_line(&answer.text());
    assert_eq!(page.runs(), 0);
    let mut head = String::from("GET / HTTP/1.1\r\n");
    for n in 0..1000 {
        head.push_str(&format!("X-Long-{n}: {}\r\n", "b".repeat(20)));
    }
    head.push_str("\r\n");
    assert_eq!(exchange(page.address, head.as_bytes()).status, 413);
    let just = "a".repeat(64 * 1024);
    let taken = page.say(&token, &id, true, &just);
    assert_eq!(taken.status, 200);
    assert!(taken.text().ends_with(&just));
}

#[test]
fn a_malformed_request_gets_400_and_the_program_goes_on() {
    let page = start("malformed", &[]);
    let bad: [&[u8]; 6] = [
        b"garbage\r\n\r\n",
        b"GET /\r\n\r\n",
        b"GET / HTTP/1.1\r\nContent-Length: x\r\n\r\n",
        b"POST /say HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
        b"GET / HTTP/1.1\r\nno colon\r\n\r\n",
        b"\xff\xfe / HTTP/1.1\r\n\r\n",
    ];
    for raw in bad {
        assert_eq!(exchange(page.address, raw).status, 400, "{:?}", String::from_utf8_lossy(raw));
    }
    let mut cut = TcpStream::connect(page.address).unwrap();
    cut.write_all(b"POST /say HTTP/1.1\r\nContent-Length: 50\r\n\r\nshort").unwrap();
    drop(cut);
    assert_eq!(page.page().status, 200);
    assert_eq!(page.runs(), 0);
}

#[test]
fn nothing_is_written_and_no_sentence_nor_answer_is_printed() {
    let page = start("keeps", &[]);
    let token = page.token();
    let id = page.conversation(&token);
    assert_eq!(page.say(&token, &id, true, "MARK-SENTENCE-7731").status, 200);
    assert_eq!(page.say(&token, &id, false, "fail").status, 502);
    assert_eq!(page.send("GET", "/nothing", &[], "").status, 404);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(std::fs::read_dir(&page.home).unwrap().count(), 0, "a file was written");
    let printed = page.printed.lock().unwrap().clone();
    assert_eq!(printed.len(), 5, "{printed:?}");
    for line in &printed {
        assert!(!line.contains("MARK") && !line.contains("SECRET") && !line.contains("input"), "{line}");
        let words: Vec<&str> = line.split(' ').collect();
        assert_eq!(words.len(), 3, "{line}");
        assert!(words[2].len() == 3 && words[2].bytes().all(|b| b.is_ascii_digit()), "{line}");
    }
    assert_eq!(printed[2], "POST /say 200");
    assert_eq!(printed[3], "POST /say 502");
}

#[test]
fn a_missing_script_stops_the_program_and_names_it() {
    let folder = fresh_folder("missing");
    let missing = folder.join("no-such-script");
    for given in [missing.as_path(), folder.as_path()] {
        let output = Command::new(PROGRAM)
            .arg("--ask")
            .arg(given)
            .args(["--listen", "127.0.0.1:0"])
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.status.code().is_some_and(|c| c != 0));
        let said = String::from_utf8(output.stderr).unwrap();
        one_line(&said);
        assert!(said.contains(&given.display().to_string()), "{said}");
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn an_empty_sentence_runs_nothing() {
    let page = start("empty", &[]);
    let token = page.token();
    let id = page.conversation(&token);
    for sentence in ["", "   ", "\n\t \n"] {
        let answer = page.say(&token, &id, true, sentence);
        assert_eq!(answer.status, 400);
        one_line(&answer.text());
    }
    assert_eq!(page.runs(), 0);
    let html = page.page().text();
    assert!(html.contains("sentence.trim() === \"\""));
}

#[test]
fn while_a_sentence_runs_the_page_turns_its_field_off_and_says_the_agent_is_answering() {
    let page = start("waiting", &[]);
    let html = page.page().text();
    assert!(html.contains("The agent is answering"));
    assert!(html.contains("field.disabled = on"));
    assert!(html.contains("event.key === \"Enter\" && !event.shiftKey"));
}
