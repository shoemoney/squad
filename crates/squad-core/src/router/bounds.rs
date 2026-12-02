//! Structure-derived reservation bounds for contest plans.
//!
//! A plan step's input is bounded by what the step can actually receive: the
//! frozen prompt templates, the mode's response schema, the frozen user inputs and
//! the accepted artifacts of earlier steps, each capped by its own output ceiling.
//! Sizes are in the same unit as ordinary dispatch (`squad_agents::context`,
//! UTF-8 bytes plus framing), never the model's context window. Each step prices
//! one permitted attempt at its worst case (including a repair resend), and the
//! plan reserves every permitted attempt of every step, so a started attempt can
//! always draw its frozen share.
use crate::prompts::PromptPack;
use rusqlite::Connection;
use squad_protocol::*;
use squad_store::{Result, StoreError};
use std::collections::BTreeMap;

/// Accepted output bytes per output token when it is re-sent in a later prompt.
/// The ordinary estimator counts one token per byte, so this is the byte bound.
pub const OUTPUT_BYTES_PER_TOKEN: u64 = 4;
/// Labels, identifiers and JSON quoting around one embedded artifact.
pub const ARTIFACT_FRAME: u64 = 256;
/// Role/name framing the estimator adds to the system and user messages.
const MESSAGE_FRAME: u64 = 160;

/// One accepted artifact of `visible_tokens` ceiling, as embedded in a later prompt.
pub fn artifact(visible_tokens: u32) -> u64 {
    u64::from(visible_tokens) * OUTPUT_BYTES_PER_TOKEN + ARTIFACT_FRAME
}
/// Exact bytes of a frozen text value embedded as a JSON string.
pub fn json_text(text: &str) -> u64 {
    serde_json::to_string(text).map_or(text.len() as u64 * 6, |s| s.len() as u64)
}
/// Size of a mode response schema as rendered into `mode_schema_json`.
pub fn schema_bytes(schema: serde_json::Value) -> u64 {
    schema.to_string().len() as u64
}
/// Generous bytes per word (about 6 on average), separator and JSON quoting included.
pub const BYTES_PER_WORD: u64 = 8;
/// An accepted artifact whose validator enforces a word limit: the lesser of the
/// word-limit bytes and the output ceiling bytes.
pub fn limited(visible_tokens: u32, words: u32) -> u64 {
    (u64::from(words) * BYTES_PER_WORD).min(u64::from(visible_tokens) * OUTPUT_BYTES_PER_TOKEN)
        + ARTIFACT_FRAME
}
/// An artifact the engine re-projects into a different shape (ids, labels, lenses)
/// before embedding it: a quarter more than its raw bound.
pub fn project(artifact_bytes: u64) -> u64 {
    artifact_bytes * 5 / 4
}
/// A frozen user text after blinding substitutions: at most twice its JSON size.
pub fn blinded(text: &str) -> u64 {
    2 * json_text(text)
}
/// Bytes of several raw templates (steps that are not provider compositions).
pub fn raw_templates(pack: &PromptPack, ids: &[&str]) -> Result<u64> {
    ids.iter().try_fold(0_u64, |sum, id| {
        pack.template(id)
            .map(|t| sum + t.len() as u64)
            .map_err(|_| invalid("Unknown contest template"))
    })
}
/// System and user template bytes of one composition, repair text included.
pub fn template(pack: &PromptPack, composition: &str) -> Result<u64> {
    let (system, user) = pack
        .composition_source(composition, true)
        .or_else(|_| pack.composition_source(composition, false))
        .map_err(|_| invalid("Unknown contest composition"))?;
    Ok(system.len() as u64 + user.len() as u64)
}
/// Reasoning budget of a binding's own effort.
pub fn reasoning_budget(effort: ReasoningEffort) -> u32 {
    match effort {
        ReasoningEffort::Low => constants::REASONING_LOW_TOKENS,
        ReasoningEffort::Medium => constants::REASONING_MEDIUM_TOKENS,
        ReasoningEffort::High => constants::REASONING_HIGH_TOKENS,
    }
}

