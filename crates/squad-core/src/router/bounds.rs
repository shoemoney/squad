//! Structure-derived reservation planning for contest plans.
//!
//! Input estimates combine frozen templates, schemas, user inputs and allowances
//! for later artifacts. Word/token ratios are planning estimates unless the
//! artifact validator independently enforces a serialized-byte cap. They do not
//! bound arbitrary future provider text. Monetary shares remain fixed: completed
//! request admission must refuse a call that exceeds its approved allowance.
use crate::prompts::PromptPack;
use rusqlite::Connection;
use squad_protocol::human_money::{self, Rounding};
use squad_protocol::*;
use squad_store::{Result, StoreError};
use std::collections::BTreeMap;

/// SQLite limits are signed and untrusted; reject truncation or negative values
/// before constructing an executor model from a saved catalog row.
pub(super) fn catalog_limit(value: i64) -> Result<u32> {
    u32::try_from(value)
        .ok()
        .filter(|v| *v > 0)
        .ok_or_else(|| invalid("Saved model token limit is outside the supported range"))
}

pub(super) fn saved_usize(
    data: &serde_json::Value,
    field: &str,
    default: Option<usize>,
) -> Result<usize> {
    validation::usize_field(data, field, default).map_err(|error| {
        StoreError::DomainOwned(
            ErrorCode::INVALID_REFERENCE,
            format!("Saved work input is invalid: {error}"),
        )
    })
}

/// Reconstruct a persisted reservation without signed casts or overflow.
pub(super) fn reservation_cost(share: i64, calls: u64, attempts: i64) -> Result<i64> {
    if share < 0 || attempts < 0 {
        return Err(invalid("Negative saved reservation share or attempt count"));
    }
    i64::try_from(calls)
        .ok()
        .and_then(|calls| share.checked_mul(calls))
        .and_then(|cost| cost.checked_mul(attempts))
        .ok_or_else(|| invalid("Saved reservation cost exceeds micro-dollar range"))
}

/// Planning bytes per visible token when an artifact is re-sent later.
/// This ratio does not impose a byte limit on unconstrained provider text.
pub const OUTPUT_BYTES_PER_TOKEN: u64 = 4;
/// Labels, identifiers and JSON quoting around one embedded artifact.
pub const ARTIFACT_FRAME: u64 = 256;
/// Role/name framing the estimator adds to the system and user messages.
const MESSAGE_FRAME: u64 = 160;

/// Planning allowance for an artifact embedded in a later prompt.
/// Validators must independently enforce any claimed serialized-byte limit.
// A widened u32 times four plus 256 is at most 2^34 + 252.
pub fn artifact(visible_tokens: u32) -> u64 {
    u64::from(visible_tokens) * OUTPUT_BYTES_PER_TOKEN + ARTIFACT_FRAME
}
/// Exact bytes of a frozen text value embedded as a JSON string.
pub fn json_text(text: &str) -> u64 {
    serde_json::to_string(text).map_or((text.len() as u64).saturating_mul(6), |s| s.len() as u64)
}
/// Size of a mode response schema as rendered into `mode_schema_json`.
pub fn schema_bytes(schema: serde_json::Value) -> u64 {
    schema.to_string().len() as u64
}
/// Word-size planning allowance, including separators and JSON quoting.
/// A legal word can exceed this average; it is not a byte upper bound.
pub const BYTES_PER_WORD: u64 = 8;
/// The lesser word/token planning allowance, plus artifact framing.
/// Word counts alone cannot guarantee this many serialized bytes.
// Both inputs are widened u32; the largest product plus frame fits u64.
pub fn limited(visible_tokens: u32, words: u32) -> u64 {
    (u64::from(words) * BYTES_PER_WORD).min(u64::from(visible_tokens) * OUTPUT_BYTES_PER_TOKEN)
        + ARTIFACT_FRAME
}
/// An artifact the engine re-projects into a different shape (ids, labels, lenses)
/// before embedding it: a quarter more than its raw bound.
pub fn project(artifact_bytes: u64) -> u64 {
    artifact_bytes.saturating_add(artifact_bytes / 4)
}
/// A frozen user text after blinding substitutions: at most twice its JSON size.
pub fn blinded(text: &str) -> u64 {
    json_text(text).saturating_mul(2)
}
/// Bytes of several raw templates (steps that are not provider compositions).
pub fn raw_templates(pack: &PromptPack, ids: &[&str]) -> Result<u64> {
    ids.iter().try_fold(0_u64, |sum, id| {
        pack.template(id)
            .map(|t| sum.saturating_add(t.len() as u64))
            .map_err(|_| invalid("Unknown contest template"))
    })
}
/// System and user template bytes of one composition, repair text included.
pub fn template(pack: &PromptPack, composition: &str) -> Result<u64> {
    let (system, user) = pack
        .composition_source(composition, true)
        .or_else(|_| pack.composition_source(composition, false))
        .map_err(|_| invalid("Unknown contest composition"))?;
    Ok((system.len() as u64).saturating_add(user.len() as u64))
}
/// A Patch faithfully rewrites a plan the attack, challenge and rule stages already
/// analysed, so it thinks at Low effort. Quote, reservation and wire all read the
/// bindings this returns (the saved Patch work carries the same Low binding).
pub fn patch_bindings(
    bindings: &BTreeMap<String, ExecutorBinding>,
) -> BTreeMap<String, ExecutorBinding> {
    bindings
        .iter()
        .map(|(nick, binding)| {
            (
                nick.clone(),
                ExecutorBinding {
                    effort: ReasoningEffort::Low,
                    ..binding.clone()
                },
            )
        })
        .collect()
}

