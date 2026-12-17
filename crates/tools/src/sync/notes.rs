//! A piece both machines changed, brought together when neither touched what the other did
//! (C-4.10): the common text as it was, then the notes of both, each once, by date, this
//! machine's first on the same date; the header key by key, a key changed on one side taking
//! that side's value, the same change on both one, `updated:` the later. Anything else is
//! C-4.4, and `None`.

use crate::first_day::is_date;

use super::merge::split_head;

/// What two sides of a piece make together.
pub(crate) struct Joined {
    pub(crate) text: String,
    /// Both machines added notes, not only one.
    pub(crate) both_noted: bool,
}

/// The piece brought together from the common text and both sides; `None` when it cannot be
/// without a guess.
pub(crate) fn brought(base: &str, mine: &str, theirs: &str) -> Option<Joined> {
    let nl = if base.contains("\r\n") { "\r\n" } else { "\n" };
    let ((b_head, b_body), (m_head, m_body), (t_head, t_body)) = (split_head(base), split_head(mine), split_head(theirs));
    let head = joined_head(b_head, m_head, t_head)?;
    if m_body == t_body {
        return Some(Joined { text: format!("{head}{m_body}"), both_noted: false });
    }
    let (mine_notes, their_notes) = (added(b_body, m_body)?, added(b_body, t_body)?);
    let both_noted = !mine_notes.is_empty() && !their_notes.is_empty();
    let mut notes: Vec<&str> = Vec::new();
    for line in mine_notes.iter().chain(their_notes.iter()) {
        if !notes.contains(line) {
            notes.push(line);
        }
    }
    // A stable sort: on the same date this machine's notes stay first, each side in its order.
    notes.sort_by(|a, b| a[2..12].cmp(&b[2..12]));
    let mut body = b_body.to_string();
    if !body.is_empty() && !body.ends_with('\n') {
        body.push_str(nl);
    }
    for line in notes {
        body.push_str(line);
        body.push_str(nl);
    }
    Some(Joined { text: format!("{head}{body}"), both_noted })
}

/// A note line as `note` writes it: `- YYYY-MM-DD: text`.
fn is_note(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("- ") else { return false };
    rest.len() > 12 && rest.is_char_boundary(10) && is_date(&rest[..10]) && rest[10..].starts_with(": ") && !rest[12..].trim().is_empty()
}

/// The note lines one side added at the end of the common text; `None` when it changed
/// anything else.
fn added<'a>(base: &str, side: &'a str) -> Option<Vec<&'a str>> {
    let rest = side.strip_prefix(base)?;
    if rest.is_empty() {
        return Some(Vec::new());
    }
    let rest = match base.is_empty() || base.ends_with('\n') {
        true => rest,
        false => rest.strip_prefix("\r\n").or_else(|| rest.strip_prefix('\n'))?,
    };
    let lines: Vec<&str> = rest.lines().collect();
    lines.iter().all(|l| is_note(l)).then_some(lines)
}

/// A header's entries in order: each key with its lines, a list's or a long value's included.
fn entries(head: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = head.split_inclusive('\n').collect();
    let inner = match lines.len() {
        0 | 1 => &[][..],
        n => &lines[1..n - 1],
    };
    let mut out: Vec<(String, String)> = Vec::new();
    for line in inner {
        let starts = !line.starts_with([' ', '\t', '-', '#']) && line.contains(':');
        match (starts, out.last_mut()) {
            (false, Some((_, text))) => text.push_str(line),
            _ => {
                let key = if starts { line.split(':').next().unwrap_or("").trim().to_string() } else { String::new() };
                out.push((key, line.to_string()));
            }
        }
    }
    out
}

