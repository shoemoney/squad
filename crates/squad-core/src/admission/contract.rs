//! Price-owned identity of one completely rendered provider invocation.
use super::{PriceClass, Quote, Refusal, upper_bound_from_usd};
use rusqlite::Connection;
use serde_json::{Value, json};
use squad_agents::openrouter::{ChatRequest, DeadlineClass, ExecutionPolicy};
use squad_store::accounting::CatalogPrices;

/// Mandatory identity and the request produced by the prompt renderer. There is
/// deliberately no caller-provided amount, price class, or input token count.
#[derive(Clone, Debug)]
pub struct DispatchSpec {
    pub job_id: String,
    /// Unique invocation within the job, including its attempt/repair number.
    pub scope: String,
    pub request: ChatRequest,
}

/// An immutable request witness and its quote. Rebuild under the dispatch
/// transaction before comparing accepted authority or reserving money.
#[derive(Clone, Debug)]
pub struct DispatchContract {
    spec: DispatchSpec,
    body: Value,
    quote: Quote,
}
impl DispatchContract {
    pub fn build(db: &Connection, mut spec: DispatchSpec) -> Result<Self, Refusal> {
        if spec.job_id.trim().is_empty()
            || spec.scope.trim().is_empty()
            || spec.request.messages.is_empty()
        {
            return Err(Refusal::InvalidQuote);
        }
        // This authority pays for precisely one invocation. Transport-owned
        // ordinary retries would otherwise reuse it without a new admission.
        if matches!(spec.request.policy, ExecutionPolicy::OrdinaryReply) {
            spec.request.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary);
        }
        let (context, pricing, supported, max_output): (i64, String, String, Option<i64>) = db
            .query_row(
                "SELECT context_length,pricing_json,supported_params_json,max_output FROM catalog WHERE slug=?",
                [&spec.request.model],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .map_err(|_| Refusal::InvalidQuote)?;
        let context = u64::try_from(context)
            .ok()
            .filter(|n| *n > 0)
            .ok_or(Refusal::InvalidQuote)?;
        let pricing: Value = serde_json::from_str(&pricing).map_err(|_| Refusal::InvalidQuote)?;
        let supported: Vec<String> =
            serde_json::from_str(&supported).map_err(|_| Refusal::InvalidQuote)?;
        let max_output = max_output
            .map(|n| {
                u32::try_from(n)
                    .ok()
                    .filter(|n| *n > 0)
                    .ok_or(Refusal::InvalidQuote)
            })
            .transpose()?;
        let supports = |name| supported.iter().any(|p| p == name);
        if spec.request.supports_reasoning != supports("reasoning")
            || spec.request.supports_structured_output
                != (supports("response_format") && supports("structured_outputs"))
            || u64::from(spec.request.published_output_limit) > context
            || max_output.is_some_and(|n| spec.request.published_output_limit > n)
        {
            return Err(Refusal::InvalidQuote);
        }
        let mut body = spec.request.body().map_err(|_| Refusal::InvalidQuote)?;
        let input = squad_agents::context::estimate_request(&spec.request);
        let output = body["max_tokens"]
            .as_u64()
            .filter(|n| *n > 0)
            .ok_or(Refusal::InvalidQuote)?;
        let safety = 1024.max(context.div_ceil(20));
        if input
            .checked_add(output)
            .and_then(|n| n.checked_add(safety))
            .is_none_or(|n| n > context)
        {
            return Err(Refusal::InvalidQuote);
        }
        let amount = current_cost(&spec.request.model, &pricing, &supported, input, output)?;
        let ceiling =
            squad_protocol::provider_price_ceiling(&pricing).ok_or(Refusal::InvalidQuote)?;
        body["provider"]["max_price"] = ceiling;
        let price_class = if amount == 0 {
            PriceClass::Free
        } else {
            PriceClass::Paid
        };
        let fingerprint = squad_store::commit::digest(&json!({
            "contractVersion": 1,
            "job": spec.job_id, "scope": spec.scope,
            "request": body, "inputUpperBound": input, "outputUpperBound": output,
            "executionPolicy": format!("{:?}", spec.request.policy),
            "catalog": {"pricing": pricing, "supported": supported,
                "contextLength": context, "maxOutput": max_output},
            "upperBoundMicros": amount, "priceClass": price_class,
        }))
        .map_err(|_| Refusal::InvalidQuote)?;
        let quote = Quote {
            fingerprint,
            upper_bound_micros: amount,
            price_class,
        };
        Ok(Self { spec, body, quote })
    }

