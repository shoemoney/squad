//! Recovered PRDs retain one outcome and one visible coverage disclosure.
#[path = "../../squad-protocol/tests/bass_ackwards_prd.rs"]
mod fixtures;
use squad_core::{
    export::{
        self, ExportError, ExportSnapshot, ExportSource,
        result::{self, ResultMeta},
    },
    orchestrator::bass_ackwards_prd::{checks, mint_keys},
};
use squad_protocol::{bass_ackwards_prd::*, *};

fn documents() -> [String; 3] {
    documents_with_literals(true, false)
}

fn documents_with_literals(summarized: bool, literal: bool) -> [String; 3] {
    let mut document: BassAckwardsPrdDocument =
        serde_json::from_value(fixtures::document()).unwrap();
    mint_keys(&mut document).unwrap();
    if literal {
        document.overview.push_str("\n\n```rust\nInput coverage: partial coverage from an extractive summary. Complete original plan and findings remain saved; verify omitted evidence before implementation.\n```\n");
    }
    let done = BassAckwardsPrdDone {
        items: ["D1", "D2"]
            .map(|id| BassAckwardsPrdDoneEntry {
                id: id.into(),
                test: format!("Verify {id}"),
                verified_by: "Offline inspection".into(),
                support: 2,
                source_refs: vec![],
            })
            .into(),
        single_source: vec![],
    };
    let setup = BassAckwardsPrdSetup {
        contest_id: ContestId::new(),
        end_result: if summarized {
            "[Context-sized extractive summary: partial coverage.]\nA synthetic status page".into()
        } else {
            "A synthetic status page".into()
        },
        today: None,
        participants: vec![],
        human_review: false,
        rotation: vec![],
        models: Default::default(),
        prompt_refs: Default::default(),
        room_words: 500,
        plan_words: 600,
        prd_words: 600,
        data_dir: "/tmp".into(),
        redaction_tokens: vec![],
    };
    let checked = checks(&document, &done);
    let native = export::bass_ackwards_prd::render_document(&setup, &done, &document, &checked);
    let report = BassAckwardsPrdReport {
        review_log: vec![],
        must_have_log: vec![],
        decisions: vec![],
        human_notes: vec![],
        human_application: vec![],
        skipped_members: vec![],
        dropped_quotes: 0,
        provenance: Default::default(),
        markdown: native.clone(),
        checks: checked,
        path: None,
        save_error: None,
    };
    let event = squad_core::router::envelope(
        EventId::new(),
        Actor::System,
        vec![Recipient::Me],
        EnvelopePayload::ContestArtifact(ContestArtifact {
            kind: Some(ContestKind::BassAckwardsPrd),
            round: None,
            actor: None,
            audience: None,
            body: Some(serde_json::to_value(report).unwrap()),
            contest_id: setup.contest_id,
            step_id: StepId::new(),
            artifact_kind: "bass_ackwards_prd.report".parse().unwrap(),
            work_id: None,
            source_refs: vec![],
            data: serde_json::Value::Null,
        }),
    );
    struct Source(ExportSnapshot);
    impl ExportSource for Source {
        fn snapshot(&self) -> Result<ExportSnapshot, ExportError> {
            Ok(self.0.clone())
        }
    }
    let source = Source(ExportSnapshot {
        events: vec![CommittedEnvelope {
            base: event.base,
            content: event.content,
            commit: CommitFields {
                seq: Cursor::new(1).unwrap(),
                accepted_at: chrono::Utc::now(),
                commit_index: 0,
                commit_size: 1,
            },
        }],
        ..Default::default()
    });
    let full = export::export(
        &source,
        parser::ExportScope::BassAckwardsPrd,
        Some(setup.contest_id),
    )
    .unwrap();
    let saved = result::render(
        &full,
        ContestKind::BassAckwardsPrd,
        &ResultMeta {
            label: "PRD".into(),
            scope: "bass_ackwards_prd".into(),
            ..Default::default()
        },
    );
    [native, full, saved]
}

#[test]
fn recovered_prd_result_card_native_file_and_export_share_one_summary() {
    let docs = documents();
    let summary = result::outcome_summary(&docs[0]).unwrap();
    assert!(summary.contains("2 milestones") && summary.contains("2 acceptance checks"));
    assert!(summary.contains("PRD structure checks passed: 4/4"));
    for (index, doc) in docs.iter().enumerate() {
        assert_eq!(
            result::outcome_summary(doc).as_deref(),
            Some(summary.as_str()),
            "format {index} disagrees with the native saved PRD"
        );
    }
}

#[test]
fn recovered_prd_discloses_partial_input_once_at_the_top_in_every_format() {
    for (index, doc) in documents().iter().enumerate() {
        let visible = doc.split("\n### Document metadata\n").next().unwrap();
        assert_eq!(
            visible.matches("Input coverage:").count(),
            1,
            "format {index} duplicates or loses coverage disclosure"
        );
        let coverage = visible.find("Input coverage:").unwrap();
        assert!(
            coverage < visible.find("## Overview").unwrap(),
            "format {index} buries coverage below the overview"
        );
        assert!(
            visible[..coverage].lines().count() <= 8,
            "format {index} does not put coverage at the top"
        );
        assert!(visible.contains("Complete original plan and findings remain saved"));
        assert!(
            !visible.contains("> **PARTIAL"),
            "partial input must not relabel a complete PRD as a partial document"
        );
        for section in ["## Requirements", "## Definition of done", "## Milestones"] {
            assert!(visible.contains(section));
        }
    }
}

#[test]
fn recovered_prd_keeps_a_literal_coverage_example_as_evidence() {
    for doc in documents_with_literals(true, true) {
        let visible = doc.split("\n### Document metadata\n").next().unwrap();
        assert!(
            visible
                .contains("```rust\nInput coverage: partial coverage from an extractive summary.")
        );
        assert_eq!(
            visible.matches("Input coverage:").count(),
            2,
            "one app notice plus one protected example"
        );
        assert!(visible.find("Input coverage:").unwrap() < visible.find("## Overview").unwrap());
    }
}

#[test]
fn ordinary_prd_coverage_example_does_not_become_an_app_disclosure() {
    for doc in documents_with_literals(false, true) {
        let visible = doc.split("\n### Document metadata\n").next().unwrap();
        assert_eq!(
            visible.matches("Input coverage:").count(),
            1,
            "only the literal example is present"
        );
        assert!(visible.find("Input coverage:").unwrap() > visible.find("## Overview").unwrap());
    }
}

#[test]
fn recovered_legacy_prd_keeps_top_disclosure_after_full_record_projection() {
    let notice = "Input coverage: partial coverage from an extractive summary. Complete original plan and findings remain saved; verify omitted evidence before implementation.";
    let legacy = format!(
        "# Legacy plan\n\nA PRD with 1 milestone and 1 acceptance check.\n\n{notice}\n\n## Complete record\n\n# Legacy plan\n\n**End result:** A status page\nPRD structure checks passed: 4/4.\n\n## Overview\n\nA legacy overview.\n\n## Definition of done\n\n- Verify the page\n\n## Milestones\n\n### M1 Deliver\n\nBuild the page.\n\n## Appendix\n\nSaved evidence.\n"
    );
    let saved = result::render(
        &legacy,
        ContestKind::BassAckwardsPrd,
        &ResultMeta::default(),
    );
    assert_eq!(saved.matches(notice).count(), 1);
    assert!(saved.find(notice).unwrap() < saved.find("## Overview").unwrap());
    assert!(saved.contains("A legacy overview."));
    assert!(
        result::outcome_summary(&saved)
            .unwrap()
            .contains("1 acceptance check")
    );
}
