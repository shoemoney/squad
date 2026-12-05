use rusqlite::Connection;
use serde_json::json;
use squad_agents::openrouter::{ChatMessage, ChatRequest, ExecutionPolicy};
use squad_core::admission::*;
use squad_protocol::{ReasoningEffort, WorkId};

fn db(paid: bool) -> Connection {
    let mut db = Connection::open_in_memory().unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    db.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES('vendor/model',65536,4096,?,'[]','2026-12-04T00:00:00Z')",[json!({"prompt":if paid {"0.000001"}else{"0"},"completion":if paid {"0.000002"}else{"0"}}).to_string()]).unwrap();
    db
}
fn request() -> ChatRequest {
    ChatRequest {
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
    }
}
fn policy() -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: 1000000,
        confirmation_threshold_micros: 1000000,
        force_review: false,
    }
}
fn call(db: &Connection, logical: &str, physical: WorkId, attempt: u32) -> DispatchContract {
    DispatchContract::build(
        db,
        DispatchSpec {
            job_id: logical.into(),
            scope: format!("work:{physical}:attempt:{attempt}"),
            request: request(),
        },
    )
    .unwrap()
}
fn fund(db: &mut Connection, run: &mut RunBudget, calls: Vec<DispatchContract>) {
    let replacement = calls.clone();
    match decide_admission(
        db,
        run,
        AdmissionRequest::Job(JobContract::build(calls).unwrap()),
        &policy(),
        None,
    ) {
        AdmissionDecision::Run(_) => {}
        AdmissionDecision::NeedsApproval { review, .. } => {
            let token = review.accept(db).unwrap();
            assert!(matches!(
                decide_admission(
                    db,
                    run,
                    AdmissionRequest::Job(JobContract::build(replacement).unwrap()),
                    &policy(),
                    Some(token)
                ),
                AdmissionDecision::Run(_)
            ));
        }
        other => panic!("cannot fund fixture: {other:?}"),
    }
}

#[test]
fn new_physical_work_retains_original_free_choice_and_quote_after_repricing() {
    let mut db = db(false);
    let source = WorkId::new().to_string();
    let first = WorkId::new();
    let original = JobContract::build(vec![call(&db, &source, first, 1)]).unwrap();
    let original_quote = original.quote().clone();
    let mut run = RunBudget::open(&mut db, "run", Some(1000000)).unwrap();
    assert!(matches!(
        decide_admission(
            &mut db,
            &mut run,
            AdmissionRequest::Job(original),
            &policy(),
            None
        ),
        AdmissionDecision::Run(_)
    ));
    let inherited = InheritedJob::load(&db, "run", &source).unwrap();
    assert_eq!(inherited.recorded_choice(), PriceClassChoice::Free);
    assert_eq!(inherited.original_quote(), &original_quote);
    db.execute(
        "UPDATE catalog SET pricing_json=?",
        [json!({"prompt":"0.000001","completion":"0.000002"}).to_string()],
    )
    .unwrap();
    let replacement = WorkId::new();
    let contract = inherited
        .for_replacement(&db, replacement, 1, request())
        .unwrap();
    assert_eq!(contract.job_id(), source);
    assert_eq!(contract.scope(), format!("work:{replacement}:attempt:1"));
    assert_eq!(contract.quote().price_class(), PriceClass::Paid);
    assert_eq!(inherited.recorded_choice(), PriceClassChoice::Free);
    assert_eq!(inherited.original_quote(), &original_quote);
    let work_rows: i64 = db
        .query_row(
            "SELECT count(*) FROM work WHERE work_id=?",
            [replacement.to_string()],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        work_rows, 0,
        "physical replacement is not required to already exist"
    );
    let accepted_call = contract.clone();
    let AdmissionDecision::NeedsApproval { review, .. } = decide_admission(
        &mut db,
        &mut run,
        AdmissionRequest::Invocation(contract),
        &policy(),
        None,
    ) else {
        panic!("free choice cannot become a paid replacement automatically")
    };
    let token = review.accept(&db).unwrap();
    assert_eq!(run.remaining(&db).unwrap(), Some(1000000));
    let accepted_bound = accepted_call.quote().upper_bound_micros();
    assert!(matches!(
        decide_admission(
            &mut db,
            &mut run,
            AdmissionRequest::Invocation(accepted_call.clone()),
            &policy(),
            Some(token)
        ),
        AdmissionDecision::Run(_)
    ));
    assert_eq!(run.remaining(&db).unwrap(), Some(1000000 - accepted_bound));
    assert_eq!(inherited.recorded_choice(), PriceClassChoice::Free);
    assert_eq!(inherited.original_quote(), &original_quote);
    assert_eq!(
        accepted_call.rebuild(&db).unwrap().quote(),
        accepted_call.quote(),
        "a newly approved current row cannot invalidate immutable private provenance"
    );
    drop(inherited);
    let reloaded = InheritedJob::load(&db, "run", &source).unwrap();
    assert_eq!(
        reloaded.recorded_choice(),
        PriceClassChoice::Free,
        "reopening lineage must not infer historical consent from the paid replacement"
    );
    assert_eq!(reloaded.original_quote(), &original_quote);
    let next = reloaded
        .for_replacement(&db, WorkId::new(), 2, request())
        .unwrap();
    assert_eq!(next.job_id(), source);
    assert_eq!(next.quote().price_class(), PriceClass::Paid);
    assert!(matches!(
        decide_admission(
            &mut db,
            &mut run,
            AdmissionRequest::Invocation(next),
            &policy(),
            None
        ),
        AdmissionDecision::NeedsApproval { .. }
    ));
    assert_eq!(
        run.remaining(&db).unwrap(),
        Some(1000000 - accepted_bound),
        "reloading original identity cannot replenish the shared run cap"
    );
}