/// Reasoning budget of a binding's own effort.
pub fn reasoning_budget(effort: ReasoningEffort) -> u32 {
    match effort {
        ReasoningEffort::Low => constants::REASONING_LOW_TOKENS,
        ReasoningEffort::Medium => constants::REASONING_MEDIUM_TOKENS,
        ReasoningEffort::High => constants::REASONING_HIGH_TOKENS,
    }
}

/// The visible allowance a model can really fund: `visible` lowered to the model's
/// published output limit minus the reasoning it reserves. The same clamp `price`
/// and the wire request apply, read here so a caller can refuse a call whose
/// clamped allowance is too small to be worth buying.
pub fn clamped_visible(
    db: &Connection,
    binding: &ExecutorBinding,
    kind: &WorkKind,
    visible: u32,
) -> Result<u32> {
    let (supported, output_limit): (String, Option<u32>) = db.query_row(
        "SELECT supported_params_json,max_output FROM catalog WHERE slug=?",
        [binding.model.as_str()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let supported: Vec<String> = serde_json::from_str(&supported)?;
    let reasoning = if supported.iter().any(|p| p == "reasoning") {
        reasoning_budget(constants::funded_effort(kind, binding.effort, output_limit))
    } else {
        0
    };
    Ok(output_limit.map_or(visible, |limit| {
        visible.min(limit.saturating_sub(reasoning))
    }))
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
    /// Pricing separately adds schema_wire_bound for a possible provider copy,
    /// conservatively even when that model omits response_format.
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
    /// Price class selected in the preview, retained through confirmation.
    pub price_classes: BTreeMap<String, String>,
    /// Plain-words disclosures of members run at a lower reasoning effort
    /// because their published output limit cannot fund the requested one.
    pub reasoning_notes: std::collections::BTreeSet<String>,
    pub calls: u32,
    pub uncapped_reserved_micros: Option<i64>,
    pub remaining_budget_cap_micros: Option<i64>,
    pub first_pass_upper_usd: Option<f64>,
}
impl Priced {
    pub fn reserved_usd(&self) -> f64 {
        self.reserved_micros as f64 / 1e6
    }
    /// The confirmation threshold applies to the full priced plan, including
    /// every bounded retry, while the likely estimate is only informational.
    pub fn requires_confirmation(&self, threshold_usd: f64) -> bool {
        let ceiling = self
            .uncapped_reserved_micros
            .unwrap_or(self.reserved_micros);
        ceiling as f64 / 1e6 > threshold_usd
    }

    /// Plan settings the store and the dispatch checks read.
    pub fn settings(&self) -> serde_json::Value {
        let mut settings = serde_json::json!({"attemptShares":self.shares,"stepInputBounds":self.input_bounds,"selectedPriceClasses":self.price_classes});
        if !self.reasoning_notes.is_empty() {
            settings["reasoningNotes"] = serde_json::json!(self.reasoning_notes);
        }
        if let Some(worst) = self.uncapped_reserved_micros {
            settings["worstCaseUsd"] = (worst as f64 / 1e6).into();
        }
        if let Some(cap) = self.remaining_budget_cap_micros {
            settings["remainingBudgetCapMicros"] = cap.into();
        }
        if let Some(first) = self.first_pass_upper_usd {
            settings["firstPassUpperBoundUsd"] = first.into();
            settings["estimateMethod"]="Likely forecast: UTF-8 bytes/4 input and one-quarter output/reasoning allowance, blended with up to 32 same-model/kind completed first attempts using three cold priors; hard dispatch bounds remain independent".into();
        }
        settings
    }
}

/// History uses the same UTF-8 byte units as prompt bounds and dispatch.
pub fn history_bytes(db: &Connection, member: &MemberNick) -> Result<u64> {
    let bytes: i64 = db.query_row(
        "SELECT COALESCE(SUM(length(CAST(content AS BLOB))),0) FROM history WHERE context_id=?",
        [member.as_str()],
        |r| r.get(0),
    )?;
    u64::try_from(bytes).map_err(|_| invalid("Negative saved history byte count"))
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
/// Fixed request capacity reserved before embedding step data. Admission and
/// context-sized PRD stages must subtract the same prompt, schema, repair,
/// completion and safety envelope from the model's context.
#[derive(Debug, Clone, Copy)]
pub struct RequestEnvelope {
    /// Compatibility baseline for detecting schema-caused growth only. Dispatch
    /// always uses `input` and `required`, including the wire schema reserve.
    pub input_without_wire_schema: u64,
    pub input: u64,
    pub repair: u64,
    pub output: u64,
    pub safety: u64,
}
impl RequestEnvelope {
    pub fn input_with_data(self, data: u64) -> u64 {
        self.input.saturating_add(data)
    }
    pub fn required(self, data: u64) -> u64 {
        self.input_with_data(data)
            .saturating_add(self.repair)
            .saturating_add(self.output)
            .saturating_add(self.safety)
    }
    /// Identify requests that fit before separate wire schemas were reserved.
    /// This does not authorize dispatch or change the full request budget.
    pub fn required_without_wire_schema(self, data: u64) -> u64 {
        self.input_without_wire_schema
            .saturating_add(data)
            .saturating_add(self.repair)
            .saturating_add(self.output)
            .saturating_add(self.safety)
    }
    pub fn data_budget(self, context_length: u64) -> u64 {
        context_length.saturating_sub(self.required(0))
    }
}
pub fn request_envelope(
    step: &Step,
    visible: u32,
    reasoning: u32,
    context_length: u64,
) -> RequestEnvelope {
    let input_without_wire_schema = step
        .template
        .saturating_add(MESSAGE_FRAME)
        .saturating_add(step.schema);
    RequestEnvelope {
        input_without_wire_schema,
        input: input_without_wire_schema
            .saturating_add(squad_agents::context::schema_wire_bound(step.schema)),
        repair: step
            .repair_extra
            .filter(|_| !step.kind.is_executor())
            .map_or(0, |extra| artifact(visible).saturating_add(extra)),
        output: u64::from(visible).saturating_add(u64::from(reasoning)),
        safety: 1024.max(context_length.div_ceil(20)),
    }
}

/// Price a frozen step list against the resolved catalog. Fails closed with
/// `CONTEXT_TOO_LARGE` when a step cannot fit its model.
pub fn price(
    tx: &Connection,
    bindings: &BTreeMap<String, ExecutorBinding>,
    steps: &[Step],
) -> Result<Priced> {
    price_internal(tx, bindings, steps, true)
}
/// Monetary projection of hypothetical future source ceilings. This never
/// authorizes dispatch; actual source/context admission always calls price().
pub(crate) fn price_projection(
    tx: &Connection,
    bindings: &BTreeMap<String, ExecutorBinding>,
    steps: &[Step],
) -> Result<Priced> {
    price_internal(tx, bindings, steps, false)
}
fn price_internal(
    tx: &Connection,
    bindings: &BTreeMap<String, ExecutorBinding>,
    steps: &[Step],
    enforce_context: bool,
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
            out.price_classes.insert(
                binding.model.to_string(),
                if squad_protocol::pricing_is_free(&pricing) {
                    "free"
                } else {
                    "paid"
                }
                .into(),
            );
            // An executor call reserves the same reasoning allowance as its request
            // (visible tokens stay V1), and only when the model reasons.
            if reasoning_model && let Some(limit) = output_limit {
                let wanted = constants::effective_effort(&step.kind, binding.effort);
                let used = constants::fundable_effort(wanted, limit);
                if used != wanted {
                    out.reasoning_notes.insert(format!(
                        "@{target} ({}) thinks at {} effort instead of {}: its output limit is {limit} tokens, too small to fund more. It still takes part.",
                        binding.model,
                        format!("{used:?}").to_lowercase(),
                        format!("{wanted:?}").to_lowercase(),
                    ));
                }
            }
            let reasoning = if reasoning_model {
                reasoning_budget(constants::funded_effort(
                    &step.kind,
                    binding.effort,
                    output_limit,
                ))
            } else {
                0
            };
            let context_length = u64::try_from(length)
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(|| invalid("Invalid saved model context length"))?;
            let visible = if output_limit.is_some() {
                let limit = output_limit.unwrap_or(u32::MAX);
                let remaining = limit.checked_sub(reasoning).filter(|n| *n > 0)
                    .ok_or_else(||StoreError::DomainOwned(ErrorCode::MODEL_PARAMETER_UNSUPPORTED,format!("{target} ({}) allows {limit} completion tokens, but {:?} reserves {reasoning} reasoning tokens and needs visible output. Choose a model with a larger output limit, or cancel.",binding.model,step.kind)))?;
                step.visible.min(remaining)
            } else {
                step.visible
            };
            let envelope = request_envelope(step, visible, reasoning, context_length);
            let own_input = envelope.input_with_data(step.data);
            let output = envelope.output;
            let repair_input = own_input.saturating_add(envelope.repair);
            let safety = envelope.safety;
            let required = envelope.required(step.data);
            if required > context_length {
                failures.push(serde_json::json!({
                    "member": target, "model": binding.model, "step": step.kind,
                    "contextTokens": length, "requiredUpperBound": required,
                    "overBy": required.saturating_sub(context_length),
                    "estimator": squad_agents::context::ESTIMATOR,
                    "templateBytes": step.template, "messageFrameBytes": MESSAGE_FRAME,
                    "schemaBytes": step.schema,
                    "wireSchemaBytes": squad_agents::context::schema_wire_bound(step.schema),
                    "dataBytes": step.data,
                    "repairBytes": repair_input.saturating_sub(own_input),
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
        // Each voter or judge keeps its own share: a Tournament ballot is cast by one
        // fixed seat, so a cheap seat must not be reserved at the dearest seat's price.
        // A PRD member step is run by every seated member, so each member keeps
        // the share of its own model rather than the dearest member's.
        let prd_member_step = squad_protocol::bass_ackwards_prd::composition(&step.kind).is_some()
            && !squad_protocol::bass_ackwards_prd::judge(&step.kind);
        let kind = if prd_member_step
            || matches!(
                step.kind,
                WorkKind::BlowItUpAttack
                    | WorkKind::BlowItUpChallenge
                    | WorkKind::NegativeNancyAttack
                    | WorkKind::JudgeTournament
            ) {
            format!("{}:{}", kind_key(&step.kind), step.target)
        } else {
            kind_key(&step.kind)
        };
        let entry = out.shares.entry(kind.clone()).or_insert(0);
        *entry = (*entry).max(share);
        let bound = out.input_bounds.entry(kind_key(&step.kind)).or_insert(0);
        *bound = (*bound).max(input);
        let attempts = attempts_by_kind.entry(kind).or_insert(0);
        *attempts = attempts
            .checked_add(reservation_cost(
                1,
                u64::from(step.calls),
                i64::from(step.attempts),
            )?)
            .ok_or_else(|| invalid("Reservation attempt count overflow"))?;
        out.calls = out
            .calls
            .checked_add(step.calls)
            .ok_or_else(|| invalid("Reservation call count overflow"))?;
    }
    if enforce_context && !failures.is_empty() {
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
        let count = counts.entry(kind).or_default();
        *count = count
            .checked_add(reservation_cost(
                1,
                u64::from(step.calls),
                i64::from(step.attempts),
            )?)
            .ok_or_else(|| invalid("Preview attempt count overflow"))?;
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
    fn larger_schema_reserves_the_same_envelope_and_reduces_stage_data_capacity() {
        let mut step = Step {
            kind: WorkKind::BassAckwardsPrdFinalize,
            target: "judge".into(),
            alternatives: vec![],
            template: 1000,
            schema: 1000,
            data: 0,
            visible: 2048,
            calls: 1,
            attempts: 3,
            repair_extra: Some(2048),
        };
        let context = 65_536;
        let before = request_envelope(&step, step.visible, 0, context);
        step.schema += 3000;
        let after = request_envelope(&step, step.visible, 0, context);
        assert_eq!(
            after.input - before.input,
            12_000,
            "the prompt copy plus three-byte wire allowance reserve four times schema growth"
        );
        assert_eq!(
            before.data_budget(context) - after.data_budget(context),
            12_000
        );
        assert_eq!(after.required(after.data_budget(context)), context);
        assert!(after.required(before.data_budget(context)) > context);
        let schema_only_data = after.data_budget(context) + 1;
        assert!(after.required(schema_only_data) > context);
        assert!(
            after.required_without_wire_schema(schema_only_data) <= context,
            "a schema-only crossing remains eligible for stage resizing"
        );
        let originally_oversized_data = context;
        assert!(
            after.required_without_wire_schema(originally_oversized_data) > context,
            "genuinely oversized material must retain the existing recovery choices"
        );
        let saturated = request_envelope(
            &Step {
                template: u64::MAX,
                ..step.clone()
            },
            step.visible,
            0,
            context,
        );
        assert_eq!(
            saturated.required_without_wire_schema(0),
            u64::MAX,
            "the baseline must not subtract wire bytes from a saturated total"
        );
        assert_eq!(after.data_budget(1), 0);
        assert!(
            after.required(0) > 1,
            "zero data capacity must not make oversized fixed overhead fit"
        );
    }

    #[test]
    fn preview_funds_prompt_schema_and_separate_wire_copy() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE catalog (slug TEXT, context_length INTEGER, pricing_json TEXT, supported_params_json TEXT, max_output INTEGER); INSERT INTO catalog VALUES ('fixture/model',1000000,'{\"prompt\":\"0.000001\",\"completion\":\"0\"}','[]',65536);").unwrap();
        let bindings = BTreeMap::from([(
            "member".into(),
            ExecutorBinding {
                model: "fixture/model".parse().unwrap(),
                effort: ReasoningEffort::Low,
            },
        )]);
        let step = Step {
            kind: WorkKind::Reply,
            target: "member".into(),
            alternatives: vec![],
            template: 100,
            schema: 830,
            data: 100,
            visible: 100,
            calls: 1,
            attempts: 1,
            repair_extra: None,
        };
        let expected =
            100 + MESSAGE_FRAME + 830 + squad_agents::context::schema_wire_bound(830) + 100;
        let priced = price(&db, &bindings, &[step]).unwrap();
        assert_eq!(priced.input_bounds["reply"], expected);
        assert_eq!(priced.reserved_micros, expected as i64);
    }

    #[test]
    fn saved_reservation_cost_checks_signed_and_overflow_boundaries() {
        assert_eq!(reservation_cost(0, 1, 3).unwrap(), 0);
        assert_eq!(reservation_cost(1, 1, 1).unwrap(), 1);
        assert_eq!(reservation_cost(i64::MAX, 1, 1).unwrap(), i64::MAX);
        assert!(reservation_cost(i64::MAX, 1, 2).is_err());
        assert!(reservation_cost(1, u64::MAX, 1).is_err());
        assert!(reservation_cost(-1, 1, 1).is_err());
        assert!(reservation_cost(1, 1, -1).is_err());
        assert_eq!(project(u64::MAX), u64::MAX);
    }

    #[test]
    fn hostile_saved_pricing_counts_sizes_and_contexts_return_errors() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE catalog (slug TEXT, context_length INTEGER, pricing_json TEXT, supported_params_json TEXT, max_output INTEGER); INSERT INTO catalog VALUES ('fixture/model',1000000,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',65536);").unwrap();
        let bindings = BTreeMap::from([(
            "member".into(),
            ExecutorBinding {
                model: "fixture/model".parse().unwrap(),
                effort: ReasoningEffort::Low,
            },
        )]);
        let base = Step {
            kind: WorkKind::Reply,
            target: "member".into(),
            alternatives: vec![],
            template: 0,
            schema: 0,
            data: 0,
            visible: 100,
            calls: 1,
            attempts: 1,
            repair_extra: None,
        };
        let mut huge = base.clone();
        huge.calls = u32::MAX;
        huge.attempts = u32::MAX;
        assert!(
            price(&db, &bindings, &[huge])
                .unwrap_err()
                .to_string()
                .contains("reservation cost")
        );
        let mut large = base.clone();
        large.calls = u32::MAX;
        assert!(
            price(&db, &bindings, &[large, base.clone()])
                .unwrap_err()
                .to_string()
                .contains("call count")
        );
        for data in [u64::MAX, u64::MAX - 1] {
            let mut huge = base.clone();
            huge.data = data;
            assert_eq!(
                price(&db, &bindings, &[huge]).unwrap_err().domain_code(),
                Some(ErrorCode::CONTEXT_TOO_LARGE)
            );
        }
        for context in [0, -1, i64::MIN] {
            db.execute("UPDATE catalog SET context_length=?", [context])
                .unwrap();
            assert!(
                price(&db, &bindings, std::slice::from_ref(&base))
                    .unwrap_err()
                    .to_string()
                    .contains("context length")
            );
        }
    }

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
        assert_eq!(
            priced.settings()["selectedPriceClasses"]["perplexity/sonar-pro-search"],
            "paid"
        );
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

#[cfg(test)]
mod catalog_limit_tests {
    #[test]
    fn saved_limits_do_not_wrap_signed_or_oversized_values() {
        for bad in [i64::MIN, -1, 0, i64::from(u32::MAX) + 1, i64::MAX] {
            assert!(
                super::catalog_limit(bad)
                    .unwrap_err()
                    .to_string()
                    .contains("model token limit")
            );
        }
        for good in [1, i64::from(u32::MAX)] {
            assert_eq!(
                super::catalog_limit(good).unwrap(),
                u32::try_from(good).unwrap()
            );
        }
    }
}

/// Keep a likely-affordable request inside the balance currently available.
/// Reservation shares still describe uncapped hard per-call bounds; capped
/// dispatch reprices actual frozen inputs before any provider start.
pub fn price_admission(
    db: &Connection,
    bindings: &BTreeMap<String, ExecutorBinding>,
    steps: &[Step],
    max: i64,
) -> Result<Priced> {
    let mut priced = price(db, bindings, steps)?;
    let first = priced.estimated_usd;
    let likely = super::expected_cost::expected(db, bindings, steps)?.min(first);
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let max = squad_store::accounting::effective_daily_max(db, &day, max)?;
    let spent = squad_store::accounting::daily(db, &day)?;
    let remaining = max
        .saturating_sub(spent.spent_micros)
        .saturating_sub(spent.reserved_micros)
        .max(0);
    priced.uncapped_reserved_micros = Some(priced.reserved_micros);
    priced.first_pass_upper_usd = Some(first);
    priced.estimated_usd = likely;
    let likely_micros = squad_store::accounting::reservation_micros(likely)
        .map_err(|_| invalid("Invalid likely cost"))?;
    if priced.reserved_micros > remaining && likely_micros <= remaining && remaining > 0 {
        priced.remaining_budget_cap_micros = Some(remaining);
        priced.reserved_micros = remaining;
    }
    Ok(priced)
}
impl Priced {
    pub fn cap_warning(&self) -> Option<Text> {
        self.remaining_budget_cap_micros.map(|cap|Text::diagnostic(format!("Likely {}; uncapped maximum {}.\nToday's remaining budget sets a hard remaining-budget cap of {}.\nCalls stop at the cap; saved result may be partial; limit is unchanged.",human_money::usd(self.estimated_usd,Rounding::Nearest),human_money::micros(self.uncapped_reserved_micros.unwrap_or(self.reserved_micros),Rounding::Up),human_money::micros(cap,Rounding::Down))))
    }
}
