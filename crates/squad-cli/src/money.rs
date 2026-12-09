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
    /// USD per image the model charges, capped as `provider.max_price.image` when images go out.
    pub image_price: f64,
    /// The code pack this call carries as its cached first block, if any.
    pub prefix: Option<Arc<String>>,
    /// Screenshots this call carries (Design Review), as base64 data URLs.
    pub images: Option<Arc<Vec<String>>>,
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
            image_price: self.image_price,
            images: self.images.clone(),
        }
    }
}

/// Upper bound of prompt tokens for text of this many characters.
pub fn input_tokens(chars: usize) -> u64 {
    chars as u64 / 3 + 64
}

// Typical output sizes, for the "Typical cost" line only. They are display numbers: never used
// for approval, holds, max_usd or the daily cap, which all stay on the worst case.
// Source (re-derived 2026-12-07): the two evidence runs in
// docs/notes/cook/code-modes/evidence/r1/runs/ (habit-tracker-code-review and
// add-weekly-email-digests...), word counts of the saved files at 1.4 tokens per word:
//   writer PRDs (dsflash, gemflash, mini; 6 files)      avg 3.3k words  -> 4.6k tokens
//   Ultimate PRD (4,943 and 6,202 words)                avg 5.6k words  -> 7.8k tokens
//   combine stage = analysis + Ultimate PRD + audit     6.9k and 9.5k words -> 9.7k and 13.3k, avg 11.5k
//   ruling stage = blow-it-up rulings + v2 PRD          7.9k and 8.2k words -> 11.0k and 11.5k, avg 11.3k
// The old 10k combine figure showed about half the real combine stage ($0.025-$0.031 measured in
// run.json). Attack replies are not saved in those folders, so that figure is unchanged.
// Retries are not part of "typical".
/// A writer's PRD.
pub const TYPICAL_WRITER_OUT: u64 = 4_600;
/// The combine stage: analysis, the Ultimate PRD and the audit.
pub const TYPICAL_COMBINE_OUT: u64 = 11_500;
/// One attack (the defect list).
pub const TYPICAL_ATTACK_OUT: u64 = 3_000;
/// The ruling plus the v2 PRD.
pub const TYPICAL_RULING_OUT: u64 = 11_300;
/// Hidden reasoning a reasoning model adds at the low effort Squad asks for.
pub const TYPICAL_REASONING_OUT: u64 = 2_000;
/// System prompt, idea and framing around the pack or the PRDs.
pub const TYPICAL_PROMPT_TOKENS: u64 = 3_000;
/// A writer's PRD read back by the combine.
pub const TYPICAL_PRD_TOKENS: u64 = 4_600;
/// The Ultimate PRD read back by the attackers and the ruling.
pub const TYPICAL_ULTIMATE_TOKENS: u64 = 7_800;

