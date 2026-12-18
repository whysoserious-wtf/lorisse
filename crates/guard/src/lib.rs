//! Lorisse's guard: before a tool call runs, pass, ask or never, by the person's rules.
//! Given the text a Claude `PreToolUse` hook receives and the memory folder, it gives the text
//! the hook prints, or nothing when the call is left to the Claude app.
//! Its answer writes nothing, opens no connection and starts no program; `rule` alone writes,
//! one rule in the person's file, on their yes, and says what the file rules (`rule.rs`).
//! The frame (`frame.rs`): what sends, deletes or pays is refused until the person allows it.

mod call;
mod frame;
mod rule;
mod rules;

use std::path::Path;

use serde_json::json;

pub use call::FILE_TOOLS;
pub use frame::{leaves, said, try_frame, try_frame_with, Expected, Leaves, Said, Tried, TriedLine, FRAME_LINE, SAMPLE, WORDS};
pub use rule::{ruled, write_rule, write_rule_with, RuleWritten, Ruling, ServiceRuled};
pub use rules::{List, FIRST_RULES, RULES_FILE};

use rules::{Loaded, Ruled, Source};

/// The tool of Lorisse's that writes a rule: a call of it always asks.
pub const RULE_TOOL: &str = "rule";

/// Whose word decided a call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// The person's own `rules.yaml`.
    Yours,
    /// The plugin's first set, for Lorisse's own tools.
    First,
    /// The frame: a tool of another service whose name says it sends, deletes or pays.
    Frame,
    /// What always asks: `rule`, a change of the rules file.
    Always,
    /// A rules file that cannot be read.
    Unreadable,
}

/// The guard's judgement of one call: its list, the reason said, whose word it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    pub list: List,
    pub reason: String,
    pub by: By,
}

/// The hook's answer to one call: the text to print, or `None` to leave the call to the app.
pub fn answer(received: &str, folder: Option<&Path>) -> Option<String> {
    judge(received, folder).map(|j| printed(decision(j.list), &j.reason))
}

/// The guard's judging function: one call, as the hook receives it, judged; `None` leaves it to
/// the app, and so does a guard that fails.
pub fn judge(received: &str, folder: Option<&Path>) -> Option<Judged> {
    std::panic::catch_unwind(|| decide(received, folder)).ok().flatten()
}

/// The call read, the rules read, the decision.
fn decide(received: &str, folder: Option<&Path>) -> Option<Judged> {
    let call = call::read(received)?;
    if call.is_file_tool() {
        let folder = folder?;
        let target = call.target()?;
        return match call::same_file(&target, &folder.join(RULES_FILE)) {
            true => Some(Judged {
                list: List::Ask,
                reason: format!("This call changes Lorisse's rules file, {RULES_FILE}: a change of the rules always asks."),
                by: By::Always,
            }),
            false => None,
        };
    }
    let (server, tool) = call.split()?;
    judged_tool(server, tool, &rules::load(folder))
}

/// One tool of one server judged under the rules read: `rule`, then the rules, then the frame.
pub(crate) fn judged_tool(server: &str, tool: &str, loaded: &Loaded) -> Option<Judged> {
    let own = rules::service_in(server, "lorisse");
    if own && tool.trim().eq_ignore_ascii_case(RULE_TOOL) {
        return Some(Judged {
            list: List::Ask,
            reason: format!("You are about to change your own rules ({RULES_FILE}): the rule shown here decides what runs without asking you from now on, so writing it always asks, whatever your rules say."),
            by: By::Always,
        });
    }
    let (rules, source) = match loaded {
        Loaded::Unreadable(why) => return Some(Judged {
            list: List::Ask,
            reason: format!("Lorisse's rules file, {RULES_FILE}, cannot be read ({why}): every call of a connector or of Lorisse asks until it is mended."),
            by: By::Unreadable,
        }),
        Loaded::Rules(rules, source) => (rules, *source),
    };
    if let Some((ruled, whose)) = rules::ruling(rules, source, server, tool) {
        let by = match whose {
            Source::Yours => By::Yours,
            Source::First => By::First,
        };
        return Some(Judged { list: ruled.list, reason: reason(&ruled, whose), by });
    }
    let leaves = leaves(tool).filter(|_| !own)?;
    let service = server.strip_prefix("mcp__").unwrap_or(server);
    let verb = leaves.verb();
    Some(Judged {
        list: List::Never,
        reason: format!(
            "Refused by the plugin's first set: the tool {} of {service} {verb}, and nothing of another service {verb} by itself until you allow it; to allow this one tool, ask Lorisse for a rule.",
            tool.trim()
        ),
        by: By::Frame,
    })
}

/// The app's word for a list.
fn decision(list: List) -> &'static str {
    match list {
        List::Pass => "allow",
        List::Ask => "ask",
        List::Never => "deny",
    }
}

/// The reason, naming the rule: its list, its service, its tool, and whose rules.
fn reason(ruled: &Ruled, source: Source) -> String {
    let whose = match source {
        Source::Yours => format!("your rules ({RULES_FILE})"),
        Source::First => "the plugin's first set of rules".to_string(),
    };
    let rule = format!(
        "the tool {} of {} is under {}",
        ruled.tool,
        ruled.service,
        ruled.list.name()
    );
    match ruled.list {
        List::Pass => format!("Passed by {whose}: {rule}."),
        List::Ask => format!("Asked by {whose}: {rule}."),
        List::Never => format!("Refused by {whose}: {rule}."),
    }
}

/// The JSON a `PreToolUse` hook prints on its standard output.
fn printed(decision: &str, reason: &str) -> String {
    json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": decision,
            "permissionDecisionReason": reason,
        }
    })
    .to_string()
}
