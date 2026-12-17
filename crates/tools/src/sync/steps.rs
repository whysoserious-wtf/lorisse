//! One repository brought in step: its remote and its branch found, the remote fetched, then
//! nothing to do, a fast-forward, a send, or the two sides merged (`merge.rs`); and the words
//! each outcome is said with.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use lorisse_store::remote::{git_in, Failed, Signed};
use lorisse_store::PieceId;

use super::{merge, Folder, Repo};
use crate::shared::counted;

/// What one repository's sync did.
pub(crate) enum Outcome {
    /// Its folder is not on this machine.
    NotHere,
    /// The folder is not under git.
    NoHistory,
    /// No remote is set.
    NoRemote,
    /// Its history is on no branch.
    NoBranch,
    /// Git cannot be started on this machine.
    NoGit,
    /// The remote did not answer, or refused to be read.
    NotReached,
    /// Nothing new on either side.
    InStep,
    /// Something arrived, left, or both.
    Moved(Moved),
    /// The same files changed on both sides: those named, nothing written.
    GivenUp(Vec<String>),
    /// Stopped before anything was written, and why.
    Stopped(String),
}

/// What arrived and what left.
#[derive(Default)]
pub(crate) struct Moved {
    /// The new pieces that arrived, by repository of the memory.
    pub(crate) arrived: Vec<(String, usize)>,
    /// Commits arrived.
    pub(crate) came: bool,
    /// The new pieces that left.
    pub(crate) left: usize,
    /// Commits left, or were to leave.
    pub(crate) went: bool,
    /// Each number given anew here: the old, the new.
    pub(crate) renumbered: Vec<(String, String)>,
    /// Each piece both machines changed and that was brought together, said whole.
    pub(crate) joined: Vec<String>,
    /// What was to leave could not be sent.
    pub(crate) not_sent: bool,
    /// The remote refused its main branch: that branch, and the session's own the pieces went to.
    pub(crate) refused: Option<(String, String)>,
}

/// The repository's remote, its branch, the remote's main branch when it is another one, and
/// the branch synced with as last fetched.
pub(crate) struct Link {
    pub(crate) remote: String,
    pub(crate) branch: String,
    /// The remote's main branch, when the branch checked out is not it (a session's own branch).
    pub(crate) main: Option<String>,
    pub(crate) tracking: String,
}

impl Link {
    /// The remote and the branch checked out, the remote's main branch found as `ask` allows.
    fn aimed(dir: &Path, remote: String, branch: String, ask: bool) -> Link {
        let main = main_of(dir, &remote, ask).filter(|m| *m != branch);
        let tracking = format!("refs/remotes/{remote}/{}", main.as_deref().unwrap_or(&branch));
        Link { remote, branch, main, tracking }
    }

    /// The branch of the remote this one is brought in step with, and sent to.
    pub(crate) fn target(&self) -> &str {
        self.main.as_deref().unwrap_or(&self.branch)
    }

    /// The same link, the remote asked for its main branch when the clone does not name it.
    pub(crate) fn asked(self, dir: &Path) -> Link {
        Link::aimed(dir, self.remote, self.branch, true)
    }
}

/// The branch the remote names as its own: `refs/remotes/<remote>/HEAD` when the clone has it;
/// else, when `ask`, what the remote answers (its `HEAD`, else `main` when it has one); else
/// `main` when the remote had one as last fetched.
pub(crate) fn main_of(dir: &Path, remote: &str, ask: bool) -> Option<String> {
    let prefix = format!("refs/remotes/{remote}/");
    let head = format!("{prefix}HEAD");
    if let Ok(out) = git(dir, &["symbolic-ref", "-q", &head]) {
        let named = out.trim().strip_prefix(&prefix).filter(|n| !n.is_empty() && *n != "HEAD");
        if let Some(named) = named {
            return Some(named.to_string());
        }
    }
    if ask {
        if let Ok(out) = git(dir, &["ls-remote", "--symref", remote, "HEAD", "refs/heads/main"]) {
            let named = out.lines().find_map(|l| l.strip_prefix("ref: refs/heads/")?.strip_suffix("\tHEAD"));
            if let Some(named) = named.filter(|n| !n.is_empty()) {
                return Some(named.to_string());
            }
            return out.lines().any(|l| l.ends_with("\trefs/heads/main")).then(|| "main".to_string());
        }
    }
    rev(dir, &format!("{prefix}main")).map(|_| "main".to_string())
}

