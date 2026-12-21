//! Tidy — what in the memory waits for a tidy-up, found by rule, the same at every call for the
//! same folder and the same day. Nothing is written and no program is started.
//!
//! Every threshold is a named constant below, in this one place. Flow: the store and a day →
//! `find` → the folder walked as the check walks it, the inbox's captures read for their day →
//! `Tidy`, the findings in the order of `Kind::ALL`.

use std::collections::BTreeMap;
use std::fs;
use std::ops::Range;

use chrono::{Local, NaiveDate};

use crate::config::status;
use crate::error::StoreError;
use crate::frontmatter::key;
use crate::ids::{self, PieceId};
use crate::index::{self, Entry};
use crate::kept::CONVERSATION;
use crate::layer::Layer;
use crate::links;
use crate::piece::{Piece, parse_date};
use crate::store::{Access, Store};

// =============================================================================
// Interface
// =============================================================================

/// The days a piece of a kind that waits may stay untouched before it is found.
pub const WAITING_DAYS: i64 = 30;

/// The note lines a piece may hold before it is found grown.
pub const MOST_NOTES: usize = 8;

/// The characters a title may hold before it is found a cut sentence.
pub const LONGEST_TITLE: usize = 80;

/// The memory kinds that wait for something. The folder's `kinds` is a plain list that says
/// none of them waits, so none is taken rather than guessed.
pub const WAITING_KINDS: [&str; 0] = [];

/// The shortest and longest account part of a bank number, after its four first characters
/// (the IBAN standard's bounds).
pub const BANK_PART: (usize, usize) = (11, 30);

/// The fewest digits that account part holds, so a run of capitals is not taken for one.
pub const BANK_DIGITS: usize = 10;

/// What a bank number is said as wherever a title holding one is shown.
pub const BANK_HIDDEN: &str = "[a bank number, not shown]";

/// One kind of finding, in the order they are said.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A piece, retired or not, whose title or text holds the shape of a bank number.
    Bank,
    /// A piece not retired carrying a date now passed, with no note since.
    Passed,
    /// A piece not retired of a kind that waits, not touched for [`WAITING_DAYS`].
    Waiting,
    /// A capture never sorted, still in the inbox.
    Unsorted,
    /// Two pieces not retired with the same title, case, accents and spaces aside.
    Twice,
    /// A piece with more than [`MOST_NOTES`] note lines.
    Grown,
    /// A title over [`LONGEST_TITLE`] characters.
    Long,
    /// A memory with no tag.
    Untagged,
    /// A link to a piece that does not exist.
    Dangling,
}

impl Kind {
    /// Every kind, in the order they are said.
    pub const ALL: [Kind; 9] = [
        Kind::Bank,
        Kind::Passed,
        Kind::Waiting,
        Kind::Unsorted,
        Kind::Twice,
        Kind::Grown,
        Kind::Long,
        Kind::Untagged,
        Kind::Dangling,
    ];

    /// The word a call names it by.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Bank => "bank",
            Kind::Passed => "date",
            Kind::Waiting => "waiting",
            Kind::Unsorted => "inbox",
            Kind::Twice => "twice",
            Kind::Grown => "grown",
            Kind::Long => "long",
            Kind::Untagged => "untagged",
            Kind::Dangling => "link",
        }
    }

    /// The kind in plain words.
    pub fn said(self) -> &'static str {
        match self {
            Kind::Bank => "a bank number",
            Kind::Passed => "a date that passed",
            Kind::Waiting => "open and not touched",
            Kind::Unsorted => "never sorted",
            Kind::Twice => "the same title twice",
            Kind::Grown => "grown",
            Kind::Long => "a title that is a cut sentence",
            Kind::Untagged => "no tag",
            Kind::Dangling => "a link to nothing",
        }
    }

    /// The kind a call's word names, capitals ignored.
    pub fn named(word: &str) -> Option<Kind> {
        let word = word.trim().to_lowercase();
        Kind::ALL.into_iter().find(|k| k.word() == word)
    }

    /// Whether it is a debt (the four first kinds), not a comfort.
    pub fn is_debt(self) -> bool {
        matches!(self, Kind::Bank | Kind::Passed | Kind::Waiting | Kind::Unsorted)
    }
}

