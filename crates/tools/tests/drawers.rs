//! The VALIDATION.md tables for the drawers, one test a check: drawers C-4.1 to C-4.5, opening
//! C-6.1 and C-6.2, first_day C-5.1, the five
//! Behaviour rows of `drawer` and `move`, and the person's settings kept line by line. The
//! program is started and asked over stdin, without Claude, on temporary copies of the sample,
//! made git folders when a check reads the history; `start` runs with a home of its own.

mod common;

use std::fs;
use std::path::Path;

use common::*;

fn read_file(dir: &Path, rel: &str) -> String {
    fs::read_to_string(dir.join(rel)).unwrap()
}

fn files_of_head(dir: &Path) -> Vec<String> {
    let out = run_git(dir, &["show", "--no-renames", "--name-only", "--format=", "HEAD"]);
    out.lines().filter(|l| !l.trim().is_empty()).map(String::from).collect()
}

fn subject_of_head(dir: &Path) -> String {
    run_git(dir, &["log", "-1", "--format=%s"]).trim().to_string()
}

fn head(dir: &Path) -> String {
    run_git(dir, &["rev-parse", "HEAD"]).trim().to_string()
}

fn shown(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// The lines of the state `plop` gives that list the repositories.
fn repo_lines(got: &str) -> Vec<String> {
    let state = got.split("\n\n").find(|p| p.starts_with("The memory folder: ")).unwrap();
    let lines: Vec<&str> = state.lines().collect();
    let from = lines.iter().position(|l| *l == "Its repositories, each with what it is for:").expect("the repositories' heading");
    lines[from + 1..].iter().take_while(|l| l.starts_with("- ")).map(|l| l.to_string()).collect()
}

const GARDEN: &str = r#"{"name":"Garden work","about":"The garden design clients, their plans and their budgets."}"#;

const GARDEN_LINE: &str = "  - { name: Garden work, folder: garden-work, prefix: G, about: \"The garden design clients, their plans and their budgets.\" }";

// ---------------------------------------------------------------------------------------------
// drawers C-4.1 a repository made: its folder, its numbering, its line in the settings with the lines
// there left as they were; one commit and its undo; a memory filed in it at once (3 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn drawers_c_4_1_a_drawer_is_made_its_folder_its_numbering_and_its_line_the_lines_there_left() {
    let copy = Temp::git_sample("drawer_made");
    let before = read_file(copy.path(), "config.yaml");
    let commits = log(copy.path()).len();
    let said = ask_one(copy.path(), "drawer", GARDEN);
    assert!(said.starts_with("Made the repository Garden work: its folder garden-work, its memories numbered G-0001 on, in one commit of home ("), "{said}");
    assert!(said.ends_with("File in it with \"repository\": \"Garden work\"."), "{said}");
    assert_eq!(read_file(copy.path(), "garden-work/ids.json"), "{\n  \"G\": 0\n}\n");
    let after = read_file(copy.path(), "config.yaml");
    let mut want: Vec<&str> = before.lines().collect();
    want.push(GARDEN_LINE);
    assert_eq!(after.lines().collect::<Vec<_>>(), want, "one line added after the last row, the rest as it was");
    assert_eq!(log(copy.path()).len(), commits + 1, "one commit");
    assert!(log(copy.path())[0].contains(" lorisse@local "), "{:?}", log(copy.path()));
    assert_eq!(files_of_head(copy.path()), ["config.yaml", "garden-work/ids.json"]);
    assert_eq!(subject_of_head(copy.path()), "drawer(garden-work): the repository Garden work made, numbered G");
    assert_eq!(run_git(copy.path(), &["status", "--porcelain"]), "");
}

