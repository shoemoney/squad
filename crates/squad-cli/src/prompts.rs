//! Message builders, the section checks (13 for members, 16 for the master PRD), and names for saved files.
use crate::prompts_consts::{
    ATTACK_INTRO, FORMAT_REPAIR, LEADER_INTRO, POSTPROMPT, PREPROMPT, RULING_INTRO,
};

/// The 13 required PRD sections: number, name shown to the repair model, and a
/// lowercase phrase that identifies its heading.
pub const SECTIONS: [(&str, &str); 13] = [
    ("Product summary", "summary"),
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

/// The 16 sections of the combined master PRD (the leader's structure).
pub const MASTER_SECTIONS: [(&str, &str); 16] = [
    ("Executive summary", "executive"),
    ("Source map", "source map"),
    ("Decisions and assumptions", "decision"),
    ("Scope", "scope"),
    ("Users, personas and key scenarios", "user"),
    ("Functional requirements", "functional"),
    ("Non-functional requirements", "non-functional"),
    ("Architecture and technical design", "architecture"),
    ("Phases and milestones", "phase"),
    ("Definition of done", "definition of done"),
    ("Testing and QA plan", "test"),
    ("Release, deployment and operations", "release"),
    ("Risks and mitigations", "risk"),
    ("Dependencies and open items", "dependenc"),
    ("Traceability matrix", "traceability"),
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
    // plan-a.prd .. plan-l.prd; at most 12 members.
    format!("plan-{}.prd", (b'a' + index.min(25) as u8) as char)
}

/// The leader's user message over the finished PRDs, already in presentation order.
pub fn leader_user_message(idea: &str, plans: &[&str]) -> String {
    let list: Vec<String> = (0..plans.len()).map(plan_label).collect();
    let intro = LEADER_INTRO
        .replace("{N}", &plans.len().to_string())
        .replace("{list}", &list.join(", "));
    let mut text = format!("USER IDEA:\n{idea}\n\n{intro}");
    for (index, plan) in plans.iter().enumerate() {
        text.push_str(&format!(
            "\n\n=== {} ===\n{}",
            plan_label(index),
            plan.trim_end()
        ));
    }
    text
}

/// Most characters of one reviewer's defects the leader is sent; the price is computed to match.
pub const DEFECT_CAP_CHARS: usize = 40_000;

/// Step 2 attack: the idea, the instruction, then the PRD.
pub fn attack_user_message(idea: &str, prd: &str) -> String {
    format!(
        "USER IDEA:\n{idea}\n\n{}\n\n=== PRD ===\n{}",
        ATTACK_INTRO,
        prd.trim_end()
    )
}

/// Step 2 ruling and rewrite: the PRD, then every reviewer's defects, already in the
/// random order that gives them their letters.
pub fn ruling_user_message(idea: &str, prd: &str, defects: &[&str]) -> String {
    let last = (b'A' + defects.len().saturating_sub(1).min(25) as u8) as char;
    let mut text = format!(
        "USER IDEA:\n{idea}\n\n{}\n\n=== PRD ===\n{}\n\n=== DEFECTS ===",
        RULING_INTRO.replace("{last}", &last.to_string()),
        prd.trim_end()
    );
    for (i, defect) in defects.iter().enumerate() {
        text.push_str(&format!(
            "\n--- Reviewer {} ---\n{}\n",
            reviewer_letter(i),
            defect.trim_end()
        ));
    }
    text.trim_end().to_owned()
}

pub fn reviewer_letter(index: usize) -> char {
    (b'A' + index.min(25) as u8) as char
}

/// Cut a reviewer's defects to [`DEFECT_CAP_CHARS`], saying so.
pub fn cap_defects(text: &str) -> String {
    if text.chars().count() <= DEFECT_CAP_CHARS {
        return text.trim().to_owned();
    }
    let cut: String = text.chars().take(DEFECT_CAP_CHARS).collect();
    format!(
        "{}\n[cut: this reviewer's list was too long]",
        cut.trim_end()
    )
}

/// Defect IDs (`B-D3`) announced by `### D3. title` headings in one reviewer's answer.
pub fn defect_ids(letter: char, answer: &str) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for line in answer.lines() {
        let t = line.trim_start();
        if !t.starts_with('#') {
            continue;
        }
        let t = t
            .trim_start_matches('#')
            .trim_start()
            .trim_start_matches(['*', '_']);
        let Some(rest) = t.strip_prefix('D') else {
            continue;
        };
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if digits.is_empty() {
            continue;
        }
        let id = format!("{letter}-D{digits}");
        if !ids.contains(&id) && ids.len() < 10 {
            ids.push(id);
        }
    }
    ids
}