/// Git in the repository's folder, signed as the folder.
pub(crate) fn git(dir: &Path, args: &[&str]) -> Result<String, Failed> {
    git_in(dir, args, Signed::Folder)
}

/// Whether the repository names a remote, read from its own settings file, no program run.
pub(crate) fn has_remote(dir: &Path) -> bool {
    let dot = dir.join(".git");
    match fs::read_to_string(dot.join("config")) {
        Ok(text) => text.contains("[remote \""),
        Err(_) if dot.is_file() => git(dir, &["remote"]).is_ok_and(|r| !r.trim().is_empty()),
        Err(_) => false,
    }
}

/// The remote and branch the repository syncs with: the branch's own remote, else `origin`,
/// else the first one; the remote's main branch when it is not the one checked out, the remote
/// asked for it only when `ask`.
pub(crate) fn link_of(dir: &Path, ask: bool) -> Result<Link, Outcome> {
    let remotes: Vec<String> = match git(dir, &["remote"]) {
        Ok(out) => out.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect(),
        Err(Failed::NotStarted(_)) => return Err(Outcome::NoGit),
        Err(_) => return Err(Outcome::NoHistory),
    };
    if remotes.is_empty() {
        return Err(Outcome::NoRemote);
    }
    let branch = git(dir, &["symbolic-ref", "--short", "-q", "HEAD"]).map(|b| b.trim().to_string());
    let branch = branch.ok().filter(|b| !b.is_empty()).ok_or(Outcome::NoBranch)?;
    let key = format!("branch.{branch}.remote");
    let named = git(dir, &["config", "--get", &key]).ok().map(|r| r.trim().to_string());
    let remote = named
        .filter(|r| remotes.contains(r))
        .or_else(|| remotes.iter().find(|r| *r == "origin").cloned())
        .unwrap_or_else(|| remotes[0].clone());
    Ok(Link::aimed(dir, remote, branch, ask))
}

/// A commit's full id, `None` when the name leads to none.
pub(crate) fn rev(dir: &Path, name: &str) -> Option<String> {
    let spec = format!("{name}^{{commit}}");
    let out = git(dir, &["rev-parse", "--verify", "-q", &spec]).ok()?;
    Some(out.trim().to_string()).filter(|id| !id.is_empty())
}

/// How many commits here the remote has not received, as last fetched; no program toward it.
pub(crate) fn waiting(dir: &Path, link: &Link) -> Option<usize> {
    let head = rev(dir, "HEAD")?;
    let range = match rev(dir, &link.tracking) {
        Some(theirs) => format!("{theirs}..{head}"),
        None => head,
    };
    git(dir, &["rev-list", "--count", &range]).ok()?.trim().parse().ok()
}

/// Where a send went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sent {
    /// Received on the branch synced with.
    Yes,
    /// The remote refused its main branch; received on the session's own.
    Elsewhere,
    /// Not received.
    No,
}

/// This branch sent to the remote's main branch, or to its own name when that is the same; when
/// the remote refuses its main branch, sent to the session's own instead. Never forced: a send
/// that is not a fast-forward is refused by git, and is not sent.
pub(crate) fn push(dir: &Path, link: &Link) -> Sent {
    let to = format!("HEAD:refs/heads/{}", link.target());
    match git(dir, &["push", "--quiet", &link.remote, &to]) {
        Ok(_) => Sent::Yes,
        Err(Failed::Refused(said)) if link.main.is_some() && said.contains("[remote rejected]") => {
            let own = format!("HEAD:refs/heads/{}", link.branch);
            match git(dir, &["push", "--quiet", &link.remote, &own]) {
                Ok(_) => Sent::Elsewhere,
                Err(_) => Sent::No,
            }
        }
        Err(_) => Sent::No,
    }
}

impl Moved {
    /// What a send did, written in.
    pub(crate) fn sent(mut self, sent: Sent, link: &Link) -> Moved {
        match sent {
            Sent::Yes => {}
            Sent::No => self.not_sent = true,
            Sent::Elsewhere => self.refused = Some((link.target().to_string(), link.branch.clone())),
        }
        self
    }
}

