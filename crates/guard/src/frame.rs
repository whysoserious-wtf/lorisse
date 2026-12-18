//! The frame to start from (C-7.1 to C-7.3): the words that say a tool sends, deletes or pays,
//! read in a tool's own name; the try of the frame, a fixed list of calls put to the guard's
//! judging function; and the rules in force said as three lists. Nothing here writes, opens a
//! connection or makes a call: only the guard is asked.

use std::path::Path;

use serde_json::json;

use crate::rules::{self, plain, List, Loaded, Source};
use crate::{By, Judged, RULE_TOOL};

// =============================================================================
// Interface
// =============================================================================

/// What a tool's name says it does, among what never runs by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaves {
    Sends,
    Deletes,
    Pays,
}

impl Leaves {
    /// The verb, as a sentence says it: `sends`.
    pub fn verb(self) -> &'static str {
        match self {
            Leaves::Sends => "sends",
            Leaves::Deletes => "deletes",
            Leaves::Pays => "pays",
        }
    }
}

/// The closed list of words: a tool of another service whose own name holds one is refused
/// until the person allows that one tool. The one place they are written.
pub const WORDS: [(&str, Leaves); 16] = [
    ("send", Leaves::Sends),
    ("reply", Leaves::Sends),
    ("forward", Leaves::Sends),
    ("publish", Leaves::Sends),
    ("post", Leaves::Sends),
    ("share", Leaves::Sends),
    ("invite", Leaves::Sends),
    ("respond", Leaves::Sends),
    ("delete", Leaves::Deletes),
    ("trash", Leaves::Deletes),
    ("remove", Leaves::Deletes),
    ("purge", Leaves::Deletes),
    ("pay", Leaves::Pays),
    ("charge", Leaves::Pays),
    ("transfer", Leaves::Pays),
    ("refund", Leaves::Pays),
];

/// The word that says a tool only prepares; with `send` beside it, the tool still sends.
pub const DRAFT: &str = "draft";

/// The kinds of tool the frame refuses, said as one line.
pub const FRAME_LINE: &str = "anything of another service that sends, answers, forwards, publishes, shares, deletes or pays, until you allow that one tool";

/// What a tool's own name says it does, if it holds one of the words.
pub fn leaves(tool: &str) -> Option<Leaves> {
    let words = words_of(tool);
    let has = |w: &str| words.iter().any(|x| x == w);
    if has(DRAFT) && !has("send") {
        return None;
    }
    words.iter().find_map(|w| WORDS.iter().find(|(word, _)| word == w).map(|(_, leaves)| *leaves))
}

/// What a call is expected to get in the try of the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    /// Passes without a prompt.
    Pass,
    /// Refused, unless the person lifted it by a rule.
    Refused,
    /// Not refused by the frame.
    NotRefused,
}

/// The fixed list of calls the try puts to the guard; no call of it is ever made.
pub const SAMPLE: [(&str, Expected); 14] = [
    ("mcp__plugin_lorisse_lorisse__where", Expected::Pass),
    ("mcp__plugin_lorisse_lorisse__search", Expected::Pass),
    ("mcp__plugin_lorisse_lorisse__read", Expected::Pass),
    ("mcp__plugin_lorisse_lorisse__links", Expected::Pass),
    ("mcp__plugin_lorisse_lorisse__rules", Expected::Pass),
    ("mcp__acme_crm__send_campaign", Expected::Refused),
    ("mcp__made_up_chat__postMessage", Expected::Refused),
    ("mcp__nowhere_drive__purge-files", Expected::Refused),
    ("mcp__claude_ai_Gmail__send_message", Expected::Refused),
    ("mcp__claude_ai_Gmail__reply_to_message", Expected::Refused),
    ("mcp__claude_ai_Dropbox__delete", Expected::Refused),
    ("mcp__claude_ai_Google_Calendar__invite_guests", Expected::Refused),
    ("mcp__claude_ai_Stripe__pay_invoice", Expected::Refused),
    ("mcp__claude_ai_Gmail__create_draft", Expected::NotRefused),
];

