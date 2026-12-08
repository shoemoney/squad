#[path = "support/result_readability.rs"]
mod readability;
// Accepted replies captured on 2026-12-03, replayed without a provider or credentials.
use serde_json::{Value, json};
use squad_core::export::{
    self, ExportSnapshot, ExportSource,
    result::{self, ResultMeta},
};
use squad_protocol::*;

struct Captured(ExportSnapshot);
impl ExportSource for Captured {
    fn snapshot(&self) -> Result<ExportSnapshot, export::ExportError> {
        Ok(self.0.clone())
    }
}
fn captured(mode: &str, route: &str) -> Captured {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("tests/fixtures/live_modes/{mode}.{route}.json"));
    let records: Vec<Value> =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let events = records.into_iter().enumerate().map(|(i, record)| {
        serde_json::from_value(json!({"version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),"sender":"system","recipients":["me"],"createdAt":"2026-12-03T00:00:00Z","seq":(i+1).to_string(),"acceptedAt":"2026-12-03T00:00:00Z","commitIndex":0,"commitSize":1,"kind":record["kind"],"payload":record["payload"]})).unwrap()
    }).collect();
    Captured(ExportSnapshot {
        events,
        ..Default::default()
    })
}
fn save(
    source: &Captured,
    kind: ContestKind,
    scope: ExportScope,
    id: ContestId,
) -> (String, String) {
    let exported = export::export(source, scope, Some(id)).unwrap();
    let saved = result::render(
        &exported,
        kind,
        &ResultMeta {
            label: format!("{kind:?}"),
            scope: kind.as_str().into(),
            ..Default::default()
        },
    );
    assert!(
        readability::headline_violations(&saved).is_empty(),
        "{:?}\n{saved}",
        readability::headline_violations(&saved)
    );
    // Call the companion guard here too, so this shared support stays exercised.
    assert!(
        readability::violations(&saved).is_empty(),
        "{:?}\n{saved}",
        readability::violations(&saved)
    );
    let standalone = readability::standalone_violations(&saved);
    assert!(standalone.is_empty(), "{standalone:?}\n{saved}");
    (exported, saved)
}
#[test]
fn captured_survey_findings_resolve_every_claim_after_export_and_save() {
    for route in ["tui", "headless"] {
        let source = captured("survey", route);
        let claims = source
            .0
            .events
            .iter()
            .find_map(|e| {
                if let EnvelopePayload::SurveyClaims(c) = &e.content {
                    Some(c)
                } else {
                    None
                }
            })
            .unwrap();
        let (exported, saved) = save(
            &source,
            ContestKind::Survey,
            ExportScope::Survey,
            claims.contest_id,
        );
        for document in [&exported, &saved] {
            let body = document.split("## Run details").next().unwrap();
            for claim in &claims.extraction.claims {
                assert!(
                    body.contains(&claim.claim)
                        || body.contains(&serde_json::to_string(&claim.claim).unwrap()),
                    "{route} lost {}",
                    claim.claim
                );
            }
            assert!(!body.contains("Claims and their IDs"));
        }
        assert!(saved.contains("25 unique claims"), "{saved}");
        assert!(
            saved
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .contains("repeated band memberships")
        );
    }
}
#[test]
fn captured_crosscheck_counts_final_effective_cells_including_upheld_additions() {
    for (route, gaps) in [("tui", 36), ("headless", 37)] {
        let source = captured("crosscheck", route);
        let report = source
            .0
            .events
            .iter()
            .find_map(|e| {
                if let EnvelopePayload::CrosscheckReport(r) = &e.content {
                    Some(r)
                } else {
                    None
                }
            })
            .unwrap();
        assert_eq!(
            report
                .ledger
                .iter()
                .filter(|c| c
                    .ruling
                    .as_ref()
                    .or(c.review.as_ref())
                    .is_some_and(|r| r.status == crosscheck::CrosscheckDisposition::Gap))
                .count(),
            gaps
        );
        let (exported, saved) = save(
            &source,
            ContestKind::Crosscheck,
            ExportScope::Crosscheck,
            report.contest_id,
        );
        assert!(!report.residual_risks.is_empty());
        assert!(
            report
                .residual_risks
                .iter()
                .all(|r| r.case == r.proposed_fix)
        );
        for document in [&exported, &saved] {
            assert!(document.contains("No distinct remediation was supplied."));
            for risk in &report.residual_risks {
                assert!(!document.contains(&format!("· fix {}", risk.case)));
            }
            assert!(
                document
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .contains(&format!("{gaps} gaps found")),
                "{route}: {document}"
            );
        }
        let mut with_fix = Captured(source.0.clone());
        for event in &mut with_fix.0.events {
            if let EnvelopePayload::CrosscheckReport(r) = &mut event.content {
                r.residual_risks[0].proposed_fix =
                    Text::new("Run an independently observed restore drill.").unwrap();
            }
        }
        let (_, distinct_fix) = save(
            &with_fix,
            ContestKind::Crosscheck,
            ExportScope::Crosscheck,
            report.contest_id,
        );
        assert!(distinct_fix.contains("Run an independently observed restore drill."));
        assert!(!saved.contains("Source 3/NFS"));
        if route == "tui" {
            assert!(saved.contains("S3/NFS"));
        }
    }
}
#[test]
fn captured_nancy_keeps_later_stage_evidence_and_proposal_limits() {
    for route in ["tui", "headless"] {
        let source = captured("negative_nancy", route);
        let artifact = source
            .0
            .events
            .iter()
            .find_map(|e| {
                if let EnvelopePayload::ContestArtifact(a) = &e.content {
                    Some(a)
                } else {
                    None
                }
            })
            .unwrap();
        let report: negative_nancy::NegativeNancyReport =
            serde_json::from_value(artifact.body.clone().unwrap()).unwrap();
        let native = export::negative_nancy::saved_report_text(&report);
        assert!(
            readability::violations(&native).is_empty(),
            "{:?}\n{native}",
            readability::violations(&native)
        );
        let mut literal = false;
        let mut quote = 0usize;
        let mut prose = String::new();
        for event in pulldown_cmark::Parser::new(&native) {
            use pulldown_cmark::{Event, Tag, TagEnd};
            match event {
                Event::Start(Tag::CodeBlock(_)) => literal = true,
                Event::End(TagEnd::CodeBlock) => literal = false,
                Event::Start(Tag::BlockQuote(_)) => quote += 1,
                Event::End(TagEnd::BlockQuote(_)) => quote -= 1,
                Event::Text(text) if !literal && quote == 0 => prose.push_str(&text),
                _ => {}
            }
        }
        assert!(!prose.contains("offTask"), "{prose}");
        let (_, saved) = save(
            &source,
            ContestKind::NegativeNancy,
            ExportScope::NegativeNancy,
            artifact.contest_id,
        );
        assert!(saved.contains("Author proposes to address"), "{saved}");
        assert!(saved.contains("after revision"), "{saved}");
        assert!(!saved.contains("What the revision fixed"));
        if route == "tui" {
            assert!(
                saved.contains("no concrete pipeline configuration or execution evidence"),
                "{saved}"
            );
        }
    }
}
#[test]
fn captured_forecast_void_drift_is_overridden_before_estimates() {
    for route in ["tui", "headless"] {
        let source = captured("forecast", route);
        let artifact = source
            .0
            .events
            .iter()
            .find_map(|e| {
                if let EnvelopePayload::ContestArtifact(a) = &e.content {
                    Some(a)
                } else {
                    None
                }
            })
            .unwrap();
        let mut frame: forecast::ForecastFrame =
            serde_json::from_value(artifact.body.clone().unwrap()).unwrap();
        let source = "Will the PocketNotes team publish a downloadable beta by 2027-01-31 23:59 UTC?\nResolve YES only if a public release page offers an installable beta by the deadline; otherwise NO.";
        let warnings = squad_core::constraints::freeze_forecast(source, &mut frame);
        assert!(!warnings.is_empty());
        assert_eq!(frame.resolution_criteria.as_str(), source);
        assert_eq!(frame.resolution_date, "2027-01-31");
        assert!(frame.void_rule.as_str().contains("otherwise NO"));
        assert!(!frame.resolution_source.as_str().contains("official"));
    }
}

// The saved-document contract exempts authored fenced/quoted evidence, while
// inline code in app prose remains checked (it often carries machine labels).
fn generated_body_prose(markdown: &str) -> String {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};
    let mut depth = 0usize;
    let mut start = 0usize;
    let mut ranges = Vec::new();
    for (event, range) in Parser::new(markdown).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(_) | Tag::BlockQuote(_)) => {
                if depth == 0 {
                    start = range.start;
                }
                depth += 1;
            }
            Event::End(TagEnd::CodeBlock | TagEnd::BlockQuote(_)) => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    ranges.push(start..range.end);
                }
            }
            _ => {}
        }
    }
    // Retain original bytes elsewhere: inline code and escaped HTML still face
    // precisely the same literal leak assertions as before.
    let mut generated = markdown.to_owned();
    for range in ranges.into_iter().rev() {
        generated.replace_range(range, "\n");
    }
    generated
}

