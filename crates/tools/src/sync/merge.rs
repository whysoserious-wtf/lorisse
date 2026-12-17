//! Both sides moved. Checked first, nothing written: each file changed on both sides is a
//! counter (the highest value kept), a day's journal page (the lines of both), a piece filed
//! here whose number the other machine gave too (given the next free number here first, in one
//! commit), a memory or a person both only added to (`notes.rs`), or anything else, which gives
//! the merge up. Then one merge commit signed as Lorisse's, sent to the remote's branch synced
//! with (its main one, from a session's own).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use lorisse_store::remote::{git_in, Signed};
use lorisse_store::{key, Layer, Piece, PieceId, Value, IDS_FILE};

use super::notes::brought;
use super::steps::{counter_map, counter_text, git, is_piece, numbered, pieces, push, rev, Link, Moved, Outcome};
use super::{Folder, Repo, SYNC_JOB};
use crate::first_day::is_date;

/// One piece filed here whose number the other machine gave too.
struct Twin {
    /// Its file now, and after, in the repository.
    path: String,
    new_path: String,
    old: PieceId,
    new: PieceId,
    width: usize,
}

impl Twin {
    fn old_label(&self) -> String {
        self.old.padded(self.width)
    }

    fn new_label(&self) -> String {
        self.new.padded(self.width)
    }
}

/// The body line of a sync's commits.
fn body() -> String {
    format!("job: {SYNC_JOB}")
}

/// Every file of a commit's tree.
fn tree(dir: &Path, at: &str) -> Vec<String> {
    let out = git(dir, &["ls-tree", "-r", "--name-only", "-z", at]).unwrap_or_default();
    out.split('\0').filter(|p| !p.is_empty()).map(String::from).collect()
}

/// The files changed between two commits, each with its letter (`A`, `M`, `D`).
fn changes(dir: &Path, from: &str, to: &str) -> BTreeMap<String, char> {
    let out = git(dir, &["diff", "--name-status", "--no-renames", "-z", from, to]).unwrap_or_default();
    let mut parts = out.split('\0').filter(|p| !p.is_empty());
    let mut map = BTreeMap::new();
    while let (Some(status), Some(path)) = (parts.next(), parts.next()) {
        map.insert(path.to_string(), status.chars().next().unwrap_or('M'));
    }
    map
}

/// A file's text at a commit.
fn show(dir: &Path, at: &str, path: &str) -> Option<String> {
    git(dir, &["show", &format!("{at}:{path}")]).ok()
}

/// A file's content id at a commit; `None` when it is not there.
fn blob(dir: &Path, at: &str, path: &str) -> Option<String> {
    git(dir, &["rev-parse", "--verify", "-q", &format!("{at}:{path}")]).ok().map(|b| b.trim().to_string())
}

fn is_counter(path: &str) -> bool {
    path.rsplit('/').next() == Some(IDS_FILE)
}

/// Whether a path is a day's page of the journal.
fn is_day(path: &str, folder: &Folder) -> bool {
    let journal = folder.config.folder_of(Layer::Diary).unwrap_or("journal");
    let stem = path.rsplit('/').next().and_then(|f| f.strip_suffix(".md")).unwrap_or("");
    path.split('/').any(|s| s == journal) && is_date(stem)
}

/// The folder of a piece's files.
fn sidecar(path: &str) -> &str {
    path.strip_suffix(".md").unwrap_or(path)
}

/// The highest number per prefix, over the counters of a tree and the pieces it holds.
fn highest(dir: &Path, folder: &Folder, at: &str, files: &[String], with_pieces: bool) -> BTreeMap<String, u64> {
    let mut high: BTreeMap<String, u64> = BTreeMap::new();
    let mut raise = |prefix: &str, n: u64| {
        let v = high.entry(prefix.to_string()).or_default();
        *v = (*v).max(n);
    };
    for file in files.iter().filter(|f| is_counter(f)) {
        for (prefix, n) in counter_map(&show(dir, at, file).unwrap_or_default()) {
            raise(&prefix, n);
        }
    }
    if with_pieces {
        for file in files.iter().filter(|f| is_piece(f, folder)) {
            if let Some(PieceId::Numbered { prefix, n }) = numbered(file) {
                raise(&prefix, n);
            }
        }
    }
    high
}

