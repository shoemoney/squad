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
    pub reasoning: bool,
    pub max_price: (f64, f64, f64),
}
impl CallPlan {
    pub fn request(&self, system: Option<String>, user: String) -> ChatRequest {
        ChatRequest {
            model: self.model.clone(),
            system,
            user,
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

pub fn plan_call(info: &ModelInfo, input_chars: usize) -> Result<CallPlan, String> {
    let input = input_tokens(input_chars);
    let safety = 1024.max(info.context_length / 20);
    let available = info
        .context_length
        .checked_sub(input + safety)
        .filter(|n| *n >= 1024)
        .ok_or_else(|| {
            format!(
                "{} cannot hold this prompt (about {input} tokens in a {}-token window).",
                info.id, info.context_length
            )
        })?;
    let max_tokens = MAX_OUTPUT_TOKENS
        .min(info.max_completion.unwrap_or(MAX_OUTPUT_TOKENS))
        .min(available);
    if max_tokens < 1024 {
        return Err(format!(
            "{} allows too little output to write a PRD.",
            info.id
        ));
    }
    let usd = input as f64 * info.prompt + max_tokens as f64 * info.output_rate() + info.request;
    Ok(CallPlan {
        model: info.id.clone(),
        max_tokens,
        max_micros: usd_up(usd),
        free: info.is_free(),
        reasoning: info.supports_reasoning,
        max_price: (
            per_million(info.prompt),
            per_million(info.output_rate()),
            info.request,
        ),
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
}
impl Quote {
    pub fn total(&self) -> Micros {
        self.lines
            .iter()
            .chain(&self.contingent)
            .map(|l| l.micros)
            .sum()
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