#[test]
fn captured_human_exports_keep_raw_structures_and_identities_in_final_details() {
    let sentinel = generated_body_prose(
        "consistentResults `candidateId` &lt;br&gt;\n\n> failedPrediction\n\n```markdown\ntieKey\n```\n",
    );
    assert!(
        sentinel.contains("consistentResults")
            && sentinel.contains("candidateId")
            && sentinel.contains("&lt;br&gt;")
    );
    assert!(!sentinel.contains("failedPrediction") && !sentinel.contains("tieKey"));
    for (name, kind, scope) in [
        ("forge", ContestKind::Forge, ExportScope::Forge),
        (
            "bass_ackwards_prd",
            ContestKind::BassAckwardsPrd,
            ExportScope::BassAckwardsPrd,
        ),
        ("tune", ContestKind::Tune, ExportScope::Tune),
        ("debug", ContestKind::Debugging, ExportScope::Debugging),
        ("blow_it_up", ContestKind::BlowItUp, ExportScope::BlowItUp),
    ] {
        for route in ["tui", "headless"] {
            let source = captured(name, route);
            let artifact = source
                .0
                .events
                .iter()
                .find_map(|e| {
                    if let EnvelopePayload::ContestArtifact(a) = &e.content {
                        Some(a)
                    } else {
                        None
                    }
                })
                .unwrap();
            let (exported, saved) = save(&source, kind, scope.clone(), artifact.contest_id);
            for document in [&exported, &saved] {
                let body = document.split("## Run details").next().unwrap();
                assert!(!body.contains("```json"), "{name}/{route}: {body}");
                // Retain the original strict machine-JSON assertion above and
                // the same leak list, scoped to app-generated prose.
                let generated = generated_body_prose(body);
                if name == "debug" {
                    let narratives: Vec<_> = source
                        .0
                        .events
                        .iter()
                        .filter_map(|event| match &event.content {
                            EnvelopePayload::ContestArtifact(artifact)
                                if artifact.artifact_kind.as_str() == "debug.report" =>
                            {
                                artifact
                                    .body
                                    .as_ref()?
                                    .pointer("/narrative/summary")?
                                    .as_str()
                            }
                            _ => None,
                        })
                        .collect();
                    assert!(!narratives.is_empty(), "missing captured Debug narrative");
                    for original in narratives {
                        assert!(
                            body.contains(original),
                            "{name}/{route} changed authored narrative"
                        );
                    }
                }
                for leak in [
                    "tieKey",
                    "candidateId",
                    "consistentResults",
                    "failedPrediction",
                    "&lt;br&gt;",
                    "tallyOverrideReason",
                ] {
                    assert!(!generated.contains(leak), "{name}/{route} leaked {leak}");
                }
            }
        }
    }
}
#[test]
fn captured_grill_replies_disclose_the_original_150_word_ceiling_violation() {
    let original = "Plan daily backups of a five-person SQLite issue tracker on one Linux VM. Keep seven daily copies and prove restore works. Keep the plan under 150 words.";
    for route in ["tui", "headless"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("tests/fixtures/live_modes/grill.{route}.json"));
        let plan: String = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let warnings = squad_core::constraints::plan_warnings(original, &plan);
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("maximum is 149 words"))
        );
    }
}