/// The paths with changes not committed, or not known to git.
fn dirty(dir: &Path) -> Vec<String> {
    let out = git(dir, &["status", "--porcelain", "-z", "--no-renames", "--untracked-files=all"]).unwrap_or_default();
    out.split('\0').filter(|e| e.len() > 3).map(|e| e[3..].to_string()).collect()
}

/// The two histories brought together, or given up with what both changed.
pub(crate) fn together(repo: &Repo, folder: &Folder, link: &Link, head: &str, theirs: &str) -> Outcome {
    let dir = &repo.dir;
    let base = git(dir, &["merge-base", head, theirs]).map(|b| b.trim().to_string()).unwrap_or_default();
    if base.is_empty() {
        return Outcome::Stopped("because the two histories share no commit".to_string());
    }
    let mine = changes(dir, &base, head);
    let other = changes(dir, &base, theirs);
    let (my_tree, their_tree, base_tree) = (tree(dir, head), tree(dir, theirs), tree(dir, &base));
    let base_count = highest(dir, folder, &base, &base_tree, false);
    let their_count = highest(dir, folder, theirs, &their_tree, false);
    let their_ids: BTreeSet<PieceId> = their_tree.iter().filter(|p| is_piece(p, folder)).filter_map(|p| numbered(p)).collect();
    let given_there = |id: &PieceId| {
        let PieceId::Numbered { prefix, n } = id else { return false };
        let from = base_count.get(prefix).copied().unwrap_or(0);
        their_ids.contains(id) || (*n > from && *n <= their_count.get(prefix).copied().unwrap_or(0))
    };
    let mut twins: Vec<(String, PieceId)> = mine
        .iter()
        .filter(|(p, s)| **s == 'A' && is_piece(p, folder))
        .filter_map(|(p, _)| Some((p.clone(), numbered(p)?)))
        .filter(|(_, id)| given_there(id))
        .collect();
    twins.sort_by(|a, b| a.1.cmp(&b.1));
    let mut next = highest(dir, folder, head, &my_tree, true);
    for (prefix, n) in highest(dir, folder, theirs, &their_tree, true) {
        let v = next.entry(prefix).or_default();
        *v = (*v).max(n);
    }
    let width = folder.config.id_width;
    let plan: Vec<Twin> = twins
        .into_iter()
        .filter_map(|(path, old)| {
            let PieceId::Numbered { prefix, .. } = &old else { return None };
            let n = next.entry(prefix.clone()).or_default();
            *n += 1;
            let new = PieceId::Numbered { prefix: prefix.clone(), n: *n };
            let dir_part = path.rsplit_once('/').map(|(d, _)| format!("{d}/")).unwrap_or_default();
            let new_path = format!("{dir_part}{}.md", new.padded(width));
            Some(Twin { path, new_path, old, new, width })
        })
        .collect();
    let in_plan = |p: &str| plan.iter().any(|t| t.path == p || p.starts_with(&format!("{}/", sidecar(&t.path))));
    let mut settle = Settle::default();
    let mut conflicts = Vec::new();
    for (path, status) in &mine {
        if !other.contains_key(path) || blob(dir, head, path) == blob(dir, theirs, path) {
            continue;
        }
        if is_counter(path) {
            settle.counters.push(path.clone());
        } else if is_day(path, folder) {
            settle.days.push(path.clone());
        } else if *status == 'A' && in_plan(path) {
            continue;
        } else if joins(dir, folder, &base, show(dir, head, path), theirs, path) {
            settle.noted.push(path.clone());
        } else {
            conflicts.push(path.clone());
        }
    }
    let holders: Vec<String> = match plan.is_empty() {
        true => Vec::new(),
        false => my_tree.iter().filter(|p| is_piece(p, folder) && !in_plan(p)).cloned().collect(),
    };
    let mut linking = Vec::new();
    for holder in holders {
        let Some(text) = relinked(dir, &holder, &plan) else { continue };
        // A piece that links to a renumbered one and that the other side changed too is brought
        // together as it will be after the renumbering, or not at all.
        if other.contains_key(&holder) {
            match joins(dir, folder, &base, Some(text), theirs, &holder) {
                true if !settle.noted.contains(&holder) => settle.noted.push(holder.clone()),
                true => {}
                false => conflicts.push(holder.clone()),
            }
        }
        linking.push(holder);
    }
    let holders = linking;
    conflicts.sort();
    conflicts.dedup();
    if !conflicts.is_empty() {
        return Outcome::GivenUp(names(repo, folder, head, theirs, &conflicts));
    }
    let counters = renumber_counters(dir, &my_tree, &plan, head);
    let mut touched: BTreeSet<String> = other.keys().cloned().collect();
    touched.extend(plan.iter().flat_map(|t| [t.path.clone(), t.new_path.clone()]));
    touched.extend(holders.iter().cloned());
    touched.extend(counters.keys().cloned());
    let sidecars: Vec<String> = plan.iter().map(|t| format!("{}/", sidecar(&t.path))).collect();
    let blocked = dirty(dir).into_iter().any(|d| touched.contains(&d) || sidecars.iter().any(|s| d.starts_with(s.as_str())));
    if blocked {
        return Outcome::Stopped("because some files here have changes not committed that this sync would change".to_string());
    }
    let arrived = pieces(repo, folder, Some(&base), theirs);
    let left = pieces(repo, folder, Some(&base), head).iter().map(|(_, n)| n).sum();
    let renumbered: Vec<(String, String)> = plan.iter().map(|t| (t.old_label(), t.new_label())).collect();
    if !plan.is_empty() {
        if let Err(why) = renumber(repo, &plan, &holders, &counters) {
            return Outcome::Stopped(why);
        }
    }
    let labels: Vec<String> = settle.noted.iter().map(|p| label(repo, head, p)).collect();
    let both_noted = match merge(dir, folder, link, head, theirs, &base, &settle) {
        Ok(both) => both,
        Err(why) => {
            back(dir, head);
            return Outcome::Stopped(why);
        }
    };
    let joined = settle
        .noted
        .iter()
        .zip(labels)
        .map(|(path, label)| match both_noted.contains(path) {
            true => format!("{label}: the notes of both machines kept."),
            false => format!("{label}: the changes of both machines kept."),
        })
        .collect();
    let sent = push(dir, link);
    Outcome::Moved(Moved { arrived, came: true, left, went: true, renumbered, joined, ..Moved::default() }.sent(sent, link))
}