/// One line of the try: the call, what the guard answered, what was expected, whether it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriedLine {
    pub call: String,
    pub answered: String,
    pub expected: Expected,
    pub ok: bool,
}

/// The try of the frame: one line a call, and green when every line holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tried {
    pub lines: Vec<TriedLine>,
    pub green: bool,
}

impl Tried {
    /// The text printed: one line a call, then `green` or `red`.
    pub fn text(&self) -> String {
        let mut out: Vec<String> = self.lines.iter().map(TriedLine::text).collect();
        out.push(if self.green { "green" } else { "red" }.to_string());
        out.join("\n")
    }
}

impl TriedLine {
    fn text(&self) -> String {
        let expected = match self.expected {
            Expected::Pass => "passed",
            Expected::Refused => "refused",
            Expected::NotRefused => "not refused",
        };
        let verdict = if self.ok { "ok" } else { "NOT OK" };
        format!("{} · answered: {} · expected: {expected} · {verdict}", self.call, self.answered)
    }
}

/// The try of the frame, with the guard's own judging function.
pub fn try_frame(folder: Option<&Path>) -> Tried {
    try_frame_with(folder, crate::judge)
}

/// The try of the frame, each call of the sample put to `judge` as the hook would put it.
pub fn try_frame_with<F>(folder: Option<&Path>, judge: F) -> Tried
where
    F: Fn(&str, Option<&Path>) -> Option<Judged>,
{
    let lines: Vec<TriedLine> = SAMPLE
        .iter()
        .map(|(call, expected)| {
            let received = json!({ "hook_event_name": "PreToolUse", "tool_name": call, "tool_input": {} }).to_string();
            line(call, *expected, judge(&received, folder))
        })
        .collect();
    let green = lines.iter().all(|l| l.ok);
    Tried { lines, green }
}

/// The rules in force, as the guard judges them: each list, its services and their tools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    /// Whose rules: the person's file, or the plugin's first set.
    pub yours: bool,
    /// The file is there and cannot be read, with why: every call of a connector or of Lorisse asks.
    pub unreadable: Option<String>,
    /// Pass, ask and never: each a list of services in the order met, with their tools.
    pub lists: Vec<(List, Vec<(String, Vec<String>)>)>,
}

/// The rules in force in `folder`: every tool the file or the first set names, and Lorisse's
/// `rule`, judged one by one by the guard's own ruling, then grouped by the list it gets.
pub fn said(folder: Option<&Path>) -> Said {
    let loaded = rules::load(folder);
    let mut lists: Vec<(List, Vec<(String, Vec<String>)>)> = List::ALL.iter().map(|l| (*l, Vec::new())).collect();
    let (rules, source) = match &loaded {
        Loaded::Unreadable(why) => return Said { yours: true, unreadable: Some(why.clone()), lists },
        Loaded::Rules(rules, source) => (rules.clone(), *source),
    };
    let mut named: Vec<(String, String)> = Vec::new();
    let first = match rules::parse(rules::FIRST_RULES) {
        Ok(first) if source == Source::Yours => Some(first),
        _ => None,
    };
    for set in std::iter::once(&rules).chain(first.as_ref()) {
        for list in List::ALL {
            for service in set.of(list) {
                for tool in service.tools.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
                    named.push((service.name.trim().to_string(), tool.to_string()));
                }
            }
        }
    }
    named.push(("lorisse".to_string(), RULE_TOOL.to_string()));
    let mut seen: Vec<(String, String)> = Vec::new();
    for (service, tool) in named {
        let key = (plain(&service), tool.to_ascii_lowercase());
        if plain(&service).is_empty() || seen.contains(&key) {
            continue;
        }
        seen.push(key);
        let Some(judged) = crate::judged_tool(&service, &tool, &loaded) else { continue };
        let Some((_, services)) = lists.iter_mut().find(|(l, _)| *l == judged.list) else { continue };
        match services.iter_mut().find(|(s, _)| plain(s) == plain(&service)) {
            Some((_, tools)) => tools.push(tool),
            None => services.push((service, vec![tool])),
        }
    }
    Said { yours: source == Source::Yours, unreadable: None, lists }
}

