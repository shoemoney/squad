use squad_core::orchestrator::{rank, tune};
use std::collections::BTreeMap;

#[test]
fn damaged_rank_designs_and_tallies_return_diagnostics() {
    let members = ["a".parse().unwrap(), "b".parse().unwrap()];
    for n in [0, 1, 2, 41, usize::MAX] {
        assert!(
            rank::try_design(n, &members, 0)
                .unwrap_err()
                .to_string()
                .contains("Rank")
        );
    }
    assert!(rank::try_design(3, &[], 0).is_err());
    assert!(rank::try_design(3, &[members[0].clone(), members[0].clone()], 0).is_err());
    for wins in [
        vec![],
        vec![vec![]],
        vec![vec![0, 1], vec![0]],
        vec![vec![u32::MAX; 2]; 2],
    ] {
        assert!(
            rank::try_fit(&wins, &[])
                .unwrap_err()
                .to_string()
                .contains("Rank")
        );
    }
    let pair = squad_protocol::rank::RankPair {
        pair_id: "P1".into(),
        left: usize::MAX,
        right: 0,
    };
    assert!(rank::try_fit(&vec![vec![0; 2]; 2], &[pair]).is_err());
    let setup = squad_protocol::rank::RankSetup {
        criterion: "Impact".into(),
        items: vec![],
        participants: vec![],
        pairs: vec![],
        votes_per_pair: 0,
        deal: BTreeMap::new(),
        models: BTreeMap::new(),
        prompt_refs: BTreeMap::new(),
        room_words: 0,
    };
    assert!(
        rank::try_aggregate(&setup, &BTreeMap::new())
            .unwrap_err()
            .to_string()
            .contains("Rank")
    );
}

#[test]
fn damaged_tune_rotation_and_score_maps_return_diagnostics() {
    let empty = BTreeMap::new();
    assert!(
        tune::mutators(&[], 1)
            .unwrap_err()
            .to_string()
            .contains("Tune")
    );
    assert!(tune::mutators(&["a".parse().unwrap()], 0).is_err());
    assert!(tune::final_pick("baseline", &[], &empty).is_err());
    assert!(tune::promotion(&[], 1, "baseline", &empty, "seed").is_err());
    let scores = BTreeMap::from([("baseline".into(), 0.5)]);
    assert!(tune::final_pick("baseline", &["missing".into()], &scores).is_err());
}

#[test]
fn oversized_identity_patterns_withhold_text_instead_of_panicking() {
    let tokens = vec!["a".repeat(11_000_000)];
    assert_eq!(
        squad_core::orchestrator::blind::redact("private source", &tokens),
        "[redacted]"
    );
    assert_eq!(
        squad_core::orchestrator::crosscheck_redaction::redact("private source", &tokens),
        "[redacted]"
    );
}

proptest::proptest! {
    #[test]
    fn unicode_quote_restoration_never_slices_inside_a_character(source in ".{0,512}", quote in ".{0,128}") {
        let _ = squad_core::orchestrator::readback::original_passage(&quote,&source,&["member".into()]);
        let _ = squad_core::orchestrator::debugging::blind(&source,&["member".into()]);
    }
}

#[test]
fn call_count_overflow_saturates_without_large_loops() {
    use squad_core::orchestrator as o;
    for m in [0, 1, 12, u32::MAX] {
        for r in [0, 1, 10, u32::MAX] {
            let _ = o::readback::call_bounds(m, r);
            let _ = o::debugging::call_bounds(m, r);
        }
        let _ = o::decide::counts(m, true);
        let _ = o::rank::call_bounds(m);
        let _ = o::trace::call_bounds(m);
        let _ = o::bass_ackwards_prd::calls(m, true);
        let _ = o::tournament::call_counts(m);
    }
    assert_eq!(o::tournament::call_counts(u32::MAX), (u32::MAX, u32::MAX));
    assert_eq!(o::decide::counts(u32::MAX, true), (u32::MAX, u32::MAX));
}

