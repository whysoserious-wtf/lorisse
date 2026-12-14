//! Sync: `sync` brings each repository of the memory folder in step with its own remote, what
//! another machine filed arriving and what was filed here leaving (`steps.rs`, `merge.rs`);
//! `auto` writes the person's choice in the folder's settings. With it on, `plop` syncs before
//! it reads and the writing call sends each filing. A session on a branch of its own is synced
//! with the remote's main branch. Git runs through the store's door to the remotes, one call at
//! a time, never asking at a terminal.

mod merge;
mod steps;

use std::fs;
use std::path::{Path, PathBuf};

use lorisse_store::remote::{git_in, Signed};
use lorisse_store::{RepoState, Since, StoreConfig, CONFIG_FILE};

use crate::json::Json;
use crate::shared::{counted, held, root, Answer, Memory};

pub(crate) use steps::Outcome;

/// The line of the folder's settings that makes sync automatic.
pub const AUTO_LINE: &str = "sync: auto";

/// The word after `sync:` that means automatic.
const AUTO_WORD: &str = "auto";

/// The `job:` word of a sync's commits: undo never takes one back.
pub(crate) const SYNC_JOB: &str = "sync";

/// The sentence a writing tool's answer gains when its filing could not be sent.
pub const NOT_SENT: &str = "Not sent yet: it leaves at the next sync.";

/// What `undo` says when the change it would take back is a sync.
pub const NO_UNDO_OF_SYNC: &str = "The last change is a sync with another machine, and undo never takes back a sync: nothing was done.";

/// What `undo` says when the change named is a sync.
pub const NAMED_SYNC: &str = "That change is a sync with another machine, and undo never takes back a sync: nothing was done.";

/// What `sync` expects, said when its argument is of the wrong kind.
pub const EXPECTED: &str = "sync takes \"auto\", if given: on or off, as a text.";

/// The words of a repository that is confidential and not open to Claude.
const HIDDEN: &str = "a confidential repository";

/// One repository of the folder as sync sees it.
pub(crate) struct Repo {
    /// Its name as the answers say it.
    pub(crate) name: String,
    /// Its folder on this machine.
    pub(crate) dir: PathBuf,
    /// `""` for the root, else `<folder>/`: its paths made the folder's.
    pub(crate) outer: String,
    /// Confidential and not open to Claude: no piece of it is named.
    pub(crate) hidden: bool,
}

/// What every repository's sync needs to know of the folder.
pub(crate) struct Folder {
    pub(crate) config: StoreConfig,
    pub(crate) root_name: String,
    /// The rows at the root: folder, name, hidden; the root's own pieces are said with its name.
    pub(crate) rows: Vec<(String, String, bool)>,
}

/// The repositories of the folder: those that keep a history of their own on this machine, the
/// root first; a row not on this machine with its outcome already said.
pub(crate) fn repos(root: &Path) -> Result<(Folder, Vec<(Repo, Option<Outcome>)>), String> {
    let memory = Memory::open(root)?;
    let config = memory.store.config().clone();
    let states = memory.store.repos();
    let mut out = Vec::new();
    let mut rows = Vec::new();
    for state in &states {
        let hidden = (state.confidential && !state.open) || state.held_out;
        let name = if hidden { HIDDEN.to_string() } else { state.name.clone() };
        let at_root = state.folder == ".";
        if !at_root {
            rows.push((state.folder.clone(), name.clone(), hidden));
        }
        // Held: a repository left out is never named; one it sees but does not write in, or
        // whose history holds one it does not write in, is said and left as it is.
        if state.held_out {
            continue;
        }
        let history = (at_root || state.git) && state.present;
        if let (Some(held), true) = (memory.store.held(), history) {
            let shares = state.git && sharing(&states, state).any(|s| !held.writes(&s.name));
            if !held.writes(&state.name) || shares {
                let repo = Repo { name, dir: root.join(&state.folder), outer: String::new(), hidden };
                out.push((repo, Some(Outcome::Held(held.writes(&state.name)))));
                continue;
            }
        }
        let (dir, outer) = match at_root {
            true => (root.to_path_buf(), String::new()),
            false => (root.join(&state.folder), format!("{}/", state.folder)),
        };
        let repo = Repo { name, dir, outer, hidden };
        if !state.present {
            if !hidden {
                out.push((repo, Some(Outcome::NotHere)));
            }
            continue;
        }
        match (at_root, state.git) {
            (true, false) => out.push((repo, Some(Outcome::NoHistory))),
            (_, true) => out.push((repo, None)),
            (false, false) => {}
        }
    }
    Ok((Folder { config, root_name: memory.root_name.clone(), rows }, out))
}

/// The repositories whose files the history of `of` holds: those without a history of their own
/// at the root's for the root, those inside it without one for a repository.
fn sharing<'a>(states: &'a [RepoState], of: &'a RepoState) -> impl Iterator<Item = &'a RepoState> {
    let git_of = |name: &str| states.iter().any(|s| s.name == name && s.git);
    let at_root = of.folder == ".";
    states.iter().filter(move |s| {
        if s.folder == "." || s.git {
            return false;
        }
        match (&s.parent, at_root) {
            (Some(parent), true) => !git_of(parent),
            (None, true) => true,
            (Some(parent), false) => *parent == of.name,
            (None, false) => false,
        }
    })
}

