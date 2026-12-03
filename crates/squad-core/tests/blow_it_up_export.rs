use squad_core::export::{self, ExportSnapshot};
use squad_protocol::blow_it_up::*;
use squad_protocol::*;
#[test]
fn report_discloses_unchallenged_additions_and_skipped_members() {
    let r = BlowItUpReport {
        provenance: vec![],
        participant_judge: None,
        unruled: false,
        attack_answers: None,
        challenge_answers: None,
        participants: None,
        findings: vec![],
        killed: vec![],
        additions: vec![],
        unchallenged: vec!["v1".parse().unwrap()],
        skipped: vec![SkippedMember {
            member: "alpha".parse().unwrap(),
            step: "challenge".into(),
        }],
    };
    let text = export::blow_it_up::report_text(&r, true);
    for needle in [
        "BLOW IT UP",
        "WHAT SURVIVED",
        "false-positive filter did not run",
        "Skipped @alpha",
        "does not establish safety",
        "Killed appendix",
    ] {
        assert!(text.contains(needle), "{text}");
    }
    assert!(export::blow_it_up::render(&ExportSnapshot::default(), ContestId::new()).is_err());
}
#[test]
fn killed_appendix_is_collapsed_by_default_and_contains_quotes_when_expanded() {
    let vector = PooledVector {
        vector_id: "v1".parse().unwrap(),
        title: "Already protected".parse().unwrap(),
        target_quote: "All writes are authenticated.".parse().unwrap(),
        exploit: "Unprotected writes".parse().unwrap(),
        severity: Severity::High,
        likelihood: Likelihood::Likely,
        blast_radius: "All data".parse().unwrap(),
        addition: false,
    };
    let r = BlowItUpReport {
        provenance: vec![],
        participant_judge: None,
        unruled: false,
        attack_answers: None,
        challenge_answers: None,
        participants: None,
        findings: vec![],
        killed: vec![KilledVector {
            vector,
            tally: VectorTally {
                vector_id: "v1".parse().unwrap(),
                accepted: 3,
                false_positive: 2,
                weak: 0,
                status: VectorStatus::Killed,
            },
            defeating_quotes: vec!["All writes are authenticated.".parse().unwrap()],
            judge_note: Some("Check bypasses separately".parse().unwrap()),
        }],
        additions: vec![],
        unchallenged: vec![],
        skipped: vec![],
    };
    assert!(!export::blow_it_up::report_text(&r, false).contains("Defeating quote"));
    let text = export::blow_it_up::report_text(&r, true);
    assert!(text.contains("False positive: 2 of 3 accepted votes; weak votes: 0"));
    assert!(!text.contains("false_positive"));
    assert!(text.contains("All writes are authenticated."));
    assert!(text.contains("Check bypasses separately"));
}

#[test]
fn unchallenged_vectors_use_their_titles_instead_of_internal_ids() {
    let id = uuid::Uuid::now_v7().to_string();
    let vector = PooledVector {
        vector_id: id.parse().unwrap(),
        title: "Unbounded queue overload".parse().unwrap(),
        target_quote: "Accept every request".parse().unwrap(),
        exploit: "Exhaust memory".parse().unwrap(),
        severity: Severity::High,
        likelihood: Likelihood::Likely,
        blast_radius: "All requests".parse().unwrap(),
        addition: false,
    };
    let pool = BlowItUpPool {
        vectors: vec![vector],
        provenance: vec![VectorProvenance {
            vector_id: id.parse().unwrap(),
            attacker: "alpha".parse().unwrap(),
            local_id: "V1".parse().unwrap(),
            addition: false,
        }],
    };
    let tally = BlowItUpTally {
        vectors: vec![VectorTally {
            vector_id: id.parse().unwrap(),
            accepted: 0,
            false_positive: 0,
            weak: 0,
            status: VectorStatus::Unchallenged,
        }],
    };
    let ruling = BlowItUpRuling {
        findings: vec![],
        killed_notes: vec![],
    };
    let report = squad_core::orchestrator::blow_it_up::report(&ruling, &pool, &tally, &[], vec![]);
    assert_eq!(report.provenance, pool.provenance);
    assert_eq!(report.unchallenged[0].as_str(), "Unbounded queue overload");
    let text = export::blow_it_up::report_text(&report, false);
    assert!(text.contains("Unbounded queue overload"));
    assert!(!text.contains(&id));
}

#[test]
fn repeated_finding_exploits_are_not_printed_as_a_second_title() {
    let title = "Stale worker can commit twice";
    let report = BlowItUpReport {
        provenance: vec![],
        participant_judge: None,
        unruled: false,
        attack_answers: None,
        challenge_answers: None,
        participants: None,
        findings: vec![RankedFinding {
            finding: Finding {
                finding_id: "F1".parse().unwrap(),
                title: title.parse().unwrap(),
                source_vector_ids: vec!["V1".parse().unwrap()],
                severity: Severity::High,
                likelihood: Likelihood::Likely,
                exploit: format!("{title}.").parse().unwrap(),
                blast_radius: "Duplicate payments".parse().unwrap(),
                mitigation: "Fence stale writes".parse().unwrap(),
                rebuttal_status: RebuttalStatus::Survived,
                residual: "Audit lease recovery".parse().unwrap(),
                challenge_rejection: None,
            },
            score: 9,
            finder_count: 1,
            lone: true,
            addition: false,
        }],
        killed: vec![],
        additions: vec![],
        unchallenged: vec![],
        skipped: vec![],
    };
    for expanded in [false, true] {
        let text = export::blow_it_up::report_text(&report, expanded);
        assert_eq!(text.matches(title).count(), 1, "{text}");
        assert!(text.contains("Duplicate payments") && text.contains("Fence stale writes"));
    }
}

#[test]
fn repeated_supplied_residual_is_disclosed_without_fabricating_a_replacement() {
    let mut report: BlowItUpReport = serde_json::from_value(serde_json::json!({
        "provenance": [], "participantJudge": null, "unruled": false,
        "findings": [], "killed": [], "additions": [], "unchallenged": [], "skipped": []
    }))
    .unwrap();
    for (id, title) in [("F1", "Capacity overflow"), ("F2", "Duplicate charges")] {
        report.findings.push(RankedFinding {
            finding: Finding {
                finding_id: id.parse().unwrap(),
                title: title.parse().unwrap(),
                source_vector_ids: vec![id.parse().unwrap()],
                severity: Severity::High,
                likelihood: Likelihood::Likely,
                exploit: "Requests can exceed the configured limit".parse().unwrap(),
                blast_radius: "Service availability".parse().unwrap(),
                mitigation: "Enforce a bound".parse().unwrap(),
                rebuttal_status: RebuttalStatus::Survived,
                residual: "Check operator access.".parse().unwrap(),
                challenge_rejection: None,
            },
            score: 9,
            finder_count: 1,
            lone: true,
            addition: false,
        });
    }
    let text = export::blow_it_up::report_text(&report, true);
    assert_eq!(text.matches("Residual: Check operator access.").count(), 2);
    assert_eq!(text.matches("generic repeated material").count(), 2);
    report.findings[1].finding.residual =
        "Recovery may lose an in-flight request.".parse().unwrap();
    let text = export::blow_it_up::report_text(&report, true);
    assert!(!text.contains("generic repeated material"));
    assert!(text.contains("Recovery may lose an in-flight request."));
}
