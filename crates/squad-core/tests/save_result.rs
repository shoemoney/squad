//! The shareable `/save` rendering, on hand-written exports with the shapes the
//! real exporters produce (the end-to-end goldens live in squad-cli).
use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;

#[test]
fn accepted_champion_text_is_not_reclassified_at_export() {
    let previous = "Deliver a milestone with acceptance criteria and verification. ".repeat(100);
    let answer = format!(
        "Received. I will revise the plan when the next prompt arrives. {}",
        "I have noted the critiques. ".repeat(30)
    );
    let source = format!(
        "# Tournament\n\n## Round 1 · replay 0 · alice · attempt 1\n\n{previous}\n\n## Accepted ranking · round 1 · replay 0\n\n1. alice\n\n## Round 2 · replay 0 · alice · attempt 1\n\n{answer}\n\n## Accepted ranking · round 2 · replay 0\n\n1. alice\n\n## Champion: alice · trophies 1\n\n1. alice\n2. bob\n"
    );
    let saved = result::render(&source, ContestKind::Tournament, &ResultMeta::default());
    assert!(
        !saved.contains("Champion's final answer: Did not answer:"),
        "{saved}"
    );
    assert!(
        saved.contains(answer.trim_end()),
        "the original text must remain: {saved}"
    );
}

#[test]
fn captured_sixty_six_crosscheck_gaps_stay_in_the_summary() {
    let mut source = String::from(
        "# Crosscheck\n\n## Ruling\n\n- C0 · gap: Sparse ruling\n\n## Coverage ledger\n\n",
    );
    for number in 0..66 {
        source.push_str(&format!(
            "- C{number} · gap: No recovery path\n  Proposed fix: Verify restart\n"
        ));
    }
    source.push_str("\nClean audit: true\n");
    let saved = result::render(&source, ContestKind::Crosscheck, &ResultMeta::default());
    assert!(
        result::outcome_summary(&saved).unwrap().contains("66 gaps"),
        "{saved}"
    );
    assert!(!saved.contains("0 findings remain"));
}

#[test]
fn captured_launch_answer_is_complete_in_summary_or_full_result() {
    let source = "## Round 1 · replay 0 · alpha · attempt 1\n\n**Answer**\n> Keep the complete plan through launch.\n\n## Accepted ranking · round 1 · replay 0\n\n1. alpha\n\n## Champion: alpha · trophies 1\n\n1. alpha\n";
    let saved = result::render(source, ContestKind::Tournament, &ResultMeta::default());
    assert!(saved.contains("Keep the complete plan through launch."));
    let summary = result::outcome_summary(&saved).unwrap();
    assert!(!summary.contains("launc…") && !summary.contains("launc..."));
    assert!(
        summary.contains("through launch.")
            || summary.contains("complete champion answer follows below")
    );
}

#[test]
fn nancy_evidence_uses_stage_and_round_rather_than_serialization_order() {
    let source = "Reasons this will fail\n\nOne risk remains.\n\n### high · R1 · Missing proof · 2 members · survived\n\n- @beta, after revision round 2: Latest observed qualification.\n- @alpha, before revision round 5: Old original-plan evidence.\n- @alpha, after revision round 1: Earlier revised-plan evidence.\n\nREVISED PLAN\n\nUse a queue.\n\nWhat the author proposes to address\n- R1 · rejected: Needs proof.\n\n## Target snapshot\nOriginal plan\n";
    let saved = result::render(source, ContestKind::NegativeNancy, &ResultMeta::default());
    assert!(saved.contains("Latest observed qualification."));
    assert!(saved.contains("Latest evidence: after revision round 2."));
    let (current, history) = saved.split_once("## Supporting evidence").unwrap();
    assert!(current.contains("Latest observed qualification."));
    assert!(current.contains("Latest evidence: after revision round 2."));
    assert!(!current.contains("Old original-plan evidence."));
    assert!(!current.contains("Earlier revised-plan evidence."));
    assert!(history.contains("Evidence from @alpha, before revision round 5:"));
    assert!(history.contains("Old original-plan evidence."));
    assert!(history.contains("Evidence from @alpha, after revision round 1:"));
    assert!(history.contains("Earlier revised-plan evidence."));
}