proptest::proptest! {
    #[test]
    fn unicode_human_answers_return_errors_without_partial_mutation(text in ".{0,512}") {
        let mut pending = squad_protocol::parser::PendingHuman {
            contest_id: squad_protocol::ContestId::new(), kind: squad_protocol::ContestKind::Readback,
            state_version:1, step_id:squad_protocol::StepId::new(), prompt:"Choose".into(),
            items:vec!["Entry".into()],choices:vec![vec!["A".into(),"B".into()]],
            outcome_labels:vec![],answers:BTreeMap::new(),
        };
        let before = pending.answers.clone();
        if let Err(error) = squad_core::orchestrator::human::apply(&mut pending,&text) {
            proptest::prop_assert!(!error.message.is_empty());
            proptest::prop_assert_eq!(pending.answers,before);
        }
    }
}

#[test]
fn damaged_prd_replay_returns_errors() {
    use squad_core::orchestrator::bass_ackwards_prd as prd;
    use squad_protocol::bass_ackwards_prd::*;
    let nick = "a".parse().unwrap();
    assert!(prd::lens(&[], &nick).is_err());
    assert!(prd::readback(&[], &nick, 1).is_err());
    assert!(prd::readback(std::slice::from_ref(&nick), &nick, 0).is_err());
    let grouping = BassAckwardsPrdGrouping { groups: vec![] };
    for value in [
        serde_json::Value::Null,
        serde_json::json!({}),
        serde_json::json!("bad"),
    ] {
        assert!(
            prd::freeze(&grouping, &value)
                .unwrap_err()
                .to_string()
                .contains("bass_ackwards_prd")
        );
    }
}

#[test]
fn reordered_export_headings_preserve_evidence_without_panicking() {
    use squad_core::export::result::{ResultMeta, render};
    use squad_protocol::ContestKind::*;
    let examples = [
        (Forecast, "# forecast.frame\n\nPooled probability: 50%\n"),
        (
            Decide,
            "# Committed proposals and tally inputs\n\nWinner: A\n",
        ),
        (
            Trace,
            "# Numbered source packet\n\nevidence\n\n# BRIEF\n\nclaim\n",
        ),
        (BassAckwardsPrd, "# Appendix\n\nevidence\n"),
    ];
    for (kind, text) in examples {
        let rendered = render(text, kind, &ResultMeta::default());
        assert!(!rendered.is_empty());
        assert!(
            rendered.contains("evidence")
                || rendered.contains("Winner")
                || rendered.contains("Pooled")
        );
    }
}

proptest::proptest! {
    #[test]
    fn malformed_exports_and_unicode_never_panic(
        headings in proptest::collection::vec(proptest::sample::select(vec![
            "BRIEF", "Numbered source packet", "Appendix", "Full contest record",
            "forecast.frame", "Committed proposals and tally inputs", "PLAYBOOK",
            "Claim ledger", "Diagnostic tree", "Survey claim map", "Ballot label maps",
        ]), 0..10),
        body in ".{0,128}",
    ) {
        use squad_protocol::ContestKind::*;
        let text = headings.iter().map(|h| format!("# {h}\n\n{body}\n\n")).collect::<String>();
        for kind in [Tune,BassAckwardsPrd,Forge,Forecast,Decide,Negotiate,BlowItUp,NegativeNancy,
                     Readback,Debugging,Trace,Rank,Debate,Tournament,Grill,Census,Crosscheck,Survey,Probe] {
            let rendered = squad_core::export::result::render(&text,kind,&Default::default());
            proptest::prop_assert!(!rendered.is_empty());
        }
    }
}

#[test]
fn empty_error_messages_still_reach_the_failure_payload() {
    for message in ["", " ", "\n\t", "Provider refused"] {
        let payload =
            squad_core::router::error(squad_protocol::ErrorCode::INVALID_REFERENCE, message);
        assert!(!payload.text.as_str().trim().is_empty());
        assert!(payload.recovery.is_some());
    }
    assert!(squad_protocol::Text::new("").is_err());
}