/// One finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// What was found.
    pub kind: Kind,
    /// The piece.
    pub id: PieceId,
    /// The name of the repository row holding it; `None` at the root.
    pub repo: Option<String>,
    /// Its title, a bank number in it hidden; `None` for a capture of the inbox.
    pub title: Option<String>,
    /// Its fact in plain words: the date, the days, the count; empty when the kind says it all.
    pub fact: String,
    /// The day it waits since, when one is known.
    pub since: Option<NaiveDate>,
}

/// Every finding of one walk, in the order of [`Kind::ALL`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tidy {
    /// The findings.
    pub found: Vec<Found>,
}

impl Tidy {
    /// Whether nothing was found.
    pub fn is_empty(&self) -> bool {
        self.found.is_empty()
    }

    /// How many findings of `kind`.
    pub fn count(&self, kind: Kind) -> usize {
        self.found.iter().filter(|f| f.kind == kind).count()
    }

    /// How many findings of the four first kinds, and the oldest day one of them waits since.
    pub fn debt(&self) -> (usize, Option<NaiveDate>) {
        let debts = self.found.iter().filter(|f| f.kind.is_debt());
        let n = debts.clone().count();
        (n, debts.filter_map(|f| f.since).min())
    }
}

/// Today, on this machine's clock: the day the tool reasons from.
pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

/// What waits for a tidy-up on `today`, the kinds that wait being [`WAITING_KINDS`].
///
/// # Errors
/// [`StoreError::Io`] when the folder cannot be walked.
pub fn find(store: &Store, today: NaiveDate) -> Result<Tidy, StoreError> {
    find_with(store, today, &WAITING_KINDS)
}

/// What waits for a tidy-up on `today`, the kinds named in `waiting` taken as kinds that wait.
///
/// # Errors
/// As [`find`].
pub fn find_with(store: &Store, today: NaiveDate, waiting: &[&str]) -> Result<Tidy, StoreError> {
    walk(store, today, waiting)
}

/// The spans of `text` that have the shape of a bank number (IBAN), bytes.
pub fn bank_spans(text: &str) -> Vec<Range<usize>> {
    spans_of(text)
}

/// `text` with every bank number in it said as [`BANK_HIDDEN`].
pub fn hidden(text: &str) -> String {
    let mut out = text.to_string();
    for span in bank_spans(text).into_iter().rev() {
        out.replace_range(span, BANK_HIDDEN);
    }
    out
}

// =============================================================================
// Implementation
// =============================================================================

/// A capture of the inbox, as the finding needs it.
struct Capture {
    id: PieceId,
    day: Option<NaiveDate>,
    bank: bool,
}

/// A piece the walk weighs: its entry and its file.
type Weighed<'a> = (&'a Entry, &'a Piece);

fn walk(store: &Store, today: NaiveDate, waiting: &[&str]) -> Result<Tidy, StoreError> {
    let scan = index::scan(&store.root, &store.config, store.access, store.held.as_ref())?;
    let inbox = format!("{}/", store.config.inbox);
    let shown = |e: &Entry| {
        let layer = matches!(e.layer, Layer::Memory | Layer::Person | Layer::Tag | Layer::Diary);
        layer && !e.path_text().starts_with(&inbox)
    };
    let pieces: Vec<Weighed> = scan.pieces.iter().filter(|(e, _, _)| shown(e)).map(|(e, p, _)| (e, p)).collect();
    let live: Vec<Weighed> = pieces.iter().copied().filter(|(e, _)| is_live(e)).collect();
    let captures = captures(store);
    let mut found = bank(&pieces, &captures);
    found.extend(passed(&live, today));
    found.extend(untouched(&live, today, waiting));
    found.extend(unsorted(&captures));
    found.extend(twice(&live));
    found.extend(grown(&live));
    found.extend(long(&live));
    found.extend(untagged(&live));
    let entries: BTreeMap<&PieceId, &Entry> = live.iter().map(|(e, _)| (&e.id, *e)).collect();
    for (from, link) in links::dangling_links(&scan.index, &store.config.archive) {
        let Some(entry) = entries.get(&from).filter(|e| e.layer != Layer::Diary) else { continue };
        found.push(of(Kind::Dangling, entry, link.to_string(), None));
    }
    Ok(Tidy { found })
}