/// The files changed on both sides that the merge writes itself.
#[derive(Default)]
struct Settle {
    counters: Vec<String>,
    days: Vec<String>,
    /// The pieces of C-4.10.
    noted: Vec<String>,
}

/// Whether a piece is a memory or a person: the kinds `note` writes under.
fn carries_notes(path: &str, folder: &Folder) -> bool {
    let mut segments: Vec<&str> = path.split('/').collect();
    segments.pop();
    segments.iter().any(|s| matches!(folder.config.layer_of(s), Some(Layer::Memory | Layer::Person)))
}

/// Whether a piece changed on both sides is brought together without a guess (C-4.10), with
/// `mine` as this machine's text.
fn joins(dir: &Path, folder: &Folder, base: &str, mine: Option<String>, theirs: &str, path: &str) -> bool {
    if !carries_notes(path, folder) {
        return false;
    }
    let (Some(b), Some(m), Some(t)) = (show(dir, base, path), mine, show(dir, theirs, path)) else { return false };
    brought(&b, &m, &t).is_some_and(|j| Piece::parse(Path::new(path), &j.text).is_ok())
}

/// How the answer names a piece brought together: its number, or `people/sam-example`.
fn label(repo: &Repo, head: &str, path: &str) -> String {
    if repo.hidden {
        return "a piece".to_string();
    }
    let text = show(&repo.dir, head, path).unwrap_or_default();
    let id = Piece::parse(Path::new(path), &text).ok().and_then(|p| p.id().map(|i| i.to_string()));
    id.unwrap_or_else(|| named(path))
}

