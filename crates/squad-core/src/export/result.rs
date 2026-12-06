//! The shareable `/save` artifact, rendered from a contest's full `/export`.
//!
//! `/export` is the complete transcript and evidence. This module turns the same
//! Markdown into a document someone else can read: a title, a one-paragraph
//! result, the full deliverable and readable provenance. Generated identities
//! appear only in the optional final Reference command; authored literal blocks
//! remain intact. A contest that did not finish is labelled PARTIAL at the top.
use serde_json::Value;
use squad_protocol::*;
use std::fmt::Write;

/// Metadata prefix used only by the full-evidence `/export` file.
pub const EXPORT_NOTE_PREFIX: &str = "> Squad /export";
pub const PARTIAL_LABEL: &str = "PARTIAL — stopped before completion";

/// First line of an `/export` file: which artifact this is and how to get the other.
pub fn export_note() -> String {
    format!(
        "{EXPORT_NOTE_PREFIX} · complete transcript and evidence. For the shareable result, open Squad’s terminal UI and choose Save (/save).\n"
    )
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ContributorChange {
    pub step: String,
    pub explanation: String,
}

/// Run facts the exporter cannot see; the caller reads them from its session.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ResultMeta {
    /// Capitalised mode name, such as `Survey`.
    pub label: String,
    /// The `/export` scope word, such as `survey`.
    pub scope: String,
    pub topic: String,
    pub partial: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<super::owned::Source>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_document: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub original_inputs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frozen_inputs: Option<String>,
    pub members: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub planned_members: Vec<String>,
    pub judge: Option<String>,
    pub rounds: Option<u32>,
    pub cost_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charge_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimate_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_reason: Option<String>,
    #[serde(default)]
    pub recovered: bool,
    pub date: Option<String>,
    pub session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contest_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contributor_changes: Vec<ContributorChange>,
    #[serde(default, skip_serializing_if = "super::advice::Provenance::is_unknown")]
    pub provenance: super::advice::Provenance,
}

/// Committed run facts shared by terminal saves and headless document writers.
pub fn metadata(
    events: &[CommittedEnvelope],
    id: ContestId,
    kind: ContestKind,
    prompt: &str,
    partial: bool,
) -> ResultMeta {
    let mut members = std::collections::BTreeSet::new();
    let mut listed = std::collections::BTreeSet::new();
    let mut rounds = None;
    let mut judge = None;
    let mut attempt_costs = std::collections::BTreeMap::new();
    let mut date = None;
    let mut ceiling_usd = None;
    let mut status: Option<String> = None;
    let mut status_reason = None;
    let mut recovered = false;
    let mut ordered = events.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|event| event.commit.seq);
    for event in ordered {
        match &event.content {
            EnvelopePayload::ContestPreflight(p) if p.contest_id == id => {
                listed.extend(p.participants.iter().map(ToString::to_string));
                ceiling_usd = Some(p.estimate.reserved_usd);
                rounds = rounds.or(p.settings.get("rounds").and_then(|r| r.as_u64()));
            }
            EnvelopePayload::TournamentPreflight(t) if t.base.contest_id == id => {
                listed.extend(t.base.participants.iter().map(ToString::to_string));
                rounds = Some(u64::from(t.total_rounds));
                ceiling_usd = Some(t.base.estimate.reserved_usd);
            }
            EnvelopePayload::DebateSetup(d) if d.debate_id == id => {
                listed.extend(d.solutions.iter().map(|s| s.nick.to_string()));
            }
            EnvelopePayload::CrosscheckSetup(c) if c.contest_id == id => {
                listed.extend(c.participants.iter().map(ToString::to_string));
            }
            EnvelopePayload::DebateState(d)
            | EnvelopePayload::ContestState(ContestState::Debate(d))
                if d.debate_id == id =>
            {
                rounds = Some(u64::from(d.total_rounds));
            }
            _ => {}
        }
        if super::contest_id(&event.content) == Some(id)
            && let Ok(value) = serde_json::to_value(event)
            && value["kind"]
                .as_str()
                .is_some_and(|kind| kind.ends_with(".state"))
        {
            let payload = &value["payload"];
            let payload = if payload["state"].is_object() {
                &payload["state"]
            } else {
                payload
            };
            if let Some(next) = payload["state"]
                .as_str()
                .or_else(|| payload["status"].as_str())
            {
                let next = next.to_ascii_lowercase();
                recovered |= status.as_deref().is_some_and(|previous| {
                    matches!(previous, "failed" | "stopped" | "cancelled") && previous != next
                });
                status = Some(next);
                status_reason = payload["terminalReason"].as_str().map(str::to_owned);
            }
        }
        let EnvelopePayload::UsageRecord(usage) = &event.content else {
            continue;
        };
        if usage.contest_id != Some(id) {
            continue;
        }
        match &usage.target {
            Target::Member(nick) => {
                members.insert(nick.to_string());
            }
            Target::Judge => {
                judge = Some(
                    usage
                        .response_model
                        .as_ref()
                        .filter(|returned| *returned != &usage.model)
                        .map_or_else(
                            || usage.model.to_string(),
                            |returned| format!("{returned} (requested binding: {})", usage.model),
                        ),
                )
            }
        }
        if let Some(c) = usage
            .usage
            .as_ref()
            .and_then(|u| u.cost_usd)
            .or(usage.estimated_cost_usd)
        {
            attempt_costs.insert(
                (usage.work_id, usage.attempt),
                (c, usage.usage.as_ref().and_then(|u| u.cost_usd).is_some()),
            );
        }
        // The header date is the reader's calendar day; stored timestamps stay UTC.
        date = Some(header_date(event.base.created_at, &chrono::Local));
    }
    let cost =
        (!attempt_costs.is_empty()).then(|| attempt_costs.values().map(|(cost, _)| cost).sum());
    let charge_usd = attempt_costs.values().any(|(_, billed)| *billed).then(|| {
        attempt_costs
            .values()
            .filter(|(_, billed)| *billed)
            .map(|(cost, _)| cost)
            .sum()
    });
    let estimate_usd = attempt_costs.values().any(|(_, billed)| !*billed).then(|| {
        attempt_costs
            .values()
            .filter(|(_, billed)| !*billed)
            .map(|(cost, _)| cost)
            .sum()
    });
    if events.iter().any(|event| matches!(&event.content, EnvelopePayload::TournamentSetup(setup) if setup.contest_id == id && setup.jury == TournamentJury::Peers)) {
        judge = Some("Entrants (peer voting)".into());
    }
    let label = {
        let label = squad_protocol::human::label(&kind);
        let mut chars = label.chars();
        chars
            .next()
            .map(|c| c.to_uppercase().to_string() + chars.as_str())
            .unwrap_or_default()
    };
    ResultMeta {
        provenance: super::advice::provenance(events, Some(id), None),
        label,
        scope: kind.as_str().into(),
        topic: prompt.to_owned(),
        partial,
        members: members.into_iter().collect(),
        planned_members: listed.into_iter().collect(),
        judge,
        rounds: rounds.and_then(|r| u32::try_from(r).ok()),
        sources: Vec::new(),
        source_document: None,
        original_inputs: super::original_inputs(events, Some(id)),
        frozen_inputs: None,
        cost_usd: cost,
        charge_usd,
        estimate_usd,
        ceiling_usd,
        status,
        status_reason,
        recovered,
        date,
        session_id: None,
        contest_id: Some(id.to_string()),
        contributor_changes: contributor_changes(
            events,
            Some(id),
            None,
            &squad_protocol::human::label(&kind),
        ),
    }
}

/// Only committed controller notices are contributor changes; model prose is
/// never searched for names or rewritten. A work association scopes ordinary
/// follow-up replies independently from contests.
pub fn contributor_changes(
    events: &[CommittedEnvelope],
    contest: Option<ContestId>,
    trigger: Option<EventId>,
    step: &str,
) -> Vec<ContributorChange> {
    events.iter().enumerate().filter_map(|(index, event)| {
        let EnvelopePayload::SystemNotice(notice) = &event.content else { return None; };
        if notice.code.as_str() != "MODEL_FAILOVER" { return None; }
        let notice_contest = notice.contest_id.or(notice.debate_id);
        if contest.is_some() && notice_contest != contest { return None; }
        if let Some(trigger) = trigger {
            let associated = events.iter().any(|event| matches!(&event.content,
                EnvelopePayload::WorkState(work) if Some(work.work_id) == notice.work_id && work.trigger_event_id == trigger));
            if !associated { return None; }
        }
        let stage = notice_contest.and_then(|id| events[..index].iter().rev().find_map(|event| {
            if super::contest_id(&event.content) != Some(id) { return None; }
            let value = serde_json::to_value(event).ok()?;
            let kind = value["kind"].as_str()?;
            if !kind.ends_with(".state") || matches!(kind, "work.state" | "budget.state") { return None; }
            let status = value["payload"]["state"].as_str().or_else(|| value["payload"]["status"].as_str())?;
            Some(format!("{} — {}", squad_protocol::human::humanize(kind.trim_end_matches(".state")), squad_protocol::human::humanize(status)))
        })).unwrap_or_else(|| step.to_owned());
        Some(ContributorChange { step: stage, explanation: notice.text.to_string() })
    }).collect()
}

pub fn reply_metadata(events: &[CommittedEnvelope], trigger: EventId, step: &str) -> ResultMeta {
    let source = events.iter().find(|event| event.base.id == trigger);
    ResultMeta {
        label: step.into(),
        frozen_inputs: source.and_then(|event| super::admitted_followup(event, events)),
        original_inputs: source
            .and_then(super::original_user_input)
            .into_iter()
            .collect(),
        contributor_changes: contributor_changes(events, None, Some(trigger), step),
        provenance: super::advice::reply_provenance(events, trigger),
        ..Default::default()
    }
}

pub fn answer_metadata(events: &[CommittedEnvelope], answer: EventId) -> ResultMeta {
    let work = events.iter().find_map(|event| {
        if event.base.id != answer {
            return None;
        }
        match &event.content {
            EnvelopePayload::MessageFinal(reply) | EnvelopePayload::AgentReply(reply) => {
                Some(reply.completed.generation.work_id)
            }
            _ => None,
        }
    });
    let trigger = events.iter().find_map(|event| match &event.content {
        EnvelopePayload::WorkState(state) if Some(state.work_id) == work => {
            Some(state.trigger_event_id)
        }
        _ => None,
    });
    let mut meta = trigger
        .map(|trigger| reply_metadata(events, trigger, "Answer"))
        .unwrap_or_default();
    if let Some(event) = events.iter().find(|e| e.base.id == answer)
        && let EnvelopePayload::MessageFinal(reply) | EnvelopePayload::AgentReply(reply) =
            &event.content
    {
        meta.provenance =
            super::advice::provenance(events, None, Some(reply.completed.generation.message_id));
    }
    meta
}

fn contributor_prose(changes: &[ContributorChange]) -> String {
    changes
        .iter()
        .map(|change| format!("- During {}: {}\n", change.step, change.explanation))
        .collect()
}

/// Plain answer and native sidecar writers retain their authored deliverable,
/// then emit the same committed contributor facts as the mode document builder.
pub fn append_contributor_changes(document: &mut String, changes: &[ContributorChange]) {
    if changes.is_empty() {
        return;
    }
    let prose = contributor_prose(changes);
    let notes = format!(
        "\n\n## Contributor changes\n\n{prose}\n## Run details\n\n### Contributor changes\n\n{prose}"
    );
    if !document.ends_with(&notes) {
        document.push_str(&notes);
    }
}

#[derive(Clone)]
struct Sec {
    level: usize,
    title: String,
    body: String,
}
struct Doc {
    preamble: String,
    secs: Vec<Sec>,
}
struct Parts {
    summary: String,
    body: String,
    appendix: String,
}

// String cuts below count only ASCII fence/heading markers. Section suffixes use
// enumerate() indices from the same vector, so i + 1 is at most its length.
fn parse(md: &str) -> Doc {
    let mut doc = Doc {
        preamble: String::new(),
        secs: Vec::new(),
    };
    let mut fence: Option<(char, usize)> = None;
    for line in md.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let marker = trimmed.chars().next().unwrap_or(' ');
        let count = trimmed.chars().take_while(|c| *c == marker).count();
        let opens_inline = marker == '`' && trimmed[count..].contains('`');
        if matches!(marker, '`' | '~') && count >= 3 && !opens_inline {
            match fence {
                Some((c, n)) if c == marker && count >= n => fence = None,
                None => fence = Some((marker, count)),
                _ => {}
            }
        } else if fence.is_none() {
            let level = line.chars().take_while(|c| *c == '#').count();
            if (1..=6).contains(&level) && line[level..].starts_with(' ') {
                doc.secs.push(Sec {
                    level,
                    title: line[level..].trim().to_owned(),
                    body: String::new(),
                });
                continue;
            }
        }
        match doc.secs.last_mut() {
            Some(sec) => sec.body.push_str(line),
            None => doc.preamble.push_str(line),
        }
    }
    // Retain empty parent headings when they organize actual evidence, but
    // discard decorative leaves (including sections emptied by cleaning).
    let keep: Vec<bool> = doc
        .secs
        .iter()
        .enumerate()
        .map(|(i, sec)| {
            !clean(&sec.body).is_empty()
                || doc.secs[i + 1..]
                    .iter()
                    .take_while(|child| child.level > sec.level)
                    .any(|child| !clean(&child.body).is_empty())
        })
        .collect();
    let mut keep = keep.into_iter();
    doc.secs.retain(|_| keep.next().unwrap_or(false));
    doc
}

impl Doc {
    fn find(&self, title: &str) -> Option<&Sec> {
        self.secs.iter().find(|s| s.title == title)
    }
    fn prefixed(&self, prefix: &str) -> impl Iterator<Item = &Sec> {
        let prefix = prefix.to_owned();
        self.secs
            .iter()
            .filter(move |s| s.title.starts_with(&prefix))
    }
    fn index(&self, title: &str) -> Option<usize> {
        self.secs.iter().position(|s| s.title == title)
    }
    /// Concatenate sections from `from` up to (excluding) `to`.
    fn span(&self, from: usize, to: usize) -> String {
        if from >= to.min(self.secs.len()) {
            return String::new();
        }
        self.secs[from..to.min(self.secs.len())]
            .iter()
            .map(|s| sec_md(s, 1))
            .collect()
    }
}

