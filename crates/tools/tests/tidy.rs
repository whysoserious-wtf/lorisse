//! The VALIDATION.md tables for the tidy-up, one test a check: keeping C-6.1 to C-6.5, its two
//! Behaviour rows, and opening C-5.2. The program is started and asked over stdin, without
//! Claude, on temporary copies of the sample with pieces added; every date is counted from the
//! day the test runs, the day the program reasons from. The bank numbers are made up: the shape
//! of one, nothing more.

mod common;

use std::fs;

use common::*;

/// A made-up bank number: only its shape is a bank number's.
const BANK: &str = "FR76 2468 2468 2468 2468 2468 246";

/// The day `n` days before the day the test runs, `YYYY-MM-DD`.
fn days_ago(n: u32) -> String {
    let mut day = lorisse_store::tidy::today();
    for _ in 0..n {
        day = day.pred_opt().unwrap();
    }
    day.to_string()
}

/// A memory with a tag, in the sample's style; `extra` adds header lines.
fn piece(id: &str, title: &str, status: &str, extra: &str, body: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: {title}\nkind: fact\ntags: [home]\nsource: chat\n\
         captured: 2020-06-01T10:00:00+02:00\nupdated: 2020-06-01\nstatus: {status}\n{extra}---\n{body}\n"
    )
}

/// A capture of the inbox, captured on `day`.
fn capture(id: &str, day: &str, text: &str) -> String {
    format!("---\nid: {id}\ntitle: {text}\ntags: []\nsource: phone\ncaptured: {day}T08:00:00+01:00\nupdated: {day}\nstatus: raw\nlinks: []\n---\n{text}\n")
}

/// `n` dated note lines.
fn notes(n: usize) -> String {
    (1..=n).map(|i| format!("- 2020-07-{i:02}: seen again")).collect::<Vec<_>>().join("\n")
}

/// The sample with one piece of each finding added, and its twins that are not findings.
fn messy(tag: &str) -> Temp {
    let copy = Temp::sample(tag);
    let w = |rel: &str, text: String| copy.write(rel, &text);
    w("memories/M-0010.md", piece("M-0010", "The landlord's account", "sorted", "", &format!("Pay the rent to {BANK}.")));
    w("memories/M-0011.md", piece("M-0011", &format!("Call the roofer {}", days_ago(10)), "sorted", "", "About the two tiles."));
    let after = format!("About the gutter.\n- {}: called, he comes next week", days_ago(5));
    w("memories/M-0012.md", piece("M-0012", &format!("Call the gutter man {}", days_ago(10)), "sorted", "", &after));
    w("memories/M-0013.md", piece("M-0013", "The old account", "retired", "", &format!("It was {BANK}.")));
    w("memories/M-0014.md", piece("M-0014", &format!("The old fair {}", days_ago(40)), "retired", "", &notes(9)));
    w("inbox/M-0015.md", capture("M-0015", "2019-01-01", "Buy salt for the softener"));
    w("memories/M-0016.md", piece("M-0016", "Le Congélateur", "sorted", "", "In the cellar."));
    w("memories/M-0017.md", piece("M-0017", "le  congelateur", "sorted", "", "Bought in May."));
    w("memories/M-0018.md", piece("M-0018", "The hedge", "sorted", "", &notes(9)));
    w("memories/M-0019.md", piece("M-0019", "The lawn", "sorted", "", &notes(8)));
    let long = format!("The long list of what the garden needs before the winter comes{}", "s".repeat(19));
    w("memories/M-0020.md", piece("M-0020", &long, "sorted", "", "x"));
    w("memories/M-0021.md", piece("M-0021", &long[..80], "sorted", "", "x"));
    w("memories/M-0022.md", piece("M-0022", "The shed's paint", "sorted", "links: [M-0099]\n", "Green."));
    copy
}

/// The lines of an answer that name a finding.
fn findings(said: &str) -> Vec<&str> {
    said.lines().filter(|l| l.starts_with("- ") && l.contains(" · ")).collect()
}