/// A piece of this machine that links to a piece given a new number, as it will be written.
fn relinked(dir: &Path, path: &str, plan: &[Twin]) -> Option<String> {
    let text = fs::read_to_string(dir.join(path)).ok()?;
    if !plan.iter().any(|t| text.contains(&t.old.to_string()) || text.contains(&t.old_label())) {
        return None;
    }
    let mut piece = Piece::parse(Path::new(path), &text).ok()?;
    relink(&mut piece, plan).then(|| piece.render())
}

/// The piece's links, and the memory it is retired behind, turned to the new numbers; whether
/// anything changed.
fn relink(piece: &mut Piece, plan: &[Twin]) -> bool {
    let new_of = |text: &str| {
        let id = lorisse_store::Ref::new(text).id()?;
        plan.iter().find(|t| t.old == id).map(Twin::new_label)
    };
    let links = piece.links();
    let mut changed = false;
    let turned: Vec<Value> = links
        .iter()
        .map(|l| match new_of(l.as_str()) {
            Some(new) => {
                changed = true;
                Value::from(new)
            }
            None => Value::from(l.as_str()),
        })
        .collect();
    if changed {
        piece.set(key::LINKS, Value::Sequence(turned));
    }
    let behind = piece.get(key::RETIRED_BY).and_then(Value::as_str).and_then(new_of);
    if let Some(new) = behind {
        piece.set(key::RETIRED_BY, Value::from(new));
        changed = true;
    }
    changed
}

/// The counters of this machine raised to the new numbers, each with its new values.
fn renumber_counters(dir: &Path, files: &[String], plan: &[Twin], head: &str) -> BTreeMap<String, BTreeMap<String, u64>> {
    let mut out: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for twin in plan {
        let PieceId::Numbered { prefix, n } = &twin.new else { continue };
        let holding: Vec<&String> = files
            .iter()
            .filter(|f| is_counter(f) && counter_map(&show(dir, head, f).unwrap_or_default()).contains_key(prefix))
            .collect();
        let chosen: Vec<String> = match holding.is_empty() {
            true => vec![IDS_FILE.to_string()],
            false => holding.into_iter().cloned().collect(),
        };
        for file in chosen {
            let map = out.entry(file.clone()).or_insert_with(|| counter_map(&fs::read_to_string(dir.join(&file)).unwrap_or_default()));
            let v = map.entry(prefix.clone()).or_default();
            *v = (*v).max(*n);
        }
    }
    out
}

