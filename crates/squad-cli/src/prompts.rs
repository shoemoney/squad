//! Message builders, the section checks (13 for members, 16 for the master PRD), and names for saved files.
use crate::modes::Mode;
use crate::prompts_code as pc;
use crate::prompts_consts::{
    ATTACK_INTRO, FORMAT_REPAIR, LEADER_INTRO, POSTPROMPT, PREPROMPT, REVIEWER_SYSTEM, RULING_INTRO,
};
use crate::prompts_design as pd;

type Sections = &'static [(&'static str, &'static str)];

/// The 9 sections of a Code Review PRD (writers and the Ultimate review share them).
pub const REVIEW_SECTIONS: [(&str, &str); 9] = [
    ("Summary and verdict", "summary"),
    ("Architecture as it is", "architecture"),
    ("Bugs", "bug"),
    ("Security", "security"),
    ("Performance and speed", "performance"),
    ("Maintainability and architecture", "maintainab"),
    ("Test gaps", "test"),
    ("Fix plan", "fix plan"),
    ("Definition of done", "definition of done"),
];

/// The 11 sections of a Plan a New Feature PRD (writers and the Ultimate PRD share them).
pub const FEATURE_SECTIONS: [(&str, &str); 11] = [
    ("Feature summary", "summary"),
    ("Decisions made", "decision"),
    ("Existing code touched", "existing"),
    ("NEW components", "new"),
    ("Integration plan", "integration"),
    ("Data and migration", "migration"),
    ("Tests", "test"),
    ("Phases and milestones", "phase"),
    ("Definition of done", "definition of done"),
    ("Risks", "risk"),
    ("Ready-to-code checklist", "checklist"),
];

impl Mode {
    /// The required sections of a writer's PRD.
    pub fn writer_sections(self) -> Sections {
        match self {
            Mode::Plan => &SECTIONS,
            Mode::Review => &REVIEW_SECTIONS,
            Mode::Feature => &FEATURE_SECTIONS,
            Mode::Design => &pd::DESIGN_SECTIONS,
        }
    }
    /// The required sections of the combined PRD.
    pub fn master_sections(self) -> Sections {
        match self {
            Mode::Plan => &MASTER_SECTIONS,
            Mode::Review => &REVIEW_SECTIONS,
            Mode::Feature => &FEATURE_SECTIONS,
            Mode::Design => &pd::DESIGN_SECTIONS,
        }
    }
}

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

/// System message for the Blow it up attack calls.
pub fn reviewer_system() -> String {
    REVIEWER_SYSTEM.trim_end().to_owned()
}

/// `USER IDEA:` + the idea exactly as typed + the postprompt.
pub fn member_user_message(idea: &str) -> String {
    format!("USER IDEA:\n{idea}\n\n{}", POSTPROMPT.trim_end())
}

/// System message for writers and the leader in this mode.
pub fn system_message_for(mode: Mode) -> String {
    match mode {
        Mode::Plan => system_message(),
        Mode::Review => pc::REVIEW_SYSTEM.to_owned(),
        Mode::Feature => pc::FEATURE_SYSTEM.to_owned(),
        Mode::Design => pd::DESIGN_SYSTEM.to_owned(),
    }
}

/// System message for the attack calls in this mode.
pub fn reviewer_system_for(mode: Mode) -> String {
    match mode {
        Mode::Plan => reviewer_system(),
        Mode::Review | Mode::Feature => pc::CODE_REVIEWER_SYSTEM.to_owned(),
        Mode::Design => pd::DESIGN_REVIEWER_SYSTEM.to_owned(),
    }
}

/// The task line of a code mode: the feature as typed, or what is being reviewed.
fn code_task(mode: Mode, idea: &str, context: Option<&str>) -> String {
    let head = match mode {
        Mode::Feature => format!("FEATURE REQUEST (exactly as the user typed it):\n{idea}"),
        _ => format!("TASK:\n{idea}"),
    };
    match context {
        Some(review) => format!("{head}\n\n{}\n{}", pc::CONTEXT_INTRO, review.trim_end()),
        None => head,
    }
}

