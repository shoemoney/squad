//! Additive qualifications; these do not validate or rewrite authored advice.
pub const GRILL_SUMMARY: &str =
    "Untested model procedure; safety and backup/restore are not verified.";
pub const GRILL: &str = "Untested model procedure. Model questioning does not establish that commands are safe or that backup/restore works. Inspect paths and permissions and test on disposable data before use. Retention counts, availability, integrity and transfer success are proposed, not measured; checksums alone do not establish authenticity.";

pub const DEBUG_SUMMARY: &str = "Model procedure; not run or safety-verified by Squad.";
pub const DEBUG: &str = "This procedure and its safety classification come from a model and have not been run or independently checked by Squad. Check the procedure against the original limits before running it.";

pub const SURVEY_SUMMARY: &str = "Model interpretation unverified.";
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
    pub fn is_unknown(&self) -> bool {
        self.models.is_empty() && !self.model_review
    }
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

    /// Decode only the canonical app-owned document-header field.
    pub fn parse_header(line: &str) -> Option<Self> {
        let (models, review) = line
            .strip_prefix("Models: ")?
            .split_once(" · Cross-check: ")?;
        let model_review = match review {
            "recorded model review (independent verification unknown)." => true,
            "unknown (independent verification unknown)." => false,
            _ => return None,
        };
        let mut facts = Self {
            models: Default::default(),
            model_review,
        };
        if models != "unknown · tier: unknown" {
            for item in models.split("; ") {
                let (model, tier) = item.rsplit_once(" · tier: ")?;
                if model.is_empty() || model.contains(['\n', '\r']) {
                    return None;
                }
                let tier = match tier {
                    "free" => Some(true),
                    "paid" => Some(false),
                    "unknown" => None,
                    _ => return None,
                };
                facts.models.insert(model.into(), tier);
            }
        }
        (facts.line() == line).then_some(facts)
    }
    pub fn observe(&mut self, payload: &EnvelopePayload) {
        // Inspect only protocol-owned generation metadata, never a report body,
        // model prose, a nickname or the amount billed for this request.
        if let EnvelopePayload::UsageRecord(usage) = payload {
            if usage.outcome != UsageOutcome::Completed {
                return;
            }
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
                | EnvelopePayload::Verdict(_)
                | EnvelopePayload::GrillQuestion(_)
                | EnvelopePayload::GrillAnswer(_)
                | EnvelopePayload::CaseRuling(_)
                | EnvelopePayload::CensusRating(_)
        ) || matches!(payload, EnvelopePayload::DebateRoundScore(score) if score.scores.is_some())
            || matches!(payload, EnvelopePayload::TournamentRanking(r) if r.ranking.iter().any(|rank|rank.score.is_some()) || r.peer.as_ref().is_some_and(|peer|peer.ballots.iter().any(|ballot|ballot.response.is_some())))
            || matches!(payload, EnvelopePayload::ContestArtifact(a) if matches!(a.artifact_kind.as_str(), "forge.judge" | "decide.judge") || accepted_script_review(a));
    }
}
// Accepted engine artifacts prove a model review occurred; prose cannot.
fn accepted_script_review(artifact: &ContestArtifact) -> bool {
    if artifact.work_id.is_none()
        || !matches!(&artifact.actor, Some(Actor::Member(_) | Actor::Judge))
    {
        return false;
    }
    let Some(body) = &artifact.body else {
        return false;
    };
    match (artifact.kind, artifact.artifact_kind.as_str()) {
        (Some(ContestKind::BassAckwardsPrd), "bass_ackwards_prd.review") => {
            squad_protocol::bass_ackwards_prd::validate_artifact("bass_ackwards_prd.review", body)
                .is_ok()
        }
        (Some(ContestKind::NegativeNancy), "negative_nancy.attack") => serde_json::from_value::<
            squad_protocol::negative_nancy::NegativeNancyAttack,
        >(body.clone())
        .is_ok_and(|attack| !attack.reasons.is_empty() && attack.validate().is_ok()),
        (Some(ContestKind::BlowItUp), "blow_it_up.attack") => {
            squad_protocol::blow_it_up::validate_artifact("blow_it_up.attack", body).is_ok()
        }
        _ => false,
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

/// Only immutable invocation snapshots can classify an accepted response.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorkPrice {
    pub work_id: WorkId,
    pub model: String,
    pub free: bool,
}
fn response(payload: &EnvelopePayload) -> Option<(WorkId, &str)> {
    if let Some(g) = generation(payload) {
        return Some((g.generation.work_id, g.model.as_str()));
    }
    match payload {
        EnvelopePayload::UsageRecord(u) if u.outcome == UsageOutcome::Completed => Some((
            u.work_id,
            u.response_model.as_ref().unwrap_or(&u.model).as_str(),
        )),
        EnvelopePayload::DebateTurn(t) => {
            if let DebateTurnOutcome::Completed { model, .. } = &t.outcome {
                Some((t.generation.work_id, model.as_str()))
            } else {
                None
            }
        }
        EnvelopePayload::TournamentEntry(t) => {
            if let DebateTurnOutcome::Completed { model, .. } = &t.outcome {
                Some((t.generation.work_id, model.as_str()))
            } else {
                None
            }
        }
        _ => None,
    }
}
pub fn provenance_with_prices(
    events: &[CommittedEnvelope],
    contest: Option<ContestId>,
    message: Option<MessageId>,
    prices: &[WorkPrice],
) -> Provenance {
    let mut facts = provenance(events, contest, message);
    let message_work = message.and_then(|id| {
        events.iter().find_map(|e| {
            generation(&e.content)
                .filter(|g| g.generation.message_id == id)
                .map(|g| g.generation.work_id)
        })
    });
    let contest_work = events
        .iter()
        .filter_map(|e| match &e.content {
            EnvelopePayload::WorkState(w) if w.contest_id == contest && contest.is_some() => {
                Some(w.work_id)
            }
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    for (model, tier) in &mut facts.models {
        let work=events.iter().filter_map(|e| {
            let (work,slug)=response(&e.content)?;
            let selected=if message.is_some() {Some(work)==message_work} else if let Some(id)=contest {super::contest_id(&e.content)==Some(id) || contest_work.contains(&work) || matches!(&e.content,EnvelopePayload::UsageRecord(u) if u.contest_id==Some(id))} else {true};
            (selected && slug==model).then_some(work)
        }).collect::<BTreeSet<_>>();
        let mut observed = BTreeSet::new();
        let complete = !work.is_empty()
            && work.iter().all(|work| {
                let found = prices
                    .iter()
                    .filter(|p| p.work_id == *work && p.model == *model)
                    .map(|p| p.free)
                    .collect::<BTreeSet<_>>();
                if found.len() != 1 {
                    return false;
                }
                observed.extend(found);
                true
            });
        *tier = (complete && observed.len() == 1).then(|| *observed.first().expect("one tier"));
    }
    facts
}
fn priced(work: WorkId, model: &serde_json::Value) -> Option<WorkPrice> {
    let slug = model["id"].as_str()?;
    let pricing = &model["pricing"];
    for key in ["prompt", "completion"] {
        let value = pricing[key]
            .as_f64()
            .or_else(|| pricing[key].as_str()?.parse().ok())?;
        if !value.is_finite() || value < 0.0 {
            return None;
        }
    }
    Some(WorkPrice {
        work_id: work,
        model: slug.into(),
        free: pricing_is_free(pricing),
    })
}
/// Read protected engine invocation metadata, never catalog/roster state or
/// arbitrary model prose. Context, trigger and work identity must all match.
pub fn retained_prices(db: &rusqlite::Connection) -> squad_store::Result<Vec<WorkPrice>> {
    let mut result = Vec::new();
    let mut query=db.prepare("SELECT w.work_id, CASE WHEN json_valid(h.content) THEN json_extract(h.content,'$.model') END FROM work w JOIN history h ON h.context_id=w.context_id AND h.origin_event_id=w.trigger_event_id AND h.pos<=w.history_through WHERE h.projection_key IN ('forge.step','negotiate.step','readback.step','debug.step','rank.step','trace.step','tune.input','bass_ackwards_prd.step') OR h.projection_key LIKE 'forecast.input:%'")?;
    for row in query.query_map([], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
    })? {
        let (work, raw) = row?;
        if let (Ok(work), Some(raw)) = (work.parse(), raw)
            && let Ok(model) = serde_json::from_str(&raw)
            && let Some(price) = priced(work, &model)
        {
            result.push(price);
        }
    }
    // Grill freezes a complete model snapshot by logical seat at admission.
    let mut query=db.prepare("SELECT w.work_id,w.target,json_extract(m.map_json,'$.models') FROM work w JOIN contest_private_maps m ON m.contest_id=w.contest_id AND m.scope_key='grill.provenance'")?;
    for row in query.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })? {
        let (work, target, raw) = row?;
        if let (Ok(work), Ok(models)) = (
            work.parse(),
            serde_json::from_str::<serde_json::Value>(&raw),
        ) {
            let entry = &models[&target];
            let model =
                serde_json::json!({"id":entry["binding"]["model"],"pricing":entry["pricing"]});
            if let Some(price) = priced(work, &model) {
                result.push(price);
            }
        }
    }
    // The older Debate plan retains fee/token rates, enough to establish paid
    // pricing. Zero partial rates cannot establish free pricing.
    let mut query=db.prepare("SELECT w.work_id,w.target,c.plan_json FROM work w JOIN contests c ON c.contest_id=w.contest_id WHERE c.kind='debate' AND c.plan_json IS NOT NULL AND json_extract(w.scheduling_meta,'$.planId')=c.plan_id")?;
    for row in query.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })? {
        let (work, target, raw) = row?;
        if let (Ok(work), Ok(plan)) = (
            work.parse(),
            serde_json::from_str::<crate::orchestrator::types::DebatePlan>(&raw),
        ) {
            let model = if target == "judge" {
                plan.judge.as_ref()
            } else {
                plan.members
                    .iter()
                    .find(|m| m.nick.as_ref().is_some_and(|nick| nick.as_str() == target))
            };
            if let Some(model) = model
                && [
                    model.fixed_usd_per_call,
                    model.input_usd_per_million,
                    model.output_usd_per_million,
                ]
                .iter()
                .any(|rate| rate.is_finite() && *rate > 0.0)
            {
                result.push(WorkPrice {
                    work_id: work,
                    model: model.resolved_slug.clone(),
                    free: false,
                });
            }
        }
    }
    Ok(result)
}

pub fn case_provenance(
    events: &[CommittedEnvelope],
    case: CaseId,
    prices: &[WorkPrice],
) -> Provenance {
    let selected = events
        .iter()
        .filter(|e| {
            matches!(&e.content,
        EnvelopePayload::UsageRecord(u) if u.case_id == Some(case))
                || matches!(&e.content, EnvelopePayload::CaseRuling(r) if r.case_id == case)
        })
        .cloned()
        .collect::<Vec<_>>();
    provenance_with_prices(&selected, None, None, prices)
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

pub fn event_provenance(
    events: &[CommittedEnvelope],
    event: &CommittedEnvelope,
    prices: &[WorkPrice],
) -> Provenance {
    let message = match &event.content {
        EnvelopePayload::MessageFinal(r) | EnvelopePayload::AgentReply(r) => {
            Some(r.completed.generation.message_id)
        }
        EnvelopePayload::Verdict(r) => Some(r.completed.generation.message_id),
        EnvelopePayload::CaseRuling(r) => Some(r.completed.generation.message_id),
        _ => None,
    };
    provenance_with_prices(events, super::contest_id(&event.content), message, prices)
}