#[test]
fn committed_takeover_keeps_its_stage_and_excludes_another_run() {
    use squad_protocol::*;
    let directory = tempfile::tempdir().unwrap();
    let store = squad_store::Store::open(directory.path().join("room.db")).unwrap();
    let contest = ContestId::new();
    let other = ContestId::new();
    let request = EventId::new();
    let notice = "alpha could not answer. beta is answering instead.";
    let events = store
        .commit(
            request,
            "fixture".into(),
            "takeover".into(),
            move |tx, group| {
                for payload in [
                    EnvelopePayload::ReadbackState(readback::ReadbackState {
                        contest_id: contest,
                        state_version: 1,
                        state: readback::ReadbackStatus::Interpreting,
                        step_id: None,
                        round: 1,
                        artifact_event_ids: vec![],
                        terminal_reason: None,
                    }),
                    EnvelopePayload::SystemNotice(SystemNotice {
                        code: Text::new("MODEL_FAILOVER").unwrap(),
                        text: Text::new(notice).unwrap(),
                        work_id: Some(WorkId::new()),
                        debate_id: None,
                        case_id: None,
                        contest_id: Some(contest),
                    }),
                    EnvelopePayload::SystemNotice(SystemNotice {
                        code: Text::new("MODEL_FAILOVER").unwrap(),
                        text: Text::new("gamma could not answer. delta is answering instead.")
                            .unwrap(),
                        work_id: Some(WorkId::new()),
                        debate_id: None,
                        case_id: None,
                        contest_id: Some(other),
                    }),
                ] {
                    group.push(
                        tx,
                        squad_core::router::envelope(
                            request,
                            Actor::System,
                            vec![Recipient::Me],
                            payload,
                        ),
                    )?;
                }
                Ok(group.accepted(request))
            },
        )
        .unwrap()
        .events;
    let meta = result::metadata(
        &events,
        contest,
        ContestKind::Readback,
        "A service spec",
        false,
    );
    assert_eq!(meta.contributor_changes.len(), 1);
    let saved = result::render(
        include_str!("fixtures/results/readback.healthy.md"),
        ContestKind::Readback,
        &meta,
    );
    let (body, details) = saved.split_once(result::APPENDIX_HEADING).unwrap();
    for section in [body, details] {
        assert!(section.contains("readback — interpreting"), "{section}");
        assert!(section.contains(notice), "{section}");
        assert!(
            !section.contains("gamma") && !section.contains("delta"),
            "{section}"
        );
    }
}

#[test]
fn ledger_d17_leaf_only_probe_never_offers_discarded_checks() {
    let full = "# PROBE\n\n## Decision tree\n\n### Step 1\n\nRemaining possibilities:\n- Loose connection\n- Regulator vibration\n\nReassess the brief.\n\n### Dropped check Observe light\n\nNo separating power.\n";
    let saved = result::render(full, ContestKind::Probe, &Default::default());
    assert!(
        saved
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("No discriminating check survived"),
        "{saved}"
    );
    assert!(saved.contains("revise the diagnostic brief") && saved.contains("new Probe"));
    assert!(!saved.contains("Follow its checks"));
}

#[test]
fn ledger_d14_accepted_survey_revote_is_not_a_noncontributor() {
    let full = "# Survey\n\nQuestion\n\n### Second ballot · @alpha\n\n- The cache is bounded: agree\n\n### Call failure details · alpha · attempt 1\n\nRate limited in first vote.\n";
    let saved = result::render(full, ContestKind::Survey, &Default::default());
    assert!(saved.contains("accepted second ballot"), "{saved}");
    assert!(
        !saved.contains("alpha did not contribute")
            && !saved.contains("alpha was rate limited; that reply did not contribute"),
        "{saved}"
    );
}