/// The header taken key by key from the three; `None` when a key changed differently on both.
fn joined_head(base: &str, mine: &str, theirs: &str) -> Option<String> {
    if mine == theirs {
        return Some(mine.to_string());
    }
    let (b, m, t) = (entries(base), entries(mine), entries(theirs));
    let find = |list: &[(String, String)], key: &str| list.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone());
    let mut keys: Vec<String> = m.iter().map(|(k, _)| k.clone()).collect();
    keys.extend(t.iter().map(|(k, _)| k.clone()).filter(|k| !m.iter().any(|(mk, _)| mk == k)));
    let fences = |h: &str| {
        let lines: Vec<&str> = h.split_inclusive('\n').collect();
        (lines.first().copied().unwrap_or("---\n").to_string(), lines.last().copied().unwrap_or("---\n").to_string())
    };
    let (open, close) = fences(if mine.is_empty() { theirs } else { mine });
    let mut out = open;
    for key in keys {
        let (bv, mv, tv) = (find(&b, &key), find(&m, &key), find(&t, &key));
        let kept = if mv == tv || tv == bv {
            mv
        } else if mv == bv {
            tv
        } else if key == "updated" {
            mv.max(tv)
        } else {
            return None;
        };
        if let Some(text) = kept {
            out.push_str(&text);
        }
    }
    out.push_str(&close);
    Some(out)
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "---\nid: M-0002\ntitle: Boiler\nupdated: 2020-03-12\nlinks: [M-0001]\n---\nServiced.\n";

    #[test]
    fn notes_of_both_sides_are_kept_once_in_date_order_this_machine_s_first_on_a_date() {
        let mine = format!("{BASE}- 2026-12-16: here\n- 2026-12-14: same\n").replace("2020-03-12", "2026-12-16");
        let theirs = format!("{BASE}- 2026-12-15: there\n- 2026-12-16: there too\n- 2026-12-14: same\n");
        let joined = brought(BASE, &mine, &theirs).unwrap();
        let want = "---\nid: M-0002\ntitle: Boiler\nupdated: 2026-12-16\nlinks: [M-0001]\n---\nServiced.\n- 2026-12-14: same\n- 2026-12-15: there\n- 2026-12-16: here\n- 2026-12-16: there too\n";
        assert_eq!(joined.text, want);
        assert!(joined.both_noted);
    }

    #[test]
    fn a_title_changed_on_one_side_and_a_note_on_the_other_are_both_kept() {
        let mine = BASE.replace("title: Boiler", "title: The boiler");
        let theirs = format!("{BASE}- 2026-12-16: there\n");
        let joined = brought(BASE, &mine, &theirs).unwrap();
        assert_eq!(joined.text, format!("{}- 2026-12-16: there\n", BASE.replace("title: Boiler", "title: The boiler")));
        assert!(!joined.both_noted);
    }

    #[test]
    fn a_guess_is_never_made() {
        let noted = format!("{BASE}- 2026-12-16: a note\n");
        let titled = |t: &str| format!("{}- 2026-12-16: x\n", BASE.replace("title: Boiler", t));
        assert!(brought(BASE, &titled("title: A"), &titled("title: B")).is_none(), "the title changed differently");
        assert!(brought(BASE, &noted.replace("Serviced.", "Fixed."), &format!("{BASE}- 2026-12-16: b\n")).is_none(), "the text changed");
        assert!(brought(BASE, &format!("{BASE}not a note\n"), &noted).is_none(), "a line that is no note");
        let edited = noted.replace("a note", "a note changed");
        assert!(brought(&noted, &format!("{edited}- 2026-12-17: b\n"), &format!("{noted}- 2026-12-17: c\n")).is_none(), "a note changed");
    }

    #[test]
    fn a_text_with_no_last_line_end_takes_one_before_the_notes() {
        let base = "---\nid: M-0001\n---\nText.";
        let joined = brought(base, &format!("{base}\n- 2026-12-16: a\n"), &format!("{base}\n- 2026-12-16: b\n")).unwrap();
        assert_eq!(joined.text, "---\nid: M-0001\n---\nText.\n- 2026-12-16: a\n- 2026-12-16: b\n");
    }
}
