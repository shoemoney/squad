//! Additive qualifications; these do not validate or rewrite authored advice.
pub const GRILL_SUMMARY: &str =
    "Untested model procedure; safety and backup/restore are not verified.";
pub const GRILL: &str = "Untested model procedure. Model questioning does not establish that commands are safe or that backup/restore works. Inspect paths and permissions and test on disposable data before use. Retention counts, availability, integrity and transfer success are proposed, not measured; checksums alone do not establish authenticity.";

pub const DEBUG_SUMMARY: &str = "Model procedure; not run or safety-verified by Squad.";
pub const DEBUG: &str = "This procedure and its safety classification come from a model and have not been run or independently checked by Squad. Check the procedure against the original limits before running it.";

pub const SURVEY: &str =
    "Model interpretation; verify attribution against recorded ballots, not the narrative alone.";

pub const NEGOTIATE_SUMMARY: &str = "Compliance with your limits is unverified.";
pub const NEGOTIATE: &str = "Compliance with your limits is unverified. Our-side limits may have been inferred by a model; the compliance judgment has not been checked. Confirm BATNAs, concessions and every offer against your original limits before use.";

pub const CROSSCHECK_SUMMARY: &str = "Model-inferred coverage; no verified guarantee.";
pub const CROSSCHECK: &str = "Model-inferred coverage; no verified guarantee. Coverage judgments and location or deployment inferences come from models. Backup durability and recovery have not been tested. Check the source plan and cited passages beside the report before relying on its conclusions.";

use squad_protocol::*;
use std::collections::{BTreeMap, BTreeSet};

/// Display facts only. No wire, database or provider schema is changed.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Provenance {
    pub models: BTreeMap<String, Option<bool>>,
    pub model_review: bool,
}
impl Provenance {
    pub fn line(&self) -> String {
        let models = if self.models.is_empty() {
            "unknown · tier: unknown".into()
        } else {
            self.models
                .iter()
                .map(|(model, free)| {
                    format!(
                        "{model} · tier: {}",
                        match free {
                            Some(true) => "free",
                            Some(false) => "paid",
                            None => "unknown",
                        }
                    )
                })
                .collect::<Vec<_>>()
                .join("; ")
        };
        format!(
            "Models: {models} · Cross-check: {} (independent verification unknown).",
            if self.model_review {
                "recorded model review"
            } else {
                "unknown"
            }
        )
    }
    pub fn observe(&mut self, payload: &EnvelopePayload) {
        // Inspect only protocol-owned generation metadata, never a report body,
        // model prose, a nickname or the amount billed for this request.
        if let EnvelopePayload::UsageRecord(usage) = payload {
            let model = usage
                .response_model
                .as_ref()
                .unwrap_or(&usage.model)
                .to_string();
            self.models.entry(model).or_insert(None);
        } else if let Some(model) = recorded_model(payload) {
            self.models.entry(model.to_string()).or_insert(None);
        }
        self.model_review |= matches!(
            payload,
            EnvelopePayload::SurveyVote(_)
                | EnvelopePayload::SurveyRevote(_)
                | EnvelopePayload::CrosscheckReview(_)
                | EnvelopePayload::CrosscheckAudit(_)
                | EnvelopePayload::CrosscheckRuling(_)
                | EnvelopePayload::TournamentRanking(_)
                | EnvelopePayload::Verdict(_)
                | EnvelopePayload::DebateRoundScore(_)
                | EnvelopePayload::GrillQuestion(_)
                | EnvelopePayload::GrillAnswer(_)
                | EnvelopePayload::CaseRuling(_)
                | EnvelopePayload::CensusRating(_)
        ) || matches!(payload, EnvelopePayload::ContestArtifact(a) if matches!(a.artifact_kind.as_str(), "forge.judge" | "decide.judge" | "decide.robustness"));
    }
}
fn generation(payload: &EnvelopePayload) -> Option<&CompletedGeneration> {
    // Exhaustively named protocol metadata paths: never inspect arbitrary
    // artifact JSON or search authored content for model-shaped fields.
    match payload {
        EnvelopePayload::MessageFinal(r) | EnvelopePayload::AgentReply(r) => Some(&r.completed),
        EnvelopePayload::Verdict(r) => Some(&r.completed),
        EnvelopePayload::CaseRuling(r) => Some(&r.completed),
        EnvelopePayload::SurveyClaims(r) => Some(&r.completed),
        EnvelopePayload::SurveyVote(r) | EnvelopePayload::SurveyRevote(r) => Some(&r.completed),
        EnvelopePayload::SurveyReport(r) => Some(&r.completed),
        EnvelopePayload::ProbeCheck(r) => Some(&r.completed),
        EnvelopePayload::ProbeExplanation(r) => Some(&r.completed),
        EnvelopePayload::ProbePrediction(r) => Some(&r.completed),
        EnvelopePayload::ProbeReport(r) => Some(&r.completed),
        _ => None,
    }
}
fn recorded_model(payload: &EnvelopePayload) -> Option<&Text> {
    let outcome = match payload {
        EnvelopePayload::DebateTurn(turn) => Some(&turn.outcome),
        EnvelopePayload::TournamentEntry(entry) => Some(&entry.outcome),
        _ => None,
    };
    if let Some(DebateTurnOutcome::Completed { model, .. }) = outcome {
        Some(model)
    } else {
        generation(payload).map(|g| &g.model)
    }
}
/// Resolve actual accepted response models, including take-over bindings.
/// Missing retained pricing/review evidence remains unknown.
pub fn provenance(
    events: &[CommittedEnvelope],
    contest: Option<ContestId>,
    message: Option<MessageId>,
) -> Provenance {
    let work: BTreeSet<_> = events
        .iter()
        .filter_map(|event| {
            if let EnvelopePayload::WorkState(w) = &event.content
                && contest.is_some()
                && w.contest_id == contest
            {
                Some(w.work_id)
            } else {
                None
            }
        })
        .collect();
    let mut facts = Provenance::default();
    for event in events {
        let completed = generation(&event.content);
        let included = if let Some(message) = message {
            completed
                .as_ref()
                .is_some_and(|c| c.generation.message_id == message)
        } else if let Some(contest) = contest {
            super::contest_id(&event.content) == Some(contest)
                || matches!(&event.content, EnvelopePayload::UsageRecord(u) if u.contest_id == Some(contest))
                || completed
                    .as_ref()
                    .is_some_and(|c| work.contains(&c.generation.work_id))
        } else {
            true
        };
        if included {
            facts.observe(&event.content);
        }
    }
    facts
}

