//! Money: worst-case price before paid work, a daily cap, and actual cost after.
//!
//! All amounts are integer millionths of a dollar. The estimate is an upper bound:
//! every input token at the prompt rate, every allowed output token at the highest
//! output rate. The daily ledger holds that bound while a call is in flight and
//! replaces it with the reported cost once known; an unknown outcome stays at the bound.
use crate::openrouter::{ChatRequest, MAX_OUTPUT_TOKENS, ModelInfo, Usage, per_million};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub type Micros = u64;

/// Dollars to whole micros, rounded up so a bound never shrinks.
pub fn usd_up(usd: f64) -> Micros {
    (usd * 1e6).ceil().max(0.0) as Micros
}

/// `$0.0042` below a dollar, `$12.35` above; always rounded up.
pub fn fmt_usd(micros: Micros) -> String {
    if micros == 0 {
        "$0.00".to_owned()
    } else if micros < 1_000_000 {
        format!("${:.4}", micros.div_ceil(100) as f64 / 10_000.0)
    } else {
        format!("${:.2}", micros.div_ceil(10_000) as f64 / 100.0)
    }
}

/// Everything needed to send one call and to price it first.
#[derive(Clone, Debug)]
pub struct CallPlan {
    pub model: String,
    pub max_tokens: u64,
    pub max_micros: Micros,
    pub free: bool,
    pub reasoning: Option<&'static str>,
    pub max_price: (f64, f64, f64),
    /// The code pack this call carries as its cached first block, if any.
    pub prefix: Option<Arc<String>>,
}
impl CallPlan {
    pub fn request(&self, system: Option<String>, user: String) -> ChatRequest {
        ChatRequest {
            model: self.model.clone(),
            system,
            user,
            prefix: self.prefix.clone(),
            max_tokens: self.max_tokens,
            reasoning: self.reasoning,
            max_price: Some(self.max_price),
        }
    }
}

/// Upper bound of prompt tokens for text of this many characters.
pub fn input_tokens(chars: usize) -> u64 {
    chars as u64 / 3 + 64
}

/// Upper bound of prompt tokens for packed code: `{:>5}| ` prefixes and indentation tokenise at
/// about 2.5 characters per token or worse, and every line costs a few tokens of its own.
pub fn pack_tokens(chars: usize, lines: usize) -> u64 {
    lines as u64 * 4 + chars as u64 * 2 / 5 + 64
}

/// A realistic count of prompt tokens for packed code, used only to decide whether a pack fits a
/// context window (never for money). Source code tokenises at about 3.5 characters per token on
/// the common tokenisers, so `chars * 10 / 35`, and the `{:>5}| ` line-number prefix plus the
/// newline add roughly one more token per line. This lands within a few percent of real counts
/// for code, while [`pack_tokens`] stays the strict worst case that every price is billed at.
pub fn pack_tokens_est(chars: usize, lines: usize) -> u64 {
    chars as u64 * 10 / 35 + lines as u64
}

/// Members write their PRDs (and attacks, and format repairs) at low reasoning effort.
pub const MEMBER_EFFORT: &str = "low";
/// The Squad Leader combines and rules at low effort too: the combine prompt makes it write its analysis out, and on Claude a high effort reserves most of max_tokens for hidden thinking.
pub const LEADER_EFFORT: &str = "low";

pub fn plan_call(info: &ModelInfo, input_chars: usize) -> Result<CallPlan, String> {
    plan_call_capped(info, input_chars, MAX_OUTPUT_TOKENS, MEMBER_EFFORT)
}

/// A Squad Leader call: the usual output ceiling at [`LEADER_EFFORT`].
pub fn plan_leader_call(info: &ModelInfo, input_chars: usize) -> Result<CallPlan, String> {
    plan_call_capped(info, input_chars, MAX_OUTPUT_TOKENS, LEADER_EFFORT)
}

/// [`plan_call`] with a chosen output ceiling and reasoning effort.
pub fn plan_call_capped(
    info: &ModelInfo,
    input_chars: usize,
    cap: u64,
    effort: &'static str,
) -> Result<CallPlan, String> {
    plan_call_packed(info, input_chars, 0, 0, cap, effort)
}

