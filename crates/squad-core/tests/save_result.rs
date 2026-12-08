//! The shareable `/save` rendering, on hand-written exports with the shapes the
//! real exporters produce (the end-to-end goldens live in squad-cli).
use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;

const PARTIAL_FORECAST: &str = "<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->\n# FORECAST\n\nPartial run; accepted evidence retained.\n\nOutcome: cancelled\n\n## forecast.frame — judge — 2026-11-29 18:46:19.914222756 UTC\n\n```json\n{\n  \"forecastable\": true,\n  \"question\": \"Will the project launch by 2027-12-31?\",\n  \"reason\": \"Dated observable event\",\n  \"resolutionCriteria\": \"Public production release\",\n  \"resolutionDate\": \"2027-12-31\",\n  \"voidRule\": \"Void if project ceases\",\n  \"factors\": [{\"direction\": \"up\", \"text\": \"Team staffed\"}, {\"direction\": \"down\", \"text\": \"No validation\"}],\n  \"references\": [\"01a228a1-1f30-70dd-a385-6e9fd6dd5abd\"]\n}\n```\n";

fn meta(partial: bool) -> ResultMeta {
    ResultMeta {
        label: "Forecast".into(),
        scope: "forecast".into(),
        topic: "Will the project launch by 2027-12-31?".into(),
        partial,
        session_id: Some("01900000-0000-7000-8000-000000000099".into()),
        contest_id: Some("01a228a1-1f30-70dd-a385-6e9fd6dd5abd".into()),
        ..Default::default()
    }
}

#[test]
fn partial_forecast_renders_its_frame_in_human_terms_with_the_label_on_top() {
    let saved = result::render(PARTIAL_FORECAST, ContestKind::Forecast, &meta(true));
    let mut lines = saved.lines();
    assert_eq!(
        lines.next().unwrap(),
        "# Partial result — Forecast: `\"Will the project launch by 2027-12-31?\"`"
    );
    assert!(
        saved.contains(
            "> **Partial result** Accepted work is retained; no final result is claimed."
        )
    );
    let main = saved.split("## Run details").next().unwrap();
    assert!(!main.contains('{') && !main.contains("```json"), "{main}");
    assert!(
        main.contains("- **Resolution criteria:** `\"Public production release\"`"),
        "{main}"
    );
    assert!(
        main.contains("| Direction")
            && main.contains("| Text")
            && main.contains("Team staffed")
            && main.contains("No validation"),
        "{main}"
    );
    assert!(
        main.replace('\n', " ").contains("It ended as: cancelled."),
        "{main}"
    );
    assert!(
        !main.contains("01a228a1-1f30-70dd"),
        "no UUID in the body: {main}"
    );
    assert!(
        !saved.contains("01a228a1-1f30-70dd-a385-6e9fd6dd5abd")
            && saved
                .trim_end()
                .ends_with("Reference: `squad -r 01900000-0000-7000-8000-000000000099`"),
        "only the final Reference keeps the managed session ID"
    );
}

#[test]
fn saved_title_opens_the_document_and_appendix_names_the_evidence_command() {
    assert!(result::export_note().starts_with("> Squad /export"));
    assert!(result::export_note().contains("/save"));
    let saved = result::render(PARTIAL_FORECAST, ContestKind::Forecast, &meta(true));
    let first = saved.lines().next().unwrap();
    assert!(first.starts_with("# Partial result — Forecast:"), "{first}");
    assert!(
        saved
            .trim_end()
            .ends_with("Reference: `squad -r 01900000-0000-7000-8000-000000000099`")
    );
    assert!(!saved.contains("<details>") && saved.contains("## Run details"));
}

#[test]
fn a_finished_run_has_no_partial_label_and_preserves_authored_identity() {
    let export = "# FORGE\n\nFusion by @a beat the best draft.\n\nThe artifact 01a228a1-1f30-70dd-a385-6e9fd6dd5abd body.\n\n## Borda\n\n| Author |\n|---|\n| @a |\n";
    let m = ResultMeta {
        label: "Forge".into(),
        scope: "forge".into(),
        topic: "Launch".into(),
        ..Default::default()
    };
    let saved = result::render(export, ContestKind::Forge, &m);
    assert!(!saved.contains("PARTIAL"));
    let main = saved.split("## Run details").next().unwrap();
    assert!(
        main.contains(
            "````markdown\nThe artifact 01a228a1-1f30-70dd-a385-6e9fd6dd5abd body.\n````"
        ),
        "{main}"
    );
    assert!(main.contains("Fusion by @a beat the best draft."), "{main}");
}

