use squad_core::export::decide::matrix_text;
use squad_protocol::decide::*;
#[test]
fn close_line_has_no_winner_and_keeps_failed_explanation_arithmetic() {
    let m = DecideMatrix {
        cells: vec![
            DecideMedian {
                option_id: "a".into(),
                criterion_id: "cost".into(),
                median: 6.0,
                contested: true,
            },
            DecideMedian {
                option_id: "b".into(),
                criterion_id: "cost".into(),
                median: 5.8,
                contested: false,
            },
        ],
        ranking: vec![
            DecideTotal {
                option_id: "a".into(),
                total: 6.0,
            },
            DecideTotal {
                option_id: "b".into(),
                total: 5.8,
            },
        ],
        margin: 0.2,
        winner: None,
        leave_one_out: vec![],
        flips: vec![],
        robust: false,
        member_support: 3,
    };
    let text = matrix_text(&m);
    assert!(text.contains("Too close to call between a and b."));
    assert!(!text.contains("Winner:"));
    assert!(text.contains("6.00*"));
    assert!(text.contains("WHAT FLIPS IT"));
}

#[test]
fn terminal_report_names_options_and_criteria_in_every_comparison() {
    use serde_json::json;
    let mut report: DecideReport = serde_json::from_value(json!({
        "proposers": {},
        "options": [
            {"optionId":"internal-option-a","name":"SQLite","description":"Local database"},
            {"optionId":"internal-option-b","name":"PostgreSQL","description":"Managed database"}
        ],
        "rubric": {"kept":[{"criterion":{"criterionId":"internal-criterion","name":"Cost","definition":"Lower running cost is better","sources":[]},"support":3,"meanWeight":100.0,"weight":1.0}],"dropped":[]},
        "matrix": {
            "cells":[{"optionId":"internal-option-a","criterionId":"internal-criterion","median":8.0,"contested":false},{"optionId":"internal-option-b","criterionId":"internal-criterion","median":5.0,"contested":true}],
            "ranking":[{"optionId":"internal-option-a","total":8.0},{"optionId":"internal-option-b","total":5.0}],
            "margin":3.0,"winner":"internal-option-a","robust":true,"memberSupport":3,
            "leaveOneOut":[{"criterionId":"internal-criterion","ranking":[{"optionId":"internal-option-b","total":0.0}]}],
            "flips":[{"criterionId":"internal-criterion","rivalOptionId":"internal-option-b","threshold":0.4,"above":false}]
        },
        "explanation":{"flipConditions":[{"criterionId":"internal-criterion","rivalOptionId":"internal-option-b","text":"Lower this weight"}],"dissents":[{"optionId":"internal-option-b","text":"Prefer managed operations","cellRefs":[{"optionId":"internal-option-b","criterionId":"internal-criterion"}]}],"evidenceGaps":["Check hosting costs"]},
        "skipped":[]
    })).unwrap();
    let text = squad_core::export::decide::report_text(&report);
    assert!(text.starts_with("DECIDE\n\nOPTIONS\n"));
    assert!(text.contains("Winner: SQLite"));
    assert!(text.contains("PostgreSQL / Cost"));
    assert!(text.contains("Check hosting costs"));
    assert!(!text.contains("internal-"), "{text}");
    assert!(text.contains("5.00*"));
    assert_eq!(report.matrix.winner.as_deref(), Some("internal-option-a"));
    let saved = squad_core::export::result::render(
        &format!("# Decide\n\n{text}"),
        squad_protocol::ContestKind::Decide,
        &Default::default(),
    );
    assert!(
        saved.contains("- Cost: Lower running cost is better"),
        "{saved}"
    );
    assert!(!saved.contains("Lower running cost is better (weight 100%; support 3):"));
    let mut empty = report.clone();
    empty.matrix.flips.clear();
    empty.explanation.as_mut().unwrap().flip_conditions.clear();
    empty.explanation.as_mut().unwrap().dissents.clear();
    empty.explanation.as_mut().unwrap().evidence_gaps.clear();
    let empty = squad_core::export::decide::report_text(&empty);
    assert!(empty.contains("Weight changes that flip the leader: None found."));
    for section in ["Flip conditions", "Dissents", "Evidence gaps"] {
        assert!(
            empty.contains(&format!("{section}\nNone found.")),
            "{empty}"
        );
    }
    // Equal display names must not merge score cells or change committed arithmetic.
    report.options[1].name = "SQLite".into();
    let duplicate_names = squad_core::export::decide::report_text(&report);
    assert!(
        duplicate_names.contains("| Cost | 8.00 | 5.00* |"),
        "{duplicate_names}"
    );
    // Retained legacy evidence can predate the option-label map. Do not invent
    // an "unknown" name or discard the recorded winner in that case.
    report.options.clear();
    let legacy = squad_core::export::decide::report_text(&report);
    assert!(legacy.contains("Winner: Option 1") && !legacy.contains("internal-option-"));
}

