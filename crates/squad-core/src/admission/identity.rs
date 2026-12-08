//! Stored logical job identity retained across new physical work identifiers.
use super::{DispatchContract, DispatchSpec, PriceClass, PriceClassChoice, Quote, Refusal};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use squad_agents::openrouter::ChatRequest;
use squad_protocol::{ExecutionGrant, WorkId};

/// Loaded financial history, never a caller's inferred price class or quote.
/// Physical retries retain this logical job and its durable run allowance.
/// ```compile_fail
/// fn requires_deserialize<T: serde::de::DeserializeOwned>() {}
/// requires_deserialize::<squad_core::admission::InheritedJob>();
/// ```
#[derive(Clone, Debug)]
pub struct InheritedJob {
    run_id: String,
    source_job: String,
    original_quote: Quote,
    choice: PriceClassChoice,
}
impl InheritedJob {
    /// Read only an already funded job. Current catalog prices cannot establish
    /// historical paid consent, and an absent source is never an unknown grant.
    pub fn load(db: &Connection, run_id: &str, source_job_id: &str) -> Result<Self, Refusal> {
        let retired: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM session_lifecycle WHERE singleton=1 AND deleted=1)",
                [],
                |r| r.get(0),
            )
            .map_err(|_| Refusal::InvalidQuote)?;
        if retired {
            return Err(Refusal::SessionRetired);
        }
        let (fingerprint,amount,choice):(String,i64,String)=db.query_row(
            "SELECT j.original_fingerprint,j.original_amount_micros,j.original_choice FROM admission_jobs j JOIN admission_runs r ON r.run_id=j.run_id WHERE j.run_id=? AND j.job_id=?",
            params![run_id,source_job_id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|_|Refusal::InvalidQuote)?;
        let amount = u64::try_from(amount).map_err(|_| Refusal::InvalidQuote)?;
        let (choice, price_class) = match choice.as_str() {
            "free" if amount == 0 => (PriceClassChoice::Free, PriceClass::Free),
            "paid" if amount > 0 => (PriceClassChoice::Paid, PriceClass::Paid),
            _ => return Err(Refusal::InvalidQuote),
        };
        if fingerprint.len() != 64 || !fingerprint.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(Refusal::InvalidQuote);
        }
        Ok(Self {
            run_id: run_id.into(),
            source_job: source_job_id.into(),
            original_quote: Quote {
                fingerprint,
                upper_bound_micros: amount,
                price_class,
            },
            choice,
        })
    }
    pub fn original_quote(&self) -> &Quote {
        &self.original_quote
    }
    pub fn recorded_choice(&self) -> PriceClassChoice {
        self.choice
    }
    pub fn run_id(&self) -> &str {
        &self.run_id
    }
    pub fn source_job_id(&self) -> &str {
        &self.source_job
    }
    /// Price a new physical invocation against the live catalog while retaining
    /// its original logical identity. A new or larger scope still needs review.
    pub fn for_replacement(
        &self,
        db: &Connection,
        work_id: WorkId,
        attempt: u32,
        request: ChatRequest,
    ) -> Result<DispatchContract, Refusal> {
        self.validate(db)?;
        if attempt == 0 {
            return Err(Refusal::InvalidQuote);
        }
        let contract = DispatchContract::build(
            db,
            DispatchSpec {
                job_id: self.source_job.clone(),
                scope: format!("work:{work_id}:attempt:{attempt}"),
                request,
            },
        )?;
        Ok(contract.with_inheritance(ReplacementProof {
            origin: self.clone(),
            work_id,
            attempt,
        }))
    }
    fn validate(&self, db: &Connection) -> Result<(), Refusal> {
        let retired: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM session_lifecycle WHERE singleton=1 AND deleted=1)",
                [],
                |r| r.get(0),
            )
            .map_err(|_| Refusal::InvalidQuote)?;
        if retired {
            return Err(Refusal::SessionRetired);
        }
        let exists:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM admission_jobs j JOIN admission_runs r ON r.run_id=j.run_id WHERE j.run_id=? AND j.job_id=?)",params![self.run_id,self.source_job],|r|r.get(0)).map_err(|_|Refusal::InvalidQuote)?;
        if !exists {
            return Err(Refusal::InvalidQuote);
        }
        // A newly accepted replacement may update the current row. The opaque
        // original snapshot remains the trusted value loaded before that edit.
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub(super) struct ReplacementProof {
    origin: InheritedJob,
    work_id: WorkId,
    attempt: u32,
}
impl ReplacementProof {
    pub(super) fn validate(&self, db: &Connection) -> Result<(), Refusal> {
        self.origin.validate(db)
    }
    pub(super) fn run_id(&self) -> &str {
        self.origin.run_id()
    }
    pub(super) fn origin_work(&self) -> &str {
        self.origin.source_job_id()
    }
    pub(super) fn recorded_choice(&self) -> PriceClassChoice {
        self.origin.recorded_choice()
    }
    pub(super) fn authorizes(&self, grant: &ExecutionGrant, run_id: Option<&str>) -> bool {
        run_id == Some(self.run_id())
            && grant.work.work_id == self.work_id
            && grant.work.attempt == self.attempt
    }
    pub(super) fn fact(&self) -> Value {
        json!({"runId":self.origin.run_id,"jobId":self.origin.source_job,
            "fingerprint":self.origin.original_quote.fingerprint(),
            "amountMicros":self.origin.original_quote.upper_bound_micros(),
            "priceClass":self.origin.original_quote.price_class()})
    }
}
