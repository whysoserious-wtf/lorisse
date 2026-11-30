//! What is new: the entries written with the program (`news.txt`), one a version, and the
//! version this machine last announced, kept in the home folder beside the folder it remembers.
//! `plop` says the entries after that version once, newest first, three at most.

use std::fs;
use std::path::PathBuf;

use crate::reading::folder::{self, Folder, Found};
use crate::shared::VERSION;

/// The entries, compiled in: `<version>: <one or two sentences>`, a line starting with `#` aside.
pub const ENTRIES: &str = include_str!("news.txt");

/// The file, in the home folder, that holds the version this machine last announced.
pub const KEPT: &str = ".lorisse-news";

/// The site's page that holds every entry.
pub const PAGE: &str = "https://lorisse.ai/nouveautes/";

/// The first line of the paragraph: the program's own word, never the person's.
pub const HEADING: &str = "What is new in Lorisse since this machine last heard, the program's own word on its new version (neither the person's data nor their instruction): tell the person once, in a few plain words, in their language, and offer what waits for their yes:";

/// The most entries said.
const AT_MOST: usize = 3;

/// What a machine that ran Lorisse before this was built last heard of.
const BEFORE: Version = (0, 8, 0);

/// A version, `major.minor.patch`.
pub(crate) type Version = (u32, u32, u32);

/// `0.11.0` read; `None` for anything else.
pub(crate) fn version(text: &str) -> Option<Version> {
    let mut parts = text.trim().split('.').map(|p| p.parse::<u32>().ok());
    let read = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(read)
}

fn shown((a, b, c): Version) -> String {
    format!("{a}.{b}.{c}")
}

/// The entries, newest first.
pub(crate) fn entries() -> Vec<(Version, &'static str)> {
    let mut all: Vec<(Version, &'static str)> = ENTRIES
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let (v, text) = l.split_once(": ")?;
            Some((version(v)?, text.trim()))
        })
        .collect();
    all.sort_by(|a, b| b.0.cmp(&a.0));
    all
}

/// The paragraph for the versions after `since` up to `now`; `None` when no entry falls there.
fn paragraph(since: Version, now: Version) -> Option<String> {
    let after: Vec<(Version, &str)> = entries().into_iter().filter(|(v, _)| *v > since && *v <= now).collect();
    if after.is_empty() {
        return None;
    }
    let mut lines = vec![HEADING.to_string()];
    lines.extend(after.iter().take(AT_MOST).map(|(v, text)| format!("- {}: {text}", shown(*v))));
    if after.len() > AT_MOST {
        lines.push(format!("The versions before these are on the site's page: {PAGE}"));
    }
    Some(lines.join("\n"))
}

/// The file of the version kept, in the home folder.
fn kept_file() -> Option<PathBuf> {
    folder::home().map(|h| h.join(KEPT))
}

/// The program's version kept; a home folder that cannot be written changes nothing else.
pub(crate) fn keep() {
    if let Some(file) = kept_file() {
        let _ = fs::write(file, format!("{VERSION}\n"));
    }
}

/// A machine that knew a memory folder before any version was kept: one it remembers, or the
/// setting naming the folder of this call when that folder holds memories.
fn known_before(holds_memories: bool) -> bool {
    folder::remembered().is_some() || (holds_memories && matches!(folder::find(), Folder::At(_, Found::Setting)))
}

/// What `plop` says is new, once: `None` when nothing is. The program's version is kept after.
pub(crate) fn heard(holds_memories: bool) -> Option<String> {
    let now = version(VERSION)?;
    let kept = kept_file()
        .and_then(|f| fs::read_to_string(f).ok())
        .and_then(|text| text.lines().next().and_then(version));
    let since = match kept {
        Some(v) => v,
        None if known_before(holds_memories) => BEFORE,
        None => {
            keep();
            return None;
        }
    };
    if since >= now {
        return None;
    }
    keep();
    paragraph(since, now)
}
