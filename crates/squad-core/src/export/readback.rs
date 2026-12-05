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
    let Some(report) = report else {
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
            return Ok(
                "# Readback\n\nNo final rewrite or accepted interpretations were recorded.\n"
                    .into(),
            );
        }
        return Ok(format!(
            "# Readback\n\nNo final rewrite was recorded. Accepted interpretations follow.\n{out}"
        ));
    };
    let report = validation::decode::<ReadbackReport>(report)
        .map_err(|_| super::ExportError::InvalidSnapshot)?;
    Ok(report_text(&report, true))
}