#[test]
fn topic_title_preserves_authored_identity() {
    let mut m = meta(false);
    m.topic = "Review 01a228a1-1f30-70dd-a385-6e9fd6dd5abd".into();
    let saved = result::render_answers("## @a\n\nAnswer\n", &m);
    assert_eq!(
        saved.lines().next().unwrap(),
        "# Forecast: `\"Review 01a228a1-1f30-70dd-a385-6e9fd6dd5abd\"`"
    );
}

#[test]
fn saved_debate_has_no_empty_verdict_heading() {
    let export = "# DEBATE\n\n## Verdict · debate abc · judge @judge\n\nWinner: @a\n\n### Decision\n\nBetter evidence.\n";
    let saved = result::render(export, ContestKind::Debate, &meta(false));
    assert!(saved.contains("Better evidence."));
    assert!(!saved.contains("## Verdict · debate"), "{saved}");
}

#[test]
fn tournament_summary_includes_the_champions_final_answer_or_non_answer_label() {
    for answer in ["Use stderr and suggest a fix.", "Did not answer: Noted."] {
        let source = format!(
            "# Tournament\n\n## Round 1 · replay 0 · alice · attempt 2\n\n{answer}\n\n## Accepted ranking · round 1 · replay 0\n\n1. alice\n\n## Champion: alice · trophies 1\n\n1. alice\n2. bob\n"
        );
        let saved = result::render(&source, ContestKind::Tournament, &ResultMeta::default());
        let summary = saved.split("## Full result").next().unwrap();
        assert!(summary.replace('\n', " ").contains(answer), "{saved}");
        assert!(
            saved.contains(&format!(
                "### Champion's final answer\n\n````markdown\n{answer}\n````"
            )),
            "{saved}"
        );
    }
}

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
fn quoted_tournament_answer_with_trailing_newline_has_no_stray_quote() {
    let source = "# Tournament\n\n## Round 1 · replay 0 · alice · attempt 1\n\n<!-- squad tournament answer -->\n> First line\n>\n> Last line\n>\n\n## Accepted ranking · round 1 · replay 0\n\n1. alice\n\n## Champion: alice · trophies 1\n\n1. alice\n2. bob\n";
    let saved = result::render(source, ContestKind::Tournament, &ResultMeta::default());
    assert!(
        saved.contains(
            "### Champion's final answer\n\n````markdown\nFirst line\n\nLast line\n\n````"
        ),
        "{saved}"
    );
    assert!(!saved.lines().any(|line| line == ">"), "{saved}");
}

#[test]
fn every_saved_contest_kind_opens_with_a_markdown_title() {
    for kind in [
        ContestKind::Survey,
        ContestKind::Debate,
        ContestKind::Tournament,
        ContestKind::Grill,
        ContestKind::Census,
        ContestKind::Crosscheck,
        ContestKind::Probe,
        ContestKind::Forge,
        ContestKind::Forecast,
        ContestKind::Decide,
        ContestKind::Negotiate,
        ContestKind::BlowItUp,
        ContestKind::NegativeNancy,
        ContestKind::Rank,
        ContestKind::Readback,
        ContestKind::Debugging,
        ContestKind::Trace,
        ContestKind::Tune,
        ContestKind::BassAckwardsPrd,
    ] {
        for partial in [false, true] {
            let saved = result::render("# Result\n\nA usable result.\n", kind, &meta(partial));
            assert!(saved.starts_with("# "), "{kind:?}: {saved}");
            assert!(!saved.lines().take(20).any(|line| line.contains("<!--")));
        }
    }
}

#[test]
fn nancy_saves_the_revision_then_deduplicated_risks_without_internal_locators() {
    let full = "Reasons this will fail\n\nOne risk remains.\n\n### high · R1 · Burst overload · 2 members · survived\nAlready raised: 1\n\n- @alpha, before revision round 1: No capacity limit.\n- @alpha, before revision round 2: Still no capacity limit.\n- @beta, after revision round 3: Bursts exhaust memory.\n\nREVISED PLAN\n\n## Durable queue\n\nUse a durable queue.\n\nWhat the revision fixed\n- R1 · rejected: Capacity evidence is not available.\n\nSaved report: /internal/session/results/report.md\n\n## Target snapshot\n\nOriginal plan\n";
    let saved = result::render(
        full,
        ContestKind::NegativeNancy,
        &ResultMeta {
            label: "Negative Nancy".into(),
            scope: "negative_nancy".into(),
            topic: "Queue".into(),
            ..Default::default()
        },
    );
    let main = saved.split(result::APPENDIX_HEADING).next().unwrap();
    assert!(main.contains("## Durable queue"));
    assert!(
        main.find("Use a durable queue.").unwrap() < main.find("### Risks still open").unwrap()
    );
    assert!(main.contains("**Burst overload:** Bursts exhaust memory. Raised by alpha, beta. Author proposes to address: Capacity evidence is not available."), "{main}");
    assert!(
        !main.contains("R1")
            && !main.contains("/internal/")
            && main.contains("after revision round 3"),
        "{main}"
    );
}