/// One repository brought in step with its remote.
pub(crate) fn one(repo: &Repo, folder: &Folder) -> Outcome {
    let dir = &repo.dir;
    let link = match link_of(dir, false) {
        Ok(link) => link,
        Err(outcome) => return outcome,
    };
    match git(dir, &["fetch", "--quiet", "--no-tags", &link.remote]) {
        Ok(_) => {}
        Err(Failed::NotStarted(_)) => return Outcome::NoGit,
        Err(_) => return Outcome::NotReached,
    }
    let link = link.asked(dir);
    if let Some(main) = &link.main {
        if rev(dir, &link.tracking).is_none() {
            let spec = format!("refs/heads/{main}:{}", link.tracking);
            let _ = git(dir, &["fetch", "--quiet", "--no-tags", &link.remote, &spec]);
        }
    }
    let Some(head) = rev(dir, "HEAD") else {
        return Outcome::InStep;
    };
    let Some(theirs) = rev(dir, &link.tracking) else {
        return send(repo, folder, &link, None, &head);
    };
    let range = format!("{head}...{theirs}");
    let counts = git(dir, &["rev-list", "--left-right", "--count", &range]).unwrap_or_default();
    let mut numbers = counts.split_whitespace().map(|n| n.parse::<usize>().unwrap_or(0));
    let (ahead, behind) = (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0));
    match (ahead > 0, behind > 0) {
        (false, false) => Outcome::InStep,
        (false, true) => forward(repo, folder, &head, &theirs),
        (true, false) => send(repo, folder, &link, Some(&theirs), &head),
        (true, true) => merge::together(repo, folder, &link, &head, &theirs),
    }
}

/// Only the remote moved: the folder fast-forwarded to it.
fn forward(repo: &Repo, folder: &Folder, head: &str, theirs: &str) -> Outcome {
    let arrived = pieces(repo, folder, Some(head), theirs);
    if let Err(e) = git(&repo.dir, &["merge", "--ff-only", "--quiet", theirs]) {
        return Outcome::Stopped(why(&e));
    }
    Outcome::Moved(Moved { arrived, came: true, ..Moved::default() })
}

/// Only this machine moved: sent.
fn send(repo: &Repo, folder: &Folder, link: &Link, theirs: Option<&str>, head: &str) -> Outcome {
    let left = pieces(repo, folder, theirs, head).iter().map(|(_, n)| n).sum();
    let sent = push(&repo.dir, link);
    Outcome::Moved(Moved { left, went: true, ..Moved::default() }.sent(sent, link))
}

/// Why git stopped, in the person's words.
pub(crate) fn why(e: &Failed) -> String {
    match e {
        Failed::Refused(said) if said.contains("overwritten") || said.contains("untracked") => {
            "because some files here have changes not committed that the other machine changed too".to_string()
        }
        Failed::Refused(said) => format!("because git said: {}", said.lines().next().unwrap_or("").trim()),
        Failed::TimedOut => "because git took too long".to_string(),
        Failed::NotStarted(_) => "because git is not found on this machine".to_string(),
    }
}

/// Whether a path of the repository is a piece: a `.md` file under a folder the settings name.
pub(crate) fn is_piece(path: &str, folder: &Folder) -> bool {
    let mut segments: Vec<&str> = path.split('/').collect();
    let Some(file) = segments.pop() else { return false };
    let config = &folder.config;
    file.ends_with(".md") && segments.iter().any(|s| config.layer_of(s).is_some() || *s == config.inbox)
}

/// The repository of the memory a piece belongs to, by name.
pub(crate) fn drawer_of(repo: &Repo, folder: &Folder, path: &str) -> String {
    if !repo.outer.is_empty() {
        return repo.name.clone();
    }
    let first = path.split('/').next().unwrap_or("");
    let row = folder.rows.iter().find(|(f, _, _)| f == first);
    row.map_or_else(|| folder.root_name.clone(), |(_, name, _)| name.clone())
}

