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