    pub fn job_id(&self) -> &str {
        &self.spec.job_id
    }
    pub fn scope(&self) -> &str {
        &self.spec.scope
    }
    pub(super) fn model(&self) -> &str {
        &self.spec.request.model
    }
    pub fn quote(&self) -> &Quote {
        &self.quote
    }
    /// Sanitized request including the exact enforceable provider rate ceiling.
    pub fn request_body(&self) -> &Value {
        &self.body
    }
    pub(super) fn price_ceiling(&self) -> &Value {
        &self.body["provider"]["max_price"]
    }
    pub(super) fn into_request(self) -> ChatRequest {
        self.spec.request
    }
    pub fn rebuild(&self, db: &Connection) -> Result<Self, Refusal> {
        Self::build(db, self.spec.clone())
    }
}

/// The sole monetary calculation for this contract, shared by initial build
/// and dispatch rebuild. Missing prices never turn into a fabricated free call.
fn current_cost(
    model: &str,
    pricing: &Value,
    supported: &[String],
    input: u64,
    output: u64,
) -> Result<u64, Refusal> {
    // f64 parsing can silently turn a positive decimal into zero. Such a price
    // cannot establish a free invocation or an enforceable zero rate ceiling.
    fn reject_underflow(row: &Value) -> Result<(), Refusal> {
        for key in [
            "prompt",
            "completion",
            "internal_reasoning",
            "request",
            "web_search",
        ] {
            if let Some(Value::String(text)) = row.get(key) {
                let mantissa = text.split(['e', 'E']).next().unwrap_or("");
                if text.parse::<f64>().is_ok_and(|n| n == 0.0)
                    && mantissa.bytes().any(|b| matches!(b, b'1'..=b'9'))
                {
                    return Err(Refusal::InvalidQuote);
                }
            }
        }
        Ok(())
    }
    reject_underflow(pricing)?;
    if let Some(tiers) = pricing.get("overrides").and_then(Value::as_array) {
        for tier in tiers {
            reject_underflow(tier)?;
        }
    }
    let prices =
        CatalogPrices::for_model(model, pricing, supported).map_err(|_| Refusal::InvalidQuote)?;
    upper_bound_from_usd(prices.cost(input, output))
}

#[cfg(test)]
mod tests {
    use super::*;
    use squad_agents::openrouter::ChatMessage;
    use squad_protocol::ReasoningEffort;