/// Every repository brought in step, each with its outcome.
pub(crate) fn run(root: &Path) -> Result<Vec<(String, Outcome)>, String> {
    let (folder, repos) = repos(root)?;
    Ok(repos
        .into_iter()
        .map(|(repo, said)| {
            let outcome = said.unwrap_or_else(|| steps::one(&repo, &folder));
            (repo.name, outcome)
        })
        .collect())
}

/// `sync`: the person's choice written when `auto` is given, then every repository in step.
pub fn call(args: Option<&Json>) -> Answer {
    let root = match root() {
        Ok(root) => root,
        Err(answer) => return answer,
    };
    let auto = match args.and_then(|a| a.get("auto")) {
        None | Some(Json::Null) => None,
        Some(Json::Bool(on)) => Some(*on),
        Some(Json::Str(s)) if s.trim().eq_ignore_ascii_case("on") => Some(true),
        Some(Json::Str(s)) if s.trim().eq_ignore_ascii_case("off") => Some(false),
        Some(Json::Str(s)) if s.trim().is_empty() => None,
        Some(_) => return Answer::error(EXPECTED.to_string()),
    };
    let mut lines = Vec::new();
    if auto.is_some() && held::is_held() {
        return Answer::error(held::never("changes the sync's setting"));
    }
    if let Some(on) = auto {
        match set_auto(&root, on) {
            Ok(said) => lines.push(said),
            Err(said) => return Answer::error(said),
        }
        if !on {
            return Answer::ok(lines.join("\n"));
        }
    }
    match run(&root) {
        Ok(outcomes) => {
            lines.push("Synced with your own remotes, one line a repository:".to_string());
            lines.extend(outcomes.iter().map(|(name, o)| o.line(name)));
            if let Some(stop) = outcomes.iter().find_map(|(_, o)| o.no_git()) {
                lines.push(stop.to_string());
            }
            Answer::ok(lines.join("\n"))
        }
        Err(said) => Answer::error(said),
    }
}

// =============================================================================
// Automatic
// =============================================================================

/// Whether the folder's settings say sync is automatic.
pub(crate) fn is_auto(root: &Path) -> bool {
    StoreConfig::load(root).is_ok_and(|c| c.sync.trim() == AUTO_WORD)
}

/// The settings' text with the line `sync: auto` set or removed, every other line as it was.
pub(crate) fn with_auto(text: &str, on: bool) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let at = lines.iter().position(|l| l.starts_with("sync:"));
    let mut out = String::new();
    match (at, on) {
        (Some(i), true) => {
            out.push_str(&lines[..i].concat());
            let ending = &lines[i][lines[i].trim_end_matches(['\r', '\n']).len()..];
            out.push_str(AUTO_LINE);
            out.push_str(ending);
            out.push_str(&lines[i + 1..].concat());
        }
        (Some(i), false) => {
            out.push_str(&lines[..i].concat());
            out.push_str(&lines[i + 1..].concat());
        }
        (None, true) => {
            out.push_str(text);
            if !text.is_empty() && !text.ends_with('\n') {
                out.push_str(nl);
            }
            out.push_str(AUTO_LINE);
            out.push_str(nl);
        }
        (None, false) => out.push_str(text),
    }
    out
}

