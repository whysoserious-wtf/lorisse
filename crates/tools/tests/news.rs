//! The VALIDATION.md rows of `opening` C-7.1 to C-7.3 and its two Behaviour rows: a person who
//! updated Lorisse hears once what changed, a new person hears nothing, and a new ability waits
//! for a yes. Each run has a home folder of its own (LORISSE_HOME), never the machine's.

mod common;

use std::fs;
use std::path::Path;

use common::*;

/// The program's version, as the crate says it.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The start of the paragraph on what is new.
const HEADING: &str = "What is new in Lorisse since this machine last heard";

/// The file of the version kept, in the home folder.
const KEPT: &str = ".lorisse-news";

const PAGE_LINE: &str = "The versions before these are on the site's page: https://lorisse.ai/nouveautes/";

fn text_of(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// `plop` on the folder given by the setting, with `home` as the home folder.
fn plop_with(home: &Path, folder: &Path) -> String {
    let home = text_of(home);
    let setting = text_of(folder);
    ask(&[(HOME, &home), (SETTING, &setting)], None, &[("plop", "{}")]).remove(0)
}

/// The paragraph on what is new, when `plop` gave one.
fn news_of(got: &str) -> Option<String> {
    got.split("\n\n").find(|p| p.starts_with(HEADING)).map(String::from)
}

/// The versions the paragraph names, in its order.
fn versions_in(news: &str) -> Vec<String> {
    news.lines()
        .filter_map(|l| l.strip_prefix("- "))
        .filter_map(|l| l.split_once(": ").map(|(v, _)| v.to_string()))
        .collect()
}

/// The versions of the entries of `news.txt`, newest first, as their texts.
fn entry_versions() -> Vec<String> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/opening/news.txt");
    let text = fs::read_to_string(file).unwrap();
    let mut all: Vec<(u32, u32, u32)> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once(": ").map(|(v, _)| parsed(v)))
        .collect();
    all.sort();
    all.reverse();
    all.into_iter().map(|(a, b, c)| format!("{a}.{b}.{c}")).collect()
}

/// The version before the program's own: the newest entry below it, whatever the version.
fn version_before() -> String {
    let now = parsed(VERSION);
    entry_versions().into_iter().find(|v| parsed(v) < now).expect("an entry before the program's own")
}

fn kept(home: &Path) -> String {
    fs::read_to_string(home.join(KEPT)).unwrap_or_default().trim().to_string()
}

fn parsed(text: &str) -> (u32, u32, u32) {
    let parts: Vec<u32> = text.split('.').map(|p| p.parse().unwrap()).collect();
    assert_eq!(parts.len(), 3, "{text}");
    (parts[0], parts[1], parts[2])
}

// ---------------------------------------------------------------------------------------------
// opening C-7.1 said after a new version, not said twice, not said to a new person, a machine
// from before told the three newest versions once, the site's page for the others (4 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn opening_c_7_1_the_first_plop_after_a_new_version_says_what_is_new_since_the_last_one() {
    let home = Temp::empty("news_home_new");
    home.write(KEPT, &format!("{}\n", version_before()));
    let copy = Temp::sample("news_new");
    let got = plop_with(home.path(), copy.path());
    let news = news_of(&got).unwrap_or_else(|| panic!("{got}"));
    assert_eq!(versions_in(&news), [VERSION], "{news}");
    let at = got.find(HEADING).unwrap();
    assert!(got.find("Sync: ").unwrap() < at, "after the state: {got}");
    assert!(at < got.find("The rules of keeping:").unwrap(), "before the rules: {got}");
    assert!(at < got.find("No service besides").unwrap(), "before the person's rules: {got}");
    assert_eq!(kept(home.path()), VERSION);
}

#[test]
fn opening_c_7_1_what_is_new_is_said_once() {
    let home = Temp::empty("news_home_once");
    home.write(KEPT, "0.10.0\n");
    let copy = Temp::sample("news_once");
    let first = plop_with(home.path(), copy.path());
    assert!(news_of(&first).is_some(), "{first}");
    let second = plop_with(home.path(), copy.path());
    assert!(news_of(&second).is_none(), "{second}");
    assert!(second.ends_with(KEEPING_END), "the rest of plop as before: {second}");
}