/// `calls` invocations of one planned step with the same bound.
#[derive(Debug, Clone)]
pub struct Step {
    /// Static repair suffix and capped diagnostics; None for reply reminders.
    pub repair_extra: Option<u64>,
    pub kind: WorkKind,
    /// Member nick or `judge`.
    pub target: String,
    /// Other members that may run this step; the dearest is priced.
    pub alternatives: Vec<String>,
    /// Frozen template bytes (see [`template`]).
    pub template: u64,
    /// `mode_schema_json` bytes (response schema plus any per-claim enums).
    pub schema: u64,
    /// Bounded `mode_data_json` bytes, including every embedded artifact.
    pub data: u64,
    pub visible: u32,
    pub calls: u32,
    pub attempts: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Priced {
    /// One normal pass over every call: first attempts only.
    pub estimated_usd: f64,
    /// Every permitted attempt, each at the worst case its step can send.
    pub reserved_micros: i64,
    /// Frozen per-attempt reservation by work kind (`WorkKind::as_str`).
    pub shares: BTreeMap<String, i64>,
    /// Frozen first-attempt input bound by work kind.
    pub input_bounds: BTreeMap<String, u64>,
    pub calls: u32,
}
impl Priced {
    pub fn reserved_usd(&self) -> f64 {
        self.reserved_micros as f64 / 1e6
    }
    /// Plan settings the store and the dispatch checks read.
    pub fn settings(&self) -> serde_json::Value {
        serde_json::json!({"attemptShares":self.shares,"stepInputBounds":self.input_bounds})
    }
}

/// History uses the same UTF-8 byte units as prompt bounds and dispatch.
pub fn history_bytes(db: &Connection, member: &MemberNick) -> Result<u64> {
    let bytes: i64 = db.query_row(
        "SELECT COALESCE(SUM(length(CAST(content AS BLOB))),0) FROM history WHERE context_id=?",
        [member.as_str()],
        |r| r.get(0),
    )?;
    Ok(bytes as u64)
}

/// Key of a work kind in plan settings: its serialized name.
pub fn kind_key(kind: &WorkKind) -> String {
    serde_json::to_value(kind)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}
fn invalid(message: &'static str) -> StoreError {
    StoreError::Domain(ErrorCode::CONFIG_INVALID, message)
}
/// Price a frozen step list against the resolved catalog. Fails closed with
/// `CONTEXT_TOO_LARGE` when a step cannot fit its model.
pub fn price(
    tx: &Connection,
    bindings: &BTreeMap<String, ExecutorBinding>,
    steps: &[Step],
) -> Result<Priced> {
    let mut out = Priced::default();
    let mut failures = Vec::new();
    let mut attempts_by_kind: BTreeMap<String, i64> = BTreeMap::new();
    for step in steps {
        if step.kind.is_executor()
            && (step.attempts != 2
                || step.template != 0
                || step.schema != 0
                || step.visible != constants::TUNE_EXEC_VISIBLE_TOKENS)
        {
            return Err(invalid("Executor bounds require two bare attempts and V1"));
        }
        // A step run by any of several members is priced at the dearest one.
        let mut first = 0.0_f64;
        let mut worst = 0.0_f64;
        let mut input = 0_u64;
        for target in std::iter::once(&step.target).chain(&step.alternatives) {
            let binding = bindings.get(target).ok_or(StoreError::Domain(
                ErrorCode::MODEL_UNAVAILABLE,
                "Missing contest model",
            ))?;
            let (length, pricing, supported, output_limit): (i64, String, String, Option<u32>) = tx.query_row(
                "SELECT context_length,pricing_json,supported_params_json,max_output FROM catalog WHERE slug=?",
                [binding.model.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?;
            let supported: Vec<String> = serde_json::from_str(&supported)?;
            let reasoning_model = supported.iter().any(|p| p == "reasoning");
            let pricing: serde_json::Value = serde_json::from_str(&pricing)?;
            let prices = squad_store::accounting::CatalogPrices::for_model(
                binding.model.as_str(),
                &pricing,
                &supported,
            ).map_err(|e| if e.domain_code() == Some(ErrorCode::COST_UNKNOWN) {
                StoreError::DomainOwned(ErrorCode::COST_UNKNOWN, format!("Cannot price {target} ({}) for {:?}: {}. A worst-case reservation requires both input and output prices. Choose a model with published prices, or cancel.", binding.model, step.kind, e))
            } else { e })?;
            // An executor call reserves the same reasoning allowance as its request
            // (visible tokens stay V1), and only when the model reasons.
            let reasoning = if !reasoning_model
                && matches!(step.kind, WorkKind::Reply | WorkKind::JudgeTournament)
            {
                0
            } else if step.kind.is_executor() {
                if reasoning_model {
                    reasoning_budget(constants::effective_effort(&step.kind, binding.effort))
                } else {
                    0
                }
            } else if step.kind == WorkKind::JudgeTournament {
                if reasoning_model {
                    reasoning_budget(constants::DEFAULT_FINAL_JUDGE_REASONING_EFFORT)
                } else {
                    0
                }
            } else if target == "judge" || step.kind == WorkKind::BlowItUpRule {
                reasoning_budget(binding.effort)
                    .max(reasoning_budget(constants::NEW_MODE_JUDGE_REASONING_EFFORT))
            } else {
                reasoning_budget(binding.effort)
            };
            let own_input = step.template + MESSAGE_FRAME + step.schema + step.data;
            let visible = if matches!(step.kind, WorkKind::Reply | WorkKind::JudgeTournament) {
                let limit = output_limit.unwrap_or(u32::MAX);
                let remaining = limit.checked_sub(reasoning).filter(|n| *n > 0)
                    .ok_or_else(||StoreError::DomainOwned(ErrorCode::MODEL_PARAMETER_UNSUPPORTED,format!("{target} ({}) allows {limit} completion tokens, but {:?} reserves {reasoning} reasoning tokens and needs visible output. Choose a model with a larger output limit, or cancel.",binding.model,step.kind)))?;
                step.visible.min(remaining)
            } else {
                step.visible
            };
            let output = u64::from(visible) + u64::from(reasoning);
            let repair_input =
                if let Some(extra) = step.repair_extra.filter(|_| !step.kind.is_executor()) {
                    own_input + artifact(step.visible) + extra
                } else {
                    own_input
                };
            let safety = 1024.max((length as u64).div_ceil(20));
            let required = repair_input + output + safety;
            if required > length as u64 {
                failures.push(serde_json::json!({
                    "member": target, "model": binding.model, "step": step.kind,
                    "contextTokens": length, "requiredUpperBound": required,
                    "overBy": required - length as u64,
                    "estimator": "utf8-bytes-plus-16",
                    "templateBytes": step.template, "messageFrameBytes": MESSAGE_FRAME,
                    "schemaBytes": step.schema, "dataBytes": step.data,
                    "repairBytes": repair_input - own_input,
                    "visibleOutputTokens": visible, "reasoningTokens": reasoning,
                    "safetyTokens": safety,
                }));
            }
            let cost = |tokens: u64| prices.cost(tokens, output);
            first = first.max(cost(own_input));
            worst = worst.max(cost(repair_input));
            input = input.max(own_input);
        }
        out.estimated_usd += f64::from(step.calls) * first;
        let share = squad_store::accounting::reservation_micros(worst)
            .map_err(|_| invalid("Invalid step reservation"))?;
        let kind = kind_key(&step.kind);
        let entry = out.shares.entry(kind.clone()).or_insert(0);
        *entry = (*entry).max(share);
        let bound = out.input_bounds.entry(kind.clone()).or_insert(0);
        *bound = (*bound).max(input);
        *attempts_by_kind.entry(kind).or_insert(0) +=
            i64::from(step.calls) * i64::from(step.attempts);
        out.calls += step.calls;
    }
    if !failures.is_empty() {
        // Report every affected model and step, rather than hiding the rest behind
        // whichever loop iteration happened to fail first.
        let mut text = String::from(
            "Contest requests exceed these model contexts (conservative UTF-8 byte bound, not a tokenizer count):",
        );
        let mut largest = BTreeMap::<String, &serde_json::Value>::new();
        for failure in &failures {
            let key = format!(
                "{} / {}",
                failure["member"].as_str().unwrap_or("?"),
                failure["step"].as_str().unwrap_or("?")
            );
            if largest.get(&key).is_none_or(|old| {
                old["requiredUpperBound"].as_u64() < failure["requiredUpperBound"].as_u64()
            }) {
                largest.insert(key, failure);
            }
        }
        for (key, f) in largest {
            text.push_str(&format!(
                "\n{key} ({}): context {}; needs up to {} including output and safety; over by {}.",
                f["model"].as_str().unwrap_or("?"),
                f["contextTokens"],
                f["requiredUpperBound"],
                f["overBy"]
            ));
        }
        let mut error = super::error(ErrorCode::CONTEXT_TOO_LARGE, text);
        error.recovery.as_mut().expect("context recovery").details =
            serde_json::json!({"contextFailures": failures});
        return Err(StoreError::Refusal(Box::new(error)));
    }
    for (kind, share) in &out.shares {
        out.reserved_micros = out
            .reserved_micros
            .checked_add(
                share
                    .checked_mul(attempts_by_kind[kind])
                    .ok_or_else(|| invalid("Reservation overflow"))?,
            )
            .ok_or_else(|| invalid("Reservation overflow"))?;
    }
    Ok(out)
}

/// Catalog-only ceiling for an engine step list, before admission has frozen
/// prompts/history and capabilities. Each attempt is bounded by the model's
/// entire context for both input and output. Deliberately conservative: the
/// authoritative reservation can only be smaller for an admissible plan.
/// Missing/uncappable prices fail closed; callers must request an admission quote.
pub fn catalog_ceiling(models: &[Model], steps: &[Step]) -> Result<f64> {
    let mut shares = BTreeMap::<String, i64>::new();
    let mut counts = BTreeMap::<String, i64>::new();
    for step in steps {
        let mut largest = 0;
        for target in std::iter::once(&step.target).chain(&step.alternatives) {
            let model = models
                .iter()
                .find(|m| m.nick.to_string() == *target)
                .ok_or_else(|| invalid("Missing preview model"))?;
            if model.context_length == 0 {
                return Err(invalid("Missing model context"));
            }
            let prices = squad_store::accounting::CatalogPrices::for_model(
                model.resolved_slug.as_str(),
                &model.pricing,
                &[],
            )?;
            let cost = prices.cost(model.context_length, model.context_length);
            largest = largest.max(
                squad_store::accounting::reservation_micros(cost)
                    .map_err(|_| invalid("Invalid preview reservation"))?,
            );
        }
        let kind = kind_key(&step.kind);
        shares
            .entry(kind.clone())
            .and_modify(|v| *v = (*v).max(largest))
            .or_insert(largest);
        *counts.entry(kind).or_default() += i64::from(step.calls) * i64::from(step.attempts);
    }
    let total = shares
        .iter()
        .try_fold(0_i64, |sum, (kind, share)| {
            sum.checked_add(share.checked_mul(counts[kind])?)
        })
        .ok_or_else(|| invalid("Preview overflow"))?;
    Ok(total as f64 / 1e6)
}

#[cfg(test)]
mod fee_tests {
    use super::*;
    #[test]
    fn history_bounds_count_utf8_bytes_and_only_the_owning_member() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE history(context_id TEXT,content TEXT);")
            .unwrap();
        db.execute("INSERT INTO history VALUES ('a',?)", ["😀界"])
            .unwrap();
        db.execute(
            "INSERT INTO history VALUES ('a','plain'),('b','foreign history')",
            [],
        )
        .unwrap();
        assert_eq!(
            history_bytes(&db, &"a".parse().unwrap()).unwrap(),
            ("😀界".len() + "plain".len()) as u64
        );
        assert_eq!(history_bytes(&db, &"missing".parse().unwrap()).unwrap(), 0);
    }
    #[test]
    fn planned_calls_and_repair_shares_include_fixed_fees() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE catalog (slug TEXT, context_length INTEGER, pricing_json TEXT, supported_params_json TEXT, max_output INTEGER);").unwrap();
        db.execute(
            "INSERT INTO catalog VALUES ('perplexity/sonar-pro-search',1000000,?,?,NULL)",
            rusqlite::params![
                r#"{"prompt":"0","completion":"0","request":"0.002","web_search":"0.018"}"#,
                r#"["web_search_options"]"#
            ],
        )
        .unwrap();
        let bindings = BTreeMap::from([(
            "perplexity".into(),
            ExecutorBinding {
                model: Text::new("perplexity/sonar-pro-search").unwrap(),
                effort: ReasoningEffort::Low,
            },
        )]);
        let steps = [Step {
            repair_extra: Some(2048),
            kind: WorkKind::RankCompare,
            target: "perplexity".into(),
            alternatives: vec![],
            template: 100,
            schema: 100,
            data: 100,
            visible: 100,
            calls: 3,
            attempts: 2,
        }];
        let priced = price(&db, &bindings, &steps).unwrap();
        assert!((priced.estimated_usd - 0.06).abs() < 1e-12);
        assert_eq!(priced.reserved_micros, 120000);
        db.execute(
            "UPDATE catalog SET pricing_json=?",
            [r#"{"prompt":"0","completion":"0"}"#],
        )
        .unwrap();
        let failure = price(&db, &bindings, &steps).unwrap_err();
        assert_eq!(failure.domain_code(), Some(ErrorCode::COST_UNKNOWN));
        assert!(failure.to_string().contains("perplexity/sonar-pro-search"));
    }
    #[test]
    fn fallback_member_is_priced_with_judge_reasoning_effort() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE catalog (slug TEXT, context_length INTEGER, pricing_json TEXT, supported_params_json TEXT, max_output INTEGER);").unwrap();
        db.execute("INSERT INTO catalog VALUES ('fixture/model',1000000,'{\"prompt\":\"0\",\"completion\":\"0.000001\"}','[\"reasoning\"]',65536)",[]).unwrap();
        let bindings = BTreeMap::from([(
            "member".into(),
            ExecutorBinding {
                model: "fixture/model".parse().unwrap(),
                effort: ReasoningEffort::Low,
            },
        )]);
        let step = Step {
            kind: WorkKind::BlowItUpRule,
            target: "member".into(),
            alternatives: vec![],
            template: 0,
            schema: 0,
            data: 0,
            visible: 4096,
            calls: 1,
            attempts: 1,
            repair_extra: None,
        };
        let priced = price(&db, &bindings, &[step]).unwrap();
        assert_eq!(
            priced.reserved_micros,
            i64::from(4096 + reasoning_budget(constants::NEW_MODE_JUDGE_REASONING_EFFORT))
        );
    }

    #[test]
    fn cumulative_tournament_bound_includes_three_rounds_at_forty_percent() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE catalog (slug TEXT, context_length INTEGER, pricing_json TEXT, supported_params_json TEXT, max_output INTEGER);").unwrap();
        db.execute("INSERT INTO catalog VALUES ('fixture/model',1000000,'{\"prompt\":\"0\",\"completion\":\"0\",\"request\":\"0.4\"}','[]',65536)",[]).unwrap();
        let bindings = BTreeMap::from([(
            "member".into(),
            ExecutorBinding {
                model: "fixture/model".parse().unwrap(),
                effort: ReasoningEffort::Low,
            },
        )]);
        let steps = (0..3)
            .map(|_| Step {
                kind: WorkKind::Reply,
                target: "member".into(),
                alternatives: vec![],
                template: 0,
                schema: 0,
                data: 0,
                visible: 4096,
                calls: 1,
                attempts: 1,
                repair_extra: None,
            })
            .collect::<Vec<_>>();
        let priced = price(&db, &bindings, &steps).unwrap();
        assert_eq!(priced.reserved_micros, 1_200_000);
        assert!(
            priced.reserved_usd() > 1.0,
            "MCP max_usd checks the cumulative worstCaseUsd, not the rolling hold"
        );
    }
}