/// The count an answer gives of a kind, by its word.
fn count(said: &str, word: &str) -> usize {
    let line = said.lines().find(|l| l.contains(&format!("({word}): "))).unwrap_or_else(|| panic!("{word}: {said}"));
    line.rsplit(": ").next().unwrap().parse().unwrap()
}

/// Every run of four digits of the bank number.
fn bank_runs() -> Vec<String> {
    let digits: String = BANK.chars().filter(char::is_ascii_digit).collect();
    (0..=digits.len() - 4).map(|i| digits[i..i + 4].to_string()).collect()
}

// ---------------------------------------------------------------------------------------------
// keeping C-6.1 the folder byte for byte the same before and after, and no new commit (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn keeping_c_6_1_tidy_writes_nothing_and_makes_no_commit() {
    let copy = messy("tidy_nothing_written");
    make_git(copy.path());
    let before = snapshot(copy.path());
    let history = log(copy.path());
    let folder = copy.path().to_string_lossy().into_owned();
    let said = ask(&[(SETTING, &folder)], None, &[("tidy", "{}"), ("tidy", r#"{"limit":20}"#), ("tidy", r#"{"kind":"inbox"}"#)]);
    assert!(said.iter().all(|s| s.starts_with(DATA_LINE)), "{said:?}");
    assert_eq!(differences(&before, &snapshot(copy.path())), Vec::<String>::new());
    assert_eq!(log(copy.path()), history, "no commit");
}

// ---------------------------------------------------------------------------------------------
// keeping C-6.2 each finding by its rule, and its twin that is not one; the order; a retired piece in
// the first kind alone (2 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn keeping_c_6_2_each_kind_is_found_by_its_rule_and_its_twin_is_not() {
    let copy = messy("tidy_rules");
    let said = ask_one(copy.path(), "tidy", r#"{"limit":20}"#);
    let lines = findings(&said);
    let want = [
        "- M-0010 [home] · The landlord's account · a bank number: in its text, not shown".to_string(),
        "- M-0013 [home] · The old account · a bank number: in its text, not shown".to_string(),
        format!("- M-0011 [home] · Call the roofer {0} · a date that passed: {0}, no note since", days_ago(10)),
        "- M-0015 [home] · a capture of the inbox · never sorted: captured 2019-01-01".to_string(),
        "- M-0005 [home] · a capture of the inbox · never sorted: captured 2020-05-04".to_string(),
        "- M-0016 [home] · Le Congélateur · the same title twice: also M-0017".to_string(),
        "- M-0018 [home] · The hedge · grown: 9 notes".to_string(),
    ];
    assert_eq!(lines[..7], want, "{said}");
    assert!(lines[7].starts_with("- M-0020 [home] · The long list") && lines[7].ends_with("a title that is a cut sentence: 81 characters"), "{said}");
    assert_eq!(lines[8..], ["- C-0001 [club] · The club's key · no tag", "- O-0001 [office] · The printer's lease · no tag", "- M-0022 [home] · The shed's paint · a link to nothing: M-0099"], "{said}");
    for not in ["M-0012", "M-0014", "M-0019", "M-0021 ", "M-0004", "· waiting"] {
        assert!(!said.contains(not), "{not}: {said}");
    }
    let counts = [("bank", 2), ("date", 1), ("waiting", 0), ("inbox", 2), ("twice", 1), ("grown", 1), ("long", 1), ("untagged", 2), ("link", 1)];
    for (word, n) in counts {
        assert_eq!(count(&said, word), n, "{word}: {said}");
    }
}

#[test]
fn keeping_c_6_2_the_same_folder_on_the_same_day_gives_the_same_answer() {
    let copy = messy("tidy_same");
    let folder = copy.path().to_string_lossy().into_owned();
    let said = ask(&[(SETTING, &folder)], None, &[("tidy", "{}"), ("tidy", "{}")]);
    assert_eq!(said[0], said[1]);
}

// ---------------------------------------------------------------------------------------------
// keeping C-6.3 a bank number never printed, whole or in part (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn keeping_c_6_3_a_bank_number_is_named_by_its_piece_and_never_printed() {
    let copy = messy("tidy_bank");
    copy.write("memories/M-0023.md", &piece("M-0023", &format!("Rent to {BANK}"), "sorted", "", "x"));
    let folder = copy.path().to_string_lossy().into_owned();
    let calls = [("tidy", "{}"), ("tidy", r#"{"limit":20}"#), ("tidy", r#"{"kind":"bank"}"#), ("tidy", r#"{"kind":"untagged"}"#)];
    let said = ask(&[(SETTING, &folder)], None, &calls);
    assert!(said[2].contains("- M-0023 [home] · Rent to [a bank number, not shown] · a bank number: in its title, not shown"), "{}", said[2]);
    for answer in &said {
        for run in bank_runs() {
            assert!(!answer.contains(&run), "{run}: {answer}");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// keeping C-6.4 five at most, or up to twenty; limit, skip and kind; the counts whole; no text
// (3 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn keeping_c_6_4_five_findings_at_most_unless_asked_and_the_counts_stay_whole() {
    let copy = messy("tidy_limit");
    let folder = copy.path().to_string_lossy().into_owned();
    let said = ask(&[(SETTING, &folder)], None, &[("tidy", "{}"), ("tidy", r#"{"limit":2}"#), ("tidy", r#"{"limit":20}"#)]);
    assert_eq!(findings(&said[0]).len(), 5, "{}", said[0]);
    assert!(said[0].contains("\n11 found here in all; the first 5 are shown.\n"), "{}", said[0]);
    assert_eq!(findings(&said[1]).len(), 2, "{}", said[1]);
    assert_eq!(findings(&said[2]).len(), 11, "{}", said[2]);
    for answer in &said {
        assert_eq!((count(answer, "bank"), count(answer, "inbox"), count(answer, "untagged")), (2, 2, 2), "{answer}");
        for text in ["Pay the rent", "About the two tiles", "seen again", "Green."] {
            assert!(!answer.contains(text), "a piece's text is never given: {answer}");
        }
    }
}

#[test]
fn keeping_c_6_4_skip_leaves_numbers_out_and_kind_keeps_one_kind() {
    let copy = messy("tidy_skip");
    let folder = copy.path().to_string_lossy().into_owned();
    let calls = [("tidy", r#"{"skip":["M-0010","m-13"]}"#), ("tidy", r#"{"kind":"inbox"}"#), ("tidy", r#"{"kind":"INBOX","skip":["M-0015","M-0005"]}"#)];
    let said = ask(&[(SETTING, &folder)], None, &calls);
    let first = findings(&said[0]);
    assert!(first[0].starts_with("- M-0011 [home]"), "{}", said[0]);
    assert!(!said[0].contains("M-0010") && !said[0].contains("M-0013"), "{}", said[0]);
    assert_eq!(count(&said[0], "bank"), 2, "the counts in all stay whole: {}", said[0]);
    assert_eq!(findings(&said[1]).iter().map(|l| &l[2..8]).collect::<Vec<_>>(), ["M-0015", "M-0005"], "{}", said[1]);
    assert!(said[2].contains("\nNothing found of the kind inbox (never sorted), but what was left out.\n"), "{}", said[2]);
}

#[test]
fn keeping_c_6_4_a_limit_outside_one_to_twenty_is_said_in_one_sentence() {
    let copy = messy("tidy_bad_limit");
    let folder = copy.path().to_string_lossy().into_owned();
    let said = ask(&[(SETTING, &folder)], None, &[("tidy", r#"{"limit":0}"#), ("tidy", r#"{"limit":21}"#), ("tidy", r#"{"skip":3}"#)]);
    for answer in &said {
        assert!(answer.starts_with("tidy takes, each if wanted, \"limit\": a number from 1 to 20;"), "{answer}");
    }
}

// ---------------------------------------------------------------------------------------------
// keeping C-6.5 a confidential part neither found nor counted; a held start finds only what it
// sees (2 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn keeping_c_6_5_a_confidential_piece_is_neither_found_nor_counted() {
    let copy = messy("tidy_confidential");
    let title = format!("The secret party {}", days_ago(3));
    copy.write("confidential/memories/M-0006.md", &piece("M-0006", &title, "sorted", "links: [M-0098]\n", &format!("Paid from {BANK}.\n{}", notes(9))));
    let said = ask_one(copy.path(), "tidy", r#"{"limit":20}"#);
    assert!(!said.contains("M-0006") && !said.contains("secret"), "{said}");
    let counts = [("bank", 2), ("date", 1), ("grown", 1), ("link", 1)];
    for (word, n) in counts {
        assert_eq!(count(&said, word), n, "{word}: {said}");
    }
    assert!(said.contains("- O-0001 [office] ·"), "a repository open to Claude is shown as any other: {said}");
}

#[test]
fn keeping_c_6_5_a_held_start_finds_only_in_the_repositories_it_sees() {
    let copy = messy("tidy_held");
    let folder = copy.path().to_string_lossy().into_owned();
    let said = ask(&[(SETTING, &folder), (SEE, "club")], None, &[("tidy", r#"{"limit":20}"#), ("plop", "{}")]);
    assert_eq!(findings(&said[0]), ["- C-0001 [club] · The club's key · no tag"], "{}", said[0]);
    for word in ["bank", "date", "inbox", "twice", "grown", "long", "link"] {
        assert_eq!(count(&said[0], word), 0, "{word}: {}", said[0]);
    }
    assert!(!said[1].contains("\nto tidy:"), "{}", said[1]);
}

// ---------------------------------------------------------------------------------------------
// keeping Behaviour: nothing to tidy; a kind it does not know (2 checks)
// ---------------------------------------------------------------------------------------------

/// The sample with nothing to tidy: its capture sorted away, a tag on its two pieces without one.
fn tidy_sample(tag: &str) -> Temp {
    let copy = Temp::sample(tag);
    fs::remove_file(copy.path().join("inbox/M-0005.md")).unwrap();
    for rel in ["club/memories/C-0001.md", "office/memories/O-0001.md"] {
        let path = copy.path().join(rel);
        let text = fs::read_to_string(&path).unwrap().replace("tags: []", "tags: [home]");
        fs::write(path, text).unwrap();
    }
    copy
}

#[test]
fn behaviour_tidy_on_a_memory_with_nothing_to_tidy_says_so_in_one_sentence() {
    let copy = tidy_sample("tidy_clean");
    assert_eq!(ask_one(copy.path(), "tidy", "{}"), "Nothing in the memory waits for a tidy-up.");
}

#[test]
fn behaviour_tidy_asked_for_a_kind_it_does_not_know_names_the_kinds_it_knows() {
    let copy = messy("tidy_unknown_kind");
    let said = ask_one(copy.path(), "tidy", r#"{"kind":"mess"}"#);
    assert!(said.starts_with("tidy knows no kind \"mess\"; it knows bank (a bank number), date (a date that passed)"), "{said}");
    assert!(said.ends_with("link (a link to nothing)."), "{said}");
}

// ---------------------------------------------------------------------------------------------
// opening C-5.2 plop's line after the journal's: N of the four first kinds and the oldest day; none
// when nothing waits (2 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn opening_c_5_2_plop_says_how_many_wait_and_since_when_after_the_journal_line() {
    let copy = Temp::sample("tidy_plop");
    let said = ask_one(copy.path(), "plop", "{}");
    let journal = "The journal was last written on 2019-05-14.";
    assert!(said.contains(&format!("\n{journal}\nto tidy: 1, the oldest waiting since 2020-05-04\n")), "{said}");
    let messy = messy("tidy_plop_messy");
    let said = ask_one(messy.path(), "plop", "{}");
    assert!(said.contains(&format!("\n{journal}\nto tidy: 5, the oldest waiting since 2019-01-01\n")), "the comforts are not counted: {said}");
}

#[test]
fn opening_c_5_2_plop_says_nothing_of_it_when_nothing_waits() {
    let copy = tidy_sample("tidy_plop_clean");
    copy.write("memories/M-0010.md", &piece("M-0010", "The hedge", "sorted", "links: [M-0099]\n", &notes(9)));
    let said = ask_one(copy.path(), "plop", "{}");
    assert!(!said.contains("\nto tidy:"), "{said}");
    assert!(said.contains("\nThe journal was last written on 2019-05-14.\n\nThe rules of keeping:"), "{said}");
}