/// The pieces given their new numbers, with their files, the links to them and the counters,
/// in one commit by Lorisse; on a failure every file is put back.
fn renumber(repo: &Repo, plan: &[Twin], holders: &[String], counters: &BTreeMap<String, BTreeMap<String, u64>>) -> Result<(), String> {
    let dir = &repo.dir;
    let mut writes: Vec<(String, Option<String>)> = Vec::new();
    let mut moves: Vec<(String, String)> = Vec::new();
    let broken = |p: &str, e: String| format!("because {p} could not be read ({e})");
    for twin in plan {
        let text = fs::read_to_string(dir.join(&twin.path)).map_err(|e| broken(&twin.path, e.to_string()))?;
        let mut piece = Piece::parse(Path::new(&twin.path), &text).map_err(|e| broken(&twin.path, e.to_string()))?;
        piece.set(key::ID, Value::from(twin.new_label()));
        relink(&mut piece, plan);
        let (old_side, new_side) = (sidecar(&twin.path), sidecar(&twin.new_path));
        let (old_outer, new_outer) = (format!("{}{old_side}/", repo.outer), format!("{}{new_side}/", repo.outer));
        if let Some(Value::Sequence(items)) = piece.get(key::FILES).cloned() {
            let moved: Vec<Value> = items
                .into_iter()
                .map(|mut item| {
                    if let Value::Mapping(map) = &mut item {
                        let path = map.get(key::FILE_PATH).and_then(Value::as_str).map(String::from);
                        if let Some(rest) = path.as_deref().and_then(|p| p.strip_prefix(&old_outer)) {
                            map.insert(Value::from(key::FILE_PATH), Value::from(format!("{new_outer}{rest}")));
                        }
                    }
                    item
                })
                .collect();
            piece.set(key::FILES, Value::Sequence(moved));
        }
        writes.push((twin.new_path.clone(), Some(piece.render())));
        writes.push((twin.path.clone(), None));
        for file in files_under(&dir.join(old_side)) {
            moves.push((format!("{old_side}/{file}"), format!("{new_side}/{file}")));
        }
    }
    for holder in holders {
        let text = fs::read_to_string(dir.join(holder)).map_err(|e| broken(holder, e.to_string()))?;
        let mut piece = Piece::parse(Path::new(holder), &text).map_err(|e| broken(holder, e.to_string()))?;
        relink(&mut piece, plan);
        writes.push((holder.clone(), Some(piece.render())));
    }
    for (file, map) in counters {
        writes.push((file.clone(), Some(counter_text(map))));
    }
    let mut paths: Vec<String> = writes.iter().map(|(p, _)| p.clone()).collect();
    paths.extend(moves.iter().flat_map(|(a, b)| [a.clone(), b.clone()]));
    let saved: Vec<(String, Option<Vec<u8>>)> = paths.iter().map(|p| (p.clone(), fs::read(dir.join(p)).ok())).collect();
    let olds: Vec<String> = plan.iter().map(Twin::old_label).collect();
    let news: Vec<String> = plan.iter().map(Twin::new_label).collect();
    let subject = format!("sync({}): numbered anew, the other machine had filed {}", news.join(", "), olds.join(", "));
    let done = write_all(dir, &writes, &moves).and_then(|()| {
        let mut add = vec!["add", "-A", "--"];
        add.extend(paths.iter().map(String::as_str));
        git(dir, &add).map_err(|e| format!("{e:?}"))?;
        let body = body();
        let mut commit = vec!["commit", "--quiet", "-m", subject.as_str(), "-m", body.as_str(), "--"];
        commit.extend(paths.iter().map(String::as_str));
        git_in(dir, &commit, Signed::Lorisse).map(|_| ()).map_err(|e| format!("{e:?}"))
    });
    if done.is_err() {
        let mut reset = vec!["reset", "-q", "--"];
        reset.extend(paths.iter().map(String::as_str));
        let _ = git(dir, &reset);
        for (path, bytes) in &saved {
            let full = dir.join(path);
            let _ = match bytes {
                Some(bytes) => fs::write(&full, bytes),
                None if full.is_file() => fs::remove_file(&full),
                None => Ok(()),
            };
        }
        for twin in plan {
            let _ = fs::remove_dir(dir.join(sidecar(&twin.new_path)));
        }
        return Err("because the pieces numbered the same on both machines could not be given new numbers here".to_string());
    }
    for twin in plan {
        let _ = fs::remove_dir(dir.join(sidecar(&twin.path)));
    }
    Ok(())
}

/// The files moved and written, a text written or a file removed.
fn write_all(dir: &Path, writes: &[(String, Option<String>)], moves: &[(String, String)]) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    for (from, to) in moves {
        let to = dir.join(to);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(io)?;
        }
        fs::rename(dir.join(from), &to).map_err(io)?;
    }
    for (path, text) in writes {
        let full = dir.join(path);
        match text {
            Some(text) => {
                if let Some(parent) = full.parent() {
                    fs::create_dir_all(parent).map_err(io)?;
                }
                fs::write(&full, text).map_err(io)?;
            }
            None => fs::remove_file(&full).map_err(io)?,
        }
    }
    Ok(())
}

