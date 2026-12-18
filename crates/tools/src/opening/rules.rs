//! The person's rules, as the conversation meets them: what `plop` says is ruled already, and
//! `rule`, which writes the person's answer in their `rules.yaml` through the guard's writer,
//! then commits it through the store, as the other writing tools do.

use std::path::Path;

use lorisse_guard::{List, Ruling, ServiceRuled, RULES_FILE};

use crate::shared::{Answer, Memory};

/// A list longer than this is said by its count.
const NAMED_AT_MOST: usize = 4;

/// What `plop` says of the person's rules: the services ruled besides Lorisse's own.
pub(crate) fn ruled(root: &Path) -> String {
    match lorisse_guard::ruled(Some(root)) {
        Ruling::Unreadable(why) => format!(
            "The person's rules ({RULES_FILE}) cannot be read ({why}): every call of a connector or of Lorisse asks until it is mended."
        ),
        Ruling::Services(services) if !services.is_empty() => {
            let mut lines = vec![format!("Ruled already in the person's rules ({RULES_FILE}), besides Lorisse's own tools:")];
            lines.extend(services.iter().map(service_line));
            lines.join("\n")
        }
        _ => format!("No service besides Lorisse's own is ruled yet in the person's rules ({RULES_FILE})."),
    }
}

/// The line `plop` adds after what the rules rule: the tool that says them in full.
pub const RULES_TOOL_LINE: &str = "To say what runs by itself, what asks the person first and what never happens, call rules.";

/// `rules`: the rules in force, three short lists, as the guard judges them (C-7.3).
pub(crate) fn said(folder: Option<&Path>) -> Answer {
    let said = lorisse_guard::said(folder);
    let mut lines = vec!["Say these three lists to the person in their language, in plain words.".to_string()];
    if let Some(why) = &said.unreadable {
        lines.push(format!("Your rules file ({RULES_FILE}) cannot be read ({why}): until it is mended, every call of a connector or of Lorisse asks you first."));
        lines.push("Runs by itself:\n- nothing".to_string());
        lines.push("Asks you first:\n- every tool of a connector or of Lorisse".to_string());
        lines.push(format!("Never happens:\n- nothing, until {RULES_FILE} is mended"));
        return Answer::ok(lines.join("\n\n"));
    }
    lines.push(match said.yours {
        true => format!("As your rules file ({RULES_FILE}, in your memory folder) and the plugin's first set say:"),
        false => format!("You have no rules file ({RULES_FILE}) yet: the plugin's first set holds."),
    });
    let of = |list: List| said.lists.iter().find(|(l, _)| *l == list).map(|(_, s)| s.clone()).unwrap_or_default();
    let block = |title: &str, services: Vec<(String, Vec<String>)>, extra: Vec<String>| {
        let mut block = vec![format!("{title}:")];
        block.extend(services.iter().map(|(service, tools)| format!("- {service}: {}", tools.join(", "))));
        block.extend(extra);
        if block.len() == 1 {
            block.push("- nothing".to_string());
        }
        block.join("\n")
    };
    lines.push(block("Runs by itself", of(List::Pass), Vec::new()));
    let file = format!("- a change of your rules file ({RULES_FILE}) by one of the Claude app's file tools");
    lines.push(block("Asks you first", of(List::Ask), vec![file]));
    lines.push(block("Never happens", of(List::Never), vec![format!("- {}", lorisse_guard::FRAME_LINE)]));
    lines.push("A refusal is lifted one tool at a time: ask Lorisse to allow that one tool, and she writes the rule on your yes. Anything none of these lists names is left to the Claude app, as without Lorisse.".to_string());
    Answer::ok(lines.join("\n\n"))
}

/// `- gmail: 7 tools pass; ask reply, forward`.
fn service_line(service: &ServiceRuled) -> String {
    let parts: Vec<String> = service
        .lists
        .iter()
        .map(|(list, tools)| match tools.len() > NAMED_AT_MOST {
            true => format!("{} tools {}", tools.len(), list.name()),
            false => format!("{} {}", list.name(), tools.join(", ")),
        })
        .collect();
    format!("- {}: {}", service.service, parts.join("; "))
}

/// `rule`: the person's answer written in their rules, one commit; what the file now says.
pub(crate) fn rule(memory: &mut Memory, root: &Path, service: &str, tools: &[String], list: &str) -> Answer {
    let word = List::named(list).map(List::name).unwrap_or("");
    let subject = format!("rule({}): {word} {}", service.trim(), tools.join(", "));
    let mut commit: Option<String> = None;
    let store = &mut memory.store;
    let written = lorisse_guard::write_rule_with(root, service, tools, list, |text| {
        match store.write_setting(RULES_FILE, text, &subject) {
            Ok(id) => {
                commit = id;
                Ok(())
            }
            Err(e) => Err(format!("Nothing was written: {}.", e.to_string().trim_end_matches('.'))),
        }
    });
    let done = match written {
        Ok(done) => done,
        Err(said) => return Answer::error(said),
    };
    if !done.changed {
        return Answer::ok(format!(
            "Your rules ({RULES_FILE}) already say for {}: {}; nothing was written.",
            done.service, done.said
        ));
    }
    let made = match done.made {
        true => ", the file made from the plugin's first set,",
        false => "",
    };
    let kept = match &commit {
        Some(id) => format!(", in one commit of {} ({}) that undo takes back", memory.root_name, id.chars().take(7).collect::<String>()),
        None => String::new(),
    };
    Answer::ok(format!("Your rules ({RULES_FILE}){made} now say for {}: {}{kept}.", done.service, done.said))
}
