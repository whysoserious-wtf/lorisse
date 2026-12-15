//! Held — an opening made for a list of repositories: the ones it sees and the ones it writes
//! in, checked against the folder once at the opening, then asked of every path the store reads
//! or writes, as the confidential flag is.
//!
//! A name is a repository's as its row carries it (`club`, `office/dev`), capitals ignored; the
//! root's is its row's, else the folder's own name. A repository inside a named one is seen, and
//! written in, with it. Flow: `Limit` → `check` → `Held` → `sees_path` / `writes_path`.

use std::path::Path;

use crate::config::StoreConfig;
use crate::error::StoreError;
use crate::layer::CONFIDENTIAL;
use crate::repos::{self, ROOT_FOLDER};

// =============================================================================
// Interface
// =============================================================================

/// The lists an opening is made for, as its starter wrote them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Limit {
    /// The repositories seen, by name.
    pub see: Vec<String>,
    /// The repositories written in, by name; `None`: every one seen.
    pub write: Option<Vec<String>>,
}

/// A limit checked against the folder, every name as its row carries it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// The repositories named to be seen.
    pub see: Vec<String>,
    /// The repositories named to be written in.
    pub write: Vec<String>,
    /// The root's name.
    root: String,
    /// Every repository seen: those named, and those inside them.
    seen: Vec<String>,
    /// Every repository written in: those named, and those inside them.
    writes: Vec<String>,
}

impl Held {
    /// Whether the repository named `name` is seen, capitals ignored.
    pub fn sees(&self, name: &str) -> bool {
        has(&self.seen, name)
    }

    /// Whether the repository named `name` is written in, capitals ignored.
    pub fn writes(&self, name: &str) -> bool {
        has(&self.writes, name)
    }

    /// The one repository named to be written in, where a filing that names none goes; `None`
    /// with several or none.
    pub fn only_write(&self) -> Option<&str> {
        match self.write.as_slice() {
            [one] => Some(one.as_str()),
            _ => None,
        }
    }
}

// =============================================================================
// Implementation
// =============================================================================

fn has(list: &[String], name: &str) -> bool {
    list.iter().any(|n| n.eq_ignore_ascii_case(name.trim()))
}

impl Held {
    /// The name of the repository holding `rel`, a path from the root.
    pub(crate) fn repo_of(&self, config: &StoreConfig, rel: &str) -> String {
        repos::row_of(config, rel).map_or_else(|| self.root.clone(), |r| r.name)
    }

    /// Whether the piece at `rel` is seen.
    pub(crate) fn sees_path(&self, config: &StoreConfig, rel: &str) -> bool {
        self.sees(&self.repo_of(config, rel))
    }

    /// Whether a file at `rel` may be written.
    pub(crate) fn writes_path(&self, config: &StoreConfig, rel: &str) -> bool {
        self.writes(&self.repo_of(config, rel))
    }
}

/// The repositories a limit can name: the root, every row, `confidential/` when it is there and
/// no row lists it; each with whether it is on this machine and the folder it is inside.
fn known(config: &StoreConfig, root: &Path) -> Vec<(String, bool, Option<String>)> {
    let mut out = vec![(repos::root_name_of(config, root), true, None)];
    for row in config.repos.iter().filter(|r| r.folder != ROOT_FOLDER) {
        let here = repos::listed_here(row) && root.join(&row.folder).is_dir();
        out.push((row.name.trim().to_string(), here, row.parent.clone()));
    }
    let listed = config.repos.iter().any(|r| r.folder == CONFIDENTIAL);
    if !listed && root.join(CONFIDENTIAL).is_dir() {
        out.push((CONFIDENTIAL.to_string(), true, None));
    }
    out
}

/// The names given, each the name its row carries, or the reason the limit holds the opening
/// shut.
fn named(given: &[String], known: &[(String, bool, Option<String>)]) -> Result<Vec<String>, StoreError> {
    let mut out: Vec<String> = Vec::new();
    for name in given.iter().map(|n| n.trim()).filter(|n| !n.is_empty()) {
        let Some((canon, here, _)) = known.iter().find(|(k, _, _)| k.eq_ignore_ascii_case(name)) else {
            return Err(StoreError::Held(format!("the memory folder holds no repository named {name}")));
        };
        if !here {
            return Err(StoreError::Held(format!("the repository {canon} is not on this machine")));
        }
        if !has(&out, canon) {
            out.push(canon.clone());
        }
    }
    Ok(out)
}

/// The names and every repository inside one of them.
fn with_inner(names: &[String], config: &StoreConfig, known: &[(String, bool, Option<String>)]) -> Vec<String> {
    let mut out = names.to_vec();
    for (name, _, parent) in known {
        let Some(folder) = parent else { continue };
        let above = config.repos.iter().find(|r| &r.folder == folder).map(|r| r.name.trim().to_string());
        if above.is_some_and(|a| has(names, &a)) && !has(&out, name) {
            out.push(name.clone());
        }
    }
    out
}

/// The limit checked against the folder's settings: every name one of its repositories, on this
/// machine; at least one seen; each written one among those named to be seen.
///
/// # Errors
/// [`StoreError::Held`] naming what is wrong; a limit is never dropped for it.
pub(crate) fn check(config: &StoreConfig, root: &Path, limit: &Limit) -> Result<Held, StoreError> {
    let known = known(config, root);
    let see = named(&limit.see, &known)?;
    if see.is_empty() {
        return Err(StoreError::Held("no repository is named to be seen".into()));
    }
    let write = match &limit.write {
        None => see.clone(),
        Some(given) => named(given, &known)?,
    };
    if let Some(out) = write.iter().find(|w| !has(&see, w)) {
        return Err(StoreError::Held(format!(
            "the repository {out} is named to be written in, and it is not among those seen"
        )));
    }
    Ok(Held {
        seen: with_inner(&see, config, &known),
        writes: with_inner(&write, config, &known),
        root: known[0].0.clone(),
        see,
        write,
    })
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn config(yaml: &str) -> StoreConfig {
        serde_yaml_ng::from_str(yaml).unwrap()
    }

    fn limit(see: &[&str], write: Option<&[&str]>) -> Limit {
        let words = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
        Limit { see: words(see), write: write.map(words) }
    }

    #[test]
    fn a_name_is_read_as_its_row_carries_it_and_a_path_said_with_its_repository() {
        let dir = std::env::temp_dir().join(format!("lorisse_held_unit_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("club")).unwrap();
        let config = config("repos:\n  - { name: home, folder: . }\n  - { name: club, folder: club }\n  - { name: away, folder: away }\n");
        let held = check(&config, &dir, &limit(&["CLUB", "home"], Some(&["club"]))).unwrap();
        assert_eq!(held.see, ["club", "home"]);
        assert_eq!(held.write, ["club"]);
        assert!(held.sees_path(&config, "memories/M-1.md") && !held.writes_path(&config, "memories/M-1.md"));
        assert!(held.writes_path(&config, "club/memories/M-1.md"));
        let said = |l: Limit| check(&config, &dir, &l).unwrap_err().to_string();
        assert!(said(limit(&["nowhere"], None)).contains("no repository named nowhere"));
        assert!(said(limit(&["away"], None)).contains("away is not on this machine"));
        assert!(said(limit(&["club"], Some(&["home"]))).contains("home is named to be written in"));
        assert!(said(limit(&[" "], None)).contains("no repository is named to be seen"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
