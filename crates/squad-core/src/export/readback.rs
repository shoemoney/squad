//! Human-readable evidence projection; never exports scheduling or frozen prompts.
use squad_protocol::readback::*;
use squad_protocol::*;
use std::fmt::Write;
pub fn report_text(report: &ReadbackReport, details: bool) -> String {
    let mut out = format!(
        "# READBACK\n\nResult: {}\n\n## Final spec\n\n{}\n",
        squad_protocol::human::humanize(&report.reason),
        report.final_spec
    );
    if let Some(round) = report.rounds.last()
        && let Some(ledger) = &round.ledger
    {
        let open = ledger
            .entries
            .iter()
            .filter(|entry| {
                round
                    .choices
                    .as_ref()
                    .and_then(|c| c.answers.get(&entry.entry_id))
                    .is_none()
            })
            .collect::<Vec<_>>();
        if !open.is_empty() {
            let complete = matches!(
                report.reason.as_str(),
                "no_readings_chosen" | "converged" | "rounds_complete"
            );
            let prefix = if complete { "Complete with " } else { "" };
            let recap = format!(
                "{prefix}{} open items\n\n{}\n\n",
                open.len(),
                open.iter()
                    .map(|e| format!("- {}", e.question))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            out.insert_str(0, &recap);
        }
    }
    if report.last_rewrite_not_read_back {
        out.push_str("\nThe last rewrite was not read back.\n");
    }
    out.push_str("\n## Convergence\n\n| Round | Version | Readings | Entries | Resolved | Open | Cut |\n| --- | --- | --- | --- | --- | --- | --- |\n");
    for c in &report.convergence {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} |",
            c.round,
            c.spec_version,
            c.accepted_interpretations,
            c.ledger_entries,
            c.resolved,
            c.open,
            c.cut
        );
    }
    for (i, r) in report.rounds.iter().enumerate() {
        let _ = writeln!(out, "\n## Round {}\n", i + 1);
        if details {
            let _ = writeln!(out, "### Spec version {}\n\n{}\n", i + 1, r.spec);
            for (label, reading) in &r.interpretations {
                let _ = writeln!(
                    out,
                    "### Reading · @{}\n\n{}\n",
                    r.provenance
                        .get(label)
                        .map(ToString::to_string)
                        .unwrap_or_default(),
                    reading.build
                );
                for b in &reading.behaviours {
                    let _ = writeln!(
                        out,
                        "- {} → {} (source: {})",
                        b.situation, b.behaviour, b.spec_quote
                    );
                }
                for e in &reading.edge_cases {
                    let _ = writeln!(out, "- Edge case: {} → {}", e.case, e.answer);
                }
                for a in &reading.assumptions {
                    let _ = writeln!(out, "- Assumption: {}", a.text);
                }
            }
        }
        if let Some(l) = &r.ledger {
            for (i, e) in l.entries.iter().enumerate() {
                let _ = writeln!(
                    out,
                    "### {}. {}\n\n> {}\n\n{}\n",
                    i + 1,
                    e.question,
                    e.passage,
                    e.behaviour_change
                );
                for (index, reading) in e.readings.iter().enumerate() {
                    let readers = reading
                        .source_labels
                        .iter()
                        .filter_map(|l| r.provenance.get(l))
                        .map(|n| format!("@{n}"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    let _ = writeln!(
                        out,
                        "- {}. {} — {}",
                        (b'a' + index as u8) as char,
                        reading.text,
                        readers
                    );
                }
                let chosen = r.choices.as_ref().and_then(|c| c.answers.get(&e.entry_id));
                let _ = writeln!(
                    out,
                    "\nChosen meaning: {}",
                    chosen.map_or("OPEN", String::as_str)
                );
                if let Some(change) = r
                    .rewrite
                    .as_ref()
                    .and_then(|rw| rw.changes.iter().find(|c| c.entry_id == e.entry_id))
                {
                    let _ = writeln!(
                        out,
                        "\nBefore: {}\n\nAfter: {}",
                        change.before, change.after
                    );
                }
            }
        }
        for n in &r.skipped {
            let _ = writeln!(out, "Skipped interpretation: @{n}");
        }
    }
    if details {
        out.push_str("\n## Human raw answers\n\n");
        for a in &report.raw_answers {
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
                && a.artifact_kind.as_str() == "readback.report"
                && a.audience == Some(ArtifactAudience::Human) =>
        {
            a.body.as_ref()
        }
        _ => None,
    });
    let decoded = report.and_then(|body| validation::decode::<ReadbackReport>(body).ok());
    let Some(decoded) = decoded else {
        let status = if report.is_some() {
            "The final rewrite could not be read."
        } else {
            "No final rewrite was recorded."
        };
        let mut out = String::new();
        let mut count = 0;
        for event in &snapshot.events {
            if let EnvelopePayload::ContestArtifact(artifact) = &event.content
                && artifact.contest_id == id
                && artifact.artifact_kind.as_str() == "readback.interpret"
                && artifact
                    .audience
                    .as_ref()
                    .is_none_or(|audience| *audience == ArtifactAudience::Human)
            {
                count += 1;
                let _ = writeln!(
                    out,
                    "\n## Interpretation {count} by {}\n",
                    human::label(&event.base.sender)
                );
                let body = artifact.body.as_ref().unwrap_or(&artifact.data);
                let _ = writeln!(
                    out,
                    "```json\n{}\n```",
                    serde_json::to_string_pretty(body)
                        .map_err(|_| super::ExportError::InvalidSnapshot)?
                );
            }
        }
        if count == 0 {
            return Ok(format!(
                "# Readback\n\n{status} No accepted interpretations were recorded.\n"
            ));
        }
        return Ok(format!(
            "# Readback\n\n{status} Accepted interpretations follow.\n{out}"
        ));
    };
    Ok(report_text(&decoded, true))
}

#[cfg(test)]
#[test]
fn reportless_readback_does_not_promise_missing_interpretations() {
    let document = render(&super::ExportSnapshot::default(), ContestId::new()).unwrap();
    assert!(
        document
            .contains("No final rewrite was recorded. No accepted interpretations were recorded.")
    );
    assert!(!document.contains("follow"));
}

#[cfg(test)]
#[test]
fn unread_final_report_keeps_the_accepted_interpretation() {
    let contest = ContestId::new();
    let events = ["readback.interpret", "readback.report"]
        .into_iter()
        .enumerate()
        .map(|(index, kind)| {
            let envelope = crate::router::envelope(
                EventId::new(),
                Actor::System,
                vec![Recipient::Me],
                EnvelopePayload::ContestArtifact(ContestArtifact {
                    kind: Some(ContestKind::Readback),
                    round: None,
                    actor: None,
                    audience: Some(ArtifactAudience::Human),
                    body: Some(serde_json::json!({"build": "Accepted interpretation"})),
                    contest_id: contest,
                    step_id: StepId::new(),
                    artifact_kind: kind.try_into().unwrap(),
                    work_id: None,
                    source_refs: vec![],
                    data: serde_json::Value::Null,
                }),
            );
            CommittedEnvelope {
                base: envelope.base,
                content: envelope.content,
                commit: CommitFields {
                    seq: Cursor::new((index + 1).try_into().unwrap()).unwrap(),
                    accepted_at: "2026-12-04T00:00:00Z".parse().unwrap(),
                    commit_index: 0,
                    commit_size: 1,
                },
            }
        })
        .collect::<Vec<_>>();
    for (events, title) in [
        (&events[..1], "No final rewrite was recorded."),
        (&events[..], "The final rewrite could not be read."),
    ] {
        let document = render(
            &super::ExportSnapshot {
                events: events.to_vec(),
                ..Default::default()
            },
            contest,
        )
        .unwrap();
        assert!(document.contains(title), "{document}");
        assert!(
            document.contains("Accepted interpretations follow."),
            "{document}"
        );
        assert!(
            document.contains("\"Accepted interpretation\""),
            "{document}"
        );
    }
}