fn heading_is(line: &str, name: &str) -> bool {
    let t = line.trim();
    t.starts_with('#')
        && t.trim_start_matches('#')
            .trim()
            .trim_matches('*')
            .trim()
            .trim_end_matches(':')
            .eq_ignore_ascii_case(name)
}

/// The combine answer split into its parts.
#[derive(Debug, PartialEq, Eq)]
pub struct CombineParts {
    pub analysis: Option<String>,
    pub prd: String,
    pub audit: Option<String>,
}

fn unfence(text: &str) -> String {
    let text = text.trim();
    if text.starts_with("```") && text.ends_with("```") && text.len() > 6 {
        let inner = text.trim_start_matches('`');
        let inner = inner.split_once('\n').map_or("", |(_, rest)| rest);
        inner.trim_end().trim_end_matches('`').trim().to_owned()
    } else {
        text.to_owned()
    }
}

/// Split the combine answer into `# Analysis`, `# Master PRD` and `# Audit`. An answer
/// without a '# Master PRD' heading is taken whole as the PRD.
pub fn parse_combine(answer: &str) -> CombineParts {
    let whole = || CombineParts {
        analysis: None,
        prd: answer.trim().to_owned(),
        audit: None,
    };
    let lines: Vec<&str> = answer.lines().collect();
    let Some(m) = lines.iter().position(|l| heading_is(l, "Master PRD")) else {
        return whole();
    };
    let start = lines[..m]
        .iter()
        .position(|l| heading_is(l, "Analysis"))
        .map_or(0, |a| a + 1);
    // The last '# Audit' heading after the PRD, so a PRD subsection named Audit stays in.
    let end = lines[m + 1..]
        .iter()
        .rposition(|l| l.trim_start().starts_with("# ") && heading_is(l, "Audit"))
        .map(|a| m + 1 + a);
    let analysis = lines[start..m].join("\n").trim().to_owned();
    let prd = unfence(&lines[m + 1..end.unwrap_or(lines.len())].join("\n"));
    let audit = end.map(|e| lines[e + 1..].join("\n").trim().to_owned());
    if prd.is_empty() {
        return whole();
    }
    CombineParts {
        analysis: (!analysis.is_empty()).then_some(analysis),
        prd,
        audit: audit.filter(|a| !a.is_empty()),
    }
}

/// Split the leader's answer into the rulings and the revised PRD.
pub fn parse_ruling(answer: &str) -> Result<(String, String), String> {
    let lines: Vec<&str> = answer.lines().collect();
    let rulings = lines.iter().position(|l| heading_is(l, "Rulings"));
    let revised = lines
        .iter()
        .enumerate()
        .position(|(i, l)| heading_is(l, "Revised PRD") && rulings.is_some_and(|r| i > r));
    match (rulings, revised) {
        (Some(r), Some(v)) => {
            let table = lines[r + 1..v].join("\n").trim().to_owned();
            let mut prd = lines[v + 1..].join("\n").trim().to_owned();
            if prd.starts_with("```") && prd.ends_with("```") && prd.len() > 6 {
                let inner = prd.trim_start_matches('`');
                let inner = inner.split_once('\n').map_or("", |(_, rest)| rest);
                prd = inner.trim_end().trim_end_matches('`').trim().to_owned();
            }
            if table.is_empty() || prd.is_empty() {
                Err("The leader's '# Rulings' or '# Revised PRD' part was empty.".into())
            } else {
                Ok((table, prd))
            }
        }
        (None, _) => Err("The leader's answer had no '# Rulings' part.".into()),
        (_, None) => {
            Err("The leader's answer had no '# Revised PRD' part after the rulings.".into())
        }
    }
}

