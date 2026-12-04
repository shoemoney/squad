//! Markdown report assembled only from committed debugging evidence.
use squad_protocol::debugging::*;
use squad_protocol::*;
use std::fmt::Write;
pub const NO_PATCH: &str = "No patch: the evidence does not yet isolate a cause.";
/// Stable display binding shared with row styling in the terminal.
pub fn hypothesis_label(report: &DebuggingReport, id: &str) -> String {
    report
        .differential
        .iter()
        .position(|h| h.hypothesis.hypothesis_id == id)
        .map_or_else(
            || "Unresolved hypothesis".into(),
            |i| format!("Hypothesis {}", i + 1),
        )
}
/// Shared action-boundary copy for terminal and headless human requests.
pub fn action_prompt(limits: &str, instruction: &str, effort: &str, safety: &str) -> String {
    format!(
        "{}\nOriginal limits:\n{limits}\nCheck these limits first. /continue records an unknown result; /stop stops, or revise the brief.\n\nRUN THE TEST\n{instruction}\nEffort: {effort} · Model safety label: {safety}\n/answer O1 <what you saw>",
        super::advice::DEBUG
    )
}
pub fn report_text(r: &DebuggingReport, details: bool) -> String {
    let hypothesis_name = |id: &str| hypothesis_label(r, id);
    let explain = |text: &str| {
        if details {
            let mut source = String::new();
            super::readable::verbatim(&mut source, text);
            return source;
        }
        let mut text = narrative(text);
        for h in &r.differential {
            text = super::readable::replace_public_reference(
                &text,
                &h.hypothesis.hypothesis_id,
                &hypothesis_name(&h.hypothesis.hypothesis_id),
            );
        }
        text
    };
    let mut out = format!(
        "# DEBUG\n\nResult: {}\n\n## Brief\n\n{}\n\nLimits: {}\n\n## DIFFERENTIAL\n\n| ID | Cause | Status | Consistent results | Failed prediction |\n| --- | --- | --- | --- | --- |\n",
        squad_protocol::human::humanize(&r.reason),
        r.brief,
        r.limits
    );
    out.insert_str(
        "# DEBUG\n\n".len(),
        &format!("{}\n\n", super::advice::DEBUG_SUMMARY),
    );
    for h in &r.differential {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} |",
            hypothesis_name(&h.hypothesis.hypothesis_id),
            h.hypothesis.cause.replace('|', "\\|"),
            if h.status == DebuggingHypothesisStatus::Live {
                "live"
            } else {
                "eliminated"
            },
            h.consistent_results,
            h.failed_prediction
                .as_deref()
                .filter(|text| !text.trim().is_empty())
                .unwrap_or("None recorded")
        );
    }
    for round in &r.rounds {
        let outcome_name = |id: &str| {
            round
                .selection
                .as_ref()
                .and_then(|selection| {
                    selection
                        .outcomes
                        .iter()
                        .position(|outcome| outcome.label == id)
                })
                .map_or_else(|| id.to_owned(), |i| format!("Outcome {}", i + 1))
        };
        let test_name = |reference: &str| {
            reference
                .split_once(':')
                .and_then(|(label, local)| {
                    round
                        .proposals
                        .get(label)?
                        .tests
                        .iter()
                        .find(|test| test.local_id == local)
                })
                .map_or_else(
                    || "Unresolved proposal".to_owned(),
                    |test| test.test.clone(),
                )
        };
        let _ = writeln!(out, "\n## ROUND {}\n", round.round);
        if let Some(s) = &round.selection {
            let _ = writeln!(
                out,
                "{}\n\nOriginal limits:\n{}\n\nRecorded selected procedure (not the model's later narrative):\n\nRUN THE TEST: {}\n",
                super::advice::DEBUG,
                r.limits,
                s.instruction
            );
            for o in &s.outcomes {
                let _ = writeln!(out, "- {}: {}", outcome_name(&o.label), o.description);
            }
        }
        if let Some(result) = &round.result {
            let _ = writeln!(
                out,
                "\nRESULT: {}{}\n\n{}",
                outcome_name(&result.outcome),
                if result.unexpected {
                    " (unexpected)"
                } else {
                    ""
                },
                result.evidence
            );
        } else {
            out.push_str("\nResult not recorded.\n");
        }
        for p in round.proposals.values() {
            for t in &p.tests {
                if details || t.safety == DebuggingSafety::Risky {
                    let _ = writeln!(
                        out,
                        "\nProposed test · {} · {}\n{}\n{}",
                        squad_protocol::human::label(&t.safety),
                        squad_protocol::human::label(&t.effort),
                        t.test,
                        t.procedure
                    );
                    out.push_str("\nPossible outcomes:\n");
                    for (index, outcome) in t.outcomes.iter().enumerate() {
                        let _ = writeln!(out, "- Outcome {}: {}", index + 1, outcome);
                    }
                    for prediction in &t.predictions {
                        let _ = writeln!(
                            out,
                            "- {}: {}",
                            hypothesis_name(&prediction.hypothesis_id),
                            prediction.outcome.as_deref().unwrap_or_else(|| prediction
                                .cannot_predict_reason
                                .as_deref()
                                .unwrap_or("Cannot make a prediction"))
                        );
                    }
                }
            }
        }
        if let Some(s) = &round.selection {
            for n in &s.not_selected {
                let _ = writeln!(out, "Not selected {}:\n", test_name(&n.test_ref));
                for line in n.why.lines() {
                    let _ = writeln!(out, "> {line}");
                }
                out.push('\n');
            }
        }
    }
    if let Some(n) = &r.narrative {
        let _ = writeln!(
            out,
            "\n## Report\n\nModel summary; not checked against the recorded procedure.\n\n{}\n\nNext test: {}",
            explain(n.summary.as_str()),
            n.next_test.as_deref().unwrap_or("None proposed")
        );
        if r.patch_allowed {
            if let Some(p) = &n.patch {
                let _ = writeln!(out, "\n## Suggested patch\n\n{p}\n\n{}", n.patch_rationale);
            } else {
                out.push_str("\nNo patch proposed.\n");
            }
        } else {
            let _ = writeln!(out, "\n{NO_PATCH}");
        }
        for risk in &n.risks {
            if details {
                let _ = writeln!(out, "Risk:\n\n{}", explain(risk.as_str()));
            } else {
                let _ = writeln!(out, "- Risk: {}", explain(risk.as_str()));
            }
        }
    } else if !r.patch_allowed {
        let _ = writeln!(out, "\n{NO_PATCH}");
    }
    for q in &r.quotes {
        if q.unanchored {
            let _ = writeln!(out, "Unanchored quote (not evidence): {}", q.quote);
        }
    }
    for skip in &r.skipped {
        let _ = writeln!(out, "Skipped: {skip}");
    }
    if details {
        out.push_str("\n## Hypothesis tables\n");
        for (label, t) in &r.tables {
            let _ = writeln!(
                out,
                "\nSource · @{}",
                r.provenance
                    .get(label)
                    .map(ToString::to_string)
                    .unwrap_or_default()
            );
            for h in &t.hypotheses {
                let _ = writeln!(
                    out,
                    "- {} · {}\n  Supporting: {}\n  Contradicting: {}",
                    h.cause,
                    squad_protocol::human::label(&h.prior),
                    squad_protocol::human::list_label(&h.supporting),
                    squad_protocol::human::list_label(&h.contradicting)
                );
            }
        }
        out.push_str("\n## Raw answers\n");
        for a in &r.raw_answers {
            let _ = writeln!(out, "- {a}");
        }
    }
    out
}
pub fn render(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
) -> Result<String, super::ExportError> {
    let report = snapshot.events.iter().rev().find_map(|e| match &e.content {
        EnvelopePayload::ContestArtifact(a)
            if a.contest_id == id
                && a.artifact_kind.as_str() == "debug.report"
                && a.audience == Some(ArtifactAudience::Human)
                && a.body.as_ref().is_some_and(|b| b.get("brief").is_some()) =>
        {
            a.body.as_ref()
        }
        _ => None,
    });
    if let Some(report) = report {
        let r = validation::decode::<DebuggingReport>(report)
            .map_err(|_| super::ExportError::InvalidSnapshot)?;
        let mut out = report_text(&r, true);
        // A stop may arrive between acceptance and the parallel barrier. Those
        // accepted outputs remain evidence even when no run snapshot consumed them.
        out.push_str("\n## Accepted step artifacts\n");
        for e in &snapshot.events {
            if let EnvelopePayload::ContestArtifact(a) = &e.content
                && a.contest_id == id
                && a.audience == Some(ArtifactAudience::Human)
                && a.work_id.is_some()
            {
                let _ = writeln!(
                    out,
                    "\n### {} · round {}\n\n```json\n{}\n```",
                    a.artifact_kind,
                    a.round.unwrap_or_default(),
                    serde_json::to_string_pretty(a.body.as_ref().unwrap_or(&a.data))
                        .unwrap_or_default()
                );
            }
        }
        return Ok(out);
    }
    // A human wait has no final report yet: expose every committed artifact and raw answer.
    let mut out = String::from("# DEBUG — in progress\n");
    let mut found = false;
    for e in &snapshot.events {
        match &e.content {
            EnvelopePayload::DebuggingSetup(s) if s.contest_id == id => {
                found = true;
                let _ = writeln!(
                    out,
                    "\nBrief: {}\nLimits: {}",
                    s.settings["brief"], s.settings["limits"]
                );
            }
            EnvelopePayload::ContestArtifact(a)
                if a.contest_id == id && a.audience == Some(ArtifactAudience::Human) =>
            {
                let _ = writeln!(
                    out,
                    "\n## {}\n\n```json\n{}\n```",
                    a.artifact_kind,
                    serde_json::to_string_pretty(a.body.as_ref().unwrap_or(&a.data))
                        .unwrap_or_default()
                );
            }
            EnvelopePayload::ContestHumanRequested(h) if h.pending.contest_id == id => {
                let _ = writeln!(
                    out,
                    "\n{}\n{}",
                    h.pending.prompt,
                    h.pending.items.join("\n")
                );
            }
            EnvelopePayload::ContestHumanAnswered(a) if a.contest_id == id => {
                let _ = writeln!(
                    out,
                    "\nRaw answer: {}",
                    a.text.as_deref().unwrap_or("/continue")
                );
            }
            _ => {}
        }
    }
    if found {
        Ok(out)
    } else {
        Err(super::ExportError::ContestNotFound)
    }
}

/// Compact live-screen wording only. Full exports bypass this conversion and
/// quote the authored narrative byte for byte.
fn narrative(text: &str) -> String {
    let text = regex::Regex::new(r"failedPrediction\s*[:=]?\s*null")
        .expect("constant nullable field")
        .replace_all(text, "no failed prediction recorded");
    text.replace("consistentResults", "consistent results ")
        .replace("failedPrediction", "failed prediction ")
}
