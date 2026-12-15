//! An opening made for a list of repositories (`Store::open_read_held`, `open_write_held`), on
//! temporary copies of the sample: C-5.4, what it sees, what it writes, what it gives no right to.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use lorisse_store::{Access, Filter, Limit, NewMemory, Ref, Store, StoreError};

/// A copy of `sample/` in a fresh temporary folder, removed on drop.
struct Copy(PathBuf);

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

fn sample_copy(tag: &str) -> Copy {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let name = format!("lorisse_held_{tag}_{}_{nanos}", std::process::id());
    let to = std::env::temp_dir().join(name);
    copy_tree(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sample"), &to);
    Copy(to)
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// The copy made a git folder with one commit, its name and address set in it only.
fn git_copy(tag: &str) -> Copy {
    let copy = sample_copy(tag);
    git(&copy.0, &["init", "-q"]);
    for (key, value) in [("user.name", "sample"), ("user.email", "sample@example.invalid"), ("commit.gpgsign", "false"), ("core.autocrlf", "false")] {
        git(&copy.0, &["config", key, value]);
    }
    git(&copy.0, &["add", "-A"]);
    git(&copy.0, &["commit", "-q", "-m", "the sample"]);
    copy
}

fn limit(see: &[&str], write: Option<&[&str]>) -> Limit {
    let words = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
    Limit { see: words(see), write: write.map(words) }
}

fn ids(store: &Store) -> Vec<String> {
    store.list(&Filter::default()).iter().map(|e| e.id.to_string()).collect()
}

#[test]
fn c_5_4_an_opening_for_a_list_sees_those_repositories_and_no_other() {
    let copy = sample_copy("sees");
    let store = Store::open_read_held(&copy.0, Access::Free, "anthropic", &limit(&["club"], None)).unwrap();
    assert_eq!(ids(&store), ["C-0001"], "not listed");
    assert!(matches!(store.read(&Ref::new("M-0001")), Err(StoreError::Confidential(_))), "not read, as a confidential piece");
    assert!(store.search("boiler").unwrap().is_empty(), "not found");
    assert!(store.find("boiler").is_empty());
    assert!(store.tags().iter().all(|t| t.name != "garden"), "its tags not counted");
    let repos = store.repos();
    let out: Vec<&str> = repos.iter().filter(|r| r.held_out).map(|r| r.name.as_str()).collect();
    assert_eq!(out, ["home", "office", "confidential"]);
    let held = store.held().unwrap();
    assert_eq!((held.see.as_slice(), held.write.as_slice()), (["club".to_string()].as_slice(), ["club".to_string()].as_slice()));
}

#[test]
fn c_5_4_it_writes_only_in_the_repositories_its_list_of_writing_names() {
    let copy = git_copy("writes");
    let mut store = Store::open_write_held(&copy.0, Access::Free, "anthropic", &limit(&["club", "home"], Some(&["club"]))).unwrap();
    let home = NewMemory { title: "The hedge".into(), text: "Cut in May.".into(), ..NewMemory::default() };
    let named = NewMemory { repo: Some("home".into()), ..home.clone() };
    assert!(matches!(store.remember(&named), Err(StoreError::Held(_))));
    assert!(matches!(store.drawer("Cellar", "The wine cellar.", false), Err(StoreError::Held(_))));
    assert!(matches!(store.write_setting("rules.yaml", "x: 1\n", "a rule"), Err(StoreError::Held(_))));
    assert!(!copy.0.join("memories/M-0007.md").exists());
    let club = NewMemory { repo: Some("club".into()), ..home.clone() };
    assert_eq!(store.remember(&club).unwrap().id.to_string(), "C-0002");
    // One repository to write in: a filing that names none goes there.
    let mut store = Store::open_write_held(&copy.0, Access::Free, "anthropic", &limit(&["club", "home"], Some(&["club"]))).unwrap();
    assert_eq!(store.remember(&home).unwrap().id.to_string(), "C-0003");
    let mut none = Store::open_write_held(&copy.0, Access::Free, "anthropic", &limit(&["club"], Some(&[]))).unwrap();
    assert!(matches!(none.remember(&home), Err(StoreError::Held(_))));
    assert!(!copy.0.join("memories/M-0007.md").exists());
}

#[test]
fn c_5_4_the_list_gives_no_right_to_what_is_confidential() {
    let copy = sample_copy("rights");
    let alias = Store::open_read_held(&copy.0, Access::Free, "anthropic", &limit(&["confidential", "club"], None)).unwrap();
    assert!(!ids(&alias).contains(&"M-0006".to_string()));
    let other = Store::open_read_held(&copy.0, Access::Free, "gemini", &limit(&["office"], None)).unwrap();
    assert!(ids(&other).is_empty(), "office is open to anthropic only");
    let open = Store::open_read_held(&copy.0, Access::Free, "anthropic", &limit(&["office"], None)).unwrap();
    assert_eq!(ids(&open), ["O-0001"]);
}

#[test]
fn c_5_4_a_list_that_cannot_hold_opens_nothing() {
    let copy = sample_copy("cannot");
    for (l, said) in [
        (limit(&["nowhere"], None), "no repository named nowhere"),
        (limit(&[], None), "no repository is named to be seen"),
        (limit(&["club"], Some(&["home"])), "home is named to be written in"),
    ] {
        let err = Store::open_read_held(&copy.0, Access::Free, "anthropic", &l).unwrap_err();
        assert!(matches!(&err, StoreError::Held(why) if why.contains(said)), "{err}");
        assert!(Store::check_limit(&copy.0, "anthropic", &l).is_err());
    }
    let unheld = Store::open_read_for(&copy.0, Access::Free, "anthropic").unwrap();
    assert!(unheld.held().is_none() && unheld.repos().iter().all(|r| !r.held_out), "not held, nothing changes");
}