/// Why v2 may not replace v1 as the Ultimate PRD: missing sections or under 80% of v1's words.
pub fn guard_v2(v1: &str, v2: &str) -> Result<(), String> {
    let missing = if missing_master_sections(v1).is_empty() {
        missing_master_sections(v2)
    } else {
        missing_sections(v2)
    };
    if !missing.is_empty() {
        let list: Vec<String> = missing.iter().map(usize::to_string).collect();
        return Err(format!("v2 is missing section(s) {}.", list.join(", ")));
    }
    let (a, b) = (word_count(v1), word_count(v2));
    if b * 10 < a * 8 {
        return Err(format!(
            "v2 keeps only {} of v1's {a} words ({b}); at least 80% is required.",
            format_args!("{}%", (b * 100).checked_div(a).unwrap_or(0))
        ));
    }
    Ok(())
}

/// Defect IDs the rulings never mention (a merged ID counts when the leader names it).
pub fn unruled_ids<'a>(rulings: &str, ids: &'a [String]) -> Vec<&'a String> {
    let tokens: Vec<&str> = rulings
        .split(|c: char| !(c.is_alphanumeric() || c == '-'))
        .collect();
    ids.iter()
        .filter(|id| !tokens.contains(&id.as_str()))
        .collect()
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
    missing_from(prd, &SECTIONS)
}

/// The same check against the 16-section master PRD structure.
pub fn missing_master_sections(prd: &str) -> Vec<usize> {
    missing_from(prd, &MASTER_SECTIONS)
}

fn missing_from(prd: &str, sections: &[(&str, &str)]) -> Vec<usize> {
    let lines: Vec<String> = prd.lines().map(heading_text).collect();
    sections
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
        let text = "# PRD\n**1. Product summary**\n2) Decisions made\n### Section 3: Scope\n4. Users and key scenarios\n5. Functional requirements\n6. Non-functional requirements\n7. Technical design\n8. Phases and milestones\n9. Definition of done\n10. Testing plan\n11. Release and operations\n12. Risks\n13. Ready-to-code checklist";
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
        assert!(member_user_message("x").ends_with("its own observable, checkable definition of done."));
        assert!(system_message().starts_with("You are a principal product manager"));
        let leader = leader_user_message("x", &["one", "two", "three"]);
        assert!(leader.contains("The 3 source PRDs"));
        assert!(leader.contains("as the files plan-a.prd, plan-b.prd, plan-c.prd."));
        assert!(leader.ends_with("=== plan-c.prd ===\nthree"));
        assert!(format_repair_message("body").contains("1. Product summary; 2. Decisions made"));
    }
}

#[cfg(test)]
mod combine_tests {
    use super::*;

    #[test]
    fn analysis_prd_and_audit_are_split() {
        let p = parse_combine("# Analysis\nconflicts\n# Master PRD\n## 1. Executive summary\nbody\n### Audit\nkept\n# Audit\n1. PASS");
        assert_eq!(p.analysis.as_deref(), Some("conflicts"));
        assert_eq!(p.prd, "## 1. Executive summary\nbody\n### Audit\nkept");
        assert_eq!(p.audit.as_deref(), Some("1. PASS"));
    }

    #[test]
    fn an_answer_without_the_heading_is_all_prd() {
        let p = parse_combine("## 1. Product summary\nbody\n");
        assert_eq!(p.prd, "## 1. Product summary\nbody");
        assert!(p.analysis.is_none() && p.audit.is_none());
    }