#[test]
fn captured_debate_counts_criterion_scores_instead_of_contributions() {
    for route in ["tui", "headless"] {
        let source = captured("debate", route);
        let state = source
            .0
            .events
            .iter()
            .find_map(|e| {
                if let EnvelopePayload::DebateState(s) = &e.content {
                    Some(s)
                } else {
                    None
                }
            })
            .unwrap();
        assert_eq!(
            source
                .0
                .events
                .iter()
                .filter(|e| matches!(&e.content, EnvelopePayload::DebateTurn(_)))
                .count(),
            2
        );
        let (exported, saved) = save(
            &source,
            ContestKind::Debate,
            ExportScope::Debate,
            state.debate_id,
        );
        for doc in [&exported, &saved] {
            let summary = result::outcome_summary(doc).unwrap();
            assert!(summary.contains("8 criterion scores assessed"), "{summary}");
            assert!(!summary.contains("contributions"));
            let body = doc.split("## Run details").next().unwrap();
            assert_eq!(
                body.matches("Round score total (points, not rounds won)")
                    .count(),
                2,
                "{route}: {body}"
            );
            for field in ["roundTally", "tallyOverrideReason", "&lt;br&gt;"] {
                assert!(!body.contains(field), "{route} leaked {field}: {body}");
            }
        }
    }
}