#[test]
fn resaving_a_legacy_prd_moves_its_serialized_input_out_of_the_deliverable() {
    let record = serde_json::json!({"id":"F1","source":"01900000-0000-7000-8000-000000000001","detail":{"title":"Stale writes","exploit":"Expired workers can commit.","occurrences":[{"member":"alpha"}]},"status":"fixed","handling":"Fence result writes."});
    let full = format!(
        "# Queue PRD\n\nChecks passed: 4/4.\n\n**End result:** Original question:\nQueue\n\nCurrent best version:\n## Original plan\n\nFinding ledger (fixed, surviving and deliberately accepted):\n\nSaved evidence 1:\n{record}\n**Starting point:** Not stated.\n\n## Overview\nA durable queue with fenced workers.\n\n## Definition of done\n- Stale workers cannot commit.\n\n## Milestones\nBuild the queue.\n\n## Appendix\n\n### Checks\nChecks passed.\n\n## Full contest record\n"
    );
    let saved = result::render(
        &full,
        ContestKind::BassAckwardsPrd,
        &ResultMeta {
            label: "PRD".into(),
            scope: "bass_ackwards_prd".into(),
            topic: "Queue".into(),
            ..Default::default()
        },
    );
    assert!(
        saved.starts_with("# Queue PRD\nModels: unknown · tier: unknown · Cross-check: unknown (independent verification unknown).\n\n")
            && saved.contains("A durable queue with fenced workers.")
    );
    let opening = saved.lines().take(20).collect::<Vec<_>>().join("\n");
    assert!(
        !opening.contains('{') && !opening.contains("01900000") && !opening.contains("<!--"),
        "{opening}"
    );
    assert!(saved.contains("## Requirements") && saved.contains("## Risks addressed"));
    assert!(
        saved.contains("**`\"Stale writes\"`:**")
            && saved.contains("Raised by alpha. `\"Fence result writes.\"`")
    );
    assert!(!saved.contains("Original plan") && !saved.contains("Saved evidence 1"));
}

#[test]
fn partial_prd_points_to_its_complete_machine_record_without_dumping_it() {
    let source = serde_json::json!({"endResult":"Saved evidence 1:\n{\"source\":\"01900000-0000-7000-8000-000000000001\"}"});
    let full = format!(
        "# Bass ackwards PRD\n\nNo PRD saved. State: stopped.\n\n## Full contest record\n\n### bass_ackwards_prd.setup\n\n```json\n{source}\n```\n"
    );
    let saved = result::render(&full, ContestKind::BassAckwardsPrd, &meta(true));
    let (main, appendix) = saved.split_once(result::APPENDIX_HEADING).unwrap();
    assert!(main.starts_with("# Partial result — ") && main.contains("Accepted work is retained"));
    assert!(
        !main.contains('{') && !main.contains("Saved evidence") && !main.contains("01900000"),
        "{main}"
    );
    assert!(
        !appendix.contains("<details>")
            && !appendix.contains("```json")
            && appendix
                .trim_end()
                .ends_with("Reference: `squad -r 01900000-0000-7000-8000-000000000099`")
            && !appendix.contains("01a228a1-1f30-70dd-a385-6e9fd6dd5abd")
    );
}

