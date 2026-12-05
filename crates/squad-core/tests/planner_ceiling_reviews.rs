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
