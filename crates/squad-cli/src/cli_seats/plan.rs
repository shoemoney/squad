//! Dollar-free call plans and separate OpenRouter counterfactuals.
use super::{CliCall, CliKind};
use crate::{
    engine::Kind,
    money::{CallPlan, Micros},
};
use std::sync::Arc;
pub fn cli_plan(call: CliCall, prefix: Option<Arc<String>>, max_tokens: u64) -> CallPlan {
    CallPlan {
        model: format!("cli:{}", call.kind.bin_name()),
        cli: Some(Arc::new(call)),
        max_tokens,
        max_micros: 0,
        free: true,
        reasoning: None,
        max_price: (0., 0., 0.),
        image_price: 0.,
        prefix,
        images: None,
    }
}
#[derive(Clone, Debug)]
pub struct CliLine {
    pub seat: String,
    pub who: String,
    pub kind: CliKind,
    pub model: String,
    pub version: String,
}
#[derive(Clone, Debug, Default)]
pub struct Savings {
    pub openrouter_worst: Micros,
    pub openrouter_typical: Micros,
    pub baseline_worst: Option<Micros>,
    pub baseline_typical: Option<Micros>,
    pub pct: Option<u8>,
}
#[derive(Clone, Debug)]
pub struct SeatQuote {
    pub kind: Kind,
    pub cli: Vec<CliLine>,
    pub savings: Savings,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn savings_match_all_cold_warm_hand_arithmetic_cells_and_mixed_roster() {
        let rows: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/cli/quote-hand-arithmetic.json"
        ))
        .unwrap();
        let mut writers = std::collections::BTreeMap::new();
        for row in rows.as_array().unwrap() {
            let model = row["model"].as_str().unwrap();
            let info = crate::openrouter::ModelInfo {
                id: model.into(),
                context_length: 1_000_000,
                max_completion: Some(32000),
                prompt: row["input"].as_f64().unwrap(),
                completion: row["output"].as_f64().unwrap(),
                reasoning: None,
                request: 0.,
                supports_reasoning: true,
                cache_read: row["cache"].as_f64(),
                cache_write: None,
                cache_write_1h: None,
                overrides: vec![],
                vision: false,
                image: 0.,
            };
            let got = crate::money::typical_call_usd(
                &info,
                row["rest"].as_u64().unwrap(),
                300000,
                row["hot"].as_bool().unwrap(),
                row["out"].as_u64().unwrap(),
            );
            assert!((got - row["usd"].as_f64().unwrap()).abs() < 1e-9, "{row}");
            if row["stage"] == "writer" && row["hot"] == false {
                writers.insert(model, got);
            }
        }
        let baseline: f64 = writers
            .iter()
            .filter(|(m, _)| **m != "anthropic/leader")
            .map(|(_, v)| v)
            .sum();
        let routed = baseline - writers["openai/gpt"] - writers["anthropic/haiku"];
        assert!((baseline - 2.27865).abs() < 1e-9);
        assert!((routed - 1.28865).abs() < 1e-9);
        assert!((1. - routed / baseline - 0.4344677775).abs() < 0.00001);
    }
    #[test]
    fn a_cli_plan_is_zero_and_free() {
        let pin = super::super::Pin {
            bin: "/synthetic/cli".into(),
            sha256: "synthetic".into(),
            version: "synthetic".into(),
            runtime_sha256: None,
            interp: None,
            interp_sha256: None,
        };
        let plan = cli_plan(
            CliCall {
                kind: CliKind::Codex,
                seat: "member:fake".into(),
                bin: pin.bin.clone(),
                pin,
                model: None,
                budget: std::time::Duration::from_secs(60),
            },
            Some(Arc::new("pack".into())),
            16000,
        );
        assert_eq!(plan.max_micros, 0);
        assert!(plan.free);
        assert_eq!(plan.max_price, (0., 0., 0.));
        assert!(plan.reasoning.is_none() && plan.images.is_none());
        assert_eq!(plan.prefix.as_deref().unwrap(), "pack");
        assert!(plan.cli.is_some());
    }
}
