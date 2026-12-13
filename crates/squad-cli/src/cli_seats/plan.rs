//! Dollar-free call plans and separate OpenRouter counterfactuals.
use super::{CliCall, CliKind};
use crate::money::{CallPlan, Micros};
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
    pub who: String,
    pub kind: CliKind,
    pub model: String,
    pub version: String,
}
#[derive(Clone, Debug, Default)]
pub struct Savings {
    pub openrouter_typical: Micros,
    pub baseline_typical: Option<Micros>,
    pub pct: Option<u8>,
    pub cli_typical: Option<Micros>,
}
#[derive(Clone, Debug)]
pub struct SeatQuote {
    pub cli: Vec<CliLine>,
    pub savings: Savings,
}
impl SeatQuote {
    pub fn notes(&self) -> Vec<String> {
        let count = self.cli.len();
        let mut notes = vec![format!(
            "{count} {} on your plans · $0 OpenRouter · spends plan quota",
            if count == 1 { "seat" } else { "seats" }
        )];
        notes.push(match self.savings.cli_typical {
            Some(n) => format!(
                "If these seats were OpenRouter: about {} typical",
                crate::money::fmt_usd(n)
            ),
            None => "OpenRouter baseline unavailable".into(),
        });
        if let Some(n) = self
            .savings
            .baseline_typical
            .map(|baseline| baseline.saturating_sub(self.savings.openrouter_typical))
        {
            notes.push(format!(
                "Estimated OpenRouter saving: {} ({}%)",
                crate::money::fmt_usd(n),
                self.savings.pct.unwrap_or(0)
            ));
        }
        if self.cli.iter().any(|line| line.kind == CliKind::Muse) {
            notes.push(super::prove::MUSE_CONSENT.into());
        }
        for line in &self.cli {
            notes.push(format!(
                "{}: {} · {} · {}",
                line.who,
                line.kind.bin_name(),
                line.model,
                line.version
            ));
        }
        notes
    }
}
/// Muse has no max-output argv flag; use the same answer allowance at every gate.
pub const MUSE_ANSWER_RESERVE: u64 = 4_096;

pub fn answer_reserve(kind: CliKind, out: u64) -> u64 {
    out.min(if kind == CliKind::Muse {
        MUSE_ANSWER_RESERVE
    } else {
        crate::engine::MEMBER_FIT_OUTPUT_TOKENS
    })
}

/// Calibrated from B writer wordCounts in committed r3-pair-11/12/13.json:
/// idea mean 5,698.4 words, feature 3,277.2, review 3,000.6. At six
/// characters/word, 36k/24k/22k chars leave ~5%/22%/22% margin respectively.
/// These are roster averages, not per-writer maxima; actual prompts are rechecked.
pub fn expected_writer_chars(mode: crate::modes::Mode) -> usize {
    match mode {
        crate::modes::Mode::Plan => 36_000,
        crate::modes::Mode::Feature => 24_000,
        crate::modes::Mode::Review => 22_000,
        crate::modes::Mode::Design => 24_000,
    }
}

/// Shared by doctor and preflight; input includes pack and rendered prompt.
pub fn combine_fits(
    kind: CliKind,
    input_tokens: u64,
    bytes: usize,
    token_limit: u64,
    byte_limit: usize,
) -> bool {
    input_tokens.saturating_add(answer_reserve(kind, u64::MAX)) <= token_limit
        && bytes <= byte_limit
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notes_show_only_cli_counterfactual_and_singular_or_plural() {
        for count in [1, 2] {
            let quote = SeatQuote {
                cli: (0..count)
                    .map(|i| CliLine {
                        who: i.to_string(),
                        kind: CliKind::Muse,
                        model: "default".into(),
                        version: "fixture".into(),
                    })
                    .collect(),
                savings: Savings {
                    baseline_typical: Some(37_300),
                    openrouter_typical: 23_700,
                    cli_typical: Some(13_600),
                    pct: Some(36),
                },
            };
            let notes = quote.notes();
            let disclosure = notes.join("\n");
            for phrase in [
                "Contributor mode",
                "Meta may train",
                "code, files, context and responses",
                "--contributor-mode off",
                "every model call",
            ] {
                assert!(disclosure.contains(phrase), "{disclosure}");
                assert!(
                    include_str!("../../../../docs/cli-seats.md").contains(phrase),
                    "guide missing {phrase}"
                );
            }
            assert!(notes[0].starts_with(if count == 1 {
                "1 seat on"
            } else {
                "2 seats on"
            }));
            assert!(notes[1].contains("$0.0136"));
            assert!(!notes[1].contains("$0.0373"));
            assert!(notes[2].contains("$0.0136"));
            let mut unavailable = quote.clone();
            unavailable.savings.cli_typical = None;
            assert_eq!(unavailable.notes()[1], "OpenRouter baseline unavailable");
        }
    }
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
                flags_ok: true,
                auth: crate::cli_seats::health::Auth::Plan,
                on_failure: crate::cli_seats::FailurePolicy::Ask,
                openrouter_model: "vendor/own".into(),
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
