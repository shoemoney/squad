//! Secret-free measurements for routed runs. No prompt, stderr or machine paths.
use crate::{
    files,
    money::CallPlan,
    openrouter::{CallError, Completion},
};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU8, Ordering},
    },
};
// Accept the original Debug spelling while writing stable public stage names.
fn read_stage<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let value = String::deserialize(d)?;
    Ok(match value.as_str() {
        "Members" => "members".into(),
        "Combine" => "combine".into(),
        "Blow" => "blow".into(),
        _ => value
            .strip_prefix("Retry(")
            .and_then(|s| s.strip_suffix(')'))
            .and_then(|s| s.parse::<usize>().ok())
            .map(|i| format!("retry:{i}"))
            .unwrap_or(value),
    })
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StageEstimate {
    #[serde(deserialize_with = "read_stage")]
    pub stage: String,
    pub counterfactual: Option<u64>,
    pub openrouter_typical: u64,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunRecord {
    pub seats: Vec<serde_json::Value>,
    pub openrouter_micros: u64,
    pub counterfactual_typical_micros: Option<u64>,
    pub estimated_saving_pct: Option<u8>,
    pub cli_calls: u64,
    pub seat_fallbacks: u64,
    pub turns: Vec<serde_json::Value>,
    #[serde(default)]
    pub stage_estimates: Vec<StageEstimate>,
}
impl RunRecord {
    pub fn approve_estimate(&mut self, estimate: StageEstimate) {
        // Re-approval replaces this stage's estimate; a retry is the same deliverable.
        if let Some(previous) = self
            .stage_estimates
            .iter_mut()
            .find(|e| e.stage == estimate.stage)
        {
            *previous = estimate;
        } else {
            self.stage_estimates.push(estimate);
        }
        self.counterfactual_typical_micros =
            self.stage_estimates.iter().try_fold(0u64, |total, e| {
                Some(total.saturating_add(e.counterfactual?))
            });
        let actual: u64 = self
            .stage_estimates
            .iter()
            .map(|e| e.openrouter_typical)
            .sum();
        self.estimated_saving_pct =
            self.counterfactual_typical_micros
                .filter(|n| *n > 0)
                .map(|baseline| {
                    ((baseline
                        .saturating_sub(actual)
                        .saturating_mul(100)
                        .saturating_add(baseline / 2))
                        / baseline)
                        .min(100) as u8
                });
    }
}
/// The sole seat-record builder, shared by quote and completion records.
pub(crate) fn seat_record(
    call: &super::CliCall,
    outcome: Option<&super::health::CliOutcome>,
) -> serde_json::Value {
    use super::health::{Auth, CliOutcome};
    let auth = match outcome {
        Some(CliOutcome::ApiBilling) => "api_key",
        Some(CliOutcome::LoggedOut) => "logged_out",
        Some(CliOutcome::AuthUnknown) => "unknown",
        _ => match call.auth {
            Auth::Plan => "plan",
            Auth::ApiKey => "api_key",
            Auth::LoggedOut => "logged_out",
            Auth::Unknown => "unknown",
        },
    };
    let mut record = serde_json::json!({"seat":call.seat,"kind":call.kind.bin_name(),"version":call.pin.version,"model":call.model,
        "flags_ok":call.flags_ok && outcome != Some(&CliOutcome::BadFlags),"auth":auth});
    if let Some(effort) = super::sent_effort(call.kind, call.model.as_deref(), call.effort) {
        record["effort"] = effort.into();
    }
    record
}
pub(crate) struct Turn {
    folder: Option<PathBuf>,
    plan: CallPlan,
    dispatched: Arc<AtomicBool>,
    framing: Arc<AtomicU8>,
}
impl Turn {
    pub fn new(
        folder: Option<PathBuf>,
        plan: &CallPlan,
        dispatched: Arc<AtomicBool>,
        framing: Arc<AtomicU8>,
    ) -> Self {
        Self {
            folder,
            plan: plan.clone(),
            dispatched,
            framing,
        }
    }
    pub fn finish(mut self, result: &Result<Completion, CallError>) {
        let (outcome, usage) = match result {
            Ok(c) => ("complete".to_owned(), c.usage.as_ref()),
            Err(e) => (
                e.cli
                    .as_ref()
                    .map(|o| o.label())
                    .unwrap_or(if e.message == "cancelled" {
                        "cancelled"
                    } else {
                        "OpenRouter failed"
                    })
                    .to_owned(),
                e.usage.as_ref(),
            ),
        };
        let turn = serde_json::json!({"outcome":outcome,"servedModel":result.as_ref().ok().and_then(|c| c.served_model.clone()),"costMicros":if self.plan.cli.is_some() { Some(0) } else { crate::money::actual_micros(usage) },"promptTokens":usage.and_then(|u| u.prompt_tokens),"completionTokens":usage.and_then(|u| u.completion_tokens),"cacheReadTokens":usage.and_then(|u| u.cache.as_ref()).and_then(|c| c.read),"cacheWriteTokens":usage.and_then(|u| u.cache.as_ref()).and_then(|c| c.write)});
        self.write(turn, result.as_ref().err().and_then(|e| e.cli.as_ref()));
    }
    fn write(&mut self, mut turn: serde_json::Value, outcome: Option<&super::health::CliOutcome>) {
        let Some(folder) = &self.folder else {
            return;
        };
        // Default OpenRouter-only folders remain byte-identical.
        let has_record = std::fs::read(folder.join("run.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .is_some_and(|v| v.get("cliCalls").is_some());
        if !has_record && self.plan.cli.is_none() {
            return;
        }
        let dispatched = self.dispatched.load(Ordering::SeqCst);
        turn["model"] = self.plan.model.clone().into();
        turn["dispatched"] = dispatched.into();
        turn["pack"] = self.plan.prefix.is_some().into();
        turn["endedAt"] = chrono::Utc::now().to_rfc3339().into();
        if self.plan.cli.is_some() {
            turn["framing"] = match self.framing.load(Ordering::SeqCst) {
                1 => "valid",
                2 => "invalid",
                _ => "not_checked",
            }
            .into();
        }
        files::update_cli_record(folder, |record| {
            if let Some(c) = &self.plan.cli {
                record.cli_calls += u64::from(dispatched);
                turn["seat"] = c.seat.clone().into();
                // The seat list keeps only the latest call; each turn keeps its own.
                if let Some(effort) = super::sent_effort(c.kind, c.model.as_deref(), c.effort) {
                    turn["effort"] = effort.into();
                }
                let seat = seat_record(c, outcome);
                if let Some(previous) = record.seats.iter_mut().find(|s| s["seat"] == seat["seat"])
                {
                    *previous = seat;
                } else {
                    record.seats.push(seat);
                }
            }
            record.turns.push(turn);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seat_records_hold_the_effort_really_sent_and_old_records_still_open() {
        use crate::cli_seats::{CliCall, CliKind, Effort, Pin, health::Auth};
        let record = |kind, model: Option<&str>, effort| {
            let pin = Pin {
                bin: "/synthetic/cli".into(),
                sha256: "synthetic".into(),
                version: "synthetic".into(),
                runtime_sha256: None,
                interp: None,
                interp_sha256: None,
            };
            seat_record(
                &CliCall {
                    flags_ok: true,
                    auth: Auth::Plan,
                    on_failure: crate::cli_seats::FailurePolicy::Ask,
                    openrouter_model: "vendor/own".into(),
                    kind,
                    seat: "member:a".into(),
                    bin: pin.bin.clone(),
                    pin,
                    model: model.map(str::to_owned),
                    effort,
                    budget: std::time::Duration::from_secs(1),
                },
                None,
            )["effort"]
                .as_str()
                .map(str::to_owned)
        };
        for (kind, model, effort, want) in [
            (CliKind::Claude, None, None, Some("low")),
            (CliKind::Claude, None, Some(Effort::High), Some("high")),
            (CliKind::Codex, None, None, Some("low")),
            (CliKind::Muse, None, None, Some("low")),
            (CliKind::Antigravity, None, None, Some("medium")),
            (
                CliKind::Antigravity,
                Some("gemini-4-neon-low"),
                None,
                Some("low"),
            ),
            (
                CliKind::Antigravity,
                Some("claude-opus-4-6-thinking"),
                None,
                None,
            ),
            (CliKind::Gemini, None, None, None),
            (CliKind::Qwen, None, None, None),
        ] {
            assert_eq!(record(kind, model, effort).as_deref(), want, "{kind:?}");
        }
        // A run saved before seats recorded their effort.
        let mut old = serde_json::to_value(RunRecord::default()).unwrap();
        old["seats"] = serde_json::json!([{"seat":"leader","kind":"claude","version":"1","model":null,"flags_ok":true,"auth":"plan"}]);
        let run: RunRecord = serde_json::from_value(old).unwrap();
        assert_eq!(run.seats.len(), 1);
    }
    #[test]
    fn a_later_stage_does_not_erase_the_effort_an_earlier_one_used() {
        use crate::cli_seats::{CliCall, CliKind, Effort, Pin, health::Auth};
        let folder = tempfile::tempdir().unwrap();
        for effort in [Effort::High, Effort::Medium] {
            let pin = Pin {
                bin: "/synthetic/cli".into(),
                sha256: "synthetic".into(),
                version: "synthetic".into(),
                runtime_sha256: None,
                interp: None,
                interp_sha256: None,
            };
            let plan = crate::cli_seats::plan::cli_plan(
                CliCall {
                    flags_ok: true,
                    auth: Auth::Plan,
                    on_failure: crate::cli_seats::FailurePolicy::Ask,
                    openrouter_model: "vendor/own".into(),
                    kind: CliKind::Claude,
                    seat: "member:a".into(),
                    bin: pin.bin.clone(),
                    pin,
                    model: None,
                    effort: Some(effort),
                    budget: std::time::Duration::from_secs(1),
                },
                None,
                1,
            );
            Turn::new(
                Some(folder.path().into()),
                &plan,
                Arc::new(AtomicBool::new(true)),
                Arc::new(AtomicU8::new(1)),
            )
            .finish(&Ok(Completion::default()));
        }
        let saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(folder.path().join("run.json")).unwrap())
                .unwrap();
        assert_eq!(saved["turns"][0]["effort"], "high");
        assert_eq!(saved["turns"][1]["effort"], "medium");
        assert_eq!(saved["seats"][0]["effort"], "medium");
    }
    #[test]
    fn stage_estimates_round_trip_and_read_legacy_debug_names() {
        for (kind, old, stable) in [
            (crate::engine::Kind::Members, "Members", "members"),
            (crate::engine::Kind::Combine, "Combine", "combine"),
            (crate::engine::Kind::Blow, "Blow", "blow"),
            (crate::engine::Kind::Retry(1), "Retry(1)", "retry:1"),
        ] {
            assert_eq!(kind.record_key(), stable);
            let old_json =
                serde_json::json!({"stage":old,"counterfactual":123,"openrouterTypical":0});
            let estimate: StageEstimate = serde_json::from_value(old_json).unwrap();
            assert_eq!(estimate.stage, stable);
            let saved = serde_json::to_value(&estimate).unwrap();
            assert_eq!(saved["stage"], stable);
            assert_eq!(
                serde_json::from_value::<StageEstimate>(saved).unwrap(),
                estimate
            );
            let mut run = RunRecord::default();
            run.approve_estimate(estimate.clone());
            run.approve_estimate(estimate);
            assert_eq!(run.stage_estimates.len(), 1);
        }
    }
}