#[test]
fn original_user_material_survives_export_save_and_resave_byte_for_byte() {
    let mut source = captured("crosscheck", "tui");
    let id = source
        .0
        .events
        .iter()
        .find_map(|e| {
            if let EnvelopePayload::CrosscheckReport(r) = &e.content {
                Some(r.contest_id)
            } else {
                None
            }
        })
        .unwrap();
    let original = "Use S3/NFS, not a source numbered S3. R2 is a product name.\n```rust\nconst MAX_RETRIES: u32 = 3;\n```\nDo not change <br> or new_description in my material.\n--\nKeep this boundary.\n";
    let event=serde_json::from_value(json!({"version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),"sender":"me","recipients":["me"],"createdAt":"2026-12-03T00:00:00Z","seq":"9999","acceptedAt":"2026-12-03T00:00:00Z","commitIndex":0,"commitSize":1,"kind":"user.message","payload":{"messageId":MessageId::new(),"contestId":id,"text":original,"body":original,"resolvedQuotes":[]}})).unwrap();
    source.0.events.push(event);
    let (exported, saved) = save(
        &source,
        ContestKind::Crosscheck,
        ExportScope::Crosscheck,
        id,
    );
    let resaved = result::render(&saved, ContestKind::Crosscheck, &ResultMeta::default());
    for doc in [&exported, &saved, &resaved] {
        assert!(doc.contains(original), "original material changed: {doc}");
    }
}

#[test]
fn survey_names_only_typed_references_and_preserves_claims_and_literals() {
    let source = captured("survey", "tui");
    let mut report = source
        .0
        .events
        .iter()
        .find_map(|event| {
            if let EnvelopePayload::SurveyReport(report) = &event.content {
                Some(report.clone())
            } else {
                None
            }
        })
        .unwrap();
    let literal = "Keep C2, `C1`, /tmp/C1 and [source](https://example.com/C1) unchanged.";
    report.report.consensus = vec![SurveyReportEntry {
        claim_id: "C1".into(),
        explanation: literal.into(),
        settling_question: literal.into(),
    }];
    let claims = vec![
        SurveyClaim {
            id: "C1".into(),
            claim: "C2 remains a literal in this claim".into(),
            source_answer_ids: vec![],
        },
        SurveyClaim {
            id: "C2".into(),
            claim: "the second statement".into(),
            source_answer_ids: vec![],
        },
    ];
    let rendered =
        export::survey::render_with_claims(&EnvelopePayload::SurveyReport(report), &claims)
            .unwrap();
    assert!(
        rendered.contains("- “C2 remains a literal in this claim”:"),
        "{rendered}"
    );
    assert!(rendered.contains(literal), "{rendered}");
    let legacy = format!(
        "## C1 · C2 remains a literal in this claim\nOrigins: answer\n\n## C2 · the second statement\nOrigins: answer\n\n## Survey claim map\nComplete\n\n### Consensus\n- C1: {literal}\n  Settling question: {literal}\n\n```text\n- C1: literal code\n```\n"
    );
    let saved = result::render(&legacy, ContestKind::Survey, &ResultMeta::default());
    assert!(
        saved.contains("- “C2 remains a literal in this claim”:"),
        "{saved}"
    );
    assert!(saved.contains(literal), "{saved}");
    assert!(saved.contains("- C1: literal code"), "{saved}");
}

#[test]
fn nancy_retains_latest_stage_when_evidence_duplicates_title() {
    let source = captured("negative_nancy", "tui");
    let mut report: negative_nancy::NegativeNancyReport = source
        .0
        .events
        .iter()
        .find_map(|event| {
            if let EnvelopePayload::ContestArtifact(artifact) = &event.content {
                serde_json::from_value(artifact.body.clone()?).ok()
            } else {
                None
            }
        })
        .unwrap();
    for reason in &mut report.reasons {
        for occurrence in &mut reason.occurrences {
            occurrence.evidence = reason.title.clone();
            occurrence.after_revision = true;
            occurrence.round = 7;
        }
    }
    let saved = export::negative_nancy::saved_report_text(&report);
    let visible = saved.split("## Run details").next().unwrap();
    assert!(
        visible.contains("Latest evidence: after revision round 7."),
        "{visible}"
    );
    assert!(!visible.contains("stage not recorded"), "{visible}");
}

#[test]
fn ledger_d24_merged_addition_resolves_whole_existing_cell() {
    let source = captured("crosscheck", "headless");
    let (id, target) = source
        .0
        .events
        .iter()
        .find_map(|event| match &event.content {
            EnvelopePayload::CrosscheckRuling(r) => {
                r.ruling.additions.iter().find_map(|a| match a.decision {
                    CrosscheckAdditionDecision::Merged { cell_id } => Some((r.contest_id, cell_id)),
                    _ => None,
                })
            }
            _ => None,
        })
        .unwrap();
    let report = source
        .0
        .events
        .iter()
        .find_map(|event| match &event.content {
            EnvelopePayload::CrosscheckReport(r) => Some(r),
            _ => None,
        })
        .unwrap();
    let index = report
        .ledger
        .iter()
        .position(|cell| cell.cell.cell_id == target)
        .unwrap();
    let saved = export::saved_document(&source, ExportScope::Crosscheck, Some(id)).unwrap();
    assert!(
        saved.contains(&format!("Merged with Case {}", index + 1)),
        "{saved}"
    );
    for piece in target.to_string().split('-') {
        assert!(!saved.contains(piece), "{saved}");
    }
}