/// [`plan_call_capped`] for a call whose input is `rest_chars` of prompt plus a code pack bounded at
/// `pack_tokens` (see [`pack_tokens`]). The pack is marked for caching, and a cache write can
/// cost more than a plain input token, so its tokens are bounded at the higher of the two.
/// The price bills the strict `pack_tokens`; the context window and `max_tokens` are worked out
/// from the realistic `pack_est` (see [`pack_tokens_est`]).
pub fn plan_call_packed(
    info: &ModelInfo,
    rest_chars: usize,
    pack_tokens: u64,
    pack_est: u64,
    cap: u64,
    effort: &'static str,
) -> Result<CallPlan, String> {
    let input = input_tokens(rest_chars) + pack_tokens;
    let window_input = input_tokens(rest_chars) + pack_est.min(pack_tokens);
    let safety = 1024.max(info.context_length / 20);
    let available = info
        .context_length
        .checked_sub(window_input + safety)
        .filter(|n| *n >= 1024)
        .ok_or_else(|| {
            format!(
                "{} cannot hold this prompt (about {window_input} tokens in a {}-token window).",
                info.id, info.context_length
            )
        })?;
    let max_tokens = cap
        .min(info.max_completion.unwrap_or(MAX_OUTPUT_TOKENS))
        .min(available);
    if max_tokens < 1024 {
        return Err(format!(
            "{} allows too little output to write a PRD.",
            info.id
        ));
    }
    let usd = input as f64 * info.prompt
        + pack_tokens as f64 * (info.cached_input_rate() - info.prompt)
        + max_tokens as f64 * info.output_rate()
        + info.request;
    Ok(CallPlan {
        model: info.id.clone(),
        max_tokens,
        max_micros: usd_up(usd),
        free: info.is_free(),
        reasoning: info.supports_reasoning.then_some(effort),
        max_price: (
            per_million(info.prompt),
            per_million(info.output_rate()),
            info.request,
        ),
        prefix: None,
    })
}

/// Actual cost in micros when OpenRouter reported one.
pub fn actual_micros(usage: Option<&Usage>) -> Option<Micros> {
    usage?.cost.map(|c| (c * 1e6).round() as Micros)
}

/// What a finished call cost: reported by OpenRouter, or (`unknown`) held at the worst case.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cost {
    pub micros: Micros,
    pub unknown: bool,
}
impl Cost {
    pub fn label(&self) -> String {
        if self.unknown {
            format!("up to {} (cost not reported)", fmt_usd(self.micros))
        } else {
            fmt_usd(self.micros)
        }
    }
}

#[derive(Clone, Debug)]
pub struct QuoteLine {
    pub label: String,
    pub model: String,
    pub micros: Micros,
}
#[derive(Clone, Debug, Default)]
pub struct Quote {
    pub title: String,
    pub lines: Vec<QuoteLine>,
    /// Extra worst cases that only happen when needed (format repair).
    pub contingent: Vec<QuoteLine>,
    /// Worst case of retries and fallbacks, approved now but held against the daily cap
    /// one attempt at a time, only if it happens.
    pub extra: Option<QuoteLine>,
}
impl Quote {
    /// What is held up front: the calls themselves and their possible repairs.
    pub fn base_total(&self) -> Micros {
        self.lines
            .iter()
            .chain(&self.contingent)
            .map(|l| l.micros)
            .sum()
    }
    /// The whole worst case shown for approval, retries and fallbacks included.
    pub fn total(&self) -> Micros {
        self.base_total() + self.extra.as_ref().map_or(0, |l| l.micros)
    }
    pub fn is_free(&self) -> bool {
        self.total() == 0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    DailyCap {
        spent: Micros,
        cap: Micros,
        needs: Micros,
    },
    Storage,
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DailyCap { spent, cap, needs } => write!(
                f,
                "This would pass your daily cap: {} already counted today, {} needed, cap {} (SQUAD_DAILY_MAX_USD). Nothing was sent.",
                fmt_usd(*spent),
                fmt_usd(*needs),
                fmt_usd(*cap)
            ),
            Self::Storage => f.write_str(
                "Squad cannot save its daily spending record, so it will not spend. Nothing was sent.",
            ),
        }
    }
}

/// The day's counted spend, kept in `spend.json` in the data directory.
#[derive(Debug)]
pub struct Ledger {
    path: Option<PathBuf>,
    day: String,
    spent: Micros,
}
pub type SharedLedger = Arc<Mutex<Ledger>>;

