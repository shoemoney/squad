//! Dollar-free call plans and separate OpenRouter counterfactuals.
use super::{CliCall, CliKind};
use crate::money::{CallPlan, Micros};
use std::sync::Arc;
pub fn cli_plan(call: CliCall, prefix: Option<Arc<String>>, max_tokens: u64) -> CallPlan {
    CallPlan {
        model: format!("cli:{}", call.kind.bin_name()),
        cli_attack: None,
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
    /// The effort this seat runs at.
    pub effort: String,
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
        // The question call is a second call on the leader's own seat, not another seat.
        let count = self
            .cli
            .iter()
            .filter(|l| l.who != crate::ask::QUOTE_LABEL)
            .count();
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
                "{}: {} · {} · {} · effort {}",
                line.who,
                line.kind.bin_name(),
                line.model,
                line.version,
                line.effort
            ));
        }
        notes
    }
}
/// Muse has no max-output argv flag; use the same answer allowance at every gate.
pub const MUSE_ANSWER_RESERVE: u64 = 4_096;

/// Tokens counted against the prompt/context fit cap. agy bounds input alone.
pub fn fit_reserve(kind: CliKind, out: u64) -> u64 {
    if kind == CliKind::Antigravity {
        0
    } else {
        answer_reserve(kind, out)
    }
}

pub fn answer_reserve(kind: CliKind, out: u64) -> u64 {
    out.min(if kind == CliKind::Muse {
        MUSE_ANSWER_RESERVE
    } else {
        crate::engine::MEMBER_FIT_OUTPUT_TOKENS
    })
}

/// The tokens a seat counts for code of this many characters and lines, as its size check does.
pub fn code_tokens(kind: CliKind, (chars, lines): (usize, usize)) -> u64 {
    if kind == CliKind::Antigravity {
        return crate::money::input_tokens(chars);
    }
    crate::money::pack_window_tokens(
        kind.bin_name(),
        crate::money::pack_tokens(chars, lines),
        crate::money::pack_tokens_est(chars, lines),
        chars,
    )
}

/// The most code each writer's plan seat takes in one call, smallest first.
/// The writers' rooms for a mode before anything else is known. A review carries only Squad's
/// own words, so its room is the one the run will have. A feature also carries a request nobody
/// has typed yet, so it keeps room for a typical one.
pub fn mode_rooms<'a>(
    seats: &super::SeatMap,
    settings: &super::CliSettings,
    nicks: impl Iterator<Item = &'a str>,
    mode: crate::modes::Mode,
) -> Vec<(CliKind, u64)> {
    use crate::{modes::Mode, prompts};
    let system = prompts::system_message_for(mode);
    // The repository's name is not known yet: allow for a long one.
    let idea = format!("Code review of the repository `{}`", "n".repeat(40));
    let user = prompts::member_user_message_for(mode, &idea, None);
    writer_rooms(seats, settings, nicks, |kind| match mode {
        Mode::Review => besides(kind, &system, &user),
        _ => fit_reserve(kind, u64::MAX) + crate::money::TYPICAL_PROMPT_TOKENS,
    })
}

/// What a writer's call on this seat carries beside the code: the words and the answer.
pub fn besides(kind: CliKind, system: &str, user: &str) -> u64 {
    if kind == CliKind::Antigravity {
        let tail = super::run::user_text_for(user, "0000000000000000", None);
        let chars = system.chars().count() + tail.chars().count() + 4;
        // The count's fixed part is already in the code's own count. One short of it, so
        // rounding can never make the room look larger than it is.
        return crate::money::input_tokens(chars) - (crate::money::input_tokens(0) - 1);
    }
    let suffix = if kind == CliKind::Codex {
        super::codex::SUFFIX_CHARS
    } else {
        0
    };
    let chars = system.chars().count() + user.chars().count() + suffix;
    crate::money::input_tokens(chars) + fit_reserve(kind, crate::openrouter::MAX_OUTPUT_TOKENS)
}

pub fn writer_rooms<'a>(
    seats: &super::SeatMap,
    settings: &super::CliSettings,
    nicks: impl Iterator<Item = &'a str>,
    // What a call on this seat carries beside the code: Squad's words and the answer.
    besides: impl Fn(CliKind) -> u64,
) -> Vec<(CliKind, u64)> {
    let mut rooms: Vec<_> = nicks
        .filter(|_| !settings.off)
        .filter_map(|nick| seats.get(&super::member_seat(nick)).copied())
        // No limit means the seat takes nothing and says so itself.
        .filter(|kind| settings.token_limit(*kind, false) > 0)
        .map(|kind| {
            // The prompt and the answer share the limit with the code.
            let limit = settings.token_limit(kind, false);
            (kind, limit.saturating_sub(besides(kind)))
        })
        // A limit below the reserve leaves no room, which is not the same as no seat.
        .collect();
    rooms.sort_by_key(|(_, room)| *room);
    rooms
}

