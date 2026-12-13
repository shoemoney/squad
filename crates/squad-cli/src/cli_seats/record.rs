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
}
pub(crate) struct Turn {
    folder: Option<PathBuf>,
    plan: CallPlan,
    dispatched: Arc<AtomicBool>,
    framing: Arc<AtomicU8>,
    result: Option<serde_json::Value>,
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
            result: None,
        }
    }
    pub fn finish(&mut self, result: &Result<Completion, CallError>) {
        let (outcome, usage) = match result {
            Ok(c) => ("complete".to_owned(), c.usage.as_ref()),
            Err(e) => (
                e.cli
                    .as_ref()
                    .map(|o| o.label())
                    .unwrap_or("OpenRouter failed")
                    .to_owned(),
                e.usage.as_ref(),
            ),
        };
        self.result = Some(
            serde_json::json!({"outcome":outcome,"costMicros":crate::money::actual_micros(usage),"promptTokens":usage.and_then(|u| u.prompt_tokens),"completionTokens":usage.and_then(|u| u.completion_tokens),"cacheReadTokens":usage.and_then(|u| u.cache.as_ref()).and_then(|c| c.read),"cacheWriteTokens":usage.and_then(|u| u.cache.as_ref()).and_then(|c| c.write)}),
        );
    }
}
impl Drop for Turn {
    fn drop(&mut self) {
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
        let mut turn = self
            .result
            .take()
            .unwrap_or_else(|| serde_json::json!({"outcome":"cancelled"}));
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
                let seat = serde_json::json!({"seat":c.seat,"kind":c.kind.bin_name(),"version":c.pin.version,"model":c.model,"flags_ok":true,"auth":"plan"});
                if !record.seats.contains(&seat) {
                    record.seats.push(seat);
                }
            }
            record.turns.push(turn);
        });
    }
}
