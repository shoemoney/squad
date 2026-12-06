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

#[cfg(test)]
mod tests {
    use super::*;

    fn prd(sections: &[usize]) -> String {
        sections
            .iter()
            .map(|n| format!("## {n}. {}\n\ntext\n\n", SECTIONS[n - 1].0))
            .collect()
    }

    #[test]
    fn finds_exactly_the_missing_sections() {
        let all: Vec<usize> = (1..=13).collect();
        assert!(missing_sections(&prd(&all)).is_empty());
        let most: Vec<usize> = (1..=11).collect();
        assert_eq!(missing_sections(&prd(&most)), vec![12, 13]);
        assert_eq!(
            missing_sections("no headings at all"),
            (1..=13).collect::<Vec<_>>()
        );
    }

    #[test]
    fn accepts_common_heading_styles() {
        let text = "# PRD\n**1. Vision and concept**\n2) Decisions made\n### Section 3: Scope\n4. Users and key scenarios\n5. Functional requirements\n6. Non-functional requirements\n7. Technical design\n8. Phases and milestones\n9. Definition of done\n10. Testing plan\n11. Release and operations\n12. Risks\n13. Ready-to-code checklist";
        assert!(
            missing_sections(text).is_empty(),
            "{:?}",
            missing_sections(text)
        );
    }

    #[test]
    fn numbered_list_items_do_not_fake_a_heading() {
        // A checklist item "12. write the tests" is not the Risks heading.
        let text = format!(
            "{}12. write the tests\n13. ship it\n",
            prd(&(1..=11).collect::<Vec<_>>())
        );
        assert_eq!(missing_sections(&text), vec![12, 13]);
    }

    #[test]
    fn repair_may_not_shrink_below_ninety_percent() {
        let original = "word ".repeat(100);
        assert!(repair_keeps_content(&original, &"word ".repeat(90)));
        assert!(!repair_keeps_content(&original, &"word ".repeat(89)));
        assert!(repair_keeps_content(&original, &"word ".repeat(300)));
    }

    #[test]
    fn slugs_are_short_lowercase_and_never_empty() {
        assert_eq!(
            slug("A tiny habit tracker for night owls"),
            "a-tiny-habit-tracker-for-night-owls"
        );
        assert_eq!(slug("  Wow!!  C++ & Rust??? "), "wow-c-rust");
        assert_eq!(slug("!!!"), "prd");
        assert!(slug(&"word ".repeat(40)).len() <= 40);
    }

    #[test]
    fn messages_match_the_contract() {
        assert!(member_user_message("x").starts_with("USER IDEA:\nx\n\nCreate the complete PRD"));
        assert!(member_user_message("x").ends_with("Output only the PRD in Markdown."));
        assert!(system_message().starts_with("You are a visionary principal product manager"));
        let leader = leader_user_message("x", &["one", "two", "three"]);
        assert!(leader.contains("Below are 3 complete PRDs"));
        assert!(leader.contains("Plan A to Plan C in random order"));
        assert!(leader.ends_with("=== Plan C ===\nthree"));
        assert!(format_repair_message("body").contains("1. Vision and concept; 2. Decisions made"));
    }
}