/// Largest B-arm writer wordCounts across committed r3-pair-1..13.json:
/// idea 8,283 (pair 11), feature 5,098 (pair 5), review 3,773 (pair 13).
/// Six characters/word plus 5%, rounded up to the next 100 characters.
/// Design is uncalibrated: use the largest calibrated allowance (idea).
/// Actual complete prompts, including the saved pack, are checked again.
pub fn expected_writer_chars(mode: crate::modes::Mode) -> usize {
    match mode {
        crate::modes::Mode::Plan | crate::modes::Mode::Design => 52_200,
        crate::modes::Mode::Feature => 32_200,
        crate::modes::Mode::Review => 23_800,
    }
}

/// Doctor and the engine's before-writers gate share this check. Input includes
/// the pack and rendered prompt, excluding the answer reserve added here.
pub fn combine_fits(
    kind: CliKind,
    input_tokens: u64,
    bytes: usize,
    token_limit: u64,
    byte_limit: usize,
) -> bool {
    input_tokens.saturating_add(fit_reserve(kind, u64::MAX)) <= token_limit && bytes <= byte_limit
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_limit_below_the_reserve_keeps_the_seat_with_no_room() {
        let kind = CliKind::Claude;
        let seats = [("member:a".to_owned(), kind)].into_iter().collect();
        let mut settings = super::super::CliSettings::default();
        settings.token_limits.insert(kind, 1_000);
        let rooms = writer_rooms(&seats, &settings, ["a"].into_iter(), |_| 3_000);
        assert_eq!(rooms, [(kind, 0)]);
    }
    #[test]
    fn agy_combine_fit_uses_prompt_only_boundary() {
        assert!(combine_fits(CliKind::Antigravity, 32_000, 100, 32_000, 100));
        assert!(!combine_fits(
            CliKind::Antigravity,
            32_001,
            100,
            32_000,
            100
        ));
        assert!(!combine_fits(
            CliKind::Antigravity,
            32_000,
            101,
            32_000,
            100
        ));
        assert_eq!(answer_reserve(CliKind::Antigravity, 64_000), 16_000);
    }
    #[test]
    fn writer_allowances_cover_largest_measured_b_writer_plus_five_percent() {
        let mut maxima = std::collections::BTreeMap::<String, usize>::new();
        for raw in [
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-1.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-2.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-3.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-4.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-5.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-6.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-7.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-8.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-9.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-10.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-11.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-12.json"),
            include_str!("../../../../docs/benchmarks/cli-seats-p3/r3-pair-13.json"),
        ] {
            let record: serde_json::Value = serde_json::from_str(raw).unwrap();
            let counts = record["arms"]["B"]["wordCounts"].as_object().unwrap();
            for member in record["roster"].as_array().unwrap() {
                let suffix = format!("-{}.prd.md", member["nick"].as_str().unwrap());
                for (name, words) in counts {
                    if name.ends_with(&suffix) {
                        let max = maxima
                            .entry(record["mode"].as_str().unwrap().into())
                            .or_default();
                        *max = (*max).max(words.as_u64().unwrap() as usize);
                    }
                }
            }
        }
        for (name, mode) in [
            ("idea", crate::modes::Mode::Plan),
            ("feature", crate::modes::Mode::Feature),
            ("review", crate::modes::Mode::Review),
        ] {
            let with_margin = (maxima[name] * 6 * 105).div_ceil(100);
            assert_eq!(expected_writer_chars(mode), with_margin.div_ceil(100) * 100);
        }
        assert_eq!(
            expected_writer_chars(crate::modes::Mode::Design),
            expected_writer_chars(crate::modes::Mode::Plan)
        );
    }

    #[test]
    fn seat_display_names_cover_members_leader_and_debate() {
        for (seat, expected) in [
            ("leader", "Squad Leader"),
            ("member:gemini", "gemini"),
            ("debate_a", "Debater A"),
            ("debate_b", "Debater B"),
            ("debate_judge", "Debate judge"),
            ("unknown", "unknown"),
        ] {
            assert_eq!(super::super::seat_display_name(seat), expected);
        }
    }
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
                        effort: "low".into(),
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
                effort: None,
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
