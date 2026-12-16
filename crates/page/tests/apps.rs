//! A folder of apps as a browser meets it: the program started on a free port with
//! a folder the test builds, its home, views, data and sentences spoken to in HTTP.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const PROGRAM: &str = env!("CARGO_BIN_EXE_lorisse-page");
const SCRIPT: &str = env!("CARGO_BIN_EXE_page-test-script");

fn fresh_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("apps-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn write(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

/// Two apps and a folder that is not one: `cave` (a line, a button, a relative
/// script, one second), `notes` (a line, no button), `stray` (no declaration).
fn two_apps(name: &str) -> PathBuf {
    let apps = fresh_folder(&format!("{name}-folder"));
    let runner = apps.join("cave/runner").join(format!("ask{}", std::env::consts::EXE_SUFFIX));
    std::fs::create_dir_all(runner.parent().unwrap()).unwrap();
    std::fs::copy(SCRIPT, &runner).unwrap();
    let relative = format!("runner/ask{}", std::env::consts::EXE_SUFFIX);
    let cave = format!(
        "# the cellar\n\ntitle: \"La <cave>\"\nask: {relative}\nhear: {SCRIPT}\nseconds: 1\nsee: wines\nwrite: data\nmodules: wines\n"
    );
    write(&apps.join("cave/app.yaml"), cave.as_bytes());
    write(&apps.join("cave/view/index.html"), b"<!doctype html><title>cave</title><script src=\"/_lorisse/talk.js\"></script>");
    write(&apps.join("cave/view/style.css"), b"body { color: red; }");
    write(&apps.join("cave/view/sub/index.html"), b"SUB-INDEX");
    write(&apps.join("cave/view/pic.png"), &(0..=255u8).collect::<Vec<u8>>());
    write(&apps.join("cave/view/blob.bin"), b"BYTES");
    write(&apps.join("cave/data/wines.json"), b"{\"wines\":1}");
    write(&apps.join("cave/SECRET-APP.txt"), b"SECRET-APP");
    write(&apps.join("notes/app.yaml"), format!("title: Notes\nask: {SCRIPT}\n").as_bytes());
    write(&apps.join("notes/view/index.html"), b"NOTES-VIEW");
    write(&apps.join("stray/view/index.html"), b"STRAY-VIEW");
    write(&apps.join("SECRET-ROOT.txt"), b"SECRET-ROOT");
    apps
}

struct Running {
    child: Child,
    address: SocketAddr,
    started: Vec<String>,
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

fn start(name: &str, apps: &Path, extra: &[&str]) -> Running {
    let runs = fresh_folder(&format!("{name}-runs"));
    let home = fresh_folder(&format!("{name}-home"));
    let mut child = Command::new(PROGRAM)
        .arg("--apps")
        .arg(apps)
        .args(["--listen", "127.0.0.1:0"])
        .args(extra)
        .env("PAGE_TEST_RUNS", &runs)
        .current_dir(&home)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut started = Vec::new();
    let address = loop {
        let line = lines.next().expect("the program printed no address").unwrap();
        if let Some(address) = line.strip_prefix("listening on http://") {
            break address.parse().unwrap();
        }
        started.push(line);
    };
    let printed = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&printed);
    std::thread::spawn(move || {
        for line in lines.map_while(Result::ok) {
            keep.lock().unwrap().push(line);
        }
    });
    Running { child, address, started, printed, runs, home }
}

struct Answer {
    status: u16,
    head: String,
    body: Vec<u8>,
}

impl Answer {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    fn header(&self, name: &str) -> Option<String> {
        self.head.split("\r\n").skip(1).find_map(|line| {
            let (n, v) = line.split_once(':')?;
            n.eq_ignore_ascii_case(name).then(|| v.trim().to_string())
        })
    }
}

impl Running {
    fn send_as(&self, host: &str, method: &str, path: &str, headers: &[(&str, &str)], body: &[u8]) -> Answer {
        let mut raw = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nContent-Length: {}\r\n", body.len());
        for (name, value) in headers {
            raw.push_str(&format!("{name}: {value}\r\n"));
        }
        raw.push_str("\r\n");
        let mut raw = raw.into_bytes();
        raw.extend_from_slice(body);
        let mut stream = TcpStream::connect(self.address).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
        let _ = stream.write_all(&raw);
        let mut all = Vec::new();
        let _ = stream.read_to_end(&mut all);
        let split = all.windows(4).position(|w| w == b"\r\n\r\n").expect("an answer with a head");
        let head = String::from_utf8(all[..split].to_vec()).unwrap();
        let status = head[9..12].parse().unwrap();
        Answer { status, head, body: all[split + 4..].to_vec() }
    }

    fn send(&self, method: &str, path: &str, headers: &[(&str, &str)], body: &[u8]) -> Answer {
        self.send_as(&self.address.to_string(), method, path, headers, body)
    }

    fn get(&self, path: &str) -> Answer {
        self.send("GET", path, &[], b"")
    }

    /// A page of this program's own, as a `Referer` names it.
    fn from(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }

    /// What the included script learns, asked from the app's own view.
    fn talk(&self, app: &str) -> Answer {
        self.send("GET", &format!("/{app}/_talk"), &[("Referer", &self.from(&format!("/{app}/")))], b"")
    }

    fn token(&self, app: &str) -> String {
        let text = self.talk(app).text();
        let from = text.find("\"token\":\"").unwrap() + 9;
        text[from..from + 64].to_string()
    }

    /// A POST to `/<app>/<what>` with a token, a `Referer` and the page's own origin.
    fn post(&self, app: &str, what: &str, token: &str, referer: &str, extra: &[(&str, &str)], body: &[u8]) -> Answer {
        let origin = format!("http://{}", self.address);
        let mut headers = vec![("X-Page-Token", token), ("Referer", referer), ("Origin", origin.as_str())];
        headers.extend_from_slice(extra);
        self.send("POST", &format!("/{app}/{what}"), &headers, body)
    }

    fn conversation(&self, app: &str, token: &str) -> String {
        let answer = self.post(app, "new", token, &self.from(&format!("/{app}/")), &[], b"");
        assert_eq!(answer.status, 200, "{}", answer.text());
        answer.text()
    }

    fn ask(&self, app: &str, token: &str, id: &str, sentence: &str) -> Answer {
        let extra = [("X-Conversation", id), ("X-First", "yes")];
        self.post(app, "ask", token, &self.from(&format!("/{app}/")), &extra, sentence.as_bytes())
    }

    fn runs(&self) -> usize {
        std::fs::read_dir(&self.runs).unwrap().count()
    }
}

fn one_line(text: &str) {
    assert!(!text.trim().is_empty() && !text.trim().contains('\n'), "not one line: {text:?}");
}

#[test]
fn the_home_lists_each_app_by_its_title_and_nothing_of_a_folder_that_is_not_one() {
    let site = start("home", &two_apps("home"), &["--title", "Mes <apps>"]);
    assert_eq!(site.started, vec!["app cave served at /cave/", "app notes served at /notes/"]);
    let home = site.get("/");
    assert_eq!(home.status, 200);
    assert!(home.header("content-type").unwrap().starts_with("text/html"));
    let html = home.text();
    assert!(html.contains("<h1>Mes &lt;apps&gt;</h1>"));
    assert!(html.contains("<a href=\"/cave/\">La &lt;cave&gt;</a>"));
    assert!(html.contains("<a href=\"/notes/\">Notes</a>"));
    assert_eq!(html.matches("<a ").count(), 2);
    assert!(!html.contains("stray") && !html.contains("<script"));
    assert_eq!(site.get("/stray/").status, 404);
    assert_eq!(site.get("/notes/").text(), "NOTES-VIEW");
}

#[test]
fn a_view_and_its_data_come_back_as_they_are_and_the_data_as_it_is_now() {
    let apps = two_apps("files");
    let site = start("files", &apps, &[]);
    let index = site.get("/cave/");
    assert_eq!(index.status, 200);
    assert!(index.text().contains("/_lorisse/talk.js"));
    assert_eq!(site.get("/cave/index.html").body, index.body);
    for (path, kind) in [
        ("/cave/style.css", "text/css"),
        ("/cave/pic.png", "image/png"),
        ("/cave/blob.bin", "application/octet-stream"),
        ("/cave/data/wines.json", "application/json"),
    ] {
        assert!(site.get(path).header("content-type").unwrap().starts_with(kind), "{path}");
    }
    assert_eq!(site.get("/cave/pic.png").body, (0..=255u8).collect::<Vec<u8>>());
    assert_eq!(site.get("/cave/sub/").text(), "SUB-INDEX");
    assert_eq!(site.get("/cave/style.css?v=2").text(), "body { color: red; }");
    let data = site.get("/cave/data/wines.json");
    assert_eq!(data.text(), "{\"wines\":1}");
    assert_eq!(data.header("cache-control").as_deref(), Some("no-store"));
    std::fs::write(apps.join("cave/data/wines.json"), b"{\"wines\":2}").unwrap();
    assert_eq!(site.get("/cave/data/wines.json").text(), "{\"wines\":2}");
    assert_eq!(std::fs::read(apps.join("cave/data/wines.json")).unwrap(), b"{\"wines\":2}");
    for missing in ["/cave/none.html", "/cave", "/cave/data/none.json", "/nobody/", "/_lorisse/other.js"] {
        assert_eq!(site.get(missing).status, 404, "{missing}");
    }
}

#[test]
fn a_path_that_leaves_the_view_or_the_data_is_not_found() {
    let apps = two_apps("leave");
    let secret = apps.join("SECRET-ROOT.txt");
    let absolute = secret.display().to_string().replace('\\', "/");
    let link = apps.join("cave/view/link.txt");
    let linked = make_link(&secret, &link);
    let site = start("leave", &apps, &[]);
    let mut paths = vec![
        "/cave/../SECRET-ROOT.txt".to_string(),
        "/cave/../cave/SECRET-APP.txt".to_string(),
        "/cave/%2e%2e/SECRET-APP.txt".to_string(),
        "/cave/%2E%2E%2FSECRET-APP.txt".to_string(),
        "/cave/data/../SECRET-APP.txt".to_string(),
        "/cave/data/%2e%2e/SECRET-APP.txt".to_string(),
        "/cave/data/..%5cSECRET-APP.txt".to_string(),
        "/cave/..\\SECRET-APP.txt".to_string(),
        "/cave/sub/../../SECRET-APP.txt".to_string(),
        "/cave//SECRET-APP.txt".to_string(),
        format!("/cave/{absolute}"),
        format!("/cave//{absolute}"),
        format!("/cave/data/{absolute}"),
        "/cave/%2F..%2FSECRET-APP.txt".to_string(),
        "/cave/C:%5cWindows%5cwin.ini".to_string(),
        "/cave/link.txt".to_string(),
    ];
    paths.push("/cave/app.yaml".to_string());
    for path in &paths {
        let answer = site.get(path);
        assert_eq!(answer.status, 404, "{path}");
        assert!(!answer.text().contains("SECRET"), "{path}");
    }
    if !linked {
        println!("skipped the link: this machine does not let the test make one");
    }
}

#[cfg(unix)]
fn make_link(target: &Path, link: &Path) -> bool {
    std::os::unix::fs::symlink(target, link).is_ok()
}

#[cfg(windows)]
fn make_link(target: &Path, link: &Path) -> bool {
    std::os::windows::fs::symlink_file(target, link).is_ok()
}

#[test]
fn a_view_gets_the_line_and_the_voice_by_one_script_and_each_app_its_own_scripts() {
    let apps = two_apps("talk");
    write(&apps.join("plain/app.yaml"), b"title: Plain\n");
    write(&apps.join("plain/view/index.html"), b"PLAIN");
    let site = start("talk", &apps, &[]);
    let script = site.get("/_lorisse/talk.js");
    assert_eq!(script.status, 200);
    assert!(script.header("content-type").unwrap().starts_with("text/javascript"));
    let js = script.text();
    for word in ["/_talk", "/_lorisse/talk.css", "\"/ask\"", "\"/hear\"", "\"/new\"", ".textContent = text", "New conversation", "getUserMedia", "MOST_MILLISECONDS = 60000", "lorisse-talk"] {
        assert!(js.contains(word), "the script lacks {word}");
    }
    for word in ["innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "eval("] {
        assert!(!js.contains(word), "the script holds {word}");
    }
    let style = site.get("/_lorisse/talk.css");
    assert!(style.header("content-type").unwrap().starts_with("text/css"));
    assert!(style.text().contains("#lorisse-talk .cb-eye { position: relative; display: block; width: 72px; height: 72px;"));
    for (app, line, button) in [("cave", true, true), ("notes", true, false), ("plain", false, false)] {
        let talk = site.talk(app);
        assert_eq!(talk.status, 200, "{app}");
        assert!(talk.header("content-type").unwrap().starts_with("application/json"));
        let text = talk.text();
        assert!(text.contains(&format!("\"line\":{line}")) && text.contains(&format!("\"button\":{button}")), "{app}: {text}");
    }
    let cave = site.token("cave");
    let notes = site.token("notes");
    assert_ne!(cave, notes);
    let id = site.conversation("cave", &cave);
    assert_eq!(site.ask("cave", &cave, &id, "bonjour").text(), format!("argc:2\narg:new\narg:{id}\ninput:bonjour"));
    assert_eq!(site.ask("cave", &cave, &id, "sleep 3").status, 504, "cave's own time, one second");
    let note = site.conversation("notes", &notes);
    assert_eq!(site.ask("notes", &notes, &note, "sleep 2").text(), "slept");
    let sound = b"RIFF-a-sound";
    let heard = site.post("cave", "hear", &cave, &site.from("/cave/"), &[], sound);
    assert_eq!(heard.status, 200);
    assert!(heard.text().starts_with("heard 12 bytes"));
    let before = site.runs();
    assert_eq!(site.post("notes", "hear", &notes, &site.from("/notes/"), &[], sound).status, 404);
    assert_eq!(site.post("plain", "new", "", &site.from("/plain/"), &[], b"").status, 404);
    assert_eq!(site.post("plain", "ask", "", &site.from("/plain/"), &[], b"hello").status, 404);
    assert_eq!(site.runs(), before);
}

#[test]
fn while_it_records_a_view_shows_a_guess_heard_on_the_same_route_and_no_new_one() {
    let site = start("guess", &two_apps("guess"), &[]);
    let js = site.get("/_lorisse/talk.js").text();
    let css = site.get("/_lorisse/talk.css").text();
    assert!(css.contains("#lorisse-talk .lt-guess { color: var(--lt-muted)"), "the guess has no lighter tone");
    assert!(js.contains("made(\"span\", \"lt-guess\")"));
    for word in ["GUESS_EVERY_MILLISECONDS = 1500", "GUESS_LEAST_SECONDS = 1", "guessing !== null", "field.readOnly = true", "field.readOnly = false"] {
        assert!(js.contains(word), "the script lacks {word}");
    }
    let paths: Vec<&str> = js.split("post(\"").skip(1).map(|rest| &rest[..rest.find('"').unwrap()]).collect();
    assert!(paths.iter().all(|p| ["/new", "/ask", "/hear"].contains(p)), "{paths:?}");
    assert_eq!(paths.iter().filter(|p| **p == "/hear").count(), 2, "{paths:?}");
    assert_eq!(js.matches("fetch(").count(), 2);
    let mut headers: Vec<&str> = js.split("\"X-").skip(1).map(|rest| &rest[..rest.find('"').unwrap()]).collect();
    headers.sort_unstable();
    headers.dedup();
    assert_eq!(headers, ["Conversation", "First", "Page-Token"]);
    let guess = js.split("async function guessSound").nth(1).unwrap().split("async function startRecording").next().unwrap();
    assert!(!guess.contains("voiceSays") && !guess.contains("field.value ="), "a guess says or changes something");
    let hearing = js.split("async function hearSound").nth(1).unwrap();
    assert_eq!(hearing.matches("guessOff()").count(), 2, "the stop's answer does not take the guess's place");
    let stop = js.split("async function stopRecording").nth(1).unwrap().split("async function toWav").next().unwrap();
    assert!(stop.find("await guessing").unwrap() < stop.find("toWav(").unwrap(), "the stop does not wait for the guess");
}

#[test]
fn a_sentence_for_an_app_is_taken_from_its_own_view_only() {
    let site = start("own", &two_apps("own"), &[]);
    let cave = site.token("cave");
    let notes = site.token("notes");
    let id = site.conversation("cave", &cave);
    let note = site.conversation("notes", &notes);
    let own = site.from("/cave/");
    let say = |token: &str, referer: Option<&str>, id: &str| {
        let mut headers = vec![("X-Page-Token", token), ("X-Conversation", id), ("X-First", "yes")];
        if let Some(referer) = referer {
            headers.push(("Referer", referer));
        }
        site.send("POST", "/cave/ask", &headers, b"hello")
    };
    let home = site.from("/");
    let other = site.from("/notes/");
    let climbing = site.from("/cave/../notes/");
    let refused = [
        say(&notes, Some(&own), &id),
        say(&cave, Some(&home), &id),
        say(&cave, Some(&other), &id),
        say(&cave, Some(&climbing), &id),
        say(&cave, Some("http://evil.example/cave/"), &id),
        say(&cave, None, &id),
        say(&cave, Some(&own), &note),
        site.post("cave", "new", &cave, &other, &[], b""),
        site.post("cave", "hear", &cave, &home, &[], b"RIFF"),
        site.post("cave", "hear", &notes, &own, &[], b"RIFF"),
        site.send("POST", "/cave/ask", &[("X-Page-Token", &cave), ("Referer", &own), ("Origin", "http://evil.example"), ("X-Conversation", &id), ("X-First", "yes")], b"hello"),
    ];
    for answer in refused {
        assert_eq!(answer.status, 403);
        one_line(&answer.text());
    }
    for referer in [None, Some(home.as_str()), Some(other.as_str())] {
        let headers: Vec<(&str, &str)> = referer.map(|r| ("Referer", r)).into_iter().collect();
        let talk = site.send("GET", "/cave/_talk", &headers, b"");
        assert_eq!(talk.status, 403, "{referer:?}");
        assert!(!talk.text().contains(&cave));
    }
    assert_eq!(site.runs(), 0);
    assert_eq!(say(&cave, Some(&site.from("/cave/sub/page.html?x=1")), &id).status, 200);
    assert_eq!(site.runs(), 1);
}

#[test]
fn with_origins_given_the_apps_answer_under_their_names_only() {
    let allowed = "https://lorisse-vps.example.ts.net";
    let site = start("origins", &two_apps("origins"), &["--origin", allowed]);
    let host = "lorisse-vps.example.ts.net";
    let referer = format!("{allowed}/cave/");
    assert_eq!(site.send_as(host, "GET", "/", &[], b"").status, 200);
    assert_eq!(site.send_as(host, "GET", "/cave/", &[], b"").status, 200);
    let talk = site.send_as(host, "GET", "/cave/_talk", &[("Referer", &referer)], b"");
    assert_eq!(talk.status, 200);
    for path in ["/", "/cave/", "/cave/data/wines.json", "/cave/_talk"] {
        let answer = site.send_as("evil.example", "GET", path, &[("Referer", &referer)], b"");
        assert_eq!(answer.status, 404, "{path}");
    }
    let from_own_address = site.send_as(host, "GET", "/cave/_talk", &[("Referer", &site.from("/cave/"))], b"");
    assert_eq!(from_own_address.status, 403);
}

#[test]
fn an_app_answering_does_not_hold_another_back() {
    let apps = two_apps("turns");
    write(&apps.join("cave/app.yaml"), format!("title: Cave\nask: {SCRIPT}\n").as_bytes());
    let site = Arc::new(start("turns", &apps, &[]));
    let cave = site.token("cave");
    let notes = site.token("notes");
    let id = site.conversation("cave", &cave);
    let note = site.conversation("notes", &notes);
    let (first_site, first_token, first_id) = (Arc::clone(&site), cave.clone(), id.clone());
    let first = std::thread::spawn(move || first_site.ask("cave", &first_token, &first_id, "sleep 3").text());
    let since = Instant::now();
    while site.runs() == 0 {
        assert!(since.elapsed() < Duration::from_secs(20), "the first sentence never ran");
        std::thread::sleep(Duration::from_millis(20));
    }
    let meanwhile = Instant::now();
    let other = site.ask("notes", &notes, &note, "meanwhile");
    assert_eq!(other.status, 200);
    assert!(other.text().ends_with("input:meanwhile"));
    assert!(meanwhile.elapsed() < Duration::from_secs(2), "held back {:?}", meanwhile.elapsed());
    let second = site.ask("cave", &cave, &id, "again");
    assert_eq!(second.status, 409);
    one_line(&second.text());
    assert_eq!(first.join().unwrap(), "slept");
    assert_eq!(site.runs(), 2);
}

#[test]
fn a_broken_declaration_leaves_its_app_out_says_why_and_the_others_are_served() {
    let apps = fresh_folder("broken-folder");
    write(&apps.join("cave/app.yaml"), format!("title: Cave\nask: {SCRIPT}\n").as_bytes());
    write(&apps.join("cave/view/index.html"), b"CAVE");
    let no_hearing = format!("title: T\nask: {SCRIPT}\nhear: no/such/hearing\n");
    for (name, text) in [
        ("unknown-key", "title: T\ncolour: red\n"),
        ("no-title", "see: wines\n"),
        ("not-a-line", "title: T\n- a list\n"),
        ("no-script", "title: T\nask: nowhere.sh\n"),
        ("no-hearing", no_hearing.as_str()),
        ("zero-seconds", "title: T\nseconds: 0\n"),
        ("Bad_Name", "title: T\n"),
    ] {
        write(&apps.join(name).join("app.yaml"), text.as_bytes());
        write(&apps.join(name).join("view/index.html"), name.as_bytes());
    }
    let site = start("broken", &apps, &[]);
    assert_eq!(site.started.len(), 8, "{:?}", site.started);
    assert!(site.started.contains(&"app cave served at /cave/".to_string()));
    for (name, why) in [
        ("unknown-key", "unknown key colour"),
        ("no-title", "no title"),
        ("not-a-line", "line 2 is not `key: value`"),
        ("no-script", "nowhere.sh"),
        ("no-hearing", "no/such/hearing"),
        ("zero-seconds", "seconds takes"),
        ("Bad_Name", "a name is"),
    ] {
        let line = site.started.iter().find(|l| l.starts_with(&format!("app {name} left out: "))).expect(name);
        assert!(line.contains(why), "{line}");
        assert_eq!(site.get(&format!("/{name}/")).status, 404, "{name}");
    }
    assert_eq!(site.get("/cave/").text(), "CAVE");
    write(&apps.join("cave/app.yaml"), b"title: Changed\n");
    write(&apps.join("no-title/app.yaml"), b"title: Fixed\n");
    let home = site.get("/").text();
    assert!(home.contains(">Cave</a>") && !home.contains("Changed") && !home.contains("Fixed"));
    assert_eq!(home.matches("<a ").count(), 1);
    let token = site.token("cave");
    let id = site.conversation("cave", &token);
    assert_eq!(site.ask("cave", &token, &id, "still").status, 200);
}

#[test]
fn the_home_and_every_view_tell_the_browser_to_refuse_other_addresses() {
    let site = start("policy", &two_apps("policy"), &[]);
    for path in ["/", "/cave/", "/cave/style.css", "/cave/pic.png", "/cave/data/wines.json", "/notes/"] {
        let answer = site.get(path);
        assert_eq!(answer.status, 200, "{path}");
        let policy = answer.header("content-security-policy").expect(path);
        for part in ["default-src 'self'", "connect-src 'self'", "img-src 'self' data: blob:", "font-src 'self' data: blob:", "script-src 'self' 'unsafe-inline'", "style-src 'self' 'unsafe-inline'"] {
            assert!(policy.contains(part), "{path}: {policy}");
        }
        for word in ["http", "*", "unsafe-eval"] {
            assert!(!policy.contains(word), "{path}: {policy}");
        }
        assert_eq!(answer.header("x-content-type-options").as_deref(), Some("nosniff"));
        assert_eq!(answer.header("cache-control").as_deref(), Some("no-store"));
        assert_eq!(answer.header("connection").as_deref(), Some("close"));
    }
}

#[test]
fn a_folder_of_apps_and_a_script_both_named_do_not_start_and_it_says_to_choose() {
    let apps = fresh_folder("both");
    let output = Command::new(PROGRAM)
        .args(["--ask", SCRIPT, "--listen", "127.0.0.1:0", "--apps"])
        .arg(&apps)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(output.status.code().is_some_and(|c| c != 0));
    let said = String::from_utf8(output.stderr).unwrap();
    one_line(&said);
    assert!(said.contains("choose"), "{said}");
    assert!(output.stdout.is_empty());
}

#[test]
fn a_folder_with_no_app_starts_and_its_home_says_there_is_none() {
    let apps = fresh_folder("empty-folder");
    write(&apps.join("stray/view/index.html"), b"STRAY");
    let site = start("empty", &apps, &[]);
    assert!(site.started.is_empty(), "{:?}", site.started);
    let home = site.get("/");
    assert_eq!(home.status, 200);
    assert!(home.text().contains("No app yet."));
    assert!(!home.text().contains("<a "));
}

#[test]
fn a_home_named_sends_the_root_to_its_app_which_stays_under_its_name() {
    let site = start("homed", &two_apps("homed"), &["--home", "cave", "--title", "Mes apps"]);
    let root = site.get("/");
    assert_eq!(root.status, 302);
    assert_eq!(root.header("location").as_deref(), Some("/cave/"));
    assert_eq!(root.header("cache-control").as_deref(), Some("no-store"));
    let text = root.text();
    assert!(!text.contains("<a ") && !text.contains("Mes apps") && !text.contains("Notes"), "{text}");
    let view = site.get("/cave/");
    assert_eq!(view.status, 200);
    assert!(view.text().contains("/_lorisse/talk.js"));
    assert_eq!(site.get("/cave/style.css").text(), "body { color: red; }");
    assert_eq!(site.get("/notes/").text(), "NOTES-VIEW");
    assert_eq!(site.talk("cave").status, 200);
    let allowed = "https://lorisse-vps.example.ts.net";
    let guarded = start("homed-origin", &two_apps("homed-origin"), &["--home", "notes", "--origin", allowed]);
    let under_its_name = guarded.send_as("lorisse-vps.example.ts.net", "GET", "/", &[], b"");
    assert_eq!(under_its_name.header("location").as_deref(), Some("/notes/"));
    assert_eq!(guarded.send_as("evil.example", "GET", "/", &[], b"").status, 404);
}

/// The program started with this line; it must stop at once, one line on its error output.
fn does_not_start(words: &[&str]) -> String {
    let output = Command::new(PROGRAM).args(words).args(["--listen", "127.0.0.1:0"]).stdin(Stdio::null()).output().unwrap();
    assert!(output.status.code().is_some_and(|c| c != 0), "{words:?}");
    assert!(output.stdout.is_empty(), "{words:?}");
    let said = String::from_utf8(output.stderr).unwrap();
    one_line(&said);
    said
}

#[test]
fn a_home_that_is_not_an_app_served_or_without_apps_does_not_start() {
    let apps = two_apps("no-home");
    write(&apps.join("broken/app.yaml"), b"colour: red\n");
    let folder = apps.display().to_string();
    for home in ["stray", "nobody", "broken", "Cave", "_lorisse"] {
        let said = does_not_start(&["--apps", &folder, "--home", home]);
        assert!(said.contains("--home") && said.contains(home), "{home}: {said}");
    }
    assert!(does_not_start(&["--apps", &folder, "--home", "broken"]).contains("unknown key colour"));
    let alone = does_not_start(&["--ask", SCRIPT, "--home", "cave"]);
    assert!(alone.contains("--apps"), "{alone}");
}

#[test]
fn the_list_of_apps_names_each_app_served_by_its_title_and_nothing_else() {
    let apps = two_apps("list");
    write(&apps.join("broken/app.yaml"), b"title: Broken\ncolour: red\n");
    write(&apps.join("broken/view/index.html"), b"BROKEN");
    let site = start("list", &apps, &[]);
    let list = site.get("/_lorisse/apps.json");
    assert_eq!(list.status, 200);
    assert!(list.header("content-type").unwrap().starts_with("application/json"));
    for (name, value) in [("cache-control", "no-store"), ("x-content-type-options", "nosniff"), ("connection", "close")] {
        assert_eq!(list.header(name).as_deref(), Some(value), "{name}");
    }
    let text = list.text();
    assert_eq!(text, "[{\"name\":\"cave\",\"title\":\"La \\u003ccave\\u003e\"},{\"name\":\"notes\",\"title\":\"Notes\"}]");
    assert!(!text.contains("stray") && !text.contains("roken") && !text.contains("runner"));
    let keys: Vec<&str> = text.split("\":").map(|before| before.rsplit('"').next().unwrap()).collect();
    assert_eq!(keys[..keys.len() - 1], ["name", "title", "name", "title"]);
    assert_eq!(site.get("/_lorisse/apps.json?x=1").text(), text);
    let allowed = "https://lorisse-vps.example.ts.net";
    let guarded = start("list-origin", &two_apps("list-origin"), &["--origin", allowed]);
    assert_eq!(guarded.send_as("lorisse-vps.example.ts.net", "GET", "/_lorisse/apps.json", &[], b"").status, 200);
    assert_eq!(guarded.send_as("evil.example", "GET", "/_lorisse/apps.json", &[], b"").status, 404);
}

#[test]
fn an_answer_writes_itself_the_conversation_opens_and_the_part_stays_at_the_bottom() {
    let site = start("writes", &two_apps("writes"), &[]);
    let js = site.get("/_lorisse/talk.js").text();
    let css = site.get("/_lorisse/talk.css").text();
    for word in [
        "WRITE_LETTERS = 2",
        "WRITE_EVERY_MILLISECONDS = 24",
        "setInterval(step, WRITE_EVERY_MILLISECONDS)",
        "\"(prefers-reduced-motion: reduce)\"",
        "lessMotion.matches",
        "\"toute la conversation\"",
        "allButton.addEventListener(\"click\", () => setOpen(!open))",
        "lastAnswer.addEventListener(\"click\", () => finishWriting(true))",
        "made(\"span\", \"lt-cursor\")",
        "node.data = part",
        "document.body.style.paddingBottom",
    ] {
        assert!(js.contains(word), "the script lacks {word}");
    }
    for word in ["innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "eval(", "DOMParser", "createContextualFragment", "srcdoc", "new Function"] {
        assert!(!js.contains(word), "the script holds {word}");
    }
    for word in ["localStorage", "sessionStorage", "indexedDB", "cookie", "caches"] {
        assert!(!js.contains(word), "the script keeps something: {word}");
    }
    for word in [
        "position: fixed",
        "bottom: 0",
        "max-width: 820px",
        "margin: 0 auto",
        "#lorisse-talk .lt-log { max-height: 50vh; overflow-y: auto;",
        "text-overflow: ellipsis",
        "mask-image",
        "@media (prefers-reduced-motion: reduce)",
        "color-scheme: dark;",
    ] {
        assert!(css.contains(word), "the style lacks {word}");
    }
}

#[test]
fn the_part_to_talk_in_is_her_eye_with_its_states_dark_only_and_guarded_against_a_zoom() {
    let site = start("eye", &two_apps("eye"), &[]);
    let js = site.get("/_lorisse/talk.js").text();
    let css = site.get("/_lorisse/talk.css").text();
    for word in [
        "made(\"span\", \"cb-eye\")",
        "made(\"span\", \"cb-eye-off\")",
        "made(\"span\", \"cb-eye-off-in\")",
        "made(\"span\", \"cb-eye-q cb-eye-q--\" + n)",
        "made(\"span\", \"cb-eye-core\")",
        "made(\"span\", \"cb-eye-pupil\")",
        "made(\"span\", \"cb-eye-inner\")",
        "made(hears ? \"button\" : \"span\"",
        "eyeButton.addEventListener(\"click\"",
        "\"Parler à Lorisse\"",
        "stateLine.textContent = letters.slice(0, shown).join(\"\")",
    ] {
        assert!(js.contains(word), "the script lacks {word}");
    }
    for (state, word) in [("rest", "\"parler\""), ("listening", "\"j'écoute…\""), ("thinking", "\"je cherche…\""), ("writing", "\"j'écris…\""), ("done", "\"voilà.\"")] {
        assert!(js.contains(&format!("{state}: ")) && js.contains(word), "the script lacks the state {state} {word}");
        assert!(js.contains(&format!("look(\"{state}\")")) || state == "listening", "the state {state} is never shown");
    }
    assert!(js.contains("face.listen(true)") && js.contains("face.listen(false)"));
    for word in ["innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "DOMParser", "createContextualFragment", "lt-mic", "createElementNS"] {
        assert!(!js.contains(word), "the script holds {word}");
    }
    assert_eq!(js.matches("fetch(").count(), 2, "nothing more is loaded");
    for word in ["localStorage", "sessionStorage", "indexedDB", "cookie"] {
        assert!(!js.contains(word), "the script keeps something: {word}");
    }
    assert!(!css.contains("prefers-color-scheme"), "a theme by the device remains");
    assert!(!css.contains("@import") && !css.contains("url("), "the style loads from elsewhere");
    for word in [
        "--cb-bg: #07111a",
        "--cb-orange: #ffb703",
        "--cb-blue: #4cc9f0",
        "--cb-green: #3ddc97",
        "touch-action: manipulation",
        "-webkit-text-size-adjust: 100%",
        "max-width: 100vw",
        "overflow-x: hidden",
        "position: fixed; left: 0; right: 0; bottom: 0;",
        "max-width: 820px; margin: 0 auto; max-height: 90vh;",
        "font: 19px/1.5",
        "#lorisse-talk .cb-eye-q { animation: none !important; }",
    ] {
        assert!(css.contains(word), "the style lacks {word}");
    }
    let at = css.find("position: fixed").unwrap();
    let fixed = &css[css[..at].rfind('{').unwrap()..at + css[at..].find('}').unwrap()];
    assert!(!fixed.contains("width: 100%") && !fixed.contains("margin: 0 auto"), "the fixed part is a centred box again: {fixed}");
}

/// The text of the script from `from` up to `to`, both found after `from`.
fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    let start = text.find(from).unwrap_or_else(|| panic!("no {from}"));
    let rest = &text[start..];
    &rest[..rest.find(to).unwrap_or_else(|| panic!("no {to} after {from}"))]
}

fn in_order(text: &str, words: &[&str]) {
    let mut at = 0;
    for word in words {
        let found = text[at..].find(word).unwrap_or_else(|| panic!("{word} missing or out of order"));
        at += found + word.len();
    }
}

const LAYOUT_READS: [&str; 6] = ["scrollHeight", "offsetHeight", "clientHeight", "scrollTop", "getComputedStyle", "getBoundingClientRect"];

#[test]
fn what_she_heard_writes_itself_by_the_answer_s_step_and_a_new_guess_goes_on_from_the_last() {
    let site = start("heard", &two_apps("heard"), &[]);
    let js = site.get("/_lorisse/talk.js").text();
    assert_eq!(js.matches("setInterval(step, WRITE_EVERY_MILLISECONDS)").count(), 1, "more than one writing step");
    assert_eq!(js.matches("= writer((part) =>").count(), 2, "the answer and the heard text do not share the step");
    let writer = between(&js, "function writer(", "function herEye(");
    for word in ["letters[same] === goal[same]", "shown = same;", "slowed()", "WRITE_LETTERS"] {
        assert!(writer.contains(word), "the writing step lacks {word}");
    }
    for read in LAYOUT_READS {
        assert!(!writer.contains(read), "the writing loop reads the layout: {read}");
    }
    for line in js.lines().filter(|l| l.contains("= writer((part) =>")) {
        assert!(LAYOUT_READS.iter().all(|r| !line.contains(r)), "a paint reads the layout: {line}");
        assert!(line.contains("follow"), "{line}");
    }
    assert_eq!(js.matches("requestAnimationFrame(").count(), 2);
    let voice = js.split("function voice(").nth(1).unwrap();
    assert!(voice.contains("pen.to(lead(guess))"), "a guess is not written by the step");
    assert!(voice.contains("pen.to(lead(text), then)"), "the text of the whole sound is not written by the step");
    let hearing = between(&js, "async function hearSound", "function stopToLine");
    in_order(hearing, &["if (reply.ok) await writeHeard(text);", "guessOff();", "field.value = field.value === \"\" ? text"]);
}

#[test]
fn send_while_she_listens_stops_then_hears_then_sends_and_a_sentence_sent_empties_the_line() {
    let site = start("send", &two_apps("send"), &[]);
    let js = site.get("/_lorisse/talk.js").text();
    let say = between(&js, "async function say()", "sendButton.addEventListener(\"click\", say)");
    in_order(say, &["ears.listening()", "setRunning(true)", "await ears.stopToSend()", "setRunning(false)", "if (!heard) return;", "await sendLine()"]);
    assert!(!say.contains("post("), "say sends by another way");
    assert_eq!(js.matches("post(\"/ask\"").count(), 1);
    let send = between(&js, "async function sendLine()", "async function say()");
    in_order(send, &["field.value = \"\";", "fitField();", "await begin()", "left = true;", "post(\"/ask\""]);
    in_order(send, &["finally", "if (!left)", "field.value = sentence;", "fitField();"]);
    let to_send = between(&js, "stopToSend() {", "return stop();");
    in_order(to_send, &["hurry = true;", "pen.whole();"]);
    let hearing = between(&js, "async function hearSound", "function stopToLine");
    assert_eq!(hearing.matches("heard = true;").count(), 1);
    in_order(hearing, &["if (reply.ok) {", "field.value =", "fitField();", "heard = true;", "} else if (reply.status === 422)"]);
    assert!(hearing.contains("return heard;") && !hearing.contains("return true"));
    let stop = between(&js, "async function stopRecording", "async function toWav");
    let returns: Vec<&str> = stop.split("return ").skip(1).map(|r| &r[..r.find(';').unwrap()]).collect();
    assert!(!returns.is_empty());
    for r in &returns {
        assert!(*r == "false" || r.starts_with("given(") || *r == "await hearSound(wav)", "the stop returns {r}");
    }
    let given = between(&js, "function given(", "function stop()");
    assert!(given.contains("return false;") && !given.contains("return true"));
    let stopper = between(&js, "function stop()", "function writeHeard(");
    in_order(stopper, &[".catch(", "return given("]);
    assert!(js.contains("field.rows = 1"), "the line does not start on one line");
    assert!(js.contains("field.addEventListener(\"input\", fitField)"));
}

#[test]
fn a_touch_on_the_line_while_she_listens_stops_without_sending_and_every_stop_resets_the_recording() {
    let site = start("reset", &two_apps("reset"), &[]);
    let js = site.get("/_lorisse/talk.js").text();
    for word in [
        "heardLine.addEventListener(\"pointerdown\", stopToLine)",
        "heardLine.addEventListener(\"focus\", stopToLine)",
        "field.addEventListener(\"pointerdown\", stopToLine)",
        "field.addEventListener(\"focus\", stopToLine)",
        "setTimeout(stop, MOST_MILLISECONDS)",
        "if (recording !== null) stop();",
        "GUESS_EVERY_MILLISECONDS = 1500",
    ] {
        assert!(js.contains(word), "the script lacks {word}");
    }
    let to_line = between(&js, "function stopToLine()", "heardLine.addEventListener");
    assert!(to_line.contains("toLine = true;") && to_line.contains("stop();"));
    for word in ["hurry", "sendLine", "say(", "post("] {
        assert!(!to_line.contains(word), "a touch on the line sends: {word}");
    }
    let hearing = between(&js, "async function hearSound", "function stopToLine");
    assert!(hearing.contains("if (!hurry) field.focus();"));
    let given = between(&js, "function given(", "function stop()");
    for word in ["guessOff();", "voiceBusy = false;", "if (toLine) field.focus();"] {
        assert!(given.contains(word), "a stop with nothing heard lacks {word}");
    }
    let stop = between(&js, "async function stopRecording", "async function toWav");
    let undone = &stop[..stop.find("await ").unwrap()];
    for word in [
        "recording = null;",
        "clearTimeout(timer);",
        "clearInterval(ticker);",
        "processor.onaudioprocess = null;",
        "track.stop()",
        "eyeButton.classList.remove(\"recording\")",
        "eyeButton.setAttribute(\"aria-pressed\", \"false\")",
        "face.listen(false);",
    ] {
        assert!(undone.contains(word), "the stop does not undo the recording first: {word}");
    }
    assert!(between(stop, "try {", "if (guessing").contains("catch"), "a context that will not close blocks the stop");
    let stopper = between(&js, "function stop()", "function writeHeard(");
    let after = stopper.split(".finally(").nth(1).expect("the stop has no finally");
    for word in ["stopping = null;", "hurry = false;", "toLine = false;"] {
        assert!(after.contains(word), "a flag stays set after a stop: {word}");
    }
    assert!(between(stopper, ".catch(", ".finally(").contains("eyeButton.disabled = false;"));
    let finally = hearing.split("finally {").nth(1).unwrap();
    assert!(finally.contains("voiceBusy = false;") && finally.contains("eyeButton.disabled = false;"));
    let starting = between(&js, "async function startRecording", "async function stopRecording");
    assert_eq!(starting.matches("voiceBusy = false;").count(), 3, "a start that fails leaves the voice busy");
    in_order(starting, &["catch (error)", "catch (error)", "track.stop()", "voiceBusy = false;", "return;"]);
    in_order(starting, &["hurry = false;", "toLine = false;"]);
    let eye = between(&js, "eyeButton.addEventListener(\"click\"", "});");
    assert!(eye.contains("startRecording()"));
}

#[test]
fn the_bottom_part_keeps_its_height_while_writing_and_stays_above_the_keyboard() {
    let site = start("steady", &two_apps("steady"), &[]);
    let js = site.get("/_lorisse/talk.js").text();
    let css = site.get("/_lorisse/talk.css").text();
    for word in [
        "window.visualViewport",
        "if (viewport) {",
        "viewport.addEventListener(\"resize\", keepAbove)",
        "viewport.addEventListener(\"scroll\", keepAbove)",
        "\"--lt-visible\"",
        "if (height === roomGiven) return;",
        "heardLine.style.height = field.offsetHeight + \"px\"",
        "if (field.hidden) return;",
        "field.readOnly = on;",
        "sendButton.addEventListener(\"mousedown\"",
    ] {
        assert!(js.contains(word), "the script lacks {word}");
    }
    assert!(!js.contains("field.disabled"), "a disabled field closes the tablet's keyboard");
    let answer = between(&css, "#lorisse-talk .lt-last-answer {", "}");
    assert!(answer.contains("min-height: 6em; max-height: 6em;"), "the answer's four lines are not reserved: {answer}");
    assert!(between(&css, "#lorisse-talk .lt-last-mine {", "}").contains("min-height: 1.5em;"));
    assert!(between(&css, "#lorisse-talk .lt-voice-line {", "}").contains("min-height: 1.5em;"));
    assert!(css.contains("#lorisse-talk .lt-voice-line[hidden] { display: block; visibility: hidden; }"));
    assert!(between(&css, "#lorisse-talk .lt-state {", "}").contains("min-height: 1.5em;"));
    assert!(!css.contains(".lt-last-answer:empty") && !css.contains(".lt-last-mine:empty"), "an empty answer still folds");
    let field = between(&css, "#lorisse-talk textarea {", "}");
    assert!(field.contains("max-height: 33vh; max-height: calc(var(--lt-visible, 100vh) / 3);"), "{field}");
    assert!(css.contains("max-height: 90vh; max-height: calc(var(--lt-visible, 100vh) * .9);"));
    assert!(css.contains("position: fixed; left: 0; right: 0; bottom: 0;"), "no fallback where visualViewport is missing");
}

#[test]
fn while_she_listens_the_line_says_so_with_a_caret_that_blinks_even_with_less_motion() {
    let site = start("listens", &two_apps("listens"), &[]);
    let js = site.get("/_lorisse/talk.js").text();
    let css = site.get("/_lorisse/talk.css").text();
    let on = between(&js, "function guessOn()", "function guessOff()");
    for word in ["waiting.textContent = lead(\"j'écoute…\");", "waiting.hidden = false;", "waiting, caret);"] {
        assert!(on.contains(word), "the listening line lacks {word}");
    }
    assert!(js.contains("made(\"span\", \"lt-listening\")") && js.contains("made(\"span\", \"lt-caret\")"));
    assert!(between(&js, "function paintHeard(", "function followHeard(").contains("waiting.hidden = part !== \"\";"));
    let start = between(&js, "async function startRecording", "async function stopRecording");
    in_order(start, &["recording = {", "guessOn();", "face.listen(true);"]);
    let stop = between(&js, "async function stopRecording", "async function toWav");
    in_order(&stop[..stop.find("await ").unwrap()], &["face.listen(false);", "caret.remove();"]);
    let listening = between(&css, "#lorisse-talk .lt-listening {", "}");
    assert!(listening.contains("color: var(--lt-muted)"), "{listening}");
    let caret = between(&css, "#lorisse-talk .lt-caret {", "}");
    assert!(caret.contains("animation: lt-blink 1s steps(1) infinite"), "{caret}");
    let less = between(&css, "@media (prefers-reduced-motion: reduce)", "\n}");
    assert!(!less.contains("lt-caret"), "the caret stops blinking with less motion: {less}");
}

/// The cases of the merge, as the script holds them: a hearing, then the words shown after it.
fn merge_cases(js: &str) -> Vec<Vec<String>> {
    let block = between(js, "const MERGE_CASES = [", "\n];");
    assert!(!block.contains("//") && !block.contains("/*"), "the cases hold a comment");
    block
        .lines()
        .skip(1)
        .map(|line| {
            let line = line.trim().strip_prefix("[\"").and_then(|l| l.strip_suffix("\"],")).expect(line);
            line.split("\", \"").map(str::to_string).collect()
        })
        .collect()
}

fn word_of(word: &str) -> String {
    word.to_lowercase().trim_matches(|c: char| c.is_ascii_punctuation()).to_string()
}

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn what_she_heard_only_grows_and_a_word_shown_changes_only_when_two_hearings_agree() {
    let site = start("grows", &two_apps("grows"), &[]);
    let js = site.get("/_lorisse/talk.js").text();
    let merge = between(&js, "function mergeHearing(", "const MERGE_CASES");
    for word in [
        "text.split(/\\s+/)",
        "sameWord(heard[i], before[i])) words[i] = heard[i];",
        "while (sameWord(before[common], heard[common])) common++;",
        "Math.max(state.settled, common)",
        "if (heard.length >= words.length)",
        "return { words, settled, previous: heard };",
    ] {
        assert!(merge.contains(word), "the merge lacks {word}");
    }
    for word in ["document", "Date", "field", "pen.", "setTimeout"] {
        assert!(!merge.contains(word), "the merge is not pure: {word}");
    }
    let of = between(&js, "function wordOf(", "function sameWord(");
    assert!(of.contains("toLowerCase()") && of.contains("\\p{P}"), "{of}");
    assert!(js.contains("for (const steps of MERGE_CASES)") && js.contains("mergeHearing(state, steps[k])"));
    let cases = merge_cases(&js);
    assert!(cases.len() >= 4, "{cases:?}");
    let (mut kept_shorter, mut replaced, mut held) = (false, false, false);
    for case in &cases {
        assert!(case.len() >= 4 && case.len() % 2 == 0, "{case:?}");
        let (mut shown, mut before, mut settled) = (Vec::<String>::new(), Vec::<String>::new(), 0);
        for step in case.chunks(2) {
            let (heard, now) = (words(&step[0]), words(&step[1]));
            assert!(now.len() >= shown.len(), "the line got shorter: {case:?}");
            kept_shorter |= heard.len() < now.len();
            for i in 0..settled {
                if word_of(&now[i]) != word_of(&shown[i]) {
                    assert!(before.get(i).map(|w| word_of(w)) == Some(word_of(&now[i])) && word_of(&heard[i]) == word_of(&now[i]), "a settled word changed on one hearing: {case:?}");
                    replaced = true;
                } else if heard.get(i).is_some_and(|w| word_of(w) != word_of(&now[i])) {
                    held = true;
                }
            }
            let common = before.iter().zip(&heard).take_while(|(a, b)| word_of(a) == word_of(b)).count();
            settled = settled.max(common);
            (shown, before) = (now, heard);
        }
    }
    assert!(kept_shorter && replaced && held, "the cases miss a rule: shorter {kept_shorter}, replaced {replaced}, held {held}");
    let guess = between(&js, "function showGuess(", "function guessOn(");
    in_order(guess, &["merged = mergeHearing(merged, text);", "pen.to(lead(guess));"]);
    let heard = between(&js, "function writeHeard(", "async function hearSound");
    assert!(heard.contains("pen.to(lead(text), then)") && !heard.contains("merged"), "the stop's hearing does not replace all");
    let writer = between(&js, "function writer(", "function herEye(");
    assert!(writer.contains("if (steady) shown = Math.min(before, letters.length);"), "a steady writer goes back");
    assert!(js.contains("writer((part) => { paintHeard(part); followHeard(); }, true)"));
}

#[test]
fn nothing_she_waits_for_holds_her_for_ever() {
    let site = start("holds", &two_apps("holds"), &[]);
    let js = site.get("/_lorisse/talk.js").text();
    for word in [
        "CLOSE_MILLISECONDS = 1000",
        "GUESS_AT_STOP_MILLISECONDS = 3000",
        "GUESS_MILLISECONDS = 8000",
        "MICROPHONE_MILLISECONDS = 10000",
        "HEAR_MARGIN_MILLISECONDS = 5000",
        "HEAR_DEFAULT_MILLISECONDS = 35000",
        "\"Je n'ai pas eu de réponse : rien n'est parti.\"",
        "Promise.race([promise, late])",
        "within(context.close(), CLOSE_MILLISECONDS)",
        "within(guessing, GUESS_AT_STOP_MILLISECONDS)",
        "within(asking, MICROPHONE_MILLISECONDS)",
        "guessAbort.abort()",
        "seconds * 1000 + HEAR_MARGIN_MILLISECONDS",
        "hearingMost(talk)",
    ] {
        assert!(js.contains(word), "the script lacks {word}");
    }
    let hears: Vec<usize> = js.match_indices("post(\"/hear\"").map(|(at, _)| at).collect();
    assert_eq!(hears.len(), 2);
    for at in hears {
        let call = &js[at..at + js[at..].find(';').unwrap()];
        assert!(call.ends_with("control.signal)"), "a request of the recording cannot be given up: {call}");
        let function = &js[js[..at].rfind("async function ").unwrap()..at];
        assert!(function.contains("const control = new AbortController();") && function.contains("control.abort()"), "{function}");
    }
    assert_eq!(js.matches("new AbortController()").count(), 2);
    assert!(between(&js, "function post(", "async function begin()").contains("signal: signal,"));
    let start = between(&js, "async function startRecording", "async function stopRecording");
    assert!(start.split("} finally {").nth(1).expect("the start has no finally").contains("voiceBusy = false;"));
    let stopper = between(&js, "function stop()", "function writeHeard(");
    let after = stopper.split(".finally(").nth(1).unwrap();
    for word in ["voiceBusy = false;", "eyeButton.disabled = false;", "stopping = null;"] {
        assert!(after.contains(word), "the stop's finally does not reset {word}");
    }
    let hearing = between(&js, "async function hearSound", "function stopToLine");
    assert!(hearing.contains("voiceSays(control.signal.aborted ? NO_ANSWER"));
    assert!(!hearing.contains("field.value = \"\"") && !hearing.contains("field.value = sentence"), "a hearing given up changes the line");
    let mic = between(&js, "function microphone()", "async function guessingEnds");
    assert!(mic.contains("getUserMedia") && mic.contains("asking.then((stream) => stream.getTracks().forEach((track) => track.stop())"), "a late microphone stays on");
    let guess_now = between(&js, "function guessNow()", "async function guessSound");
    assert!(guess_now.contains("guessing !== null"), "a guess starts while one runs");
}

#[test]
fn a_long_press_on_her_state_line_shows_the_last_events_and_never_a_word_said() {
    let site = start("events", &two_apps("events"), &[]);
    let js = site.get("/_lorisse/talk.js").text();
    let css = site.get("/_lorisse/talk.css").text();
    for word in [
        "EVENTS_KEPT = 20",
        "PRESS_MILLISECONDS = 2000",
        "if (events.length > EVENTS_KEPT) events.shift();",
        "stateLine.addEventListener(\"pointerdown\"",
        "setTimeout(showEvents, PRESS_MILLISECONDS)",
        "[\"pointerup\", \"pointerleave\", \"pointercancel\"]",
        "eventsBox.addEventListener(\"click\"",
        "made(\"p\", \"\", line)",
    ] {
        assert!(js.contains(word), "the script lacks {word}");
    }
    let calls: Vec<&str> = js.split("note(").skip(1).collect();
    assert!(calls.len() >= 10, "{}", calls.len());
    let mut kinds = Vec::new();
    for rest in calls {
        let mut depth = 1;
        let end = rest.char_indices().find(|&(_, c)| {
            depth += match c { '(' => 1, ')' => -1, _ => 0 };
            depth == 0
        }).unwrap().0;
        let args = &rest[..end];
        if args == "what" {
            continue;
        }
        let code: String = args.split('"').step_by(2).collect();
        for name in ["text", "sentence", "guess", "heard", "field", "merged", "words", "samples", "wav", "chunks", "value", "error"] {
            assert!(!code.contains(name), "an event carries {name}: note({args})");
        }
        kinds.push(args.split('"').nth(1).unwrap_or("").to_string());
    }
    for kind in ["start", "guess sent", "guess answered ", "stop asked by ", "wait given up: ", "hearing answered ", "sentence sent", "answer received "] {
        assert!(kinds.iter().any(|k| k.starts_with(kind)), "no event {kind}: {kinds:?}");
    }
    assert!(css.contains("#lorisse-talk .lt-events[hidden] { display: none; }"));
    assert!(between(&css, "#lorisse-talk .lt-state {", "}").contains("user-select: none"));
}

#[test]
fn nothing_is_written_and_no_sentence_nor_answer_is_printed() {
    let apps = two_apps("keeps");
    let site = start("keeps", &apps, &[]);
    let token = site.token("notes");
    let id = site.conversation("notes", &token);
    assert_eq!(site.ask("notes", &token, &id, "MARK-SENTENCE-7731").status, 200);
    assert_eq!(site.ask("notes", &token, &id, "fail").status, 502);
    assert_eq!(site.get("/cave/data/wines.json").status, 200);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(std::fs::read_dir(&site.home).unwrap().count(), 0, "a file was written");
    assert_eq!(std::fs::read(apps.join("cave/data/wines.json")).unwrap(), b"{\"wines\":1}");
    assert_eq!(std::fs::read_dir(apps.join("cave/data")).unwrap().count(), 1);
    let printed = site.printed.lock().unwrap().clone();
    assert_eq!(printed.len(), 5, "{printed:?}");
    for line in &printed {
        assert!(!line.contains("MARK") && !line.contains("SECRET") && !line.contains("input") && !line.contains(&token), "{line}");
        assert_eq!(line.split(' ').count(), 3, "{line}");
    }
    assert_eq!(printed[2], "POST /notes/ask 200");
}
