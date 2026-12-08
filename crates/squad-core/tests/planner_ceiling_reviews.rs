#[path = "support/m6_room.rs"]
mod support;

use squad_protocol::*;
use support::Fixture;

const PLANNERS: [(ContestKind, &str); 11] = [
    (
        ContestKind::Probe,
        "@all $probe Requests stall after deploy; inspect logs and metrics.",
    ),
    (ContestKind::Grill, "@member0 @member1 @member2 $grill"),
    (
        ContestKind::Survey,
        "@all $survey Which checks improve reliability?",
    ),
    (
        ContestKind::Forecast,
        "@all $forecast Will the release ship by 2027-12-31?",
    ),
    (
        ContestKind::Rank,
        "@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons",
    ),
    (
        ContestKind::Negotiate,
        "@all $negotiate Reliable delivery; fallback has shipping limits -- Supplier needs cash",
    ),
    (
        ContestKind::Decide,
        "@all $decide Select service\n--\nBuild\nBuy",
    ),
    (
        ContestKind::Trace,
        "@all $trace Retention\n--\nRecords are retained for thirty days. Backups are deleted every day.",
    ),
    (
        ContestKind::Tune,
        "$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers",
    ),
    (
        ContestKind::Debugging,
        "@all $debug Network requests fail intermittently.",
    ),
    (
        ContestKind::Readback,
        "@all $readback The service retains records. The operator deletes backups. The client retries requests.",
    ),
];

fn start(f: &Fixture, text: &str) -> Request {
    let mut request = f.request(text);
    if let Request::UserMessage { preconfirmed, .. } = &mut request {
        *preconfirmed = true;
    }
    request
}

async fn submit(
    f: &Fixture,
    room: &squad_core::room::RoomHandle,
    kind: ContestKind,
    text: &str,
) -> RequestResult {
    if kind == ContestKind::Grill {
        f.fake
            .completions(vec![support::fake_openrouter::streaming(
                "Roll out to five percent, check error rates, then expand.",
                "stop",
            )])
            .await;
        let seed = room
            .submit(f.request("@member0 Draft a rollout plan"))
            .await;
        assert!(matches!(seed, RequestResult::Accepted { .. }), "{seed:?}");
        f.finals(1).await;
        let mut context = parser::ParseContext {
            roster: f
                .config
                .agents
                .iter()
                .map(|agent| agent.nick.clone())
                .collect(),
            ..Default::default()
        };
        for event in room.page_events(None, 100).await.unwrap() {
            let EnvelopePayload::MessageFinal(reply) = event.content else {
                continue;
            };
            context.records.push(parser::RecordSummary {
                event_id: event.base.id,
                seq: event.commit.seq,
                message_id: Some(reply.completed.generation.message_id),
                author: event.base.sender,
                recipients: event.base.recipients,
                kind: Text::diagnostic("message.final"),
                content: reply.content,
                in_reply_to_message_id: Some(reply.in_reply_to_message_id),
                contest_id: None,
                case_id: None,
                plan_event_id: None,
                grid_event_id: None,
                state_version: None,
                eligible: true,
                superseded: false,
                cell_ids: vec![],
            });
        }
        let meta = parser::SubmissionMeta::default();
        let request = Request::from_parsed_with_context(
            EventId::new(),
            parse(text, &meta, &context).unwrap(),
            &meta,
            &context,
            true,
        )
        .unwrap();
        room.submit(request).await
    } else {
        room.submit_commit_only(start(f, text)).await
    }
}

fn mode(kind: ContestKind) -> OpenMode {
    if kind == ContestKind::Grill {
        OpenMode::Interactive
    } else {
        OpenMode::OneShot
    }
}

fn review(outcome: &RequestResult) -> Option<&ContestPreflight> {
    match outcome {
        RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(plan),
            ..
        } => Some(plan),
        _ => None,
    }
}

