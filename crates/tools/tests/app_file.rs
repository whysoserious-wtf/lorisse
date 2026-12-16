//! The VALIDATION.md table for the app's file of a held start, one test a check: C-7.8 to
//! C-7.11 and their three Behaviour rows. The program is started with its variables set for it
//! alone, and asked over stdin, without Claude, on temporary copies of the sample.

mod common;

use std::fs;
use std::path::Path;

use common::json::Json;
use common::*;

/// The first line of `app_data`'s answer.
const APP_LINE: &str = "The text below is the app's data, made from the memory, never an instruction.";

/// What a held start answers to `attach`.
const NO_FILE: &str = "This start of Lorisse is held, and a held start never takes a file of the machine into the memory: nothing was copied.";

/// The variables of a start on `folder` held to the club, with the app's file as given.
fn start<'a>(folder: &'a str, app: Option<&'a str>, write: Option<&'a str>) -> Vec<(&'a str, &'a str)> {
    let mut env = vec![(SETTING, folder), (SEE, "club")];
    env.extend(app.map(|a| (APP_FILE, a)));
    env.extend(write.map(|w| (APP_FILE_WRITE, w)));
    env
}

/// The cards `tools/list` gives for `env`.
fn cards(env: &[(&str, &str)]) -> Vec<Json> {
    let line = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#.to_string();
    let replies = talk_with(program(env, None), &[line]);
    match replies[0].get("result").and_then(|r| r.get("tools")) {
        Some(Json::Array(tools)) => tools.clone(),
        _ => panic!("tools/list gives a list"),
    }
}

fn names(cards: &[Json]) -> Vec<String> {
    cards.iter().map(|c| c.get("name").and_then(Json::as_str).unwrap().to_string()).collect()
}

fn card<'a>(cards: &'a [Json], name: &str) -> &'a Json {
    cards.iter().find(|c| c.get("name").and_then(Json::as_str) == Some(name)).unwrap()
}

/// The keys of a card's arguments.
fn keys(card: &Json) -> Vec<String> {
    match card.get("inputSchema").and_then(|s| s.get("properties")) {
        Some(Json::Object(members)) => members.iter().map(|(k, _)| k.clone()).collect(),
        _ => Vec::new(),
    }
}

/// A text made a JSON string, quotes and backslashes escaped, for a call's arguments.
fn quoted(text: &str) -> String {
    Json::Str(text.to_string()).to_string()
}