#[test]
fn failed_decide_states_partial_status_before_its_computed_winner() {
    let full = "# Decide\n\nStatus: failed\n\nWinner: Markdown\nrobust · margin 2.00 points · 3 members rank the leader first.\n\n| Option | Total points |\n|---|---:|\n| Markdown | 8.00 |\n";
    let document = squad_core::export::result::render(
        full,
        squad_protocol::ContestKind::Decide,
        &squad_core::export::result::ResultMeta {
            label: "Decide".into(),
            scope: "decide".into(),
            topic: "Choose storage".into(),
            ..Default::default()
        },
    );
    assert!(
        document.starts_with("# Partial result — Decide: Choose storage\n"),
        "{document}"
    );
    assert!(document.contains("The final judge explanation is missing."));
    assert!(document.contains("Winner: Markdown"));
}

#[test]
fn ledger_d08_all_proposed_definitions_and_scoring_evidence_survive() {
    use squad_core::export::{self, ExportSnapshot};
    use squad_protocol::*;
    let id = ContestId::new();
    let bodies = [
        (
            "decide.criteria",
            serde_json::json!({"criteria":[{"localId":"c1","name":"Recovery","definition":"Every committed write survives restart.","weight":100}]}),
        ),
        (
            "decide.score",
            serde_json::json!({"cells":[{"optionId":"opt-a","criterionId":"crit-a","score":7,"evidence":"Observed recovery after a power cut."},{"optionId":"opt-b","criterionId":"crit-a","score":4,"evidence":""}]}),
        ),
    ];
    let mut events: Vec<CommittedEnvelope> = bodies.into_iter().enumerate().map(|(i,(kind,body))| serde_json::from_value(serde_json::json!({"version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),"sender":"system","recipients":["me"],"createdAt":"2026-12-03T00:00:00Z","seq":(i+2).to_string(),"acceptedAt":"2026-12-03T00:00:00Z","commitIndex":0,"commitSize":1,"kind":"contest.artifact","payload":{"contestId":id,"stepId":StepId::new(),"artifactKind":kind,"kind":"decide","round":0,"actor":Actor::Member("alpha".parse().unwrap()),"audience":ArtifactAudience::Human,"body":body,"data":body,"sourceRefs":[]}})).unwrap()).collect();
    let setup = squad_core::router::envelope(
        EventId::new(),
        Actor::System,
        vec![Recipient::Me],
        EnvelopePayload::DecideSetup(ContestSetup {
            contest_id: id,
            kind: ContestKind::Decide,
            script_version: Text::new("fixture").unwrap(),
            participants: vec![],
            source_event_ids: vec![],
            settings: serde_json::json!({"decision":"Choose storage"}),
        }),
    );
    events.insert(
        0,
        CommittedEnvelope {
            base: setup.base,
            content: setup.content,
            commit: CommitFields {
                seq: Cursor::new(1).unwrap(),
                accepted_at: chrono::Utc::now(),
                commit_index: 0,
                commit_size: 1,
            },
        },
    );
    struct Source(ExportSnapshot);
    impl export::ExportSource for Source {
        fn snapshot(&self) -> Result<ExportSnapshot, export::ExportError> {
            Ok(self.0.clone())
        }
    }
    let saved = export::saved_document(
        &Source(ExportSnapshot {
            events,
            ..Default::default()
        }),
        ExportScope::Decide,
        Some(id),
    )
    .unwrap();
    for text in [
        "Recovery",
        "Every committed write survives restart.",
        "Observed recovery after a power cut.",
        "Evidence: None recorded.",
    ] {
        assert!(saved.contains(text), "{text}: {saved}");
    }
    assert!(!saved.contains("opt-a") && !saved.contains("crit-a"));
}
