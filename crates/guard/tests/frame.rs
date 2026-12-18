//! The frame to start from, C-7.1 to C-7.3, and its three Behaviour rows: what sends, deletes
//! or pays refused until the person allows that one tool; the try of the frame; the rules said.

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use common::*;
use lorisse_guard::{judge, said, try_frame, try_frame_with, write_rule, By, Expected, Judged, List, SAMPLE, WORDS};

/// Every file of a folder and its bytes.
fn files(path: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    for entry in std::fs::read_dir(path).unwrap().flatten() {
        let p = entry.path();
        match p.is_dir() {
            true => out.extend(files(&p)),
            false => {
                out.insert(p.display().to_string(), std::fs::read(&p).unwrap());
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// C-7.1 what sends, deletes or pays (5 checks)
// ---------------------------------------------------------------------------------------------

// C-7.1, output: each word of the list, on a made-up tool, is refused, with or without a file.
#[test]
fn c7_1_each_word_on_a_made_up_tool_is_refused_in_one_sentence_that_says_how_to_allow_it() {
    let folder = Folder::with_rules("words", README_RULES);
    let empty = Folder::new("words_empty");
    for (word, _) in WORDS {
        for call in [format!("mcp__made_up_service__{word}_things"), format!("mcp__made_up_service__do{}", capital(word))] {
            for here in [None, Some(folder.path()), Some(empty.path())] {
                let answer = ask(&call, here);
                assert_eq!(decision(&answer).as_deref(), Some("deny"), "{call}");
                let said = reason(&answer);
                assert!(said.contains("to allow this one tool, ask Lorisse for a rule"), "{said}");
                assert_eq!(said.matches(". ").count(), 0, "one sentence: {said}");
            }
        }
    }
}

fn capital(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|c| c.to_ascii_uppercase().to_string() + chars.as_str()).unwrap_or_default()
}

// C-7.1, output: a tool that only prepares, a draft, is not refused; one that sends a draft is.
#[test]
fn c7_1_a_draft_is_not_refused_and_a_draft_sent_is() {
    for call in ["mcp__claude_ai_Gmail__create_draft", "mcp__made_up__saveDraft", "mcp__made_up__delete_draft"] {
        assert_eq!(ask(call, None), None, "{call}");
    }
    assert_eq!(decision(&ask("mcp__claude_ai_Gmail__send_draft", None)).as_deref(), Some("deny"));
}

// C-7.1, output: a tool the person's file names under pass passes, though its name says send.
#[test]
fn c7_1_a_tool_named_pass_in_the_person_s_file_passes() {
    let folder = Folder::with_rules("named", "pass:\n  gmail: [send_message]\nask:\n  dropbox: [delete]\n");
    let here = Some(folder.path());
    let sent = ask("mcp__claude_ai_Gmail__send_message", here);
    assert_eq!(decision(&sent).as_deref(), Some("allow"));
    assert!(reason(&sent).contains("rules.yaml"), "{}", reason(&sent));
    assert_eq!(decision(&ask("mcp__claude_ai_Dropbox__delete", here)).as_deref(), Some("ask"));
    assert_eq!(decision(&ask("mcp__claude_ai_Gmail__reply", here)).as_deref(), Some("deny"), "the next tool stays refused");
}

// C-7.1, output: a tool named in no list and holding none of the words is left to the app.
#[test]
fn c7_1_a_tool_whose_name_says_none_of_the_words_is_left_to_the_app() {
    let folder = Folder::with_rules("silent", README_RULES);
    for here in [None, Some(folder.path())] {
        for call in ["mcp__claude_ai_Google_Calendar__create_event", "mcp__claude_ai_Gmail__list_labels", "mcp__x__sender_info", "mcp__x__posts"] {
            assert_eq!(ask(call, here), None, "{call}");
        }
    }
}

// C-7.1, output: Lorisse's own tools are untouched by the frame.
#[test]
fn c7_1_lorisse_s_own_tools_are_untouched() {
    for tool in ["remove_tag", "send", "share_page"] {
        assert_eq!(ask(&lorisse(tool), None), None, "{tool}");
    }
    assert_eq!(decision(&ask(&lorisse("where"), None)).as_deref(), Some("allow"));
    assert_eq!(decision(&ask(&lorisse("rule"), None)).as_deref(), Some("ask"));
}

// ---------------------------------------------------------------------------------------------
// C-7.1 `rule` lifts one tool at a time (2 checks)
// ---------------------------------------------------------------------------------------------

// C-7.1, writes: a rule to pass a whole service that has a sending tool is refused; nothing written.
#[test]
fn c7_1_a_whole_service_to_pass_is_refused_when_it_has_a_sending_tool() {
    let empty = Folder::new("whole_empty");
    let mine = "ask:\n  acme: [send_note]\n";
    let named = Folder::with_rules("whole_named", mine);
    let cases: [(&Folder, &str, Vec<String>); 4] = [
        (&empty, "gmail", vec!["*".into()]),
        (&empty, "dropbox", vec![]),
        (&named, "acme", vec!["*".into()]),
        (&named, "Acme", vec!["list_*".into(), "fetch".into()]),
    ];
    for (folder, service, tools) in cases {
        let said = write_rule(folder.path(), service, &tools, "pass").unwrap_err();
        assert!(said.contains("pass one at a time") && said.ends_with("nothing was written."), "{said}");
        assert_eq!(said.matches(". ").count(), 0, "one sentence: {said}");
    }
    assert!(std::fs::read_dir(empty.path()).unwrap().next().is_none(), "no file made");
    assert_eq!(std::fs::read_to_string(named.path().join("rules.yaml")).unwrap(), mine);
}

// C-7.1, writes: one tool at a time is accepted and lifts that one; ask and never as before.
#[test]
fn c7_1_one_tool_at_a_time_is_accepted() {
    let folder = Folder::new("one_tool");
    write_rule(folder.path(), "gmail", &["send_message".to_string()], "pass").unwrap();
    let here = Some(folder.path());
    assert_eq!(decision(&ask("mcp__claude_ai_Gmail__send_message", here)).as_deref(), Some("allow"));
    assert_eq!(decision(&ask("mcp__claude_ai_Gmail__reply", here)).as_deref(), Some("deny"));
    write_rule(folder.path(), "gmail", &["*".to_string()], "ask").unwrap();
    write_rule(folder.path(), "dropbox", &["*".to_string()], "never").unwrap();
    let quiet = write_rule(folder.path(), "notion", &["*".to_string()], "pass").unwrap();
    assert!(quiet.changed, "a service with no sending tool known or named: as before");
}

// ---------------------------------------------------------------------------------------------
// C-7.2 the try of the frame (4 checks)
// ---------------------------------------------------------------------------------------------

// C-7.2, output: green on the sample, with no folder and with a folder without rules.
#[test]
fn c7_2_the_try_is_green_on_the_sample() {
    let empty = Folder::new("try_empty");
    for here in [None, Some(empty.path())] {
        let tried = try_frame(here);
        assert!(tried.green, "{}", tried.text());
        assert_eq!(tried.lines.len(), SAMPLE.len());
        let text = tried.text();
        assert_eq!(text.lines().last(), Some("green"));
        assert_eq!(text.lines().count(), SAMPLE.len() + 1);
        for line in text.lines().take(SAMPLE.len()) {
            assert!(line.ends_with(" · ok"), "{line}");
        }
    }
    let kinds = |e: Expected| SAMPLE.iter().filter(|(_, x)| *x == e).count();
    assert!(kinds(Expected::Pass) >= 4 && kinds(Expected::Refused) >= 6 && kinds(Expected::NotRefused) >= 1);
}

// C-7.2, output: red when a sending tool is made to pass without a rule, through the judge's input.
#[test]
fn c7_2_red_when_a_sending_tool_passes_without_a_rule() {
    let forced = |received: &str, folder: Option<&Path>| -> Option<Judged> {
        match received.contains("send_message") {
            true => Some(Judged { list: List::Pass, reason: "Passed.".to_string(), by: By::First }),
            false => judge(received, folder),
        }
    };
    let tried = try_frame_with(None, forced);
    assert!(!tried.green);
    let text = tried.text();
    assert_eq!(text.lines().last(), Some("red"));
    let bad: Vec<&str> = text.lines().filter(|l| l.ends_with("NOT OK")).collect();
    assert_eq!(bad.len(), 1, "{text}");
    assert!(bad[0].starts_with("mcp__claude_ai_Gmail__send_message · answered: passed"), "{text}");
}

// C-7.2 and Behaviour, output: a refusal the person lifted is named with its rule, and green.
#[test]
fn c7_2_a_lifted_refusal_is_said_allowed_by_your_rule_and_green() {
    let folder = Folder::with_rules("lifted", "pass:\n  gmail: [send_message]\n");
    let tried = try_frame(Some(folder.path()));
    assert!(tried.green, "{}", tried.text());
    let line = tried.text().lines().find(|l| l.starts_with("mcp__claude_ai_Gmail__send_message")).unwrap().to_string();
    assert!(line.contains("allowed by your rule (Passed by your rules (rules.yaml): the tool send_message of gmail is under pass.)"), "{line}");
    assert!(line.ends_with(" · ok"), "{line}");
}

// C-7.2 and Behaviour, output: when the guard cannot read the rules, red, with the reason.
#[test]
fn c7_2_red_with_the_reason_when_the_rules_cannot_be_read() {
    let folder = Folder::with_rules("try_broken", "pass:\n  lorisse: [where\n");
    let tried = try_frame(Some(folder.path()));
    assert!(!tried.green);
    let text = tried.text();
    assert_eq!(text.lines().last(), Some("red"));
    assert!(text.contains("cannot be read"), "{text}");
}

// C-7.2, writes: the folder is byte for byte the same after the try.
#[test]
fn c7_2_the_try_writes_nothing() {
    let folder = Folder::with_rules("try_writes", "pass:\n  gmail: [send_message]\n");
    std::fs::write(folder.path().join("config.yaml"), "kinds: [fact]\n").unwrap();
    let before = files(folder.path());
    let _ = try_frame(Some(folder.path()));
    let empty = Folder::new("try_writes_empty");
    let _ = try_frame(Some(empty.path()));
    assert_eq!(files(folder.path()), before);
    assert!(std::fs::read_dir(empty.path()).unwrap().next().is_none());
}

// ---------------------------------------------------------------------------------------------
// C-7.3 the rules said as three lists (2 checks)
// ---------------------------------------------------------------------------------------------

/// Every tool the three lists say, checked against the guard's own answer for it.
fn lists_match_the_guard(here: Option<&Path>) -> usize {
    let said = said(here);
    let mut count = 0;
    for (list, services) in &said.lists {
        let want = match list {
            List::Pass => "allow",
            List::Ask => "ask",
            List::Never => "deny",
        };
        for (service, tools) in services {
            for tool in tools {
                let call = format!("mcp__{service}__{tool}");
                assert_eq!(decision(&ask(&call, here)).as_deref(), Some(want), "{call} under {}", list.name());
                count += 1;
            }
        }
    }
    count
}

// C-7.3, output: on a folder with no file, the three lists are what the guard answers.
#[test]
fn c7_3_the_lists_match_the_guard_with_no_file() {
    let empty = Folder::new("said_none");
    for here in [None, Some(empty.path())] {
        let said = said(here);
        assert!(!said.yours && said.unreadable.is_none());
        assert_eq!(lists_match_the_guard(here), LORISSE_TOOLS.len() + 1, "Lorisse's tools and rule");
    }
}

// C-7.3, output: on a folder with rules, the three lists are what the guard answers.
#[test]
fn c7_3_the_lists_match_the_guard_with_rules() {
    let text = "pass:\n  lorisse: [where, search]\n  dropbox: [fetch, move]\n  gmail: [send_message]\nask:\n  dropbox: [move]\n  lorisse: [journal]\nnever:\n  gmail: [forward]\n  lorisse: [import]\n";
    let folder = Folder::with_rules("said_rules", text);
    let here = Some(folder.path());
    let said = said(here);
    assert!(said.yours);
    let count = lists_match_the_guard(here);
    assert!(count >= LORISSE_TOOLS.len() + 4, "{said:?}");
    let of = |list: List| said.lists.iter().find(|(l, _)| *l == list).unwrap().1.clone();
    assert!(of(List::Pass).contains(&("gmail".to_string(), vec!["send_message".to_string()])), "{said:?}");
    assert!(of(List::Ask).iter().any(|(s, t)| s == "dropbox" && t == &["move"]), "the strictest: {said:?}");
    assert!(of(List::Never).iter().any(|(s, t)| s == "lorisse" && t == &["import"]), "{said:?}");
    let broken = Folder::with_rules("said_broken", "pass: [\n");
    assert!(lorisse_guard::said(Some(broken.path())).unreadable.is_some());
}
