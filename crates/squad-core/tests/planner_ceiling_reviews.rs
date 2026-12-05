#[path = "support/m6_room.rs"]
mod support;

use squad_protocol::*;
use support::Fixture;

const PLANNERS: [(ContestKind, &str); 11] = [
    (
        ContestKind::Probe,
        "@all $probe Requests stall after deploy; inspect logs and metrics.",
    ),
    (ContestKind::Grill, "@all Review this rollout plan."),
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

fn start(f: &Fixture, kind: ContestKind, text: &str) -> Request {
    let mut request = f.request(text);
    if kind == ContestKind::Grill {
        let Request::UserMessage { input, .. } = request else {
            panic!("expected an ordinary input for the explicit Grill plan");
        };
        return Request::GrillPlanPreview {
            input,
            plan: "Roll out to five percent, check error rates, then expand.".into(),
            participants: f
                .config
                .agents
                .iter()
                .take(3)
                .map(|agent| agent.nick.clone())
                .collect(),
            rounds: 1,
            focus: "Safe rollback".into(),
        };
    }
    if let Request::UserMessage { preconfirmed, .. } = &mut request {
        *preconfirmed = true;
    }
    request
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
        let room = f.open(OpenMode::OneShot).await;
        let quote = room.submit_commit_only(start(&f, kind, text)).await;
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
        let room = f.open(OpenMode::OneShot).await;
        let quote = room.submit_commit_only(start(&f, kind, text)).await;
        if let Some(plan) = review(&quote) {
            assert_eq!(plan.kind, kind);
            assert!(plan.estimate.estimated_usd < threshold);
            assert!(plan.estimate.reserved_usd > threshold);
            assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0, "{kind:?}");
            assert_eq!(
                f.scalar("SELECT COUNT(*) FROM admission_starts"),
                0,
                "{kind:?}"
            );
            assert!(f.fake.captured_bodies().await.is_empty(), "{kind:?}");
        } else {
            failures.push(format!("{kind:?}: estimate {estimate}, threshold {threshold}, ceiling {ceiling}, outcome {quote:?}"));
        }
        room.shutdown().await.unwrap();
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