/// Keep identities intact until the final presentation pass can name references.
fn retain_identities(text: &str) -> String {
    text.to_owned()
}
fn humanize(key: &str) -> String {
    let mut out = String::new();
    for (i, c) in key.chars().enumerate() {
        if c == '_' || c == '-' {
            out.push(' ');
        } else if c.is_uppercase() && i > 0 {
            out.push(' ');
            out.extend(c.to_lowercase());
        } else if i == 0 {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
    }
    out
}
fn scalar(v: &Value) -> Option<String> {
    match v {
        Value::Null => Some("—".into()),
        Value::Bool(b) => Some(if *b { "yes" } else { "no" }.into()),
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) => Some(super::readable::inline(s)),
        _ => None,
    }
}
#[allow(clippy::unwrap_used)] // flat_objects requires a nonempty array of nonempty objects before these object conversions.
fn value_md(v: &Value, depth: usize, out: &mut String) {
    let pad = "  ".repeat(depth);
    match v {
        Value::Object(map) => {
            for (k, v) in map {
                if k == "markdown" || super::owned::identity(k) {
                    continue;
                }
                match scalar(v) {
                    Some(s) => {
                        let _ = writeln!(out, "{pad}- **{}:** {s}", humanize(k));
                    }
                    None => {
                        let _ = writeln!(out, "{pad}- **{}:**", humanize(k));
                        value_md(v, depth + 1, out);
                    }
                }
            }
        }
        Value::Array(items) => {
            let flat_objects = !items.is_empty()
                && items.iter().all(|i| {
                    i.as_object()
                        .is_some_and(|o| !o.is_empty() && o.values().all(|v| scalar(v).is_some()))
                });
            if flat_objects {
                let first = items[0].as_object().unwrap();
                let keys: Vec<&String> = first.keys().collect();
                let same = items.iter().all(|i| {
                    let o = i.as_object().unwrap();
                    o.len() == keys.len() && keys.iter().all(|k| o.contains_key(*k))
                });
                if same && keys.len() <= 8 {
                    let _ = writeln!(
                        out,
                        "{pad}| {} |",
                        keys.iter()
                            .map(|k| humanize(k))
                            .collect::<Vec<_>>()
                            .join(" | ")
                    );
                    let _ = writeln!(out, "{pad}|{}|", vec!["---"; keys.len()].join("|"));
                    for item in items {
                        let o = item.as_object().unwrap();
                        let cells: Vec<String> = keys
                            .iter()
                            .map(|k| scalar(&o[*k]).unwrap_or_default())
                            .collect();
                        let _ = writeln!(out, "{pad}| {} |", cells.join(" | "));
                    }
                    return;
                }
            }
            for item in items {
                match scalar(item) {
                    Some(s) => {
                        let _ = writeln!(out, "{pad}- {s}");
                    }
                    None => {
                        let _ = writeln!(out, "{pad}-");
                        value_md(item, depth + 1, out);
                    }
                }
            }
        }
        other => {
            let _ = writeln!(out, "{pad}{}", scalar(other).unwrap_or_default());
        }
    }
}
fn json_md(raw: &str) -> String {
    match serde_json::from_str::<Value>(raw) {
        Ok(v) => {
            let mut out = String::new();
            value_md(&v, 0, &mut out);
            out
        }
        Err(_) => "_(Structured data unavailable in this record.)_\n".into(),
    }
}