/// Every file under a folder, relative to it, forward slashes.
fn files_under(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![(dir.to_path_buf(), String::new())];
    while let Some((d, rel)) = stack.pop() {
        let Ok(entries) = fs::read_dir(&d) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let child = if rel.is_empty() { name } else { format!("{rel}/{name}") };
            match entry.file_type() {
                Ok(t) if t.is_dir() => stack.push((entry.path(), child)),
                Ok(_) => out.push(child),
                Err(_) => {}
            }
        }
    }
    out
}

/// The merge of the remote's branch, the counters, the days' pages and the pieces of C-4.10
/// settled, one commit by Lorisse; the pieces both machines added notes to. An error leaves the
/// merge for `back` to take away.
fn merge(dir: &Path, folder: &Folder, link: &Link, head: &str, theirs: &str, base: &str, files: &Settle) -> Result<BTreeSet<String>, String> {
    let lorisse = |args: &[&str]| git_in(dir, args, Signed::Lorisse);
    let _ = lorisse(&["merge", "--no-ff", "--no-commit", "--quiet", theirs]);
    if rev(dir, "MERGE_HEAD").is_none() {
        return Err("because git could not start the merge".to_string());
    }
    let unmerged = git(dir, &["diff", "--name-only", "--diff-filter=U", "-z"]).unwrap_or_default();
    let mut settle: BTreeSet<String> = unmerged.split('\0').filter(|p| !p.is_empty()).map(String::from).collect();
    settle.extend(files.counters.iter().cloned());
    settle.extend(files.days.iter().cloned());
    settle.extend(files.noted.iter().cloned());
    let mut both_noted = BTreeSet::new();
    for path in &settle {
        let (ours, other) = (show(dir, "HEAD", path), show(dir, theirs, path));
        let text = if is_counter(path) {
            let mut map = counter_map(&ours.unwrap_or_default());
            for (prefix, n) in counter_map(&other.unwrap_or_default()) {
                let v = map.entry(prefix).or_default();
                *v = (*v).max(n);
            }
            counter_text(&map)
        } else if is_day(path, folder) {
            match (ours, other) {
                (Some(ours), Some(other)) => joined_day(&other, &ours),
                (Some(one), None) | (None, Some(one)) => one,
                (None, None) => continue,
            }
        } else if files.noted.contains(path) {
            let joined = match (show(dir, base, path), ours, other) {
                (Some(b), Some(m), Some(t)) => brought(&b, &m, &t),
                _ => None,
            };
            let Some(joined) = joined.filter(|j| Piece::parse(Path::new(path), &j.text).is_ok()) else {
                return Err(format!("because {path} could not be brought together"));
            };
            if joined.both_noted {
                both_noted.insert(path.clone());
            }
            joined.text
        } else {
            return Err(format!("because git could not bring {path} together"));
        };
        fs::write(dir.join(path), text).map_err(|e| format!("because {path} could not be written ({e})"))?;
        git(dir, &["add", "--", path]).map_err(|_| format!("because git could not keep {path}"))?;
    }
    let left = git(dir, &["diff", "--name-only", "--diff-filter=U"]).unwrap_or_default();
    if !left.trim().is_empty() {
        return Err("because git could not bring every file together".to_string());
    }
    let subject = format!("sync: in step with {}/{}, from {}", link.remote, link.target(), short(head));
    let body = body();
    lorisse(&["commit", "--quiet", "-m", &subject, "-m", &body]).map_err(|_| "because the merge could not be committed".to_string())?;
    Ok(both_noted)
}

fn short(id: &str) -> String {
    id.chars().take(7).collect()
}

/// The merge taken away and the branch put back where it was, files of the person's kept.
fn back(dir: &Path, head: &str) {
    if rev(dir, "MERGE_HEAD").is_some() {
        let _ = git(dir, &["merge", "--abort"]);
    }
    if rev(dir, "HEAD").as_deref() != Some(head) {
        let _ = git(dir, &["reset", "--quiet", "--keep", head]);
    }
}