/// The new pieces between two commits (every piece of `to` when `from` is none), counted by
/// repository of the memory, in the order first met.
pub(crate) fn pieces(repo: &Repo, folder: &Folder, from: Option<&str>, to: &str) -> Vec<(String, usize)> {
    let listed = match from {
        Some(from) => git(&repo.dir, &["diff", "--name-only", "--no-renames", "--diff-filter=A", "-z", from, to]),
        None => git(&repo.dir, &["ls-tree", "-r", "--name-only", "-z", to]),
    };
    let mut counts: Vec<(String, usize)> = Vec::new();
    for path in listed.unwrap_or_default().split('\0').filter(|p| is_piece(p, folder)) {
        let name = drawer_of(repo, folder, path);
        match counts.iter_mut().find(|(n, _)| *n == name) {
            Some((_, count)) => *count += 1,
            None => counts.push((name, 1)),
        }
    }
    counts
}

/// The numbered id a piece's file name carries.
pub(crate) fn numbered(path: &str) -> Option<PieceId> {
    let stem = path.rsplit('/').next()?.strip_suffix(".md")?;
    match PieceId::parse(stem)? {
        id @ PieceId::Numbered { .. } => Some(id),
        _ => None,
    }
}

/// `a` or `an` before a number, as its first letter is said.
fn article(label: &str) -> &'static str {
    match label.chars().next() {
        Some('A' | 'E' | 'F' | 'H' | 'I' | 'L' | 'M' | 'N' | 'O' | 'R' | 'S' | 'X') => "an",
        _ => "a",
    }
}

/// `M-0341 here is now M-0345: the other machine had filed an M-0341.`
pub(crate) fn renumbered_sentence(old: &str, new: &str) -> String {
    format!("{old} here is now {new}: the other machine had filed {} {old}.", article(old))
}

impl Moved {
    fn arrived_words(&self) -> String {
        let n: usize = self.arrived.iter().map(|(_, n)| n).sum();
        if n > 0 {
            let parts: Vec<String> = self.arrived.iter().map(|(name, k)| format!("{k} in {name}")).collect();
            return format!("{} arrived ({})", counted(n, "piece", "pieces"), parts.join(", "));
        }
        match self.came {
            true => "changes arrived, no new piece".to_string(),
            false => "nothing arrived".to_string(),
        }
    }

    fn left_words(&self) -> String {
        let to = if self.not_sent { "to leave" } else { "left" };
        match (self.left, self.went) {
            (0, false) => "nothing left".to_string(),
            (0, true) if self.not_sent => "changes to leave, no new piece".to_string(),
            (0, true) => "changes left, no new piece".to_string(),
            (n, _) => format!("{} {to}", counted(n, "piece", "pieces")),
        }
    }

    /// What was renumbered, then the pieces brought together, each a sentence after a space.
    fn renumbered_words(&self) -> String {
        let renumbered = self.renumbered.iter().map(|(old, new)| format!(" {}", renumbered_sentence(old, new)));
        renumbered.chain(self.joined.iter().map(|j| format!(" {j}"))).collect()
    }
}

impl Outcome {
    /// The one line `sync` says of a repository.
    pub(crate) fn line(&self, name: &str) -> String {
        let said = match self {
            Outcome::NotHere => "not on this machine.".to_string(),
            Outcome::NoHistory => "not under git, so there is nothing to sync.".to_string(),
            Outcome::NoRemote => "no remote, so it stays on this machine.".to_string(),
            Outcome::NoBranch => "its history is on no branch, so it was left as it is.".to_string(),
            Outcome::NoGit => "git is not found on this machine, so nothing was synced.".to_string(),
            Outcome::NotReached => "its remote was not reached, so nothing changed here; it is tried again at the next sync.".to_string(),
            Outcome::InStep => "in step already, nothing new on either side.".to_string(),
            Outcome::Moved(m) => {
                let mut said = format!("{}, {}.{}", m.arrived_words(), m.left_words(), m.renumbered_words());
                if m.not_sent {
                    said.push_str(&format!(" {}", super::NOT_SENT));
                }
                if let Some((main, branch)) = &m.refused {
                    said.push_str(&format!(" {}", refused_sentence(None, main, branch)));
                }
                said
            }
            Outcome::GivenUp(files) => format!(
                "not brought together, because both machines changed {}; both versions are kept, this machine's here and the other's on the remote, and nothing was sent.",
                listed(files)
            ),
            Outcome::Stopped(why) => format!("stopped, {why}; nothing was changed here."),
        };
        format!("- {name}: {said}")
    }

