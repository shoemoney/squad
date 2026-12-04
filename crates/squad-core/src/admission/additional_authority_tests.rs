use super::*;

#[tokio::test]
async fn delayed_permit_rechecks_actual_today_before_sending_or_moving_yesterdays_hold() {
    let server = wiremock::MockServer::start().await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let today_date = chrono::Local::now().date_naive();
    let today = today_date.format("%Y-%m-%d").to_string();
    let yesterday = today_date
        .pred_opt()
        .unwrap()
        .format("%Y-%m-%d")
        .to_string();
    let mut db = database(true);
    let mut run = RunBudget::open(&mut db, "delayed", None).unwrap();
    let p = policy(1000);
    let request = AdmissionRequest::Job(job(&db, "job", &["one"]));
    let AdmissionDecision::NeedsApproval { review, .. } =
        decide_on_day(&mut db, &mut run, request, &p, None, &yesterday).unwrap()
    else {
        panic!("initial paid job needs exact review")
    };
    let token = review.accept(&db).unwrap();
    let request = AdmissionRequest::Job(job(&db, "job", &["one"]));
    assert!(matches!(
        decide_on_day(&mut db, &mut run, request, &p, Some(token), &yesterday).unwrap(),
        AdmissionDecision::Run(_)
    ));
    let request = AdmissionRequest::Invocation(call(&db, "job", "one"));
    let AdmissionDecision::Run(permit) =
        decide_on_day(&mut db, &mut run, request, &p, None, &yesterday).unwrap()
    else {
        panic!("funded invocation should commit yesterday")
    };
    db.execute(
        "INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES (?,1000,0,0)",
        [&today],
    )
    .unwrap();
    let before_old = squad_store::accounting::daily(&db, &yesterday).unwrap();
    let before_today = squad_store::accounting::daily(&db, &today).unwrap();
    assert_refused_before_send(
        permit.start_provider(
            &owner(&db, &p),
            &client,
            tokio_util::sync::CancellationToken::new(),
        ),
        Refusal::DailyLimitReached,
    )
    .await;
    let after_old = squad_store::accounting::daily(&db, &yesterday).unwrap();
    assert_eq!(
        (
            after_old.spent_micros,
            after_old.reserved_micros,
            after_old.unknown_calls
        ),
        (before_old.spent_micros, 0, before_old.unknown_calls),
        "the refused, definitely unsent prepared hold is released from yesterday"
    );
    assert_eq!(
        squad_store::accounting::daily(&db, &today).unwrap(),
        before_today
    );
    let start: (String, i64, String) = db
        .query_row("SELECT day,consumed,state FROM admission_starts", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .unwrap();
    assert_eq!(start, (yesterday, 0, "abandoned".into()));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[test]
fn invalid_or_consumed_approval_never_masks_caller_or_daily_refusal() {
    for approval_kind in ["invalid", "consumed"] {
        for hard_limit in ["caller", "daily"] {
            let mut db = database(true);
            let unit = call(&db, "seed", "one").quote().upper_bound_micros();
            let mut run = RunBudget::open(
                &mut db,
                "run",
                if hard_limit == "caller" {
                    Some(unit)
                } else {
                    None
                },
            )
            .unwrap();
            let p = policy(unit * 10);
            let request = AdmissionRequest::Job(job(&db, "seed", &["one"]));
            let AdmissionDecision::NeedsApproval { review, .. } =
                decide_admission(&mut db, &mut run, request, &p, None)
            else {
                panic!("seed must request approval")
            };
            let token = review.accept(&db).unwrap();
            let duplicate = lookup_approval(&db, token.receipt_id()).unwrap();
            let request = AdmissionRequest::Job(job(&db, "seed", &["one"]));
            assert!(matches!(
                decide_admission(&mut db, &mut run, request, &p, Some(token)),
                AdmissionDecision::Run(_)
            ));
            let stale = if approval_kind == "consumed" {
                duplicate
            } else {
                ApprovalToken {
                    id: "no-such-receipt".into(),
                }
            };
            let request = AdmissionRequest::Job(job(&db, "next", &["one"]));
            let constrained = policy(if hard_limit == "daily" {
                unit
            } else {
                unit * 10
            });
            let expected = if hard_limit == "caller" {
                Refusal::CallerCeilingExceeded
            } else {
                Refusal::DailyLimitReached
            };
            assert!(
                matches!(
                    decide_admission(&mut db, &mut run, request, &constrained, Some(stale)),
                    AdmissionDecision::Refuse(reason) if reason == expected
                ),
                "{approval_kind} approval with {hard_limit} limit"
            );
            assert_eq!(count(&db, "admission_jobs"), 1);
            assert_eq!(count(&db, "admission_starts"), 0);
            assert_eq!(
                squad_store::accounting::daily(&db, &day())
                    .unwrap()
                    .reserved_micros,
                unit as i64
            );
        }
    }
}

#[test]
fn accepted_free_review_is_not_a_hold_or_paid_consent_after_catalog_reprices() {
    for cap in [None, Some(0)] {
        let mut db = database(false);
        let mut run = RunBudget::open(&mut db, "run", cap).unwrap();
        let mut p = policy(1000);
        p.force_review = true;
        let request = AdmissionRequest::Job(job(&db, "job", &["one"]));
        let AdmissionDecision::NeedsApproval { review, .. } =
            decide_admission(&mut db, &mut run, request, &p, None)
        else {
            panic!("forced free preview must produce an exact review")
        };
        assert_eq!(review.quote().price_class(), PriceClass::Free);
        assert_eq!(review.quote().upper_bound_micros(), 0);
        let token = review.accept(&db).unwrap();
        let receipt = token.receipt_id().to_string();
        let stale_request = AdmissionRequest::Job(job(&db, "job", &["one"]));
        db.execute("UPDATE catalog SET pricing_json=?", [prices(true)])
            .unwrap();
        let outcome = decide_admission(&mut db, &mut run, stale_request, &p, Some(token));
        match (cap, outcome) {
            (None, AdmissionDecision::NeedsApproval { review, reason }) => {
                assert_eq!(reason, ApprovalReason::ChangedQuote);
                assert_eq!(review.quote().price_class(), PriceClass::Paid);
                assert!(review.quote().upper_bound_micros() > 0);
            }
            (Some(0), AdmissionDecision::Refuse(Refusal::CallerCeilingExceeded)) => (),
            (_, other) => {
                panic!("repriced free acceptance must not authorize paid start: {other:?}")
            }
        }
        assert_eq!(count(&db, "admission_jobs"), 0);
        assert_eq!(count(&db, "admission_starts"), 0);
        assert_eq!(run.remaining(&db).unwrap(), cap);
        assert_eq!(
            squad_store::accounting::daily(&db, &day())
                .unwrap()
                .reserved_micros,
            0
        );
        assert!(
            lookup_approval(&db, &receipt).is_ok(),
            "a refusal/review must not consume old authority"
        );
    }
}