/// What one call typically costs, in dollars: `rest_tokens` of prompt, `pack_tokens` of cached
/// pack (read at the cache-read price when `hot`, else written at the cache-write price), and
/// `out_tokens` of answer plus a modest reasoning allowance. Always at the tier its input size
/// picks.
pub fn typical_call_usd(
    info: &ModelInfo,
    rest_tokens: u64,
    pack_tokens: u64,
    hot: bool,
    out_tokens: u64,
) -> f64 {
    let rates = info.rates_for(rest_tokens + pack_tokens);
    let pack_rate = match (hot, rates.cache_read_rate()) {
        (true, Some(read)) => read,
        _ => rates.pack_write_rate(),
    };
    let out = out_tokens
        + if info.supports_reasoning {
            TYPICAL_REASONING_OUT
        } else {
            0
        };
    rest_tokens as f64 * rates.prompt
        + pack_tokens as f64 * pack_rate
        + out as f64 * rates.output_rate()
        + rates.request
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

/// True for Claude models (`anthropic/...` and `~anthropic/...`): their tokenizer counts numbered
/// code far denser than the common ones (a live 1.9 MB pack was 1.09M tokens against an estimate
/// of 738.5k), so the context-window check must use a count that cannot be lower than reality.
pub fn is_anthropic(model: &str) -> bool {
    model.starts_with("anthropic/") || model.starts_with("~anthropic/")
}

/// The pack's token count for the context-window check of `model`, the one place the tokenizer
/// family rule lives. Claude gets the larger of the strict bound ([`pack_tokens`]) and
/// `chars / 1.7`; every other family keeps the realistic estimate (`est`, see
/// [`pack_tokens_est`]), which Gemini and GPT read successfully at 1M-token windows.
pub fn pack_window_tokens(model: &str, strict: u64, est: u64, chars: usize) -> u64 {
    if is_anthropic(model) {
        strict.max(chars as u64 * 10 / 17)
    } else {
        est.min(strict)
    }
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
    plan_call_for_pack(info, rest_chars, pack_tokens, pack_est, 0, cap, effort)
}

/// [`plan_call_packed`] that also knows the pack's character count, which the Claude window rule
/// ([`pack_window_tokens`]) needs.
pub fn plan_call_for_pack(
    info: &ModelInfo,
    rest_chars: usize,
    pack_tokens: u64,
    pack_est: u64,
    pack_chars: usize,
    cap: u64,
    effort: &'static str,
) -> Result<CallPlan, String> {
    // Claude counts more than the strict bound: bill (and pick the tier at) the larger count.
    let billed_pack = if is_anthropic(&info.id) {
        pack_window_tokens(&info.id, pack_tokens, pack_est, pack_chars)
    } else {
        pack_tokens
    };
    let input = input_tokens(rest_chars) + billed_pack;
    let window_input =
        input_tokens(rest_chars) + pack_window_tokens(&info.id, pack_tokens, pack_est, pack_chars);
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
    let rates = info.rates_for(input);
    let usd = input as f64 * rates.prompt
        + billed_pack as f64 * (rates.pack_write_rate() - rates.prompt)
        + max_tokens as f64 * rates.output_rate()
        + rates.request;
    Ok(CallPlan {
        model: info.id.clone(),
        max_tokens,
        max_micros: usd_up(usd),
        free: info.is_free(),
        reasoning: info.supports_reasoning.then_some(effort),
        max_price: (
            per_million(rates.prompt),
            per_million(rates.output_rate()),
            rates.request,
        ),
        image_price: info.image,
        prefix: None,
        images: None,
    })
}

/// The most input tokens one screenshot can cost on any model (a tall page shot is downscaled
/// or tiled; this bounds it). Used for the fit check and, with `pricing.image`, for the price.
pub const IMAGE_TOKENS_WORST: u64 = 4_000;

/// The worst-case price of sending `count` images to `info`: the catalogue's `pricing.image`
/// for each one, on top of the image tokens the call already counts as prompt tokens.
pub fn image_micros(info: &ModelInfo, count: usize) -> Micros {
    usd_up(info.image * count as f64)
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
            crate::app::fmt_spent(self.micros)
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
///
/// File-backed ledgers are a locked authority shared by every Squad process: each reserve and
/// settle takes an exclusive lock on the sidecar `spend.lock`, re-reads `spend.json`, applies its
/// change, and writes a process-unique temp file that is renamed over `spend.json`. The held
/// amounts are part of the file's total, so a crash leaves unresolved holds counted as spent.
#[derive(Debug)]
pub struct Ledger {
    path: Option<PathBuf>,
    /// The day of the last reserve (in-memory ledgers reset their total when it changes).
    day: String,
    /// Held-but-unsettled micros per day this process reserved: a settle is matched to the
    /// day its hold was taken on and applies to that day's record only.
    holds: std::collections::BTreeMap<String, Micros>,
    /// In-memory ledgers only (no path).
    spent: Micros,
    day_override: Option<String>,
}
pub type SharedLedger = Arc<Mutex<Ledger>>;

/// What `spend.json` holds right now.
enum Disk {
    Missing,
    Day(String, Micros),
    Corrupt,
}

impl Ledger {
    pub fn today() -> String {
        chrono::Local::now().format("%Y-%m-%d").to_string()
    }
    fn now(&self) -> String {
        self.day_override.clone().unwrap_or_else(Self::today)
    }
    /// Pretend it is another day (tests only).
    #[cfg(test)]
    pub(crate) fn set_day(&mut self, day: &str) {
        self.day_override = Some(day.to_owned());
    }
    pub fn open(data_dir: &Path) -> Self {
        Self {
            path: Some(data_dir.join("spend.json")),
            day: Self::today(),
            holds: Default::default(),
            spent: 0,
            day_override: None,
        }
    }
    /// A ledger that never touches disk, for tests.
    pub fn in_memory() -> Self {
        Self {
            path: None,
            day: Self::today(),
            holds: Default::default(),
            spent: 0,
            day_override: None,
        }
    }
    fn read_disk(path: &Path) -> Disk {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Disk::Missing,
            Err(_) => return Disk::Corrupt,
        };
        let parsed = serde_json::from_str::<serde_json::Value>(&text).ok();
        match parsed
            .as_ref()
            .and_then(|v| Some((v["day"].as_str()?.to_owned(), v["micros"].as_u64()?)))
        {
            Some((day, micros)) => Disk::Day(day, micros),
            None => Disk::Corrupt,
        }
    }
    /// Today's counted spend as the file holds it; a corrupt file counts as the cap (unknown).
    pub fn spent(&self) -> Micros {
        let Some(path) = &self.path else {
            return if self.day == self.now() {
                self.spent
            } else {
                0
            };
        };
        match Self::read_disk(path) {
            Disk::Day(day, micros) if day == self.now() => micros,
            Disk::Corrupt => Micros::MAX,
            _ => 0,
        }
    }
    /// Money held for calls still in flight today (already counted inside `spent`).
    pub fn held(&self) -> Micros {
        self.holds.get(&self.now()).copied().unwrap_or(0)
    }
    /// Run `change(day_total) -> new_total` under the exclusive lock and persist it atomically.
    /// Returns what `change` returned.
    fn locked<T>(
        &mut self,
        change: impl FnOnce(&str, Micros) -> Result<(Micros, T), Refusal>,
    ) -> Result<T, Refusal> {
        let now = self.now();
        let Some(path) = self.path.clone() else {
            if self.day != now {
                self.day = now.clone();
                self.spent = 0;
            }
            let (total, out) = change(&now, self.spent)?;
            self.spent = total;
            return Ok(out);
        };
        let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
        std::fs::create_dir_all(&dir).map_err(|_| Refusal::Storage)?;
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path.with_file_name("spend.lock"))
            .map_err(|_| Refusal::Storage)?;
        lock.lock().map_err(|_| Refusal::Storage)?;
        let before = match Self::read_disk(&path) {
            Disk::Missing => 0,
            Disk::Day(day, micros) if day == now => micros,
            Disk::Day(..) => 0,
            Disk::Corrupt => return Err(Refusal::Storage),
        };
        let (total, out) = change(&now, before)?;
        if total != before || !path.exists() {
            let text = serde_json::json!({"day": now, "micros": total}).to_string();
            let temp = path.with_extension(format!("tmp{}", std::process::id()));
            std::fs::File::create(&temp)
                .and_then(|mut f| {
                    std::io::Write::write_all(&mut f, text.as_bytes())?;
                    f.sync_all()
                })
                .and_then(|()| std::fs::rename(&temp, &path))
                .map_err(|_| {
                    let _ = std::fs::remove_file(&temp);
                    Refusal::Storage
                })?;
        }
        Ok(out)
        // the lock is released when `lock` drops
    }
    /// Hold `micros` against the day, refusing when the cap would pass. Zero always passes.
    pub fn reserve(&mut self, micros: Micros, cap: Micros) -> Result<(), Refusal> {
        if micros == 0 {
            return Ok(());
        }
        self.locked(|_, spent| {
            if spent.saturating_add(micros) > cap {
                return Err(Refusal::DailyCap {
                    spent,
                    cap,
                    needs: micros,
                });
            }
            Ok((spent + micros, ()))
        })?;
        let day = self.now();
        *self.holds.entry(day.clone()).or_default() += micros;
        self.day = day;
        Ok(())
    }
    /// The day a hold of `held` was taken on: the oldest day with that much still outstanding,
    /// else the oldest day with anything outstanding, else today.
    fn take_hold(&mut self, held: Micros) -> String {
        let day = self
            .holds
            .iter()
            .find(|(_, m)| **m >= held && **m > 0)
            .or_else(|| self.holds.iter().find(|(_, m)| **m > 0))
            .map(|(d, _)| d.clone())
            .unwrap_or_else(|| self.now());
        if let Some(m) = self.holds.get_mut(&day) {
            *m = m.saturating_sub(held);
            if *m == 0 {
                self.holds.remove(&day);
            }
        }
        day
    }
    /// Replace a held bound with what was actually billed (or keep the bound). A failed write
    /// leaves the file at the held bound: it overcounts, never undercounts. A hold taken on an
    /// earlier day belongs to that day's record, so it does not touch today's total.
    pub fn settle(&mut self, held: Micros, actual: Micros) {
        let hold_day = self.take_hold(held);
        let _ = self.locked(|today, spent| {
            if hold_day != today {
                return Ok((spent, ()));
            }
            Ok((spent.saturating_sub(held).saturating_add(actual), ()))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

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
            cache_write_1h: None,
            overrides: Vec::new(),
            vision: false,
            image: 0.0,
        }
    }

    #[test]
    fn screenshots_are_priced_from_the_catalogue_per_image() {
        let mut with = info();
        assert_eq!(image_micros(&with, 3), 0, "no listed price adds nothing");
        with.image = 0.004;
        assert_eq!(image_micros(&with, 3), 12_000);
        assert_eq!(image_micros(&with, 0), 0);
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

    #[test]
    fn a_claude_window_check_uses_the_dense_count_and_other_families_the_estimate() {
        // The live failure: 1.9 MB, 55,708 lines; Claude counted 1.09M with the prompt.
        let (chars, lines) = (1_900_000, 55_708);
        let (strict, est) = (pack_tokens(chars, lines), pack_tokens_est(chars, lines));
        let claude = "~anthropic/claude-opus-latest";
        assert!(pack_window_tokens(claude, strict, est, chars) >= strict);
        assert!(pack_window_tokens(claude, strict, est, chars) > 1_000_000 - 45_000);
        assert!(pack_window_tokens("anthropic/claude-opus-5", strict, est, chars) >= strict);
        assert_eq!(
            pack_window_tokens("~openai/gpt-sol-latest", strict, est, chars),
            est
        );
        assert_eq!(
            pack_window_tokens("~google/gemini-neon-latest", strict, est, chars),
            est
        );
        let mut window = info();
        window.id = claude.into();
        window.context_length = 1_000_000;
        let refused = plan_call_for_pack(&window, 0, strict, est, chars, 64_000, "low");
        assert!(refused.unwrap_err().contains("cannot hold this prompt"));
        window.id = "~openai/gpt-sol-latest".into();
        assert!(plan_call_for_pack(&window, 0, strict, est, chars, 64_000, "low").is_ok());
    }

    // ---- the ledger across processes, days and disk faults ----

    fn file_micros(dir: &Path) -> Micros {
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("spend.json")).unwrap())
                .unwrap();
        v["micros"].as_u64().unwrap()
    }

    /// Spends 150 reserves of 10,000 micros against a 2,000,000 cap and writes how many passed.
    /// Runs only when a parent test launched it with the environment set.
    #[test]
    fn ledger_child() {
        let (Ok(dir), Ok(out)) = (
            std::env::var("SQUAD_LEDGER_CHILD_DIR"),
            std::env::var("SQUAD_LEDGER_CHILD_OUT"),
        ) else {
            return;
        };
        let mut ledger = Ledger::open(Path::new(&dir));
        let mut passed = 0;
        for _ in 0..150 {
            if ledger.reserve(10_000, 2_000_000).is_ok() {
                passed += 1;
            }
        }
        std::fs::write(out, passed.to_string()).unwrap();
    }

    #[test]
    fn two_processes_share_one_cap_and_the_file_ends_with_the_true_total() {
        let dir = tempfile::tempdir().unwrap();
        let exe = std::env::current_exe().unwrap();
        let children: Vec<_> = (0..3)
            .map(|i| {
                std::process::Command::new(&exe)
                    .args(["--exact", "money::tests::ledger_child", "--test-threads=1"])
                    .env("SQUAD_LEDGER_CHILD_DIR", dir.path())
                    .env("SQUAD_LEDGER_CHILD_OUT", dir.path().join(format!("out{i}")))
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
                    .unwrap()
            })
            .collect();
        for mut child in children {
            assert!(child.wait().unwrap().success());
        }
        let passed: u64 = (0..3)
            .map(|i| {
                std::fs::read_to_string(dir.path().join(format!("out{i}")))
                    .unwrap()
                    .parse::<u64>()
                    .unwrap()
            })
            .sum();
        // 450 attempts of 10,000 against 2,000,000: exactly 200 fit, however they interleave.
        assert_eq!(passed, 200);
        assert_eq!(file_micros(dir.path()), 2_000_000);
        assert_eq!(Ledger::open(dir.path()).spent(), 2_000_000);
    }

    #[test]
    fn concurrent_ledgers_in_one_process_never_pass_the_cap() {
        let dir = tempfile::tempdir().unwrap();
        let threads: Vec<_> = (0..8)
            .map(|_| {
                let path = dir.path().to_path_buf();
                std::thread::spawn(move || {
                    let mut ledger = Ledger::open(&path);
                    (0..50)
                        .filter(|_| ledger.reserve(7_000, 1_000_000).is_ok())
                        .count() as u64
                })
            })
            .collect();
        let passed: u64 = threads.into_iter().map(|t| t.join().unwrap()).sum();
        assert_eq!(passed, 142, "1,000,000 / 7,000 rounded down");
        assert_eq!(file_micros(dir.path()), 142 * 7_000);
    }

    #[test]
    fn a_settle_from_one_ledger_is_seen_by_another() {
        let dir = tempfile::tempdir().unwrap();
        let (mut a, mut b) = (Ledger::open(dir.path()), Ledger::open(dir.path()));
        a.reserve(600_000, 1_000_000).unwrap();
        assert!(b.reserve(500_000, 1_000_000).is_err());
        a.settle(600_000, 100_000);
        assert_eq!(b.spent(), 100_000);
        b.reserve(500_000, 1_000_000).unwrap();
        assert_eq!(file_micros(dir.path()), 600_000);
    }

    #[test]
    fn a_new_day_reads_as_zero_without_a_reserve_and_a_late_settle_keeps_its_own_day() {
        let dir = tempfile::tempdir().unwrap();
        let mut ledger = Ledger::open(dir.path());
        ledger.set_day("2030-01-01");
        ledger.reserve(400_000, 1_000_000).unwrap();
        assert_eq!(ledger.spent(), 400_000);
        // Past midnight: the server's spent() (what squad_roster shows) is today's, not yesterday's.
        ledger.set_day("2030-01-02");
        assert_eq!(ledger.spent(), 0);
        // A hold taken yesterday settles against yesterday: today's record is not touched.
        ledger.settle(400_000, 100_000);
        ledger.reserve(900_000, 1_000_000).unwrap();
        assert_eq!(ledger.spent(), 900_000);
        assert_eq!(file_micros(dir.path()), 900_000);
    }

    #[test]
    fn overlapping_holds_straddling_midnight_settle_against_their_own_days() {
        let dir = tempfile::tempdir().unwrap();
        let mut ledger = Ledger::open(dir.path());
        ledger.set_day("2030-01-01");
        ledger.reserve(400_000, 1_000_000).unwrap(); // hold A, day 1
        ledger.set_day("2030-01-02");
        ledger.reserve(500_000, 1_000_000).unwrap(); // hold B, day 2
        ledger.settle(400_000, 100_000); // A settles on day 1, day 2 untouched
        assert_eq!(ledger.spent(), 500_000);
        ledger.settle(500_000, 200_000); // B settles on day 2
        assert_eq!(ledger.spent(), 200_000);
        assert_eq!(file_micros(dir.path()), 200_000);
    }

    #[test]
    fn a_corrupt_file_refuses_paid_work_and_is_never_reset() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("spend.json"), "{\"day\": \"20").unwrap();
        let mut ledger = Ledger::open(dir.path());
        assert_eq!(ledger.reserve(1, 1_000_000), Err(Refusal::Storage));
        ledger.settle(1, 0);
        assert_eq!(
            std::fs::read_to_string(dir.path().join("spend.json")).unwrap(),
            "{\"day\": \"20",
            "the broken file is left for the user"
        );
        // A different-typed field is corrupt too, not zero.
        std::fs::write(
            dir.path().join("spend.json"),
            "{\"day\":\"x\",\"micros\":\"a\"}",
        )
        .unwrap();
        assert_eq!(ledger.reserve(1, 1_000_000), Err(Refusal::Storage));
    }

    #[cfg(unix)]
    #[test]
    fn an_unwritable_directory_refuses_paid_work() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        std::fs::create_dir(&data).unwrap();
        let mut ledger = Ledger::open(&data);
        ledger.reserve(10, 1_000).unwrap();
        std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o500)).unwrap();
        // Root can still write: only assert when the directory really refuses.
        let writable = std::fs::write(data.join("probe"), "x").is_ok();
        let result = ledger.reserve(10, 1_000);
        std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o700)).unwrap();
        if !writable {
            assert_eq!(result, Err(Refusal::Storage));
            assert_eq!(file_micros(&data), 10, "the file is unchanged");
        }
    }

    #[test]
    fn an_unsettled_hold_stays_counted_after_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        Ledger::open(dir.path())
            .reserve(300_000, 1_000_000)
            .unwrap();
        // The first process died holding 300,000: its successor still counts it.
        let mut next = Ledger::open(dir.path());
        assert_eq!(next.spent(), 300_000);
        assert!(next.reserve(800_000, 1_000_000).is_err());
    }

    // ---- the one-hour cache ----

    fn anthropic() -> ModelInfo {
        let mut m = info();
        m.id = "anthropic/claude-opus-5".into();
        m.cache_write = Some(0.000_001_25);
        m
    }

    #[test]
    fn an_anthropic_pack_is_priced_at_the_one_hour_write_in_the_worst_case() {
        let pack = 100_000;
        let plain = plan_call_packed(&info(), 0, pack, pack, 1024, "low").unwrap();
        let claude = plan_call_packed(&anthropic(), 0, pack, pack, 1024, "low").unwrap();
        // The pack is written at 2x the $1/M input price, not the listed 1.25x: $1.00 extra.
        let extra = claude.max_micros - plain.max_micros;
        assert!((99_998..=100_002).contains(&extra), "{extra}");
        // Even when the catalogue lists no cache write at all, 2x applies to Anthropic.
        let mut bare = anthropic();
        bare.cache_write = None;
        let bare = plan_call_packed(&bare, 0, pack, pack, 1024, "low").unwrap();
        assert_eq!(bare.max_micros, claude.max_micros);
        // The 5-minute 1.25x listing is lower than the 1-hour price.
        assert!(anthropic().pack_write_rate() > anthropic().cached_input_rate());
        assert_eq!(anthropic().cache_lifetime(), Duration::from_secs(3600));
    }

    #[test]
    fn other_models_keep_their_price_and_a_five_minute_lifetime() {
        let mut gemini = info();
        gemini.id = "google/gemini-3-pro".into();
        gemini.cache_write = Some(0.000_001_25);
        assert_eq!(gemini.pack_write_rate(), gemini.cached_input_rate());
        assert_eq!(gemini.cache_lifetime(), Duration::from_secs(300));
        let mut gpt = info();
        gpt.id = "openai/gpt-6".into();
        assert_eq!(gpt.pack_write_rate(), gpt.prompt);
        let a = plan_call_packed(&gemini, 0, 100_000, 100_000, 1024, "low").unwrap();
        let b = plan_call_packed(&gpt, 0, 100_000, 100_000, 1024, "low").unwrap();
        assert!(
            a.max_micros > b.max_micros,
            "the listed write premium still applies"
        );
    }

    // ---- long-prompt price tiers ----

    fn catalog_entry(id: &str, pricing: serde_json::Value) -> ModelInfo {
        let listing = serde_json::json!({"data": [{
            "id": id, "context_length": 1_000_000,
            "top_provider": {"max_completion_tokens": 128_000},
            "pricing": pricing,
        }]});
        crate::openrouter::parse_catalog(&listing)
            .0
            .remove(id)
            .unwrap()
    }
    fn haiku() -> ModelInfo {
        catalog_entry(
            "~anthropic/claude-haiku-latest",
            serde_json::json!({
            "prompt":"0.0000001","completion":"0.0000005","input_cache_read":"0.00000001",
            "input_cache_write":"0.000000125","input_cache_write_1h":"0.0000002",
            "overrides":[{"min_prompt_tokens":100000,"prompt":"0.0000005","completion":"0.0000025",
                "input_cache_read":"0.00000005","input_cache_write":"0.000000625",
                "input_cache_write_1h":"0.000001"}]}),
        )
    }
    fn gpt_sol() -> ModelInfo {
        catalog_entry(
            "~openai/gpt-sol-latest",
            serde_json::json!({
            "prompt":"0.000002","completion":"0.00001","input_cache_read":"0.0000001",
            "input_cache_write":"0.0000025",
            "overrides":[{"min_prompt_tokens":272000,"prompt":"0.000004","completion":"0.000015",
                "input_cache_read":"0.0000002","input_cache_write":"0.000005"}]}),
        )
    }
    fn grok() -> ModelInfo {
        catalog_entry(
            "~x-ai/grok-latest",
            serde_json::json!({
            "prompt":"0.000002","completion":"0.000006","input_cache_read":"0.0000005",
            "input_cache_write":"0",
            "overrides":[{"min_prompt_tokens":200000,"prompt":"0.000004","completion":"0.000012",
                "input_cache_read":"0.000001","input_cache_write":"0"}]}),
        )
    }

    #[test]
    fn catalogue_overrides_and_the_one_hour_write_parse() {
        let h = haiku();
        assert_eq!(h.cache_write_1h, Some(0.000_000_2));
        assert_eq!(h.overrides.len(), 1);
        assert_eq!(h.overrides[0].min_prompt_tokens, 100_000);
        assert_eq!(h.overrides[0].completion, Some(0.000_002_5));
        assert_eq!(h.overrides[0].request, None);
    }

    #[test]
    fn a_700k_haiku_pack_is_priced_at_the_100k_tier() {
        let plan = plan_call_packed(&haiku(), 0, 700_000, 700_000, 64_000, "low").unwrap();
        // input 700,064: $0.5/M prompt, 1h write $1/M on the pack, 64,000 out at $2.5/M.
        let usd = 700_064.0 * 5e-7 + 700_000.0 * 5e-7 + 64_000.0 * 2.5e-6;
        assert_eq!(plan.max_micros, usd_up(usd));
        assert_eq!(plan.max_micros, 860_032);
        assert_eq!(plan.max_price.0, 0.5);
        assert_eq!(plan.max_price.1, 2.5);
    }

    #[test]
    fn a_50k_prompt_uses_the_base_tier() {
        let plan = plan_call_packed(&haiku(), 0, 50_000, 50_000, 8_000, "low").unwrap();
        let usd = 50_064.0 * 1e-7 + 50_000.0 * 1e-7 + 8_000.0 * 5e-7;
        assert_eq!(plan.max_micros, usd_up(usd));
        assert_eq!(plan.max_price.0, 0.1);
    }

    #[test]
    fn gpt_300k_uses_the_272k_tier_for_prompt_and_completion() {
        let g = gpt_sol();
        let plan = plan_call_packed(&g, 0, 300_000, 300_000, 10_000, "low").unwrap();
        let usd = 300_064.0 * 4e-6 + 300_000.0 * (5e-6 - 4e-6) + 10_000.0 * 1.5e-5;
        assert_eq!(plan.max_micros, usd_up(usd));
        assert_eq!(g.rates_for(271_999).prompt, 2e-6);
        assert_eq!(g.rates_for(272_000).completion, 1.5e-5);
    }

    #[test]
    fn a_zero_cache_write_never_lowers_the_bound_below_plain_input() {
        let r = grok().rates_for(500_000);
        assert_eq!(r.cache_write, Some(0.0));
        assert_eq!(r.pack_write_rate(), 4e-6);
        let plan = plan_call_packed(&grok(), 0, 500_000, 500_000, 10_000, "low").unwrap();
        assert_eq!(
            plan.max_micros,
            usd_up(500_064.0 * 4e-6 + 10_000.0 * 1.2e-5)
        );
    }

    #[test]
    fn the_one_hour_write_rate_is_used_when_listed_else_twice_input() {
        assert_eq!(haiku().rates_for(0).pack_write_rate(), 2e-7);
        let mut no1h = haiku();
        no1h.cache_write_1h = None;
        no1h.overrides[0].cache_write_1h = None;
        assert_eq!(no1h.rates_for(0).pack_write_rate(), 2e-7);
        assert_eq!(no1h.rates_for(200_000).pack_write_rate(), 1e-6);
    }

    #[test]
    fn a_claude_pack_is_priced_at_the_tier_its_dense_count_reaches() {
        // Strict count is under 100k, chars / 1.7 is over it.
        let (chars, lines) = (185_000, 500);
        let strict = pack_tokens(chars, lines);
        assert!(strict < 100_000);
        let est = pack_tokens_est(chars, lines);
        let plan = plan_call_for_pack(&haiku(), 0, strict, est, chars, 8_000, "low").unwrap();
        assert_eq!(plan.max_price.0, 0.5);
        let dense = chars as u64 * 10 / 17;
        let usd = (input_tokens(0) + dense) as f64 * 5e-7 + dense as f64 * 5e-7 + 8_000.0 * 2.5e-6;
        assert_eq!(plan.max_micros, usd_up(usd));
    }

    #[test]
    fn a_tier_missing_a_cache_write_field_scales_the_base_instead_of_copying_it() {
        let h = catalog_entry(
            "~anthropic/claude-haiku-latest",
            serde_json::json!({
            "prompt":"0.0000001","completion":"0.0000005","input_cache_write":"0.000000125",
            "input_cache_write_1h":"0.0000002",
            "overrides":[{"min_prompt_tokens":100000,"prompt":"0.0000005",
                "input_cache_write":"0.000000625"}]}),
        );
        assert!((h.rates_for(200_000).pack_write_rate() - 1e-6).abs() < 1e-12);
        // A listed "0" one-hour write falls back to twice the tier prompt price.
        let z = catalog_entry(
            "~anthropic/claude-haiku-latest",
            serde_json::json!({
            "prompt":"0.0000001","completion":"0.0000005","input_cache_write_1h":"0",
            "overrides":[{"min_prompt_tokens":100000,"prompt":"0.0000005"}]}),
        );
        assert!((z.rates_for(0).pack_write_rate() - 2e-7).abs() < 1e-12);
        assert!((z.rates_for(200_000).pack_write_rate() - 1e-6).abs() < 1e-12);
    }

    #[test]
    fn overrides_accept_numeric_strings_and_floats_and_a_broken_tier_leaves_the_model_unpriced() {
        let ok = catalog_entry(
            "~v/a",
            serde_json::json!({"prompt":"0.000001","completion":"0.000002",
            "overrides":[{"min_prompt_tokens":"100000","prompt":0.000002,"internal_reasoning":"0.00001"},
                         {"min_prompt_tokens":200000.0,"prompt":"0.000003"}]}),
        );
        assert_eq!(ok.overrides.len(), 2);
        assert_eq!(ok.rates_for(150_000).prompt, 2e-6);
        assert_eq!(ok.rates_for(150_000).reasoning, Some(1e-5));
        assert_eq!(ok.rates_for(250_000).prompt, 3e-6);
        let listing = serde_json::json!({"data": [{
            "id": "~v/b", "context_length": 1_000_000,
            "pricing": {"prompt":"0.000001","completion":"0.000002",
                "overrides":[{"min_prompt_tokens":100000,"prompt":"cheap"}]}}]});
        assert!(crate::openrouter::parse_catalog(&listing).0.is_empty());
    }

    #[test]
    fn spent_rounds_half_up_and_a_bound_rounds_up() {
        let spent = Cost {
            micros: 1_201,
            unknown: false,
        };
        assert_eq!(spent.label(), "$0.0012");
        let bound = Cost {
            micros: 1_201,
            unknown: true,
        };
        assert_eq!(bound.label(), "up to $0.0013 (cost not reported)");
    }
}