/// The last words of the rules of keeping.
const KEEPING_END: &str = "The person's intro above wins where it says otherwise.";

#[test]
fn opening_c_7_1_a_new_person_is_not_told_the_history() {
    let home = Temp::empty("news_home_person");
    let cwd = Temp::empty("news_person_cwd");
    let global = Temp::empty("news_person_git");
    global.write("gitconfig", "");
    let place = Temp::empty("news_person_place");
    let folder = place.path().join("Lorisse");
    let home_text = text_of(home.path());
    let global_text = text_of(&global.path().join("gitconfig"));
    let env = [(HOME, home_text.as_str()), ("GIT_CONFIG_GLOBAL", global_text.as_str()), ("GIT_CONFIG_NOSYSTEM", "1")];
    let place_args = format!(r#"{{"place":"{}"}}"#, text_of(&folder).replace('\\', "/"));
    let made = ask(&env, Some(cwd.path()), &[("start", &place_args)]).remove(0);
    assert!(made.starts_with("The memory folder is ready"), "{made}");
    let got = ask(&env, Some(cwd.path()), &[("plop", "{}")]).remove(0);
    assert!(got.contains("The memory folder: "), "{got}");
    assert!(news_of(&got).is_none(), "{got}");
    assert_eq!(kept(home.path()), VERSION);
    let other = Temp::empty("news_home_session");
    let session = Temp::sample("news_session");
    let other_text = text_of(other.path());
    let got = ask(&[(HOME, &other_text)], Some(session.path()), &[("plop", "{}")]).remove(0);
    assert!(got.contains("The memory folder: "), "{got}");
    assert!(news_of(&got).is_none(), "the session's folder, nothing kept before: {got}");
    assert_eq!(kept(other.path()), VERSION, "the version kept from the first plop");
}

#[test]
fn opening_c_7_1_a_machine_from_before_is_told_the_versions_after_0_8_0_once() {
    let home = Temp::empty("news_home_before");
    let copy = Temp::sample("news_before");
    home.write(".lorisse-folder", &format!("{}\n", text_of(copy.path())));
    let elsewhere = Temp::empty("news_before_cwd");
    let home_text = text_of(home.path());
    let first = ask(&[(HOME, &home_text)], Some(elsewhere.path()), &[("plop", "{}")]).remove(0);
    let news = news_of(&first).unwrap_or_else(|| panic!("{first}"));
    let now = parsed(VERSION);
    let want: Vec<String> = entry_versions()
        .into_iter()
        .filter(|v| parsed(v) <= now && parsed(v) > (0, 8, 0))
        .take(3)
        .collect();
    assert_eq!(want.first(), Some(&VERSION.to_string()), "the program's own entry first");
    assert_eq!(versions_in(&news), want, "{news}");
    assert!(news.contains(PAGE_LINE), "more than three versions since: the site's page named: {news}");
    assert_eq!(kept(home.path()), VERSION);
    let second = ask(&[(HOME, &home_text)], Some(elsewhere.path()), &[("plop", "{}")]).remove(0);
    assert!(news_of(&second).is_none(), "{second}");
}

// ---------------------------------------------------------------------------------------------
// opening C-7.2 three at most and the site's page; every version of the entries one the program
// reached, its own among them (2 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn opening_c_7_2_three_versions_at_most_and_a_last_line_naming_the_site_s_page() {
    let home = Temp::empty("news_home_three");
    home.write(KEPT, "0.5.0\n");
    let copy = Temp::sample("news_three");
    let got = plop_with(home.path(), copy.path());
    let news = news_of(&got).unwrap_or_else(|| panic!("{got}"));
    let said = versions_in(&news);
    assert_eq!(said.len(), 3, "{news}");
    assert_eq!(said[0], VERSION, "newest first: {news}");
    let order: Vec<_> = said.iter().map(|v| parsed(v)).collect();
    assert!(order.windows(2).all(|w| w[0] > w[1]), "newest first: {news}");
    assert_eq!(news.lines().last(), Some(PAGE_LINE), "{news}");
}