#[test]
fn exact_prequoted_future_work_scope_transfers_existing_paid_hold_without_review() {
    let mut db = db(true);
    let source = WorkId::new().to_string();
    let future = WorkId::new();
    let quoted = call(&db, &source, future, 2);
    let mut run =
        RunBudget::open(&mut db, "run", Some(quoted.quote().upper_bound_micros())).unwrap();
    fund(&mut db, &mut run, vec![quoted.clone()]);
    let inherited = InheritedJob::load(&db, "run", &source).unwrap();
    assert_eq!(inherited.recorded_choice(), PriceClassChoice::Paid);
    let replacement = inherited
        .for_replacement(&db, future, 2, request())
        .unwrap();
    assert_eq!(
        replacement.quote(),
        quoted.quote(),
        "private provenance must not change identical financial/request identity"
    );
    assert_eq!(run.remaining(&db).unwrap(), Some(0));
    assert!(matches!(
        decide_admission(
            &mut db,
            &mut run,
            AdmissionRequest::Invocation(replacement),
            &policy(),
            None
        ),
        AdmissionDecision::Run(_)
    ));
    assert_eq!(run.remaining(&db).unwrap(), Some(0));
}

#[test]
fn inherited_authority_cannot_cross_run_or_load_a_missing_origin() {
    let mut db = db(true);
    let source = WorkId::new().to_string();
    let first = WorkId::new();
    let quoted = call(&db, &source, first, 1);
    let mut run = RunBudget::open(
        &mut db,
        "original",
        Some(quoted.quote().upper_bound_micros()),
    )
    .unwrap();
    fund(&mut db, &mut run, vec![quoted]);
    assert!(InheritedJob::load(&db, "other", &source).is_err());
    assert!(InheritedJob::load(&db, "original", "absent").is_err());
    let inherited = InheritedJob::load(&db, "original", &source).unwrap();
    let replacement = inherited
        .for_replacement(&db, WorkId::new(), 1, request())
        .unwrap();
    let mut other = RunBudget::open(&mut db, "other", Some(1000000)).unwrap();
    assert!(matches!(
        decide_admission(
            &mut db,
            &mut other,
            AdmissionRequest::Job(JobContract::build(vec![replacement.clone()]).unwrap()),
            &policy(),
            None
        ),
        AdmissionDecision::Refuse(Refusal::InvalidQuote)
    ));
    assert!(matches!(
        decide_admission(
            &mut db,
            &mut other,
            AdmissionRequest::Invocation(replacement),
            &policy(),
            None
        ),
        AdmissionDecision::Refuse(Refusal::InvalidQuote)
    ));
    assert_eq!(other.remaining(&db).unwrap(), Some(1000000));
    assert_eq!(run.remaining(&db).unwrap(), Some(0));
}

#[test]
fn loaded_provenance_requires_its_stored_origin_and_a_positive_attempt() {
    let mut db = db(false);
    let source = WorkId::new().to_string();
    let first = WorkId::new();
    let mut run = RunBudget::open(&mut db, "run", None).unwrap();
    let first_call = call(&db, &source, first, 1);
    fund(&mut db, &mut run, vec![first_call]);
    let inherited = InheritedJob::load(&db, "run", &source).unwrap();
    assert!(
        inherited
            .for_replacement(&db, WorkId::new(), 0, request())
            .is_err()
    );
    let valid = inherited
        .for_replacement(&db, WorkId::new(), 1, request())
        .unwrap();
    db.execute(
        "DELETE FROM admission_jobs WHERE run_id='run' AND job_id=?",
        [source],
    )
    .unwrap();
    assert!(
        inherited
            .for_replacement(&db, WorkId::new(), 1, request())
            .is_err()
    );
    assert!(valid.rebuild(&db).is_err());
}
