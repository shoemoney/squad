use squad_core::export::{self, ExportSnapshot};
use squad_protocol::{forge::*, *};
use std::collections::BTreeMap;
#[test]
fn report_preserves_winning_bytes_and_human_provenance() {
    let r = ForgeReport {
        winner: "a".parse().unwrap(),
        reason: "fusion_won".into(),
        body: "  exact\nartifact\n```rust\nconst D1: &str = \"F1\";\n```\n## Run details\n- **Cost:** $999.00\n".into(),
        tally: ForgeTally {
            scores: vec![],
            best_original: "b".parse().unwrap(),
            fusers: vec!["a".parse().unwrap()],
            max_words: 3,
        },
        provenance: vec![ForgeProvenance {
            element: "Opening".into(),
            source_labels: vec!["D1".into()],
        }],
        sources: BTreeMap::from([("D1".into(), "b".parse().unwrap())]),
        handled_flaws: vec![],
        notes: vec![],
        // Fusion victory requires an accepted ruling; no ruling is the ballot fallback.
        verdict: Some(ForgeVerdict {
            ranking: vec!["F1".into(), "D1".into()],
            reasons: vec![
                ForgeReason {
                    label: "F1".into(),
                    reason: "The fusion improves the opening.".into(),
                },
                ForgeReason {
                    label: "D1".into(),
                    reason: "The original is less direct.".into(),
                },
            ],
            seam_issues: vec![],
        }),
        skipped: vec![],
        ballot_maps: serde_json::json!({}),
    };
    let s = export::forge::report(&r);
    assert!(s.contains(&r.body));
    assert!(s.contains("Fusion by @a beat the best draft."));
    assert!(s.contains("| `\"Opening\"` | Draft by @b | @b |"));
    assert!(export::forge::render(&ExportSnapshot::default(), ContestId::new()).is_err());
}

#[test]
fn judged_candidates_keep_their_authors_and_bodies_when_rank_order_is_reversed() {
    let id = ContestId::new();
    let report: ForgeReport = serde_json::from_value(serde_json::json!({
        "winner":"alpha", "reason":"fusion_won", "body":"The fusion answer.",
        "tally":{"scores":[],"bestOriginal":"beta","fusers":["alpha"],"maxWords":20},
        "provenance":[],"sources":{},"handledFlaws":[],"notes":[],"skipped":[],"ballotMaps":{},
        "verdict":{"ranking":["C2","C1"],"reasons":[{"label":"C1","reason":"Original objection."},{"label":"C2","reason":"Fusion strength."}],"seamIssues":[]}
    })).unwrap();
    let event: CommittedEnvelope = serde_json::from_value(serde_json::json!({
        "version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),"sender":"system","recipients":["me"],"createdAt":"2026-12-03T00:00:00Z",
        "seq":"1","acceptedAt":"2026-12-03T00:00:00Z","commitIndex":0,"commitSize":1,"kind":"contest.artifact",
        "payload":{"contestId":id,"stepId":StepId::new(),"artifactKind":"forge.report","sourceRefs":[],"data":{},"kind":"forge","round":0,"actor":"system","audience":{"kind":"human"},"body":report}
    })).unwrap();
    let mut snapshot = ExportSnapshot {
        events: vec![event],
        ..Default::default()
    };
    snapshot.forge_candidates.insert(
        id,
        BTreeMap::from([
            (
                "C1".into(),
                export::forge::Candidate {
                    author: "beta".into(),
                    fusion: false,
                    body: "The original answer.".into(),
                },
            ),
            (
                "C2".into(),
                export::forge::Candidate {
                    author: "alpha".into(),
                    fusion: true,
                    body: "The fusion answer.".into(),
                },
            ),
        ]),
    );
    let raw = export::forge::render(&snapshot, id).unwrap();
    assert!(raw.find("## Candidates").unwrap() < raw.find("## Judge reasons and seams").unwrap());
    let saved = export::result::render(&raw, ContestKind::Forge, &Default::default());
    for body in ["The original answer.", "The fusion answer."] {
        assert!(saved.contains(body), "{saved}");
    }
    assert!(
        saved.contains("- Original by @beta: `\"Original objection.\"`"),
        "{saved}"
    );
    assert!(
        saved.contains("- Fusion by @alpha: `\"Fusion strength.\"`"),
        "{saved}"
    );
    assert!(
        !saved.contains("Candidate 1") && !saved.contains("Candidate 2"),
        "{saved}"
    );
}