#[test]
fn drawers_c_4_1_undo_takes_a_drawer_back_and_refuses_once_something_is_filed_in_it() {
    let copy = Temp::git_sample("drawer_undo");
    let before = files_of(copy.path());
    ask_one(copy.path(), "drawer", GARDEN);
    let back = ask_one(copy.path(), "undo", "{}");
    assert!(back.starts_with("Taken back: \"drawer(garden-work): the repository Garden work made, numbered G\""), "{back}");
    assert_eq!(files_of(copy.path()), before, "the line and the folder are gone");
    assert!(!copy.path().join("garden-work").exists());
    assert_eq!(run_git(copy.path(), &["status", "--porcelain"]), "");
    ask_one(copy.path(), "drawer", GARDEN);
    let made = head(copy.path());
    let filed = ask_one(copy.path(), "remember", r#"{"title":"The house on the hill","text":"A first client.","repository":"Garden work"}"#);
    assert!(filed.starts_with("Filed as G-0001 [Garden work]"), "{filed}");
    let held = files_of(copy.path());
    let refused = ask_one(copy.path(), "undo", &format!(r#"{{"change":"{made}"}}"#));
    assert!(refused.starts_with("Nothing was written: something was filed in the repository Garden work since it was made"), "{refused}");
    assert_eq!(refused.matches(". ").count(), 0, "one sentence: {refused}");
    assert_eq!(files_of(copy.path()), held, "nothing written");
}

#[test]
fn drawers_c_4_1_a_memory_is_filed_in_a_new_drawer_at_the_next_call_and_without_git_it_is_made_all_the_same() {
    let copy = Temp::git_sample("drawer_at_once");
    let setting = copy.path().to_string_lossy().into_owned();
    let mut live = Live::start(&[(SETTING, &setting)]);
    live.ask("drawer", r#"{"name":"Clients","about":"Each client of the garden design work."}"#);
    let filed = live.ask("remember", r#"{"title":"The house on the hill","text":"Her budget is 4000.","repository":"Clients"}"#);
    assert!(copy.path().join("clients/memories").is_dir(), "filed in its folder");
    let config = read_file(copy.path(), "config.yaml");
    assert!(config.contains("name: Clients, folder: clients, prefix: CL,"), "C is the club's, so two letters: {config}");
    assert!(filed.starts_with("Filed as CL-0001 [Clients]"), "{filed}");
    let plain = Temp::sample("drawer_no_git");
    let said = ask_one(plain.path(), "drawer", GARDEN);
    assert!(said.starts_with("Made the repository Garden work: its folder garden-work, its memories numbered G-0001 on. File in it"), "{said}");
    assert!(plain.path().join("garden-work/ids.json").is_file());
    assert!(read_file(plain.path(), "config.yaml").contains(GARDEN_LINE));
    let filed = ask_one(plain.path(), "remember", r#"{"title":"A plan","text":"Roses on the left.","repository":"Garden work"}"#);
    assert!(filed.starts_with("Filed as G-0001 [Garden work]"), "{filed}");
}

// ---------------------------------------------------------------------------------------------
// opening C-6.1 each repository said with what it is for by `plop` (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn opening_c_6_1_plop_says_each_repository_one_a_line_with_what_it_is_for() {
    let copy = Temp::git_sample("drawer_plop");
    let config = read_file(copy.path(), "config.yaml");
    let bare = config.replace(", about: \"The sports club: its keys, its meetings, its members.\"", "");
    assert_ne!(bare, config, "the sample says what the club is for");
    fs::write(copy.path().join("config.yaml"), bare).unwrap();
    run_git(copy.path(), &["-c", "maintenance.auto=false", "-c", "gc.auto=0", "commit", "-q", "-am", "the club says nothing"]);
    ask_one(copy.path(), "drawer", GARDEN);
    let got = ask_one(copy.path(), "plop", "{}");
    assert_eq!(
        repo_lines(&got),
        [
            "- home: The house, the garden and the people who work on them.",
            "- club",
            "- office (confidential, kept apart): The work at the office: its equipment and its leases.",
            "- Garden work: The garden design clients, their plans and their budgets.",
        ],
        "{got}"
    );
}

// ---------------------------------------------------------------------------------------------
// drawers C-4.2 a memory moved, several at once: the number, the text, the links and the files kept, a
// link to it still followed; one commit and its undo (3 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn drawers_c_4_2_a_memory_moves_with_its_number_its_text_its_header_and_its_files() {
    let copy = Temp::git_sample("move_one");
    let mine = Temp::empty("move_one_src");
    let source = mine.path().join("invoice-2031.pdf");
    fs::write(&source, b"%PDF-1.4 an invented invoice\n").unwrap();
    ask_one(copy.path(), "attach", &format!(r#"{{"piece":"M-0001","path":"{}"}}"#, shown(&source)));
    let before = read_file(copy.path(), "memories/M-0001.md");
    let said = ask_one(copy.path(), "move", r#"{"pieces":["m-1"],"repository":"Club"}"#);
    assert!(said.starts_with("Moved M-0001 to club: it keeps its number, its text, its links and its files, in one commit of home ("), "{said}");
    assert!(said.ends_with("undo puts it back."), "{said}");
    assert!(!copy.path().join("memories/M-0001.md").exists() && !copy.path().join("memories/M-0001").exists());
    let after = read_file(copy.path(), "club/memories/M-0001.md");
    assert_eq!(after, before.replace("path: memories/M-0001/", "path: club/memories/M-0001/"), "only the file's path changes");
    assert_eq!(fs::read(copy.path().join("club/memories/M-0001/invoice-2031.pdf")).unwrap(), b"%PDF-1.4 an invented invoice\n");
    let read = ask_one(copy.path(), "read", r#"{"piece":"M-0001"}"#);
    assert!(read.contains("M-0001 [club] · The boiler's contract") && read.contains("Repository: club"), "{read}");
    let last = copy.path().file_name().unwrap().to_string_lossy().into_owned();
    let file = read.lines().find(|l| l.starts_with("- invoice-2031.pdf: ")).expect("the file is named");
    assert!(file.ends_with(&format!("/{last}/club/memories/M-0001/invoice-2031.pdf")), "{read}");
    let found = ask_one(copy.path(), "search", r#"{"text":"yearly service"}"#);
    assert!(found.contains("M-0001 [club] · The boiler's contract"), "{found}");
    assert_eq!(run_git(copy.path(), &["status", "--porcelain"]), "");
}

#[test]
fn drawers_c_4_2_several_move_in_one_commit_and_a_link_to_one_still_leads_to_it() {
    let copy = Temp::git_sample("move_several");
    let commits = log(copy.path()).len();
    let said = ask_one(copy.path(), "move", r#"{"pieces":["M-0001","M-0003"],"repository":"club"}"#);
    assert!(said.starts_with("Moved M-0001 and M-0003 to club: each keeps its number"), "{said}");
    assert_eq!(log(copy.path()).len(), commits + 1, "one commit");
    assert!(log(copy.path())[0].contains(" lorisse@local "), "{:?}", log(copy.path()));
    assert_eq!(subject_of_head(copy.path()), "move(M-0001, M-0003): to club");
    assert_eq!(
        files_of_head(copy.path()),
        ["club/memories/M-0001.md", "club/memories/M-0003.md", "memories/M-0001.md", "memories/M-0003.md"]
    );
    let links = ask_one(copy.path(), "links", r#"{"piece":"M-0002"}"#);
    assert!(links.contains("- M-0001 [club] · The boiler's contract"), "the link still leads to it: {links}");
    let back = ask_one(copy.path(), "links", r#"{"piece":"M-0001"}"#);
    assert!(back.contains("Linked from:\n- M-0002 [home]"), "{back}");
}

#[test]
fn drawers_c_4_2_undo_puts_them_back_and_a_moved_number_is_never_given_again() {
    let copy = Temp::git_sample("move_undo");
    let before = files_of(copy.path());
    ask_one(copy.path(), "move", r#"{"pieces":"M-0002, M-0003","repository":"club"}"#);
    let back = ask_one(copy.path(), "undo", "{}");
    assert!(back.starts_with("Taken back: \"move(M-0002, M-0003): to club\""), "{back}");
    assert_eq!(files_of(copy.path()), before, "every file back as it was");
    assert_eq!(run_git(copy.path(), &["status", "--porcelain"]), "");
    let filed = ask_one(copy.path(), "remember", r#"{"title":"The gutter","text":"Cleaned in October."}"#);
    assert!(filed.starts_with("Filed as M-0007 [home]"), "{filed}");
    let moved = ask_one(copy.path(), "move", r#"{"pieces":["M-0007"],"repository":"club"}"#);
    assert!(moved.starts_with("Moved M-0007 to club"), "{moved}");
    assert!(files_of_head(copy.path()).contains(&"ids.json".to_string()), "the root's counter keeps it in the same commit");
    let next = ask_one(copy.path(), "remember", r#"{"title":"The fence","text":"Painted in May."}"#);
    assert!(next.starts_with("Filed as M-0008 [home]"), "M-0007 is never given again: {next}");
}

// ---------------------------------------------------------------------------------------------
// drawers C-4.3 a repository made confidential and open to Claude, read and written; a move out of a
// confidential one refused (2 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn drawers_c_4_3_a_drawer_kept_apart_is_confidential_open_to_claude_read_and_written() {
    let copy = Temp::git_sample("drawer_apart");
    let said = ask_one(copy.path(), "drawer", r#"{"name":"Health","about":"The doctors and the treatments.","apart":true}"#);
    assert!(said.starts_with("Made the repository Health, kept apart: confidential and open to Claude"), "{said}");
    let config = read_file(copy.path(), "config.yaml");
    assert!(config.ends_with("  - { name: Health, folder: health, confidential: true, providers: [anthropic], prefix: H, about: \"The doctors and the treatments.\" }\n"), "{config}");
    let filed = ask_one(copy.path(), "remember", r#"{"title":"The dentist","text":"Every six months.","repository":"Health"}"#);
    assert!(filed.starts_with("Filed as H-0001 [Health]"), "{filed}");
    let read = ask_one(copy.path(), "read", r#"{"piece":"H-0001"}"#);
    assert!(read.contains("Repository: Health") && read.contains("Every six months."), "{read}");
    let plop = ask_one(copy.path(), "plop", "{}");
    assert!(repo_lines(&plop).contains(&"- Health (confidential, kept apart): The doctors and the treatments.".to_string()), "{plop}");
}

#[test]
fn drawers_c_4_3_a_piece_goes_into_a_confidential_repository_and_never_out_of_one() {
    let copy = Temp::git_sample("move_apart");
    let into = ask_one(copy.path(), "move", r#"{"pieces":["M-0003"],"repository":"office"}"#);
    assert!(into.starts_with("Moved M-0003 to office"), "{into}");
    let before = files_of(copy.path());
    let commits = log(copy.path());
    for args in [r#"{"pieces":["O-0001"],"repository":"home"}"#, r#"{"pieces":["M-0003"],"repository":"club"}"#] {
        let said = ask_one(copy.path(), "move", args);
        assert!(said.starts_with("Nothing was written: ") && said.contains("never takes a piece out of a confidential repository"), "{said}");
        assert_eq!(said.matches(". ").count(), 0, "one sentence: {said}");
        assert_eq!(files_of(copy.path()), before, "{said}");
    }
    let hidden = ask_one(copy.path(), "move", r#"{"pieces":["M-0006"],"repository":"home"}"#);
    assert_eq!(hidden, "No piece has the number M-0006.");
    assert_eq!(log(copy.path()), commits);
}

// ---------------------------------------------------------------------------------------------
// opening C-6.2 the three rules among those `plop` gives (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn opening_c_6_2_the_rules_of_plop_say_when_a_drawer_is_made_a_piece_moved_and_never_to_ask() {
    let copy = Temp::sample("drawer_rules");
    let got = ask_one(copy.path(), "plop", "{}");
    let rules = got.split("\n\n").last().unwrap();
    assert!(rules.starts_with("The rules of keeping:"), "{got}");
    for said in [
        "- A subject that keeps coming and has no repository of its own gets one (drawer), inside the repository it belongs to when that one is kept apart, said in one line.",
        "- A piece found in the wrong repository is moved (move).",
        "- Never ask the person where a thing goes: choose the repository yourself.",
    ] {
        assert!(rules.lines().any(|l| l == said), "{said}: {rules}");
    }
}

// ---------------------------------------------------------------------------------------------
// first_day C-5.1 what `start` tells Claude to ask and to do (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn first_day_c_5_1_start_tells_claude_to_let_the_person_talk_and_to_make_the_drawers_by_itself() {
    let home = Temp::empty("drawer_start_home");
    let global = Temp::empty("drawer_start_git");
    global.write("gitconfig", "");
    let cwd = Temp::empty("drawer_start_cwd");
    let home_text = home.path().to_string_lossy().into_owned();
    let global_text = global.path().join("gitconfig").to_string_lossy().into_owned();
    let env = [(HOME, home_text.as_str()), ("GIT_CONFIG_GLOBAL", global_text.as_str()), ("GIT_CONFIG_NOSYSTEM", "1")];
    let said = ask(&env, Some(cwd.path()), &[("start", r#"{"name":"Sam Example"}"#)]).remove(0);
    let next = said.split("\n\n").find(|p| p.starts_with("What to do next")).expect("what to do next");
    for part in [
        "open questions, a few at a time, never a form",
        "who they are, what fills their days, what they would hate to lose, what must never mix",
        "make the repositories by yourself with drawer",
        "kept apart (apart: true) when they say something must never mix",
        "File what they said as memories with remember, each in the repository it belongs to",
        "say in three lines at most what you made",
    ] {
        assert!(next.contains(part), "{part}: {next}");
    }
    assert!(said.find("What to do next").unwrap() < said.find("```").unwrap(), "before the block: {said}");
}

// ---------------------------------------------------------------------------------------------
// The two Behaviour rows of the drawers, and the settings kept line by line
// ---------------------------------------------------------------------------------------------

#[test]
fn behaviour_a_drawer_with_a_name_already_taken_is_one_sentence_naming_it_and_nothing_written() {
    let copy = Temp::git_sample("drawer_taken");
    let before = files_of(copy.path());
    let commits = log(copy.path());
    for (name, there) in [("CLUB", "club"), ("Home", "home"), ("office", "office")] {
        let said = ask_one(copy.path(), "drawer", &format!(r#"{{"name":"{name}","about":"Anything."}}"#));
        assert_eq!(said, format!("The repository {there} is there already, under that name: nothing was written; file in it, or choose another name."));
    }
    let apart = ask_one(copy.path(), "drawer", r#"{"name":"Confidential","about":"Anything."}"#);
    assert!(apart.starts_with("Nothing was written: confidential is the name of the folder's confidential part"), "{apart}");
    assert_eq!(files_of(copy.path()), before);
    assert_eq!(log(copy.path()), commits);
}

#[test]
fn behaviour_a_move_to_the_repository_a_piece_is_in_is_one_sentence_and_nothing_written() {
    let copy = Temp::git_sample("move_there");
    let before = files_of(copy.path());
    let commits = log(copy.path());
    let said = ask_one(copy.path(), "move", r#"{"pieces":["M-0002"],"repository":"HOME"}"#);
    assert_eq!(said, "M-0002 is in home already: nothing was written.");
    let both = ask_one(copy.path(), "move", r#"{"pieces":["C-0001","M-0002"],"repository":"home"}"#);
    assert!(both.starts_with("Moved C-0001 to home") && both.ends_with("M-0002 was there already."), "{both}");
    let back = ask_one(copy.path(), "undo", "{}");
    assert!(back.starts_with("Taken back: \"move(C-0001): to home\""), "{back}");
    assert_eq!(files_of(copy.path()), before);
    for (args, want) in [
        (r#"{"pieces":["M-0099"],"repository":"club"}"#, "No piece has the number M-0099."),
        (r#"{"pieces":["Sam Example"],"repository":"club"}"#, "people/sam-example is a person: only a memory is moved; nothing was written."),
        (r#"{"pieces":["M-0002"],"repository":"garage"}"#, "Nothing was written: no repository is named garage: the repositories are home, club, office."),
    ] {
        assert_eq!(ask_one(copy.path(), "move", args), want);
    }
    assert_eq!(files_of(copy.path()), before);
    assert_eq!(log(copy.path()).len(), commits.len() + 2, "the move and its undo, nothing else");
}

#[test]
fn a_settings_file_with_comments_and_an_odd_layout_keeps_every_old_line() {
    let copy = Temp::git_sample("drawer_layout");
    let odd = "# My settings, my way.\r\n\r\nkinds:   [fact, decision, preference, idea, need]   # what I keep\r\n# below, the folders\r\nrepos:\r\n    # the root first\r\n    -   name: home\r\n        folder: .\r\n\r\n    - name: club     # the club\r\n      folder: club\r\n      prefix: C\r\n\r\n# the end of the repositories\r\nsources: [phone, chat, agent, console, app]\r\nperson_sections: [What I know, How I handle]\r\n";
    fs::write(copy.path().join("config.yaml"), odd).unwrap();
    run_git(copy.path(), &["-c", "maintenance.auto=false", "-c", "gc.auto=0", "commit", "-q", "-am", "my own layout"]);
    let said = ask_one(copy.path(), "drawer", GARDEN);
    assert!(said.starts_with("Made the repository Garden work"), "{said}");
    let after = read_file(copy.path(), "config.yaml");
    let old: Vec<&str> = odd.split_inclusive('\n').collect();
    let new: Vec<&str> = after.split_inclusive('\n').collect();
    assert_eq!(new.len(), old.len() + 4, "four lines added, one key a line: {after}");
    let added = &new[12..16];
    assert_eq!(&new[..12], &old[..12], "every line before, byte for byte");
    assert_eq!(&new[16..], &old[12..], "every line after, byte for byte");
    assert_eq!(
        added,
        [
            "    - name: Garden work\r\n",
            "      folder: garden-work\r\n",
            "      prefix: G\r\n",
            "      about: \"The garden design clients, their plans and their budgets.\"\r\n",
        ]
    );
    let filed = ask_one(copy.path(), "remember", r#"{"title":"A plan","text":"Roses on the left.","repository":"Garden work"}"#);
    assert!(filed.starts_with("Filed as G-0001 [Garden work]"), "{filed}");
    let bare = Temp::git_sample("drawer_no_repos");
    let config = read_file(bare.path(), "config.yaml");
    let cut = config.find("# Three repositories").unwrap();
    let mine = config[..cut].to_string();
    fs::write(bare.path().join("config.yaml"), &mine).unwrap();
    fs::remove_dir_all(bare.path().join("office")).unwrap();
    fs::remove_dir_all(bare.path().join("club")).unwrap();
    run_git(bare.path(), &["-c", "maintenance.auto=false", "-c", "gc.auto=0", "commit", "-q", "-am", "the root alone"]);
    let root_name = bare.path().file_name().unwrap().to_string_lossy().into_owned();
    ask_one(bare.path(), "drawer", GARDEN);
    let after = read_file(bare.path(), "config.yaml");
    assert!(after.starts_with(&mine), "{after}");
    let tail = &after[mine.len()..];
    assert_eq!(tail, format!("repos:\n  - {{ name: {root_name}, folder: . }}\n{GARDEN_LINE}\n"));
    let plop = ask_one(bare.path(), "plop", "{}");
    assert!(repo_lines(&plop)[0] == format!("- {root_name}"), "the root keeps the name it had: {plop}");
}

// =============================================================================================
// A drawer inside a repository: drawers C-4.4, C-4.5, opening C-6.1, three Behaviour rows
// =============================================================================================

const DEV: &str = r#"{"name":"dev","about":"The development work: its builds and its releases.","in":"office"}"#;

const DEV_ROW: &str = "repos:\n  - { name: dev, folder: dev, prefix: D, about: \"The development work: its builds and its releases.\" }\n";

const LEASES: &str = r#"{"name":"leases","about":"The leases of the office: cars and machines.","in":"Office"}"#;

const BUILD: &str = r#"{"title":"The build server","text":"Ordered on Monday.","repository":"office/dev"}"#;

/// A copy of the sample where the office keeps a history of its own, ignored by the root's.
fn office_with_its_own_history(tag: &str) -> Temp {
    let copy = Temp::sample(tag);
    copy.write(".gitignore", "office/\n");
    make_git(copy.path());
    make_git(&copy.path().join("office"));
    copy
}

/// Every line of the state `plop` gives that lists a repository, one inside another included.
fn all_repo_lines(got: &str) -> Vec<String> {
    let state = got.split("\n\n").find(|p| p.starts_with("The memory folder: ")).unwrap();
    let lines: Vec<&str> = state.lines().collect();
    let from = lines.iter().position(|l| *l == "Its repositories, each with what it is for:").expect("the repositories' heading");
    let listed = |l: &&&str| l.starts_with("- ") || l.starts_with("  - ");
    lines[from + 1..].iter().take_while(listed).map(|l| l.to_string()).collect()
}

/// The line of the state that counts the memories.
fn holds_line(got: &str) -> String {
    got.lines().find(|l| l.starts_with("It holds ")).unwrap_or_else(|| panic!("{got}")).to_string()
}

fn commit_all(dir: &Path, message: &str) {
    run_git(dir, &["-c", "maintenance.auto=false", "-c", "gc.auto=0", "commit", "-q", "-am", message]);
}

// ---------------------------------------------------------------------------------------------
// drawers C-4.4 the folder, counter and line made there and nothing in the root's settings; one
// commit in that history and its undo; the name with its parent in a filing's line; a filing
// numbered from its own counter (4 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn drawers_c_4_4_a_drawer_inside_writes_its_folder_its_counter_and_its_line_there_and_nothing_in_the_root_s_settings() {
    let copy = Temp::git_sample("inside_made");
    let root_before = read_file(copy.path(), "config.yaml");
    let said = ask_one(copy.path(), "drawer", DEV);
    assert!(said.starts_with("Made the repository office/dev inside office, kept apart with it (confidential and open to Claude): its folder office/dev, its memories numbered D-0001 on, in one commit of home ("), "{said}");
    assert!(said.ends_with("); undo takes it back while nothing is filed in it. File in it with \"repository\": \"office/dev\"."), "{said}");
    assert_eq!(read_file(copy.path(), "office/drawers.yaml"), DEV_ROW, "the file made: the one key and the row");
    assert_eq!(read_file(copy.path(), "office/dev/ids.json"), "{\n  \"D\": 0\n}\n");
    assert_eq!(read_file(copy.path(), "config.yaml"), root_before, "nothing in the root's settings");
    assert_eq!(files_of_head(copy.path()), ["office/dev/ids.json", "office/drawers.yaml"]);
    assert_eq!(subject_of_head(copy.path()), "drawer(office/dev): the repository office/dev made, numbered D");
    let second = ask_one(copy.path(), "drawer", LEASES);
    assert!(second.starts_with("Made the repository office/leases inside office"), "{second}");
    let both = format!("{DEV_ROW}  - {{ name: leases, folder: leases, prefix: L, about: \"The leases of the office: cars and machines.\" }}\n");
    assert_eq!(read_file(copy.path(), "office/drawers.yaml"), both, "the second line after the first");
    assert_eq!(read_file(copy.path(), "config.yaml"), root_before);
    assert_eq!(run_git(copy.path(), &["status", "--porcelain"]), "");
}

#[test]
fn drawers_c_4_4_a_drawer_inside_is_one_commit_of_that_repository_s_history_and_undo_takes_it_back() {
    let copy = office_with_its_own_history("inside_undo");
    let office = copy.path().join("office");
    let root_log = log(copy.path());
    let office_log = log(&office).len();
    let office_before = files_of(&office);
    let said = ask_one(copy.path(), "drawer", DEV);
    assert!(said.contains(", in one commit of office ("), "{said}");
    assert_eq!(log(&office).len(), office_log + 1, "one commit in the office's history");
    assert!(log(&office)[0].contains(" lorisse@local "), "{:?}", log(&office));
    assert_eq!(log(copy.path()), root_log, "none in the root's");
    assert_eq!(files_of_head(&office), ["dev/ids.json", "drawers.yaml"]);
    assert_eq!(subject_of_head(&office), "drawer(dev): the repository office/dev made, numbered D");
    let back = ask_one(copy.path(), "undo", "{}");
    assert!(back.starts_with("Taken back: \"drawer(dev): the repository office/dev made, numbered D\""), "{back}");
    assert_eq!(files_of(&office), office_before, "the line, the file and the folder are gone");
    assert!(!office.join("dev").exists() && !office.join("drawers.yaml").exists());
    assert_eq!(run_git(&office, &["status", "--porcelain"]), "");
    assert_eq!(log(copy.path()), root_log);
}

#[test]
fn drawers_c_4_4_a_filing_s_line_names_the_drawer_with_the_repository_it_is_inside() {
    let copy = Temp::git_sample("inside_filed");
    ask_one(copy.path(), "drawer", DEV);
    let filed = ask_one(copy.path(), "remember", BUILD);
    assert!(filed.starts_with("Filed as D-0001 [office/dev]"), "{filed}");
    assert!(copy.path().join("office/dev/memories/D-0001.md").is_file());
    let read = ask_one(copy.path(), "read", r#"{"piece":"d-1"}"#);
    assert!(read.contains("D-0001 [office/dev] · The build server") && read.contains("Repository: office/dev"), "{read}");
    let found = ask_one(copy.path(), "search", r#"{"text":"build server"}"#);
    assert!(found.contains("D-0001 [office/dev] · The build server"), "{found}");
}

#[test]
fn drawers_c_4_4_a_filing_inside_is_numbered_from_the_drawer_s_own_counter() {
    let copy = Temp::git_sample("inside_counter");
    ask_one(copy.path(), "drawer", DEV);
    fs::write(copy.path().join("office/dev/ids.json"), "{\n  \"D\": 4\n}\n").unwrap();
    commit_all(copy.path(), "four given on another machine");
    let (root_ids, office_ids) = (read_file(copy.path(), "ids.json"), read_file(copy.path(), "office/ids.json"));
    let filed = ask_one(copy.path(), "remember", BUILD);
    assert!(filed.starts_with("Filed as D-0005 [office/dev]"), "{filed}");
    assert_eq!(read_file(copy.path(), "ids.json"), root_ids);
    assert_eq!(read_file(copy.path(), "office/ids.json"), office_ids);
    let office = ask_one(copy.path(), "remember", r#"{"title":"The printer","text":"Leased.","repository":"office"}"#);
    assert!(office.starts_with("Filed as O-0002 [office]"), "the office's own numbering goes on: {office}");
}

/// Store C-5.3, through the program: a repository holding only `drawers.yaml` is no memory folder.
#[test]
fn store_c_5_3_a_folder_holding_only_drawers_yaml_is_not_a_memory_folder() {
    let copy = Temp::git_sample("inside_not_memory");
    ask_one(copy.path(), "drawer", DEV);
    let office = copy.path().join("office");
    assert!(office.join("drawers.yaml").is_file() && !office.join("config.yaml").exists());
    let setting = office.to_string_lossy().into_owned();
    let said = ask(&[(SETTING, &setting)], Some(office.as_path()), &[("where", "{}")]).remove(0);
    assert!(said.starts_with(&format!("The folder given in the plugin's setting, {}, ", shown(&office))), "{said}");
    assert!(said.contains("give the folder that holds config.yaml"), "taken for one repository of a memory: {said}");
}

// ---------------------------------------------------------------------------------------------
// drawers C-4.5 confidential and open as its parent; not on this machine with it; a move inside
// the same parent; a move out refused (4 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn drawers_c_4_5_a_drawer_inside_is_confidential_and_open_to_claude_as_its_repository_is() {
    let copy = Temp::git_sample("inside_open");
    ask_one(copy.path(), "drawer", DEV);
    ask_one(copy.path(), "remember", BUILD);
    let plop = ask_one(copy.path(), "plop", "{}");
    let line = "  - office/dev (confidential, kept apart): The development work: its builds and its releases.";
    assert!(all_repo_lines(&plop).contains(&line.to_string()), "{plop}");
    let config = read_file(copy.path(), "config.yaml");
    let closed = config.replace(", providers: [anthropic]", "");
    assert_ne!(closed, config);
    fs::write(copy.path().join("config.yaml"), closed).unwrap();
    commit_all(copy.path(), "the office closed to Claude");
    let plop = ask_one(copy.path(), "plop", "{}");
    assert!(!plop.contains("office/dev"), "hidden with the office: {plop}");
    let found = ask_one(copy.path(), "search", r#"{"text":"build server"}"#);
    assert!(!found.contains("D-0001"), "{found}");
    let read = ask_one(copy.path(), "read", r#"{"piece":"D-0001"}"#);
    assert!(!read.contains("Ordered on Monday."), "{read}");
    let filed = ask_one(copy.path(), "remember", BUILD);
    assert_eq!(filed, "Lorisse writes nothing in a confidential part of the memory folder: nothing was written.");
}

#[test]
fn drawers_c_4_5_a_drawer_inside_is_not_on_this_machine_when_its_repository_is_not() {
    let copy = Temp::git_sample("inside_away");
    ask_one(copy.path(), "drawer", DEV);
    ask_one(copy.path(), "remember", BUILD);
    fs::remove_dir_all(copy.path().join("office")).unwrap();
    let plop = ask_one(copy.path(), "plop", "{}");
    assert_eq!(all_repo_lines(&plop).len(), 2, "home and club: {plop}");
    assert!(!plop.contains("office/dev"), "{plop}");
    let filed = ask_one(copy.path(), "remember", BUILD);
    assert_eq!(filed, "Nothing was written: no repository is named office/dev: the repositories are home, club.");
    let made = ask_one(copy.path(), "drawer", DEV);
    assert_eq!(made, "Nothing was written: the repository office is not on this machine.");
}

#[test]
fn drawers_c_4_5_a_move_between_a_repository_and_a_drawer_inside_it_is_one_commit_there() {
    let copy = office_with_its_own_history("inside_move");
    let office = copy.path().join("office");
    ask_one(copy.path(), "drawer", DEV);
    let root_log = log(copy.path());
    let moved = ask_one(copy.path(), "move", r#"{"pieces":["O-0001"],"repository":"office/dev"}"#);
    assert!(moved.starts_with("Moved O-0001 to office/dev: it keeps its number, its text, its links and its files, in one commit of office ("), "{moved}");
    assert_eq!(files_of_head(&office), ["dev/memories/O-0001.md", "memories/O-0001.md"]);
    assert_eq!(subject_of_head(&office), "move(O-0001): to office/dev");
    assert_eq!(log(copy.path()), root_log, "nothing in the root's history");
    let read = ask_one(copy.path(), "read", r#"{"piece":"O-0001"}"#);
    assert!(read.contains("Repository: office/dev"), "{read}");
    ask_one(copy.path(), "drawer", LEASES);
    let across = ask_one(copy.path(), "move", r#"{"pieces":["O-0001"],"repository":"office/leases"}"#);
    assert!(across.starts_with("Moved O-0001 to office/leases"), "between two inside the same: {across}");
    let back = ask_one(copy.path(), "move", r#"{"pieces":["O-0001"],"repository":"office"}"#);
    assert!(back.starts_with("Moved O-0001 to office:"), "{back}");
    assert!(office.join("memories/O-0001.md").is_file());
    assert_eq!(run_git(&office, &["status", "--porcelain"]), "");
}

#[test]
fn drawers_c_4_5_a_piece_never_leaves_a_confidential_repository_through_a_drawer_inside_it() {
    let copy = Temp::git_sample("inside_out");
    ask_one(copy.path(), "drawer", DEV);
    ask_one(copy.path(), "remember", BUILD);
    let before = files_of(copy.path());
    let commits = log(copy.path());
    for args in [r#"{"pieces":["D-0001"],"repository":"home"}"#, r#"{"pieces":["D-0001"],"repository":"club"}"#] {
        let said = ask_one(copy.path(), "move", args);
        assert_eq!(said, "Nothing was written: D-0001 is in the confidential repository office/dev, and Lorisse never takes a piece out of a confidential repository.");
    }
    assert_eq!(files_of(copy.path()), before);
    assert_eq!(log(copy.path()), commits);
}

// ---------------------------------------------------------------------------------------------
// opening C-6.1 a repository inside another said under it (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn opening_c_6_1_plop_says_two_drawers_inside_a_repository_under_it_and_counts_what_they_hold() {
    let copy = Temp::git_sample("inside_plop");
    let before = holds_line(&ask_one(copy.path(), "plop", "{}"));
    ask_one(copy.path(), "drawer", DEV);
    ask_one(copy.path(), "drawer", LEASES);
    ask_one(copy.path(), "remember", BUILD);
    let got = ask_one(copy.path(), "plop", "{}");
    assert_eq!(
        all_repo_lines(&got),
        [
            "- home: The house, the garden and the people who work on them.",
            "- club: The sports club: its keys, its meetings, its members.",
            "- office (confidential, kept apart): The work at the office: its equipment and its leases.",
            "  - office/dev (confidential, kept apart): The development work: its builds and its releases.",
            "  - office/leases (confidential, kept apart): The leases of the office: cars and machines.",
        ],
        "{got}"
    );
    assert_eq!(before, "It holds 5 memories and 1 person.", "{before}");
    assert_eq!(holds_line(&got), "It holds 6 memories and 1 person.", "the drawer's memory counted");
    assert!(got.contains("- D-0001 [office/dev] · The build server"), "{got}");
}

// ---------------------------------------------------------------------------------------------
// The three Behaviour rows of `drawer` with `in`
// ---------------------------------------------------------------------------------------------

#[test]
fn behaviour_a_drawer_in_a_repository_not_there_or_not_on_this_machine_is_one_sentence_and_nothing_written() {
    let copy = Temp::git_sample("in_nowhere");
    let config = read_file(copy.path(), "config.yaml");
    fs::write(copy.path().join("config.yaml"), format!("{config}  - {{ name: shed, folder: shed }}\n")).unwrap();
    commit_all(copy.path(), "the shed, on another machine");
    let before = files_of(copy.path());
    let commits = log(copy.path());
    for (inside, want) in [
        ("garage", "Nothing was written: no repository is named garage: the repositories are home, club, office."),
        ("shed", "Nothing was written: the repository shed is not on this machine."),
    ] {
        let args = format!(r#"{{"name":"dev","about":"Anything.","in":"{inside}"}}"#);
        assert_eq!(ask_one(copy.path(), "drawer", &args), want);
    }
    assert_eq!(files_of(copy.path()), before);
    assert_eq!(log(copy.path()), commits);
}

#[test]
fn behaviour_a_drawer_in_a_repository_itself_inside_another_is_one_sentence_naming_it() {
    let copy = Temp::git_sample("in_deeper");
    ask_one(copy.path(), "drawer", DEV);
    let before = files_of(copy.path());
    let commits = log(copy.path());
    let said = ask_one(copy.path(), "drawer", r#"{"name":"tools","about":"Anything.","in":"office/dev"}"#);
    assert_eq!(said, "Nothing was written: the repository office/dev is itself inside office, and a repository is made inside another one level deep only: make it inside office.");
    assert_eq!(files_of(copy.path()), before);
    assert_eq!(log(copy.path()), commits);
}

#[test]
fn behaviour_a_drawer_in_with_a_name_or_a_prefix_already_taken() {
    let copy = Temp::git_sample("in_taken");
    ask_one(copy.path(), "drawer", DEV);
    let before = files_of(copy.path());
    for name in ["dev", "DEV"] {
        let args = format!(r#"{{"name":"{name}","about":"Anything.","in":"office"}}"#);
        let said = ask_one(copy.path(), "drawer", &args);
        assert_eq!(said, "The repository office/dev is there already, under that name: nothing was written; file in it, or choose another name.");
    }
    assert_eq!(files_of(copy.path()), before);
    let club = ask_one(copy.path(), "drawer", r#"{"name":"Club work","about":"The office's sports club.","in":"office"}"#);
    assert!(club.contains("numbered CL-0001 on"), "C is the club's, so two letters: {club}");
    assert!(read_file(copy.path(), "office/drawers.yaml").contains("  - { name: Club work, folder: club-work, prefix: CL, about:"));
    let hand = Temp::git_sample("in_taken_hand");
    fs::write(hand.path().join("office/drawers.yaml"), "repos:\n  - { name: dev, folder: dev, prefix: C }\n").unwrap();
    let said = ask_one(hand.path(), "plop", "{}");
    assert_eq!(said, "The memory folder's settings cannot be read: office/drawers.yaml: repos: dev: the prefix C is taken in the memory.");
}
