//! A start held to some repositories: the two variables read once, when the program starts, and
//! never again; what every tool says when the start is shut, and the sentences of a held start.
//! The limit itself lives in the store's opening (`Store::open_read_held`); nothing of the memory
//! folder, no setting and no tool argument is read for it.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use lorisse_store::{Limit, Store, StoreError};

use crate::reading::folder::{self, Folder};
use crate::shared::{Answer, PROVIDER};

/// The repositories the program sees, by name, separated by commas.
pub const SEE: &str = "LORISSE_SEE";

/// The repositories, among those it sees, the program writes in; all it sees when not set, none
/// when set and empty.
pub const WRITE: &str = "LORISSE_WRITE";

/// The data file of the app a held start serves, an absolute path outside the memory folder.
pub const APP_FILE: &str = "LORISSE_APP_FILE";

/// `1` when this start may write the app's file.
pub const APP_FILE_WRITE: &str = "LORISSE_APP_FILE_WRITE";

/// The app's file of a held start: the path as given, and whether it may be written.
pub(crate) struct AppFile {
    pub(crate) path: PathBuf,
    pub(crate) write: bool,
}

/// What the start says.
pub(crate) enum Start {
    /// Neither variable set: not held.
    Free,
    /// Held to these lists, as written, with the app's file when one is named.
    Held(Limit, Option<AppFile>),
    /// Held shut, and why.
    Shut(String),
}

static START: OnceLock<Start> = OnceLock::new();

/// The start, read from the process's variables the first time and kept for the program's life.
pub(crate) fn start() -> &'static Start {
    START.get_or_init(read)
}

/// The limit of a held start; `None` when the start is not held, or is shut.
pub(crate) fn limit() -> Option<&'static Limit> {
    match start() {
        Start::Held(limit, _) => Some(limit),
        _ => None,
    }
}

/// The app's file of a held start; `None` when none is named, or the start is not held or shut.
pub(crate) fn app_file() -> Option<&'static AppFile> {
    match start() {
        Start::Held(_, app) => app.as_ref(),
        _ => None,
    }
}

/// Whether the start is held, shut or not.
pub(crate) fn is_held() -> bool {
    !matches!(start(), Start::Free)
}

/// A variable as it is: `None` when it is not set at all, its text when it is, empty or not.
fn variable(name: &str) -> Option<String> {
    std::env::var_os(name).map(|v| v.to_string_lossy().into_owned())
}

/// The names of a list: separated by commas, each trimmed, the blank ones left out.
fn names(text: &str) -> Vec<String> {
    text.split(',').map(str::trim).filter(|n| !n.is_empty()).map(String::from).collect()
}

/// The one sentence of a start held shut.
fn shut(why: &str) -> String {
    format!("Lorisse is started held, and {why}: it reads and writes nothing until its start is mended.")
}

fn read() -> Start {
    let see = variable(SEE);
    let write = variable(WRITE);
    let app = variable(APP_FILE);
    let app_write = variable(APP_FILE_WRITE);
    let unreplaced = [(SEE, &see), (WRITE, &write)]
        .into_iter()
        .find(|(_, v)| v.as_deref().is_some_and(|t| t.contains("${")));
    if let Some((name, _)) = unreplaced {
        return Start::Shut(shut(&format!("{name} holds a value that is not a list of repositories")));
    }
    let Some(see) = see else {
        return match (&write, &app, &app_write) {
            (None, None, None) => Start::Free,
            (Some(_), _, _) => Start::Shut(shut(&format!("its start names repositories to write in ({WRITE}) and none to see ({SEE})"))),
            _ => Start::Shut(shut(&format!("its start names an app's file ({APP_FILE} or {APP_FILE_WRITE}) and no repository to see ({SEE})"))),
        };
    };
    let app = match app_file_of(app, app_write) {
        Ok(app) => app,
        Err(why) => return Start::Shut(shut(&why)),
    };
    let see = names(&see);
    if see.is_empty() {
        return Start::Shut(shut(&format!("its start names no repository to see ({SEE} is empty)")));
    }
    let write = write.map(|w| names(&w));
    let outside = write.iter().flatten().find(|w| !see.iter().any(|s| s.eq_ignore_ascii_case(w)));
    if let Some(name) = outside {
        return Start::Shut(shut(&format!(
            "its start names {name} to write in, which is not among the repositories it sees"
        )));
    }
    Start::Held(Limit { see, write }, app)
}

