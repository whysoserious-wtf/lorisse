//! A repository's own settings (VALIDATION.md, the store's clause C-5.3): the repositories it
//! lists in a `drawers.yaml` at its root read as repositories of the memory, named after it,
//! numbered apart and following it in everything; an unknown key, or a repository inside one
//! that is itself inside another, is refused naming the file; a `config.yaml` of its own is never
//! read. On temporary copies of the sample.

use std::fs;
use std::path::{Path, PathBuf};

use lorisse_store::{Access, Filter, PieceId, Ref, Store, StoreError};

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
    let name = format!("lorisse_inner_{tag}_{}_{nanos}", std::process::id());
    let to = std::env::temp_dir().join(name);
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sample");
    copy_tree(&from, &to);
    Copy(to)
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn id(text: &str) -> PieceId {
    PieceId::parse(text).unwrap()
}

const DEV_ROW: &str = "repos:\n  - { name: dev, folder: dev, prefix: D, about: \"The development work.\" }\n";

const DEV_PIECE: &str = "---\nid: D-0001\ntitle: The build server\nkind: fact\ntags: []\nsource: chat\n\
captured: 2031-03-03T10:00:00+01:00\nupdated: 2031-03-03\nstatus: sorted\nlinks: []\n---\nOrdered on Monday.\n";

/// C-5.3: the office's own settings list `dev`: it reads as `office/dev`, its folder inside the
/// office, numbered D from its own counter, confidential and open as the office is, on the same
/// machines; the pieces in it are its own.
#[test]
fn a_repository_s_own_settings_list_repositories_that_read_as_the_memory_s_and_follow_it() {
    let copy = sample_copy("read");
    write(&copy.0, "office/drawers.yaml", DEV_ROW);
    write(&copy.0, "office/dev/ids.json", "{\n  \"D\": 3\n}\n");
    write(&copy.0, "office/dev/memories/D-0001.md", DEV_PIECE);
    let open = Store::open_read_for(&copy.0, Access::Free, "anthropic").unwrap();
    let repos = open.repos();
    let names: Vec<&str> = repos.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["home", "club", "office", "office/dev", "confidential"], "under its parent, right after it");
    let dev = repos.iter().find(|r| r.name == "office/dev").unwrap();
    assert_eq!(dev.folder, "office/dev");
    assert_eq!(dev.parent.as_deref(), Some("office"));
    assert_eq!(dev.prefix.as_deref(), Some("D"));
    assert_eq!(dev.about.as_deref(), Some("The development work."));
    assert!(dev.confidential && dev.open && dev.present && !dev.git, "{dev:?}");
    let office = repos.iter().find(|r| r.name == "office").unwrap();
    assert_eq!((dev.role, dev.here), (office.role, office.here));
    let piece = open.read(&Ref::new("D-0001")).unwrap();
    assert_eq!(piece.title(), "The build server");
    let listed = open.list(&Filter::default());
    let entry = listed.iter().find(|e| e.id == id("D-0001")).unwrap();
    assert_eq!(entry.repo.as_deref(), Some("office/dev"));
    let o1 = listed.iter().find(|e| e.id == id("O-0001")).unwrap();
    assert_eq!((entry.confidential, &entry.providers), (o1.confidential, &o1.providers), "as the office's own");
    assert!(entry.slice.is_none());
    assert_eq!(open.next_id("M", Some("office/dev")), id("D-0004"), "its own counter");
    assert_eq!(open.next_id("M", Some("office")), id("O-0002"), "the office's untouched");
    let closed = Store::open_read(&copy.0, Access::Free).unwrap();
    assert!(closed.list(&Filter::default()).iter().all(|e| e.id != id("D-0001")), "hidden with the office");
    assert!(matches!(closed.read(&Ref::new("D-0001")), Err(StoreError::Confidential(_))));
}

/// C-5.3: a key other than `repos:` in a repository's own settings refuses the opening, naming
/// the file and the key, as the root's settings do.
#[test]
fn an_unknown_key_in_a_repository_s_own_settings_is_refused_naming_it() {
    let copy = sample_copy("unknown");
    write(&copy.0, "office/drawers.yaml", &format!("kinds: [fact]\n{DEV_ROW}"));
    let err = Store::open_read(&copy.0, Access::Free).unwrap_err();
    let said = err.to_string();
    assert!(matches!(err, StoreError::Config(_)), "{said}");
    assert!(said.contains("office/drawers.yaml") && said.contains("kinds"), "{said}");
    let row = "repos:\n  - { name: dev, folder: dev, prefix: D, confidential: true }\n";
    write(&copy.0, "office/drawers.yaml", row);
    let said = Store::open_read(&copy.0, Access::Free).unwrap_err().to_string();
    assert!(said.contains("office/drawers.yaml") && said.contains("confidential"), "a row follows its repository: {said}");
    write(&copy.0, "office/drawers.yaml", "repos:\n  - { name: dev, folder: dev, prefix: C }\n");
    let said = Store::open_read(&copy.0, Access::Free).unwrap_err().to_string();
    assert!(said.contains("office/drawers.yaml") && said.contains("the prefix C is taken"), "{said}");
}

/// C-5.3: a `config.yaml` a repository already holds of its own, whatever its keys, is never
/// read: the memory opens as before, and only `drawers.yaml` lists repositories inside it.
#[test]
fn a_repository_s_own_config_yaml_with_other_keys_is_left_alone_and_the_memory_opens() {
    let copy = sample_copy("own_config");
    let theirs = "kinds: [fact]\nowner: Someone\nrepos:\n  - { name: x, folder: x, prefix: M, colour: red }\n";
    write(&copy.0, "office/config.yaml", theirs);
    let open = Store::open_read_for(&copy.0, Access::Free, "anthropic").unwrap();
    let names: Vec<String> = open.repos().into_iter().map(|r| r.name).collect();
    assert_eq!(names, ["home", "club", "office", "confidential"], "nothing read from it");
    assert_eq!(open.read(&Ref::new("O-0001")).unwrap().id(), Some(id("O-0001")));
    write(&copy.0, "office/drawers.yaml", DEV_ROW);
    let both = Store::open_read_for(&copy.0, Access::Free, "anthropic").unwrap();
    assert!(both.repos().iter().any(|r| r.name == "office/dev"), "drawers.yaml read beside it");
    assert_eq!(fs::read_to_string(copy.0.join("office/config.yaml")).unwrap(), theirs, "left as it was");
}

/// C-5.3: a repository inside one that is itself inside another is refused: one level only.
#[test]
fn a_second_level_inside_is_refused_naming_the_file() {
    let copy = sample_copy("second");
    write(&copy.0, "office/drawers.yaml", DEV_ROW);
    write(&copy.0, "office/dev/drawers.yaml", "repos:\n  - { name: tools, folder: tools, prefix: X }\n");
    let err = Store::open_read(&copy.0, Access::Free).unwrap_err();
    let said = err.to_string();
    assert!(matches!(err, StoreError::Config(_)), "{said}");
    assert!(said.contains("office/dev/drawers.yaml") && said.contains("one level only"), "{said}");
}
