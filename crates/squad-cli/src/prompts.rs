//! Message builders, the 13-section check, and names for saved files.
use crate::prompts_consts::{FORMAT_REPAIR, LEADER_INTRO, POSTPROMPT, PREPROMPT};

/// The 13 required PRD sections: number, name shown to the repair model, and a
/// lowercase phrase that identifies its heading.
pub const SECTIONS: [(&str, &str); 13] = [
    ("Vision and concept", "vision"),
    ("Decisions made", "decision"),
    ("Scope", "scope"),
    ("Users and key scenarios", "user"),
    ("Functional requirements", "functional"),
    ("Non-functional requirements", "non-functional"),
    ("Technical design", "technical"),
    ("Phases and milestones", "phase"),
    ("Definition of done", "definition of done"),
    ("Testing plan", "test"),
    ("Release and operations", "release"),
    ("Risks", "risk"),
    ("Ready-to-code checklist", "checklist"),
];

pub fn system_message() -> String {
    PREPROMPT.trim_end().to_owned()
}

/// `USER IDEA:` + the idea exactly as typed + the postprompt.
pub fn member_user_message(idea: &str) -> String {
    format!("USER IDEA:\n{idea}\n\n{}", POSTPROMPT.trim_end())
}

pub fn plan_label(index: usize) -> String {
    // Plan A.. Plan L; at most 12 members.
    format!("Plan {}", (b'A' + index.min(25) as u8) as char)
}

/// The leader's user message over the finished PRDs, already in presentation order.
pub fn leader_user_message(idea: &str, plans: &[&str]) -> String {
    let intro = LEADER_INTRO
        .replace("{N}", &plans.len().to_string())
        .replace("{last}", &plan_label(plans.len().saturating_sub(1))[5..]);
    let mut text = format!("USER IDEA:\n{idea}\n\n{intro}");
    for (index, plan) in plans.iter().enumerate() {
        if index > 0 {
            text.push_str("\n\n");
        }
        text.push_str(&format!(
            "=== {} ===\n{}",
            plan_label(index),
            plan.trim_end()
        ));
    }
    text
}

pub fn section_list() -> String {
    SECTIONS
        .iter()
        .enumerate()
        .map(|(i, (name, _))| format!("{}. {name}", i + 1))
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn format_repair_message(prd: &str) -> String {
    format!(
        "{}\n\n{}",
        FORMAT_REPAIR.replace("{list}", &section_list()),
        prd.trim_end()
    )
}

/// A heading line is `N.`, `N)` or `N:` after any markdown markers.
fn heading_text(line: &str) -> String {
    let stripped = line
        .trim_start()
        .trim_start_matches(['#', '*', '_', '>', ' ', '\t'])
        .trim_start();
    stripped
        .strip_prefix("Section ")
        .or_else(|| stripped.strip_prefix("section "))
        .unwrap_or(stripped)
        .to_owned()
}

/// Numbers (1-based) of the required sections no heading line announces.
pub fn missing_sections(prd: &str) -> Vec<usize> {
    let lines: Vec<String> = prd.lines().map(heading_text).collect();
    SECTIONS
        .iter()
        .enumerate()
        .filter(|(i, (_, key))| {
            let number = (i + 1).to_string();
            !lines.iter().any(|line| {
                let Some(rest) = line.strip_prefix(&number) else {
                    return false;
                };
                rest.starts_with(['.', ')', ':', ' ', '-'])
                    && rest.len() < 200
                    && rest.to_lowercase().contains(key)
            })
        })
        .map(|(i, _)| i + 1)
        .collect()
}

pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// A repaired PRD must keep at least 90% of the original's words.
pub fn repair_keeps_content(original: &str, repaired: &str) -> bool {
    word_count(repaired) * 10 >= word_count(original) * 9
}

/// Short lowercase slug of the idea: letters and digits joined by single dashes.
pub fn slug(idea: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in idea.chars() {
        if ch.is_alphanumeric() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            out.extend(ch.to_lowercase());
        } else {
            dash = true;
        }
    }
    let ascii: String = out.chars().filter(char::is_ascii).collect();
    let mut cut = String::new();
    for word in ascii.split('-').filter(|w| !w.is_empty()) {
        if cut.len() + word.len() + 1 > 40 && !cut.is_empty() {
            break;
        }
        if !cut.is_empty() {
            cut.push('-');
        }
        cut.push_str(&word[..word.len().min(40)]);
    }
    if cut.is_empty() {
        "prd".to_owned()
    } else {
        cut
    }
}
