//! Native bridge coverage: a funded capability becomes the existing attempt
//! hold; it never reserves the same money a second time.
mod support;

use futures::StreamExt;
use squad_agents::openrouter::{
    ChatMessage, ChatRequest, ExecutionPolicy, OpenRouterClient, StreamEvent, TransportError,
};
use squad_core::admission::{
    AdmissionDecision, AdmissionOwner, AdmissionPolicy, AdmissionRequest, DispatchContract,
    DispatchSpec, JobContract, RunBudget, RunPermit, decide_admission,
};
use squad_protocol::*;
use squad_store::accounting;
use support::*;
use tokio_util::sync::CancellationToken;
use wiremock::{
    Mock, ResponseTemplate,
    matchers::{method, path},
};

fn policy() -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 0,
        force_review: false,
    }
}

async fn claim_without_start(f: &Fixture, work: WorkId, member: &str) -> ExecutionGrant {
    let result = f
        .bus
        .executor_submit(ExecutorKey::Member(nick(member)))
        .submit(ExecutorRequest::Claim { work_id: work })
        .await;
    let RequestResult::Internal(InternalResult::Claimed(grant)) = result else {
        panic!("claim native queued work without starting it: {result:?}");
    };
    grant
}

fn dispatch_spec(db: &rusqlite::Connection, grant: &ExecutionGrant, scope: String) -> DispatchSpec {
    let (context, max_output, supported): (i64, Option<i64>, String) = db
        .query_row(
            "SELECT context_length,max_output,supported_params_json FROM catalog WHERE slug=?",
            [grant.binding.model.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    let supported: Vec<String> = serde_json::from_str(&supported).unwrap();
    DispatchSpec {
        job_id: grant.work.work_id.to_string(),
        scope,
        request: ChatRequest {
            model: grant.binding.model.to_string(),
            messages: vec![ChatMessage {
                role: "user".into(),
                name: None,
                content: "Bridge this exact paid request into its native attempt hold.".into(),
            }],
            visible_ceiling: 16,
            published_output_limit: u32::try_from(max_output.unwrap_or(context).min(context))
                .unwrap(),
            supports_reasoning: supported.iter().any(|value| value == "reasoning"),
            supports_structured_output: supported.iter().any(|value| value == "response_format")
                && supported.iter().any(|value| value == "structured_outputs"),
            reasoning_effort: grant.binding.effort,
            reasoning_explicit: false,
            response_format: None,
            policy: ExecutionPolicy::OrdinaryReply,
        },
    }
}

fn funded_invocation(f: &Fixture, grant: &ExecutionGrant, scope: String) -> (RunPermit, i64) {
    let grant = grant.clone();
    f.store
        .call(move |db| {
            let dispatch = DispatchContract::build(db, dispatch_spec(db, &grant, scope)).unwrap();
            let amount = i64::try_from(dispatch.quote().upper_bound_micros()).unwrap();
            assert!(
                amount > 0,
                "the bridge fixture must fund a genuinely paid bound"
            );
            let day = chrono::Local::now().format("%Y-%m-%d").to_string();
            let mut run =
                RunBudget::open(db, &format!("bridge:{}", grant.work.work_id), Some(10_000))
                    .unwrap();
            let p = policy();
            let request =
                AdmissionRequest::Job(JobContract::build(vec![dispatch.clone()]).unwrap());
            let AdmissionDecision::NeedsApproval { review, .. } =
                decide_admission(db, &mut run, request, &p, None)
            else {
                panic!("a positive job above the zero threshold requires review");
            };
            assert_eq!(accounting::daily(db, &day)?.reserved_micros, 0);
            let token = review.accept(db).unwrap();
            let request =
                AdmissionRequest::Job(JobContract::build(vec![dispatch.clone()]).unwrap());
            let AdmissionDecision::Run(funding) =
                decide_admission(db, &mut run, request, &p, Some(token))
            else {
                panic!("accepted exact job must fund its one hold");
            };
            drop(funding);
            assert_eq!(accounting::daily(db, &day)?.reserved_micros, amount);
            let AdmissionDecision::Run(permit) = decide_admission(
                db,
                &mut run,
                AdmissionRequest::Invocation(dispatch),
                &p,
                None,
            ) else {
                panic!("the invocation transfers the already funded job hold");
            };
            let daily = accounting::daily(db, &day)?;
            assert_eq!(
                (
                    daily.spent_micros,
                    daily.reserved_micros,
                    daily.unknown_calls
                ),
                (0, amount, 0)
            );
            let native_starts: i64 =
                db.query_row("SELECT COUNT(*) FROM attempts", [], |row| row.get(0))?;
            let native_holds: i64 = db.query_row(
                "SELECT COUNT(*) FROM reservations WHERE attempt IS NOT NULL",
                [],
                |row| row.get(0),
            )?;
            assert_eq!(
                (native_starts, native_holds),
                (0, 0),
                "funding is not a native provider start"
            );
            Ok((permit, amount))
        })
        .unwrap()
}

fn canonical_scope(grant: &ExecutionGrant) -> String {
    format!("work:{}:attempt:{}", grant.work.work_id, grant.work.attempt)
}

#[tokio::test]
async fn bound_paid_permit_adopts_one_native_hold_and_receipt_releases_it_once() {
    let f = Fixture::new(1, 1_000_000).await;
    f.use_paid_prices();
    let work = f.send("@member0 native funded bridge").await[0];
    let grant = claim_without_start(&f, work, "member0").await;
    let (permit, amount) = funded_invocation(&f, &grant, canonical_scope(&grant));
    f.store.call(|db| {
        db.execute_batch("CREATE TEMP TABLE bridge_reserve_audit(delta INTEGER NOT NULL); CREATE TEMP TRIGGER bridge_reserve_watch AFTER UPDATE OF reserved_micros ON main.spend_daily WHEN NEW.reserved_micros>OLD.reserved_micros BEGIN INSERT INTO bridge_reserve_audit VALUES(NEW.reserved_micros-OLD.reserved_micros); END;")?;
        Ok(())
    }).unwrap();
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(503).set_body_json(serde_json::json!({
            "error": {"code": 503, "message": "fixture stop with billing still unknown"}
        })))
        .expect(1)
        .mount(&f.fake.server)
        .await;
    let client = OpenRouterClient::new(&f.fake.base_url(), "fixture-key").unwrap();
    let bound = permit.bind_work(grant.clone()).unwrap();
    let owner = AdmissionOwner::new(f.store.clone(), policy());
    let stream = f
        .store
        .call(move |_db| {
            // Construction must make no nested Store call. The actual send is
            // admitted only when this stream is polled after this callback ends.
            Ok(bound
                .start_provider(&owner, &client, CancellationToken::new())
                .unwrap())
        })
        .unwrap();
    let events = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        stream.collect::<Vec<_>>(),
    )
    .await
    .expect("an immediate local 503 must finish its single attempt");
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(bodies.len(), 1);
    assert_eq!(bodies[0]["model"], grant.binding.model.as_str());
    assert!(
        events
            .iter()
            .any(|event| matches!(event, StreamEvent::AttemptFailed { .. }))
    );
    assert!(
        !events.iter().any(|event| matches!(
            event,
            StreamEvent::Usage { .. } | StreamEvent::Complete { .. }
        )),
        "a failed HTTP response cannot invent a billing receipt"
    );
    let same_grant = grant.clone();
    f.store.call(move |db| {
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        let row: (i64, i64, i64, bool) = db.query_row(
            "SELECT (SELECT COUNT(*) FROM attempts WHERE work_id=?1 AND attempt=?2), (SELECT COUNT(*) FROM reservations WHERE work_id=?1 AND attempt=?2), (SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=?1 AND attempt=?2), provider_may_have_started FROM work WHERE work_id=?1",
            rusqlite::params![work.to_string(), same_grant.work.attempt],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?;
        assert_eq!(row, (1, 1, amount, true), "the consuming bridge must adopt one standard attempt and one funded hold");
        let status:(String,bool,bool,bool)=db.query_row("SELECT outcome,unresolved,reported_cost_micros IS NULL,(SELECT consumed=1 FROM admission_starts WHERE job_id=?1) FROM attempts WHERE work_id=?1 AND attempt=?2",rusqlite::params![work.to_string(),same_grant.work.attempt],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))?;
        assert_eq!(status,("failed".into(),true,true,true),"the HTTP rejection is finished while its unreceipted charge stays unresolved");
        let second_reserves:i64=db.query_row("SELECT COUNT(*) FROM bridge_reserve_audit",[],|row|row.get(0))?;
        assert_eq!(second_reserves,0,"adoption transfers the funded hold without a second positive daily reservation");
        let before = accounting::daily(db, &day)?;
        assert_eq!((before.spent_micros, before.reserved_micros, before.unknown_calls), (0, amount, 1));
        for _ in 0..2 {
            accounting::start_priced(db, &same_grant, chrono::Utc::now(), &day, Some(1), 1_000_000)?;
            assert_eq!(accounting::daily(db, &day)?, before, "repeated legacy starts cannot reserve the transferred amount again");
        }
        Ok(())
    }).unwrap();
    let mut receipt = account(&grant, None);
    receipt.outcome = UsageOutcome::Failed;
    receipt.usage = None;
    receipt.provider_metadata.insert(
        billing::AUTHORITATIVE_COST_KEY.into(),
        serde_json::json!(amount as f64 / 1e6),
    );
    f.store
        .call(move |db| {
            for _ in 0..2 {
                accounting::reconcile(db, &receipt)?;
            }
            let day = chrono::Local::now().format("%Y-%m-%d").to_string();
            let actual = accounting::daily(db, &day)?;
            assert_eq!(
                (
                    actual.spent_micros,
                    actual.reserved_micros,
                    actual.unknown_calls
                ),
                (amount, 0, 0),
                "one real receipt settles the exact funded hold, without a second reserve or charge"
            );
            let holds: i64 = db.query_row(
                "SELECT COUNT(*) FROM reservations WHERE work_id=?",
                [work.to_string()],
                |row| row.get(0),
            )?;
            assert_eq!(holds, 0);
            let second_reserves: i64 =
                db.query_row("SELECT COUNT(*) FROM bridge_reserve_audit", [], |row| {
                    row.get(0)
                })?;
            assert_eq!(
                second_reserves, 0,
                "neither legacy start replay nor settlement may add another hold"
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn invalid_binding_cannot_send_and_stale_fence_releases_only_unsent_hold() {
    for case in [
        "foreign-work",
        "foreign-model",
        "noncanonical-scope",
        "stale-fence",
    ] {
        let f = Fixture::new(2, 1_000_000).await;
        f.use_paid_prices();
        let work = f.send("@all independent bridge authority identities").await;
        let grant = claim_without_start(&f, work[0], "member0").await;
        let other = claim_without_start(&f, work[1], "member1").await;
        let scope = if case == "noncanonical-scope" {
            "caller-supplied-scope".into()
        } else {
            canonical_scope(&grant)
        };
        let (permit, amount) = funded_invocation(&f, &grant, scope);
        let before = f
            .store
            .call(|db| accounting::daily(db, &chrono::Local::now().format("%Y-%m-%d").to_string()))
            .unwrap();
        if case == "stale-fence" {
            let bound = permit.bind_work(grant.clone()).unwrap();
            let id = grant.work.work_id;
            f.store
                .call(move |db| {
                    db.execute(
                        "UPDATE work SET lease_fence=lease_fence+1 WHERE work_id=?",
                        [id.to_string()],
                    )?;
                    Ok(())
                })
                .unwrap();
            let client = OpenRouterClient::new(&f.fake.base_url(), "fixture-key").unwrap();
            let owner = AdmissionOwner::new(f.store.clone(), policy());
            let stream = bound
                .start_provider(&owner, &client, CancellationToken::new())
                .unwrap();
            let still_prepared = f
                .store
                .call(|db| {
                    accounting::daily(db, &chrono::Local::now().format("%Y-%m-%d").to_string())
                })
                .unwrap();
            assert_eq!(
                still_prepared, before,
                "constructing the lazy stream cannot start or release work"
            );
            assert!(f.fake.captured_bodies().await.is_empty());
            let events = tokio::time::timeout(
                std::time::Duration::from_secs(5),
                stream.collect::<Vec<_>>(),
            )
            .await
            .expect("a stale fence must refuse before provider I/O");
            assert!(
                events.iter().any(|event| matches!(
                    event,
                    StreamEvent::AttemptFailed {
                        error: TransportError::AdmissionRefused { .. },
                        ..
                    }
                )),
                "actual-send gate must expose the stale native fence refusal: {events:?}"
            );
            let state: String = f
                .store
                .call(|db| {
                    Ok(db.query_row("SELECT state FROM admission_starts", [], |row| row.get(0))?)
                })
                .unwrap();
            assert_eq!(
                state, "abandoned",
                "a definitely unsent lazy refusal releases its prepared start"
            );
        } else {
            let mut attempted = if case == "foreign-work" { other } else { grant };
            if case == "foreign-model" {
                attempted.binding.model = Text::new("foreign/model").unwrap();
            }
            assert!(
                permit.bind_work(attempted).is_err(),
                "binding must refuse {case}"
            );
        }
        let after = f
            .store
            .call(|db| accounting::daily(db, &chrono::Local::now().format("%Y-%m-%d").to_string()))
            .unwrap();
        if case == "stale-fence" {
            assert_eq!(
                (
                    after.spent_micros,
                    after.reserved_micros,
                    after.unknown_calls
                ),
                (0, 0, 0),
                "an actual-send refusal releases only definitely unsent cash"
            );
        } else {
            assert_eq!(
                after, before,
                "structural bind refusal cannot mutate its funded hold: {case}"
            );
            assert_eq!(after.reserved_micros, amount);
        }
        let native: (i64, i64, i64) = f.store.call(|db| Ok(db.query_row(
            "SELECT (SELECT COUNT(*) FROM attempts),(SELECT COUNT(*) FROM reservations WHERE attempt IS NOT NULL),(SELECT COUNT(*) FROM work WHERE provider_may_have_started=1)", [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?)).unwrap();
        assert_eq!(
            native,
            (0, 0, 0),
            "refusal cannot partially adopt a native start: {case}"
        );
        let consumed: i64 = f
            .store
            .call(|db| {
                Ok(db.query_row(
                    "SELECT COUNT(*) FROM admission_starts WHERE consumed=1",
                    [],
                    |row| row.get(0),
                )?)
            })
            .unwrap();
        assert_eq!(
            consumed, 0,
            "a refused native bridge cannot partially consume its durable authority: {case}"
        );
        assert!(
            f.fake.captured_bodies().await.is_empty(),
            "no provider POST on {case}"
        );
    }
}

#[tokio::test]
async fn approved_paid_replacement_of_free_logical_job_adopts_physical_attempt() {
    use squad_core::admission::{InheritedJob, PriceClassChoice};
    let f = Fixture::new(1, 1_000_000).await;
    // Physical work is created under the original free catalogue. Financial
    // lineage belongs to a distinct durable logical job, not this new work ID.
    let work = f.send("@member0 inherited physical replacement").await[0];
    let grant = claim_without_start(&f, work, "member0").await;
    let original_grant = grant.clone();
    f.store
        .call(move |db| {
            let mut spec = dispatch_spec(db, &original_grant, "original-free-scope".into());
            spec.job_id = "logical-original".into();
            let original = DispatchContract::build(db, spec).unwrap();
            assert_eq!(original.quote().upper_bound_micros(), 0);
            let mut run = RunBudget::open(db, "inherited-native-run", Some(10_000)).unwrap();
            assert!(matches!(
                decide_admission(
                    db,
                    &mut run,
                    AdmissionRequest::Job(JobContract::build(vec![original]).unwrap()),
                    &policy(),
                    None
                ),
                AdmissionDecision::Run(_)
            ));
            let inherited =
                InheritedJob::load(db, "inherited-native-run", "logical-original").unwrap();
            assert_eq!(inherited.recorded_choice(), PriceClassChoice::Free);
            Ok(())
        })
        .unwrap();
    f.use_paid_prices();
    let new_grant = grant.clone();
    let (permit,amount)=f.store.call(move |db| {
        let inherited=InheritedJob::load(db,"inherited-native-run","logical-original").unwrap();
        let request=dispatch_spec(db,&new_grant,canonical_scope(&new_grant)).request;
        let replacement=inherited.for_replacement(db,new_grant.work.work_id,new_grant.work.attempt,request).unwrap();
        let amount=replacement.quote().upper_bound_micros() as i64;
        assert!(amount>0);
        let mut run=RunBudget::open(db,"inherited-native-run",Some(10_000)).unwrap();
        let AdmissionDecision::NeedsApproval{review,..}=decide_admission(db,&mut run,AdmissionRequest::Invocation(replacement.clone()),&policy(),None) else {panic!("original Free choice must require exact paid replacement approval")};
        let token=review.accept(db).unwrap();
        let AdmissionDecision::Run(permit)=decide_admission(db,&mut run,AdmissionRequest::Invocation(replacement),&policy(),Some(token)) else {panic!("explicit accepted paid replacement must fund")};
        let original=InheritedJob::load(db,"inherited-native-run","logical-original").unwrap();
        assert_eq!(original.recorded_choice(),PriceClassChoice::Free,"current paid replacement must not rewrite original consent");
        db.execute_batch("CREATE TEMP TABLE inherited_reserve_audit(delta INTEGER NOT NULL); CREATE TEMP TRIGGER inherited_reserve_watch AFTER UPDATE OF reserved_micros ON main.spend_daily WHEN NEW.reserved_micros>OLD.reserved_micros BEGIN INSERT INTO inherited_reserve_audit VALUES(NEW.reserved_micros-OLD.reserved_micros); END;")?;
        Ok((permit,amount))
    }).unwrap();
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(503).set_body_json(
            serde_json::json!({"error":{"code":503,"message":"fixture unavailable"}}),
        ))
        .expect(1)
        .mount(&f.fake.server)
        .await;
    let owner = AdmissionOwner::new(f.store.clone(), policy());
    let client = OpenRouterClient::new(&f.fake.base_url(), "fixture-key").unwrap();
    let stream = permit
        .bind_work(grant.clone())
        .unwrap()
        .start_provider(&owner, &client, CancellationToken::new())
        .unwrap();
    let events = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        stream.collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        1,
        "accepted inherited physical attempt must reach the provider exactly once"
    );
    assert!(
        !events.iter().any(|event| matches!(
            event,
            StreamEvent::AttemptFailed {
                error: TransportError::AdmissionRefused { .. },
                ..
            }
        )),
        "immutable lineage must survive replacement: {events:?}"
    );
    let mut receipt = account(&grant, None);
    receipt.usage = None;
    receipt.provider_metadata.insert(
        billing::AUTHORITATIVE_COST_KEY.into(),
        serde_json::json!(amount as f64 / 1e6),
    );
    f.store.call(move |db| {
        let native:(i64,i64)=db.query_row("SELECT (SELECT COUNT(*) FROM attempts WHERE work_id=?1),(SELECT SUM(amount_micros) FROM reservations WHERE work_id=?1)",[work.to_string()],|r|Ok((r.get(0)?,r.get(1)?)))?;
        assert_eq!(native,(1,amount));
        let extra:i64=db.query_row("SELECT COUNT(*) FROM inherited_reserve_audit",[],|r|r.get(0))?;
        assert_eq!(extra,0,"adopting inherited work must not reserve twice");
        accounting::reconcile(db,&receipt)?;
        accounting::reconcile(db,&receipt)?;
        let daily=accounting::daily(db,&receipt.day)?;
        assert_eq!((daily.spent_micros,daily.reserved_micros,daily.unknown_calls),(amount,0,0));
        let linked:(String,i64,bool)=db.query_row("SELECT work_id,settled_cost_micros,estimated FROM admission_starts WHERE job_id='logical-original'",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
        assert_eq!(linked,(work.to_string(),amount,false));
        Ok(())
    }).unwrap();
}

#[tokio::test]
async fn bound_http_rejection_finishes_one_native_attempt_without_erasing_its_history() {
    let f = Fixture::new(1, 1_000_000).await;
    f.use_paid_prices();
    let work = f.send("@member0 rejected funded bridge").await[0];
    let grant = claim_without_start(&f, work, "member0").await;
    let (permit, amount) = funded_invocation(&f, &grant, canonical_scope(&grant));
    assert!(amount > 0);
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(
            ResponseTemplate::new(400).set_body_json(
                serde_json::json!({"error":{"code":400,"message":"Invalid request"}}),
            ),
        )
        .expect(1)
        .mount(&f.fake.server)
        .await;
    let client = OpenRouterClient::new(&f.fake.base_url(), "fixture-key").unwrap();
    let owner = AdmissionOwner::new(f.store.clone(), policy());
    let events = permit
        .bind_work(grant)
        .unwrap()
        .start_provider(&owner, &client, CancellationToken::new())
        .unwrap()
        .collect::<Vec<_>>()
        .await;
    assert!(events.iter().any(|event|matches!(event,StreamEvent::AttemptFailed { error, .. } if error.http_status()==Some(400))));
    f.store.call(move |db| {
        let result: (String, bool, i64, String, i64) = db.query_row("SELECT a.outcome,a.unresolved,(SELECT COUNT(*) FROM reservations WHERE work_id=a.work_id),s.state,s.outcome_status FROM attempts a JOIN admission_starts s ON s.work_id=a.work_id AND s.attempt=a.attempt WHERE a.work_id=?", [work.to_string()], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
        assert_eq!(result,("failed".into(),false,0,"settled".into(),400));
        let daily = accounting::daily(db, &chrono::Local::now().format("%Y-%m-%d").to_string())?;
        assert_eq!((daily.spent_micros,daily.reserved_micros,daily.unknown_calls),(0,0,0));
        squad_core::admission::restore_admission(db).unwrap();
        assert_eq!(db.query_row("SELECT COUNT(*) FROM attempts WHERE work_id=?",[work.to_string()],|r|r.get::<_,i64>(0))?,1);
        Ok(())
    }).unwrap();
    assert_eq!(f.fake.captured_bodies().await.len(), 1);
}