    fn db(pricing: Value) -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE catalog(slug TEXT PRIMARY KEY,context_length INTEGER,pricing_json TEXT,supported_params_json TEXT,max_output INTEGER);").unwrap();
        db.execute(
            "INSERT INTO catalog VALUES('vendor/model',65536,?,'[]',4096)",
            [pricing.to_string()],
        )
        .unwrap();
        db
    }
    fn spec() -> DispatchSpec {
        DispatchSpec {
            job_id: "job:1".into(),
            scope: "call:1/attempt:1".into(),
            request: ChatRequest {
                model: "vendor/model".into(),
                messages: vec![ChatMessage {
                    role: "user".into(),
                    name: None,
                    content: "hello".into(),
                }],
                visible_ceiling: 16,
                published_output_limit: 4096,
                supports_reasoning: false,
                supports_structured_output: false,
                reasoning_effort: ReasoningEffort::Low,
                reasoning_explicit: false,
                response_format: None,
                policy: ExecutionPolicy::OrdinaryReply,
            },
        }
    }
    #[test]
    fn current_catalog_prices_actual_prompt_and_emitted_output() {
        let db = db(json!({"prompt":"0.000001","completion":"0.000002","request":"0.000003"}));
        let contract = DispatchContract::build(&db, spec()).unwrap();
        assert_eq!(contract.quote().upper_bound_micros(), 56);
        assert_eq!(contract.quote().price_class(), PriceClass::Paid);
        assert_eq!(contract.request_body()["max_tokens"], 16);
        assert_eq!(
            contract.request_body()["provider"]["max_price"],
            json!({"prompt":1.0,"completion":2.0,"request":0})
        );
    }
    #[test]
    fn same_cost_material_changes_and_repricing_change_identity() {
        let db = db(json!({"prompt":"0.000001","completion":"0.000002"}));
        let original = DispatchContract::build(&db, spec()).unwrap();
        assert_eq!(original.quote(), original.rebuild(&db).unwrap().quote());
        let mut changed = spec();
        changed.request.messages[0].content = "world".into();
        let changed = DispatchContract::build(&db, changed).unwrap();
        assert_eq!(
            original.quote().upper_bound_micros(),
            changed.quote().upper_bound_micros()
        );
        assert_ne!(original.quote(), changed.quote());
        let mut changed_scope = spec();
        changed_scope.scope = "call:1/attempt:2".into();
        assert_ne!(
            original.quote(),
            DispatchContract::build(&db, changed_scope).unwrap().quote()
        );
        db.execute(
            "UPDATE catalog SET pricing_json=?",
            [json!({"prompt":"0.000002","completion":"0.000002"}).to_string()],
        )
        .unwrap();
        assert_ne!(original.quote(), original.rebuild(&db).unwrap().quote());
    }
    #[test]
    fn invalid_or_absent_current_rates_never_become_free() {
        for pricing in [
            json!({}),
            json!({"prompt":null,"completion":"0"}),
            json!({"prompt":"-1","completion":"0"}),
            json!({"prompt":"NaN","completion":"0"}),
            json!({"prompt":"Infinity","completion":"0"}),
            json!({"prompt":"1e-400","completion":"0"}),
            json!({"prompt":"0","completion":"0","request":null}),
        ] {
            assert!(DispatchContract::build(&db(pricing), spec()).is_err());
        }
        let db = db(json!({"prompt":"0","completion":"0"}));
        let free = DispatchContract::build(&db, spec()).unwrap();
        assert_eq!(free.quote().price_class(), PriceClass::Free);
        assert_eq!(free.quote().upper_bound_micros(), 0);
        db.execute("DELETE FROM catalog", []).unwrap();
        assert!(free.rebuild(&db).is_err());
    }
    #[test]
    fn positive_prices_cannot_create_a_zero_paid_invocation() {
        let db = db(json!({"prompt":"1e-100","completion":"0"}));
        let contract = DispatchContract::build(&db, spec()).unwrap();
        assert_eq!(contract.quote().price_class(), PriceClass::Paid);
        assert_eq!(contract.quote().upper_bound_micros(), 1);
        let mut no_output = spec();
        no_output.request.visible_ceiling = 0;
        assert!(DispatchContract::build(&db, no_output).is_err());
        assert!(matches!(
            contract.into_request().policy,
            ExecutionPolicy::SingleAttempt(_)
        ));
    }

    #[test]
    fn current_rate_tiers_and_reasoning_are_in_the_complete_bound() {
        let pricing = json!({"prompt":"0.000001","completion":"0.000001",
            "internal_reasoning":"0.000004",
            "overrides":[{"min_prompt_tokens":20,"prompt":"0.000003","request":"0.000005"}]});
        let db = db(pricing.clone());
        let contract = DispatchContract::build(&db, spec()).unwrap();
        let expected = CatalogPrices::for_model("vendor/model", &pricing, &[]).unwrap();
        assert_eq!(
            contract.quote().upper_bound_micros(),
            upper_bound_from_usd(expected.cost(21, 16)).unwrap()
        );
        assert!(contract.quote().upper_bound_micros() >= 132);
    }
    #[test]
    fn request_identity_and_current_capabilities_are_required() {
        let db = db(json!({"prompt":"0","completion":"0"}));
        let mut missing = spec();
        missing.job_id.clear();
        assert!(DispatchContract::build(&db, missing).is_err());
        let mut missing = spec();
        missing.scope.clear();
        assert!(DispatchContract::build(&db, missing).is_err());
        let mut wrong = spec();
        wrong.request.supports_reasoning = true;
        assert!(DispatchContract::build(&db, wrong).is_err());
        let contract = DispatchContract::build(&db, spec()).unwrap();
        db.execute("UPDATE catalog SET max_output=8", []).unwrap();
        assert!(contract.rebuild(&db).is_err());
    }
}