/// Rewrite one section body: JSON fences become lists and tables, banner art and
/// engine state chatter disappear, and all-caps label lines become bold.
// Source ownership is established by the exporter's long fence or line quote.
// Transform only generated prose between those source ranges.
fn map_generated(text: &str, transform: impl Fn(&str) -> String) -> String {
    let mut out = String::new();
    let mut prose = String::new();
    let mut fence = None;
    for raw in text.split_inclusive('\n') {
        let line = raw.trim();
        let marker = line.chars().next().unwrap_or(' ');
        let width = line.chars().take_while(|c| *c == marker).count();
        let opening = fence.is_none() && matches!(marker, '`' | '~') && width >= 4;
        let source = fence.is_some() || opening || raw.trim_start().starts_with('>');
        if source {
            if !prose.is_empty() {
                out.push_str(&transform(&prose));
                if prose.ends_with('\n') && !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                prose.clear();
            }
            out.push_str(raw);
            if opening {
                fence = Some((marker, width));
            } else if let Some((m, n)) = fence
                && marker == m
                && width >= n
                && line.chars().all(|c| c == m)
            {
                fence = None;
            }
        } else {
            prose.push_str(raw);
        }
    }
    out.push_str(&transform(&prose));
    out
}
fn clean(body: &str) -> String {
    map_generated(body, clean_prose)
}
fn clean_prose(body: &str) -> String {
    let mut out = String::new();
    let mut lines = body.lines().peekable();
    while let Some(line) = lines.next() {
        let t = line.trim_start();
        let marker = t.chars().next().unwrap_or(' ');
        let width = t.chars().take_while(|c| *c == marker).count();
        // Source evidence is wrapped by verbatim() in a fence longer than any
        // authored fence. Copy that whole range before interpreting inner text.
        if matches!(marker, '`' | '~') && width >= 4 {
            let _ = writeln!(out, "{line}");
            for inner in lines.by_ref() {
                let _ = writeln!(out, "{inner}");
                let trimmed = inner.trim();
                if trimmed.chars().all(|c| c == marker) && trimmed.len() >= width {
                    break;
                }
            }
            continue;
        }
        if let Some(info) = t.strip_prefix("```").filter(|info| !info.contains('`')) {
            let lang = info.trim();
            let mut inner = String::new();
            for l in lines.by_ref() {
                if l.trim_start().starts_with("```") {
                    break;
                }
                inner.push_str(l);
                inner.push('\n');
            }
            match lang {
                "json" => out.push_str(&json_md(&inner)),
                "text" => {}
                _ => {
                    let _ = write!(out, "```{lang}\n{inner}```\n");
                }
            }
            continue;
        }
        if line.contains(" state: ")
            && line
                .split(" state: ")
                .next()
                .is_some_and(|w| !w.contains(' '))
        {
            continue;
        }
        if line.trim() == "Limits:" {
            continue;
        }
        let caps = line.len() >= 4
            && line.chars().any(|c| c.is_ascii_uppercase())
            && line.chars().all(|c| c.is_ascii_uppercase() || c == ' ');
        if caps {
            let mut chars = line.trim().chars();
            let Some(first) = chars.next() else {
                continue;
            };
            let _ = writeln!(out, "**{first}{}**", chars.as_str().to_lowercase());
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    squeeze(&out)
}
fn squeeze(text: &str) -> String {
    map_generated(text, squeeze_prose)
}
fn squeeze_prose(text: &str) -> String {
    let mut out = String::new();
    let mut blank = 0;
    for line in text.lines() {
        if line.trim().is_empty() {
            blank += 1;
            if blank > 1 {
                continue;
            }
        } else {
            blank = 0;
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out.trim().to_owned()
}

fn sec_md(sec: &Sec, shift: usize) -> String {
    let body = if matches!(
        sec.title.as_str(),
        "Supplied PRD prose" | "Verbatim source" | "Exact source (optional evidence)"
    ) {
        sec.body.clone()
    } else {
        clean(&sec.body)
    };
    let level = (sec.level + shift).min(6);
    let mut out = format!("{} {}\n\n", "#".repeat(level), sec.title);
    if !body.is_empty() {
        out.push_str(&body);
        out.push_str("\n\n");
    }
    out
}
fn first_prose(text: &str) -> Option<String> {
    clean(text)
        .split("\n\n")
        .map(str::trim)
        .find(|p| {
            !p.is_empty()
                && !p.starts_with(['#', '-', '|', '`', '*', '>'])
                && !p.starts_with("Result:")
        })
        .map(|p| p.replace('\n', " "))
}
fn bullets(text: &str) -> usize {
    text.lines().filter(|l| l.starts_with("- ")).count()
}
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

// ---------------------------------------------------------------- modes
// Direct section indices below come from position()/index() on the same immutable
// Doc; fixed fields use explicit length guards. Ranges combining independently
// found headings use get(range)? because corrupt exports can reorder headings.

fn survey(doc: &Doc, meta: &ResultMeta) -> Option<Parts> {
    let map_at = doc.index("Survey claim map")?;
    let mut claims: Vec<(String, String)> = Vec::new();
    for s in &doc.secs[..map_at] {
        if let Some((id, text)) = s.title.split_once(" · ")
            && s.body.trim_start().starts_with("Origins:")
        {
            claims.push((id.to_owned(), text.to_owned()));
        } else if s.body.trim_start().starts_with("Origins:") {
            claims.push((s.title.clone(), s.title.clone()));
        }
    }
    let status = doc.secs[map_at]
        .body
        .lines()
        .find(|l| !l.trim().is_empty())?
        .trim()
        .to_owned();
    let mut body = String::new();
    for s in &doc.secs[map_at + 1..] {
        let title = claims
            .iter()
            .find_map(|(id, text)| {
                s.title
                    .strip_prefix(id)
                    .filter(|tail| tail.is_empty() || *tail == " · unresolved")
                    .map(|tail| format!("“{text}”{tail}"))
            })
            .unwrap_or_else(|| s.title.clone());
        let mut sec = Sec {
            level: s.level,
            title,
            body: String::new(),
        };
        let mut fence: Option<(char, usize)> = None;
        for l in s.body.lines() {
            let trimmed = l.trim_start();
            let marker = trimmed.chars().next().unwrap_or(' ');
            let count = trimmed.chars().take_while(|c| *c == marker).count();
            let was_fenced = fence.is_some();
            if matches!(marker, '`' | '~')
                && count >= 3
                && !(marker == '`' && trimmed[count..].contains('`'))
            {
                match fence {
                    Some((c, n)) if c == marker && count >= n => fence = None,
                    None => fence = Some((marker, count)),
                    _ => {}
                }
            }
            if !was_fenced && fence.is_none() && l.trim() == status {
                continue;
            }
            let named = if !was_fenced && fence.is_none() {
                claims.iter().find_map(|(id, text)| {
                    l.strip_prefix(&format!("- {id}:"))
                        .map(|tail| format!("- “{text}”:{tail}"))
                })
            } else {
                None
            };
            sec.body.push_str(named.as_deref().unwrap_or(l));
            sec.body.push('\n');
        }
        // Survey report fields are authored prose, including literal code.
        // The generic transcript cleaner discards text fences as banner art.
        let _ = write!(
            body,
            "{} {}\n\n{}\n\n",
            "#".repeat(sec.level),
            sec.title,
            squeeze(&sec.body)
        );
    }
    let mut body = format!("{status}\n\n{body}");
    let count = |name: &str| {
        doc.secs[map_at..]
            .iter()
            .find(|s| s.title == name)
            .map_or(0, |s| bullets(&s.body))
    };
    let claim_id = |line: &str| -> Option<String> {
        let entry = line.strip_prefix("- ")?;
        claims
            .iter()
            .find(|(id, text)| {
                entry.starts_with(&format!("{id}:")) || entry.starts_with(&format!("“{text}”:"))
            })
            .map(|(id, _)| id.clone())
            .or_else(|| entry.split_once(':').map(|(id, _)| id.to_owned()))
    };
    let top = doc.secs[map_at..]
        .iter()
        .find(|s| s.title == "Consensus")
        .and_then(|s| s.body.lines().find(|l| l.starts_with("- ")))
        .and_then(|l| {
            let id = claim_id(l)?;
            claims
                .iter()
                .find(|(c, _)| c == &id)
                .map(|(_, t)| t.clone())
        });
    let participation = if meta.members.is_empty() {
        format!(
            "{} retained",
            plural(
                doc.prefixed("Source @").count(),
                "source answer",
                "source answers"
            )
        )
    } else {
        format!(
            "{} on the survey roster",
            plural(meta.members.len(), "member", "members")
        )
    };
    let status = if status.starts_with("DEGRADED · ") {
        "Reduced participation; details below".to_owned()
    } else {
        status.replace("COMPLETE · ", "Complete: ")
    };
    let band_ids = [
        "Consensus",
        "Contested",
        "Lone insights",
        "Lone dissents",
        "Rejected outliers · likely errors, verify",
    ]
    .into_iter()
    .flat_map(|name| {
        doc.find(name)
            .into_iter()
            .flat_map(|section| section.body.lines())
            .filter_map(claim_id)
    })
    .collect::<Vec<_>>();
    let unique = band_ids
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let memberships = format!(
        "Band memberships overlap: {} consensus · {} contested · {} · {}.",
        count("Consensus"),
        count("Contested"),
        plural(count("Lone insights"), "lone insight", "lone insights"),
        plural(count("Lone dissents"), "lone dissent", "lone dissents")
    );
    body.insert_str(0, &format!("{memberships}\n\n"));
    let mut summary = format!(
        "{} {participation}. {}. {} unique claims: {} classified, {} unresolved; {} repeated band memberships.",
        super::advice::SURVEY_SUMMARY,
        status.trim_end_matches('.'),
        claims.len(),
        unique,
        claims.len().saturating_sub(unique),
        band_ids.len().saturating_sub(unique),
    );
    if let Some(top) = top.filter(|text| text.chars().count() <= 80) {
        let punctuation = if top.trim_end().ends_with(['.', '!', '?', '。', '！', '？']) {
            ""
        } else {
            "."
        };
        let _ = write!(summary, " Strongest consensus: “{top}”{punctuation}");
    }
    let mut appendix = String::from("### Accepted claims\n\n");
    for (_, text) in &claims {
        let _ = writeln!(appendix, "- {text}");
    }
    appendix.push('\n');
    for s in doc.prefixed("Source @") {
        appendix.push_str(&sec_md(s, 0));
    }
    Some(Parts {
        summary,
        body,
        appendix,
    })
}

fn debate(doc: &Doc, meta: &ResultMeta) -> Option<Parts> {
    let unjudged = format!(
        "Debate · {}",
        squad_protocol::human::label(&DebateStatus::CompleteUnjudged)
    );
    if doc.find(&unjudged).is_some() {
        let mut evidence = partial(doc, meta);
        evidence.summary =
            "Arguments completed without a judge ruling. No winner was declared.".into();
        return Some(evidence);
    }
    let v = doc
        .secs
        .iter()
        .position(|s| s.title.starts_with("Verdict ·"))?;
    let winner = doc.secs[v]
        .body
        .lines()
        .find_map(|l| l.strip_prefix("Winner: "))?
        .trim()
        .to_owned();
    let decision = doc
        .find("Decision")
        .map_or(String::new(), |s| clean(&s.body));
    let mut scores = String::from("| Member | Criterion | Score | Reason |\n|---|---|---:|---|\n");
    let mut any = false;
    for s in &doc.secs[v..] {
        let parts: Vec<&str> = s.title.split(" · ").collect();
        if parts.len() == 3
            && let Some(score) = parts[2].strip_suffix("/10")
            && score.chars().all(|c| c.is_ascii_digit())
        {
            any = true;
            let _ = writeln!(
                scores,
                "| {} | {} | {}/10 | {} |",
                parts[0],
                parts[1],
                score,
                clean(&s.body)
                    .split("\n\n")
                    .next()
                    .unwrap_or("")
                    .replace('\n', " ")
            );
        }
    }
    let mut totals = String::new();
    for line in doc.secs[v..].iter().flat_map(|s| s.body.lines()) {
        if line.starts_with("Weighted total · ")
            || line.starts_with("roundTally · ")
            || line.starts_with("Round score total (points, not rounds won) · ")
        {
            let (k, rest) = line.split_once(" · ")?;
            let k = if k == "roundTally" || k.starts_with("Round score total") {
                "Round score total (points, not rounds won)"
            } else {
                "Weighted total (points)"
            };
            let _ = writeln!(totals, "- {k} · {rest}");
        }
    }
    let mut body = format!("**Winner:** {winner}\n\n");
    if !decision.is_empty() {
        let _ = write!(body, "### Decision\n\n{decision}\n\n");
    }
    if any {
        let _ = write!(body, "### Scores\n\n{scores}\n");
    }
    if !totals.is_empty() {
        let _ = write!(body, "### Totals\n\n{totals}\n");
    }
    for s in &doc.secs[v..] {
        if matches!(
            s.title.as_str(),
            "Why the judge overrode the round score" | "tallyOverrideReason"
        ) && clean(&s.body) != "None"
        {
            let _ = write!(
                body,
                "### Why the judge overrode the round score\n\n{}\n\n",
                clean(&s.body)
            );
        }
        if s.title == "What to steal from loser" {
            body.push_str(&sec_md(s, 1));
        }
    }
    let judge = meta
        .judge
        .as_deref()
        .or_else(|| doc.secs[v].title.split("judge ").nth(1));
    let mut summary = format!("{winner} won the debate");
    if judge.is_some() {
        summary.push_str(", assessed by the debate judge");
    }
    let assessed = scores
        .lines()
        .filter(|line| line.starts_with("| ") && line.contains("/10 |"))
        .count();
    let _ = write!(
        summary,
        "; {} assessed.",
        plural(assessed, "criterion score", "criterion scores")
    );
    if !decision.is_empty() && decision.chars().count() <= 160 {
        let _ = write!(summary, " Reason: {}.", decision.trim_end_matches('.'));
    } else if !decision.is_empty() {
        summary.push_str(" Full decision and score reasons below.");
    }
    let mut appendix = String::new();
    if let Some(t) = doc.find("Topic") {
        appendix.push_str(&sec_md(t, 0));
    }
    for s in doc.prefixed("Original solution") {
        let _ = write!(appendix, "## {}\n\n", s.title);
        if s.body.trim_start().starts_with(['`', '~']) {
            appendix.push_str(&s.body);
            appendix.push_str("\n\n");
        } else {
            super::readable::verbatim(&mut appendix, s.body.trim());
        }
    }
    for s in doc
        .secs
        .iter()
        .filter(|s| s.title.contains("· round ") && !s.title.starts_with("Debate "))
    {
        let _ = write!(appendix, "## {}\n\n", s.title);
        if s.body.trim_start().starts_with(['`', '~']) {
            appendix.push_str(&s.body);
            appendix.push_str("\n\n");
        } else {
            super::readable::verbatim(&mut appendix, s.body.trim());
        }
    }
    for s in doc
        .secs
        .iter()
        .filter(|s| s.title.starts_with("Debate ") && s.title.ends_with(" score"))
    {
        appendix.push_str(&sec_md(s, 0));
    }
    Some(Parts {
        summary,
        body,
        appendix,
    })
}

fn tournament_answer(body: &str) -> String {
    if let Some(answer) = body
        .trim_start()
        .strip_prefix(super::tournament::ANSWER_MARKER)
        .or_else(|| {
            body.trim_start()
                .strip_prefix("<!-- squad tournament answer -->")
        })
    {
        answer
            .strip_prefix('\n')
            .unwrap_or(answer)
            .trim_end_matches('\n')
            .lines()
            .map(|line| {
                if line == ">" {
                    ""
                } else {
                    line.strip_prefix("> ").unwrap_or(line)
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        clean(body)
    }
}

fn tournament(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let at = doc
        .secs
        .iter()
        .position(|s| s.title.starts_with("Champion: "))?;
    let champ = doc.secs[at]
        .title
        .trim_start_matches("Champion: ")
        .to_owned();
    let name = champ.split(" · ").next().unwrap_or(&champ).to_owned();
    let jury = doc
        .prefixed("Accepted ranking")
        .last()
        .and_then(|s| {
            s.body.lines().find(|l| {
                l.starts_with("Participants judging")
                    || l.starts_with("Entrants voted:")
                    || l.starts_with("Jury: peers")
            })
        })
        .unwrap_or("");
    let missing_votes = doc
        .prefixed("Accepted ranking")
        .flat_map(|s| s.body.lines())
        .filter(|line| line.starts_with("Missing votes:"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut body = format!("**Champion:** {champ}\n\n");
    if !missing_votes.is_empty() {
        let _ = writeln!(body, "{missing_votes}\n");
    }
    if !jury.is_empty() {
        let _ = writeln!(body, "{jury}\n");
    }
    let final_vote = doc.secs[at]
        .body
        .lines()
        .find(|l| l.starts_with("Final:"))
        .unwrap_or("");
    if !final_vote.is_empty() {
        let _ = writeln!(body, "{final_vote}\n");
    }
    let table = clean(
        &doc.secs[at]
            .body
            .lines()
            .filter(|l| !l.starts_with("Final:"))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    if !table.is_empty() {
        let _ = write!(body, "### Final placements\n\n{table}\n\n");
    }
    let answers = doc
        .secs
        .iter()
        .filter(|s| s.title.starts_with("Round ") && s.title.contains(&format!("· {name} ·")))
        .collect::<Vec<_>>();
    let answer = answers.last().copied();
    let final_answer =
        answer.map_or_else(|| "Did not answer".into(), |a| tournament_answer(&a.body));
    let _ = write!(
        body,
        "### Champion's final answer\n\n{}\n",
        literal_answer(&final_answer)
    );
    // A short complete prose paragraph is useful context. Larger or formatted
    // answers belong in the full result, rather than a clipped Markdown preview.
    let preview = first_prose(&final_answer)
        .filter(|text| {
            text.chars().count() <= 180
                && !final_answer
                    .lines()
                    .any(|line| line.trim_start().starts_with(['#', '>', '`']))
                && !text.contains(['#', '`', '|', '['])
                && !text.contains("**")
        })
        .map_or(String::new(), |text| {
            format!(" Champion's final answer: {text}")
        });
    let rankings = doc.prefixed("Accepted ranking").count();
    let rounds = doc
        .prefixed("Accepted ranking")
        .filter_map(|s| s.title.split(" · round ").nth(1)?.split(" · ").next())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let mut appendix = String::new();
    for section in &doc.secs {
        if section.title.starts_with("Round ")
            && section.body.contains("<!-- squad tournament answer -->")
            && !answer.is_some_and(|champion| std::ptr::eq(champion, section))
        {
            let _ = writeln!(
                appendix,
                "### {}\n\n{}\n",
                section.title,
                literal_answer(&tournament_answer(&section.body))
            );
        }
    }
    for s in doc.prefixed("Accepted ranking") {
        appendix.push_str(&sec_md(s, 0));
    }
    let missing = missing_votes
        .split("Missing votes:")
        .flat_map(|text| text.split("; "))
        .filter_map(|text| {
            let detail = text.split(':').next()?.trim();
            let (member, _) = detail.split_once(" did not vote in round ")?;
            Some((member, detail))
        })
        .collect::<Vec<_>>();
    let missing_summary = if missing.len() <= 2 {
        missing
            .iter()
            .map(|(_, detail)| format!("{detail}. "))
            .collect::<String>()
    } else {
        let members = missing
            .iter()
            .map(|(member, _)| *member)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(", ");
        format!("Ballots from {members} did not contribute in some rounds. ")
    };
    let replay = if rankings != rounds {
        format!(" ({rankings} accepted rankings, including replays)")
    } else {
        String::new()
    };
    let opening = format!(
        "{missing_summary}{name} won the tournament after {}{replay}.",
        plural(rounds, "elimination round", "elimination rounds"),
    );
    let with_preview = format!("{opening}{preview}");
    let failures = failure_summary(doc).join(" ");
    // Include a complete short answer only when it leaves room for the full
    // failure disclosure. Never clip the answer; it remains intact in the body.
    let summary = if !preview.is_empty()
        && summary_lines(&format!("{with_preview} {failures}"))
            .lines()
            .count()
            <= 4
    {
        with_preview
    } else {
        format!("{opening} The complete champion answer follows below.")
    };
    Some(Parts {
        summary,
        body,
        appendix,
    })
}

fn grill(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let at = doc
        .secs
        .iter()
        .rposition(|s| s.title.starts_with("FINAL PLAN v"))?;
    // The exporter emits the appendix heading at the same level as its entries.
    // Parsing may discard that empty heading; the final-plan section still owns
    // the deliverable, and the following attributed questions own the evidence.
    let end = doc
        .index("Complete attributed question-and-answer appendix")
        .filter(|&i| i > at)
        .or_else(|| {
            doc.secs
                .iter()
                .enumerate()
                .skip(at + 1)
                .find(|(_, s)| s.title.starts_with('@') && s.title.contains(" · question "))
                .map(|(i, _)| i)
        })
        .unwrap_or(at + 1);
    let questions = doc.secs[end..]
        .iter()
        .filter(|s| s.title.starts_with('@') && s.title.contains(" · question "))
        .count();
    let leader = doc
        .secs
        .iter()
        .find_map(|s| s.title.strip_prefix("Grill · leader @"));
    let mut sources = String::new();
    for section in &doc.secs[..at] {
        if let Some(member) = section.title.strip_prefix("Answer · ") {
            let label = if leader == Some(member) {
                "Selected source proposal, not the selected final plan"
            } else if leader.is_some() {
                "Unselected source proposal"
            } else {
                "Source proposal; selection unknown"
            };
            let _ = writeln!(
                sources,
                "### {label} by {member}\n\nLater questions and rebuilding did not validate this source proposal.\n\n{}\n",
                super::advice::GRILL
            );
            super::readable::verbatim(&mut sources, section.body.trim());
        } else if section.title.starts_with("Plan v") {
            let _ = writeln!(
                sources,
                "### Earlier plan version\n\n{}\n",
                super::advice::GRILL
            );
            sources.push_str(&sec_md(section, 1));
        }
    }
    Some(Parts {
        summary: format!(
            "{} The final plan was revised through {}. Review the answers before using it.",
            "Untested model procedure; not run or safety-verified by Squad.",
            plural(questions, "attributed question", "attributed questions")
        ),
        body: format!(
            "### Selected final plan — {}\n\n{}\n\n{}\n",
            doc.secs[at]
                .title
                .split(" · ")
                .next()
                .unwrap_or("Final plan"),
            super::advice::GRILL,
            clean(&doc.secs[at].body)
        ),
        appendix: format!(
            "{}{}",
            doc.span(
                end,
                doc.secs[end..]
                    .iter()
                    .position(|s| s.title.starts_with("Grill round "))
                    .map_or(doc.secs.len(), |i| end + i),
            ),
            sources
        ),
    })
}

fn census(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let full: String = doc.secs.last()?.body.clone();
    let from = full.lines().position(|l| l.starts_with("CENSUS · pass "))?;
    let lines: Vec<&str> = full.lines().skip(from).collect();
    let to = lines
        .iter()
        .rposition(|l| l.contains(" · reporting"))
        .unwrap_or(lines.len());
    let report = lines[..to]
        .iter()
        .copied()
        .filter(|line| !line.starts_with("Chao1 provenance:"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut it = report.lines();
    let head = it.next().unwrap_or("").to_owned();
    let rest: String = it.collect::<Vec<_>>().join("\n");
    let rest = rest
        .replace(" still unfound.", " gaps still unfound.")
        .replace(
            "Nothing found yet.",
            "Found 0 confirmed gaps. Nothing found yet.",
        );
    let rest = regex::Regex::new(r"Found (\d+);")
        .expect("constant count pattern")
        .replace_all(&rest, |caps: &regex::Captures<'_>| {
            format!(
                "Found {} {};",
                &caps[1],
                if &caps[1] == "1" { "gap" } else { "gaps" }
            )
        })
        .into_owned();
    let found = rest
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("")
        .to_owned();
    let counts = regex::Regex::new(r"Count qualifications: (\d+) confirmed ledger gaps; (\d+) unresolved ledger gaps; (\d+) separate rating-stage discoveries\.")
        .expect("typed Census count line");
    let qualifications = counts.captures(&rest).map(|counts| {
        let missing = rest.lines().filter(|line| line.starts_with("Missing:")).collect::<Vec<_>>().join(" ");
        let confirmed = counts[1].parse::<usize>().unwrap_or(0);
        let additions = counts[3].parse::<usize>().unwrap_or(0);
        format!("{}Found {} gaps: {confirmed} confirmed in ledger + {additions} rating-stage discoveries; {} ledger gaps unresolved. {missing}",
            if found.contains("Nothing found yet.") { "Nothing found yet. " } else { "" },
            confirmed + additions, &counts[2])
    });
    let body = format!("**{head}**\n\n{}", clean(&rest));
    let mut appendix = String::new();
    for s in doc.prefixed("Plan version") {
        appendix.push_str(&sec_md(s, 0));
    }
    Some(Parts {
        summary: qualifications.unwrap_or_else(|| format!("{head}. {found}").replace("..", ".")),
        body,
        appendix,
    })
}

fn crosscheck(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let ledger_at = doc
        .secs
        .iter()
        .rposition(|s| s.title == "Coverage ledger")?;
    let ruling = &doc.secs[ledger_at];
    let mut groups: Vec<(String, usize)> = Vec::new();
    let mut lines = ruling.body.lines().peekable();
    let mut extra = String::new();
    while let Some(line) = lines.next() {
        let Some(item) = line.strip_prefix("- ") else {
            continue;
        };
        if item.starts_with("Residual risk:") {
            continue;
        }
        let kind = if ["gap:", "covered:", "inapplicable:", "risk:", "open:"]
            .iter()
            .any(|status| item.starts_with(status))
        {
            item
        } else {
            item.split_once(" · ").map_or(item, |(_, kind)| kind)
        };
        if !["gap:", "covered:", "inapplicable:", "risk:", "open:"]
            .iter()
            .any(|status| kind.starts_with(status))
        {
            continue;
        }
        let kind = kind.to_owned();
        let fix = lines
            .peek()
            .and_then(|l| l.trim().strip_prefix("Proposed fix: "))
            .map(str::to_owned);
        if fix.is_some() {
            lines.next();
        }
        let key = match fix {
            Some(f) => format!("{kind} → fix: {f}"),
            None => kind,
        };
        if item.starts_with("Addition ") {
            let _ = writeln!(extra, "- {}", retain_identities(&key));
        } else if let Some(g) = groups.iter_mut().find(|g| g.0 == key) {
            g.1 += 1;
        } else {
            groups.push((key, 1));
        }
    }
    let total: usize = groups
        .iter()
        .filter(|(kind, _)| kind.starts_with("gap:"))
        .map(|g| g.1)
        .sum();
    let mut body = String::from("### Final coverage findings\n\n| Finding | Count |\n|---|---:|\n");
    for (k, n) in &groups {
        let _ = writeln!(body, "| {} | {n} |", k.replace('|', "\\|"));
    }
    if !extra.is_empty() {
        let _ = write!(body, "\n### Additions\n\n{extra}");
    }
    let tail = doc.secs[ledger_at].body.lines().filter(|l| {
        !l.starts_with("- ")
            && !l.trim().starts_with(['>'])
            && !l.trim().starts_with("Acceptance:")
            && !l.trim().starts_with("Proposed fix:")
            && !l.trim().is_empty()
    });
    let tail: Vec<&str> = tail.collect();
    if !tail.is_empty() {
        let _ = write!(body, "\n### Audit\n\n{}\n", tail.join("\n\n"));
    }
    let clean_audit = tail.iter().any(|l| l.contains("Clean audit: true"));
    let summary = format!(
        "{} {} found on the coverage grid; the closure audit {}.",
        super::advice::CROSSCHECK_SUMMARY,
        plural(total, "gap", "gaps"),
        if clean_audit {
            "passed"
        } else {
            "needs review"
        }
    );
    body.insert_str(0, &format!("{}\n\n", super::advice::CROSSCHECK));
    let mut appendix = String::new();
    for source in doc
        .secs
        .iter()
        .filter(|section| section.title == "Source plan")
    {
        appendix.push_str(&sec_md(source, 0));
    }
    appendix.push_str(&sec_md(&doc.secs[ledger_at], 0));
    for ruling in doc.secs.iter().filter(|section| section.title == "Ruling") {
        appendix.push_str(&sec_md(ruling, 0));
    }
    Some(Parts {
        summary,
        body,
        appendix,
    })
}

fn probe(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let tree = doc.index("Decision tree")?;
    let end = doc.index("Probe · complete").unwrap_or(doc.secs.len());
    let body = doc.span(tree, end);
    let limitation = doc
        .secs
        .get(tree..end)?
        .iter()
        .rev()
        .find(|s| s.title == "Limitation")
        .map(|s| clean(&s.body));
    let mut possibilities = std::collections::BTreeSet::new();
    for section in doc.secs.get(tree..end)? {
        let Some((_, tail)) = section.body.split_once("Remaining possibilities:") else {
            continue;
        };
        let inline = tail.lines().next().unwrap_or("").trim();
        let names: Vec<_> = if inline.is_empty() {
            tail.trim_start()
                .lines()
                .take_while(|line| line.starts_with("- "))
                .filter_map(|line| line.strip_prefix("- "))
                .collect()
        } else {
            inline.split(", ").collect()
        };
        possibilities.extend(
            names
                .into_iter()
                .filter(|name| !name.is_empty() && !matches!(*name, "none" | "—"))
                .map(str::to_owned),
        );
    }
    let has_checks = doc.secs[tree..end].iter().any(|s| {
        s.body
            .lines()
            .any(|line| line.starts_with("Check ") && line.contains(": measure "))
    });
    let guidance = if has_checks {
        "Follow its checks within the diagnostic brief."
    } else {
        "No discriminating check survived. Inspect the accepted evidence, revise the diagnostic brief and start a new Probe, or stop."
    };
    let summary = format!(
        "{} remaining in the decision tree. {guidance}{}",
        plural(possibilities.len(), "possibility", "possibilities"),
        limitation
            .and_then(|l| l.lines().next().map(|f| format!(" {f}.")))
            .unwrap_or_default()
    );
    // Accepted source fields are separate nested sections (procedures, outcome
    // definitions, assumptions and safety notes), not just item title sections.
    let appendix = doc.secs[..tree]
        .iter()
        .filter(|section| !matches!(section.title.as_str(), "Squad transcript" | "Probe"))
        .map(|section| sec_md(section, 0))
        .collect();
    Some(Parts {
        summary,
        body,
        appendix,
    })
}

fn forge(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let h1 = doc.secs.first()?;
    let mut paras = h1.body.trim().splitn(2, "\n\n");
    let verdict = paras.next()?.trim().to_owned();
    let artifact = paras.next().unwrap_or("").trim().to_owned();
    let stop = doc.index("Ballot label maps").unwrap_or(doc.secs.len());
    let mut appendix = String::new();
    for section in &doc.secs[1..stop.max(1)] {
        if section.title != "Provenance" {
            appendix.push_str(&sec_md(section, 0));
        }
    }
    if let Some(provenance) = doc.find("Provenance") {
        let _ = write!(
            appendix,
            "\n### Run provenance\n\n{}",
            clean(&provenance.body)
        );
    }
    let mut authored_artifact = String::new();
    if !artifact.is_empty() {
        if artifact.starts_with("````") {
            authored_artifact.push_str(&artifact);
        } else {
            super::readable::verbatim(&mut authored_artifact, &artifact);
        }
    }
    Some(Parts {
        summary: format!(
            "{} selected. {verdict}",
            plural(
                usize::from(!artifact.trim().is_empty()),
                "winning draft",
                "winning drafts"
            )
        ),
        body: authored_artifact,
        appendix,
    })
}

fn forecast(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let h1 = doc.secs.first()?;
    let pooled = h1
        .body
        .lines()
        .find(|l| l.starts_with("Pooled probability:"))?
        .replace("**", "");
    let question = h1
        .body
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .to_owned();
    let stop = doc
        .secs
        .iter()
        .position(|s| s.title.starts_with("forecast."))
        .unwrap_or(doc.secs.len());
    let mut body = clean(&h1.body);
    for s in doc.secs.get(1..stop)? {
        body.push_str("\n\n");
        body.push_str(&sec_md(s, 1));
    }
    let mut appendix = String::new();
    for s in doc.secs[stop..].iter().filter(|s| {
        s.title.starts_with("forecast.frame")
            || s.title.starts_with("forecast.estimate")
            || s.title.starts_with("forecast.revise")
    }) {
        appendix.push_str(&sec_md(s, 0));
    }
    let spread = h1
        .body
        .lines()
        .find(|l| l.starts_with("Spread of the room"))
        .unwrap_or("");
    Some(Parts {
        summary: format!(
            "{} pooled. {question} {pooled}. {spread}",
            plural(
                super::readable::table_column(&h1.body, "Member").len(),
                "member forecast",
                "member forecasts"
            )
        )
        .trim()
        .to_owned(),
        body: squeeze(&body),
        appendix,
    })
}

fn decide(doc: &Doc, meta: &ResultMeta) -> Option<Parts> {
    let h1 = doc.secs.first()?;
    let stop = doc
        .index("Committed proposals and tally inputs")
        .unwrap_or(doc.secs.len());
    let winner = h1
        .body
        .lines()
        .find_map(|l| l.strip_prefix("Winner: "))?
        .trim()
        .to_owned();
    let how = h1
        .body
        .lines()
        .skip_while(|l| !l.starts_with("Winner: "))
        .nth(1)
        .unwrap_or("")
        .to_owned();
    let label = winner;
    let mut body = clean(&h1.body.replace("DECIDE\n", ""));
    if meta.partial
        && h1.body.lines().any(|line| {
            matches!(
                line.trim(),
                "Status: failed" | "Status: stopped" | "Status: cancelled"
            )
        })
    {
        body.insert_str(0, "Partial result: the accepted score matrix is saved below. The final judge explanation is missing.\n\n");
    }
    for s in doc.secs.get(1..stop)? {
        body.push_str("\n\n");
        body.push_str(&sec_md(s, 1));
    }
    let mut appendix = String::new();
    for s in doc.secs[stop..]
        .iter()
        .filter(|s| s.title.starts_with("decide.options") || s.title.starts_with("decide.criteria"))
    {
        appendix.push_str(&sec_md(s, 0));
    }
    Some(Parts {
        summary: format!(
            "{} ranked. Winner: {label}. {how}",
            plural(
                super::readable::table_column(
                    &h1.body
                        .lines()
                        .take_while(|line| !line.starts_with("SCORES"))
                        .collect::<Vec<_>>()
                        .join("\n"),
                    "Option"
                )
                .len(),
                "option",
                "options"
            )
        ),
        body,
        appendix,
    })
}

fn negotiate(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let h1 = doc.secs.first()?;
    let playbook = doc.index("PLAYBOOK")?;
    let mut body = String::new();
    let caveat = h1.body.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let _ = write!(body, "_{caveat}_\n\n");
    let _ = writeln!(body, "{}\n", super::advice::NEGOTIATE);
    for name in [
        "Our side",
        "Strategy sheet",
        "Public scenario",
        "Assumptions to confirm",
    ] {
        if let Some(s) = doc.find(name) {
            body.push_str(&sec_md(s, 1));
        }
    }
    body.push_str(&doc.span(playbook, doc.secs.len()));
    let opening = doc.find("Opening").and_then(|s| first_prose(&s.body));
    let tables = doc.prefixed("TABLE ").count();
    let summary = format!(
        "{} A rehearsal across {} against modelled counterparts{}. These are hypothetical counterparts, not facts.",
        super::advice::NEGOTIATE_SUMMARY,
        plural(tables, "table", "tables"),
        opening.map_or(String::new(), |o| format!("; the playbook opens: {}", o))
    );
    let mut appendix = String::new();
    // The playbook is the synthesis; retain the actual offers and rehearsal
    // exchanges beside it so readers can compare them with the original limits.
    for section in &doc.secs[..playbook] {
        if section.level > 1
            && !matches!(
                section.title.as_str(),
                "Our side" | "Strategy sheet" | "Public scenario" | "Assumptions to confirm"
            )
        {
            appendix.push_str(&sec_md(section, 0));
        }
    }
    Some(Parts {
        summary,
        body: squeeze(&body),
        appendix,
    })
}

fn negative_nancy(doc: &Doc, _meta: &ResultMeta) -> Option<Parts> {
    let at = doc
        .preamble
        .find("Reasons this will fail")
        .map(|i| &doc.preamble[i..])?;
    let summary = at
        .lines()
        .skip(1)
        .find(|l| !l.trim().is_empty())
        .unwrap_or("Review the surviving failure reasons before using the revision.")
        .to_owned();
    let stop = doc.index("Target snapshot").unwrap_or(doc.secs.len());
    let mut addressed = String::new();
    let mut open = String::new();
    let mut history = String::new();
    // The revised plan can contain its own Markdown headings, so it may span
    // several parsed sections (or the preamble when there are no findings).
    let source = format!(
        "{}{}",
        doc.preamble,
        doc.secs
            .iter()
            .map(|s| { format!("{} {}\n{}", "#".repeat(s.level), s.title, s.body) })
            .collect::<String>()
    );
    let (plan, dispositions) = source
        .split_once("REVISED PLAN\n\n")
        .map(|(_, tail)| {
            tail.split_once("\n\nWhat the author proposes to address\n")
                .or_else(|| tail.split_once("\n\nWhat the revision fixed\n"))
                .unwrap_or((tail, ""))
        })
        .unwrap_or(("No revised plan recorded.", ""));
    for section in &doc.secs[..stop] {
        let fields = section.title.split(" · ").collect::<Vec<_>>();
        if fields.len() < 5 {
            continue;
        }
        let mut members = std::collections::BTreeSet::new();
        let mut occurrences = Vec::new();
        for line in section.body.lines().take_while(|l| *l != "REVISED PLAN") {
            if let Some((member, rest)) = line.strip_prefix("- @").and_then(|l| l.split_once(',')) {
                members.insert(member);
                occurrences.push(rest);
            }
        }
        let latest = occurrences.iter().copied().max_by_key(|rest| {
            let round = rest
                .split_once("round ")
                .and_then(|(_, tail)| tail.split(':').next())
                .and_then(|round| round.trim().parse::<u32>().ok())
                .unwrap_or(0);
            (rest.contains("after revision"), round)
        });
        let evidence = latest.and_then(|rest| rest.split_once(": ").map(|(_, text)| text));
        let prefix = format!("- {} · ", fields[1]);
        let handling = dispositions
            .lines()
            .find(|l| l.starts_with(&prefix))
            .and_then(|l| l.split_once(": ").map(|(_, why)| why))
            .unwrap_or("Unresolved; verify before release.");
        let who = if members.is_empty() {
            String::new()
        } else {
            format!(
                " Raised by {}.",
                members.into_iter().collect::<Vec<_>>().join(", ")
            )
        };
        let caption = evidence
            .and_then(|detail| {
                squad_protocol::human::distinct_finding_description(fields[2], detail)
            })
            .map_or_else(
                || {
                    format!(
                        "**{}**{}",
                        fields[2],
                        if fields[2].ends_with(['.', '!', '?', '。', '！', '？']) {
                            ""
                        } else {
                            "."
                        }
                    )
                },
                |detail| format!("**{}:** {detail}", fields[2]),
            );
        let stage = latest
            .map(|rest| rest.split_once(':').map_or(rest, |(label, _)| label).trim())
            .unwrap_or("stage not recorded");
        let line = format!(
            "- {caption}{who} Author proposes to address: {handling} Latest evidence: {stage}.\n"
        );
        // Historical evidence is supporting material, not the current risk
        // summary: preserve all accepted words without presenting stale evidence
        // as the latest observation or repeating the risk's title in the summary.
        let _ = writeln!(history, "\n### Evidence history — {}\n", fields[2]);
        for occurrence in section
            .body
            .lines()
            .take_while(|line| *line != "REVISED PLAN")
        {
            if let Some((member, rest)) = occurrence
                .strip_prefix("- @")
                .and_then(|line| line.split_once(','))
            {
                let (stage, detail) = rest
                    .split_once(": ")
                    .unwrap_or((rest, "No additional evidence recorded."));
                let _ = writeln!(history, "\nEvidence from @{}, {}:\n", member, stage.trim());
                super::readable::verbatim(&mut history, detail);
            }
        }
        if fields[4].to_lowercase().contains("fixed")
            || fields[4].contains("author proposes to address")
        {
            addressed.push_str(&line);
        } else {
            open.push_str(&line);
        }
    }
    if addressed.is_empty() {
        addressed.push_str("- None recorded.\n");
    }
    if open.is_empty() {
        open.push_str("- None recorded.\n");
    }
    let mut quoted_plan = String::new();
    super::readable::verbatim(&mut quoted_plan, plan);
    let body = format!(
        "### Revised plan\n\n{}\n\n### Risks the author proposes to address\n\n{addressed}\n### Risks still open\n\n{open}",
        quoted_plan
    );
    let mut appendix = doc
        .find("Target snapshot")
        .map(|s| sec_md(s, 0))
        .unwrap_or_default();
    appendix.push_str(&history);
    Some(Parts {
        summary,
        body: squeeze(&body),
        appendix,
    })
}

fn blow_it_up(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let h1_body = &doc.preamble;
    let at = h1_body.find("WHAT SURVIVED").map(|i| &h1_body[i..])?;
    let mut body = clean(at);
    let stop = doc.index("Target snapshot").unwrap_or(doc.secs.len());
    let mut vectors = doc.secs[..stop]
        .iter()
        .filter(|s| s.title.contains(" · score ") || s.title.contains(" · risk score "))
        .peekable();
    let top = vectors.peek().map(|s| s.title.clone());
    let n = doc.secs[..stop]
        .iter()
        .filter(|s| s.title.contains(" · score ") || s.title.contains(" · risk score "))
        .count();
    for s in &doc.secs[..stop] {
        body.push_str("\n\n");
        body.push_str(&sec_md(s, 0));
    }
    let mut statuses = std::collections::BTreeMap::<String, usize>::new();
    for section in &doc.secs[..stop] {
        if section.title.contains(" · score ") || section.title.contains(" · risk score ") {
            let status = section
                .body
                .lines()
                .find_map(|line| line.strip_prefix("Rebuttal: "))
                .and_then(|line| line.split('.').next())
                .unwrap_or("unruled")
                .trim();
            *statuses.entry(status.to_owned()).or_default() += 1;
        }
    }
    let breakdown = statuses
        .into_iter()
        .map(|(status, n)| format!("{n} {status}"))
        .collect::<Vec<_>>()
        .join(" · ");
    let summary = format!(
        "{}: {breakdown}{}.",
        plural(
            n,
            "retained consolidated finding",
            "retained consolidated findings"
        ),
        top.map_or(String::new(), |t| format!("; the worst is {t}"))
    );
    let mut appendix = String::new();
    if let Some(s) = doc.find("Target snapshot") {
        appendix.push_str(&sec_md(s, 0));
    }
    if let Some(s) = doc.find("Private lens draw") {
        appendix.push_str(&sec_md(s, 0));
    }
    Some(Parts {
        summary,
        body: squeeze(&body),
        appendix,
    })
}

fn rank(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let order = doc.find("ORDER")?;
    let mut names = std::collections::BTreeMap::new();
    let readable_order = order
        .body
        .lines()
        .map(|line| {
            if let Some((position, rest)) = line.split_once(". ")
                && position.chars().all(|c| c.is_ascii_digit())
                && let Some((id, item)) = rest.split_once(" — ")
            {
                let address = id.strip_prefix("Item ").or_else(|| id.strip_prefix('I'));
                if !address.is_some_and(|number| {
                    !number.is_empty() && number.chars().all(|c| c.is_ascii_digit())
                }) {
                    return line.to_owned();
                }
                let name = item.split(" (score ").next().unwrap_or(item);
                names.insert(id.to_owned(), name.to_owned());
                format!("{position}. {item}")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let top = readable_order.lines().find_map(|l| l.strip_prefix("1. "))?;
    let mut body = format!("### Order\n\n{readable_order}\n");
    if let Some(why) = doc.find("Why the top items") {
        body.push_str("\n### Why the top items\n\n");
        for line in why.body.lines() {
            let shown = line
                .strip_prefix("- ")
                .and_then(|l| l.split_once(": "))
                .and_then(|(id, reason)| names.get(id).map(|name| format!("- {name}: {reason}")))
                .unwrap_or_else(|| line.to_owned());
            let _ = writeln!(body, "{shown}");
        }
    }
    let participation = doc
        .secs
        .iter()
        .flat_map(|section| section.body.lines())
        .filter_map(|line| {
            if line.starts_with("Judgments returned: ") {
                Some(line.to_owned())
            } else {
                line.strip_prefix("Skipped at rank.compare: ")
                    .map(|members| format!("Members without usable comparisons: {members}"))
            }
        })
        .collect::<Vec<_>>();
    if !participation.is_empty() {
        body.push_str("\n### Participation\n\n");
        body.push_str(&participation.join("\n\n"));
        body.push('\n');
    }
    let judgments = doc.find("All judgments").map_or(0, |s| bullets(&s.body));
    let cycles = doc
        .find("CYCLES")
        .map(|section| clean(&section.body))
        .unwrap_or_default();
    let audit = doc
        .find("All judgments")
        .map(|section| sec_md(section, 0))
        .unwrap_or_default();
    let mut appendix = format!(
        "{}.\n\n{}\n\n{}",
        plural(judgments, "pairwise judgment", "pairwise judgments"),
        cycles,
        audit
    );
    // Legacy audits retain the actual item addresses from the ORDER binding.
    // Resolve those bindings instead of guessing entity types from token shape.
    for (id, title) in &names {
        appendix = super::readable::replace_public_reference(&appendix, id, title);
    }
    if let Some(section) = doc.find("CYCLES") {
        for (index, line) in section
            .body
            .lines()
            .filter(|line| line.contains('→'))
            .enumerate()
        {
            if let Some((id, _)) = line.trim_start_matches("- ").split_once(':') {
                appendix = super::readable::replace_public_reference(
                    &appendix,
                    id,
                    &format!("Cycle {}", index + 1),
                );
            }
        }
    }
    if let Some(section) = doc.find("All judgments") {
        for (index, line) in section
            .body
            .lines()
            .filter(|line| line.starts_with("- @"))
            .enumerate()
        {
            if let Some(id) = line
                .split_whitespace()
                .nth(2)
                .and_then(|token| token.strip_suffix(':'))
            {
                appendix = super::readable::replace_public_reference(
                    &appendix,
                    id,
                    &format!("Comparison {}", index + 1),
                );
            }
        }
    }
    Some(Parts {
        summary: format!(
            "{} ranked; the top item is {}.",
            plural(
                readable_order
                    .lines()
                    .filter(|line| line.split_once(". ").is_some_and(
                        |(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())
                    ))
                    .count(),
                "item",
                "items"
            ),
            top.split(" (score ").next().unwrap_or(top)
        ),
        body: squeeze(&body),
        appendix,
    })
}

fn readback(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let status = doc
        .preamble
        .lines()
        .find(|l| !l.trim().is_empty())?
        .to_owned();
    let mut body = format!(
        "**{status}**\n\n{}\n\n",
        doc.preamble
            .lines()
            .filter(|l| l.starts_with("- "))
            .collect::<Vec<_>>()
            .join("\n")
    );
    for name in ["Final spec", "Convergence"] {
        body.push_str(&sec_md(doc.find(name)?, 1));
    }
    let open = bullets(&doc.preamble);
    let appendix = doc
        .secs
        .iter()
        .position(|s| s.title.starts_with("Round "))
        .map(|start| doc.span(start, doc.secs.len()))
        .unwrap_or_default();
    Some(Parts {
        summary: format!(
            "{status}. {} to settle before building from this spec. Resolve open readings in a revised spec and start a new Readback; this completed run no longer accepts answers.",
            plural(open, "open question", "open questions")
        ),
        body: squeeze(&body),
        appendix,
    })
}

fn debugging(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let h1 = doc.secs.first()?;
    let result = h1
        .body
        .lines()
        .find_map(|l| l.strip_prefix("Result: "))?
        .to_owned();
    let mut body = String::new();
    for name in ["Brief", "DIFFERENTIAL", "Report", "Suggested patch"] {
        if let Some(s) = doc.find(name) {
            body.push_str(&sec_md(s, 1));
        }
    }
    let mut appendix = String::new();
    for s in doc
        .secs
        .iter()
        .filter(|s| s.title == "Hypothesis tables" || s.title.starts_with("ROUND "))
    {
        appendix.push_str(&sec_md(s, 0));
    }
    Some(Parts {
        summary: format!(
            "{} {} assessed. Result: {result}.",
            super::advice::DEBUG_SUMMARY,
            plural(
                doc.find("DIFFERENTIAL")
                    .map_or(0, |section| super::readable::table_column(
                        &section.body,
                        "ID"
                    )
                    .len()),
                "hypothesis",
                "hypotheses"
            )
        ),
        body: squeeze(&body),
        appendix,
    })
}

fn trace(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let brief = doc.index("BRIEF")?;
    let stop = doc
        .index("Numbered source packet")
        .unwrap_or(doc.secs.len());
    let body = doc.span(brief, stop);
    let result = doc
        .secs
        .first()?
        .body
        .lines()
        .find_map(|l| l.strip_prefix("Result: "))
        .unwrap_or("complete")
        .to_owned();
    // A damaged export can reorder headings; reject reversed section ranges.
    let claims = doc
        .secs
        .get(brief..stop)?
        .iter()
        .filter(|s| s.title.starts_with('['))
        .count();
    let gist = doc
        .secs
        .get(brief + 1..stop)?
        .iter()
        .find_map(|s| first_prose(&s.body))
        .unwrap_or_default();
    let mut appendix = String::new();
    if let Some(s) = doc.find("Numbered source packet") {
        appendix.push_str(
            &doc.span(
                doc.index(&s.title)?,
                doc.index("Extraction and verification evidence")
                    .unwrap_or(doc.secs.len()),
            ),
        );
    }
    Some(Parts {
        summary: format!(
            "Trace {result}: {} checked against the source packet. {gist}",
            plural(claims, "claim", "claims")
        ),
        body,
        appendix,
    })
}

fn tune(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let h1 = doc.secs.first()?;
    let headline = h1
        .body
        .lines()
        .find(|l| !l.trim().is_empty())?
        .replace('`', "");
    let mut body = format!("{}\n\n", headline);
    for name in ["Winning prompt", "Diff", "Lineage", "Held-out scores"] {
        if let Some(s) = doc.find(name) {
            body.push_str(&sec_md(s, 1));
        }
    }
    let mut appendix = String::new();
    for name in ["Train scores (last sheet)", "Generations"] {
        if let Some(s) = doc.find(name) {
            appendix.push_str(&sec_md(s, 0));
        }
    }
    Some(Parts {
        summary: format!(
            "{} scored. {headline}",
            plural(
                doc.find("Held-out scores")
                    .map_or(0, |section| super::readable::table_column(
                        &section.body,
                        "Case"
                    )
                    .into_iter()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()),
                "held-out case",
                "held-out cases"
            )
        ),
        body: squeeze(&body),
        appendix,
    })
}

fn prd(doc: &Doc, _: &ResultMeta) -> Option<Parts> {
    let h1 = doc.secs.first()?;
    let stop = doc.index("Appendix")?;
    let end = doc.index("Full contest record").unwrap_or(doc.secs.len());
    let mut body = format!("# {}\n\n{}", h1.title, clean(&h1.body));
    for s in doc.secs.get(1..stop)? {
        body.push_str("\n\n");
        body.push_str(&sec_md(s, 1));
    }
    let milestones = doc
        .secs
        .get(1..stop)?
        .iter()
        .filter(|s| s.level == 3 && s.title.starts_with('M'))
        .count();
    let done = doc
        .find("Definition of done")
        .map_or(0, |s| bullets(&s.body));
    let checks = h1
        .body
        .lines()
        .find(|line| line.starts_with("Checks ") || line.starts_with("PRD structure checks "))
        .unwrap_or("")
        .replace("Checks passed:", "PRD structure checks passed:");
    let appendix = doc.span(stop + 1, end);
    // The deliverable already carries its own title; demote it under "Full result".
    let body = body.replacen(
        &format!("# {}\n\n", h1.title),
        &format!("### {}\n\n", h1.title),
        1,
    );
    let summarized = doc
        .secs
        .iter()
        .any(|section| super::bass_ackwards_prd::has_input_coverage(&section.body));
    let summary = if summarized {
        super::bass_ackwards_prd::document_summary(milestones, done, &checks)
    } else {
        format!(
            "A PRD for “{}” with {} and {}.\n{checks}",
            h1.title,
            plural(milestones, "milestone", "milestones"),
            plural(done, "definition-of-done item", "definition-of-done items")
        )
    };
    Some(Parts {
        summary,
        body: squeeze(&body),
        appendix: format!("### Appendix from the PRD\n\n{appendix}"),
    })
}

/// Everything that exists, in human terms, for a contest that did not finish.
fn partial(doc: &Doc, meta: &ResultMeta) -> Parts {
    let min = doc.secs.iter().map(|s| s.level).min().unwrap_or(3);
    let shift = 3usize.saturating_sub(min);
    let mut body = clean(&doc.preamble);
    let evidence_at = doc.index("Full contest record").unwrap_or(doc.secs.len());
    for section in &doc.secs[..evidence_at] {
        let mut s = section.clone();
        if s.title.starts_with("forecast.frame")
            && let Some(raw) = s
                .body
                .trim()
                .strip_prefix("```json")
                .and_then(|raw| raw.trim().strip_suffix("```"))
            && let Ok(Value::Object(mut frame)) = serde_json::from_str::<Value>(raw)
        {
            // This is the typed frame's transport provenance, not a source
            // string that happens to resemble an identifier.
            frame.remove("references");
            s.body = format!(
                "```json\n{}\n```",
                serde_json::to_string(&frame).expect("frame serialization")
            );
        }
        let s = &s;
        if s.title == "Squad transcript" {
            body.push_str("\n\n");
            body.push_str(&clean(&s.body));
            continue;
        }
        if clean(&s.body).is_empty() && s.title.contains("state") {
            continue;
        }
        body.push_str("\n\n");
        if s.title.contains(" — ") && s.title.split(" — ").next().is_some_and(|t| t.contains('.'))
        {
            let label = s.title.split(" — ").next().unwrap_or("Accepted evidence");
            let label = label.split('.').next_back().unwrap_or(label);
            let _ = write!(body, "### {}\n\n{}", humanize(label), clean(&s.body));
        } else {
            body.push_str(&sec_md(s, shift));
        }
    }
    let outcome = doc
        .secs
        .iter()
        .flat_map(|s| s.body.lines())
        .chain(doc.preamble.lines())
        .find_map(|l| l.strip_prefix("Outcome: "))
        .map(|o| format!(" It ended as: {o}."))
        .unwrap_or_default();
    Parts {
        summary: format!(
            "This {} has not produced a final result.{outcome} Accepted evidence follows; nothing here is a verdict.",
            meta.label.to_lowercase()
        ),
        body: squeeze(&body),
        appendix: doc.secs[evidence_at..]
            .iter()
            .map(|s| format!("{} {}\n\n{}\n", "#".repeat(s.level.max(3)), s.title, s.body))
            .collect(),
    }
}

fn recorded_outcome(doc: &Doc) -> Option<String> {
    doc.secs
        .iter()
        .flat_map(|section| section.body.lines())
        .chain(doc.preamble.lines())
        .find_map(|line| {
            line.strip_prefix("Result: ")
                .or_else(|| line.strip_prefix("Outcome: "))
        })
        .map(str::to_owned)
}

/// An export whose layout this renderer does not know: kept whole, cleaned of JSON.
fn unrecognised(doc: &Doc, meta: &ResultMeta) -> Parts {
    let mut whole = partial(doc, meta);
    whole.summary = recorded_outcome(doc)
        .or_else(|| first_prose(&doc.preamble))
        .or_else(|| doc.secs.iter().find_map(|s| first_prose(&s.body)))
        .unwrap_or_else(|| "The full export is reproduced below.".into());
    whole
}

fn parts(kind: ContestKind, doc: &Doc, meta: &ResultMeta) -> Option<Parts> {
    if meta.partial {
        return if kind == ContestKind::Decide {
            Some(decide(doc, meta).unwrap_or_else(|| partial(doc, meta)))
        } else {
            Some(partial(doc, meta))
        };
    }
    match kind {
        ContestKind::Survey => survey(doc, meta),
        ContestKind::Debate => debate(doc, meta),
        ContestKind::Tournament => tournament(doc, meta),
        ContestKind::Grill => grill(doc, meta),
        ContestKind::Census => census(doc, meta),
        ContestKind::Crosscheck => crosscheck(doc, meta),
        ContestKind::Probe => probe(doc, meta),
        ContestKind::Forge => forge(doc, meta),
        ContestKind::Forecast => forecast(doc, meta),
        ContestKind::Decide => decide(doc, meta),
        ContestKind::Negotiate => negotiate(doc, meta),
        ContestKind::BlowItUp => blow_it_up(doc, meta),
        ContestKind::NegativeNancy => negative_nancy(doc, meta),
        ContestKind::Rank => rank(doc, meta),
        ContestKind::Readback => readback(doc, meta),
        ContestKind::Debugging => debugging(doc, meta),
        ContestKind::Trace => trace(doc, meta),
        ContestKind::Tune => tune(doc, meta),
        ContestKind::BassAckwardsPrd => prd(doc, meta),
    }
}

fn strip_note(full: &str) -> &str {
    if full.starts_with(EXPORT_NOTE_PREFIX) || full.starts_with("<!-- Squad /export · ") {
        full.split_once('\n').map_or("", |(_, rest)| rest)
    } else {
        full
    }
}
fn strip_saved_line(full: &str) -> &str {
    if full.starts_with("PRD saved to ") {
        full.split_once("\n\n").map_or(full, |(_, rest)| rest)
    } else {
        full
    }
}

#[cfg(test)]
#[test]
fn provider_details_do_not_override_rate_limit_status() {
    let typed = "## Call failure details · alice · attempt 1\n\nHTTP 429\n";
    let diagnostic = "## Provider diagnostic · alice\n\n> {\"provider_name\":\"fixture\",\"error\":\"provider prose sentinel\"}\n";
    for source in [typed.to_owned(), format!("{typed}\n{diagnostic}")] {
        let failure = failure_summary(&parse(&source)).join(" ");
        assert!(failure.contains("alice was rate limited"), "{failure}");
        assert!(!failure.contains("provider prose sentinel"), "{failure}");
        assert!(
            failure.contains("after the provider limit resets"),
            "{failure}"
        );
    }
}

fn failure_summary(doc: &Doc) -> Vec<String> {
    fn description(member: &str, reason: &str) -> String {
        let lower = reason.to_lowercase();
        let reason = if lower.contains("429")
            || ["rate limit", "rate_limit", "ratelimit"]
                .iter()
                .any(|text| lower.contains(text))
        {
            "was rate limited"
        } else if lower.contains("timeout") || lower.contains("timed out") {
            "did not reply before the time limit"
        } else if ["format", "parse", "invalid", "malformed", "unusable"]
            .iter()
            .any(|word| lower.contains(word))
        {
            "returned an unusable reply"
        } else if lower.contains("forfeit") {
            "forfeited after failing to provide a usable entry"
        } else {
            "could not complete a reply"
        };
        format!("{member} {reason}; that reply did not contribute to the result.")
    }
    let mut members = std::collections::BTreeMap::new();
    for section in doc.prefixed("Call failure details ·") {
        let member = section.title.split(" · ").nth(1).unwrap_or("A member");
        let classified = description(member, &section.body);
        if classified.contains("was rate limited") {
            members.insert(
                member.to_owned(),
                format!("{classified} A new run can be attempted after the provider limit resets."),
            );
            continue;
        }
        let specific = doc.prefixed("Provider diagnostic ·").find_map(|diagnostic| {
            let target = diagnostic.title.split(" · ").nth(1)?;
            if target != member && !target.ends_with(&format!("/{member}")) {
                return None;
            }
            let text = diagnostic.body.lines()
                .filter(|line| *line != super::tournament::ANSWER_MARKER)
                .map(|line| line.strip_prefix("> ").unwrap_or(line))
                .collect::<Vec<_>>().join("\n");
            let value: Value = serde_json::from_str(text.trim()).ok()?;
            let provider = value.pointer("/error/metadata/provider_name")
                .or_else(|| value.get("provider_name"))?.as_str()?;
            let raw = value.pointer("/error/metadata/raw").and_then(Value::as_str)
                .and_then(|raw| serde_json::from_str::<Value>(raw).ok());
            let message = raw.as_ref().and_then(|v| v.pointer("/error/message"))
                .or_else(|| value.pointer("/error/message"))
                .or_else(|| value.get("error"))?.as_str()?;
            let provider = if provider.len() <= 48
                && provider.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b' ' | b'_'))
            {
                format!("provider {provider}")
            } else {
                "provider".into()
            };
            let detail = if message.eq_ignore_ascii_case("unsupported message role") {
                ": unsupported message role"
            } else {
                ""
            };
            Some(format!("{member}'s {provider} rejected the request{detail}; that reply did not contribute to the result."))
        });
        members.insert(member.to_owned(), specific.unwrap_or(classified));
    }
    for section in &doc.secs {
        if (section.title.starts_with("Round ") || section.title.contains(" · round "))
            && section.body.trim_start().starts_with("Forfeit")
        {
            let member = if section.title.starts_with("Round ") {
                section.title.split(" · ").nth(2).unwrap_or("An entrant")
            } else {
                section.title.split(" · ").next().unwrap_or("A member")
            };
            members
                .entry(member.to_owned())
                .or_insert_with(|| description(member, &section.body));
        }
    }
    // A transport call can succeed while its reply fails the mode's format
    // contract. Those members are recorded by the report as skipped, not as
    // failed WorkState events.
    let mut missing = |text: &str, stage: Option<&str>| {
        for value in text.split(',') {
            let value = value
                .trim()
                .trim_start_matches("- ")
                .trim_start_matches('@');
            let member = value.split([':', ' ', '·', ';']).next().unwrap_or("");
            if member.parse::<squad_protocol::MemberNick>().is_ok() {
                members.entry(member.to_owned()).or_insert_with(|| stage.map_or_else(|| format!(
                    "{member} did not provide a usable reply for a required step; that reply did not contribute to the result."
                ), |stage| format!("{member} did not provide {stage}; it did not contribute to the result.")));
            }
        }
    };
    for section in &doc.secs {
        if section.title.starts_with("Skipped") {
            for line in section.body.lines().filter(|line| !line.trim().is_empty()) {
                missing(line, None);
            }
        }
        for line in section.body.lines() {
            let value = [
                "Skipped first forecasts: ",
                "Skipped interpretation: ",
                "Skipped members: ",
                "Skipped member ",
                "Skipped: ",
                "Missing: ",
                "Members without usable comparisons: ",
                "Skipped @",
            ]
            .iter()
            .find_map(|prefix| line.strip_prefix(prefix))
            .or_else(|| {
                line.strip_prefix("Skipped at ")
                    .and_then(|rest| rest.split_once(": ").map(|(_, members)| members))
            });
            if let Some(value) = value {
                missing(value, None);
            }
            if line.starts_with("DEGRADED ·") {
                for field in line.split(';') {
                    if let Some((stage, members)) = field.split_once(": ") {
                        missing(
                            members,
                            if stage.contains("first votes") {
                                Some("a first vote")
                            } else if stage.contains("answers") {
                                Some("a survey answer")
                            } else {
                                None
                            },
                        );
                    }
                }
            }
            if line.starts_with('@') && line.contains("did not supply only failure reasons:") {
                missing(line.split(',').next().unwrap_or(line), None);
            }
        }
    }
    for section in doc.prefixed("Second ballot · @") {
        let member = section.title.trim_start_matches("Second ballot · @").trim();
        if let Some(failure) = members.get_mut(member) {
            let reason = failure.split(';').next().unwrap_or(failure).to_owned();
            *failure = format!(
                "{reason}; that failed reply did not count, but the accepted second ballot contributed to the final tally."
            );
        }
    }
    members.into_values().collect()
}

fn participation_summary(summary: String, failures: &[String]) -> (String, String) {
    if failures.is_empty() {
        return (summary, String::new());
    }
    let complete = format!("{summary} {}", failures.join(" "));
    if summary_lines(&complete).lines().count() <= 4 {
        return (complete, String::new());
    }
    // Keep the outcome readable even when an entire roster fails. Every
    // member's explanation remains directly below it, without clipping.
    (
        format!(
            "{summary} {} had excluded replies; see participation details.",
            failures
                .iter()
                .filter_map(|failure| failure.split_whitespace().next())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        format!(
            "\n\n### Participation details\n\n{}\n",
            failures
                .iter()
                .map(|failure| format!("- {failure}"))
                .collect::<Vec<_>>()
                .join("\n")
        ),
    )
}

const RECORD_HEADING: &str = "\n\n## Complete record\n\n";

/// Title-first full evidence file. The plain Markdown record boundary lets the
/// result writer consume the original typed sections without parsing its summary.
#[cfg(test)]
pub(super) fn render_export(body: &str, kind: Option<ContestKind>) -> String {
    render_export_with_sources(body, kind, &[])
}
pub(super) fn render_export_with_sources(
    body: &str,
    kind: Option<ContestKind>,
    sources: &[super::owned::Source],
) -> String {
    let mut doc = parse(body);
    let failures = failure_summary(&doc);
    doc.secs.retain(|section| {
        !section.title.starts_with("Call failure details ·")
            && !section.title.starts_with("Provider diagnostic ·")
            && !section.title.starts_with("Skipped")
    });
    let meta = ResultMeta::default();
    let summary = kind.and_then(|kind| parts(kind, &doc, &meta)).filter(|parts| !parts.summary.trim().is_empty())
        .map_or_else(|| recorded_outcome(&doc).unwrap_or_else(|| if kind.is_some() {
            "No final outcome is available in this record. Accepted material and the current status are retained below.".into()
        } else { "Accepted replies and the available outcome are recorded below. Review the evidence before acting on this run.".into() }), |parts| parts.summary);
    let summary = mask_source_tokens(summary, sources.iter().map(|source| source.token.as_str()));
    let (summary, participation) = participation_summary(summary, &failures);
    let title = if kind == Some(ContestKind::BassAckwardsPrd) {
        body.lines()
            .find(|line| line.starts_with("# "))
            .unwrap_or("# PRD")
            .to_owned()
    } else {
        kind.map_or_else(
            || "# Squad transcript".into(),
            |kind| format!("# {}", squad_protocol::human::label(&kind)),
        )
    };
    let document = format!(
        "{title}\n\n{}{participation}{RECORD_HEADING}{body}\n## Run details\n\n{}",
        summary_lines(&summary),
        export_note()
    );
    let document = if kind == Some(ContestKind::BassAckwardsPrd) {
        super::bass_ackwards_prd::top_input_coverage(&document)
    } else {
        document
    };
    super::readable::document(&document)
}

fn partial_public_artifacts(doc: &Doc, details: usize, kind: ContestKind) -> Vec<Sec> {
    let mut kept = Vec::new();
    let mut private_group = None;
    for section in &doc.secs[details + 1..] {
        if private_group.is_some_and(|level| section.level <= level) {
            private_group = None;
        }
        if section.title == "Full contest record" {
            private_group = Some(section.level);
        }
        if private_group.is_some() {
            continue;
        }
        let Some((mode, stage)) = section
            .title
            .split_whitespace()
            .next()
            .and_then(|name| name.split_once('.'))
        else {
            continue;
        };
        if mode != kind.as_str()
            || !matches!(
                stage,
                "frame"
                    | "draft"
                    | "estimate"
                    | "revise"
                    | "options"
                    | "criteria"
                    | "interpretation"
                    | "extraction"
                    | "verdict"
                    | "hypotheses"
                    | "tests"
                    | "result"
                    | "round"
                    | "plan"
                    | "playbook"
                    | "revision"
                    | "attack"
                    | "challenge"
                    | "final"
                    | "tally"
            )
        {
            continue;
        }
        let author = section
            .title
            .split(" · ")
            .nth(1)
            .or_else(|| section.title.split(" — ").nth(1));
        kept.push(Sec {
            level: 2,
            title: author.map_or_else(
                || humanize(stage),
                |author| format!("{} · {author}", humanize(stage)),
            ),
            body: section.body.clone(),
        });
    }
    kept
}

/// Render the shareable artifact. An export whose shape is not recognised is kept
/// whole, cleaned of JSON, rather than dropped.
pub fn render(full: &str, kind: ContestKind, meta: &ResultMeta) -> String {
    let recovered_prd =
        kind == ContestKind::BassAckwardsPrd && super::bass_ackwards_prd::has_input_coverage(full);
    let boundary = super::readable::heading_range(full, "## Complete record");
    let (record, exchange) = boundary.map_or((full, None), |range| {
        let summary = &full[..range.start];
        let exchange = (kind == ContestKind::Tournament)
            .then(|| {
                super::readable::heading_range(summary, super::TOURNAMENT_EXCHANGE_HEADING.trim())
            })
            .flatten()
            .map(|range| summary[range.start..].trim_end());
        (full[range.end..].trim_start_matches('\n'), exchange)
    });
    let with_exchange = |mut rendered: String| {
        if let Some(exchange) = exchange
            && let Some(details) = super::readable::heading_range(&rendered, "## Run details")
        {
            rendered.insert_str(details.start, &format!("{exchange}\n\n"));
        }
        rendered
    };
    let full = strip_saved_line(strip_note(record));
    // The second line is an app-owned header field, never an answer body.
    // Authored prose, including fake metadata, stays in literal answer blocks.
    let mut header = full.splitn(3, '\n');
    let title = header.next().unwrap_or_default();
    let field = header.next().unwrap_or_default();
    let header_doc = (title.starts_with("# ")
        && super::advice::Provenance::parse_header(field).is_some())
    .then(|| parse(full));
    let details = header_doc.as_ref().and_then(|doc| doc.index("Run details"));
    let owned_header = details.is_some();
    if let Some(details) = details
        && let Some(doc) = &header_doc
        && !doc.secs[details + 1..]
            .iter()
            .any(|section| section.title == "Document metadata")
    {
        return super::readable::visible_controls(full);
    }
    let named = if owned_header {
        format!("{title}\n{}", header.next().unwrap_or_default())
    } else {
        full.to_owned()
    };
    let mut doc = parse(strip_saved_line(strip_note(&named)));
    doc.secs
        .retain(|section| section.title != "Managed session provenance");
    let call_failure_details = if kind == ContestKind::Tournament {
        doc.index("Call failure details")
            .map(|index| doc.secs.remove(index).body)
    } else {
        None
    };
    let retained_prd_records = if kind == ContestKind::BassAckwardsPrd {
        doc.index("Saved contest references")
            .map(|index| doc.secs.remove(index).body)
    } else {
        None
    };
    if recovered_prd
        && !super::bass_ackwards_prd::has_input_coverage(&named)
        && let Some(title) = doc.secs.first_mut()
    {
        title.body.push_str("\n\n");
        title
            .body
            .push_str(super::bass_ackwards_prd::INPUT_COVERAGE_NOTICE);
    }
    // Export-owned facts come from the complete committed snapshot, including
    // when the caller's live event page no longer contains earlier receipts.
    let owned_meta = doc.index("Run details").and_then(|details| {
        doc.secs[details + 1..]
            .iter()
            .rev()
            .find(|section| section.title == "Document metadata")
            .and_then(|section| {
                section
                    .body
                    .trim()
                    .strip_prefix("```json\n")
                    .and_then(|body| body.strip_suffix("\n```"))
            })
            .and_then(|body| serde_json::from_str::<ResultMeta>(body).ok())
            .filter(|owned| {
                owned.scope == kind.as_str()
                    && meta.contest_id.as_ref().is_none_or(|id| {
                        owned.contest_id.as_ref() == Some(id)
                            || (kind == ContestKind::Tune && owned.contest_id.is_none())
                    })
            })
    });
    let has_owned_meta = owned_meta.is_some();
    let mut display_meta = owned_meta.unwrap_or_else(|| meta.clone());
    if let Some(source_document) = display_meta.source_document.take() {
        return with_exchange(render(&source_document, kind, &display_meta));
    }
    if kind == ContestKind::Debate && display_meta.judge.is_none() {
        display_meta.judge = doc.prefixed("Verdict ·").find_map(|section| {
            section
                .title
                .split_once("judge ")
                .map(|(_, binding)| binding.to_owned())
        });
    }
    if kind == ContestKind::Decide
        && !has_owned_meta
        && doc.secs.iter().any(|s| {
            s.body.lines().any(|line| {
                matches!(
                    line.trim(),
                    "Status: failed" | "Status: stopped" | "Status: cancelled"
                )
            })
        })
    {
        display_meta.partial = true;
        display_meta.status = doc
            .secs
            .iter()
            .flat_map(|s| s.body.lines())
            .find_map(|line| line.trim().strip_prefix("Status: "))
            .map(str::to_owned);
    }
    let meta = &display_meta;

    doc.secs
        .retain(|s| s.title != "Saved follow-up raw evidence");
    let verbatim = doc
        .index("Run details")
        .map(|details| {
            doc.secs[details + 1..]
                .iter()
                .enumerate()
                .filter(|(_, section)| {
                    matches!(
                        section.title.as_str(),
                        "Verbatim source" | "Verbatim user input" | "Original markers"
                    )
                })
                .map(|(offset, section)| {
                    let start = details + 1 + offset;
                    let end = doc.secs[start + 1..]
                        .iter()
                        .position(|child| child.level <= section.level)
                        .map_or(doc.secs.len(), |offset| start + 1 + offset);
                    doc.secs[start..end]
                        .iter()
                        .map(|section| {
                            let mut source =
                                format!("{} {}\n\n", "#".repeat(section.level), section.title);
                            if section.body.trim_start().starts_with(['`', '~']) {
                                source.push_str(&section.body);
                            } else {
                                super::readable::verbatim(&mut source, section.body.trim());
                            }
                            source
                        })
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    let partial_evidence = if meta.partial {
        doc.index("Run details")
            .map(|details| partial_public_artifacts(&doc, details, kind))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let failures = failure_summary(&doc);
    if !failures.is_empty() {
        doc.secs
            .retain(|section| !section.title.starts_with("Skipped"));
        for section in &mut doc.secs {
            section.body = map_generated(&section.body, |prose| {
                let body = prose
                    .replace(" · No critique (forfeit)", "")
                    .replace(" · forfeit", "");
                body.lines()
                    .filter_map(|line| {
                        if line.starts_with("DEGRADED ·") {
                            Some("Reduced participation.")
                        } else if line.starts_with("Members without usable comparisons:")
                            || (line.starts_with("Missing:") && kind != ContestKind::Census)
                            || line.starts_with("Skipped")
                        {
                            None
                        } else {
                            Some(line)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            });
        }
    }
    if let Some(details) = doc.index("Run details") {
        doc.secs.truncate(details);
        doc.secs.extend(partial_evidence);
    }
    doc.secs.retain(|s| {
        !s.title.starts_with("Call failure details ·")
            && !s.title.starts_with("Provider diagnostic ·")
    });
    let mut parts = parts(kind, &doc, meta).unwrap_or_else(|| unrecognised(&doc, meta));
    parts.summary = mask_source_tokens(
        std::mem::take(&mut parts.summary),
        meta.sources.iter().map(|source| source.token.as_str()),
    );
    let (summary, participation) = participation_summary(parts.summary, &failures);
    parts.summary = summary;
    parts.body.insert_str(0, &participation);
    let rendered = if kind == ContestKind::BassAckwardsPrd
        && !meta.partial
        && doc.index("Appendix").is_some_and(|index| index > 0)
    {
        let mut prd = String::new();
        let legacy = doc
            .secs
            .first()
            .is_some_and(|s| s.body.contains("**End result:**"));
        if legacy {
            let overview = doc.secs.iter().rposition(|s| s.title == "Overview");
            if let Some(start) = overview {
                let _ = write!(
                    prd,
                    "# {}\n\n{}\n\n",
                    doc.secs[0].title,
                    clean(&doc.secs[start].body)
                );
                for sec in doc.secs[start..]
                    .iter()
                    .take_while(|s| s.title != "Appendix")
                {
                    prd.push_str(&sec_md(sec, 0));
                    if sec.title == "Overview"
                        && doc.find("Requirements").is_none()
                        && let Some(done) = doc.find("Definition of done")
                    {
                        let _ = write!(prd, "## Requirements\n\n{}\n\n", clean(&done.body));
                    }
                }
            } else {
                let _ = write!(
                    prd,
                    "# {}\n\nThis legacy PRD has no recorded Overview. Inspect the complete evidence before using it.\n\n",
                    doc.secs[0].title
                );
                for section in doc
                    .secs
                    .iter()
                    .skip(1)
                    .take_while(|s| s.title != "Appendix")
                {
                    prd.push_str(&sec_md(section, 0));
                }
            }
            prd.push_str(&super::bass_ackwards_prd::readable_risks(full));
        } else {
            for sec in doc.secs.iter().take_while(|s| s.title != "Appendix") {
                prd.push_str(&sec_md(sec, 0));
            }
        }
        // Open the PRD with the same short outcome summary as every other mode.
        if let Some((title, rest)) = prd.split_once("\n\n") {
            let rest = if rest.starts_with("A PRD with ") {
                rest.split_once("\n\n")
                    .map_or(rest, |(_, remaining)| remaining)
            } else {
                rest
            };
            let changes = if meta.contributor_changes.is_empty() {
                String::new()
            } else {
                format!(
                    "### Contributor changes\n\n{}\n",
                    contributor_prose(&meta.contributor_changes)
                )
            };
            prd = format!(
                "{title}\n{}\n\n{}\n\n{changes}{rest}",
                meta.provenance.line(),
                summary_lines(&parts.summary)
            );
        }
        // Validation findings are part of the deliverable, including single-source
        // checks and uncovered acceptance items. Keep them before run metadata.
        let validation = parts
            .appendix
            .trim()
            .strip_prefix("### Appendix from the PRD\n\n")
            .unwrap_or(parts.appendix.trim());
        if !validation.is_empty() {
            let _ = write!(
                prd,
                "\n## Appendix\n\n### Validation checks\n\n{validation}\n\n"
            );
        }
        // Preserve the provenance appendix generated by the shared composer.
        let wrapped = compose(parts, meta);
        if let Some((_, provenance)) = wrapped.split_once("## Run details") {
            prd.push_str("## Run details");
            prd.push_str(provenance);
        }
        prd
    } else {
        compose(parts, meta)
    };
    let rendered = if kind == ContestKind::BassAckwardsPrd {
        let rendered = if recovered_prd && !super::bass_ackwards_prd::has_input_coverage(&rendered)
        {
            format!(
                "{rendered}\n\n{}",
                super::bass_ackwards_prd::INPUT_COVERAGE_NOTICE
            )
        } else {
            rendered
        };
        super::bass_ackwards_prd::top_input_coverage(&rendered)
    } else {
        rendered
    };
    let rendered = with_exchange(rendered);
    let rendered = if let Some(details) = call_failure_details {
        format!(
            "{rendered}\n\n### Call failure details\n\n{}",
            details.trim()
        )
    } else {
        rendered
    };
    let rendered = if let Some(records) = retained_prd_records {
        format!(
            "{rendered}\n\n### Saved contest references\n\n{}",
            records.trim()
        )
    } else {
        rendered
    };
    let rendered = if verbatim.trim().is_empty() {
        rendered
    } else {
        format!("{rendered}\n{verbatim}")
    };
    finish_saved(
        &squad_protocol::human::deduplicate_finding_descriptions(&rendered),
        meta,
    )
}

/// The sole machine-shaped line in a saved document, only for a managed session.
pub fn reference_line(meta: &ResultMeta) -> Option<String> {
    let id = meta.session_id.as_ref()?;
    uuid::Uuid::parse_str(id).ok()?;
    Some(format!("Reference: `squad -r {id}`"))
}

/// Extract only the reserved, exporter-owned provenance section.
pub fn managed_session(full: &str) -> Option<String> {
    let doc = parse(strip_note(full));
    let section = doc
        .secs
        .iter()
        .rev()
        .find(|s| s.title == "Managed session provenance")?;
    let json = section
        .body
        .trim()
        .strip_prefix("```json\n")?
        .strip_suffix("\n```")?;
    let id: String = serde_json::from_str(json).ok()?;
    uuid::Uuid::parse_str(&id).ok()?;
    Some(id)
}

pub(super) fn append_original_inputs(document: &mut String, originals: &[String]) {
    if !originals.is_empty() {
        document.push_str("\n### Verbatim user input\n\n");
        for (index, source) in originals.iter().enumerate() {
            let _ = writeln!(document, "#### User input {}\n", index + 1);
            super::readable::verbatim(document, source);
        }
    }
}

pub fn finish_saved(markdown: &str, meta: &ResultMeta) -> String {
    let document = super::readable::saved_document(markdown);
    let mut document = super::owned::restore(&document, &meta.sources);
    append_original_inputs(&mut document, &meta.original_inputs);
    if let Some(reference) = reference_line(meta) {
        let _ = write!(document, "\n{reference}\n");
    }
    document
}

/// A room file is a readable conversation rather than a machine archive.
pub(super) fn render_room(
    full: &str,
    events: &[CommittedEnvelope],
    session_id: Option<String>,
    original_inputs: Vec<String>,
) -> String {
    let mut doc = parse(strip_note(full));
    doc.secs
        .retain(|section| section.title != "Managed session provenance");
    if let Some(details) = doc.index("Run details") {
        doc.secs.truncate(details);
    }
    let meta = ResultMeta {
        session_id,
        label: "Room transcript".into(),
        original_inputs,
        topic: "Accepted conversation".into(),
        scope: "room".into(),
        contributor_changes: contributor_changes(events, None, None, "Room answer"),
        provenance: super::advice::provenance(events, None, None),
        ..Default::default()
    };
    finish_saved(&compose(unrecognised(&doc, &meta), &meta), &meta)
}

/// Quote authored content with a fence it cannot close itself.
pub fn literal_answer(source: &str) -> String {
    let mut body = String::new();
    super::readable::verbatim(&mut body, source);
    body
}

/// A single authored reply stays literal beneath app-owned document metadata.
pub fn render_reply(reply: &str, meta: &ResultMeta) -> String {
    let mut meta = meta.clone();
    if meta.label.is_empty() {
        meta.label = "Saved answer".into();
    }
    if meta.topic.is_empty() {
        meta.topic = "Accepted response".into();
    }
    let mut body = String::new();
    super::readable::verbatim(&mut body, reply);
    if let Some(frozen) = &meta.frozen_inputs {
        let _ = write!(body, "\n### Frozen inputs\n\n{frozen}\n");
    }
    finish_saved(
        &compose(
            Parts {
                summary: if meta.partial {
                    "Partial model response. The retained response is included below."
                } else {
                    "Accepted model response. The complete response is included below."
                }
                .into(),
                body,
                appendix: String::new(),
            },
            &meta,
        ),
        &meta,
    )
}

/// Answers collected from the room before a pick or a final result existed.
pub fn render_answers(answers: &str, meta: &ResultMeta) -> String {
    let doc = parse(answers);
    let n = doc.secs.len();
    let note = if meta.partial {
        "No answer was picked, so there is no final result."
    } else {
        "The answers are below."
    };
    let body = doc.span(0, n);
    finish_saved(
        &compose(
            Parts {
                summary: format!("{} from the room. {note}", plural(n, "answer", "answers")),
                body: squeeze(&body),
                appendix: String::new(),
            },
            meta,
        ),
        meta,
    )
}

/// The same outcome shown at the start of the saved document and on its result menu.
pub fn outcome_summary(markdown: &str) -> Option<String> {
    if !markdown.starts_with("# ") {
        return None;
    }
    let summary = markdown.split("\n\n").nth(1)?.trim();
    (!summary.is_empty() && !summary.starts_with('#'))
        .then(|| summary.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Participation comes from committed outcomes, never from provider-authored prose.
pub fn participation_caveat(
    events: &[CommittedEnvelope],
    contest: ContestId,
    members: &[String],
) -> Option<String> {
    let roster = members
        .iter()
        .map(String::as_str)
        .collect::<std::collections::BTreeSet<_>>();
    // Replacements retain the trigger and execution context. Use the latest
    // committed state for that logical assignment, so recovered failures do
    // not masquerade as excluded contributions. Distinct stages still count.
    let mut assignments = std::collections::BTreeMap::new();
    let mut failed_members = std::collections::BTreeSet::new();
    for event in events {
        match &event.content {
            EnvelopePayload::WorkState(state) if state.contest_id == Some(contest) => {
                if let Target::Member(member) = &state.target {
                    let key = (
                        state.trigger_event_id,
                        state.context_id.0.as_str(),
                        member.as_str(),
                    );
                    let current = assignments
                        .entry(key)
                        .or_insert((event.commit.seq, state.status.clone()));
                    if event.commit.seq >= current.0 {
                        *current = (event.commit.seq, state.status.clone());
                    }
                }
            }
            EnvelopePayload::TournamentEntry(entry)
                if entry.contest_id == contest
                    && matches!(entry.outcome, DebateTurnOutcome::Forfeit { .. }) =>
            {
                failed_members.insert(entry.entrant.as_str());
            }
            _ => {}
        }
    }
    for ((_, _, member), (_, status)) in assignments {
        if status == WorkStatus::Failed {
            failed_members.insert(member);
        }
    }
    let failed = failed_members
        .into_iter()
        .filter(|member| roster.contains(member))
        .count();
    if failed == 0 {
        return None;
    }
    let total = roster.len();
    Some(format!(
        "Participation: {}/{total} members without failed replies; {failed} with failed replies that did not contribute. See the report.",
        total.saturating_sub(failed)
    ))
}

/// Replace protected source tokens in a summary with readable prose. A bare
/// token, or a `Label: token` clause, becomes a whole sentence so the summary
/// never reads as a label glued to a placeholder.
fn mask_source_tokens<'a>(summary: String, tokens: impl Iterator<Item = &'a str>) -> String {
    let mut summary = summary;
    for token in tokens {
        if !summary.contains(token) {
            continue;
        }
        let labelled = format!("Champion's final answer: {token}");
        summary = summary.replace(&labelled, "The champion's final answer is recorded below.");
        if summary.trim() == token {
            summary = "The recorded text is retained below.".into();
        } else {
            summary = summary.replace(token, "the recorded text");
        }
    }
    summary
}

fn summary_lines(summary: &str) -> String {
    static WORDS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"could not complete a reply[;,.]?|was rate limited[;,.]?|returned an unusable reply[;,.]?|did not reply before the time limit[;,.]?|forfeited after failing to provide a usable entry[;,.]?|\S+ did not provide|complete champion answer follows below[;,.]?|\S+")
            .expect("constant summary phrase pattern")
    });
    let normalized = summary.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut lines = vec![String::new()];
    for token in WORDS.find_iter(&normalized) {
        let word = token.as_str();
        let last = lines.last_mut().expect("summary has a line");
        if !last.is_empty() && last.chars().count() + word.chars().count() + 1 > 72 {
            lines.push(word.to_owned());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    if lines.len() == 1 {
        lines.push("The retained result follows.".into());
    }
    lines.join("\n")
}

fn compose(parts: Parts, meta: &ResultMeta) -> String {
    let topic = meta
        .topic
        .strip_prefix("Original question:\n")
        .and_then(|text| text.split("\n\n").next())
        .unwrap_or(&meta.topic);
    let topic = super::readable::inline(topic.lines().next().unwrap_or_default());
    let mut out = String::new();
    let prefix = if meta.partial {
        match meta.status.as_deref() {
            Some("failed") => "Failed — ",
            Some("stopped" | "cancelled" | "canceled") => "Stopped — ",
            Some(_) => "In progress — ",
            None => "Partial result — ",
        }
    } else {
        ""
    };
    let _ = write!(
        out,
        "# {prefix}{}: {topic}\n{}\n\n",
        meta.label,
        meta.provenance.line()
    );
    let _ = write!(out, "{}\n\n", summary_lines(&parts.summary));
    if !meta.contributor_changes.is_empty() {
        let _ = write!(
            out,
            "### Contributor changes\n\n{}\n",
            contributor_prose(&meta.contributor_changes)
        );
    }
    if meta.partial {
        let _ = write!(
            out,
            "> **{}** Accepted work is retained; no final result is claimed.\n\n",
            prefix.trim_end_matches([' ', '—'])
        );
    }
    if meta.recovered {
        out.push_str("Recovered after an earlier failed or stopped step.\n\n");
    }
    if let Some(reason) = &meta.status_reason {
        out.push_str("### Recorded status reason\n\n");
        let reason = if meta.scope == "negative_nancy"
            && reason
                == "The rewrite could not be completed within the admitted attempts and budget. /save keeps partial evidence; start Nancy again to retry; /quit leaves."
        {
            "The rewrite could not be completed within the admitted attempts and budget. Partial evidence was retained."
        } else {
            reason
        };
        super::readable::verbatim(&mut out, reason);
    }
    let heading = if meta.partial {
        "What exists so far"
    } else {
        "Full result"
    };
    let body = retain_identities(&squad_protocol::human::deduplicate_finding_descriptions(
        parts.body.trim(),
    ));
    if !body.trim().is_empty() {
        let _ = write!(out, "## {heading}\n\n{body}\n\n");
    }
    let (appendix, provenance) = parts
        .appendix
        .split_once("\n### Run provenance\n\n")
        .unwrap_or((parts.appendix.as_str(), ""));
    let appendix = appendix.trim();
    if !appendix.is_empty() {
        let evidence = parse(appendix);
        let mut nested = if evidence.preamble.trim().is_empty() {
            String::new()
        } else {
            format!("{}\n\n", evidence.preamble.trim())
        };
        nested.push_str(
            &evidence
                .secs
                .iter()
                .map(|section| sec_md(section, usize::from(section.level <= 2)))
                .collect::<String>(),
        );
        if !nested.trim().is_empty() {
            let _ = write!(out, "## Supporting evidence\n\n{nested}\n\n");
        }
    }
    out.push_str("## Run details\n\n### How this was produced\n\n");
    let members = if meta.members.is_empty() {
        "not recorded".to_owned()
    } else {
        meta.members.join(", ")
    };
    let _ = writeln!(out, "- **Members:** {members}");
    if !meta.planned_members.is_empty() && meta.planned_members != meta.members {
        let _ = writeln!(
            out,
            "- **Planned members:** {}",
            meta.planned_members.join(", ")
        );
    }
    for change in &meta.contributor_changes {
        let _ = writeln!(
            out,
            "- **Contributor change during {}:** {}",
            change.step, change.explanation
        );
    }
    if let Some(judge) = &meta.judge {
        let _ = writeln!(
            out,
            "- **{}:** {judge}",
            if judge.starts_with("Participants judging") {
                "Scoring"
            } else {
                "Judge"
            }
        );
    }
    if let Some(rounds) = meta.rounds {
        match meta.scope.as_str() {
            "debate" => {
                let _ = writeln!(
                    out,
                    "- **Planned rounds:** {} after the opening turns (round 0); round score totals are points, not rounds won.",
                    plural(rounds as usize, "scored round", "scored rounds")
                );
            }
            "tournament" => {
                let _ = writeln!(
                    out,
                    "- **Planned elimination rounds:** {rounds}; replays do not add an elimination round."
                );
            }
            _ => {
                let _ = writeln!(out, "- **Planned rounds:** {rounds}");
            }
        }
    }
    use squad_protocol::human_money::{Rounding, usd};
    if let Some(charge) = meta.charge_usd {
        let _ = writeln!(
            out,
            "- **Recorded charge:** {}",
            usd(charge, Rounding::Nearest)
        );
    }
    if let Some(estimate) = meta.estimate_usd {
        let _ = writeln!(
            out,
            "- **Estimate (unreconciled):** {}",
            usd(estimate, Rounding::Up)
        );
    }
    if meta.charge_usd.is_some() && meta.estimate_usd.is_some() {
        let _ = writeln!(
            out,
            "- **Total (charge + estimate):** {}",
            usd(meta.cost_usd.unwrap_or_default(), Rounding::Nearest)
        );
    } else if meta.charge_usd.is_none() && meta.estimate_usd.is_none() {
        let _ = writeln!(
            out,
            "- **Estimate (charge status not recorded):** {}",
            meta.cost_usd
                .map_or("not recorded".into(), |cost| usd(cost, Rounding::Up))
        );
    }
    if let Some(ceiling) = meta.ceiling_usd {
        let _ = writeln!(
            out,
            "- **Ceiling (not spent):** {}",
            usd(ceiling, Rounding::Up)
        );
    }
    let _ = writeln!(
        out,
        "- **Date:** {}",
        meta.date.as_deref().unwrap_or("not recorded")
    );
    if !provenance.trim().is_empty() {
        let _ = write!(out, "### Source attribution\n\n{}\n", provenance.trim());
    }
    out.push('\n');
    out
}

/// Calendar day shown in result headers, in the given zone (local in production).
fn header_date<Tz: chrono::TimeZone>(at: squad_protocol::DateTime, zone: &Tz) -> String
where
    Tz::Offset: std::fmt::Display,
{
    at.with_timezone(zone).format("%Y-%m-%d").to_string()
}

/// Number of lines in the rendered artifact, for the acknowledgement.
pub fn line_count(markdown: &str) -> usize {
    markdown.lines().count()
}

/// Where the appendix starts; everything before it is the shareable body.
pub const APPENDIX_HEADING: &str = "## Run details";

#[cfg(test)]
mod regression_tests {
    use super::*;
    #[test]
    fn header_date_uses_the_readers_calendar_day() {
        let at: squad_protocol::DateTime = "2026-12-06T03:00:00Z".parse().unwrap();
        let central = chrono::FixedOffset::west_opt(6 * 3600).unwrap();
        assert_eq!(header_date(at, &central), "2026-12-05");
        assert_eq!(header_date(at, &chrono::Utc), "2026-12-06");
    }
    #[test]
    fn masked_source_tokens_read_as_whole_sentences() {
        let token = "squadsourcefield0123end";
        let labelled =
            format!("member0 won. Champion's final answer: {token} Choose Read the result.");
        let out = mask_source_tokens(labelled, [token].into_iter());
        assert_eq!(
            out,
            "member0 won. The champion's final answer is recorded below. Choose Read the result."
        );
        let bare = mask_source_tokens(token.to_owned(), [token].into_iter());
        assert_eq!(bare, "The recorded text is retained below.");
        assert!(!summary_lines(&bare).contains("recorded source text"));
        let inline = mask_source_tokens(format!("See {token} here."), [token].into_iter());
        assert_eq!(inline, "See the recorded text here.");
    }
    #[test]
    fn resumed_member_completion_replaces_historical_participation_failure() {
        use squad_protocol::*;
        let store = squad_store::Store::open(":memory:").unwrap();
        let contest = ContestId::new();
        let trigger = EventId::new();
        let id = EventId::new();
        let outcome = store
            .commit(
                id,
                "fixture".into(),
                "resumed-participation".into(),
                move |tx, group| {
                    for status in [
                        WorkStatus::Failed,
                        WorkStatus::Queued,
                        WorkStatus::Completed,
                    ] {
                        group.push(
                            tx,
                            crate::router::envelope(
                                trigger,
                                Actor::System,
                                vec![Recipient::Me],
                                EnvelopePayload::WorkState(WorkStateEvent {
                                    work_id: WorkId::new(),
                                    trigger_event_id: trigger,
                                    target: Target::Member("alice".parse().unwrap()),
                                    context_id: ContextId("retained-step:alice".into()),
                                    attempt: 1,
                                    status,
                                    error: None,
                                    debate_id: None,
                                    case_id: None,
                                    contest_id: Some(contest),
                                }),
                            ),
                        )?;
                    }
                    Ok(group.accepted(id))
                },
            )
            .unwrap();
        assert_eq!(
            participation_caveat(&outcome.events, contest, &["alice".into()]),
            None
        );
        assert!(participation_caveat(&outcome.events[..1], contest, &["alice".into()]).is_some());
        assert_eq!(
            participation_caveat(&outcome.events[..2], contest, &["alice".into()]),
            None
        );
        let mut reversed = outcome.events.clone();
        reversed.reverse();
        assert_eq!(
            participation_caveat(&reversed, contest, &["alice".into()]),
            None
        );
        // Completion in one stage must not erase an independent failed stage.
        let mut other_stage = outcome.events[0].clone();
        if let EnvelopePayload::WorkState(state) = &mut other_stage.content {
            state.context_id = ContextId("different-step:alice".into());
        }
        reversed.push(other_stage);
        assert!(participation_caveat(&reversed, contest, &["alice".into()]).is_some());
    }

    #[test]
    fn whole_roster_failure_keeps_a_short_summary_and_every_participation_reason() {
        let mut raw = String::from("# Census\n\nPass 1 failed without a final report.\n");
        for member in ["alpha", "bravo", "charlie", "delta", "echo", "foxtrot"] {
            raw.push_str(&format!("\n### Call failure details · {member} · attempt 2\n\nCode: MODE_INVALID_OUTPUT\nInvalid census response\n"));
        }
        let exported = render_export(&raw, Some(ContestKind::Census));
        let saved = render(
            &exported,
            ContestKind::Census,
            &ResultMeta {
                label: "Census".into(),
                scope: "census".into(),
                partial: true,
                ..Default::default()
            },
        );
        for document in [&exported, &saved] {
            let summary = document.split("\n\n").nth(1).unwrap();
            assert!((2..=4).contains(&summary.lines().count()), "{document}");
            assert!(
                summary
                    .replace('\n', " ")
                    .contains("foxtrot had excluded replies"),
                "{document}"
            );
            let participation = document
                .split("### Participation details\n")
                .nth(1)
                .unwrap();
            for member in ["alpha", "bravo", "charlie", "delta", "echo", "foxtrot"] {
                assert_eq!(
                    participation
                        .matches(&format!("{member} returned an unusable reply"))
                        .count(),
                    1,
                    "{document}"
                );
            }
        }
    }

    #[test]
    fn export_to_save_retains_verbatim_code_and_accepted_partial_frames() {
        let code = "```rust\nconst MAX_RETRIES: u32 = 3;\n```";
        let full = render_export(
            &format!("# FORGE\n\nThe best draft stands.\n\n{code}\n\n## Borda\n\nOne ballot.\n"),
            Some(ContestKind::Forge),
        );
        let saved = render(
            &full,
            ContestKind::Forge,
            &ResultMeta {
                label: "Forge".into(),
                scope: "forge".into(),
                ..Default::default()
            },
        );
        let (body, details) = saved.split_once(APPENDIX_HEADING).unwrap();
        assert!(
            body.contains(code) && !details.contains("max retries"),
            "{saved}"
        );
        let partial = render_export(
            "# FORECAST\n\nPartial run; accepted evidence retained.\n\nOutcome: cancelled\n\n## forecast.frame · judge\n\n```json\n{\"question\":\"Will it launch?\",\"resolutionCriteria\":\"Public production release\"}\n```\n",
            Some(ContestKind::Forecast),
        );
        let saved = render(
            &partial,
            ContestKind::Forecast,
            &ResultMeta {
                label: "Forecast".into(),
                scope: "forecast".into(),
                partial: true,
                ..Default::default()
            },
        );
        let body = saved.split(APPENDIX_HEADING).next().unwrap();
        assert!(
            body.contains("Public production release") && !body.contains("```json"),
            "{saved}"
        );
    }

    #[test]
    fn empty_or_reversed_section_spans_are_empty() {
        let doc = parse("## A\n\na\n## B\n\nb\n");
        assert_eq!(doc.span(1, 0), "");
        assert_eq!(doc.span(2, 2), "");
        assert_eq!(doc.span(5, 9), "");
    }
}