#[test]
fn opening_c_7_2_every_version_of_the_entries_is_one_the_program_reached_its_own_among_them() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/opening/news.txt");
    let text = fs::read_to_string(file).unwrap();
    let now = parsed(VERSION);
    let mut seen = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (v, said) = line.split_once(": ").unwrap_or_else(|| panic!("an entry is <version>: <text>: {line}"));
        let v = parsed(v);
        assert!(v <= now, "{line}");
        assert!(!seen.contains(&v), "one entry a version: {line}");
        assert!(!said.trim().is_empty(), "{line}");
        seen.push(v);
    }
    assert!(seen.contains(&now), "the program's own version has its entry");
}

// ---------------------------------------------------------------------------------------------
// opening C-7.3 the paragraph said, no yes given: no automatic sync written, no remote reached
// (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn opening_c_7_3_with_what_is_new_said_and_no_yes_nothing_leaves_and_sync_stays_off() {
    let seed = Temp::git_sample("news_offer_seed");
    let temp = Temp::empty("news_offer");
    let seed_text = seed.path().to_string_lossy().replace('\\', "/");
    run_git(temp.path(), &["clone", "-q", "--bare", &seed_text, "remote.git"]);
    run_git(temp.path(), &["clone", "-q", "-c", "core.autocrlf=false", "remote.git", "here"]);
    let here = temp.path().join("here");
    let remote = temp.path().join("remote.git");
    let home = Temp::empty("news_home_offer");
    let before = snapshot(&remote);
    let got = plop_with(home.path(), &here);
    assert!(news_of(&got).is_some(), "{got}");
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/opening/news.txt");
    let entries = fs::read_to_string(file).unwrap();
    let sync = entries.lines().find(|l| l.starts_with("0.9.0: ")).unwrap_or_else(|| panic!("{entries}"));
    assert!(sync.contains("Off until the person says yes (sync, auto: on)"), "{sync}");
    assert!(got.contains("\nSync: not automatic; nothing waits to be sent.\n"), "{got}");
    let config = fs::read_to_string(here.join("config.yaml")).unwrap();
    assert!(!config.contains("sync: auto"), "{config}");
    assert_eq!(differences(&before, &snapshot(&remote)), Vec::<String>::new(), "nothing sent");
    assert!(!here.join(".git/FETCH_HEAD").exists(), "no fetch toward the remote");
}

// ---------------------------------------------------------------------------------------------
// opening Behaviour: the home folder cannot be written; a machine that ran Lorisse before this
// was built (2 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn behaviour_a_home_folder_that_cannot_be_written_still_hears_what_is_new_and_nothing_fails() {
    let place = Temp::empty("news_home_file");
    place.write("home", "a file, not a folder");
    let home = place.path().join("home");
    let copy = Temp::sample("news_unwritable");
    let home_text = text_of(&home);
    let setting = text_of(copy.path());
    let lines = vec![call_line(1, "plop", "{}"), call_line(2, "plop", "{}")];
    let replies = talk_with(program(&[(HOME, &home_text), (SETTING, &setting)], None), &lines);
    for reply in &replies {
        let (got, is_error) = answer_of(reply);
        assert!(!is_error, "{got}");
        assert!(news_of(&got).is_some(), "{got}");
        assert!(got.ends_with(KEEPING_END), "{got}");
    }
    assert_eq!(fs::read_to_string(&home).unwrap(), "a file, not a folder");
}

#[test]
fn behaviour_a_machine_whose_setting_names_its_memory_is_told_once_from_0_8_0() {
    let home = Temp::empty("news_home_setting");
    let copy = Temp::sample("news_setting");
    let first = plop_with(home.path(), copy.path());
    let news = news_of(&first).unwrap_or_else(|| panic!("{first}"));
    assert!(versions_in(&news).contains(&VERSION.to_string()), "{news}");
    assert!(!versions_in(&news).contains(&"0.8.0".to_string()), "{news}");
    assert!(news.contains(PAGE_LINE), "the versions before the three said are on the site's page: {news}");
    assert_eq!(kept(home.path()), VERSION);
    let second = plop_with(home.path(), copy.path());
    assert!(news_of(&second).is_none(), "{second}");
}