/// Pricing is usable only for the exact accepted slug and a retained resolution
/// no later than that response. A later roster/catalog refresh is not history.
pub fn provenance_with_models(
    events: &[CommittedEnvelope],
    contest: Option<ContestId>,
    message: Option<MessageId>,
    models: &[Model],
) -> Provenance {
    let mut facts = provenance(events, contest, message);
    for (slug, tier) in &mut facts.models {
        let earliest = events.iter().filter(|e| {
            generation(&e.content).is_some_and(|g| g.model.as_str() == slug && message.is_none_or(|m|g.generation.message_id == m))
                || (message.is_none() && recorded_model(&e.content).is_some_and(|model|model.as_str()==slug))
                || matches!(&e.content, EnvelopePayload::UsageRecord(u) if u.response_model.as_ref().unwrap_or(&u.model).as_str()==slug && message.is_none())
        }).map(|e|e.base.created_at).min();
        let prices: BTreeSet<_> = models
            .iter()
            .filter(|m| {
                m.resolved_slug.as_str() == slug && earliest.is_some_and(|at| m.resolved_at <= at)
            })
            .filter_map(|m| {
                let rates = ["prompt", "completion"].map(|key| {
                    m.pricing
                        .get(key)
                        .and_then(|v| v.as_f64().or_else(|| v.as_str()?.parse().ok()))
                        .filter(|n| n.is_finite() && *n >= 0.0)
                });
                (rates.iter().all(Option::is_some)).then(|| pricing_is_free(&m.pricing))
            })
            .collect();
        *tier = (prices.len() == 1).then(|| *prices.first().expect("one tier"));
    }
    facts
}
/// Read retained resolution metadata, never consult the mutable catalog.
pub fn retained_models(db: &rusqlite::Connection) -> squad_store::Result<Vec<Model>> {
    let mut query = db.prepare("SELECT nick,role,roster_order,requested_slug,resolved_slug,context_length,pricing_json,resolved_at FROM models")?;
    let rows = query.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, Option<u32>>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, i64>(5)?,
            r.get::<_, String>(6)?,
            r.get::<_, String>(7)?,
        ))
    })?;
    rows.map(|row| {
        let (nick, role, order, requested, resolved, length, pricing, at) = row?;
        let invalid = || squad_store::StoreError::Unavailable;
        Ok(Model {
            nick: if role == "judge" {
                Actor::Judge
            } else {
                Actor::Member(nick.parse().map_err(|_| invalid())?)
            },
            requested_slug: requested.parse().map_err(|_| invalid())?,
            resolved_slug: resolved.parse().map_err(|_| invalid())?,
            roster_order: order,
            context_length: u64::try_from(length).map_err(|_| invalid())?,
            pricing: serde_json::from_str(&pricing)?,
            resolved_at: at.parse().map_err(|_| invalid())?,
        })
    })
    .collect()
}

pub fn case_provenance(events: &[CommittedEnvelope], case: CaseId, models: &[Model]) -> Provenance {
    let selected = events
        .iter()
        .filter(|e| {
            matches!(&e.content,
        EnvelopePayload::UsageRecord(u) if u.case_id == Some(case))
                || matches!(&e.content, EnvelopePayload::CaseRuling(r) if r.case_id == case)
        })
        .cloned()
        .collect::<Vec<_>>();
    provenance_with_models(&selected, None, None, models)
}

pub fn reply_provenance(events: &[CommittedEnvelope], trigger: EventId) -> Provenance {
    let work: BTreeSet<_> = events
        .iter()
        .filter_map(|e| match &e.content {
            EnvelopePayload::WorkState(w) if w.trigger_event_id == trigger => Some(w.work_id),
            _ => None,
        })
        .collect();
    let selected = events
        .iter()
        .filter(|e| {
            generation(&e.content).is_some_and(|g| {
                g.generation.trigger_event_id == trigger || work.contains(&g.generation.work_id)
            }) || matches!(&e.content, EnvelopePayload::UsageRecord(u) if work.contains(&u.work_id))
        })
        .cloned()
        .collect::<Vec<_>>();
    provenance(&selected, None, None)
}