impl Ledger {
    pub fn today() -> String {
        chrono::Local::now().format("%Y-%m-%d").to_string()
    }
    pub fn open(data_dir: &Path) -> Self {
        let path = data_dir.join("spend.json");
        let day = Self::today();
        let spent = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .filter(|v| v["day"].as_str() == Some(day.as_str()))
            .and_then(|v| v["micros"].as_u64())
            .unwrap_or(0);
        Self {
            path: Some(path),
            day,
            spent,
        }
    }
    /// A ledger that never touches disk, for tests.
    pub fn in_memory() -> Self {
        Self {
            path: None,
            day: Self::today(),
            spent: 0,
        }
    }
    pub fn spent(&self) -> Micros {
        self.spent
    }
    fn save(&self) -> Result<(), Refusal> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|_| Refusal::Storage)?;
        }
        let text = serde_json::json!({"day": self.day, "micros": self.spent}).to_string();
        let temp = path.with_extension("tmp");
        std::fs::write(&temp, text)
            .and_then(|()| std::fs::rename(&temp, path))
            .map_err(|_| Refusal::Storage)
    }
    /// Hold `micros` against the day, refusing when the cap would pass. Zero always passes.
    pub fn reserve(&mut self, micros: Micros, cap: Micros) -> Result<(), Refusal> {
        if micros == 0 {
            return Ok(());
        }
        if self.day != Self::today() {
            self.day = Self::today();
            self.spent = 0;
        }
        if self.spent.saturating_add(micros) > cap {
            return Err(Refusal::DailyCap {
                spent: self.spent,
                cap,
                needs: micros,
            });
        }
        self.spent += micros;
        self.save().inspect_err(|_| self.spent -= micros)
    }
    /// Replace a held bound with what was actually billed (or keep the bound).
    pub fn settle(&mut self, held: Micros, actual: Micros) {
        self.spent = self.spent.saturating_sub(held).saturating_add(actual);
        let _ = self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_total_is_lines_plus_contingent_plus_extra_for_every_shape() {
        let line = |micros| QuoteLine {
            label: "x".into(),
            model: "m".into(),
            micros,
        };
        for (contingent, extra) in [
            (vec![], None),
            (vec![line(30)], None),
            (vec![], Some(line(7))),
            (vec![line(30), line(5)], Some(line(7))),
        ] {
            let q = Quote {
                title: String::new(),
                lines: vec![line(100), line(200)],
                contingent: contingent.clone(),
                extra: extra.clone(),
            };
            let want: Micros = 300
                + contingent.iter().map(|l| l.micros).sum::<Micros>()
                + extra.as_ref().map_or(0, |l| l.micros);
            assert_eq!(q.total(), want);
        }
    }

    fn info() -> ModelInfo {
        ModelInfo {
            id: "~v/m-latest".into(),
            context_length: 1_000_000,
            max_completion: Some(128_000),
            prompt: 0.000_001,
            completion: 0.000_004,
            reasoning: None,
            request: 0.0,
            supports_reasoning: true,
            cache_read: None,
            cache_write: None,
            vision: false,
        }
    }

    #[test]
    fn a_cache_write_dearer_than_input_raises_the_bound_for_the_pack_only() {
        let mut dear = info();
        dear.cache_write = Some(0.000_001_25);
        let plain = plan_call_packed(&info(), 0, 100_000, 100_000, 1024, "low").unwrap();
        let packed = plan_call_packed(&dear, 0, 100_000, 100_000, 1024, "low").unwrap();
        // 100,000 pack tokens at $0.25/M extra.
        let extra = packed.max_micros - plain.max_micros;
        assert!((24_998..=25_002).contains(&extra), "{extra}");
        let none = plan_call_packed(&dear, 300_000, 0, 0, 1024, "low").unwrap();
        assert_eq!(none.max_micros, plain.max_micros);
    }

    #[test]
    fn the_pack_bound_never_falls_below_a_pessimistic_count_for_realistic_code() {
        // Indented code with short lines and the `{:>5}| ` number prefix of the pack.
        let mut text = String::new();
        for i in 1..=600 {
            let indent = " ".repeat(4 * (i % 5));
            text.push_str(&format!("{i:>5}| {indent}if a {{ b(); }}\n"));
            text.push_str(&format!("{:>5}| {indent}}}\n", i + 1));
        }
        let (chars, lines) = (text.chars().count(), text.lines().count());
        let pessimistic = (chars as f64 / 2.5).ceil() as u64;
        assert!(pack_tokens(chars, lines) >= pessimistic);
        assert!(
            pack_tokens(chars, lines) > input_tokens(chars),
            "the old chars/3 bound was lower"
        );
        // Short lines cost a few tokens each on top of their characters.
        assert!(pack_tokens(10, 10) >= 10 * 4);
        // The bound is what a call is priced and fitted with.
        let dear = info();
        let with = plan_call_packed(
            &dear,
            0,
            pack_tokens(chars, lines),
            pack_tokens(chars, lines),
            1024,
            "low",
        )
        .unwrap();
        let old = plan_call_packed(
            &dear,
            0,
            input_tokens(chars),
            input_tokens(chars),
            1024,
            "low",
        )
        .unwrap();
        assert!(with.max_micros > old.max_micros);
    }

    #[test]
    fn worst_case_is_prompt_plus_every_allowed_output_token() {
        let plan = plan_call(&info(), 3000).unwrap();
        assert_eq!(plan.max_tokens, 64_000);
        // 1,064 input tokens at $1/M plus 64,000 output tokens at $4/M.
        assert!(
            (257_064..=257_066).contains(&plan.max_micros),
            "{}",
            plan.max_micros
        );
        assert!(!plan.free);
        assert_eq!(plan.max_price.0, 1.0);
        assert_eq!(plan.max_price.1, 4.0);
    }

    #[test]
    fn reasoning_rate_above_the_completion_rate_is_what_is_priced() {
        let mut model = info();
        model.reasoning = Some(0.00001);
        assert_eq!(plan_call(&model, 0).unwrap().max_micros, 64 + 640_000);
    }

    #[test]
    fn output_is_clamped_to_the_model_and_the_window() {
        let mut model = info();
        model.max_completion = Some(8_000);
        assert_eq!(plan_call(&model, 0).unwrap().max_tokens, 8_000);
        model.max_completion = None;
        model.context_length = 40_000;
        assert!(plan_call(&model, 0).unwrap().max_tokens < 40_000);
        assert!(plan_call(&model, 400_000).is_err());
    }

    #[test]
    fn free_models_cost_nothing() {
        let mut model = info();
        model.prompt = 0.0;
        model.completion = 0.0;
        let plan = plan_call(&model, 100).unwrap();
        assert!(plan.free && plan.max_micros == 0);
    }

    #[test]
    fn the_cap_refuses_and_settling_returns_the_unused_hold() {
        let mut ledger = Ledger::in_memory();
        ledger.reserve(600_000, 1_000_000).unwrap();
        assert!(matches!(
            ledger.reserve(500_000, 1_000_000),
            Err(Refusal::DailyCap { .. })
        ));
        assert_eq!(ledger.spent(), 600_000);
        ledger.settle(600_000, 100_000);
        assert_eq!(ledger.spent(), 100_000);
        ledger.reserve(900_000, 1_000_000).unwrap();
        ledger.reserve(0, 0).unwrap();
    }

    #[test]
    fn the_ledger_survives_a_restart_within_the_day() {
        let dir = tempfile::tempdir().unwrap();
        let mut ledger = Ledger::open(dir.path());
        ledger.reserve(250_000, 1_000_000).unwrap();
        assert_eq!(Ledger::open(dir.path()).spent(), 250_000);
    }

    #[test]
    fn dollars_read_plainly_and_round_up() {
        assert_eq!(fmt_usd(0), "$0.00");
        assert_eq!(fmt_usd(1), "$0.0001");
        assert_eq!(fmt_usd(4_200), "$0.0042");
        assert_eq!(fmt_usd(1_501_000), "$1.51");
    }

    #[test]
    fn a_big_repo_fits_a_million_token_window_by_the_estimate_but_is_priced_at_the_bound() {
        // The Squad repo: about 1.7 MB of source, 2.05M characters once numbered, in 50,588 lines.
        let (chars, lines) = (2_050_000, 50_588);
        let (strict, est) = (pack_tokens(chars, lines), pack_tokens_est(chars, lines));
        assert!(strict > 1_000_000, "the strict bound is over 1M: {strict}");
        assert!((630_000..640_000).contains(&est), "{est}");
        let plan = plan_call_packed(&info(), 0, strict, est, 64_000, "low").unwrap();
        assert!(plan.max_tokens >= 1024 && plan.max_tokens <= 64_000);
        // Input is billed at the strict bound, not the estimate.
        let strict_usd =
            (strict + input_tokens(0)) as f64 * 0.000_001 + plan.max_tokens as f64 * 0.000_004;
        assert_eq!(plan.max_micros, usd_up(strict_usd));
        // A pack that truly exceeds the window is still refused, never a negative max_tokens.
        let huge = plan_call_packed(&info(), 0, 5_000_000, 3_900_000, 64_000, "low");
        assert!(huge.unwrap_err().contains("cannot hold this prompt"));
        let tight = plan_call_packed(&info(), 0, 1_200_000, 960_000, 64_000, "low");
        assert!(tight.is_err());
    }
}