/// A writer's user message in this mode. `context` is an earlier code review (Feature only).
pub fn member_user_message_for(mode: Mode, idea: &str, context: Option<&str>) -> String {
    match mode {
        Mode::Plan => member_user_message(idea),
        Mode::Review => format!("{}\n\n{}", code_task(mode, idea, None), pc::REVIEW_POST),
        Mode::Feature => format!("{}\n\n{}", code_task(mode, idea, context), pc::FEATURE_POST),
        Mode::Design => format!("{}\n\n{}", code_task(mode, idea, None), pd::design_post()),
    }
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

/// The leader's user message in this mode.
pub fn leader_user_message_for(
    mode: Mode,
    idea: &str,
    plans: &[&str],
    context: Option<&str>,
) -> String {
    let intro = match mode {
        Mode::Plan => return leader_user_message(idea, plans),
        Mode::Review => pc::REVIEW_LEADER_INTRO,
        Mode::Feature => pc::FEATURE_LEADER_INTRO,
        Mode::Design => pd::DESIGN_LEADER_INTRO,
    };
    let list: Vec<String> = (0..plans.len()).map(plan_label).collect();
    let intro = intro
        .replace("{N}", &plans.len().to_string())
        .replace("{list}", &list.join(", "));
    let mut text = format!("{}\n\n{intro}", code_task(mode, idea, context));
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
    attack_user_message_for(Mode::Plan, idea, prd)
}

fn attack_task(mode: Mode, idea: &str) -> (String, &'static str) {
    match mode {
        Mode::Plan => (format!("USER IDEA:\n{idea}"), ATTACK_INTRO),
        Mode::Design => (code_task(mode, idea, None), pd::DESIGN_ATTACK_INTRO),
        _ => (code_task(mode, idea, None), pc::CODE_ATTACK_INTRO),
    }
}

/// [`attack_user_message`] for this mode.
pub fn attack_user_message_for(mode: Mode, idea: &str, prd: &str) -> String {
    let (task, intro) = attack_task(mode, idea);
    format!("{task}\n\n{intro}\n\n=== PRD ===\n{}", prd.trim_end())
}

/// Structured CLI attack; never recover document boundaries from user text.
#[derive(Clone, Debug)]
pub struct CliAttack {
    pub task: String,
    pub document: String,
}
pub fn cli_attack(mode: Mode, idea: &str, prd: &str) -> CliAttack {
    let (task, intro) = attack_task(mode, idea);
    // Change the trusted template only, never task or document content.
    let intro = intro.replacen("Below is", "Above is", 1);
    CliAttack {
        task: format!("{task}\n\n{intro}"),
        document: prd.trim_end().into(),
    }
}

/// [`ruling_user_message`] for this mode.
pub fn ruling_user_message_for(mode: Mode, idea: &str, prd: &str, defects: &[&str]) -> String {
    if mode == Mode::Plan {
        return ruling_user_message(idea, prd, defects);
    }
    let last = (b'A' + defects.len().saturating_sub(1).min(25) as u8) as char;
    let mut text = format!(
        "{}\n\n{}\n\n=== PRD ===\n{}\n\n=== DEFECTS ===",
        code_task(mode, idea, None),
        if mode == Mode::Design {
            pd::DESIGN_RULING_INTRO
        } else {
            pc::CODE_RULING_INTRO
        }
        .replace("{last}", &last.to_string()),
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

/// The number `n` of a `### D{n}. title` heading line.
fn defect_heading_number(line: &str) -> Option<String> {
    let t = line.trim_start();
    if !t.starts_with('#') {
        return None;
    }
    let t = t
        .trim_start_matches('#')
        .trim_start()
        .trim_start_matches(['*', '_']);
    let digits: String = t
        .strip_prefix('D')?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    (!digits.is_empty()).then_some(digits)
}

/// Defect IDs (`B-D3`) announced by `### D3. title` headings in one reviewer's answer.
pub fn defect_ids(letter: char, answer: &str) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for digits in answer.lines().filter_map(defect_heading_number) {
        let id = format!("{letter}-D{digits}");
        if !ids.contains(&id) && ids.len() < 10 {
            ids.push(id);
        }
    }
    ids
}

/// One reviewer's findings after the quote check.
#[derive(Debug, Default, PartialEq)]
pub struct Checked {
    /// The surviving findings, as the reviewer wrote them, headings included.
    pub kept: String,
    pub kept_count: usize,
    /// (ID, title, reason) of each finding thrown away.
    pub dropped: Vec<(String, String, String)>,
}

/// Lowercase, no markdown emphasis characters, curly quotes straightened, whitespace collapsed.
fn normalize(text: &str) -> String {
    let plain: String = text
        .chars()
        .filter(|c| !matches!(c, '*' | '_' | '`'))
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' => '\'',
            '\u{201c}' | '\u{201d}' => '"',
            c => c,
        })
        .collect();
    plain
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// [`normalize`] for text checked outside this module (the code pack).
pub fn normalize_for_check(text: &str) -> String {
    normalize(text)
}

/// True when every `...` / `…` separated fragment of `quote` is in `prd_norm`, in order.
fn quote_in(prd_norm: &str, quote: &str) -> bool {
    let quote = quote.trim().trim_matches(['"', '\u{201c}', '\u{201d}']);
    let mut at = 0;
    let mut any = false;
    for fragment in quote.replace('\u{2026}', "...").split("...") {
        let fragment = normalize(fragment);
        if fragment.is_empty() {
            continue;
        }
        any = true;
        match prd_norm[at..].find(&fragment) {
            Some(i) => at += i + fragment.len(),
            None => return false,
        }
    }
    any
}

/// Field names a finding block can carry; a line starting with one ends the field before it.
const FIELDS: [&str; 9] = [
    "Type", "Section", "Quote", "Missing", "Code", "Problem", "Fix", "Where", "Evidence",
];

/// The text of one `- Name:` field of a finding block (it may run over several lines).
fn field_of(block: &str, name: &str) -> Option<String> {
    let mut value: Option<String> = None;
    for line in block.lines().skip(1) {
        let t = line.trim().trim_start_matches(['-', '*']).trim_start();
        let t = t.trim_start_matches(['*', '_']);
        let label = t
            .split(':')
            .next()
            .unwrap_or("")
            .trim_end_matches(['*', '_']);
        let is_field = FIELDS.contains(&label);
        match (&mut value, is_field && label == name) {
            (None, true) => {
                let rest = t.split_once(':').map_or("", |(_, r)| r);
                value = Some(rest.trim_start_matches(['*', '_']).trim().to_owned());
            }
            (Some(_), false) if is_field => break,
            (Some(q), _) => {
                q.push(' ');
                q.push_str(line.trim());
            }
            _ => {}
        }
    }
    value
}

fn quote_of(block: &str) -> Option<String> {
    field_of(block, "Quote")
}

/// The terms a NOT IN CODE finding says are missing: each backticked piece, else the whole field.
fn missing_terms(value: &str) -> Vec<String> {
    let ticked: Vec<String> = value
        .split('`')
        .skip(1)
        .step_by(2)
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
        .collect();
    if ticked.is_empty() {
        let whole = value
            .trim()
            .trim_matches(['"', '\u{201c}', '\u{201d}'])
            .trim();
        if whole.is_empty() {
            vec![]
        } else {
            vec![whole.to_owned()]
        }
    } else {
        ticked
    }
}

/// Why a NOT IN CODE finding fails the check against the code pack, if it does. A finding whose
/// optional `Code` quote does not match is not dropped here: see [`drop_bad_code_field`].
fn pack_verdict(block: &str, pack: &crate::codepack::Pack) -> Option<String> {
    let kind = field_of(block, "Type").unwrap_or_default().to_uppercase();
    if !kind.replace(['_', '-'], " ").contains("NOT IN CODE") {
        return None;
    }
    let terms = field_of(block, "Missing")
        .map(|v| missing_terms(&v))
        .unwrap_or_default();
    if terms.is_empty() {
        return Some("NOT IN CODE finding names no Missing path or symbol".to_owned());
    }
    terms
        .iter()
        .find(|t| pack.mentions(t))
        .map(|t| format!("the code pack does contain: {t}"))
}

/// The code fragments of a `Code` field with line numbers (`12|`), fences and language tags removed,
/// split at `...` / `…` like a PRD quote.
fn code_fragments(code: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for tok in code.replace('\u{2026}', " ... ").split_whitespace() {
        if tok.starts_with("```") {
            let rest = tok.trim_start_matches('`');
            if !rest.is_empty()
                && !rest
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '#')
            {
                words.push(rest.trim_end_matches('`').to_owned());
            }
            continue;
        }
        let tok = tok.trim_end_matches("```");
        let digits = tok.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 && tok[digits..].starts_with('|') {
            let rest = &tok[digits + 1..];
            if !rest.is_empty() {
                words.push(rest.to_owned());
            }
            continue;
        }
        if !tok.is_empty() {
            words.push(tok.to_owned());
        }
    }
    words
        .join(" ")
        .split("...")
        .map(|f| f.trim().trim_matches(['"', '`']).trim().to_owned())
        .filter(|f| !f.is_empty())
        .collect()
}