#[tokio::test]
async fn case_planners_review_the_worst_case_when_the_forecast_fits() {
    let mut failures = Vec::new();
    for (kind, text) in PLANNERS {
        let mut f = Fixture::with_roster(4).await;
        f.config.budget.daily_max_usd = 100.0;
        f.config.budget.debate_confirm_usd = 0.0;
        let room = f.open(mode(kind)).await;
        let quote = submit(&f, &room, kind, text).await;
        let Some(plan) = review(&quote) else {
            failures.push(format!("{kind:?}: could not get baseline review {quote:?}"));
            room.shutdown().await.unwrap();
            continue;
        };
        assert_eq!(plan.kind, kind);
        let estimate = plan.estimate.estimated_usd;
        let ceiling = plan.estimate.reserved_usd;
        let threshold = (estimate + ceiling) / 2.0;
        assert!(
            0.0 < estimate && estimate < threshold && threshold < ceiling,
            "{kind:?}: {plan:?}"
        );
        room.shutdown().await.unwrap();

        let mut f = Fixture::with_roster(4).await;
        f.config.budget.daily_max_usd = 100.0;
        f.config.budget.debate_confirm_usd = threshold;
        let room = f.open(mode(kind)).await;
        let quote = submit(&f, &room, kind, text).await;
        if let Some(plan) = review(&quote) {
            assert_eq!(plan.kind, kind);
            assert!(plan.estimate.estimated_usd < threshold);
            assert!(plan.estimate.reserved_usd > threshold);
            assert_eq!(
                f.scalar("SELECT COUNT(*) FROM work WHERE contest_id IS NOT NULL"),
                0,
                "{kind:?}"
            );
            assert_eq!(
                f.scalar("SELECT COUNT(*) FROM admission_starts WHERE generation_work_id IN (SELECT work_id FROM work WHERE contest_id IS NOT NULL)"),
                0,
                "{kind:?}"
            );
            assert_eq!(
                f.scalar("SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily"),
                0,
                "{kind:?}"
            );
            assert_eq!(
                f.fake.captured_bodies().await.len(),
                usize::from(kind == ContestKind::Grill),
                "{kind:?}"
            );
        } else {
            failures.push(format!("{kind:?}: estimate {estimate}, threshold {threshold}, ceiling {ceiling}, outcome {quote:?}"));
        }
        room.shutdown().await.unwrap();
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[tokio::test]
async fn crosscheck_and_rolling_tournament_stop_paid_starts_after_approved_ceiling_overbill() {
    for (kind, brief) in [
        (
            ContestKind::Crosscheck,
            "@all $crosscheck Maintain service.\n--\nKeep service available.",
        ),
        (
            ContestKind::Tournament,
            "@all $tournament Maintain service.",
        ),
    ] {
        let mut f = Fixture::with_roster(4).await;
        f.config.budget.debate_confirm_usd = 0.0;
        f.config.budget.daily_max_usd = 100.0;
        let calls = std::sync::atomic::AtomicUsize::new(0);
        wiremock::Mock::given(wiremock::matchers::method("POST"))
            .and(wiremock::matchers::path("/api/v1/chat/completions"))
            .respond_with(move |request: &wiremock::Request| {
                let index = calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
                let id = if index == 0 {
                    "review9-overbill".into()
                } else {
                    format!("review9-peer-{index}")
                };
                let body = support::fake_openrouter::stream_body_chunked_with_identity(
                    "Keep service available with a staged rollout.",
                    "stop",
                    1024,
                    &id,
                    body["model"].as_str().unwrap(),
                );
                let body = if index == 0 {
                    let overbill = body.replace("\"cost\":0.000045", "\"cost\":50.0");
                    assert!(overbill.contains("\"cost\":50.0"));
                    overbill
                } else {
                    body
                };
                support::fake_openrouter::raw_sse(body)
            })
            .mount(&f.fake.server)
            .await;
        let room = f.open(OpenMode::Interactive).await;
        let preview = room.submit(f.request(brief)).await;
        let plan = review(&preview).unwrap_or_else(|| panic!("{kind:?}: {preview:?}"));
        let ceiling = plan.settings["worstCaseUsd"]
            .as_f64()
            .unwrap_or(plan.estimate.reserved_usd);
        assert!(ceiling > 0.0 && ceiling < 50.0, "{plan:?}");
        let bound = squad_store::accounting::reported_micros(ceiling).unwrap();
        assert!(f.fake.captured_bodies().await.is_empty());
        let result = room
            .submit(Request::ContestConfirm {
                request_id: EventId::new(),
                contest_id: plan.contest_id,
                plan_id: plan.plan_id,
            })
            .await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        assert_eq!(f.scalar("SELECT json_extract(plan_json,'$.base.settings.remainingBudgetCapMicros') FROM contests"), bound, "{kind:?}");
        f.wait(|| f.scalar("SELECT COUNT(*) FROM contest_private_maps WHERE scope_key='billing.approval.exceeded'") == 1).await;
        assert_eq!(f.scalar("SELECT json_extract(map_json,'$.approvedMicros') FROM contest_private_maps WHERE scope_key='billing.approval.exceeded'"), bound);
        assert_eq!(f.scalar("SELECT settled_cost_micros FROM admission_starts WHERE provider_request_id='review9-overbill'"), 50_000_000);
        let sent = f.scalar("SELECT COUNT(*) FROM admission_starts WHERE sent_at IS NOT NULL");
        f.wait(|| f.scalar("SELECT COUNT(*) FROM contests WHERE active=0") == 1)
            .await;
        room.shutdown().await.unwrap();
        assert_eq!(
            f.scalar("SELECT COUNT(*) FROM admission_starts WHERE sent_at IS NOT NULL"),
            sent
        );
        assert_eq!(f.fake.captured_bodies().await.len(), sent as usize);
        assert_eq!(
            f.scalar(
                "SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE attempt IS NULL"
            ),
            0
        );
    }
}

#[tokio::test]
async fn crosscheck_whole_contest_receipt_is_read_only_and_pins_the_exact_cap() {
    let f = Fixture::with_roster(4).await;
    let room = f.open(OpenMode::OneShot).await;
    let Request::UserMessage { input, parsed, .. } =
        f.request("@all $crosscheck Maintain service.\n--\nKeep service available.")
    else {
        panic!("expected Crosscheck input");
    };
    let preview = Request::ContestPreview {
        input,
        parsed,
        material: "Maintain service and keep it available.".into(),
        focus: None,
    };
    let quote = room.quote_contest(preview, None).await.unwrap();
    assert_eq!(quote.kind, ContestKind::Crosscheck);
    assert!(quote.maximum_micros > 0);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM contests"), 0);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM admission_starts"), 0);
    assert!(f.fake.captured_bodies().await.is_empty());
    let accepted = room.confirm_contest_quote(quote.receipt_id).await;
    assert!(
        matches!(accepted, RequestResult::Accepted { .. }),
        "{accepted:?}"
    );
    assert_eq!(
        f.scalar("SELECT json_extract(plan_json,'$.base.settings.remainingBudgetCapMicros') FROM contests"),
        quote.maximum_micros as i64,
    );
    assert!(matches!(
        room.confirm_contest_quote(quote.receipt_id).await,
        RequestResult::Rejected { .. }
    ));
    room.shutdown().await.unwrap();
}