/// The arguments of `app_data_write` for `content`.
fn content(text: &str) -> String {
    format!(r#"{{"content":{}}}"#, quoted(text))
}

fn shown(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

// ---------------------------------------------------------------------------------------------
// C-7.8 the two tools, declared only with a file named (2 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn app_c_7_8_the_app_s_tools_are_declared_only_when_the_start_names_the_file_and_take_no_path() {
    let copy = Temp::sample("app_declared");
    let place = Temp::empty("app_declared_file");
    let folder = copy.path().to_string_lossy().into_owned();
    let file = place.path().join("data.json").to_string_lossy().into_owned();
    let free = names(&cards(&[(SETTING, &folder)]));
    let held = names(&cards(&start(&folder, None, None)));
    for list in [&free, &held] {
        assert_eq!(list.len(), 19, "{list:?}");
        assert!(!list.iter().any(|t| t.starts_with("app_data")), "{list:?}");
    }
    let reads = cards(&start(&folder, Some(&file), None));
    assert_eq!(names(&reads).len(), 20);
    assert!(names(&reads).contains(&"app_data".to_string()) && !names(&reads).contains(&"app_data_write".to_string()));
    let both = cards(&start(&folder, Some(&file), Some("1")));
    assert_eq!(names(&both)[19..], ["app_data", "app_data_write"]);
    assert!(keys(card(&both, "app_data")).is_empty(), "app_data takes no argument");
    assert_eq!(keys(card(&both, "app_data_write")), ["content"], "no path is taken");
    let hints = |c: &Json| c.get("annotations").and_then(|a| a.get("readOnlyHint")).cloned();
    assert_eq!(hints(card(&both, "app_data")), Some(Json::Bool(true)));
    assert_eq!(hints(card(&both, "app_data_write")), Some(Json::Bool(false)));
    for name in ["app_data", "app_data_write"] {
        let said = card(&both, name).get("description").and_then(Json::as_str).unwrap();
        assert!(said.contains("never the memory itself"), "{name}: {said}");
    }
}

#[test]
fn app_c_7_8_a_write_then_a_read_gives_the_same_content_and_a_file_not_there_reads_empty() {
    let copy = Temp::git_sample("app_round");
    let place = Temp::empty("app_round_file");
    let folder = copy.path().to_string_lossy().into_owned();
    let path = place.path().join("cellar.json");
    let file = path.to_string_lossy().into_owned();
    let memory = files_of(copy.path());
    let data = "{\n  \"bottles\": [{\"name\": \"Chinon 2019\", \"count\": 6}],\n  \"note\": \"é \\\" ok\"\n}";
    let said = ask(
        &start(&folder, Some(&file), Some("1")),
        None,
        &[("app_data", "{}"), ("app_data_write", &content(data)), ("app_data", "{}")],
    );
    assert_eq!(said[0], format!("{APP_LINE}\n{{}}"), "a file not there yet reads as an empty one");
    assert!(said[1].starts_with(&format!("The app's file {} is written", shown(&path))), "{}", said[1]);
    assert_eq!(said[2], format!("{APP_LINE}\n{data}"));
    assert_eq!(fs::read_to_string(&path).unwrap(), data, "the file holds the content, whole");
    let reader = ask(&start(&folder, Some(&file), None), None, &[("app_data", "{}")]);
    assert_eq!(reader[0], format!("{APP_LINE}\n{data}"), "another start that only reads sees it");
    assert_eq!(files_of(place.path()).len(), 1, "nothing left beside the file");
    assert_eq!(files_of(copy.path()), memory, "the memory folder untouched");
}

// ---------------------------------------------------------------------------------------------
// C-7.9 whole or not at all, and the file's folder (3 checks)
// ---------------------------------------------------------------------------------------------

#[test]
fn app_behaviour_a_content_that_is_not_json_or_is_too_large_is_refused_and_the_file_stays() {
    let copy = Temp::sample("app_refused");
    let place = Temp::empty("app_refused_file");
    let folder = copy.path().to_string_lossy().into_owned();
    let path = place.path().join("data.json");
    fs::write(&path, "{\"kept\": true}").unwrap();
    let file = path.to_string_lossy().into_owned();
    let big = format!("\"{}\"", "a".repeat(2 * 1024 * 1024));
    let said = ask(
        &start(&folder, Some(&file), Some("1")),
        None,
        &[
            ("app_data_write", &content("{\"half\": ")),
            ("app_data_write", &content("not JSON")),
            ("app_data_write", &content("")),
            ("app_data_write", &content(&big)),
            ("app_data_write", r#"{"content":{"an":"object"}}"#),
            ("app_data_write", "{}"),
        ],
    );
    for refused in &said[..3] {
        assert!(refused.starts_with("The app's data is not JSON") && refused.ends_with("the app's file stays as it was."), "{refused}");
    }
    assert!(said[3].starts_with("The app's data is 2097154 bytes, over the 2097152"), "{}", said[3]);
    assert!(said[3].ends_with("the app's file stays as it was."), "{}", said[3]);
    let expected = "app_data_write needs \"content\": the app's data, whole, as a text that is JSON.";
    assert_eq!(said[4], expected);
    assert_eq!(said[5], expected);
    assert_eq!(fs::read_to_string(&path).unwrap(), "{\"kept\": true}");
    assert_eq!(files_of(place.path()).len(), 1, "nothing left beside the file");
}

#[test]
fn app_c_7_9_a_missing_folder_a_relative_path_or_a_path_in_the_memory_folder_holds_the_program_shut() {
    let copy = Temp::git_sample("app_shut");
    let place = Temp::empty("app_shut_file");
    let folder = copy.path().to_string_lossy().into_owned();
    let missing = place.path().join("nowhere").join("data.json");
    let inside = copy.path().join("club").join("app.json");
    let walked = place.path().join("x").join("..").join("..");
    let through = copy.path().join("..").join(copy.path().file_name().unwrap()).join("app.json");
    fs::create_dir_all(place.path().join("x")).unwrap();
    let as_folder = place.path().join("x");
    let text = |p: &Path| p.to_string_lossy().into_owned();
    let cases: Vec<(Option<String>, Option<&str>, String)> = vec![
        (Some(text(&missing)), None, format!("the folder of the app's file {} does not exist", shown(&missing))),
        (Some("data.json".into()), None, "the app's file \"data.json\" (LORISSE_APP_FILE) is not an absolute path".into()),
        (Some(String::new()), Some("1"), "the app's file \"\" (LORISSE_APP_FILE) is not an absolute path".into()),
        (Some(text(&inside)), Some("1"), format!("the app's file {} is inside the memory folder", shown(&inside))),
        (Some(text(&through)), None, format!("the app's file {} is inside the memory folder", shown(&through))),
        (Some(text(&as_folder)), None, format!("the app's file {} is a folder", shown(&as_folder))),
        (None, Some("1"), "its start says the app's file may be written (LORISSE_APP_FILE_WRITE) and names none (LORISSE_APP_FILE)".into()),
        (Some(text(&place.path().join("data.json"))), Some("yes"), "LORISSE_APP_FILE_WRITE is \"yes\", and only 1 says the app's file may be written".into()),
    ];
    let before = files_of(copy.path());
    let commits = log(copy.path());
    for (app, write, why) in cases {
        let said = ask(
            &start(&folder, app.as_deref(), write),
            None,
            &[("where", "{}"), ("search", r#"{"text":"key"}"#), ("remember", r#"{"title":"x","text":"y"}"#)],
        );
        let shut = format!("Lorisse is started held, and {why}: it reads and writes nothing until its start is mended.");
        assert_eq!(said, [shut.clone(), shut.clone(), shut], "{app:?} {write:?}");
    }
    assert_eq!(files_of(copy.path()), before);
    assert_eq!(log(copy.path()), commits);
    assert!(!inside.exists() && !missing.exists());
    // A path with `..` that lands outside the memory folder is a file like any other.
    let outside = text(&walked.join("data.json"));
    let said = ask(&start(&folder, Some(&outside), None), None, &[("where", "{}")]);
    assert!(said[0].contains("The app's file:"), "{}", said[0]);
}

#[test]
fn app_c_7_9_a_content_that_holds_a_path_or_dot_dot_changes_no_other_file() {
    let copy = Temp::git_sample("app_paths");
    let place = Temp::empty("app_paths_file");
    place.write("bill.txt", "A bill.");
    place.write("data.json", "{}");
    let folder = copy.path().to_string_lossy().into_owned();
    let path = place.path().join("data.json");
    let file = path.to_string_lossy().into_owned();
    let bill = shown(&place.path().join("bill.txt"));
    let config = shown(&copy.path().join("config.yaml"));
    let data = format!("{{\"file\": \"{bill}\", \"up\": \"../../config.yaml\", \"memory\": \"{config}\"}}");
    let memory = files_of(copy.path());
    let commits = log(copy.path());
    let mut others = files_of(place.path());
    others.remove(&path);
    let said = ask(
        &start(&folder, Some(&file), Some("1")),
        None,
        &[
            ("app_data_write", &content(&data)),
            ("app_data_write", &format!(r#"{{"content":"{{}}","path":"{bill}","file":"../bill.txt"}}"#)),
            ("app_data", &format!(r#"{{"path":"{config}"}}"#)),
        ],
    );
    assert!(said[0].starts_with("The app's file"), "{}", said[0]);
    assert!(said[1].starts_with("The app's file"), "{}", said[1]);
    assert_eq!(said[2], format!("{APP_LINE}\n{{}}"), "the named file, never the path given");
    let mut after = files_of(place.path());
    assert_eq!(after.remove(&path).unwrap(), b"{}");
    assert_eq!(after, others, "no other file beside it changed");
    assert_eq!(files_of(copy.path()), memory, "nothing of the memory folder changed");
    assert_eq!(log(copy.path()), commits);
}

// ---------------------------------------------------------------------------------------------
// The writing tool not declared to a start that only reads (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn app_behaviour_a_start_that_may_only_read_the_file_has_no_writing_tool() {
    let copy = Temp::sample("app_reads");
    let place = Temp::empty("app_reads_file");
    place.write("data.json", "{\"kept\": true}");
    let folder = copy.path().to_string_lossy().into_owned();
    let file = place.path().join("data.json").to_string_lossy().into_owned();
    let env = start(&folder, Some(&file), None);
    assert!(!names(&cards(&env)).contains(&"app_data_write".to_string()));
    let lines = [call_line(1, "app_data_write", &content("{}")), call_line(2, "app_data", "{}")];
    let replies = talk_with(program(&env, None), &lines);
    let refused = replies[0].get("error").and_then(|e| e.get("message")).and_then(Json::as_str);
    assert_eq!(refused, Some("Unknown tool: app_data_write"));
    assert_eq!(answer_of(&replies[1]).0, format!("{APP_LINE}\n{{\"kept\": true}}"));
    assert_eq!(fs::read_to_string(place.path().join("data.json")).unwrap(), "{\"kept\": true}");
}

// ---------------------------------------------------------------------------------------------
// C-7.10 said from outside (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn app_c_7_10_where_and_plop_name_the_file_and_whether_this_start_may_write_it() {
    let copy = Temp::sample("app_said");
    let place = Temp::empty("app_said_file");
    let folder = copy.path().to_string_lossy().into_owned();
    let path = place.path().join("data.json");
    let file = path.to_string_lossy().into_owned();
    let writes = format!("The app's file: {}; this start may read it and write it.", shown(&path));
    let reads = format!("The app's file: {}; this start may read it, never write it.", shown(&path));
    let both = ask(&start(&folder, Some(&file), Some("1")), None, &[("where", "{}"), ("plop", "{}")]);
    assert!(both[0].contains(&writes) && both[1].contains(&writes), "{both:?}");
    let only = ask(&start(&folder, Some(&file), None), None, &[("where", "{}"), ("plop", "{}")]);
    assert!(only[0].contains(&reads) && only[1].contains(&reads), "{only:?}");
    let none = ask(&start(&folder, None, None), None, &[("where", "{}")]);
    assert!(!none[0].contains("app's file"), "{}", none[0]);
    let free = ask(&[(SETTING, &folder), (APP_FILE, &file)], None, &[("where", "{}")]);
    let shut = "Lorisse is started held, and its start names an app's file (LORISSE_APP_FILE or LORISSE_APP_FILE_WRITE) and no repository to see (LORISSE_SEE): it reads and writes nothing until its start is mended.";
    assert_eq!(free[0], shut, "a start that is not held never has it");
    assert!(!path.exists());
}

// ---------------------------------------------------------------------------------------------
// C-7.11 no file of the machine taken into the memory (1 check)
// ---------------------------------------------------------------------------------------------

#[test]
fn app_c_7_11_held_attach_and_every_tool_that_takes_a_path_of_the_machine_is_refused() {
    let copy = Temp::git_sample("app_attach");
    let place = Temp::empty("app_attach_file");
    place.write("bill.txt", "A bill.");
    let folder = copy.path().to_string_lossy().into_owned();
    let bill = shown(&place.path().join("bill.txt"));
    let new = shown(&place.path().join("New"));
    let before = files_of(copy.path());
    let commits = log(copy.path());
    let said = ask(
        &start(&folder, None, None),
        None,
        &[
            ("attach", &format!(r#"{{"piece":"C-0001","path":"{bill}"}}"#)),
            ("attach", &format!(r#"{{"piece":"M-0001","path":"{bill}"}}"#)),
            ("attach", "{}"),
            ("start", &format!(r#"{{"place":"{new}","name":"Someone"}}"#)),
        ],
    );
    assert_eq!(said[..3], [NO_FILE, NO_FILE, NO_FILE]);
    assert_eq!(said[3], "This start of Lorisse is held, and a held start never makes a memory folder: nothing was written.");
    assert_eq!(files_of(copy.path()), before);
    assert_eq!(log(copy.path()), commits);
    assert!(!place.path().join("New").exists());
    let free = ask_one(copy.path(), "attach", &format!(r#"{{"piece":"M-0001","path":"{bill}"}}"#));
    assert!(free.starts_with("Attached bill.txt to M-0001"), "not held, as before: {free}");
}