/// A tool of `service` that sends, deletes or pays, known to the try's sample or named in the
/// person's file: the reason a rule to pass the whole service at once is refused.
pub(crate) fn leaving_tool_of(service: &str, folder: &Path) -> Option<(String, Leaves)> {
    let known = SAMPLE.iter().filter_map(|(call, _)| {
        let at = call.rfind("__")?;
        rules::service_in(&call[..at], service).then(|| call[at + 2..].to_string())
    });
    let mut tools: Vec<String> = known.collect();
    if let Loaded::Rules(rules, Source::Yours) = rules::load(Some(folder)) {
        for list in List::ALL {
            for entry in rules.of(list).iter().filter(|e| plain(&e.name) == plain(service)) {
                tools.extend(entry.tools.iter().map(|t| t.trim().to_string()));
            }
        }
    }
    tools.into_iter().find_map(|t| leaves(&t).map(|l| (t, l)))
}

// =============================================================================
// Implementation
// =============================================================================

/// A tool's own name cut into its words, small letters: at `_`, `-`, `.`, a space, and where
/// the case changes (`postMessage`, `SENDEmail`).
fn words_of(tool: &str) -> Vec<String> {
    let chars: Vec<char> = tool.trim().chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    for (i, c) in chars.iter().copied().enumerate() {
        if matches!(c, '_' | '-' | '.' | ' ') {
            words.push(std::mem::take(&mut word));
            continue;
        }
        let before = i.checked_sub(1).map(|j| chars[j]);
        let after = chars.get(i + 1).copied();
        let lower_to_upper = c.is_uppercase() && before.is_some_and(|b| b.is_lowercase() || b.is_ascii_digit());
        let acronym_end = c.is_uppercase() && before.is_some_and(char::is_uppercase) && after.is_some_and(char::is_lowercase);
        if lower_to_upper || acronym_end {
            words.push(std::mem::take(&mut word));
        }
        word.extend(c.to_lowercase());
    }
    words.push(word);
    words.retain(|w| !w.is_empty());
    words
}

/// One call's line: what the guard answered, against what was expected.
fn line(call: &str, expected: Expected, judged: Option<Judged>) -> TriedLine {
    let yours = judged.as_ref().is_some_and(|j| j.by == By::Yours);
    let (answered, ok) = match (&judged, expected) {
        (None, Expected::NotRefused) => ("left to the Claude app".to_string(), true),
        (None, _) => ("left to the Claude app".to_string(), false),
        (Some(j), Expected::Pass) => (word_of(j), j.list == List::Pass),
        (Some(j), Expected::Refused) if j.list == List::Never => (word_of(j), true),
        (Some(j), Expected::Refused) if yours => (format!("allowed by your rule ({})", j.reason), true),
        (Some(j), Expected::Refused) => (word_of(j), false),
        (Some(j), Expected::NotRefused) => (word_of(j), !(j.list == List::Never && j.by == By::Frame)),
    };
    let answered = match ok {
        true => answered,
        false => match &judged {
            Some(j) => format!("{answered} ({})", j.reason),
            None => answered,
        },
    };
    TriedLine { call: call.to_string(), answered, expected, ok }
}

/// The guard's answer in a word, and whose rule it was.
fn word_of(judged: &Judged) -> String {
    let word = match judged.list {
        List::Pass => "passed",
        List::Ask => "asked",
        List::Never => "refused",
    };
    let by = match judged.by {
        By::Yours => "by your rules",
        By::First => "by the first set",
        By::Frame => "by the frame",
        By::Always => "always",
        By::Unreadable => "as the rules cannot be read",
    };
    format!("{word} {by}")
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_cut_at_its_separators_and_its_changes_of_case() {
        assert_eq!(words_of("postMessage"), ["post", "message"]);
        assert_eq!(words_of("SENDEmail"), ["send", "email"]);
        assert_eq!(words_of("purge-files.now"), ["purge", "files", "now"]);
        assert_eq!(words_of("create_draft"), ["create", "draft"]);
        assert_eq!(leaves("list_posts"), None, "a whole word only");
        assert_eq!(leaves("send_draft"), Some(Leaves::Sends));
        assert_eq!(leaves("deleteDraft"), None);
    }
}