    /// What `plop` says of it, when it is something the person should hear.
    pub(crate) fn for_plop(&self, name: &str) -> Option<String> {
        match self {
            Outcome::Moved(m) if m.came || !m.renumbered.is_empty() || m.refused.is_some() => {
                let mut said = Vec::new();
                if m.came || !m.renumbered.is_empty() {
                    said.push(format!("From another machine, in {name}: {}.{}", m.arrived_words(), m.renumbered_words()));
                }
                if let Some((main, branch)) = &m.refused {
                    said.push(refused_sentence(Some(name), main, branch));
                }
                Some(said.join(" "))
            }
            Outcome::NotReached => Some(format!("The remote of {name} was not reached: what another machine filed may not be here yet.")),
            Outcome::GivenUp(_) | Outcome::Stopped(_) => Some(self.line(name)[2..].replacen(": ", " was ", 1)),
            _ => None,
        }
    }

    /// The sentence to add once when git is missing.
    /// Whether this repository was not brought in step: what a script's exit code says.
    pub(crate) fn failed(&self) -> bool {
        match self {
            Outcome::NoGit | Outcome::NotReached | Outcome::GivenUp(_) | Outcome::Stopped(_) => true,
            Outcome::Moved(m) => m.not_sent,
            _ => false,
        }
    }

    pub(crate) fn no_git(&self) -> Option<&'static str> {
        matches!(self, Outcome::NoGit).then_some("Install git, then ask again.")
    }
}

/// `The remote refused its main branch main, so what left went to the branch claude/x.`, the
/// repository named when the sentence stands alone.
pub(crate) fn refused_sentence(name: Option<&str>, main: &str, branch: &str) -> String {
    let whose = match name {
        Some(name) => format!("The remote of {name}"),
        None => "The remote".to_string(),
    };
    format!("{whose} refused its main branch {main}, so what left went to the branch {branch}.")
}

/// Names in words: `a`, `a and b`, `a, b and c`.
pub(crate) fn listed(names: &[String]) -> String {
    match names.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// The numbers counted per prefix in a counter file's text.
pub(crate) fn counter_map(text: &str) -> BTreeMap<String, u64> {
    let mut map = BTreeMap::new();
    if let Ok(crate::json::Json::Object(members)) = crate::json::parse(text.trim()) {
        for (key, value) in members {
            if let crate::json::Json::Number(n) = value {
                map.insert(key, n.parse().unwrap_or(0));
            }
        }
    }
    map
}

/// A counter file's text, as the store writes it.
pub(crate) fn counter_text(map: &BTreeMap<String, u64>) -> String {
    if map.is_empty() {
        return "{}\n".to_string();
    }
    let lines: Vec<String> = map.iter().map(|(k, v)| format!("  \"{k}\": {v}")).collect();
    format!("{{\n{}\n}}\n", lines.join(",\n"))
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_counter_reads_and_writes_back_as_the_store_writes_it() {
        let text = "{\n  \"M\": 6,\n  \"T\": 5\n}\n";
        assert_eq!(counter_text(&counter_map(text)), text);
        assert_eq!(counter_text(&BTreeMap::new()), "{}\n");
    }

    #[test]
    fn a_renumbering_is_said_with_its_article() {
        assert_eq!(renumbered_sentence("M-0341", "M-0345"), "M-0341 here is now M-0345: the other machine had filed an M-0341.");
        assert_eq!(renumbered_sentence("C-0002", "C-0003"), "C-0002 here is now C-0003: the other machine had filed a C-0002.");
    }

    #[test]
    fn a_refused_main_branch_is_said_with_the_branch_the_pieces_went_to() {
        assert_eq!(
            refused_sentence(None, "main", "claude/x"),
            "The remote refused its main branch main, so what left went to the branch claude/x."
        );
        assert_eq!(
            refused_sentence(Some("home"), "main", "claude/x"),
            "The remote of home refused its main branch main, so what left went to the branch claude/x."
        );
    }
}