/// The app's file as the start names it, the path taken as given; or why the start is shut.
fn app_file_of(app: Option<String>, app_write: Option<String>) -> Result<Option<AppFile>, String> {
    let write = match app_write.as_deref() {
        None => false,
        Some("1") => true,
        Some(other) => {
            return Err(format!("{APP_FILE_WRITE} is \"{other}\", and only 1 says the app's file may be written"))
        }
    };
    let Some(text) = app else {
        return match write {
            true => Err(format!("its start says the app's file may be written ({APP_FILE_WRITE}) and names none ({APP_FILE})")),
            false => Ok(None),
        };
    };
    let path = PathBuf::from(&text);
    if text.trim().is_empty() || text.contains("${") || !path.is_absolute() {
        return Err(format!("the app's file \"{text}\" ({APP_FILE}) is not an absolute path"));
    }
    if path.is_dir() {
        return Err(format!("the app's file {} is a folder", shown(&path)));
    }
    if !path.parent().is_some_and(Path::is_dir) {
        return Err(format!("the folder of the app's file {} does not exist", shown(&path)));
    }
    Ok(Some(AppFile { path, write }))
}

/// A path as it is said: forward slashes.
pub(crate) fn shown(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Whether the app's file is the memory folder or inside it, its links followed.
fn inside(file: &Path, root: &Path) -> bool {
    let Ok(root) = fs::canonicalize(root) else { return false };
    let folder = file.parent().and_then(|p| fs::canonicalize(p).ok());
    let real = fs::canonicalize(file).ok();
    [folder, real].into_iter().flatten().any(|p| p.starts_with(&root))
}

/// What a tool answers instead of its own answer: the start held shut, or held to a list the
/// memory folder found cannot hold; `None` otherwise, and when no memory folder is found.
pub(crate) fn gate() -> Option<Answer> {
    let (limit, app) = match start() {
        Start::Free => return None,
        Start::Shut(said) => return Some(Answer::error(said.clone())),
        Start::Held(limit, app) => (limit, app),
    };
    let Folder::At(root, _) = folder::find() else { return None };
    if let Some(app) = app.as_ref().filter(|a| inside(&a.path, &root)) {
        let why = format!("the app's file {} is inside the memory folder", shown(&app.path));
        return Some(Answer::error(shut(&why)));
    }
    match Store::check_limit(&root, PROVIDER, limit) {
        Err(StoreError::Held(why)) => Some(Answer::error(shut(&why))),
        _ => None,
    }
}

/// A list in words: `club`, `club and home`, `a, b and c`.
fn listed(names: &[String]) -> String {
    match names.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// What it writes in, in words.
fn writes_in(limit: &Limit) -> String {
    match &limit.write {
        None => "writes in all it sees".to_string(),
        Some(w) if w.is_empty() => "writes in none".to_string(),
        Some(w) => format!("writes only in {}", listed(w)),
    }
}

/// What `sync` answers on a held start, by the tool or by the program started with `sync`.
pub const NO_SYNC: &str = "This start of Lorisse is held, and a held start never sends nor receives: nothing was synced and no history was touched.";

/// The line `where` and `plop` give of a held start, so that a check from outside sees the limit;
/// `None` when the start is not held.
pub(crate) fn said() -> Option<String> {
    let limit = limit()?;
    let writes = limit.write.as_ref().unwrap_or(&limit.see);
    let default = match writes.as_slice() {
        [one] => format!(" A filing that names no repository goes to {one}."),
        _ => String::new(),
    };
    let app = match app_file() {
        Some(AppFile { path, write: true }) => format!(" The app's file: {}; this start may read it and write it.", shown(path)),
        Some(AppFile { path, write: false }) => format!(" The app's file: {}; this start may read it, never write it.", shown(path)),
        None => String::new(),
    };
    Some(format!(
        "This start of Lorisse is held: it sees the repositories {} and no other, and {}; it makes no repository, writes no rule and never syncs.{default}{app}",
        listed(&limit.see),
        writes_in(limit)
    ))
}

/// What a tool that takes a file of the machine into the memory answers on a held start.
pub const NO_FILE: &str = "This start of Lorisse is held, and a held start never takes a file of the machine into the memory: nothing was copied.";

/// The one sentence of a write a held start refuses; nothing was written.
pub(crate) fn refusal() -> String {
    match limit() {
        Some(limit) => format!(
            "This start of Lorisse is held: it sees {} and {}, so nothing was written.",
            listed(&limit.see),
            writes_in(limit)
        ),
        None => "This start of Lorisse is held, so nothing was written.".to_string(),
    }
}

/// The one sentence for what changes the memory's shape or the person's rules: `what` is refused.
pub(crate) fn never(what: &str) -> String {
    format!("This start of Lorisse is held, and a held start never {what}: nothing was written.")
}
