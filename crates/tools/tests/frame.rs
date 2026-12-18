//! The guard's VALIDATION.md table, the rows the program carries: C-7.2 the try of the frame, the
//! program started with the word `check`, free and held, on temporary copies of the sample; C-7.3
//! the tool `rules` and the line `plop` gives of it. The guard crate's own tests hold the rest.

mod common;

use std::process::Output;

use common::*;

/// The program started with `check` on `folder`, with these variables more; its output.
fn check(folder: &std::path::Path, more: &[(&str, &str)]) -> Output {
    let setting = folder.to_string_lossy().into_owned();
    let mut env = vec![(SETTING, setting.as_str())];
    env.extend_from_slice(more);
    let mut cmd = program(&env, None);
    cmd.arg("check");
    cmd.output().expect("the program runs")
}

fn text(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).unwrap()
}

// ---------------------------------------------------------------------------------------------
// guard C-7.2 the try of the frame, by the program (3 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn guard_c_7_2_check_is_green_on_the_sample_and_writes_nothing() {
    let copy = Temp::sample("check_green");
    let before = files_of(copy.path());
    let out = check(copy.path(), &[]);
    let said = text(&out);
    println!("{said}");
    assert_eq!(out.status.code(), Some(0), "{said}");
    assert_eq!(said.lines().last(), Some("green"), "{said}");
    assert_eq!(said.lines().count(), lorisse_guard::SAMPLE.len() + 1, "{said}");
    assert!(said.lines().any(|l| l.starts_with("mcp__claude_ai_Gmail__send_message · answered: refused by the frame")), "{said}");
    assert_eq!(files_of(copy.path()), before, "nothing written");
    let held = check(copy.path(), &[(SEE, "club")]);
    assert_eq!(held.status.code(), Some(0), "held, the same: {}", text(&held));
    let shut = check(copy.path(), &[(SEE, "")]);
    assert_eq!(shut.status.code(), Some(0), "held shut, the same: {}", text(&shut));
    assert_eq!(files_of(copy.path()), before, "nothing written");
}

#[test]
fn guard_c_7_2_check_names_a_lifted_refusal_with_its_rule_and_stays_green() {
    let copy = Temp::sample("check_lifted");
    copy.write("rules.yaml", "pass:\n  gmail: [send_message]\n");
    let out = check(copy.path(), &[]);
    let said = text(&out);
    assert_eq!(out.status.code(), Some(0), "{said}");
    let line = said.lines().find(|l| l.starts_with("mcp__claude_ai_Gmail__send_message")).unwrap();
    assert!(line.contains("allowed by your rule") && line.ends_with(" · ok"), "{line}");
}

#[test]
fn guard_c_7_2_check_is_red_with_the_reason_when_the_rules_cannot_be_read() {
    let copy = Temp::sample("check_red");
    copy.write("rules.yaml", "pass:\n  lorisse: [where\n");
    let out = check(copy.path(), &[]);
    let said = text(&out);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert_eq!(said.lines().last(), Some("red"), "{said}");
    assert!(said.contains("cannot be read") && said.contains("NOT OK"), "{said}");
}

// ---------------------------------------------------------------------------------------------
// guard C-7.3 the rules said as three lists, by the tool `rules` (2 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn guard_c_7_3_rules_says_three_lists_and_how_a_refusal_is_lifted() {
    let copy = Temp::sample("rules_lists");
    let none = ask_one(copy.path(), "rules", "{}");
    println!("{none}");
    let blocks: Vec<&str> = none.split("\n\n").collect();
    assert!(blocks.iter().any(|b| b.starts_with("Runs by itself:\n- lorisse: where, plop, search")), "{none}");
    assert!(blocks.iter().any(|b| *b == "Asks you first:\n- lorisse: rule\n- a change of your rules file (rules.yaml) by one of the Claude app's file tools"), "{none}");
    let never = format!("Never happens:\n- {}", lorisse_guard::FRAME_LINE);
    assert!(blocks.iter().any(|b| *b == never), "{none}");
    assert!(none.contains("A refusal is lifted one tool at a time"), "{none}");
    assert!(none.contains("You have no rules file (rules.yaml) yet"), "{none}");
    copy.write("rules.yaml", "pass:\n  gmail: [send_message]\nnever:\n  dropbox: [delete]\n");
    let mine = ask_one(copy.path(), "rules", "{}");
    assert!(mine.contains("- gmail: send_message"), "{mine}");
    assert!(mine.contains("Never happens:\n- dropbox: delete\n- anything of another service"), "{mine}");
    copy.write("rules.yaml", "pass: [\n");
    let broken = ask_one(copy.path(), "rules", "{}");
    assert!(broken.contains("cannot be read") && broken.contains("Runs by itself:\n- nothing"), "{broken}");
}

#[test]
fn guard_c_7_3_plop_names_the_tool_rules() {
    let copy = Temp::sample("rules_plop");
    let got = ask_one(copy.path(), "plop", "{}");
    let line = "To say what runs by itself, what asks the person first and what never happens, call rules.";
    assert!(got.split("\n\n").any(|p| p == line), "{got}");
    assert!(got.contains("No service besides Lorisse's own is ruled yet"), "what plop said is kept: {got}");
}