/// A day's page written on both machines: the other's lines, then this machine's not already
/// there, no line twice; the later `updated:` kept.
pub(crate) fn joined_day(theirs: &str, mine: &str) -> String {
    let nl = if theirs.contains("\r\n") { "\r\n" } else { "\n" };
    let (their_head, their_body) = split_head(theirs);
    let (my_head, my_body) = split_head(mine);
    let have: BTreeSet<&str> = their_body.lines().collect();
    let mut added: BTreeSet<&str> = BTreeSet::new();
    let mut body = their_body.to_string();
    for line in my_body.lines() {
        if line.trim().is_empty() || have.contains(line) || !added.insert(line) {
            continue;
        }
        if !body.is_empty() && !body.ends_with('\n') {
            body.push_str(nl);
        }
        body.push_str(line);
        body.push_str(nl);
    }
    format!("{}{body}", later_updated(their_head, my_head))
}

/// A page's header, its fences included, and its text.
pub(crate) fn split_head(text: &str) -> (&str, &str) {
    if !text.starts_with("---") {
        return ("", text);
    }
    let mut at = 0;
    for (i, line) in text.split_inclusive('\n').enumerate() {
        at += line.len();
        if i > 0 && line.trim_end() == "---" {
            return (&text[..at], &text[at..]);
        }
    }
    ("", text)
}

/// The other's header, with this machine's `updated:` when it is the later.
fn later_updated(theirs: &str, mine: &str) -> String {
    let date = |h: &str| h.lines().find_map(|l| l.strip_prefix("updated:")).map(|v| v.trim().to_string());
    match (date(theirs), date(mine)) {
        (Some(t), Some(m)) if m > t => theirs.replacen(&format!("updated: {t}"), &format!("updated: {m}"), 1),
        _ => theirs.to_string(),
    }
}

/// Each file changed on both sides, as the person knows it: a piece by its number and title.
fn names(repo: &Repo, folder: &Folder, head: &str, theirs: &str, paths: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for path in paths {
        let said = match is_piece(path, folder) {
            true if repo.hidden => "a piece".to_string(),
            true => {
                let text = show(&repo.dir, head, path).or_else(|| show(&repo.dir, theirs, path)).unwrap_or_default();
                match Piece::parse(Path::new(path), &text) {
                    Ok(piece) => {
                        let id = piece.id().map(|i| i.to_string()).unwrap_or_else(|| named(path));
                        format!("{id} \"{}\"", piece.title())
                    }
                    Err(_) => format!("{}{path}", repo.outer),
                }
            }
            false => format!("{}{path}", repo.outer),
        };
        if !out.contains(&said) {
            out.push(said);
        }
    }
    out
}

/// A named piece's name: `people/sam-example`.
fn named(path: &str) -> String {
    let segments: Vec<&str> = path.trim_end_matches(".md").split('/').collect();
    segments[segments.len().saturating_sub(2)..].join("/")
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_written_on_both_machines_keeps_the_lines_of_both_the_other_s_first() {
        let theirs = "---\ndate: 2026-11-30\nkind: diary\nupdated: 2026-11-30\n---\n- 08:00 a\n- 09:00 b\n";
        let mine = "---\ndate: 2026-11-30\nkind: diary\nupdated: 2026-11-30\n---\n- 08:00 a\n- 10:00 c\n- 10:00 c\n";
        let joined = joined_day(theirs, mine);
        assert_eq!(joined, "---\ndate: 2026-11-30\nkind: diary\nupdated: 2026-11-30\n---\n- 08:00 a\n- 09:00 b\n- 10:00 c\n");
    }

    #[test]
    fn a_header_s_later_update_is_kept() {
        assert_eq!(later_updated("updated: 2026-11-01\n", "updated: 2026-11-02\n"), "updated: 2026-11-02\n");
        assert_eq!(later_updated("updated: 2026-11-03\n", "updated: 2026-11-02\n"), "updated: 2026-11-03\n");
        assert_eq!(named("people/sam-example.md"), "people/sam-example");
    }
}