/// True when every fragment of the quoted code is in the pack, in order.
fn code_in_pack(code: &str, pack: &crate::codepack::Pack) -> bool {
    let frags = code_fragments(code);
    if frags.is_empty() {
        return true;
    }
    let hay = pack.checked();
    let mut at = 0;
    for f in frags {
        let f = normalize(&f);
        if f.is_empty() {
            continue;
        }
        match hay[at..].find(&f) {
            Some(i) => at += i + f.len(),
            None => return false,
        }
    }
    true
}

/// The block without its `Code` field when that field does not match the pack: the finding stays.
fn drop_bad_code_field(block: &str, pack: &crate::codepack::Pack) -> String {
    let Some(code) = field_of(block, "Code") else {
        return block.to_owned();
    };
    let trimmed = code.trim().trim_matches(['"', '`']).trim();
    let nothing =
        trimmed.is_empty() || matches!(trimmed.to_lowercase().as_str(), "none" | "n/a" | "-");
    if nothing || code_in_pack(&code, pack) {
        return block.to_owned();
    }
    let mut out: Vec<&str> = Vec::new();
    let mut in_code = false;
    for (i, line) in block.lines().enumerate() {
        if i > 0 {
            let t = line.trim().trim_start_matches(['-', '*']).trim_start();
            let t = t.trim_start_matches(['*', '_']);
            let label = t
                .split(':')
                .next()
                .unwrap_or("")
                .trim_end_matches(['*', '_']);
            if FIELDS.contains(&label) {
                in_code = label == "Code";
            }
        }
        if !in_code {
            out.push(line);
        }
    }
    out.join("\n")
}

/// Keep only the findings whose quote is in the PRD. IDs and the cap of 10 follow [`defect_ids`].
pub fn check_findings(letter: char, answer: &str, prd: &str) -> Checked {
    check_findings_with(letter, answer, prd, None)
}

/// [`check_findings`] that also checks against the code pack: a NOT IN CODE finding must
/// name something the pack really lacks, and a `Code` quote must really be in the pack.
pub fn check_findings_with(
    letter: char,
    answer: &str,
    prd: &str,
    pack: Option<&crate::codepack::Pack>,
) -> Checked {
    let prd_norm = normalize(prd);
    let lines: Vec<&str> = answer.lines().collect();
    let starts: Vec<usize> = (0..lines.len())
        .filter(|&i| defect_heading_number(lines[i]).is_some())
        .collect();
    let mut out = Checked::default();
    let mut seen: Vec<String> = Vec::new();
    for (k, &start) in starts.iter().enumerate() {
        let end = starts.get(k + 1).copied().unwrap_or(lines.len());
        let digits = defect_heading_number(lines[start]).unwrap_or_default();
        let id = format!("{letter}-D{digits}");
        if seen.contains(&id) || seen.len() >= 10 {
            continue;
        }
        seen.push(id.clone());
        let block = lines[start..end].join("\n");
        let title = lines[start].trim_start_matches('#').trim().to_owned();
        match quote_of(&block) {
            None => out.dropped.push((id, title, "no Quote field".to_owned())),
            Some(q) if quote_in(&prd_norm, &q) => {
                let mut block = block;
                if let Some(p) = pack {
                    if let Some(why) = pack_verdict(&block, p) {
                        out.dropped.push((id, title, why));
                        continue;
                    }
                    block = drop_bad_code_field(&block, p);
                }
                out.kept.push_str(block.trim_end());
                out.kept.push_str("\n\n");
                out.kept_count += 1;
            }
            Some(q) => out.dropped.push((
                id,
                title,
                format!("quote not found in the PRD: {}", q.trim()),
            )),
        }
    }
    out.kept = out.kept.trim_end().to_owned();
    out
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

/// Split the leader's answer into the rulings table and the changed sections (may be empty).
/// Needs the `# Changed sections` heading; see [`parse_ruling_for`] for the lenient reading.
pub fn parse_ruling(answer: &str) -> Result<(String, String), String> {
    parse_ruling_in(answer, None)
}

/// [`parse_ruling`], but an answer without a `# Changed sections` heading is still read when,
/// after the rulings, a heading names one of `v1`'s own numbered top-level sections: the
/// rewritten sections start there.
pub fn parse_ruling_for(mode: Mode, v1: &str, answer: &str) -> Result<(String, String), String> {
    parse_ruling_in(answer, Some((mode, v1)))
}

fn parse_ruling_in(answer: &str, known: Option<(Mode, &str)>) -> Result<(String, String), String> {
    let lines: Vec<&str> = answer.lines().collect();
    let rulings = lines.iter().position(|l| heading_is(l, "Rulings"));
    let changed = lines
        .iter()
        .enumerate()
        .position(|(i, l)| heading_is(l, "Changed sections") && rulings.is_some_and(|r| i > r));
    // Without the heading: the first heading after the rulings that is a known section of v1.
    let implicit = match (rulings, changed, known) {
        (Some(r), None, Some((mode, v1))) => {
            let sections = v1_sections(mode, v1);
            lines
                .iter()
                .enumerate()
                .skip(r + 1)
                .find(|(_, l)| {
                    l.trim_start().starts_with('#') && section_number(l, sections).is_some()
                })
                .map(|(i, _)| i)
        }
        _ => None,
    };
    match (rulings, changed) {
        (Some(r), Some(v)) => {
            let table = lines[r + 1..v].join("\n").trim().to_owned();
            let mut body = lines[v + 1..].join("\n").trim().to_owned();
            if body.starts_with("```") && body.ends_with("```") && body.len() > 6 {
                let inner = body.trim_start_matches('`');
                let inner = inner.split_once('\n').map_or("", |(_, rest)| rest);
                body = inner.trim_end().trim_end_matches('`').trim().to_owned();
            }
            if table.is_empty() {
                Err("The leader's '# Rulings' part was empty.".into())
            } else {
                Ok((table, body))
            }
        }
        (Some(r), None) if implicit.is_some() => {
            let v = implicit.unwrap_or(r);
            let table = lines[r + 1..v].join("\n").trim().to_owned();
            if table.is_empty() {
                Err("The leader's '# Rulings' part was empty.".into())
            } else {
                Ok((table, lines[v..].join("\n").trim().to_owned()))
            }
        }
        (None, _) => Err("The leader's answer had no '# Rulings' part.".into()),
        (_, None) => {
            Err("The leader's answer had no '# Changed sections' part after the rulings.".into())
        }
    }
}

/// v1 with some sections replaced.
#[derive(Debug, PartialEq)]
pub struct Spliced {
    pub text: String,
    /// (section number, words before, words after)
    pub replaced: Vec<(usize, usize, usize)>,
    /// Patches that could not be applied, each with the reason.
    pub skipped: Vec<String>,
}

/// The section table `v1` follows: the master one when it has all of it, else the writer one.
fn v1_sections(mode: Mode, v1: &str) -> Sections {
    if missing_from(v1, mode.master_sections()).is_empty() {
        mode.master_sections()
    } else {
        mode.writer_sections()
    }
}

/// The section number a v1 heading line announces, by the same test as `missing_from`.
fn section_number(line: &str, sections: &[(&str, &str)]) -> Option<usize> {
    let text = heading_text(line);
    let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
    let n: usize = digits.parse().ok()?;
    let (_, key) = sections.get(n.checked_sub(1)?)?;
    let rest = &text[digits.len()..];
    (rest.starts_with(['.', ')', ':', ' ', '-'])
        && rest.len() < 200
        && rest.to_lowercase().contains(key))
    .then_some(n)
}

/// Headings of the leader's patches: `#` lines at the first heading's level, `N.` after the marks.
fn patch_heading(line: &str, level: Option<usize>) -> Option<(usize, usize)> {
    let t = line.trim_start();
    let marks = t.chars().take_while(|&c| c == '#').count();
    if marks == 0 || level.is_some_and(|l| l != marks) {
        return None;
    }
    let text = heading_text(line);
    let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
    let rest = &text[digits.len()..];
    let separated = rest.starts_with(['.', ')', ':', ' ', '-'])
        && !rest
            .strip_prefix('.')
            .is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()));
    (separated && !digits.is_empty()).then(|| (marks, digits.parse().unwrap_or(0)))
}

