//! Price-owned identity of one completely rendered provider invocation.
use super::identity::ReplacementProof;
use super::{PriceClass, PriceClassChoice, Quote, Refusal, upper_bound_from_usd};
use rusqlite::Connection;
use serde_json::{Value, json};
use squad_agents::openrouter::{
    ChatRequest, DeadlineClass, ExecutionPolicy, PreparedChatRequest, ProbeRequest,
};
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
/// Exact ping, contest or alias invocation with mandatory job/attempt identity.
#[derive(Clone, Debug)]
pub struct NonstreamSpec {
    pub job_id: String,
    pub scope: String,
    pub request: ProbeRequest,
}
#[derive(Clone, Debug)]
enum RequestWitness {
    Streaming(ChatRequest),
    Repaired(Box<PreparedChatRequest>),
    Nonstream(ProbeRequest),
}
struct CurrentCatalog {
    context: u64,
    pricing: Value,
    supported: Vec<String>,
    max_output: Option<u32>,
}
impl CurrentCatalog {
    fn read(db: &Connection, model: &str) -> Result<Self, Refusal> {
        let (context,pricing,supported,max_output):(i64,String,String,Option<i64>)=db.query_row(
            "SELECT context_length,pricing_json,supported_params_json,max_output FROM catalog WHERE slug=?",[model],
            |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(|_|Refusal::InvalidQuote)?;
        Ok(Self {
            context: u64::try_from(context)
                .ok()
                .filter(|n| *n > 0)
                .ok_or(Refusal::InvalidQuote)?,
            pricing: serde_json::from_str(&pricing).map_err(|_| Refusal::InvalidQuote)?,
            supported: serde_json::from_str(&supported).map_err(|_| Refusal::InvalidQuote)?,
            max_output: max_output
                .map(|n| {
                    u32::try_from(n)
                        .ok()
                        .filter(|n| *n > 0)
                        .ok_or(Refusal::InvalidQuote)
                })
                .transpose()?,
        })
    }
    fn supports(&self, name: &str) -> bool {
        self.supported.iter().any(|p| p == name)
    }
}

/// An immutable request witness and its quote. Rebuild under the dispatch
/// transaction before comparing accepted authority or reserving money.
#[derive(Clone, Debug)]
pub struct DispatchContract {
    job_id: String,
    scope: String,
    witness: RequestWitness,
    body: Value,
    quote: Quote,
    catalog_priced_free: bool,
    input_tokens: u64,
    inheritance: Option<Box<ReplacementProof>>,
}
impl DispatchContract {
    pub fn build(db: &Connection, mut spec: DispatchSpec) -> Result<Self, Refusal> {
        if spec.request.messages.is_empty() {
            return Err(Refusal::InvalidQuote);
        }
        // One financial start cannot authorize transport-owned ordinary retries.
        if matches!(spec.request.policy, ExecutionPolicy::OrdinaryReply) {
            spec.request.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary);
        }
        let catalog = CurrentCatalog::read(db, &spec.request.model)?;
        if spec.request.supports_reasoning != catalog.supports("reasoning")
            || spec.request.supports_structured_output
                != (catalog.supports("response_format") && catalog.supports("structured_outputs"))
            || u64::from(spec.request.published_output_limit) > catalog.context
            || catalog
                .max_output
                .is_some_and(|n| spec.request.published_output_limit > n)
        {
            return Err(Refusal::InvalidQuote);
        }
        let body = spec.request.body().map_err(|_| Refusal::InvalidQuote)?;
        let input = squad_agents::context::estimate_request(&spec.request);
        let policy = format!("{:?}", spec.request.policy);
        Self::finish(
            spec.job_id,
            spec.scope,
            RequestWitness::Streaming(spec.request),
            body,
            input,
            catalog,
            &policy,
        )
    }
    /// Price the actual non-streaming wire request. Its max_tokens is the
    /// complete output bound, with no streaming reasoning reservation or clamp.
    pub fn build_nonstream(db: &Connection, spec: NonstreamSpec) -> Result<Self, Refusal> {
        let catalog = CurrentCatalog::read(db, spec.request.model())?;
        let body = spec.request.body().map_err(|_| Refusal::InvalidQuote)?;
        if body.get("reasoning").is_some() && !catalog.supports("reasoning") {
            return Err(Refusal::InvalidQuote);
        }
        // Count the serialized prompt as emitted, including role/JSON framing,
        // plus the same per-message overhead used by streaming context bounds.
        let input = body
            .get("messages")
            .filter(|v| v.is_array())
            .ok_or(Refusal::InvalidQuote)?
            .to_string()
            .len() as u64
            + 16;
        Self::finish(
            spec.job_id,
            spec.scope,
            RequestWitness::Nonstream(spec.request),
            body,
            input,
            catalog,
            "NonstreamSingleAttempt",
        )
    }
    fn finish(
        job_id: String,
        scope: String,
        witness: RequestWitness,
        mut body: Value,
        input: u64,
        catalog: CurrentCatalog,
        policy: &str,
    ) -> Result<Self, Refusal> {
        if job_id.trim().is_empty() || scope.trim().is_empty() {
            return Err(Refusal::InvalidQuote);
        }
        let model = match &witness {
            RequestWitness::Streaming(r) => r.model.as_str(),
            RequestWitness::Repaired(r) => r.request().model.as_str(),
            RequestWitness::Nonstream(r) => r.model(),
        };
        let output = body["max_tokens"]
            .as_u64()
            .filter(|n| *n > 0)
            .ok_or(Refusal::InvalidQuote)?;
        let safety = 1024.max(catalog.context.div_ceil(20));
        if catalog.max_output.is_some_and(|n| output > u64::from(n))
            || input
                .checked_add(output)
                .and_then(|n| n.checked_add(safety))
                .is_none_or(|n| n > catalog.context)
        {
            return Err(Refusal::InvalidQuote);
        }
        let amount = current_cost(model, &catalog.pricing, &catalog.supported, input, output)?;
        body["provider"]["max_price"] = squad_protocol::provider_price_ceiling(&catalog.pricing)
            .ok_or(Refusal::InvalidQuote)?;
        let price_class = if amount == 0 {
            PriceClass::Free
        } else {
            PriceClass::Paid
        };
        let fingerprint=squad_store::commit::digest(&json!({
            "contractVersion":1,"job":job_id,"scope":scope,"request":body,
            "inputUpperBound":input,"outputUpperBound":output,"executionPolicy":policy,
            "catalog":{"pricing":catalog.pricing,"supported":catalog.supported,"contextLength":catalog.context,"maxOutput":catalog.max_output},
            "upperBoundMicros":amount,"priceClass":price_class,
        })).map_err(|_|Refusal::InvalidQuote)?;
        let quote = Quote {
            fingerprint,
            upper_bound_micros: amount,
            price_class,
        };
        Ok(Self {
            job_id,
            scope,
            witness,
            body,
            quote,
            catalog_priced_free: squad_protocol::pricing_is_free(&catalog.pricing),
            input_tokens: input,
            inheritance: None,
        })
    }
    pub(super) fn input_tokens(&self) -> u64 {
        self.input_tokens
    }
    pub fn job_id(&self) -> &str {
        &self.job_id
    }
    pub(super) fn with_inheritance(mut self, proof: ReplacementProof) -> Self {
        self.inheritance = Some(Box::new(proof));
        self
    }
    pub(super) fn inherited_run_id(&self) -> Option<&str> {
        self.inheritance.as_ref().map(|p| p.run_id())
    }
    pub(super) fn origin_work(&self) -> Option<&str> {
        self.inheritance.as_ref().map(|p| p.origin_work())
    }
    pub(super) fn recorded_choice(&self) -> Option<PriceClassChoice> {
        self.inheritance.as_ref().map(|p| p.recorded_choice())
    }
    pub(super) fn origin_fact(&self) -> Option<Value> {
        self.inheritance.as_ref().map(|p| p.fact())
    }
    pub(super) fn validate_origin(&self, db: &Connection) -> Result<(), Refusal> {
        if let Some(proof) = &self.inheritance {
            proof.validate(db)?;
        }
        Ok(())
    }
    pub(super) fn authorizes_work(
        &self,
        grant: &squad_protocol::ExecutionGrant,
        run_id: Option<&str>,
    ) -> bool {
        if self.model() != grant.binding.model.as_str()
            || self.scope != format!("work:{}:attempt:{}", grant.work.work_id, grant.work.attempt)
        {
            return false;
        }
        match &self.inheritance {
            Some(proof) => proof.origin_work() == self.job_id && proof.authorizes(grant, run_id),
            None => self.job_id == grant.work.work_id.to_string(),
        }
    }
    pub fn scope(&self) -> &str {
        &self.scope
    }
    pub(super) fn model(&self) -> &str {
        match &self.witness {
            RequestWitness::Streaming(r) => &r.model,
            RequestWitness::Repaired(r) => &r.request().model,
            RequestWitness::Nonstream(r) => r.model(),
        }
    }
    pub fn quote(&self) -> &Quote {
        &self.quote
    }
    pub(super) fn catalog_priced_free(&self) -> bool {
        self.catalog_priced_free && self.quote.price_class() == PriceClass::Free
    }
    pub fn request_body(&self) -> &Value {
        &self.body
    }
    pub fn is_streaming(&self) -> bool {
        matches!(
            self.witness,
            RequestWitness::Streaming(_) | RequestWitness::Repaired(_)
        )
    }
    pub(super) fn price_ceiling(&self) -> &Value {
        &self.body["provider"]["max_price"]
    }
    #[cfg(test)]
    pub(super) fn into_stream_request(self) -> Result<ChatRequest, Refusal> {
        match self.witness {
            RequestWitness::Streaming(r) => Ok(r),
            RequestWitness::Repaired(r) => Ok(r.request().clone()),
            RequestWitness::Nonstream(_) => Err(Refusal::InvalidQuote),
        }
    }
    pub(super) fn into_prepared_stream(self) -> Result<PreparedChatRequest, Refusal> {
        match self.witness {
            RequestWitness::Streaming(r) => r.prepared().map_err(|_| Refusal::InvalidQuote),
            RequestWitness::Repaired(r) => Ok(*r),
            RequestWitness::Nonstream(_) => Err(Refusal::InvalidQuote),
        }
    }
    /// Quote a distinct attempt that removes only optional routing hints.
    /// Output, required schema and provider prices remain the original bounds.
    pub fn without_optional_parameters(
        &self,
        db: &Connection,
        scope: &str,
    ) -> Result<Self, Refusal> {
        let request = match &self.witness {
            RequestWitness::Streaming(r) => r.prepared().map_err(|_| Refusal::InvalidQuote)?,
            RequestWitness::Repaired(r) => r.as_ref().clone(),
            RequestWitness::Nonstream(_) => return Err(Refusal::InvalidQuote),
        }
        .without_optional_parameters()
        .map_err(|_| Refusal::InvalidQuote)?;
        let body = request.body().clone();
        let catalog = CurrentCatalog::read(db, &request.request().model)?;
        let input = squad_agents::context::estimate_request(request.request());
        let mut repaired = Self::finish(
            self.job_id.clone(),
            scope.into(),
            RequestWitness::Repaired(Box::new(request)),
            body,
            input,
            catalog,
            "RepairedSingleAttempt",
        )?;
        repaired.inheritance = self.inheritance.clone();
        Ok(repaired)
    }
    pub(super) fn into_nonstream_request(self) -> Result<ProbeRequest, Refusal> {
        match self.witness {
            RequestWitness::Nonstream(r) => Ok(r),
            RequestWitness::Streaming(_) | RequestWitness::Repaired(_) => {
                Err(Refusal::InvalidQuote)
            }
        }
    }
    #[cfg(test)]
    pub(super) fn into_request(self) -> ChatRequest {
        self.into_stream_request().expect("streaming test fixture")
    }
    pub fn rebuild(&self, db: &Connection) -> Result<Self, Refusal> {
        self.validate_origin(db)?;
        let mut rebuilt = match &self.witness {
            RequestWitness::Streaming(request) => Self::build(
                db,
                DispatchSpec {
                    job_id: self.job_id.clone(),
                    scope: self.scope.clone(),
                    request: request.clone(),
                },
            ),
            RequestWitness::Repaired(request) => {
                let catalog = CurrentCatalog::read(db, &request.request().model)?;
                let current = Self::build(
                    db,
                    DispatchSpec {
                        job_id: self.job_id.clone(),
                        scope: self.scope.clone(),
                        request: request.request().clone(),
                    },
                )?;
                let repaired = current
                    .into_prepared_stream()?
                    .without_optional_parameters()
                    .map_err(|_| Refusal::InvalidQuote)?;
                let input = squad_agents::context::estimate_request(repaired.request());
                Self::finish(
                    self.job_id.clone(),
                    self.scope.clone(),
                    RequestWitness::Repaired(Box::new(repaired.clone())),
                    repaired.body().clone(),
                    input,
                    catalog,
                    "RepairedSingleAttempt",
                )
            }
            RequestWitness::Nonstream(request) => Self::build_nonstream(
                db,
                NonstreamSpec {
                    job_id: self.job_id.clone(),
                    scope: self.scope.clone(),
                    request: request.clone(),
                },
            ),
        }?;
        rebuilt.inheritance = self.inheritance.clone();
        Ok(rebuilt)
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
            "input_cache_read",
            "input_cache_write",
            "input_cache_write_1h",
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
    fn quote_includes_cache_write_premiums_from_reachable_tiers() {
        let db = db(json!({"prompt":"0.000001","completion":"0.000001",
            "input_cache_write":"0.000002",
            "overrides":[{"min_prompt_tokens":20,"input_cache_write":"0.000003"}]}));
        let contract = DispatchContract::build(&db, spec()).unwrap();
        assert_eq!(contract.quote().upper_bound_micros(), 79); // 21 × 3 + 16 × 1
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

    #[test]
    fn reasoning_probe_uses_actual_sixteen_token_output_without_streaming_clamp() {
        let db = db(
            json!({"prompt":"0.000001","completion":"0.000002","internal_reasoning":"0.000004"}),
        );
        db.execute(
            "UPDATE catalog SET supported_params_json='[\"reasoning\"]',max_output=128",
            [],
        )
        .unwrap();
        let contract = DispatchContract::build_nonstream(
            &db,
            NonstreamSpec {
                job_id: "ping".into(),
                scope: "ping:16".into(),
                request: ProbeRequest::ping("vendor/model", 16, Some("low")).unwrap(),
            },
        )
        .unwrap();
        assert_eq!(contract.request_body()["max_tokens"], 16);
        assert_eq!(
            contract.request_body()["reasoning"],
            json!({"effort":"low"})
        );
        assert!(!contract.is_streaming());
        assert!(contract.into_stream_request().is_err());
    }
}