/// Not retired, not archived.
fn is_live(entry: &Entry) -> bool {
    entry.status.as_deref() != Some(status::RETIRED) && !entry.archived
}

/// A memory or a person: what is filed, as opposed to a tag or a day's page.
fn is_filed(entry: &Entry) -> bool {
    matches!(entry.layer, Layer::Memory | Layer::Person)
}

fn of(kind: Kind, entry: &Entry, fact: String, since: Option<NaiveDate>) -> Found {
    Found {
        kind,
        id: entry.id.clone(),
        repo: entry.repo.clone(),
        title: Some(hidden(&entry.title)),
        fact,
        since,
    }
}

/// The last day a piece was touched by its header: updated, else captured.
fn touched(entry: &Entry) -> Option<NaiveDate> {
    entry.updated.or(entry.captured.map(|c| c.date_naive()))
}

fn bank(pieces: &[Weighed], captures: &[Capture]) -> Vec<Found> {
    let mut out = Vec::new();
    for (entry, piece) in pieces {
        let fact = match (bank_spans(&entry.title).is_empty(), bank_spans(piece.body()).is_empty()) {
            (false, _) => "in its title, not shown",
            (true, false) => "in its text, not shown",
            (true, true) => continue,
        };
        out.push(of(Kind::Bank, entry, fact.into(), touched(entry)));
    }
    for capture in captures.iter().filter(|c| c.bank) {
        out.push(Found {
            kind: Kind::Bank,
            id: capture.id.clone(),
            repo: None,
            title: None,
            fact: "in a capture of the inbox, not shown".into(),
            since: capture.day,
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn passed(live: &[Weighed], today: NaiveDate) -> Vec<Found> {
    let mut out = Vec::new();
    for (entry, piece) in live.iter().filter(|(e, p)| is_filed(e) && p.kind() != Some(CONVERSATION)) {
        let due = piece.get(key::DUE).and_then(|v| v.as_str()).and_then(parse_date);
        let Some(last) = due.into_iter().chain(dates_in(&entry.title)).max() else { continue };
        let noted = note_days(piece.body()).into_iter().any(|d| d >= last);
        if last < today && !noted {
            out.push(of(Kind::Passed, entry, format!("{last}, no note since"), Some(last)));
        }
    }
    out.sort_by(|a, b| (a.since, &a.id).cmp(&(b.since, &b.id)));
    out
}

fn untouched(live: &[Weighed], today: NaiveDate, waiting: &[&str]) -> Vec<Found> {
    let mut out = Vec::new();
    let waits = |p: &Piece| p.kind().is_some_and(|k| waiting.contains(&k));
    for (entry, piece) in live.iter().filter(|(e, p)| e.layer == Layer::Memory && waits(p)) {
        let notes = note_days(piece.body()).into_iter().max();
        let Some(last) = touched(entry).into_iter().chain(notes).max() else { continue };
        let days = (today - last).num_days();
        if days >= WAITING_DAYS {
            out.push(of(Kind::Waiting, entry, format!("{days} days, since {last}"), Some(last)));
        }
    }
    out.sort_by(|a, b| (a.since, &a.id).cmp(&(b.since, &b.id)));
    out
}

fn unsorted(captures: &[Capture]) -> Vec<Found> {
    let mut out: Vec<Found> = captures
        .iter()
        .map(|c| Found {
            kind: Kind::Unsorted,
            id: c.id.clone(),
            repo: None,
            title: None,
            fact: match c.day {
                Some(day) => format!("captured {day}"),
                None => "captured on a day not known".into(),
            },
            since: c.day,
        })
        .collect();
    // The oldest first; a day not known last.
    out.sort_by(|a, b| (a.since.is_none(), a.since, &a.id).cmp(&(b.since.is_none(), b.since, &b.id)));
    out
}

fn twice(live: &[Weighed]) -> Vec<Found> {
    let mut groups: BTreeMap<(Layer, String), Vec<&Entry>> = BTreeMap::new();
    for (entry, _) in live.iter().filter(|(e, _)| is_filed(e)) {
        let key = folded(&entry.title);
        if !key.is_empty() {
            groups.entry((entry.layer, key)).or_default().push(entry);
        }
    }
    let mut out = Vec::new();
    for mut same in groups.into_values().filter(|g| g.len() > 1) {
        same.sort_by(|a, b| a.id.cmp(&b.id));
        let others: Vec<String> = same[1..].iter().map(|e| e.id.to_string()).collect();
        out.push(of(Kind::Twice, same[0], format!("also {}", others.join(", ")), None));
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn grown(live: &[Weighed]) -> Vec<Found> {
    let mut out = Vec::new();
    for (entry, piece) in live.iter().filter(|(e, _)| is_filed(e)) {
        let n = note_days(piece.body()).len();
        if n > MOST_NOTES {
            out.push((n, of(Kind::Grown, entry, format!("{n} notes"), None)));
        }
    }
    out.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.id.cmp(&b.1.id)));
    out.into_iter().map(|(_, f)| f).collect()
}

fn long(live: &[Weighed]) -> Vec<Found> {
    let mut out = Vec::new();
    for (entry, _) in live.iter().filter(|(e, _)| is_filed(e)) {
        let n = entry.title.chars().count();
        if n > LONGEST_TITLE {
            out.push(of(Kind::Long, entry, format!("{n} characters"), None));
        }
    }
    out
}

fn untagged(live: &[Weighed]) -> Vec<Found> {
    let bare = |(e, p): &&Weighed| e.layer == Layer::Memory && e.tags.is_empty() && p.kind() != Some(CONVERSATION);
    live.iter().filter(bare).map(|(e, _)| of(Kind::Untagged, e, String::new(), None)).collect()
}

/// The captures still raw in the inbox a reader of this store may count: seen by a held
/// opening, and none numbered for a confidential repository closed to it.
fn captures(store: &Store) -> Vec<Capture> {
    let config = &store.config;
    let Ok(dir) = fs::read_dir(store.root.join(&config.inbox)) else { return Vec::new() };
    let mut names: Vec<String> = dir
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with('.') && n.ends_with(".md"))
        .collect();
    names.sort();
    let closed = |id: &PieceId| {
        let prefix = id.prefix();
        let rows = config.repos.iter().filter(|r| r.confidential);
        store.access == Access::Free && rows.clone().any(|r| r.prefix.as_deref() == prefix && prefix.is_some())
    };
    let mut out = Vec::new();
    for name in names {
        let rel = format!("{}/{name}", config.inbox);
        if store.held.as_ref().is_some_and(|h| !h.sees_path(config, &rel)) {
            continue;
        }
        let Ok(text) = fs::read_to_string(store.root.join(&rel)) else { continue };
        let Ok(piece) = Piece::parse(std::path::Path::new(&rel), &text) else { continue };
        if piece.status().is_some_and(|s| s != status::RAW) {
            continue;
        }
        let Some(id) = piece.id().or_else(|| ids::from_path(&rel, &config.archive)) else { continue };
        if closed(&id) {
            continue;
        }
        let day = piece.captured().map(|c| c.date_naive()).or(piece.updated());
        let bank = !bank_spans(piece.title()).is_empty() || !bank_spans(piece.body()).is_empty();
        out.push(Capture { id, day, bank });
    }
    out
}

/// The days of a text's note lines, `- YYYY-MM-DD…`, in their order.
fn note_days(body: &str) -> Vec<NaiveDate> {
    let dated = |line: &str| line.trim_start().strip_prefix("- ").and_then(|r| r.get(..10)).and_then(parse_date);
    body.lines().filter_map(dated).collect()
}

/// The whole dates of a text: `YYYY-MM-DD` and `DD/MM/YYYY`, each standing alone.
fn dates_in(text: &str) -> Vec<NaiveDate> {
    let b = text.as_bytes();
    let digit = |i: usize| b.get(i).is_some_and(u8::is_ascii_digit);
    let run = |from: usize| (from..b.len()).take_while(|i| digit(*i)).count();
    let num = |from: usize, len: usize| text[from..from + len].parse::<u32>().ok();
    let slash = |at: usize| b.get(at) == Some(&b'/');
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if !digit(i) || (i > 0 && digit(i - 1)) {
            i += 1;
            continue;
        }
        let d = run(i);
        let iso = text.get(i..i + 10).filter(|_| d == 4 && !digit(i + 10)).and_then(parse_date);
        let m = if slash(i + d) { run(i + d + 1) } else { 0 };
        let y_at = i + d + m + 2;
        let y = if m > 0 && slash(i + d + 1 + m) { run(y_at) } else { 0 };
        let shaped = (1..=2).contains(&d) && (1..=2).contains(&m) && y == 4;
        let day_first = shaped
            .then(|| NaiveDate::from_ymd_opt(num(y_at, 4)? as i32, num(i + d + 1, m)?, num(i, d)?))
            .flatten();
        out.extend(iso.or(day_first));
        i += d;
    }
    out
}

/// A title with case, accents and spaces aside.
fn folded(title: &str) -> String {
    let plain = |c: char| -> String {
        let one = match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            'œ' => return "oe".into(),
            'æ' => return "ae".into(),
            c => c,
        };
        one.to_string()
    };
    title.to_lowercase().chars().filter(|c| !c.is_whitespace()).map(plain).collect()
}

/// Two capitals, two digits, then the account part: one run, or groups of one to four after
/// one space each; [`BANK_PART`] long, with at least [`BANK_DIGITS`] digits.
fn spans_of(text: &str) -> Vec<Range<usize>> {
    let b = text.as_bytes();
    let part_char = |c: u8| c.is_ascii_uppercase() || c.is_ascii_digit();
    let run = |from: usize| (from..b.len()).take_while(|i| part_char(b[*i])).count();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= b.len() {
        let after_word = i > 0 && b[i - 1].is_ascii_alphanumeric();
        let head = b[i].is_ascii_uppercase() && b[i + 1].is_ascii_uppercase() && b[i + 2].is_ascii_digit() && b[i + 3].is_ascii_digit();
        if after_word || !head {
            i += 1;
            continue;
        }
        let compact = run(i + 4);
        let mut end = i + 4 + compact;
        let mut part = text[i + 4..end].to_string();
        while compact == 0 && b.get(end) == Some(&b' ') {
            let len = run(end + 1);
            let stops = b.get(end + 1 + len).is_none_or(|c| !c.is_ascii_alphanumeric());
            if !(1..=4).contains(&len) || !stops {
                break;
            }
            part.push_str(&text[end + 1..end + 1 + len]);
            end += 1 + len;
        }
        let digits = part.bytes().filter(u8::is_ascii_digit).count();
        if (BANK_PART.0..=BANK_PART.1).contains(&part.len()) && digits >= BANK_DIGITS {
            out.push(i..end);
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bank_number_is_found_by_its_shape_compact_or_in_groups_and_hidden() {
        let spaced = "pay to FR00 1357 9135 7913 5791 3579 135 today";
        assert_eq!(bank_spans(spaced).len(), 1);
        assert_eq!(hidden(spaced), format!("pay to {BANK_HIDDEN} today"));
        assert_eq!(bank_spans("FR0013579135791357913579135").len(), 1);
        for not in ["FR76 rue", "AB12 CDEF GHIJ KLMN", "XFR0013579135791357913579135", "M-0001", "FR00 1357"] {
            assert!(bank_spans(not).is_empty(), "{not}");
        }
    }

    #[test]
    fn a_whole_date_stands_alone_in_iso_or_day_first() {
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        assert_eq!(dates_in("Dentist 2026-12-03"), [day(2026, 12, 3)]);
        assert_eq!(dates_in("le 3/12/2026, puis le 15/01/2027"), [day(2026, 12, 3), day(2027, 1, 15)]);
        assert!(dates_in("12026-12-03 and 2026-13-01 and 3/12/26").is_empty());
    }

    #[test]
    fn a_title_is_folded_without_case_accents_or_spaces() {
        assert_eq!(folded("Le  Congélateur"), folded("le congelateur"));
        assert_eq!(folded("Œuvre"), "oeuvre");
    }

    /// A folder of its own holding the memories given, `(stem, kind, title, updated, body)`.
    fn folder(name: &str, pieces: &[(&str, &str, &str, &str, &str)]) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("lorisse-store-tidy-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("memories")).unwrap();
        for (stem, kind, title, updated, body) in pieces {
            let text = format!("---\nid: {stem}\ntitle: {title}\nkind: {kind}\ntags: [x]\nupdated: {updated}\nstatus: sorted\n---\n{body}");
            fs::write(root.join(format!("memories/{stem}.md")), text).unwrap();
        }
        root
    }

    #[test]
    fn a_piece_of_a_kind_that_waits_is_found_at_thirty_one_days_untouched_and_not_at_twenty_nine() {
        let root = folder(
            "waiting",
            &[
                ("M-0001", "need", "A new freezer", "2026-11-20", "x\n"),
                ("M-0002", "need", "A new kettle", "2026-11-22", "x\n"),
                ("M-0003", "fact", "The old oven", "2026-01-01", "x\n"),
            ],
        );
        let store = Store::open_read(&root, Access::Free).unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        let found = find_with(&store, day, &["need"]).unwrap();
        let waiting: Vec<&Found> = found.found.iter().filter(|f| f.kind == Kind::Waiting).collect();
        assert_eq!(waiting.len(), 1, "{found:?}");
        assert_eq!((waiting[0].id.to_string().as_str(), waiting[0].fact.as_str()), ("M-0001", "31 days, since 2026-11-20"));
        assert_eq!(find(&store, day).unwrap().count(Kind::Waiting), 0, "no kind waits unless the folder says so");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_date_passed_is_found_until_a_note_follows_it_and_never_before_its_day() {
        let root = folder(
            "passed",
            &[
                ("M-0001", "fact", "Dentist 2026-12-03", "2026-11-01", "x\n"),
                ("M-0002", "fact", "Plumber 2026-12-03", "2026-11-01", "x\n- 2026-12-04: he came\n"),
                ("M-0003", "fact", "Party 2026-12-30", "2026-11-01", "x\n"),
            ],
        );
        let store = Store::open_read(&root, Access::Free).unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        let found = find(&store, day).unwrap();
        let passed: Vec<String> = found.found.iter().filter(|f| f.kind == Kind::Passed).map(|f| format!("{} {}", f.id, f.fact)).collect();
        assert_eq!(passed, ["M-0001 2026-12-03, no note since"]);
        assert_eq!(found.debt(), (1, NaiveDate::from_ymd_opt(2026, 12, 3)));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_note_line_is_a_dated_line() {
        let body = "Text.\n- 2026-12-01: called\n- Done 2026-12-02: x\n  - 2026-12-03: indented\n- 08:40 a time\n";
        assert_eq!(note_days(body).len(), 2);
    }
}
