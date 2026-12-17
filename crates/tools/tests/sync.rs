//! The VALIDATION.md table of `sync`, one test a check, the rows of `opening` C-4.7 and C-4.8,
//! and the Behaviour rows of `sync`: a person with their memory on two machines never runs git
//! and never checks. Each check runs the program over stdin on two clones of one bare remote,
//! every one of them in the test's own temporary folder; a remote is a path, never the network.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::*;

/// Two machines' copies of the sample and the bare remote they share, in one temporary folder.
struct Two {
    temp: Temp,
    remote: PathBuf,
    here: PathBuf,
    there: PathBuf,
}

/// A clone's own settings: a name for its commits, the bytes kept as they are.
fn configure(dir: &Path) {
    for (key, value) in [
        ("user.name", "sample"),
        ("user.email", "sample@example.invalid"),
        ("commit.gpgsign", "false"),
        ("core.autocrlf", "false"),
    ] {
        run_git(dir, &["config", key, value]);
    }
}

fn shown(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

impl Two {
    fn new(tag: &str) -> Two {
        let seed = Temp::git_sample(&format!("{tag}_seed"));
        Two::from_seed(tag, seed.path())
    }

    fn from_seed(tag: &str, seed: &Path) -> Two {
        let temp = Temp::empty(tag);
        let remote = temp.path().join("remote.git");
        run_git(temp.path(), &["clone", "-q", "--bare", &shown(seed), "remote.git"]);
        let two = Two { remote, here: temp.path().join("here"), there: temp.path().join("there"), temp };
        for name in ["here", "there"] {
            run_git(two.temp.path(), &["clone", "-q", "-c", "core.autocrlf=false", "remote.git", name]);
        }
        configure(&two.here);
        configure(&two.there);
        two
    }

    fn here(&self, tool: &str, args: &str) -> String {
        ask_one(&self.here, tool, args)
    }

    fn there(&self, tool: &str, args: &str) -> String {
        ask_one(&self.there, tool, args)
    }

    fn read(&self, dir: &Path, rel: &str) -> String {
        fs::read_to_string(dir.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
    }
}

fn head(dir: &Path) -> String {
    run_git(dir, &["rev-parse", "HEAD"]).trim().to_string()
}

/// The remote's branch tip, as the bare repository holds it.
fn remote_head(remote: &Path) -> String {
    run_git(remote, &["rev-parse", "HEAD"]).trim().to_string()
}

fn memory_args(title: &str, text: &str) -> String {
    format!(r#"{{"title":"{title}","text":"{text}"}}"#)
}

const IN_STEP: &str = "- home: in step already, nothing new on either side.";

/// What differs in a folder, its `.git` included, but the note git keeps of its last fetch.
fn changed_since(before: &std::collections::BTreeMap<PathBuf, Vec<u8>>, dir: &Path) -> Vec<String> {
    differences(before, &snapshot(dir)).into_iter().filter(|d| !d.contains("FETCH_HEAD")).collect()
}

// ---------------------------------------------------------------------------------------------
// sync C-4.1 arrived, left, nothing new, no remote (4 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn sync_c_4_1_what_the_other_machine_filed_arrives_with_its_count_by_repository() {
    let two = Two::new("arrived");
    let filed = two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    assert!(filed.starts_with("Filed as M-0007 [home]"), "{filed}");
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert_eq!(said, "Synced with your own remotes, one line a repository:\n- home: 1 piece arrived (1 in home), nothing left.");
    assert!(two.read(&two.here, "memories/M-0007.md").contains("Cleaned in October."));
    assert_eq!(head(&two.here), head(&two.there), "fast-forwarded, no commit of its own");
}

#[test]
fn sync_c_4_1_what_was_filed_here_leaves_to_the_remote() {
    let two = Two::new("left");
    two.here("remember", &memory_args("The gutter", "Cleaned in October."));
    two.here("journal", r#"{"text":"The roofer came.","day":"2031-04-01"}"#);
    let said = two.here("sync", "{}");
    assert_eq!(said, "Synced with your own remotes, one line a repository:\n- home: nothing arrived, 2 pieces left.");
    assert_eq!(remote_head(&two.remote), head(&two.here), "the remote holds what was filed here");
}

#[test]
fn sync_c_4_1_nothing_new_on_either_side_is_said_so_and_changes_nothing() {
    let two = Two::new("in_step");
    let before = snapshot(&two.here);
    let said = two.here("sync", "{}");
    assert_eq!(said, format!("Synced with your own remotes, one line a repository:\n{IN_STEP}"));
    let differs = changed_since(&before, &two.here);
    assert!(differs.is_empty(), "{differs:?}");
}

#[test]
fn sync_c_4_1_a_repository_with_no_remote_is_one_line_and_no_error() {
    let alone = Temp::git_sample("no_remote");
    let setting = alone.path().to_string_lossy().into_owned();
    let lines = vec![call_line(1, "sync", "{}")];
    let replies = talk_with(program(&[(SETTING, &setting)], None), &lines);
    let (said, is_error) = answer_of(&replies[0]);
    assert!(!is_error, "{said}");
    assert_eq!(said, "Synced with your own remotes, one line a repository:\n- home: no remote, so it stays on this machine.");
}

// ---------------------------------------------------------------------------------------------
// sync C-4.2 the number, a link rewritten, an attached file's folder (3 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn sync_c_4_2_a_number_given_on_both_machines_takes_the_next_free_one_here() {
    let two = Two::new("twin");
    two.here("remember", &memory_args("The fence", "Painted in May."));
    two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert_eq!(
        said,
        "Synced with your own remotes, one line a repository:\n- home: 1 piece arrived (1 in home), 1 piece left. M-0007 here is now M-0008: the other machine had filed an M-0007."
    );
    assert!(two.read(&two.here, "memories/M-0007.md").contains("Cleaned in October."), "the other's M-0007");
    let mine = two.read(&two.here, "memories/M-0008.md");
    assert!(mine.contains("id: M-0008\n") && mine.contains("Painted in May."), "{mine}");
    assert_eq!(two.read(&two.here, "ids.json"), "{\n  \"M\": 8,\n  \"T\": 5\n}\n");
    let back = two.there("sync", "{}");
    assert!(back.ends_with("- home: 1 piece arrived (1 in home), nothing left."), "{back}");
    assert_eq!(two.read(&two.there, "memories/M-0008.md"), mine);
    let next = two.there("remember", &memory_args("The hedge", "Cut in June."));
    assert!(next.starts_with("Filed as M-0009"), "{next}");
}

#[test]
fn sync_c_4_2_every_link_to_a_piece_given_a_new_number_follows_it() {
    let two = Two::new("twin_link");
    two.here("remember", &memory_args("The fence", "Painted in May."));
    two.here("link", r#"{"from":"M-0002","to":"M-0007"}"#);
    assert!(two.read(&two.here, "memories/M-0002.md").contains("links: [M-0001, M-0007]"));
    two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert!(said.contains("M-0007 here is now M-0008"), "{said}");
    let linking = two.read(&two.here, "memories/M-0002.md");
    assert!(linking.contains("links: [M-0001, M-0008]"), "{linking}");
    let links = two.here("links", r#"{"piece":"M-0008"}"#);
    assert!(links.contains("M-0002") && links.contains("Boiler serviced in March"), "{links}");
}

#[test]
fn sync_c_4_2_a_piece_given_a_new_number_takes_its_files_with_it() {
    let two = Two::new("twin_files");
    let mine = Temp::empty("twin_files_src");
    mine.write("plan.pdf", "%PDF-1.4 an invented plan");
    two.here("remember", &memory_args("The fence", "Painted in May."));
    let file = shown(&mine.path().join("plan.pdf"));
    two.here("attach", &format!(r#"{{"piece":"M-0007","path":"{file}"}}"#));
    two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    two.there("sync", "{}");
    two.here("sync", "{}");
    assert_eq!(fs::read(two.here.join("memories/M-0008/plan.pdf")).unwrap(), b"%PDF-1.4 an invented plan");
    assert!(!two.here.join("memories/M-0007").exists(), "the old folder is gone");
    let piece = two.read(&two.here, "memories/M-0008.md");
    assert!(piece.contains("path: memories/M-0008/plan.pdf"), "{piece}");
    assert_eq!(run_git(&two.here, &["status", "--porcelain"]), "");
}

// ---------------------------------------------------------------------------------------------
// sync C-4.3 new pieces on both sides, the counters, the journal's day (3 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn sync_c_4_3_new_pieces_on_both_sides_come_together_in_one_merge_by_lorisse() {
    let two = Two::new("both_new");
    two.here("remember", r#"{"title":"The club's new lock","text":"Changed in May.","repository":"club"}"#);
    two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert!(said.ends_with("- home: 1 piece arrived (1 in home), 1 piece left."), "{said}");
    let parents = run_git(&two.here, &["log", "-1", "--format=%P %ae"]);
    assert_eq!(parents.split_whitespace().count(), 3, "two parents, then the author: {parents}");
    assert!(parents.trim_end().ends_with("lorisse@local"), "{parents}");
    assert!(two.here.join("club/memories/C-0002.md").is_file() && two.here.join("memories/M-0007.md").is_file());
    assert_eq!(remote_head(&two.remote), head(&two.here), "sent");
    let undo = two.here("undo", "{}");
    assert_eq!(undo, "The last change is a sync with another machine, and undo never takes back a sync: nothing was done.");
}

#[test]
fn sync_c_4_3_a_counter_changed_on_both_sides_takes_the_highest_value() {
    let two = Two::new("counters");
    two.here("remember", &memory_args("The fence", "Painted in May."));
    two.here("remember", &memory_args("The shed", "Painted green."));
    two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert!(said.contains("M-0007 here is now M-0009"), "{said}");
    assert_eq!(two.read(&two.here, "ids.json"), "{\n  \"M\": 9,\n  \"T\": 5\n}\n");
    assert!(two.read(&two.here, "memories/M-0008.md").contains("Painted green."));
}

#[test]
fn sync_c_4_3_a_day_of_the_journal_written_on_both_machines_keeps_the_lines_of_both() {
    let two = Two::new("journal_day");
    two.here("journal", r#"{"text":"The roofer came.","day":"2031-04-01"}"#);
    two.there("journal", r#"{"text":"The chimney was swept.","day":"2031-04-01"}"#);
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert!(said.contains("1 piece arrived") && said.contains("1 piece left"), "{said}");
    let page = two.read(&two.here, "journal/2031-04-01.md");
    let swept = page.find("The chimney was swept.").expect("the other's line");
    let roofer = page.find("The roofer came.").expect("this machine's line");
    assert!(swept < roofer, "the other's first: {page}");
    assert_eq!(page.matches("The chimney was swept.").count() + page.matches("The roofer came.").count(), 2, "{page}");
}

// ---------------------------------------------------------------------------------------------
// sync C-4.4 the same piece; the folder byte for byte as before (2 checks)
// ---------------------------------------------------------------------------------------------

/// Both machines change M-0002; the other's change is on the remote.
fn same_piece(tag: &str) -> Two {
    let two = Two::new(tag);
    two.here("change", r#"{"piece":"M-0002","text":"Serviced in March, a new valve fitted."}"#);
    two.there("change", r#"{"piece":"M-0002","text":"Serviced in March, nothing to repair."}"#);
    two.there("sync", "{}");
    two
}

#[test]
fn sync_c_4_4_the_same_piece_changed_on_both_sides_is_named_and_both_versions_kept() {
    let two = same_piece("same_piece");
    let said = two.here("sync", "{}");
    assert_eq!(
        said,
        "Synced with your own remotes, one line a repository:\n- home: not brought together, because both machines changed M-0002 \"Boiler serviced in March\"; both versions are kept, this machine's here and the other's on the remote, and nothing was sent."
    );
    assert!(two.read(&two.here, "memories/M-0002.md").contains("a new valve fitted"));
    assert!(run_git(&two.remote, &["show", "HEAD:memories/M-0002.md"]).contains("nothing to repair"));
}

#[test]
fn sync_c_4_4_a_merge_given_up_leaves_the_folder_byte_for_byte_and_sends_nothing() {
    let two = same_piece("same_piece_bytes");
    let before = files_of(&two.here);
    let (mine, theirs) = (head(&two.here), remote_head(&two.remote));
    two.here("sync", "{}");
    assert_eq!(files_of(&two.here), before);
    assert_eq!(head(&two.here), mine);
    assert_eq!(remote_head(&two.remote), theirs, "nothing sent");
    assert_eq!(run_git(&two.here, &["status", "--porcelain"]), "");
}

// ---------------------------------------------------------------------------------------------
// sync C-4.10 notes of both machines on one piece kept, each once, by date; a change of one side
// and a note of the other both kept; what changed differently on both given up; with a number
// given twice in one sync; a failure midway puts everything back (8 checks)
// ---------------------------------------------------------------------------------------------

/// The text of M-0001 as the sample has it.
const M1: &str = "The boiler has a yearly service contract. Its number is written on a sticker on the boiler's side.\n";

/// A note written by hand at the end of a piece, its header's `updated:` set, in one commit.
fn noted_by_hand(dir: &Path, rel: &str, updated: &str, lines: &str) {
    let text = fs::read_to_string(dir.join(rel)).unwrap();
    let at = text.find("updated: ").unwrap() + "updated: ".len();
    let text = format!("{}{updated}{}{lines}", &text[..at], &text[at + 10..]);
    fs::write(dir.join(rel), text).unwrap();
    run_git(dir, &["commit", "-q", "-am", "a note by hand"]);
}

#[test]
fn sync_c_4_10_a_note_on_each_machine_under_the_same_piece_both_kept_and_sent() {
    let two = Two::new("notes_both");
    two.here("note", r#"{"piece":"M-0001","text":"The sticker is faded."}"#);
    two.there("note", r#"{"piece":"M-0001","text":"The contract renews in January."}"#);
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert_eq!(
        said,
        "Synced with your own remotes, one line a repository:\n- home: changes arrived, no new piece, changes left, no new piece. M-0001: the notes of both machines kept."
    );
    let page = two.read(&two.here, "memories/M-0001.md");
    let (here, there) = (page.find(": The sticker is faded.\n").unwrap(), page.find(": The contract renews in January.\n").unwrap());
    assert!(page.contains(M1) && page.find(M1).unwrap() < here && here < there, "the text, then this machine's first on the same day: {page}");
    assert_eq!(page.matches("- 20").count(), 2, "each once: {page}");
    assert_eq!(remote_head(&two.remote), head(&two.here), "sent");
    let back = two.there("sync", "{}");
    assert!(back.ends_with("- home: changes arrived, no new piece, nothing left."), "{back}");
    assert_eq!(two.read(&two.there, "memories/M-0001.md"), page, "the other copy gets the same file");
}

#[test]
fn sync_c_4_10_notes_are_kept_in_the_order_of_their_dates_and_the_later_update() {
    let two = Two::new("notes_dated");
    noted_by_hand(&two.here, "memories/M-0001.md", "2031-05-03", "- 2031-05-03: The third, here.\n");
    let there_lines = "- 2031-05-01: The first, there.\n- 2031-05-03: The third, there.\n";
    noted_by_hand(&two.there, "memories/M-0001.md", "2031-05-02", there_lines);
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert!(said.ends_with(" M-0001: the notes of both machines kept."), "{said}");
    let page = two.read(&two.here, "memories/M-0001.md");
    let want = format!("updated: 2031-05-03\nstatus: sorted\nlinks: []\n---\n{M1}- 2031-05-01: The first, there.\n- 2031-05-03: The third, here.\n- 2031-05-03: The third, there.\n");
    assert!(page.ends_with(&want), "{page}");
}

#[test]
fn sync_c_4_10_the_same_note_on_both_machines_is_one_line() {
    let two = Two::new("notes_same");
    two.here("note", r#"{"piece":"M-0001","text":"A new sticker was asked for."}"#);
    two.here("note", r#"{"piece":"M-0001","text":"The sticker is faded."}"#);
    two.there("note", r#"{"piece":"M-0001","text":"The sticker is faded."}"#);
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert!(said.ends_with(" M-0001: the notes of both machines kept."), "{said}");
    let page = two.read(&two.here, "memories/M-0001.md");
    assert_eq!(page.matches("The sticker is faded.").count(), 1, "{page}");
    assert!(page.find("A new sticker was asked for.") < page.find("The sticker is faded."), "{page}");
}

#[test]
fn sync_c_4_10_a_title_changed_on_one_machine_and_a_note_on_the_other_are_both_kept() {
    let two = Two::new("notes_title");
    two.here("note", r#"{"piece":"M-0001","text":"The sticker is faded."}"#);
    let changed = two.there("change", r#"{"piece":"M-0001","title":"The boiler's yearly contract"}"#);
    assert!(!changed.contains("nothing was written"), "{changed}");
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert!(said.ends_with(" M-0001: the changes of both machines kept."), "{said}");
    let page = two.read(&two.here, "memories/M-0001.md");
    assert!(page.contains("title: The boiler's yearly contract\n") && page.contains(": The sticker is faded.\n"), "{page}");
    let back = two.there("sync", "{}");
    assert!(back.ends_with("nothing left."), "{back}");
    assert_eq!(two.read(&two.there, "memories/M-0001.md"), page);
}

/// Sync on `here` gives up: the piece named, the folder byte for byte as it was, nothing sent.
fn given_up(two: &Two, named: &str) {
    let before = files_of(&two.here);
    let (mine, theirs) = (head(&two.here), remote_head(&two.remote));
    let said = two.here("sync", "{}");
    assert!(said.contains(&format!("not brought together, because both machines changed {named}")) && said.contains("nothing was sent"), "{said}");
    assert_eq!(files_of(&two.here), before);
    assert_eq!((head(&two.here), remote_head(&two.remote)), (mine, theirs));
    assert_eq!(run_git(&two.here, &["status", "--porcelain"]), "");
}

#[test]
fn sync_c_4_10_a_title_changed_differently_on_both_machines_is_given_up() {
    let two = Two::new("notes_titles");
    two.here("change", r#"{"piece":"M-0001","title":"The boiler's yearly contract"}"#);
    two.here("note", r#"{"piece":"M-0001","text":"The sticker is faded."}"#);
    two.there("change", r#"{"piece":"M-0001","title":"The service contract"}"#);
    two.there("note", r#"{"piece":"M-0001","text":"It renews in January."}"#);
    two.there("sync", "{}");
    given_up(&two, "M-0001 \"The boiler's yearly contract\"");
}

#[test]
fn sync_c_4_10_notes_on_both_and_a_line_of_the_text_changed_differently_is_given_up() {
    let two = Two::new("notes_text");
    two.here("change", r#"{"piece":"M-0002","text":"Serviced in March, a new valve fitted."}"#);
    two.here("note", r#"{"piece":"M-0002","text":"The valve was ordered."}"#);
    two.there("change", r#"{"piece":"M-0002","text":"Serviced in March, nothing to repair."}"#);
    two.there("note", r#"{"piece":"M-0002","text":"Next service in March."}"#);
    two.there("sync", "{}");
    given_up(&two, "M-0002 \"Boiler serviced in March\"");
}

/// Both machines file M-0007 and note M-0001 and M-0002; here M-0002 also links to its M-0007.
fn notes_and_twin(tag: &str) -> Two {
    let two = Two::new(tag);
    two.here("remember", &memory_args("The fence", "Painted in May."));
    two.here("link", r#"{"from":"M-0002","to":"M-0007"}"#);
    for piece in ["M-0001", "M-0002"] {
        two.here("note", &format!(r#"{{"piece":"{piece}","text":"Seen here."}}"#));
        two.there("note", &format!(r#"{{"piece":"{piece}","text":"Seen there."}}"#));
    }
    two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    two.there("sync", "{}");
    two
}

#[test]
fn sync_c_4_10_a_number_given_twice_and_notes_of_both_are_resolved_in_one_sync_the_links_following() {
    let two = notes_and_twin("notes_twin");
    let said = two.here("sync", "{}");
    assert_eq!(
        said,
        "Synced with your own remotes, one line a repository:\n- home: 1 piece arrived (1 in home), 1 piece left. M-0007 here is now M-0008: the other machine had filed an M-0007. M-0001: the notes of both machines kept. M-0002: the notes of both machines kept."
    );
    let linking = two.read(&two.here, "memories/M-0002.md");
    assert!(linking.contains("links: [M-0001, M-0008]") && linking.contains(": Seen here.\n") && linking.contains(": Seen there.\n"), "{linking}");
    assert!(two.read(&two.here, "memories/M-0008.md").contains("Painted in May."));
    assert!(two.read(&two.here, "memories/M-0007.md").contains("Cleaned in October."));
    assert_eq!(remote_head(&two.remote), head(&two.here), "sent");
    two.there("sync", "{}");
    for rel in ["memories/M-0001.md", "memories/M-0002.md", "memories/M-0008.md"] {
        assert_eq!(two.read(&two.there, rel), two.read(&two.here, rel), "{rel}");
    }
}

#[test]
fn sync_c_4_10_a_failure_midway_puts_everything_back() {
    let two = notes_and_twin("notes_fails");
    let hook = two.here.join(".git").join("hooks").join("commit-msg");
    fs::write(&hook, "#!/bin/sh\nif grep -q '^sync: in step' \"$1\"; then exit 1; fi\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let before = files_of(&two.here);
    let (mine, theirs) = (head(&two.here), remote_head(&two.remote));
    let said = two.here("sync", "{}");
    assert!(said.ends_with("- home: stopped, because the merge could not be committed; nothing was changed here."), "{said}");
    assert_eq!(files_of(&two.here), before, "the folder as it was, the renumbering taken back");
    assert_eq!((head(&two.here), remote_head(&two.remote)), (mine, theirs));
    assert_eq!(run_git(&two.here, &["status", "--porcelain"]), "");
}

// ---------------------------------------------------------------------------------------------
// sync C-4.5 a remote path that does not exist; the environment forbids a terminal question
// (2 checks)
// ---------------------------------------------------------------------------------------------

const NOT_REACHED: &str = "- home: its remote was not reached, so nothing changed here; it is tried again at the next sync.";

#[test]
fn sync_c_4_5_a_remote_that_is_not_there_changes_nothing_and_is_one_sentence() {
    let two = Two::new("nowhere");
    two.here("remember", &memory_args("The fence", "Painted in May."));
    let nowhere = shown(&two.temp.path().join("nowhere.git"));
    run_git(&two.here, &["remote", "set-url", "origin", &nowhere]);
    let before = snapshot(&two.here);
    let said = two.here("sync", "{}");
    assert_eq!(said, format!("Synced with your own remotes, one line a repository:\n{NOT_REACHED}"));
    let differs = changed_since(&before, &two.here);
    assert!(differs.is_empty(), "{differs:?}");
}

#[test]
fn sync_c_4_5_git_is_told_never_to_ask_a_question_at_a_terminal() {
    let two = Two::new("no_question");
    let seen = two.temp.path().join("seen.txt");
    run_git(&two.here, &["remote", "set-url", "origin", "ssh://memory.invalid/memory.git"]);
    let ssh = format!("echo \"prompt=$GIT_TERMINAL_PROMPT\" > '{}'; false", shown(&seen));
    let setting = two.here.to_string_lossy().into_owned();
    let env = [(SETTING, setting.as_str()), ("GIT_SSH_COMMAND", ssh.as_str()), ("GIT_SSH_VARIANT", "ssh")];
    let said = ask(&env, None, &[("sync", "{}")]).remove(0);
    assert!(said.ends_with(NOT_REACHED), "{said}");
    let recorded = fs::read_to_string(&seen).expect("the stand-in for ssh was started by git");
    assert_eq!(recorded.trim(), "prompt=0", "{recorded}");
}

// ---------------------------------------------------------------------------------------------
// sync C-4.6 the line written as text, plop arrives, a filing sent, a send that fails does not
// fail the filing (4 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn sync_c_4_6_auto_writes_its_line_as_text_in_one_commit_and_off_takes_it_away() {
    let two = Two::new("auto_line");
    let before = two.read(&two.here, "config.yaml");
    let on = two.here("sync", r#"{"auto":"on"}"#);
    assert!(on.starts_with("Sync is automatic now: the line \"sync: auto\" is written in config.yaml, in one commit of home ("), "{on}");
    assert!(on.ends_with("\n- home: nothing arrived, changes left, no new piece."), "the setting itself leaves: {on}");
    assert_eq!(two.read(&two.here, "config.yaml"), format!("{before}sync: auto\n"), "one line added, every other byte left");
    let subject = run_git(&two.here, &["log", "-1", "--format=%s %ae", "--", "config.yaml"]);
    assert_eq!(subject.trim(), "sync: automatic, on the person's word lorisse@local");
    let off = two.here("sync", r#"{"auto":"off"}"#);
    assert!(off.starts_with("Sync is no longer automatic: the line \"sync: auto\" is gone from config.yaml"), "{off}");
    assert_eq!(two.read(&two.here, "config.yaml"), before);
    let wrong = two.here("sync", r#"{"auto":7}"#);
    assert_eq!(wrong, "sync takes \"auto\", if given: on or off, as a text.");
}

#[test]
fn sync_c_4_6_with_auto_on_plop_syncs_first_and_says_what_arrived() {
    let two = Two::new("auto_plop");
    two.here("sync", r#"{"auto":"on"}"#);
    two.there("sync", "{}");
    two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    two.there("sync", "{}");
    let got = two.here("plop", "{}");
    assert!(got.contains("\n\nFrom another machine, in home: 1 piece arrived (1 in home).\n\n"), "{got}");
    assert!(got.contains("- M-0007 [home] · The gutter"), "read after the sync: {got}");
    assert!(got.contains("\nSync: automatic, with the person's own remote"), "{got}");
}

#[test]
fn sync_c_4_6_with_auto_on_each_filing_is_sent_after_its_commit() {
    let two = Two::new("auto_send");
    two.here("sync", r#"{"auto":"on"}"#);
    let filed = two.here("remember", &memory_args("The fence", "Painted in May."));
    assert!(filed.starts_with("Filed as M-0007") && !filed.contains("Not sent"), "{filed}");
    assert_eq!(remote_head(&two.remote), head(&two.here), "sent at once");
}

#[test]
fn sync_c_4_6_a_send_that_fails_never_fails_the_filing() {
    let two = Two::new("auto_fails");
    two.here("sync", r#"{"auto":"on"}"#);
    let nowhere = shown(&two.temp.path().join("nowhere.git"));
    run_git(&two.here, &["remote", "set-url", "origin", &nowhere]);
    let setting = two.here.to_string_lossy().into_owned();
    let lines = vec![call_line(1, "remember", &memory_args("The fence", "Painted in May."))];
    let replies = talk_with(program(&[(SETTING, &setting)], None), &lines);
    let (said, is_error) = answer_of(&replies[0]);
    assert!(!is_error, "{said}");
    assert!(said.starts_with("Filed as M-0007") && said.ends_with(" Not sent yet: it leaves at the next sync."), "{said}");
    assert!(two.here.join("memories/M-0007.md").is_file());
}

// ---------------------------------------------------------------------------------------------
// sync C-4.8 a session on a branch of its own: what it files reaches the remote's main branch,
// what the other machine filed arrives, a number given on both, the same piece, a refusal, the
// main branch found without the clone's note, a remote with no main one, the automatic path
// (10 checks)
// ---------------------------------------------------------------------------------------------

/// The session's own branch, as the Claude app's cloud makes one.
const SESSION: &str = "claude/x";

/// Two machines on a remote whose main branch is `main`, as a seed on `seed_branch` makes it;
/// this one checked out on a session's own branch, the other on the remote's main one.
fn session_on(tag: &str, seed_branch: &str) -> Two {
    let seed = Temp::git_sample(&format!("{tag}_seed"));
    run_git(seed.path(), &["branch", "-M", seed_branch]);
    let two = Two::from_seed(tag, seed.path());
    run_git(&two.here, &["checkout", "-q", "-b", SESSION]);
    two
}

fn session(tag: &str) -> Two {
    session_on(tag, "main")
}

/// A branch's tip on the bare remote; `None` when it has no such branch.
fn remote_at(remote: &Path, branch: &str) -> Option<String> {
    let out = run_git(remote, &["for-each-ref", "--format=%(objectname)", &format!("refs/heads/{branch}")]);
    Some(out.trim().to_string()).filter(|id| !id.is_empty())
}

/// A hook in the bare remote that refuses every send to its `main`, as a protected branch does.
fn protect_main(remote: &Path) {
    let hook = remote.join("hooks").join("update");
    fs::write(&hook, "#!/bin/sh\ntest \"$1\" != refs/heads/main\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

const REFUSED: &str = "The remote refused its main branch main, so what left went to the branch claude/x.";

#[test]
fn sync_c_4_8_what_a_session_s_branch_files_reaches_the_remote_s_main_branch_and_the_other_machine() {
    let two = session("s_left");
    two.here("remember", &memory_args("The fence", "Painted in May."));
    let said = two.here("sync", "{}");
    assert_eq!(said, "Synced with your own remotes, one line a repository:\n- home: nothing arrived, 1 piece left.");
    assert_eq!(remote_at(&two.remote, "main"), Some(head(&two.here)), "sent to main");
    assert_eq!(remote_at(&two.remote, SESSION), None, "not to the session's branch");
    let came = two.there("sync", "{}");
    assert!(came.ends_with("- home: 1 piece arrived (1 in home), nothing left."), "{came}");
    assert!(two.read(&two.there, "memories/M-0007.md").contains("Painted in May."));
}

#[test]
fn sync_c_4_8_what_the_other_machine_filed_on_main_arrives_on_a_session_s_branch() {
    let two = session("s_arrived");
    two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert_eq!(said, "Synced with your own remotes, one line a repository:\n- home: 1 piece arrived (1 in home), nothing left.");
    assert!(two.read(&two.here, "memories/M-0007.md").contains("Cleaned in October."));
    assert_eq!(run_git(&two.here, &["symbolic-ref", "--short", "HEAD"]).trim(), SESSION, "still on its own branch");
    assert_eq!(remote_at(&two.remote, "main"), Some(head(&two.here)));
}

#[test]
fn sync_c_4_8_a_number_given_on_both_sides_across_the_two_branches_takes_the_next_free_one() {
    let two = session("s_twin");
    two.here("remember", &memory_args("The fence", "Painted in May."));
    two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    two.there("sync", "{}");
    let said = two.here("sync", "{}");
    assert_eq!(
        said,
        "Synced with your own remotes, one line a repository:\n- home: 1 piece arrived (1 in home), 1 piece left. M-0007 here is now M-0008: the other machine had filed an M-0007."
    );
    assert_eq!(remote_at(&two.remote, "main"), Some(head(&two.here)), "the merge sent to main");
    let subject = run_git(&two.here, &["log", "-1", "--format=%s"]);
    assert!(subject.starts_with("sync: in step with origin/main, from "), "{subject}");
    let back = two.there("sync", "{}");
    assert!(back.ends_with("- home: 1 piece arrived (1 in home), nothing left."), "{back}");
    assert!(two.read(&two.there, "memories/M-0008.md").contains("Painted in May."));
}

#[test]
fn sync_c_4_8_the_same_piece_changed_on_both_sides_is_given_up_and_nothing_sent_to_either_branch() {
    let two = session("s_same");
    two.here("change", r#"{"piece":"M-0002","text":"Serviced in March, a new valve fitted."}"#);
    two.there("change", r#"{"piece":"M-0002","text":"Serviced in March, nothing to repair."}"#);
    two.there("sync", "{}");
    let (mine, theirs) = (head(&two.here), remote_at(&two.remote, "main"));
    let said = two.here("sync", "{}");
    assert!(said.contains("not brought together, because both machines changed M-0002") && said.contains("nothing was sent"), "{said}");
    assert_eq!(head(&two.here), mine);
    assert_eq!(remote_at(&two.remote, "main"), theirs, "main as it was");
    assert_eq!(remote_at(&two.remote, SESSION), None, "nothing sent to the session's branch");
    assert!(two.read(&two.here, "memories/M-0002.md").contains("a new valve fitted"));
}

#[test]
fn sync_c_4_8_a_remote_that_refuses_its_main_branch_gets_the_pieces_on_the_session_s_branch_and_it_is_said() {
    let two = session("s_refused");
    protect_main(&two.remote);
    let before = remote_at(&two.remote, "main");
    two.here("remember", &memory_args("The fence", "Painted in May."));
    let said = two.here("sync", "{}");
    assert_eq!(said, format!("Synced with your own remotes, one line a repository:\n- home: nothing arrived, 1 piece left. {REFUSED}"));
    assert_eq!(remote_at(&two.remote, "main"), before, "main refused");
    assert_eq!(remote_at(&two.remote, SESSION), Some(head(&two.here)), "the pieces on the session's branch");
}

#[test]
fn sync_c_4_8_without_the_clone_s_note_the_remote_is_asked_for_its_main_branch() {
    let two = session("s_asked");
    run_git(&two.here, &["remote", "set-head", "origin", "-d"]);
    two.here("remember", &memory_args("The fence", "Painted in May."));
    let said = two.here("sync", "{}");
    assert_eq!(said, "Synced with your own remotes, one line a repository:\n- home: nothing arrived, 1 piece left.");
    assert_eq!(remote_at(&two.remote, "main"), Some(head(&two.here)));
    assert_eq!(remote_at(&two.remote, SESSION), None);
}

#[test]
fn sync_c_4_8_a_remote_that_names_no_branch_of_its_own_but_has_main_is_synced_with_main() {
    let two = session("s_has_main");
    run_git(&two.here, &["remote", "set-head", "origin", "-d"]);
    run_git(&two.remote, &["symbolic-ref", "HEAD", "refs/heads/nothing"]);
    two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    run_git(&two.there, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    let said = two.here("sync", "{}");
    assert_eq!(said, "Synced with your own remotes, one line a repository:\n- home: 1 piece arrived (1 in home), nothing left.");
    assert_eq!(remote_at(&two.remote, SESSION), None);
}

#[test]
fn sync_c_4_8_a_remote_with_no_main_branch_and_none_named_syncs_with_the_session_s_branch_as_before() {
    let two = session_on("s_neither", "trunk");
    run_git(&two.here, &["remote", "set-head", "origin", "-d"]);
    run_git(&two.remote, &["symbolic-ref", "HEAD", "refs/heads/nothing"]);
    let trunk = remote_at(&two.remote, "trunk");
    two.here("remember", &memory_args("The fence", "Painted in May."));
    let said = two.here("sync", "{}");
    assert!(said.starts_with("Synced with your own remotes, one line a repository:\n- home: nothing arrived, ") && !said.contains("refused"), "{said}");
    assert_eq!(remote_at(&two.remote, SESSION), Some(head(&two.here)), "sent to its own branch, as before");
    assert_eq!(remote_at(&two.remote, "trunk"), trunk, "the other branch left alone");
    assert_eq!(remote_at(&two.remote, "main"), None);
}

#[test]
fn sync_c_4_8_with_auto_on_a_session_s_branch_plop_brings_in_main_and_each_filing_is_sent_to_it() {
    let two = session("s_auto");
    let on = two.here("sync", r#"{"auto":"on"}"#);
    assert!(on.ends_with("\n- home: nothing arrived, changes left, no new piece."), "{on}");
    assert_eq!(remote_at(&two.remote, "main"), Some(head(&two.here)), "the setting sent to main");
    let filed = two.here("remember", &memory_args("The fence", "Painted in May."));
    assert!(filed.starts_with("Filed as M-0007") && !filed.contains("Not sent") && !filed.contains("refused"), "{filed}");
    assert_eq!(remote_at(&two.remote, "main"), Some(head(&two.here)), "the filing sent to main at once");
    two.there("sync", "{}");
    two.there("remember", &memory_args("The gutter", "Cleaned in October."));
    two.there("sync", "{}");
    let got = two.here("plop", "{}");
    assert!(got.contains("\n\nFrom another machine, in home: 1 piece arrived (1 in home).\n\n"), "{got}");
    assert!(got.contains("- M-0008 [home] · The gutter"), "read after the sync: {got}");
}

#[test]
fn sync_c_4_8_with_auto_on_a_filing_refused_on_main_goes_to_the_session_s_branch_and_is_said() {
    let two = session("s_auto_refused");
    protect_main(&two.remote);
    let on = two.here("sync", r#"{"auto":"on"}"#);
    assert!(on.ends_with(&format!("changes left, no new piece. {REFUSED}")), "{on}");
    let filed = two.here("remember", &memory_args("The fence", "Painted in May."));
    assert!(
        filed.starts_with("Filed as M-0007")
            && filed.ends_with(" The remote of home refused its main branch main, so what left went to the branch claude/x."),
        "{filed}"
    );
    assert_eq!(remote_at(&two.remote, SESSION), Some(head(&two.here)));
}

// ---------------------------------------------------------------------------------------------
// A repository that keeps its own history, synced with its own remote (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn a_repository_that_keeps_its_own_history_is_synced_with_its_own_remote() {
    let seed = Temp::git_sample("own_seed");
    let config = fs::read_to_string(seed.path().join("config.yaml")).unwrap();
    seed.write("config.yaml", &format!("{config}  - {{ name: work, folder: work, prefix: W, about: \"The work.\" }}\n"));
    seed.write(".gitignore", "work/\n");
    run_git(seed.path(), &["add", "-A"]);
    run_git(seed.path(), &["commit", "-q", "-m", "the work repository"]);
    let work_seed = Temp::empty("own_work_seed");
    work_seed.write("ids.json", "{\n  \"W\": 0\n}\n");
    make_git(work_seed.path());
    let two = Two::from_seed("own", seed.path());
    run_git(two.temp.path(), &["clone", "-q", "--bare", &shown(work_seed.path()), "work.git"]);
    for dir in [&two.here, &two.there] {
        run_git(dir, &["clone", "-q", "-c", "core.autocrlf=false", &shown(&two.temp.path().join("work.git")), "work"]);
        configure(&dir.join("work"));
    }
    let filed = two.here("remember", r#"{"title":"The new desk","text":"Ordered.","repository":"work"}"#);
    assert!(filed.starts_with("Filed as W-0001 [work]"), "{filed}");
    let sent = two.here("sync", "{}");
    assert!(sent.ends_with(&format!("{IN_STEP}\n- work: nothing arrived, 1 piece left.")), "{sent}");
    let came = two.there("sync", "{}");
    assert!(came.ends_with("- work: 1 piece arrived (1 in work), nothing left."), "{came}");
    assert!(two.there.join("work/memories/W-0001.md").is_file());
}

// ---------------------------------------------------------------------------------------------
// A drawer made inside a repository with its own history leaves with that repository's push and
// arrives on the other copy, its row with it (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn a_drawer_made_inside_a_repository_with_its_own_history_travels_with_it_its_row_with_it() {
    let seed = Temp::git_sample("inner_seed");
    let config = fs::read_to_string(seed.path().join("config.yaml")).unwrap();
    seed.write("config.yaml", &format!("{config}  - {{ name: work, folder: work, prefix: W, about: \"The work.\" }}\n"));
    seed.write(".gitignore", "work/\n");
    run_git(seed.path(), &["add", "-A"]);
    run_git(seed.path(), &["commit", "-q", "-m", "the work repository"]);
    let work_seed = Temp::empty("inner_work_seed");
    work_seed.write("ids.json", "{\n  \"W\": 0\n}\n");
    make_git(work_seed.path());
    let two = Two::from_seed("inner", seed.path());
    run_git(two.temp.path(), &["clone", "-q", "--bare", &shown(work_seed.path()), "work.git"]);
    for dir in [&two.here, &two.there] {
        run_git(dir, &["clone", "-q", "-c", "core.autocrlf=false", &shown(&two.temp.path().join("work.git")), "work"]);
        configure(&dir.join("work"));
    }
    let root_config = two.read(&two.here, "config.yaml");
    let made = two.here("drawer", r#"{"name":"dev","about":"The development work.","in":"work"}"#);
    assert!(made.starts_with("Made the repository work/dev inside work: its folder work/dev") && made.contains("in one commit of work ("), "{made}");
    let filed = two.here("remember", r#"{"title":"The build server","text":"Ordered.","repository":"work/dev"}"#);
    assert!(filed.starts_with("Filed as D-0001 [work/dev]"), "{filed}");
    let sent = two.here("sync", "{}");
    assert!(sent.ends_with(&format!("{IN_STEP}\n- work: nothing arrived, 1 piece left.")), "the root has nothing to send: {sent}");
    let came = two.there("sync", "{}");
    assert!(came.ends_with("- work: 1 piece arrived (1 in work), nothing left."), "{came}");
    let row = "repos:\n  - { name: dev, folder: dev, prefix: D, about: \"The development work.\" }\n";
    assert_eq!(two.read(&two.there, "work/drawers.yaml"), row, "its row arrived with it");
    assert_eq!(two.read(&two.there, "config.yaml"), root_config, "nothing in the root's settings");
    assert!(two.there.join("work/dev/ids.json").is_file());
    let read = two.there("read", r#"{"piece":"D-0001"}"#);
    assert!(read.contains("D-0001 [work/dev] · The build server") && read.contains("Repository: work/dev"), "{read}");
    let next = two.there("remember", r#"{"title":"The test bench","text":"Booked.","repository":"work/dev"}"#);
    assert!(next.starts_with("Filed as D-0002 [work/dev]"), "{next}");
}

// ---------------------------------------------------------------------------------------------
// opening C-4.7 a repository's own intro given; none for one not on this machine or not open
// to Claude (2 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn opening_c_4_7_plop_gives_each_repository_s_own_intro_after_the_person_s() {
    let copy = Temp::sample("repo_intro");
    copy.write("club/intro.md", "# The club\n\nKeys and meetings go here; name the member.\n");
    let got = ask_one(copy.path(), "plop", "{}");
    let said = "The page below is the repository club's own word on how Lorisse works there (club/intro.md): follow it for what is kept there.\n# The club\n\nKeys and meetings go here; name the member.";
    let at = got.find(said).unwrap_or_else(|| panic!("{got}"));
    assert!(got.find("This memory is for the house").unwrap() < at, "after the person's intro: {got}");
    assert!(at < got.find("The memory folder: ").unwrap(), "before the state: {got}");
}

#[test]
fn opening_c_4_7_a_repository_not_on_this_machine_or_not_open_to_claude_gives_no_intro() {
    let copy = Temp::sample("repo_intro_none");
    let config = fs::read_to_string(copy.path().join("config.yaml")).unwrap();
    let closed = config.replace(", providers: [anthropic]", "");
    copy.write("config.yaml", &format!("{closed}  - {{ name: shed, folder: shed }}\n"));
    copy.write("office/intro.md", "The office's own page.\n");
    let got = ask_one(copy.path(), "plop", "{}");
    assert!(!got.contains("The office's own page."), "{got}");
    assert!(!got.contains("repository office's own word") && !got.contains("repository shed's"), "{got}");
}

// ---------------------------------------------------------------------------------------------
// opening C-4.8 the line of the state on sync; what arrived when sync is automatic (2 checks)
// ---------------------------------------------------------------------------------------------

fn sync_line(got: &str) -> String {
    got.lines().find(|l| l.starts_with("Sync: ")).unwrap_or_else(|| panic!("{got}")).to_string()
}

#[test]
fn opening_c_4_8_plop_says_in_one_line_whether_the_memory_syncs_and_what_waits() {
    let alone = Temp::git_sample("state_alone");
    assert_eq!(sync_line(&ask_one(alone.path(), "plop", "{}")), "Sync: this memory has no remote, so it stays on this machine.");
    let two = Two::new("state_two");
    assert_eq!(sync_line(&two.here("plop", "{}")), "Sync: not automatic; nothing waits to be sent.");
    two.here("remember", &memory_args("The fence", "Painted in May."));
    assert_eq!(sync_line(&two.here("plop", "{}")), "Sync: not automatic; 1 change is not sent yet.");
    two.here("sync", r#"{"auto":"on"}"#);
    assert!(sync_line(&two.here("plop", "{}")).starts_with("Sync: automatic"));
}

#[test]
fn opening_c_4_8_with_auto_on_nothing_arrived_is_nothing_said_and_a_remote_not_reached_one_sentence() {
    let two = Two::new("state_quiet");
    two.here("sync", r#"{"auto":"on"}"#);
    let quiet = two.here("plop", "{}");
    assert!(!quiet.contains("From another machine") && !quiet.contains("not reached"), "{quiet}");
    let nowhere = shown(&two.temp.path().join("nowhere.git"));
    run_git(&two.here, &["remote", "set-url", "origin", &nowhere]);
    let got = two.here("plop", "{}");
    assert!(got.contains("\n\nThe remote of home was not reached: what another machine filed may not be here yet.\n\n"), "{got}");
    assert!(got.ends_with("- The person's intro above wins where it says otherwise."), "plop goes on: {got}");
}

// ---------------------------------------------------------------------------------------------
// The Behaviour rows of sync
// ---------------------------------------------------------------------------------------------

#[test]
fn behaviour_the_remote_not_reached_is_one_line_and_no_error() {
    let two = Two::new("b_nowhere");
    let nowhere = shown(&two.temp.path().join("nowhere.git"));
    run_git(&two.here, &["remote", "set-url", "origin", &nowhere]);
    let setting = two.here.to_string_lossy().into_owned();
    let replies = talk_with(program(&[(SETTING, &setting)], None), &[call_line(1, "sync", "{}")]);
    let (said, is_error) = answer_of(&replies[0]);
    assert!(!is_error && said.ends_with(NOT_REACHED), "{said}");
}

#[test]
fn behaviour_both_sides_changed_the_same_piece_gives_up_that_repository_only() {
    let two = same_piece("b_same");
    let said = two.here("sync", "{}");
    assert_eq!(said.lines().count(), 2, "{said}");
    assert!(said.contains("not brought together") && said.contains("nothing was sent"), "{said}");
}

#[test]
fn behaviour_a_folder_not_under_git_is_one_line_and_no_error() {
    let plain = Temp::sample("b_plain");
    let said = ask_one(plain.path(), "sync", "{}");
    assert_eq!(said, "Synced with your own remotes, one line a repository:\n- home: not under git, so there is nothing to sync.");
}

#[test]
fn behaviour_no_remote_is_one_line_and_no_error() {
    let alone = Temp::git_sample("b_alone");
    let said = ask_one(alone.path(), "sync", "{}");
    assert!(said.ends_with("- home: no remote, so it stays on this machine."), "{said}");
}

// ---------------------------------------------------------------------------------------------
// sync C-4.9 the program started with the word `sync`, for a script (4 checks)
// ---------------------------------------------------------------------------------------------

/// The built program started with the word `sync` on `dir`, no session, nothing on its input:
/// what it prints and its exit code.
fn run_sync(dir: Option<&Path>, env: &[(&str, &str)], cwd: Option<&Path>) -> (String, i32) {
    let setting = dir.map(|d| d.to_string_lossy().into_owned());
    let mut all: Vec<(&str, &str)> = setting.iter().map(|s| (SETTING, s.as_str())).collect();
    all.extend_from_slice(env);
    let mut cmd = program(&all, cwd);
    cmd.arg("sync").stdin(std::process::Stdio::null());
    let out = cmd.output().unwrap();
    (String::from_utf8(out.stdout).unwrap(), out.status.code().unwrap_or(-1))
}

#[test]
fn sync_c_4_9_started_with_sync_it_sends_what_was_filed_prints_the_answer_and_ends_with_0() {
    let two = Two::new("script");
    two.here("remember", &memory_args("The gutter", "Cleaned in October."));
    let (out, code) = run_sync(Some(&two.here), &[], None);
    assert_eq!(out, "Synced with your own remotes, one line a repository:\n- home: nothing arrived, 1 piece left.\n");
    assert_eq!(code, 0);
    assert_eq!(remote_head(&two.remote), head(&two.here), "sent");
    let (out, code) = run_sync(Some(&two.there), &[], None);
    assert_eq!((out.as_str(), code), ("Synced with your own remotes, one line a repository:\n- home: 1 piece arrived (1 in home), nothing left.\n", 0));
    assert!(two.read(&two.there, "memories/M-0007.md").contains("Cleaned in October."));
}

#[test]
fn sync_c_4_9_a_remote_not_reached_prints_the_tool_s_sentence_and_ends_with_another_code() {
    let two = Two::new("script_nowhere");
    let nowhere = shown(&two.temp.path().join("nowhere.git"));
    run_git(&two.here, &["remote", "set-url", "origin", &nowhere]);
    let (out, code) = run_sync(Some(&two.here), &[], None);
    assert_eq!(out, format!("Synced with your own remotes, one line a repository:\n{NOT_REACHED}\n"));
    assert_ne!(code, 0);
}

#[test]
fn sync_c_4_9_started_held_it_refuses_in_one_sentence_syncs_nothing_and_ends_with_another_code() {
    let two = Two::new("script_held");
    two.here("remember", &memory_args("The gutter", "Cleaned in October."));
    let before = snapshot(&two.here);
    let remote = remote_head(&two.remote);
    let (out, code) = run_sync(Some(&two.here), &[(SEE, "home")], None);
    assert_eq!(out, "This start of Lorisse is held, and a held start never sends nor receives: nothing was synced and no history was touched.\n");
    assert_ne!(code, 0);
    assert_eq!(remote_head(&two.remote), remote, "nothing sent");
    assert!(changed_since(&before, &two.here).is_empty());
    let (shut, code) = run_sync(Some(&two.here), &[(SEE, "nowhere")], None);
    assert!(shut.starts_with("This start of Lorisse is held") && code != 0, "{shut}");
}

#[test]
fn sync_c_4_9_with_no_memory_folder_it_says_so_and_ends_with_another_code() {
    let empty = Temp::empty("script_none");
    let (out, code) = run_sync(None, &[], Some(empty.path()));
    assert!(out.starts_with(NO_FOLDER), "{out}");
    assert_ne!(code, 0);
}

#[test]
fn behaviour_a_repository_not_on_this_machine_is_one_line_and_no_error() {
    let copy = Temp::git_sample("b_not_here");
    let config = fs::read_to_string(copy.path().join("config.yaml")).unwrap();
    copy.write("config.yaml", &format!("{config}  - {{ name: shed, folder: shed }}\n"));
    let said = ask_one(copy.path(), "sync", "{}");
    assert!(said.ends_with("- home: no remote, so it stays on this machine.\n- shed: not on this machine."), "{said}");
}
