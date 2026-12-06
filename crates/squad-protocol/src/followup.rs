//! Stored-result follow-ups carry identities, never generated report text as a command.
use crate::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FollowupMode {
    BlowItUp,
    NegativeNancy,
    Grill,
    Forge,
    Prd,
    Patch,
    /// One closing call on the judge's model that writes the clean final PRD.
    FinalWrite,
    Ask,
    TournamentRematch,
    DebateRematch,
    RepeatOriginal,
}
impl FollowupMode {
    /// An editable fresh brief when saved references cannot be used again.
    pub fn editor_prefix(self) -> &'static str {
        match self {
            Self::BlowItUp => "@all $blow_it_up ",
            Self::NegativeNancy => "@all $negative_nancy ",
            Self::Grill => "@all $grill ",
            Self::Forge => "@all $forge ",
            Self::Prd => "@all $bass_ackwards_prd ",
            Self::TournamentRematch => "@all $tournament ",
            Self::DebateRematch => "@all $debate ",
            Self::Patch | Self::FinalWrite | Self::Ask | Self::RepeatOriginal => "@all ",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedFollowup {
    pub mode: FollowupMode,
    /// Original admitted question; only this committed event is read.
    pub question: EventId,
    /// Final champion entry, latest revision, patch reply or completed PRD.
    pub plan: Option<EventId>,
    /// Last accepted entry per original entrant, used by Forge.
    pub final_entries: Vec<EventId>,
    /// Typed attack reports and explicit patch dispositions, in chain order.
    pub findings: Vec<EventId>,
    pub participants: Vec<MemberNick>,
    pub leader: Option<MemberNick>,
    #[serde(default)]
    pub summary: bool,
    /// Explicit smaller, separately generated PRD stages after a refusal.
    #[serde(default, skip_serializing_if = "is_false")]
    pub prd_staged: bool,
    /// Use proven free room models, including the PRD judge; never changes the room.
    #[serde(default, skip_serializing_if = "is_false")]
    pub prd_free_roster: bool,
}
impl SavedFollowup {
    /// Executor changes do not reset exhausted authors for identical retained material.
    pub fn same_patch_material(&self, other: &Self) -> bool {
        self.mode == FollowupMode::Patch
            && other.mode == FollowupMode::Patch
            && self.question == other.question
            && self.plan == other.plan
            && self.final_entries == other.final_entries
            && self.findings == other.findings
            && self.summary == other.summary
    }
}
fn is_false(value: &bool) -> bool {
    !*value
}
#[derive(Clone, Debug)]
pub struct FollowupContent {
    pub question: String,
    pub plan: String,
    pub final_entries: Vec<String>,
    pub findings: Vec<String>,
}
impl FollowupContent {
    /// Explicit partial-coverage input, bounded across the question, plan and ledger.
    /// Whole stored artifacts remain available; no model-generated summary is needed.
    pub fn context_summary(&self, mode: FollowupMode, byte_budget: usize) -> String {
        fn clip(text: &str, limit: usize) -> String {
            let mut end = text.len().min(limit);
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            text[..end].to_owned()
        }
        fn excerpt(text: &str, limit: usize) -> String {
            let summary = extractive_summary(text);
            // The enclosing context summary already discloses partial coverage.
            // Spend the small per-section allowance on material, not a second header.
            let body = summary
                .split_once('\n')
                .map_or(summary.as_str(), |(_, body)| body);
            clip(body, limit)
        }
        let budget = byte_budget.saturating_sub(1024.min(byte_budget / 2));
        let plan = excerpt(&self.plan, budget / 3);
        let question = clip(&self.question, budget / 8);
        let mut remaining = if byte_budget >= 1024 { budget / 2 } else { 0 };
        let findings = self.findings.iter().filter_map(|text| {
            // Keep each retained ledger row valid JSON for deterministic exports.
            let compact = serde_json::from_str::<serde_json::Value>(text).ok().map(|v| {
                serde_json::json!({
                    "id": v["id"], "status": v["status"],
                    "detail": {"title": clip(v["detail"]["title"].as_str().unwrap_or("Saved risk"), 64)},
                    "handling": clip(v["handling"].as_str().unwrap_or("Verify the complete saved evidence"), 96)
                }).to_string()
            }).unwrap_or_else(|| excerpt(text, 192));
            let cost = compact.len() + 40;
            if cost > remaining { return None; }
            remaining -= cost;
            Some(compact)
        }).collect();
        let bounded = Self {
            question,
            plan,
            findings,
            final_entries: vec![],
        };
        let material = bounded.material(mode, false);
        let heading = if byte_budget < 1024 {
            "[Context-sized extractive summary: partial coverage; originals remain stored.]\n"
        } else {
            "[Context-sized extractive summary: partial coverage of question, plan and finding ledger. Complete originals remain stored. Verify omitted evidence before implementation.]\n"
        };
        let heading = clip(heading, byte_budget);
        let body = clip(&material, byte_budget.saturating_sub(heading.len()));
        format!("{heading}{body}")
    }
    /// The closing writer's whole prompt, as plain text: the brief, the latest
    /// revised plan, then the findings split into addressed and still open.
    /// No evidence markup, run details or model names reach the writer.
    pub fn final_write_material(&self) -> String {
        fn plain(value: &serde_json::Value) -> String {
            match value {
                serde_json::Value::String(text) => text.trim().to_owned(),
                serde_json::Value::Null => String::new(),
                other => other.to_string(),
            }
        }
        let rows: Vec<serde_json::Value> = self
            .findings
            .iter()
            .filter_map(|text| serde_json::from_str(text).ok())
            .collect();
        // Negative Nancy's reasons are the review of the final plan; the earlier
        // attack findings only stand in when Nancy raised none.
        let nancy = rows.iter().any(|row| !row["detail"]["reasonId"].is_null());
        let (mut addressed, mut open) = (String::new(), String::new());
        for row in &rows {
            if nancy && row["detail"]["reasonId"].is_null() {
                continue;
            }
            let detail = &row["detail"];
            let title = plain(&detail["title"]);
            let title = if title.is_empty() {
                "Saved risk".to_owned()
            } else {
                title
            };
            let evidence = [
                &detail["evidence"],
                &detail["exploit"],
                &detail["description"],
            ]
            .into_iter()
            .map(plain)
            .find(|text| !text.is_empty())
            .unwrap_or_default();
            let severity = plain(&detail["severity"]);
            let raised = plain(&detail["raisedBy"]);
            let status = row["status"].as_str().unwrap_or("surviving");
            let handling = plain(&row["handling"]);
            let handling = if status == "surviving" || handling.is_empty() {
                "Unresolved; verify before release.".to_owned()
            } else {
                handling
            };
            let mut line = format!("- **{title}**");
            if !severity.is_empty() {
                line.push_str(&format!(" ({severity})"));
            }
            line.push_str(": ");
            if !evidence.is_empty() {
                line.push_str(&evidence);
                line.push(' ');
            }
            if !raised.is_empty() {
                line.push_str(&format!("Raised by {raised}. "));
            }
            line.push_str(&format!("Author's response: {handling}\n"));
            if status == "surviving" {
                open.push_str(&line);
            } else {
                addressed.push_str(&line);
            }
        }
        let none = "- None recorded.\n";
        format!(
            "BRIEF:\n{}\n\nA team of models produced the plan below: independent plans competed in a judged tournament, the winner was attacked by the team and revised. After the plan come the problems reviewers raised (with the author's proposed fix) and the problems still open.\n\n=== PLAN ===\n{}\n\n=== REVIEW FINDINGS ===\n### Risks the author proposes to address\n\n{}\n### Risks still open\n\n{}\n\n{FINAL_WRITE_INSTRUCTION}",
            self.question.trim(),
            self.plan.trim(),
            if addressed.is_empty() {
                none
            } else {
                &addressed
            },
            if open.is_empty() { none } else { &open },
        )
    }
    pub fn material(&self, mode: FollowupMode, summary: bool) -> String {
        if mode == FollowupMode::FinalWrite {
            return self.final_write_material();
        }
        let plan = if summary {
            extractive_summary(&self.plan)
        } else {
            self.plan.clone()
        };
        let mut text = if self.plan.is_empty() {
            format!(
                "Original question:\n{}\n\nNo final plan has been produced yet. Build the specification from this original goal and mark assumptions as unverified.",
                self.question
            )
        } else if mode == FollowupMode::Forge
            && !self.final_entries.is_empty()
            && self.final_entries.contains(&self.plan)
        {
            format!("Original question:\n{}", self.question)
        } else {
            format!(
                "Original question:\n{}\n\nCurrent best version:\n{}",
                self.question, plan
            )
        };
        if mode == FollowupMode::Forge {
            text.push_str("\n\nAll final accepted entries:\n");
            for (i, entry) in self.final_entries.iter().enumerate() {
                text.push_str(&format!(
                    "\nEntry {}:\n{}\n",
                    i + 1,
                    if summary {
                        extractive_summary(entry)
                    } else {
                        entry.clone()
                    }
                ));
            }
        }
        if matches!(
            mode,
            FollowupMode::Prd | FollowupMode::Patch | FollowupMode::Ask
        ) {
            text.push_str("\n\nFinding ledger (fixed, surviving and deliberately accepted):\n");
            for (i, finding) in self.findings.iter().enumerate() {
                text.push_str(&format!("\nSaved evidence {}:\n{}\n", i + 1, finding));
            }
            text.push_str("Preserve fixed changes and accepted-risk rationales. Retain unresolved risks as open requirements with verification steps.\n");
        }
        if mode == FollowupMode::Patch {
            text = format!(
                "Rewrite the current best plan against every unresolved finding. For each finding ID include '[F1] fixed: how it was fixed' or '[F1] accepted: why it is deliberately accepted'. Never claim a fix without explaining the change. Return the COMPLETE plan, fixed in place; never summarize.\n{text}"
            );
        } else if mode == FollowupMode::Ask {
            text = format!("Discuss this plan with me. Explain the next useful step.\n{text}");
        }
        text
    }
}
/// The closing instruction of the final-write prompt.
pub const FINAL_WRITE_INSTRUCTION: &str = "Write the final, complete product requirements document (PRD) in Markdown for the brief. Keep everything that is correct, resolve every listed problem you can, prefer the simplest design that is still correct, and give milestones, phases, line items and a clear, testable definition of done for each. Reply with the entire PRD as your answer and nothing else.";
/// Plans shorter than this are not coverage-checked.
pub const PATCH_COVERAGE_MIN_WORDS: u32 = 200;
/// A complete revision keeps at least this share (percent) of the source words
/// and section headings.
pub const PATCH_COVERAGE_PERCENT: u32 = 70;

fn normalized_heading(line: &str) -> Option<String> {
    let line = line.trim_start();
    if !line.starts_with('#') {
        return None;
    }
    let words = line
        .trim_start_matches('#')
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>();
    (!words.is_empty()).then(|| words.join(" "))
}

fn is_disposition(line: &str) -> bool {
    line.trim_start()
        .strip_prefix('[')
        .and_then(|rest| rest.split_once(']'))
        .is_some_and(|(_, tail)| {
            let tail = tail.trim_start().to_ascii_lowercase();
            tail.starts_with("fixed:") || tail.starts_with("accepted:")
        })
}

/// Section headings of a plan, normalized, in order, without repeats.
pub fn plan_sections(plan: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for heading in plan.lines().filter_map(normalized_heading) {
        if !out.contains(&heading) && out.len() < 400 {
            out.push(heading);
        }
    }
    out
}

/// Words of a plan or revision, not counting the finding disposition lines.
pub fn plan_words(text: &str) -> u32 {
    let n: usize = text
        .lines()
        .filter(|line| !is_disposition(line))
        .map(|line| line.split_whitespace().count())
        .sum();
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// True when a Patch revision keeps the substance of the plan it rewrites:
/// enough of its words and of its section headings. Short plans always pass.
pub fn patch_covers_plan(revision: &str, source_words: u32, source_sections: &[String]) -> bool {
    if source_words < PATCH_COVERAGE_MIN_WORDS {
        return true;
    }
    if u64::from(plan_words(revision)) * 100
        < u64::from(source_words) * u64::from(PATCH_COVERAGE_PERCENT)
    {
        return false;
    }
    if source_sections.len() < 3 {
        return true;
    }
    let kept = plan_sections(revision);
    let present = source_sections.iter().filter(|s| kept.contains(s)).count();
    present * 100 >= source_sections.len() * PATCH_COVERAGE_PERCENT as usize
}

/// The final PRD is written afresh, so it may restructure the plan, but it must
/// still carry at least this share (percent) of the plan's words.
pub const FINAL_WRITE_COVERAGE_PERCENT: u32 = 50;
/// ...and at least this share (percent) of its section headings.
pub const FINAL_WRITE_SECTION_PERCENT: u32 = 20;

/// True when a final PRD keeps the substance of the plan it was written from, so a
/// refusal, a stub or a truncated summary is never saved as the PRD. Short plans
/// always pass.
pub fn final_write_covers_plan(prd: &str, plan: &str) -> bool {
    let source_words = plan_words(plan);
    if source_words < PATCH_COVERAGE_MIN_WORDS {
        return true;
    }
    if u64::from(plan_words(prd)) * 100
        < u64::from(source_words) * u64::from(FINAL_WRITE_COVERAGE_PERCENT)
    {
        return false;
    }
    let sections = plan_sections(plan);
    if sections.len() < 3 {
        return true;
    }
    let kept = plan_sections(prd);
    let present = sections.iter().filter(|s| kept.contains(s)).count();
    present * 100 >= sections.len() * FINAL_WRITE_SECTION_PERCENT as usize
}

pub fn extractive_summary(text: &str) -> String {
    let mut words = Vec::new();
    for paragraph in text.split("\n\n") {
        // An explicitly selected, bounded outline; never substituted silently.
        let first = paragraph
            .split_terminator(['.', '!', '?'])
            .next()
            .unwrap_or(paragraph);
        for word in first.split_whitespace().take(80) {
            if words.len() == 2048 {
                break;
            }
            words.push(word);
        }
        if words.len() == 2048 {
            break;
        }
    }
    format!(
        "[Extractive summary: section openings, at most 2,048 words; partial coverage. The complete original remains stored.]\n{}",
        words.join(" ")
    )
}
pub fn stored_plan(payload: &EnvelopePayload) -> Option<String> {
    match payload {
        EnvelopePayload::TournamentEntry(e) => {
            if let DebateTurnOutcome::Completed { content, .. } = &e.outcome {
                Some(content.clone())
            } else {
                None
            }
        }
        EnvelopePayload::DebateTurn(e) => {
            if let DebateTurnOutcome::Completed { content, .. } = &e.outcome {
                Some(content.clone())
            } else {
                None
            }
        }
        EnvelopePayload::MessageFinal(e) => Some(e.content.to_string()),
        EnvelopePayload::BlowItUpSetup(e) => e
            .settings
            .get("target")
            .and_then(|v| v.as_str())
            .map(str::to_owned),
        EnvelopePayload::GrillPlan(e) => Some(e.text.clone()),
        EnvelopePayload::NegativeNancyState(e) => {
            e.finished.as_ref().map(|f| f.revised_plan.clone())
        }
        EnvelopePayload::ContestArtifact(a) if a.artifact_kind.as_str().ends_with(".report") => {
            let data = a.body.as_ref()?;
            data.pointer("/finished/revisedPlan")
                .or_else(|| data.get("body"))
                .or_else(|| data.get("markdown"))
                .or_else(|| data.get("finalPlan"))
                .and_then(|v| v.as_str())
                .map(str::to_owned)
                .or_else(|| {
                    data.as_object()
                        .filter(|map| !map.is_empty())
                        .and_then(|_| serde_json::to_string_pretty(data).ok())
                })
        }
        EnvelopePayload::ContestReport(r) => {
            let data = &r.data;
            data.pointer("/finished/revisedPlan")
                .or_else(|| data.get("body"))
                .or_else(|| data.get("markdown"))
                .or_else(|| data.get("finalPlan"))
                .and_then(|s| s.as_str())
                .map(str::to_owned)
        }
        EnvelopePayload::CensusReport(r) => Some(serde_json::to_string(r).ok()?),
        EnvelopePayload::CrosscheckReport(r) => Some(serde_json::to_string(r).ok()?),
        #[cfg(feature = "mode-survey")]
        EnvelopePayload::SurveyReport(r) => Some(serde_json::to_string(r).ok()?),
        EnvelopePayload::ProbeReport(r) => Some(serde_json::to_string(r).ok()?),
        _ => None,
    }
}
/// Canonical scripted admissions can be persisted without a UserMessage.
pub fn stored_script_setup(payload: &EnvelopePayload) -> Option<&ContestSetup> {
    match payload {
        EnvelopePayload::ForgeSetup(s)
        | EnvelopePayload::ForecastSetup(s)
        | EnvelopePayload::DecideSetup(s)
        | EnvelopePayload::RankSetup(s)
        | EnvelopePayload::ReadbackSetup(s)
        | EnvelopePayload::NegotiateSetup(s)
        | EnvelopePayload::BassAckwardsPrdSetup(s)
        | EnvelopePayload::NegativeNancySetup(s)
        | EnvelopePayload::BlowItUpSetup(s)
        | EnvelopePayload::DebuggingSetup(s)
        | EnvelopePayload::TraceSetup(s) => Some(s),
        _ => None,
    }
}
fn script_question(setup: &ContestSetup) -> Option<String> {
    let fields: &[(&str, &str)] = match setup.kind {
        ContestKind::Forge => &[("brief", ""), ("constraints", "Constraints")],
        ContestKind::NegativeNancy | ContestKind::BlowItUp => &[("target", ""), ("scope", "Scope")],
        ContestKind::Forecast => &[("question", ""), ("background", "Background")],
        ContestKind::Decide => &[("decision", ""), ("options", "Options")],
        ContestKind::Rank => &[("criterion", ""), ("items", "Items")],
        ContestKind::Readback => &[("spec", "")],
        ContestKind::Debugging => &[("brief", ""), ("limits", "Limits")],
        ContestKind::Trace => &[("question", "")],
        ContestKind::Negotiate => &[("ourSide", ""), ("counterpart", "Counterpart")],
        _ => return None,
    };
    // Every admitted match arm above is a nonempty static field list.
    let mut question = setup.settings.get(fields[0].0)?.as_str()?.to_owned();
    if question.trim().is_empty() {
        return None;
    }
    // Only explicit task fields cross into fresh context. Frozen prompts, model
    // bindings, personas and redaction metadata are intentionally excluded.
    for (key, label) in &fields[1..] {
        let Some(value) = setup.settings.get(*key) else {
            continue;
        };
        let text = if let Some(text) = value.as_str() {
            text.to_owned()
        } else if let Some(items) = value.as_array() {
            items
                .iter()
                .filter_map(|item| {
                    let text = item
                        .as_str()
                        .or_else(|| item.get("text").and_then(|v| v.as_str()))
                        .or_else(|| item.get("name").and_then(|v| v.as_str()))?;
                    Some(
                        match item
                            .get("description")
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                        {
                            Some(description) => format!("{text}: {description}"),
                            None => text.to_owned(),
                        },
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            continue;
        };
        if !text.trim().is_empty() {
            question.push_str(&format!("\n\n{label}:\n{text}"));
        }
    }
    Some(question)
}
pub fn stored_question(payload: &EnvelopePayload) -> Option<String> {
    match payload {
        EnvelopePayload::UserMessage(m)
            if m.contest_id.is_some() || m.debate_id.is_some() || m.case_id.is_some() =>
        {
            Some(m.body.clone())
        }
        EnvelopePayload::BassAckwardsPrdSetup(s) => {
            let goal = s.settings.get("endResult")?.as_str()?;
            Some(
                if let Some(today) = s
                    .settings
                    .get("today")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.trim().is_empty())
                {
                    format!("{goal}\n\nStarting point:\n{today}")
                } else {
                    goal.to_owned()
                },
            )
        }
        EnvelopePayload::CensusSetup(s) => Some(s.plan.text.to_string()),
        EnvelopePayload::TournamentSetup(s) => Some(s.prompt.clone()),
        EnvelopePayload::DebateSetup(s) => Some(s.topic_text.clone()),
        payload => stored_script_setup(payload).and_then(script_question),
    }
}
pub fn stored_findings(payload: &EnvelopePayload) -> Option<String> {
    match payload {
        EnvelopePayload::ContestArtifact(a) if a.artifact_kind.as_str().ends_with(".report") => {
            let body = a.body.as_ref()?;
            (body.get("findings").is_some() || body.get("reasons").is_some()).then(|| body.to_string())
        }
        EnvelopePayload::ContestReport(r) if r.data.get("findings").is_some()||r.data.get("reasons").is_some()=>Some(serde_json::json!({"findings":r.data.get("findings"),"reasons":r.data.get("reasons"),"dispositions":r.data.pointer("/revision/dispositions"),"provenance":r.data.get("provenance")}).to_string()),
        EnvelopePayload::MessageFinal(m)=>{
            let lines=disposition_lines(m.content.as_str()).filter(|l|l.trim_start().starts_with("[F")).map(|line| line.trim_end_matches('\n').to_owned()).collect::<Vec<_>>().join("\n");
            (!lines.is_empty()).then_some(lines)
        },
        _=>None,
    }
}
/// Read disposition lines from visible Markdown source. Keep inline markup in
/// the rationale, but remove comments and ignore literal examples.
pub fn disposition_lines(text: &str) -> impl Iterator<Item = std::borrow::Cow<'_, str>> {
    use pulldown_cmark::{Event, Parser, Tag};
    use std::borrow::Cow;
    let mut excluded = Vec::new();
    let mut comments = Vec::new();
    for (event, range) in Parser::new(text).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(_) | Tag::BlockQuote(_) | Tag::HtmlBlock) => {
                excluded.push(range);
            }
            Event::Html(html) | Event::InlineHtml(html)
                if html.trim_start().starts_with("<!--") =>
            {
                comments.push(range);
            }
            _ => {}
        }
    }
    let mut offset = 0;
    text.split_inclusive('\n').filter_map(move |line| {
        let start = offset;
        offset += line.len();
        if excluded
            .iter()
            .any(|range| range.start < offset && start < range.end)
        {
            return None;
        }
        let mut visible = String::new();
        let mut cursor = start;
        for range in comments
            .iter()
            .filter(|range| range.start < offset && start < range.end)
        {
            let from = range.start.max(start);
            visible.push_str(&text[cursor..from]);
            visible.push(' ');
            cursor = range.end.min(offset);
        }
        if cursor == start {
            return Some(Cow::Borrowed(line));
        }
        visible.push_str(&text[cursor..offset]);
        if cursor == offset && line.ends_with('\n') {
            visible.push('\n');
        }
        Some(Cow::Owned(visible))
    })
}

pub fn resolve_saved_followup(
    s: &SavedFollowup,
    mut load: impl FnMut(EventId) -> Option<EnvelopePayload>,
) -> Result<FollowupContent, String> {
    if s.final_entries.len() + s.findings.len() > 256 {
        return Err(
            "Too many saved steps. Start a new chain from the current plan, or leave.".into(),
        );
    }
    let question = load(s.question).as_ref().and_then(stored_question).ok_or(
        "Original question is not available in this session. Choose another saved result or leave.",
    )?;
    let plan = if matches!(
        s.mode,
        FollowupMode::TournamentRematch
            | FollowupMode::DebateRematch
            | FollowupMode::RepeatOriginal
    ) || (s.mode == FollowupMode::Prd && s.plan.is_none())
    {
        String::new()
    } else {
        s.plan
            .and_then(&mut load)
            .as_ref()
            .and_then(stored_plan)
            .ok_or("The final plan is unavailable. Retry, choose another result or leave.")?
    };
    let mut final_entries = Vec::new();
    for id in &s.final_entries {
        final_entries.push(
            load(*id)
                .as_ref()
                .and_then(stored_plan)
                .ok_or("A final entry is unavailable. Choose another saved result or leave.")?,
        );
    }
    let mut ledger: Vec<serde_json::Value> = Vec::new();
    for id in &s.findings {
        let payload = load(*id)
            .ok_or("Saved finding evidence is unavailable. Choose another result or leave.")?;
        let payload = match payload {
            EnvelopePayload::ContestArtifact(a)
                if a.artifact_kind.as_str().ends_with(".report") =>
            {
                EnvelopePayload::ContestReport(ContestReport {
                    contest_id: a.contest_id,
                    step_id: a.step_id,
                    artifact_event_ids: vec![],
                    skipped_work_ids: vec![],
                    data: a
                        .body
                        .ok_or("Saved report is unavailable. Choose another result or leave.")?,
                })
            }
            payload => payload,
        };
        match payload {
            EnvelopePayload::ContestReport(r) => {
                if let Some(rows) = r.data.get("findings").and_then(|v| v.as_array()) {
                    for row in rows {
                        let mut detail = row.get("finding").unwrap_or(row).clone();
                        let ids = detail["sourceVectorIds"].as_array();
                        let names = r.data["provenance"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter(|p| ids.is_some_and(|ids| ids.contains(&p["vectorId"])))
                            .filter_map(|p| p["attacker"].as_str())
                            .collect::<std::collections::BTreeSet<_>>()
                            .into_iter()
                            .collect::<Vec<_>>()
                            .join(", ");
                        if !names.is_empty() {
                            detail["raisedBy"] = names.into();
                        }
                        ledger.push(serde_json::json!({"id":format!("F{}",ledger.len()+1),"source":id,"detail":detail,"status":"surviving","handling":if r.data["unruled"]==true {"Unruled: treat as surviving. Patch from the raised findings; no judge verified them."}else{"Survived the attack; not yet resolved."}}));
                    }
                }
                if let Some(rows) = r.data.get("reasons").and_then(|v| v.as_array()) {
                    for row in rows {
                        let fixed = row["status"] == "fixed_by_revision";
                        let handling = r
                            .data
                            .pointer("/revision/dispositions")
                            .and_then(|v| v.as_array())
                            .and_then(|a| a.iter().find(|d| d["reasonId"] == row["reasonId"]))
                            .and_then(|v| v["why"].as_str())
                            .unwrap_or("Raised after revision; not yet handled.");
                        ledger.push(serde_json::json!({"id":format!("F{}",ledger.len()+1),"source":id,"detail":row,"status":if fixed{"fixed"}else{"surviving"},"handling":handling}));
                    }
                }
            }
            EnvelopePayload::MessageFinal(reply) => {
                for line in disposition_lines(reply.content.as_str()) {
                    let Some((tag, disposition)) = line
                        .trim_start()
                        .strip_prefix('[')
                        .and_then(|s| s.split_once(']'))
                    else {
                        continue;
                    };
                    let Some(row) = ledger.iter_mut().find(|row| row["id"] == tag) else {
                        continue;
                    };
                    if row["status"] == "fixed" {
                        continue;
                    }
                    let disposition = disposition.trim();
                    let lower = disposition.to_ascii_lowercase();
                    if lower.starts_with("fixed:") {
                        row["status"] = "fixed".into();
                        row["handling"] = disposition.into();
                    } else if lower.starts_with("accepted:") {
                        row["status"] = "accepted".into();
                        row["handling"] = disposition.into();
                    }
                }
            }
            _ => {
                return Err(
                    "Saved finding evidence is unavailable. Choose another result or leave.".into(),
                );
            }
        }
    }
    let findings = ledger.into_iter().map(|row| row.to_string()).collect();
    Ok(FollowupContent {
        question,
        plan,
        final_entries,
        findings,
    })
}

/// Canonical audit metadata is compact and can restore a repeated reference request.
pub const SAVED_FOLLOWUP_PREFIX: &str = "Saved follow-up: ";
pub fn saved_followup_source(text: &str) -> Option<SavedFollowup> {
    serde_json::from_str(text.strip_prefix(SAVED_FOLLOWUP_PREFIX)?).ok()
}

/// Human projection of a saved admission. Model material stays in the committed body.
#[derive(Clone, Debug)]
pub struct FollowupDisplay {
    pub message: String,
    pub attachment: String,
    pub rows: Vec<String>,
}
impl FollowupDisplay {
    pub fn readable(&self) -> String {
        format!(
            "{}\n\n{}\n{}",
            self.message,
            self.attachment,
            self.rows.join("\n")
        )
    }
}
pub fn room_title(name: Option<&str>, prompt: Option<&str>) -> String {
    let prompt = prompt.filter(|s| !matches!(s.trim(), "(no prompt)" | "(prompt unavailable)"));
    let name = name.filter(|s| !s.trim().is_empty());
    let text = name.or(prompt).unwrap_or("");
    // Fence delimiters and optional language tags belong to submitted material,
    // not a derived room title. Explicit user room names remain untouched.
    let display = if name.is_some() {
        text.to_owned()
    } else {
        text.lines()
            .filter_map(|line| {
                let line = line.trim();
                for marker in ["```", "~~~"] {
                    if let Some(after) = line.strip_prefix(marker) {
                        if let Some(content) = after.strip_suffix(marker) {
                            return Some(content.trim());
                        }
                        // An opening delimiter may carry an optional info string.
                        return None;
                    }
                }
                Some(line)
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let words = display
        .split_whitespace()
        .filter(|s| name.is_some() || !s.starts_with(['@', '$']));
    let title = words
        .take(if name.is_some_and(|s| !s.trim().is_empty()) {
            usize::MAX
        } else {
            6
        })
        .collect::<Vec<_>>()
        .join(" ");
    let title: String = title.chars().filter(|c| !c.is_control()).take(64).collect();
    if title.is_empty() {
        "New room".into()
    } else {
        title
    }
}
/// Resolve public fields, never serialize opaque stored data into a human message.
pub fn followup_display(
    input: &UserMessageInput,
    events: &[CommittedEnvelope],
) -> Option<FollowupDisplay> {
    let source = saved_followup_source(input.text.as_str())?;
    let content = resolve_saved_followup(&source, |id| {
        events
            .iter()
            .find(|e| e.base.id == id)
            .map(|e| e.content.clone())
    });
    let label = match source.mode {
        FollowupMode::BlowItUp => "Blow it up",
        FollowupMode::NegativeNancy => "Negative Nancy",
        FollowupMode::Grill => "Grill",
        FollowupMode::Forge => "Forge",
        FollowupMode::Prd => "Write the PRD",
        FollowupMode::Patch => "Patch the holes",
        FollowupMode::FinalWrite => "Write the final PRD",
        FollowupMode::Ask => "Ask the champion",
        FollowupMode::TournamentRematch | FollowupMode::DebateRematch => "Rematch",
        FollowupMode::RepeatOriginal => "Run it again",
    };
    let Ok(content) = content else {
        return Some(FollowupDisplay {
            message: format!("{label}: using saved material"),
            attachment: "Saved material unavailable · choose another result or return to the room"
                .into(),
            rows: vec![],
        });
    };
    let mut rows = Vec::new();
    let mut surviving = 0;
    for finding in &content.findings {
        let Ok(row) = serde_json::from_str::<serde_json::Value>(finding) else {
            continue;
        };
        let detail = &row["detail"];
        let title = detail["title"].as_str().unwrap_or("Saved finding");
        let severity = detail["severity"].as_str().unwrap_or("unrated");
        let status = row["status"].as_str().unwrap_or("surviving");
        surviving += usize::from(status == "surviving");
        let mut authors = std::collections::BTreeSet::new();
        if let Some(occurrences) = detail["occurrences"].as_array() {
            for o in occurrences {
                if let Some(n) = o["member"].as_str() {
                    authors.insert(n.to_owned());
                }
            }
        }
        // Attack reports keep source-vector provenance in their case material.
        if let Some(ids) = detail["sourceVectorIds"].as_array() {
            for e in events {
                if let EnvelopePayload::ContestArtifact(a) = &e.content
                    && let Some(body) = &a.body
                    && let Some(provenance) = body.get("provenance").and_then(|v| v.as_array())
                {
                    for entry in provenance {
                        if ids.contains(&entry["vectorId"])
                            && let Some(n) = entry["attacker"].as_str()
                        {
                            authors.insert(n.to_owned());
                        }
                    }
                }
            }
        }
        let raised = if authors.is_empty() {
            "attack reviewers".into()
        } else {
            authors.into_iter().collect::<Vec<_>>().join(", ")
        };
        rows.push(format!(
            "- {title} · {severity} · raised by {raised} · {status}"
        ));
    }
    let count = rows.len();
    let message = if source.mode == FollowupMode::Patch {
        format!(
            "{label}: fixing {surviving} surviving {} from {}",
            if surviving == 1 {
                "finding"
            } else {
                "findings"
            },
            if content.findings.iter().any(|s| s.contains("occurrences")) {
                "Negative Nancy"
            } else {
                "Blow it up"
            }
        )
    } else {
        format!("{label}: using the saved plan and original question")
    };
    let attachment = if count > 0 {
        format!(
            "{count} {} · Enter or F7 to view",
            if count == 1 { "finding" } else { "findings" }
        )
    } else {
        "Saved plan · Enter or F7 to view".into()
    };
    {
        rows.push(format!(
            "Original question: {}",
            readable_material(&content.question)
        ));
        rows.push(format!("Saved plan:\n{}", readable_material(&content.plan)));
        if !content.final_entries.is_empty() {
            for (i, entry) in content.final_entries.iter().enumerate() {
                rows.push(format!(
                    "Final entry {}:\n{}",
                    i + 1,
                    readable_material(entry)
                ));
            }
        }
    }
    Some(FollowupDisplay {
        message,
        attachment,
        rows,
    })
}

/// Public report fields for attachments; unknown JSON is kept in full evidence only.
pub fn readable_material(text: &str) -> String {
    fn visit(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::Array(a) => {
                for v in a {
                    visit(v, out);
                }
            }
            serde_json::Value::Object(o) => {
                for (key, v) in o {
                    if matches!(
                        key.as_str(),
                        "title"
                            | "severity"
                            | "body"
                            | "markdown"
                            | "finalPlan"
                            | "revisedPlan"
                            | "summary"
                            | "text"
                            | "evidence"
                            | "mitigation"
                            | "recommendation"
                    ) {
                        if let Some(s) = v.as_str() {
                            let repeated = matches!(key.as_str(), "body" | "text" | "evidence")
                                && o.get("title")
                                    .and_then(|v| v.as_str())
                                    .is_some_and(|title| {
                                        crate::human::distinct_finding_description(title, s)
                                            .is_none()
                                    });
                            if !repeated {
                                out.push(s.to_owned());
                            }
                        }
                    } else if matches!(
                        key.as_str(),
                        "findings"
                            | "finding"
                            | "reasons"
                            | "finished"
                            | "items"
                            | "answers"
                            | "results"
                            | "revision"
                    ) {
                        visit(v, out);
                    }
                }
            }
            _ => {}
        }
    }
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text) {
        let mut rows = Vec::new();
        visit(&value, &mut rows);
        if rows.is_empty() {
            "Saved structured report; full record available in the evidence export.".into()
        } else {
            crate::human::deduplicate_finding_descriptions(&rows.join("\n"))
        }
    } else {
        crate::human::deduplicate_finding_descriptions(text)
    }
}

/// Shared byte ceiling for explicitly disclosed context-sized source summaries.
pub fn context_summary_byte_budget(smallest_context: i64) -> usize {
    (smallest_context / 32).clamp(512, 8192) as usize
}

#[cfg(test)]
mod disposition_source_tests {
    #[test]
    fn disposition_examples_cannot_update_frozen_findings() {
        let text = "[F1] fixed: replaced the <br> marker\n\n````markdown\n[F2] fixed: an example\n````\n\n> [F3] fixed: quoted example\n\n<div>\n[F4] fixed: markup example\n</div>\n";
        let lines: Vec<_> = super::disposition_lines(text)
            .filter(|line| line.contains("fixed:"))
            .collect();
        assert_eq!(lines, ["[F1] fixed: replaced the <br> marker\n"]);
    }

    #[test]
    fn subsequent_followup_keeps_the_disposition_with_inline_html() {
        use super::*;
        let question = EventId::new();
        let report = EventId::new();
        let patch = EventId::new();
        let contest = ContestId::new();
        let payload = |value| serde_json::from_value::<EnvelopePayload>(value).unwrap();
        let inputs = std::collections::BTreeMap::from([
            (
                question,
                payload(serde_json::json!({
                    "kind":"user.message", "payload":{
                        "messageId":EventId::new(), "contestId":contest,
                        "text":"Original request", "body":"Original request", "resolvedQuotes":[]
                    }
                })),
            ),
            (
                report,
                EnvelopePayload::ContestReport(ContestReport {
                    contest_id: contest,
                    step_id: StepId::new(),
                    artifact_event_ids: vec![],
                    skipped_work_ids: vec![],
                    data: serde_json::json!({"findings":[{"title":"Line breaks"},{"title":"False disposition"}]}),
                }),
            ),
            (
                patch,
                payload(serde_json::json!({
                    "kind":"message.final", "payload":{
                        "messageId":EventId::new(), "workId":WorkId::new(), "triggerEventId":question,
                        "attempt":1, "model":"fixture/member", "finishReason":"stop",
                        "inReplyToMessageId":EventId::new(),
                        "content":"Proposed changes <!--\n[F1] fixed: hidden example\n-->\n\n[F<!-- note -->1] fixed: editorial example\n\n[F2] fixed: replaced the <br> marker <!-- ignored note -->\n\n<div>\n[F1] fixed: example\n</div>\n"
                    }
                })),
            ),
        ]);
        let source = SavedFollowup {
            mode: FollowupMode::Patch,
            question,
            plan: Some(patch),
            final_entries: vec![],
            findings: vec![report, patch],
            participants: vec![],
            leader: None,
            summary: false,
            prd_staged: false,
            prd_free_roster: false,
        };
        let content = resolve_saved_followup(&source, |id| inputs.get(&id).cloned()).unwrap();
        let first: serde_json::Value = serde_json::from_str(&content.findings[0]).unwrap();
        let second: serde_json::Value = serde_json::from_str(&content.findings[1]).unwrap();
        assert_eq!(first["status"], "surviving");
        assert_eq!(second["status"], "fixed");
        assert_eq!(second["handling"], "fixed: replaced the <br> marker");
    }
}

#[cfg(test)]
mod patch_coverage_tests {
    use super::*;

    fn plan() -> String {
        let mut p = String::new();
        for m in 1..=4 {
            p.push_str(&format!(
                "## Milestone {m}\n{}\n",
                "work item with a testable done criterion ".repeat(30)
            ));
        }
        p
    }

    #[test]
    fn complete_revision_passes_and_summary_fails() {
        let plan = plan();
        let words = plan_words(&plan);
        let sections = plan_sections(&plan);
        assert_eq!(sections.len(), 4);
        let revised = format!("{plan}\n[F1] fixed: yes it is fixed here.\n");
        assert!(patch_covers_plan(&revised, words, &sections));
        let summary =
            "Revised plan: build it in two milestones.\n[F1] fixed: yes it is fixed here.";
        assert!(!patch_covers_plan(summary, words, &sections));
        // Words alone are not enough: the milestones must still be there.
        let flat = "filler ".repeat(words as usize);
        assert!(!patch_covers_plan(&flat, words, &sections));
    }

    #[test]
    fn a_final_prd_must_carry_the_plan_but_may_restructure_it() {
        let plan = plan();
        // The live E2 PRD was about 1.6 times longer than its plan, reorganised and expanded.
        let rewritten = format!(
            "# Product requirements\n## Overview\n{}\n## Milestone 1\n{}\n## Milestone 2\n{}\n",
            "context and goals ".repeat(300),
            "work item with a testable done criterion ".repeat(60),
            "work item with a testable done criterion ".repeat(60)
        );
        assert!(final_write_covers_plan(&rewritten, &plan));
        let summary = "# PRD\nA queue with two milestones.";
        assert!(!final_write_covers_plan(summary, &plan));
        let refusal = "I cannot help with that request.";
        assert!(!final_write_covers_plan(refusal, &plan));
        // Enough words with none of the plan's sections is a different document.
        let unrelated = format!("# Poem\n{}", "words ".repeat(plan_words(&plan) as usize));
        assert!(!final_write_covers_plan(&unrelated, &plan));
        assert!(final_write_covers_plan("tiny", "short plan"));
        // Live finals: 5,732 words from a 4,682-word plan, and 7,597 from the same.
        let big_plan = format!("## A\n## B\n## C\n## D\n{}", "plan word ".repeat(2338));
        for words in [5_732usize, 7_597] {
            let prd = format!("# PRD\n## A\n## B\n{}", "prd word ".repeat(words / 2));
            assert!(final_write_covers_plan(&prd, &big_plan), "{words}");
        }
    }

    #[test]
    fn short_plans_are_not_checked() {
        assert!(patch_covers_plan("tiny", 50, &[]));
    }
}