#[test]
fn corrupted_forge_ballots_and_tie_maps_return_errors() {
    use squad_core::orchestrator::forge::tally;
    use squad_protocol::{forge::*, *};
    let a: MemberNick = "a".parse().unwrap();
    let b: MemberNick = "b".parse().unwrap();
    let c: MemberNick = "c".parse().unwrap();
    let drafts = [a.clone(), b.clone(), c.clone()]
        .into_iter()
        .map(|n| {
            (
                n,
                ForgeDraft {
                    body: "Draft".into(),
                },
            )
        })
        .collect::<BTreeMap<_, _>>();
    let ties = [a.clone(), b.clone(), c.clone()]
        .into_iter()
        .map(|n| (n, "tie".into()))
        .collect::<BTreeMap<_, _>>();
    assert!(
        tally(&BTreeMap::new(), &[], &ties)
            .unwrap_err()
            .to_string()
            .contains("Forge")
    );
    assert!(tally(&drafts, &[], &BTreeMap::new()).is_err());
    for ranking in [
        vec![],
        vec!["B".into()],
        vec!["B".into(), "missing".into()],
        vec!["B".into(), "B".into()],
    ] {
        let ballot = (
            a.clone(),
            ForgeBallot {
                ranking,
                notes: vec![],
            },
            BTreeMap::from([("B".into(), b.clone()), ("C".into(), c.clone())]),
        );
        assert!(
            tally(&drafts, &[ballot], &ties)
                .unwrap_err()
                .to_string()
                .contains("Forge")
        );
    }
}

#[test]
fn corrupted_trace_projection_shapes_return_errors() {
    use squad_core::orchestrator::trace::{blind_input, provider_projection};
    use squad_protocol::WorkKind;
    for value in [
        serde_json::Value::Null,
        serde_json::json!("wrong shape"),
        serde_json::json!([]),
        serde_json::json!({"claims":[null]}),
        serde_json::json!({"claims":[{"quotes":"wrong"}]}),
        serde_json::json!({"ledger":{"claims":[null]}}),
        serde_json::json!({"extractions":{"Reader 1":false}}),
        serde_json::json!({"extractions":{"Reader 1":{"claims":[42]}}}),
    ] {
        for kind in [WorkKind::TraceVerify, WorkKind::TraceAssemble] {
            let error = provider_projection(&kind, &value).unwrap_err();
            assert!(error.to_string().to_lowercase().contains("trace"));
        }
        let error = blind_input(value, &[]).unwrap_err();
        assert!(error.to_string().to_lowercase().contains("trace"));
    }
}

#[test]
fn census_lens_rotation_handles_zero_and_hostile_indices() {
    for pass in [0, 1, 2, u8::MAX] {
        for index in [0, 1, usize::MAX - 1, usize::MAX] {
            assert!(!squad_core::orchestrator::census::lens(index, pass).is_empty());
        }
    }
}

#[test]
fn grill_work_rejects_corrupt_griller_turns() {
    use squad_protocol::{ContestId, EventId, GrillState, GrillStatus, StepId};
    let mut state = GrillState {
        contest_id: ContestId::new(),
        state: GrillStatus::Questioning,
        state_version: 1,
        round: 1,
        total_rounds: 1,
        leader: "leader".parse().unwrap(),
        griller_order: vec![],
        turn: 0,
        plan_version: 1,
        questions_asked: 0,
        passed: 0,
        terminal_reason: None,
    };
    for turn in [0, 1, u32::MAX] {
        state.turn = turn;
        assert!(
            squad_core::router::grill::work(&state, StepId::new(), EventId::new(), "v1", "hash")
                .is_err()
        );
    }
    state.griller_order.push("griller".parse().unwrap());
    state.turn = 0;
    assert!(
        squad_core::router::grill::work(&state, StepId::new(), EventId::new(), "v1", "hash")
            .is_ok()
    );
}
