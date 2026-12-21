//! `tidy`: what in the memory waits for a tidy-up, said in a few lines, and `plop`'s one line
//! of it. It only reads: the folder opened for reading, no file written, no program started.
//! What is found, and by which rule, is the store's (`lorisse_store::tidy`); here the call is
//! read and the answer said, a piece's text never given and a bank number never printed.

use lorisse_store::tidy::{self, Found, Kind, Tidy};
use lorisse_store::PieceId;

use crate::json::Json;
use crate::shared::{as_number, root, Answer, Memory, DATA_LINE};

/// The findings an answer gives when the call names no limit.
pub const SHOWN: usize = 5;

/// The most findings a call can ask for.
pub const MOST_SHOWN: usize = 20;

/// What `tidy` says of a memory with nothing to tidy.
pub const NOTHING: &str = "Nothing in the memory waits for a tidy-up.";

/// What one call asks: how many, which numbers to leave out, one kind alone.
struct Asked {
    limit: usize,
    skip: Vec<PieceId>,
    kind: Option<Kind>,
}

/// `tidy`, with the call's arguments.
pub fn call(args: Option<&Json>) -> Answer {
    let root = match root() {
        Ok(root) => root,
        Err(answer) => return answer,
    };
    let asked = match read_args(args) {
        Ok(asked) => asked,
        Err(said) => return Answer::error(said),
    };
    let memory = match Memory::open(&root) {
        Ok(memory) => memory,
        Err(said) => return Answer::error(said),
    };
    match tidy::find(&memory.store, tidy::today()) {
        Ok(found) => Answer::ok(memory.tidy_said(&found, &asked)),
        Err(e) => Answer::error(format!("The memory folder cannot be read: {e}.")),
    }
}

/// What `tidy` expects, said when an argument is of the wrong kind.
pub fn expected() -> String {
    let words: Vec<&str> = Kind::ALL.iter().map(|k| k.word()).collect();
    format!(
        "tidy takes, each if wanted, \"limit\": a number from 1 to {MOST_SHOWN}; \"skip\": a list of numbers such as M-0002 to leave out; \"kind\": one of {}.",
        words.join(", ")
    )
}

fn read_args(args: Option<&Json>) -> Result<Asked, String> {
    let get = |key: &str| args.and_then(|a| a.get(key)).filter(|v| **v != Json::Null);
    let limit = match get("limit") {
        None => SHOWN,
        Some(Json::Number(n)) => n.parse::<usize>().map_err(|_| expected())?,
        Some(Json::Str(n)) => n.trim().parse::<usize>().map_err(|_| expected())?,
        Some(_) => return Err(expected()),
    };
    if !(1..=MOST_SHOWN).contains(&limit) {
        return Err(expected());
    }
    let texts: Vec<&str> = match get("skip") {
        None => Vec::new(),
        Some(Json::Str(one)) => vec![one.as_str()],
        Some(Json::Array(items)) => items.iter().map(|i| i.as_str().ok_or_else(expected)).collect::<Result<_, _>>()?,
        Some(_) => return Err(expected()),
    };
    let skip = texts.iter().filter_map(|t| PieceId::parse(&as_number(t.trim()))).collect();
    let kind = match get("kind") {
        None => None,
        Some(Json::Str(word)) => Some(Kind::named(word).ok_or_else(|| unknown(word))?),
        Some(_) => return Err(expected()),
    };
    Ok(Asked { limit, skip, kind })
}

/// The sentence for a kind of finding `tidy` does not know: the kinds it knows.
fn unknown(word: &str) -> String {
    let known: Vec<String> = Kind::ALL.iter().map(|k| format!("{} ({})", k.word(), k.said())).collect();
    format!("tidy knows no kind \"{}\"; it knows {}.", word.trim(), known.join(", "))
}

impl Memory {
    /// The answer: the findings asked for, one line each, then every kind's count in all.
    fn tidy_said(&self, found: &Tidy, asked: &Asked) -> String {
        if found.is_empty() {
            return NOTHING.to_string();
        }
        let wanted = |f: &&Found| asked.kind.is_none_or(|k| f.kind == k) && !asked.skip.contains(&f.id);
        let listed: Vec<&Found> = found.found.iter().filter(wanted).collect();
        let mut lines = vec![DATA_LINE.to_string()];
        lines.extend(listed.iter().take(asked.limit).map(|f| self.finding_line(f)));
        if listed.len() > asked.limit {
            lines.push(format!("{} found here in all; the first {} are shown.", listed.len(), asked.limit));
        }
        if listed.is_empty() {
            lines.push(match asked.kind {
                Some(kind) => format!("Nothing found of the kind {} ({}), but what was left out.", kind.word(), kind.said()),
                None => "Nothing found but what was left out.".to_string(),
            });
        }
        lines.push("In all, whatever is shown:".to_string());
        for kind in Kind::ALL {
            lines.push(format!("- {} ({}): {}", kind.said(), kind.word(), found.count(kind)));
        }
        lines.join("\n")
    }

    /// One finding: the number, the repository, the title, what was found and its fact.
    fn finding_line(&self, found: &Found) -> String {
        let repo = found.repo.as_deref().unwrap_or(&self.root_name);
        let title = found.title.as_deref().unwrap_or("a capture of the inbox");
        let what = match found.fact.is_empty() {
            true => found.kind.said().to_string(),
            false => format!("{}: {}", found.kind.said(), found.fact),
        };
        format!("- {} [{repo}] · {title} · {what}", found.id)
    }

    /// `plop`'s line: how many wait, of the four first kinds, and since which day the oldest
    /// waits; `None` when none does, or when the folder cannot be walked.
    pub(crate) fn tidy_line(&self) -> Option<String> {
        let (n, since) = tidy::find(&self.store, tidy::today()).ok()?.debt();
        match (n, since) {
            (0, _) => None,
            (n, Some(day)) => Some(format!("to tidy: {n}, the oldest waiting since {day}")),
            (n, None) => Some(format!("to tidy: {n}")),
        }
    }
}