#[test]
fn findings_keep_distinct_evidence_and_do_not_repeat_titles_in_any_saved_result_kind() {
    use ContestKind::*;
    let title = "Stale worker can commit twice";
    let material = format!(
        "Goal\nSaved evidence 1:\n{}",
        serde_json::json!({
            "detail":{"title":title,"exploit":format!("{title}."),"raisedBy":"alpha"},
            "status":"fixed","handling":"Fence stale writes."
        })
    );
    let risks = squad_core::export::bass_ackwards_prd::readable_risks(&material);
    for kind in [
        Debate,
        Tournament,
        Grill,
        Census,
        Crosscheck,
        Survey,
        Probe,
        Forge,
        Tune,
        BassAckwardsPrd,
        Forecast,
        Decide,
        Negotiate,
        BlowItUp,
        NegativeNancy,
        Readback,
        Debugging,
        Trace,
        Rank,
    ] {
        let full = format!("# Patched queue\n\n## Overview\nA durable queue.\n{risks}");
        let saved = result::render_answers(
            &full,
            &ResultMeta {
                label: kind.as_str().into(),
                scope: kind.as_str().into(),
                topic: "Queue".into(),
                ..Default::default()
            },
        );
        let main = saved.split(result::APPENDIX_HEADING).next().unwrap();
        let risk_line = main
            .lines()
            .find(|line| line.contains(title))
            .unwrap_or_else(|| panic!("missing risk in {kind:?}: {main}"));
        assert_eq!(risk_line.matches(title).count(), 1, "{kind:?}: {risk_line}");
        assert!(
            main.contains("Raised by alpha.") && main.contains("Fence stale writes."),
            "{kind:?}: {main}"
        );
    }
    let full = format!(
        "Reasons this will fail\n\nOne risk remains.\n\n### high · R1 · {title} · 1 members · fixed\nAlready raised: 0\n\n- @alpha, before revision round 1: {title}.\n\nREVISED PLAN\n\nUse a fenced queue.\n\nWhat the revision fixed\n- R1 · addressed: Fence stale writes.\n\n## Target snapshot\nOriginal plan\n"
    );
    let saved = result::render(&full, NegativeNancy, &meta(false));
    let (main, history) = saved.split_once("## Supporting evidence").unwrap();
    assert_eq!(main.matches(title).count(), 1, "{main}");
    assert!(main.contains("Raised by alpha.") && main.contains("Fence stale writes."));
    assert!(history.contains("Evidence from @alpha, before revision round 1:"));
    assert!(history.contains(&format!("{title}.")));
}

#[test]
fn tournament_discloses_rate_limits_and_format_forfeits_once_even_without_work_errors() {
    for (reason, expected) in [
        ("rate limit HTTP 429", "was rate limited"),
        ("malformed format", "returned an unusable reply"),
        (
            "Forfeit",
            "forfeited after failing to provide a usable entry",
        ),
    ] {
        let source = format!(
            "# Tournament\n\n## Round 1 · replay 0 · bob · attempt 1\n\nForfeit: {reason}\n\n## Accepted ranking · round 1 · replay 0\n\n1. alice\n2. bob · forfeit · No critique (forfeit)\n\n## Champion: alice · trophies 1\n\n1. alice\n2. bob\n"
        );
        let saved = result::render(&source, ContestKind::Tournament, &ResultMeta::default());
        let summary = saved.split("\n\n").nth(1).unwrap().replace('\n', " ");
        assert!(
            summary.contains(&format!("bob {expected}")) && summary.contains("did not contribute"),
            "{saved}"
        );
        assert_eq!(saved.matches(expected).count(), 1, "{saved}");
        assert!(
            !saved.contains("No critique (forfeit)") && !saved.contains(" · forfeit"),
            "{saved}"
        );
    }
}

#[test]
fn skipped_format_replies_are_disclosed_once_without_internal_step_names() {
    for kind in [
        ContestKind::Forecast,
        ContestKind::Forge,
        ContestKind::Decide,
        ContestKind::Negotiate,
        ContestKind::BlowItUp,
        ContestKind::NegativeNancy,
        ContestKind::Rank,
        ContestKind::Readback,
        ContestKind::Debugging,
        ContestKind::Trace,
        ContestKind::Tune,
        ContestKind::BassAckwardsPrd,
    ] {
        let source = "# Result\n\nAccepted result from the available members.\n\n## Skipped members and steps\n\n- bob: tune.execute\n- bob: tune.mutate\n";
        let saved = result::render(source, kind, &meta(false));
        let body = saved.split(result::APPENDIX_HEADING).next().unwrap();
        assert!(
            body.replace('\n', " ")
                .contains("bob did not provide a usable reply for a required step"),
            "{kind:?}: {saved}"
        );
        assert!(
            body.replace('\n', " ").contains("did not contribute"),
            "{saved}"
        );
        assert_eq!(saved.matches("bob did not provide").count(), 1);
        assert!(!body.contains("tune.execute") && !body.contains("tune.mutate"));
    }
}