/// The line written or removed in the root's settings, one commit by Lorisse under git.
fn set_auto(root: &Path, on: bool) -> Result<String, String> {
    let path = root.join(CONFIG_FILE);
    let before = fs::read_to_string(&path).unwrap_or_default();
    let after = with_auto(&before, on);
    if after == before {
        return Ok(match on {
            true => "Sync is automatic already: nothing was written.".to_string(),
            false => "Sync is not automatic: nothing was written.".to_string(),
        });
    }
    let git = root.join(".git").exists();
    let run = |args: &[&str], signed| git_in(root, args, signed);
    if git {
        let dirty = run(&["status", "--porcelain", "--", CONFIG_FILE], Signed::Folder).unwrap_or_default();
        if !dirty.trim().is_empty() {
            return Err(format!("{CONFIG_FILE} has changes not committed: commit them or drop them first; nothing was written."));
        }
    }
    let back = |said: String| {
        let _ = fs::write(&path, &before);
        if git {
            let _ = run(&["reset", "-q", "--", CONFIG_FILE], Signed::Folder);
        }
        said
    };
    fs::write(&path, &after).map_err(|e| format!("{CONFIG_FILE} could not be written ({e}): nothing was written."))?;
    if let Err(e) = StoreConfig::load(root) {
        return Err(back(format!("{CONFIG_FILE} would no longer read ({e}): it is left as it was.")));
    }
    let mut kept = String::new();
    if git {
        let subject = match on {
            true => "sync: automatic, on the person's word",
            false => "sync: no longer automatic, on the person's word",
        };
        let made = run(&["add", "--", CONFIG_FILE], Signed::Folder)
            .and_then(|_| run(&["commit", "--quiet", "-m", subject, "-m", "job: plugin", "--", CONFIG_FILE], Signed::Lorisse))
            .and_then(|_| run(&["rev-parse", "--short=7", "HEAD"], Signed::Folder));
        match made {
            Ok(id) => {
                let name = StoreConfig::load(root).ok().and_then(|c| c.repos.iter().find(|r| r.folder == ".").map(|r| r.name.clone()));
                let name = name.unwrap_or_else(|| root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                kept = format!(", in one commit of {name} ({})", id.trim());
            }
            Err(_) => return Err(back(format!("Nothing was written: the change of {CONFIG_FILE} could not be committed, the folder is as it was."))),
        }
    }
    Ok(match on {
        true => format!("Sync is automatic now: the line \"{AUTO_LINE}\" is written in {CONFIG_FILE}{kept}. What another machine files arrives at plop, and each filing here leaves after its commit, to your own remote only."),
        false => format!("Sync is no longer automatic: the line \"{AUTO_LINE}\" is gone from {CONFIG_FILE}{kept}. Lorisse now reaches your remote only when sync is called."),
    })
}

/// After a writing tool's commit, with sync automatic: each repository ahead of its remote sent,
/// to the remote's main branch from a session's own; the sentences to add when one could not be,
/// or when the remote refused its main branch.
pub(crate) fn send_after(root: &Path) -> Option<String> {
    if !is_auto(root) {
        return None;
    }
    let (_, repos) = repos(root).ok()?;
    let mut failed = false;
    let mut said = Vec::new();
    for (repo, outcome) in repos {
        if outcome.is_some() || !steps::has_remote(&repo.dir) {
            continue;
        }
        let Ok(link) = steps::link_of(&repo.dir, true) else { continue };
        if steps::waiting(&repo.dir, &link).unwrap_or(0) == 0 {
            continue;
        }
        match steps::push(&repo.dir, &link) {
            steps::Sent::Yes => {}
            steps::Sent::No => failed = true,
            steps::Sent::Elsewhere => said.push(steps::refused_sentence(Some(&repo.name), link.target(), &link.branch)),
        }
    }
    if failed {
        said.push(NOT_SENT.to_string());
    }
    (!said.is_empty()).then(|| said.join(" "))
}

// =============================================================================
// What plop says
// =============================================================================

/// The line of the state on sync: automatic, or how many changes wait to be sent, or no remote.
pub(crate) fn state_line(root: &Path) -> String {
    let Ok((_, repos)) = repos(root) else {
        return "Sync: this memory has no remote, so it stays on this machine.".to_string();
    };
    let linked: Vec<Repo> = repos
        .into_iter()
        .filter(|(r, said)| said.is_none() && steps::has_remote(&r.dir))
        .map(|(r, _)| r)
        .collect();
    if linked.is_empty() {
        return "Sync: this memory has no remote, so it stays on this machine.".to_string();
    }
    if is_auto(root) {
        return "Sync: automatic, with the person's own remote: what another machine files arrives, what is filed here leaves.".to_string();
    }
    let mut waiting = Some(0usize);
    for repo in &linked {
        let count = steps::link_of(&repo.dir, false).ok().and_then(|link| steps::waiting(&repo.dir, &link));
        waiting = waiting.zip(count).map(|(a, b)| a + b);
    }
    match waiting {
        Some(0) => "Sync: not automatic; nothing waits to be sent.".to_string(),
        Some(n) => format!("Sync: not automatic; {} not sent yet.", counted(n, "change is", "changes are")),
        None => "Sync: not automatic.".to_string(),
    }
}

/// What `plop` says arrived, after the state; `None` when nothing did.
pub(crate) fn arrived_paragraph(outcomes: &[(String, Outcome)]) -> Option<String> {
    let said: Vec<String> = outcomes.iter().filter_map(|(name, o)| o.for_plop(name)).collect();
    (!said.is_empty()).then(|| said.join(" "))
}

// =============================================================================
// Undo
// =============================================================================

/// What `undo` says instead, when the change it would take back is a sync.
pub(crate) fn undo_stops(memory: &Memory, change: Option<&str>) -> Option<&'static str> {
    let mut commits = memory.store.lorisse_commits(&Since::All).ok()?;
    // Held, a change it may not take back is as if it was never made.
    if memory.store.held().is_some() {
        commits.retain(|c| memory.store.may_undo(&c.id));
    }
    let stops = match change.map(str::trim).filter(|c| !c.is_empty()) {
        None => commits
            .iter()
            .find(|c| !c.undone && c.job != "counter")
            .is_some_and(|c| c.job == SYNC_JOB),
        Some(text) => {
            let hex = text.len() >= 7 && text.chars().all(|c| c.is_ascii_hexdigit());
            let named = hex && commits.iter().any(|c| c.job == SYNC_JOB && c.id.starts_with(&text.to_lowercase()));
            return named.then_some(NAMED_SYNC);
        }
    };
    stops.then_some(NO_UNDO_OF_SYNC)
}
