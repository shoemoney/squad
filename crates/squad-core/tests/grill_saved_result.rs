use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;

#[test]
fn saved_grill_opens_with_the_final_plan_even_when_appendix_heading_is_empty() {
    let source = "# Squad transcript\n\n## me · 01900000-0000-7000-8000-000000000001\n\nOriginal brief.\n\n## Notice\n\nWaiting for replies.\n\n## Plan v1 · round 0\n\nInitial plan.\n\n## FINAL PLAN v2 · 01900000-0000-7000-8000-000000000002\n\nFinal plan with backpressure.\n\n## Complete attributed question-and-answer appendix\n\n## @beta · question 1\n\nHow do bursts stay bounded?\n\n## Answer\n\nReject excess work.\n\n## Plan changes\n\nAdd backpressure.\n\n## Grill round 1 · complete\n\nrounds_complete\n";
    let saved = result::render(
        source,
        ContestKind::Grill,
        &ResultMeta {
            label: "Grill".into(),
            scope: "grill".into(),
            topic: "Bounded jobs".into(),
            ..Default::default()
        },
    );
    assert!(saved.starts_with("# Grill: `\"Bounded jobs\"`\n"));
    let (main, appendix) = saved.split_once(result::APPENDIX_HEADING).unwrap();
    assert!(main.contains("Final plan with backpressure."));
    assert!(main.contains("1 attributed question"));
    for excluded in [
        "Original brief.",
        "Waiting for replies.",
        "rounds_complete",
        "01900000",
    ] {
        assert!(
            !main.contains(excluded),
            "main result leaks {excluded}: {main}"
        );
    }
    assert!(main.contains("Earlier plan version") && main.contains("Initial plan."));
    assert!(main.contains("Untested model procedure"));
    assert!(main.contains("How do bursts stay bounded?"));
    assert!(!appendix.contains("How do bursts"));
    assert!(main.contains("Reject excess work."));
}

#[test]
fn zero_question_grill_still_saves_its_final_plan() {
    let saved = result::render(
        "## FINAL PLAN v1\n\nPlan retained after everyone passed.\n\n## Complete attributed question-and-answer appendix\n",
        ContestKind::Grill,
        &ResultMeta::default(),
    );
    let main = saved.split(result::APPENDIX_HEADING).next().unwrap();
    assert!(main.contains("Plan retained after everyone passed."));
    assert!(main.contains("0 attributed questions"));
}

#[test]
fn unusable_grill_questions_are_reported_even_without_failed_work_events() {
    use squad_core::export::{ExportSnapshot, render};
    use squad_protocol::*;
    for (reason, words) in [
        (GrillPassReason::Error, "returned an unusable reply"),
        (
            GrillPassReason::Timeout,
            "did not reply before the time limit",
        ),
    ] {
        let contest = ContestId::new();
        let payload = serde_json::to_value(GrillPass {
            contest_id: contest,
            round: 1,
            turn: 1,
            griller: "bob".parse().unwrap(),
            reason,
        })
        .unwrap();
        let event: CommittedEnvelope = serde_json::from_value(serde_json::json!({"version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),"sender":"system","recipients":["me"],"createdAt":"2026-12-02T00:00:00Z","seq":"1","acceptedAt":"2026-12-02T00:00:00Z","commitIndex":0,"commitSize":1,"kind":"grill.pass","payload":payload})).unwrap();
        let source = render(
            &ExportSnapshot {
                events: vec![event],
                ..Default::default()
            },
            ExportScope::Grill,
            Some(contest),
        )
        .unwrap();
        let saved = result::render(
            &source,
            ContestKind::Grill,
            &ResultMeta {
                label: "Grill".into(),
                scope: "grill".into(),
                partial: true,
                ..Default::default()
            },
        );
        let summary = saved.split("\n\n").nth(1).unwrap().replace('\n', " ");
        assert!(
            summary.contains(&format!("bob {words}")) && summary.contains("did not contribute"),
            "{saved}"
        );
        assert_eq!(saved.matches(words).count(), 1);
    }
}