#[test]
fn saved_titles_and_long_finding_summaries_retain_complete_text() {
    let title = "A public status service with a complete deployment and recovery plan ".repeat(3);
    let finding = format!(
        "{}ends with an actionable control",
        "A long neutral finding title ".repeat(12)
    );
    let export = format!(
        "BLOW IT UP\n\nWHAT SURVIVED\n\nUnruled: treat as surviving. No accepted ruling is available.\n\n### high / likely · {finding} · risk score 9 points\n\nMitigation: Verify recovery.\n"
    );
    let saved = result::render(
        &export,
        ContestKind::BlowItUp,
        &ResultMeta {
            label: "Blow it up".into(),
            topic: title.clone(),
            ..Default::default()
        },
    );
    assert!(saved.lines().next().unwrap().contains(title.trim()));
    let summary = result::outcome_summary(&saved).unwrap();
    assert!(
        summary.contains("1 retained consolidated finding: 1 unruled"),
        "{summary}"
    );
    assert!(summary.contains(&finding), "{summary}");
    assert!(summary.ends_with("risk score 9 points."), "{summary}");
    assert!(!summary.contains('…'));
}

#[test]
fn tournament_summary_points_to_the_complete_answer_instead_of_flattening_markdown() {
    let export = "## Round 1 · replay 0 · alpha · attempt 1\n\n**Answer**\n> # A status service\n>\n> ## Recommendation\n>\n> Use replicated storage and retain audit evidence.\n\n## Accepted ranking · round 1 · replay 0\n\n1. alpha · 9/10 · Clear result.\n\n## Champion: alpha · trophies 1\n\n1. alpha\n";
    let saved = result::render(
        export,
        ContestKind::Tournament,
        &ResultMeta {
            label: "Tournament".into(),
            topic: "Status plan".into(),
            ..Default::default()
        },
    );
    let summary = result::outcome_summary(&saved).unwrap();
    assert!(summary.contains("alpha won the tournament"));
    assert!(summary.contains("complete champion answer follows below"));
    assert!(!summary.contains('#'));
    assert!(saved.contains("Use replicated storage and retain audit evidence."));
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
fn debate_judge_binding_is_in_details_while_the_summary_names_its_role() {
    let source = "# Debate\n\n## Verdict · judge fixture/judge\n\nWinner: alpha\n\n## Decision\n\nThe plan fits the brief.\n";
    let saved = result::render(source, ContestKind::Debate, &ResultMeta::default());
    let (body, details) = saved.split_once(result::APPENDIX_HEADING).unwrap();
    assert!(
        result::outcome_summary(&saved)
            .unwrap()
            .contains("assessed by the debate judge")
    );
    assert!(!body.contains("fixture/judge"));
    assert!(details.contains("fixture/judge"));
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

#[test]
fn ledger_d13_latest_billed_receipt_counts_once_per_attempt() {
    use squad_protocol::*;
    let id = ContestId::new();
    let work = WorkId::new();
    let context = ContextId("fixture-context".into());
    let events = [0.10, 0.25]
        .into_iter()
        .enumerate()
        .map(|(i, cost)| {
            let base = squad_core::router::envelope(
                EventId::new(),
                Actor::Member("alpha".parse().unwrap()),
                vec![Recipient::Me],
                EnvelopePayload::UsageRecord(UsageRecord {
                    provider_metadata: Default::default(),
                    work_id: work,
                    attempt: 1,
                    target: Target::Member("alpha".parse().unwrap()),
                    context_id: context.clone(),
                    provider_request_id: None,
                    model: Text::new("fixture/member").unwrap(),
                    started_at: chrono::Utc::now(),
                    ended_at: None,
                    outcome: UsageOutcome::Completed,
                    usage: Some(Usage {
                        input_tokens: 10,
                        output_tokens: 20,
                        cost_usd: Some(cost),
                    }),
                    estimated_cost_usd: None,
                    debate_id: None,
                    case_id: None,
                    contest_id: Some(id),
                    response_model: None,
                    day: "2026-12-04".into(),
                }),
            );
            CommittedEnvelope {
                base: base.base,
                content: base.content,
                commit: CommitFields {
                    seq: Cursor::new(i as i64 + 1).unwrap(),
                    accepted_at: chrono::Utc::now(),
                    commit_index: 0,
                    commit_size: 1,
                },
            }
        })
        .collect::<Vec<_>>();
    for kind in [
        ContestKind::Rank,
        ContestKind::Census,
        ContestKind::Negotiate,
    ] {
        let meta = result::metadata(&events, id, kind, "Topic", false);
        assert_eq!(meta.cost_usd, Some(0.25), "{kind:?}");
    }
}