    #[test]
    fn a_fenced_prd_without_an_audit_is_unwrapped() {
        let p = parse_combine("# Analysis\nx\n# Master PRD\n```markdown\n## 1. Executive summary\nbody\n```");
        assert_eq!(p.prd, "## 1. Executive summary\nbody");
        assert!(p.audit.is_none());
    }

    #[test]
    fn master_sections_are_checked_and_guard_follows_v1() {
        let all: String = (1..=16)
            .map(|n| format!("## {n}. {}\n\nword word word\n\n", MASTER_SECTIONS[n - 1].0))
            .collect();
        assert!(missing_master_sections(&all).is_empty());
        let short: String = (1..=14)
            .map(|n| format!("## {n}. {}\n\nword word word\n\n", MASTER_SECTIONS[n - 1].0))
            .collect();
        assert_eq!(missing_master_sections(&short), vec![15, 16]);
        assert!(guard_v2(&all, &all).is_ok());
        assert!(guard_v2(&all, &short).unwrap_err().contains("15, 16"));
    }
}

#[cfg(test)]
mod blow_tests {
    use super::*;

    #[test]
    fn rulings_and_the_revised_prd_are_split_even_with_chatter_and_a_fence() {
        let answer = "Here you go.\n\n# Rulings\n| ID | Verdict | Reason |\n| A-D1 | ACCEPT | ok |\n\n# Revised PRD\n```markdown\n## 1. Vision\nbody\n```\n";
        let (rulings, prd) = parse_ruling(answer).unwrap();
        assert!(rulings.starts_with("| ID |") && rulings.contains("A-D1"));
        assert_eq!(prd, "## 1. Vision\nbody");
        assert!(parse_ruling("# Revised PRD\nx\n# Rulings\n| a |").is_err());
        assert!(
            parse_ruling("# Rulings\n| a |")
                .unwrap_err()
                .contains("Revised PRD")
        );
    }

    #[test]
    fn the_guard_boundary_is_exactly_eighty_percent_and_all_sections() {
        let section = |n: usize| format!("## {n}. {}\n", SECTIONS[n - 1].0);
        let prd = |words: usize| {
            let mut text: String = (1..=13).map(section).collect();
            text.push_str(&"w ".repeat(words));
            text
        };
        let v1 = prd(1000);
        let base = word_count(&v1);
        assert!(guard_v2(&v1, &prd(1000)).is_ok());
        let need = (base * 8).div_ceil(10);
        let ok = prd(need - word_count(&prd(0)));
        assert!(word_count(&ok) * 10 >= base * 8 && guard_v2(&v1, &ok).is_ok());
        let low = prd(need - word_count(&prd(0)) - 1);
        assert!(guard_v2(&v1, &low).unwrap_err().contains("80%"));
        assert!(
            guard_v2(&v1, "## 1. Product summary\nx")
                .unwrap_err()
                .contains("missing")
        );
    }

    #[test]
    fn defect_ids_and_unruled_ids_match_whole_ids_only() {
        let answer =
            "### D1. a\n- Section: 1\n### D2. b\n#### D10. c\nnot a heading D3\n### D1. again";
        assert_eq!(defect_ids('B', answer), ["B-D1", "B-D2", "B-D10"]);
        let ids = vec!["B-D1".to_owned(), "B-D10".to_owned(), "C-D2".to_owned()];
        let rulings = "| B-D10 | ACCEPT | x |\n| C-D2 | REJECT | dup of B-D10 |";
        assert_eq!(unruled_ids(rulings, &ids), [&"B-D1".to_owned()]);
    }

    #[test]
    fn the_ruling_message_letters_follow_the_order_given() {
        let m = ruling_user_message("idea", "PRD", &["first", "second", "third"]);
        assert!(m.contains("labelled A to C in random order"));
        assert!(m.contains("--- Reviewer A ---\nfirst\n"));
        assert!(m.ends_with("--- Reviewer C ---\nthird"));
    }
}