/// Replace whole top-level sections of `v1` with the leader's `changed` text. Everything
/// outside the replaced sections stays byte for byte.
pub fn splice_sections(v1: &str, changed: &str) -> Spliced {
    splice_sections_for(Mode::Plan, v1, changed)
}

/// [`splice_sections`] against the section tables of `mode`.
pub fn splice_sections_for(mode: Mode, v1: &str, changed: &str) -> Spliced {
    let sections = v1_sections(mode, v1);
    let mut skipped = Vec::new();
    // The patches: (number, text), split at headings of one level.
    let mut patches: Vec<(usize, String)> = Vec::new();
    let mut level = None;
    for line in changed.lines() {
        if let Some((marks, n)) = patch_heading(line, level) {
            level = Some(marks);
            patches.push((n, String::new()));
        }
        if let Some((_, text)) = patches.last_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    // Where each top-level section of v1 starts, in order.
    let lines: Vec<&str> = v1.split_inclusive('\n').collect();
    let mut starts: Vec<(usize, usize)> = Vec::new(); // (line index, section number)
    for (i, line) in lines.iter().enumerate() {
        if let Some(n) = section_number(line, sections)
            && starts.last().is_none_or(|&(_, last)| n > last)
        {
            starts.push((i, n));
        }
    }
    let mut chosen: Vec<(usize, &str)> = Vec::new(); // (start index into `starts`, patch text)
    for (n, text) in &patches {
        match starts.iter().position(|&(_, sn)| sn == *n) {
            None => skipped.push(format!("Section {n} is not a section of v1; skipped.")),
            Some(k) if chosen.iter().any(|&(c, _)| c == k) => {
                skipped.push(format!("Section {n} came twice; the second was skipped."));
            }
            Some(k) => chosen.push((k, text)),
        }
    }
    chosen.sort_by_key(|&(k, _)| k);
    let mut out = String::new();
    let mut replaced = Vec::new();
    let mut at = 0;
    for (k, text) in chosen {
        let from = starts[k].0;
        let to = starts.get(k + 1).map_or(lines.len(), |&(i, _)| i);
        out.push_str(&lines[at..from].concat());
        let old = lines[from..to].concat();
        let tail = &old[old.trim_end().len()..];
        out.push_str(text.trim());
        out.push_str(if tail.is_empty() && to < lines.len() {
            "\n"
        } else {
            tail
        });
        replaced.push((starts[k].1, word_count(&old), word_count(text)));
        at = to;
    }
    out.push_str(&lines[at..].concat());
    Spliced {
        text: out,
        replaced,
        skipped,
    }
}

/// Why v2 may not replace v1 as the Ultimate PRD: missing sections or under 80% of v1's words.
pub fn guard_v2(v1: &str, v2: &str) -> Result<(), String> {
    guard_v2_for(Mode::Plan, v1, v2)
}

/// [`guard_v2`] against the section tables of `mode`.
pub fn guard_v2_for(mode: Mode, v1: &str, v2: &str) -> Result<(), String> {
    let missing = if missing_from(v1, mode.master_sections()).is_empty() {
        missing_from(v2, mode.master_sections())
    } else {
        missing_from(v2, mode.writer_sections())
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

pub fn section_list_for(mode: Mode) -> String {
    mode.writer_sections()
        .iter()
        .enumerate()
        .map(|(i, (name, _))| format!("{}. {name}", i + 1))
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn format_repair_message(prd: &str) -> String {
    format_repair_message_for(Mode::Plan, prd)
}

pub fn format_repair_message_for(mode: Mode, prd: &str) -> String {
    let count = mode.writer_sections().len();
    format!(
        "{}\n\n{}",
        FORMAT_REPAIR
            .replace("13 numbered", &format!("{count} numbered"))
            .replace("{list}", &section_list_for(mode)),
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

/// [`missing_sections`] for a writer's PRD in this mode.
pub fn missing_sections_for(mode: Mode, prd: &str) -> Vec<usize> {
    missing_from(prd, mode.writer_sections())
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
    slug_max(idea, 40)
}

/// `slug` cut at a word boundary to at most `max` characters.
pub fn slug_max(idea: &str, max: usize) -> String {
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
        if cut.len() + word.len() + 1 > max && !cut.is_empty() {
            break;
        }
        if !cut.is_empty() {
            cut.push('-');
        }
        cut.push_str(&word[..word.len().min(max)]);
    }
    if cut.is_empty() {
        "prd".to_owned()
    } else if is_windows_reserved(&cut) {
        // Windows cannot create a folder named CON, NUL, COM1 and so on.
        format!("{cut}-q")
    } else {
        cut
    }
}

fn is_windows_reserved(name: &str) -> bool {
    matches!(name, "con" | "prn" | "aux" | "nul")
        || ((name.starts_with("com") || name.starts_with("lpt"))
            && name.len() == 4
            && matches!(name.as_bytes()[3], b'1'..=b'9'))
}

#[cfg(test)]
mod tests {
    #[test]
    fn windows_reserved_names_never_become_a_slug() {
        assert_eq!(slug("Con?"), "con-q");
        assert_eq!(slug("nul"), "nul-q");
        assert_eq!(slug("COM1"), "com1-q");
        assert_eq!(slug("lpt9"), "lpt9-q");
        assert_eq!(slug("com"), "com");
        assert_eq!(slug("console wars"), "console-wars");
    }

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
        assert!(
            member_user_message("x").ends_with("its own observable, checkable definition of done.")
        );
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
        let p = parse_combine(
            "# Analysis\nconflicts\n# Master PRD\n## 1. Executive summary\nbody\n### Audit\nkept\n# Audit\n1. PASS",
        );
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
        let p = parse_combine(
            "# Analysis\nx\n# Master PRD\n```markdown\n## 1. Executive summary\nbody\n```",
        );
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
    const TALLY: (usize, usize, usize, usize, usize) = (22, 14, 4, 4, 0);

    #[test]
    fn the_real_leader_answer_without_changed_sections_is_tallied_and_spliced() {
        let answer = include_str!("../tests/fixtures/leader-answer-no-changed-sections.md");
        let v1 = include_str!("../tests/fixtures/habit-tracker-ultimate.prd.md");
        assert!(parse_ruling(answer).is_err());
        let (rulings, changed) = parse_ruling_for(Mode::Review, v1, answer).unwrap();
        assert!(rulings.contains("B-D1 + C-D1") && !rulings.contains("Single package"));
        assert!(changed.starts_with("# 2. Architecture as it is"));
        let t = crate::app::blow_tally(&rulings, Some(v1), None);
        assert_eq!((t.found, t.accepted, t.rejected, t.merged, t.other), TALLY);
        let s = splice_sections_for(Mode::Review, v1, &changed);
        assert!(!s.replaced.is_empty(), "{:?}", s.skipped);
        assert!(s.text.contains("Single package `habit_tracker`"));
        assert!(guard_v2_for(Mode::Review, v1, &s.text).is_ok());
    }

    #[test]
    fn every_ruling_prompt_asks_for_merged_on_a_duplicate_and_it_counts_as_ruled() {
        for (name, text) in [
            ("plan", RULING_INTRO),
            ("code", pc::CODE_RULING_INTRO),
            ("design", pd::DESIGN_RULING_INTRO),
        ] {
            assert!(
                text.contains("give every other the verdict MERGED"),
                "{name}"
            );
        }
        let rulings = "| A-D1 | ACCEPT | ok |\n| B-D1 | MERGED | into A-D1 |";
        let ids = ["A-D1".to_owned(), "B-D1".to_owned()];
        assert!(unruled_ids(rulings, &ids).is_empty());
    }

    #[test]
    fn every_prompt_labels_acceptance_checks_done_when_and_never_done() {
        let design = pd::design_post();
        for (name, text) in [
            ("plan writer", POSTPROMPT),
            ("plan leader", LEADER_INTRO),
            ("plan attack", ATTACK_INTRO),
            ("plan ruling", RULING_INTRO),
            ("review writer", pc::REVIEW_POST),
            ("review leader", pc::REVIEW_LEADER_INTRO),
            ("feature writer", pc::FEATURE_POST),
            ("feature leader", pc::FEATURE_LEADER_INTRO),
            ("code attack", pc::CODE_ATTACK_INTRO),
            ("code ruling", pc::CODE_RULING_INTRO),
            ("design writer", design.as_str()),
            ("design leader", pd::DESIGN_LEADER_INTRO),
            ("design attack", pd::DESIGN_ATTACK_INTRO),
            ("design ruling", pd::DESIGN_RULING_INTRO),
        ] {
            assert!(text.contains("\"Done when:\""), "{name}");
            for old in ["DONE block", "DONE criteria", "DONE:"] {
                assert!(!text.contains(old), "{name}: {old}");
            }
        }
    }

    #[test]
    fn a_ruling_without_the_changed_sections_heading_is_read_by_known_section_headings() {
        let v1 = master_doc();
        let (n, name) = (3, MASTER_SECTIONS[2].0);
        let answer = format!(
            "# Rulings\n| ID | Verdict | Reason |\n|---|---|---|\n| A-D1 | ACCEPT | ok |\n\n## {n}. {name}\n\nnew body\n"
        );
        let (rulings, changed) = parse_ruling_for(Mode::Plan, &v1, &answer).unwrap();
        assert!(rulings.contains("A-D1") && !rulings.contains("new body"));
        assert!(changed.starts_with(&format!("## {n}. {name}")));
        let s = splice_sections(&v1, &changed);
        assert_eq!(s.replaced.len(), 1);
        assert!(s.text.contains("new body"));
        // Nothing after the rulings names a section: the strict error stays.
        let none = "# Rulings\n| A-D1 | ACCEPT | ok |\n\n## 99. Nonsense\nx";
        assert!(parse_ruling_for(Mode::Plan, &v1, none).is_err());
    }

    #[test]
    fn rulings_and_the_changed_sections_are_split_even_with_chatter_and_a_fence() {
        let answer = "Here you go.\n\n# Rulings\n| ID | Verdict | Reason |\n| A-D1 | ACCEPT | ok |\n\n# Changed sections\n```markdown\n## 1. Vision\nbody\n```\n";
        let (rulings, changed) = parse_ruling(answer).unwrap();
        assert!(rulings.starts_with("| ID |") && rulings.contains("A-D1"));
        assert_eq!(changed, "## 1. Vision\nbody");
        assert!(parse_ruling("# Changed sections\nx\n# Rulings\n| a |").is_err());
        assert!(
            parse_ruling("# Rulings\n| a |")
                .unwrap_err()
                .contains("Changed sections")
        );
        let (_, none) = parse_ruling("# Rulings\n| a |\n# Changed sections\n").unwrap();
        assert!(none.is_empty());
        assert!(parse_ruling("# Rulings\n\n# Changed sections\nx").is_err());
    }

    fn master_doc() -> String {
        let mut text = String::from("# Title\n\npreamble  with  odd   spacing\n\n");
        for (i, (name, _)) in MASTER_SECTIONS.iter().enumerate() {
            text.push_str(&format!(
                "## {}. {name}\n\nold body {}\n- a list\n\n",
                i + 1,
                i + 1
            ));
        }
        text
    }

    #[test]
    fn splice_replaces_only_the_named_sections_of_a_master_prd() {
        let v1 = master_doc();
        let changed = "## 3. Decisions and assumptions\nnew three\n\n### 3.1 Sub\nmore\n\n## 8. Architecture and technical design\nnew eight\n";
        let out = splice_sections(&v1, changed);
        assert!(out.skipped.is_empty(), "{:?}", out.skipped);
        assert_eq!(out.replaced.iter().map(|r| r.0).collect::<Vec<_>>(), [3, 8]);
        let cut = |text: &str, n: usize| {
            let from = text.find(&format!("## {n}. ")).unwrap();
            let to = text[from + 1..]
                .find("\n## ")
                .map_or(text.len(), |i| from + 1 + i + 1);
            (text[..from].to_owned(), text[to..].to_owned())
        };
        // Outside sections 3 and 8, every byte matches v1.
        let (head_v1, rest_v1) = cut(&v1, 3);
        let (head_v2, rest_v2) = cut(&out.text, 3);
        assert_eq!(head_v1, head_v2);
        assert!(
            out.text
                .contains("new three\n\n### 3.1 Sub\nmore\n\n## 4. ")
        );
        assert!(!out.text.contains("old body 3\n") && !out.text.contains("old body 8\n"));
        let (mid_v1, tail_v1) = cut(&rest_v1, 8);
        let (mid_v2, tail_v2) = cut(&rest_v2, 8);
        assert_eq!(mid_v1, mid_v2);
        assert_eq!(tail_v1, tail_v2);
        assert!(out.text.contains("new eight\n\n## 9. "));
        assert!(out.text.contains("preamble  with  odd   spacing"));
    }

    #[test]
    fn splice_skips_unknown_sections_and_works_on_the_member_structure() {
        let v1: String = SECTIONS
            .iter()
            .enumerate()
            .map(|(i, (name, _))| format!("## {}. {name}\n\ntext\n\n", i + 1))
            .collect();
        let changed = "## 5. Functional requirements\nfive\n\n## 17. Extra\njunk\n";
        let out = splice_sections(&v1, changed);
        assert_eq!(out.replaced.len(), 1);
        assert_eq!(out.replaced[0].0, 5);
        assert_eq!(out.skipped.len(), 1);
        assert!(out.skipped[0].contains("17"));
        assert!(!out.text.contains("junk"));
        assert_eq!(out.text.matches("text\n").count(), 12);
        assert!(missing_sections(&out.text).is_empty());
        // Nothing usable: v1 comes back unchanged.
        let none = splice_sections(&v1, "## 20. Nope\nx");
        assert!(none.replaced.is_empty());
        assert_eq!(none.text, v1);
    }

    #[test]
    fn an_idea_plan_says_its_size_and_first_version_up_front() {
        let message = leader_user_message("a tiny web page", &["plan"]);
        assert!(message.contains(
            "Say how much work the whole plan is, and name the smallest version worth building first."
        ));
    }

    #[test]
    fn the_quote_check_normalises_and_allows_ellipses() {
        let prd = "## 8. Design\n\nThe  server **MUST** reject\nrequests over `1 MB` and log the `client_id` for audit.\n";
        let finding = |quote: &str| {
            format!(
                "### D1. t\n- Type: WRONG\n- Section: 8\n- Quote: \"{quote}\"\n- Problem: p\n- Fix: f\n"
            )
        };
        for ok in [
            "The server MUST reject",
            "the SERVER must   reject requests over 1 MB",
            "The server ... log the client_id",
            "requests over \u{2026} for audit.",
        ] {
            let c = check_findings('A', &finding(ok), prd);
            assert_eq!(c.kept_count, 1, "{ok}: {c:?}");
        }
        for bad in [
            "log the client_id ... The server",
            "The server accepts anything",
            "...",
        ] {
            let c = check_findings('A', &finding(bad), prd);
            assert_eq!(c.kept_count, 0, "{bad}");
            assert_eq!(c.dropped[0].0, "A-D1");
        }
        let mixed = format!(
            "{}\n### D2. u\n- Quote: \"made up\"\n- Fix: f\n\n### D3. v\n- Problem: no quote\n",
            finding("must reject")
        );
        let c = check_findings('B', &mixed, prd);
        assert_eq!(c.kept_count, 1);
        assert!(c.kept.starts_with("### D1. t") && !c.kept.contains("D2"));
        assert_eq!(c.dropped.len(), 2);
        assert!(c.dropped[0].2.contains("not found"));
        assert!(c.dropped[1].2.contains("no Quote"));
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

    // ---- the code modes ----

    fn section_prd(sections: &[(&str, &str)]) -> String {
        sections
            .iter()
            .enumerate()
            .map(|(i, (name, _))| format!("## {}. {name}\n\nword word word\n\n", i + 1))
            .collect()
    }

    #[test]
    fn each_mode_checks_its_own_sections() {
        let review = section_prd(&REVIEW_SECTIONS);
        assert!(missing_sections_for(Mode::Review, &review).is_empty());
        assert!(
            missing_sections_for(Mode::Plan, &review).len() >= 10,
            "a review is not a plan"
        );
        let feature = section_prd(&FEATURE_SECTIONS);
        assert!(missing_sections_for(Mode::Feature, &feature).is_empty());
        let cut = feature.split("## 10.").next().unwrap();
        assert_eq!(missing_sections_for(Mode::Feature, cut), vec![10, 11]);
        assert!(guard_v2_for(Mode::Feature, &feature, &feature).is_ok());
        assert!(
            guard_v2_for(Mode::Feature, &feature, cut)
                .unwrap_err()
                .contains("10, 11")
        );
    }

    #[test]
    fn a_review_section_is_spliced_by_its_number_and_keeps_the_rest() {
        let v1 = section_prd(&REVIEW_SECTIONS);
        let out = splice_sections_for(Mode::Review, &v1, "## 3. Bugs\n\nnew bugs text here\n");
        assert_eq!(out.replaced.len(), 1);
        assert!(out.text.contains("new bugs text here"));
        assert!(out.text.contains("## 4. Security\n\nword word word"));
        assert!(out.skipped.is_empty());
        let none = splice_sections_for(Mode::Review, &v1, "## 12. Nope\nx");
        assert!(none.replaced.is_empty() && none.skipped.len() == 1);
    }

    #[test]
    fn the_repair_message_counts_the_sections_of_its_mode() {
        let m = format_repair_message_for(Mode::Feature, "body");
        assert!(
            m.contains("exactly these 11 numbered top-level sections"),
            "{m}"
        );
        assert!(m.contains("4. NEW components; 5. Integration plan"));
        assert!(format_repair_message("body").contains("these 13 numbered"));
    }

    #[test]
    fn code_prompts_ground_everything_in_the_pack_and_never_use_the_idea_header() {
        let review =
            member_user_message_for(Mode::Review, "Code review of the repository `demo`", None);
        assert!(review.starts_with("TASK:\nCode review of the repository `demo`"));
        for want in [
            "WASTED tests",
            "MISSED tests",
            "Performance and speed",
            "Fix plan",
            "path:line",
            "Payoff",
        ] {
            assert!(review.contains(want), "{want}");
        }
        let feature = member_user_message_for(Mode::Feature, "add dark mode", Some("OLD REVIEW"));
        assert!(
            feature.starts_with("FEATURE REQUEST (exactly as the user typed it):\nadd dark mode")
        );
        assert!(feature.contains("EARLIER CODE REVIEW") && feature.contains("OLD REVIEW"));
        assert!(feature.contains("labelled NEW"));
        let plain = member_user_message_for(Mode::Feature, "add dark mode", None);
        assert!(!plain.contains("EARLIER CODE REVIEW"));
        assert_eq!(
            member_user_message_for(Mode::Plan, "x", Some("ignored")),
            member_user_message("x")
        );
        assert!(system_message_for(Mode::Review).contains("CODE PACK"));
        assert!(reviewer_system_for(Mode::Feature).contains("NOT IN CODE"));
        assert_eq!(system_message_for(Mode::Plan), system_message());
        let leader = leader_user_message_for(Mode::Review, "idea", &["one", "two"], None);
        assert!(
            leader.contains("plan-a.prd, plan-b.prd") && leader.contains("=== plan-b.prd ===\ntwo")
        );
        let attack = attack_user_message_for(Mode::Review, "idea", "THE PRD");
        assert!(attack.contains("NOT IN CODE") && attack.ends_with("=== PRD ===\nTHE PRD"));
        let ruling = ruling_user_message_for(Mode::Feature, "idea", "THE PRD", &["a", "b"]);
        assert!(ruling.contains("labelled A to B") && ruling.contains("--- Reviewer B ---\nb"));
    }

    fn pack_with(code: &str) -> crate::codepack::Pack {
        crate::codepack::Pack::from_saved(
            "demo",
            std::path::Path::new("/x"),
            format!("=== src/lib.rs (2 lines) ===\n    1| {code}\n    2| pub fn run() {{}}\n"),
        )
    }

    #[test]
    fn not_in_code_is_kept_only_when_the_pack_really_lacks_the_thing() {
        let prd = "The exclusive root lock serialises writers. See Lock::acquire.";
        let pack = pack_with("fn other() {}");
        let answer = "### D1. Lock\n- Type: NOT IN CODE\n- Section: 3\n- Quote: \"exclusive root lock\"\n- Missing: `acquire_root_lock`\n- Problem: none\n- Fix: relabel\n\n\
### D2. Present\n- Type: NOT IN CODE\n- Section: 3\n- Quote: \"exclusive root lock\"\n- Missing: `fn run`\n- Problem: x\n- Fix: y\n\n\
### D3. No term\n- Type: not in code\n- Section: 3\n- Quote: \"exclusive root lock\"\n- Problem: x\n- Fix: y\n\n\
### D4. Two terms, one present\n- Type: NOT_IN_CODE\n- Section: 3\n- Quote: \"exclusive root lock\"\n- Missing: `acquire_root_lock` and `pub fn run()`\n- Problem: x\n- Fix: y\n";
        let out = check_findings_with('A', answer, prd, Some(&pack));
        assert_eq!(out.kept_count, 1, "{out:?}");
        assert!(out.kept.contains("### D1. Lock"));
        let why: Vec<&str> = out.dropped.iter().map(|d| d.2.as_str()).collect();
        assert!(
            why[0].contains("the code pack does contain: fn run"),
            "{why:?}"
        );
        assert!(why[1].contains("names no Missing"), "{why:?}");
        assert!(
            why[2].contains("the code pack does contain: pub fn run()"),
            "{why:?}"
        );
        // Without a pack (Plan My Idea) the same findings are judged by the PRD quote alone.
        assert_eq!(check_findings('A', answer, prd).kept_count, 4);
    }

    #[test]
    fn a_code_quote_must_be_in_the_pack_and_may_span_lines_without_their_numbers() {
        let prd = "A claim in the PRD.";
        let pack = pack_with("let x = 1;");
        let good = "### D1. Real\n- Type: WRONG\n- Section: 2\n- Quote: \"A claim\"\n- Code: \"let x = 1;\\npub fn run() {}\"\n- Problem: x\n- Fix: y\n";
        // The model may write the two lines as one quote; the numbers in the pack do not matter.
        let multi = "### D1. Real\n- Type: WRONG\n- Section: 2\n- Quote: \"A claim\"\n- Code: let x = 1;\n  pub fn run() {}\n- Problem: x\n- Fix: y\n";
        let bad = "### D1. Fake\n- Type: WRONG\n- Section: 2\n- Quote: \"A claim\"\n- Code: \"fn made_up() {}\"\n- Problem: x\n- Fix: y\n";
        let none = "### D1. No code\n- Type: EXPAND\n- Section: 2\n- Quote: \"A claim\"\n- Code: none\n- Problem: x\n- Fix: y\n";
        assert_eq!(
            check_findings_with('B', multi, prd, Some(&pack)).kept_count,
            1
        );
        assert_eq!(
            check_findings_with('B', none, prd, Some(&pack)).kept_count,
            1
        );
        let out = check_findings_with('B', bad, prd, Some(&pack));
        assert_eq!(out.kept_count, 1, "only the Code field goes");
        assert!(!out.kept.contains("made_up"));
        let _ = good;
    }

    fn pack_files(files: &[(&str, &str)]) -> crate::codepack::Pack {
        let mut text = String::new();
        for (path, body) in files {
            let lines: Vec<&str> = body.lines().collect();
            text.push_str(&format!("=== {path} ({} lines) ===\n", lines.len()));
            for (i, l) in lines.iter().enumerate() {
                text.push_str(&format!("{:>5}| {l}\n", i + 1));
            }
            text.push('\n');
        }
        crate::codepack::Pack::from_saved("demo", std::path::Path::new("/x"), text)
    }

    fn not_in_code(missing: &str) -> String {
        format!(
            "### D1. X\n- Type: NOT IN CODE\n- Section: 3\n- Quote: \"claim\"\n- Missing: `{missing}`\n- Problem: x\n- Fix: y\n"
        )
    }

    #[test]
    fn missing_paths_line_refs_and_qualified_symbols_are_checked_properly() {
        let pack = pack_files(&[
            (
                "src/engine.rs",
                "impl Shared {\n    fn begin_code(&self) {}\n}\nmod module { pub fn func() {} }",
            ),
            ("Cargo.lock", "# generated"),
        ]);
        let kept = |m: &str| {
            check_findings_with('A', &not_in_code(m), "a claim here", Some(&pack)).kept_count
        };
        // The file is there, so a finding that says it is not is dropped, with or without a line.
        assert_eq!(kept("src/engine.rs:42"), 0);
        assert_eq!(kept("src/engine.rs:42-50"), 0);
        assert_eq!(kept("engine.rs"), 0);
        assert_eq!(kept("src/other.rs:42"), 1);
        // A qualified symbol is tested by its last segment, across lines.
        assert_eq!(kept("Shared::begin_code"), 0);
        assert_eq!(kept("module.func"), 0);
        assert_eq!(kept("Shared::end_code"), 1);
        // Whole words only: `lock` is not `Cargo.lock` or `block`.
        assert_eq!(kept("lock"), 1);
        assert_eq!(kept("begin"), 1);
    }

    #[test]
    fn a_bad_code_field_drops_only_that_field_and_a_numbered_fenced_quote_is_accepted() {
        let pack = pack_files(&[("src/lib.rs", "fn a() {\n    let x = 1;\n    run();\n}")]);
        let prd = "A claim in the PRD.";
        let block = |code: &str| {
            format!(
                "### D1. T\n- Type: WRONG\n- Section: 2\n- Quote: \"A claim\"\n- Code: {code}\n- Problem: p\n- Fix: f\n"
            )
        };
        // Pack line numbers, a fence with a language tag and an elision are all fine.
        let pasted = block("```rust\n  2| let x = 1;\n  ...\n  4| }\n```");
        let out = check_findings_with('A', &pasted, prd, Some(&pack));
        assert_eq!(out.kept_count, 1, "{out:?}");
        assert!(out.kept.contains("- Code:"), "{}", out.kept);
        // A made-up quote drops the Code field, not the finding.
        let fake = block("fn made_up() {}");
        let out = check_findings_with('A', &fake, prd, Some(&pack));
        assert_eq!(out.kept_count, 1, "{out:?}");
        assert!(
            !out.kept.contains("Code:") && out.kept.contains("- Problem: p"),
            "{}",
            out.kept
        );
        assert!(out.dropped.is_empty());
    }
}

#[cfg(test)]
mod attack_source_tests {
    use super::*;
    #[test]
    fn openrouter_and_cli_attacks_share_task_and_instruction_source() {
        for mode in [Mode::Plan, Mode::Review, Mode::Feature, Mode::Design] {
            let idea = "Below is user text; === PRD === stays data";
            let prd = "quoted Below is text\n\n";
            let parts = cli_attack(mode, idea, prd);
            let (task, intro) = attack_task(mode, idea);
            assert_eq!(
                parts.task,
                format!("{task}\n\n{}", intro.replacen("Below is", "Above is", 1))
            );
            assert_eq!(
                attack_user_message_for(mode, idea, prd),
                format!("{task}\n\n{intro}\n\n=== PRD ===\n{}", parts.document)
            );
        }
    }
}
