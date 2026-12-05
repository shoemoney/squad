//! Human report plus a reusable, complete tune archive from committed records.
use squad_protocol::tune::*;
use squad_protocol::*;
use std::fmt::Write;
fn case_label(label: &str) -> String {
    for (prefix, name) in [("H", "Held-out case"), ("T", "Training case")] {
        if let Some(number) = label
            .strip_prefix(prefix)
            .and_then(|number| number.parse::<u32>().ok())
        {
            return format!("{name} {}", number.max(1));
        }
    }
    squad_protocol::human::humanize(label)
}
pub fn unified_diff(original: &str, winner: &str) -> String {
    if original == winner {
        return String::new();
    }
    // A single complete hunk is a valid unified line diff and preserves every
    // byte of each line; common prefix/suffix lines are context within the hunk.
    let a: Vec<_> = original.split_inclusive('\n').collect();
    let b: Vec<_> = winner.split_inclusive('\n').collect();
    let mut out = format!(
        "--- original\n+++ winner\n@@ -1,{} +1,{} @@\n",
        a.len(),
        b.len()
    );
    for (prefix, lines) in [('-', a), ('+', b)] {
        for line in lines {
            out.push(prefix);
            out.push_str(line);
            if !line.ends_with('\n') {
                out.push_str("\n\\ No newline at end of file\n");
            }
        }
    }
    out
}
pub fn report(run: &squad_store::tune::TuneRun) -> String {
    let Some(report) = &run.report else {
        let mut out = String::from(
            "# TUNE\n\nNo final prompt has been selected.\nRetained candidates have not received a final evaluation.\n",
        );
        for (index, candidate) in run.candidates.iter().enumerate() {
            let author = candidate
                .author
                .as_ref()
                .map_or_else(|| "original prompt".into(), |nick| format!("@{nick}"));
            let _ = write!(
                out,
                "\n## Candidate {} · {} · {author}\n\n{}\n",
                index + 1,
                if candidate.generation == 0 {
                    "original prompt".into()
                } else {
                    format!("generation {}", candidate.generation)
                },
                candidate.prompt
            );
            if candidate.incomplete {
                out.push_str("\nEvaluation was incomplete; no verified score is available.\n");
            }
        }
        return out;
    };
    let mut out = format!(
        "# TUNE\n\n{}\n\nReason: {}\n\n## Winning prompt\n\n{}\n\n## Diff\n\n```diff\n{}\n```\n",
        report.result_line,
        squad_protocol::human::humanize(&report.reason),
        report.prompt,
        report.diff.trim_end_matches('\n')
    );
    let lineage = match candidate_lineage(&run.candidates, &report.winner) {
        Some(lineage) => lineage,
        None => {
            return "Saved Tune lineage is damaged; this report cannot be reconstructed. Accepted candidate evidence remains in the retained record. A known-good backup or a new evaluation is required.\n"
                .into();
        }
    };
    out.push_str("\n## Lineage\n");
    for c in lineage.into_iter().rev() {
        let _ = writeln!(
            out,
            "\n{} · {}",
            if c.generation == 0 {
                "Original prompt".into()
            } else {
                format!("Generation {}", c.generation)
            },
            c.author
                .as_ref()
                .map_or("original".into(), ToString::to_string)
        );
        for change in &c.changes {
            let _ = writeln!(
                out,
                "- {} — {} ({})",
                change.what,
                change.why,
                change
                    .targets
                    .iter()
                    .map(|label| case_label(label))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
    for holdout in [true, false] {
        let Some(record) = run.sheets.iter().rev().find(|s| s.holdout == holdout) else {
            continue;
        };
        let _ = writeln!(
            out,
            "\n## {}\n\n| Case | Criterion | Original | Winner |\n|---|---|---:|---:|",
            if holdout {
                "Held-out scores"
            } else {
                "Train scores (last sheet)"
            }
        );
        for case in &record.sheet.cases {
            let find = |candidate: &str| {
                case.outputs.iter().find(|o| {
                    record
                        .maps
                        .get(&case.case_label)
                        .and_then(|map| map.get(&o.label))
                        .is_some_and(|id| id == candidate)
                })
            };
            let original = run.candidates.first().and_then(|c| find(&c.id));
            let winner = find(&report.winner);
            if let (Some(a), Some(b)) = (original, winner) {
                for score in &a.scores {
                    if let Some(other) = b.scores.iter().find(|s| s.criterion == score.criterion) {
                        let _ = writeln!(
                            out,
                            "| {} | {} | {} | {} |",
                            case_label(&case.case_label),
                            score.criterion,
                            score.score,
                            other.score
                        );
                    }
                }
                let q = |o: &TuneOutputScore| {
                    o.scores.iter().map(|s| f64::from(s.score)).sum::<f64>()
                        / (4.0 * o.scores.len() as f64)
                };
                if q(a) - q(b) >= 0.25 - 1e-12 {
                    let _ = writeln!(
                        out,
                        "\nRegression: {} ({:.2} → {:.2}).\n",
                        case.case_label,
                        q(a),
                        q(b)
                    );
                }
                if holdout && b.scores.iter().any(|s| s.score <= 2) && !b.note.is_empty() {
                    let _ = writeln!(
                        out,
                        "\nRemaining failures · {}: {}\n",
                        case.case_label, b.note
                    );
                }
            }
        }
    }
    out.push_str("\n## Generations\n\n| Generation | Champion | Best variant | Promoted |\n|---|---|---|---|\n");
    for g in &run.generations {
        let score = |id: Option<&String>| {
            id.and_then(|id| g.scores.get(id))
                .map_or("empty".into(), |s| format!("{s:.2}"))
        };
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} |",
            g.generation,
            score(
                g.best
                    .as_ref()
                    .and_then(|id| run.candidates.iter().find(|c| &c.id == id))
                    .and_then(|c| c.parent.as_ref())
                    .or(Some(&g.champion))
            ),
            score(g.best.as_ref()),
            g.promoted
        );
    }
    if let Some(suite) = &run.suite {
        for d in &suite.dropped {
            let _ = writeln!(out, "\nDropped case {}: {}", d.case_ref, d.why);
        }
    }
    if report.reason == "holdout_unavailable"
        && let Some(suite) = &run.suite
    {
        for c in &suite.holdout {
            let _ = writeln!(
                out,
                "\nDropped held-out case {}: missing finalist execution",
                c.label
            );
        }
    }
    if let Some(h) = &run.holdout {
        for d in &h.dropped {
            let _ = writeln!(
                out,
                "\nDropped held-out case {d}: missing finalist execution"
            );
        }
    }
    for c in &run.candidates {
        if c.incomplete {
            let _ = writeln!(out, "\nIncomplete candidate {}", c.id);
        }
    }
    for n in &run.skipped_members {
        let steps: Vec<_> = run
            .skipped_steps
            .values()
            .filter(|(nick, _)| nick == n)
            .map(|(_, step)| step.as_str())
            .collect();
        let _ = writeln!(
            out,
            "\nSkipped member @{n}{}",
            if steps.is_empty() {
                String::new()
            } else {
                format!(" at {}", steps.join(", "))
            }
        );
    }
    for w in &run.skipped {
        let _ = writeln!(out, "\nSkipped work {w}");
    }
    out
}
pub fn render(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
) -> Result<String, super::ExportError> {
    let archive = saved_archive(snapshot, id);
    let Some(archive) = archive else {
        let events: Vec<_> = snapshot
            .events
            .iter()
            .filter_map(|event| match &event.content {
                EnvelopePayload::ContestArtifact(artifact) if artifact.contest_id == id => {
                    Some(serde_json::json!({
                        "artifactKind": artifact.artifact_kind,
                        "body": artifact.body.as_ref().unwrap_or(&artifact.data),
                    }))
                }
                _ => None,
            })
            .collect();
        return Ok(format!(
            "# TUNE\n\nIn progress or stopped; no final prompt is available.\n\n## Reusable suite and full archive\n\n```json\n{}\n```\n",
            serde_json::to_string_pretty(&public_archive(events.into(), id))
                .map_err(|_| super::ExportError::InvalidSnapshot)?
        ));
    };
    let run: squad_store::tune::TuneRun = serde_json::from_value(archive["tuneArchive"].clone())
        .map_err(|_| super::ExportError::InvalidSnapshot)?;
    Ok(report(&run))
}

fn saved_archive(snapshot: &super::ExportSnapshot, id: ContestId) -> Option<&serde_json::Value> {
    snapshot.events.iter().rev().find_map(|e| match &e.content {
        EnvelopePayload::ContestReport(r)
            if r.contest_id == id && r.data.get("tuneArchive").is_some() =>
        {
            Some(&r.data)
        }
        _ => None,
    })
}

/// The reusable archive is a typed export, independent of the diagnostic
/// Markdown scrubber. The scrubber treats deep serialized requests as private.
pub(super) fn reusable_archive(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
    scrub: &impl Fn(&str) -> String,
) -> Result<Option<String>, super::ExportError> {
    use serde_json::{Value, json};
    let Some(archive) = saved_archive(snapshot, id) else {
        return Ok(None);
    };
    let run: squad_store::tune::TuneRun = serde_json::from_value(archive["tuneArchive"].clone())
        .map_err(|_| super::ExportError::InvalidSnapshot)?;
    let executions: Vec<TuneExecution> = serde_json::from_value(archive["executions"].clone())
        .map_err(|_| super::ExportError::InvalidSnapshot)?;
    fn redact(value: &mut Value, scrub: &impl Fn(&str) -> String) {
        match value {
            Value::String(text) => *text = scrub(text),
            Value::Array(items) => items.iter_mut().for_each(|item| redact(item, scrub)),
            Value::Object(fields) => fields.values_mut().for_each(|item| redact(item, scrub)),
            _ => {}
        }
    }
    let mut reusable =
        serde_json::to_value(&run).map_err(|_| super::ExportError::InvalidSnapshot)?;
    if let Some(fields) = reusable.as_object_mut() {
        fields.remove("jobs");
        fields.remove("redaction");
    }
    let mut value = public_archive(
        json!({"tuneArchive": reusable, "executions": executions}),
        id,
    );
    redact(&mut value, scrub);
    let archive =
        serde_json::to_string_pretty(&value).map_err(|_| super::ExportError::InvalidSnapshot)?;
    Ok(Some(format!(
        "\n### Reusable suite and full archive\n\nThis archive includes proposals, the frozen split, candidates, executions, label maps, and lineage.\n\n{fence}json\n{archive}\n{fence}\n",
        fence = char::from(96).to_string().repeat(3)
    )))
}

/// Apply the diagnostic scrubber to JSON values so deeply nested score sheets
/// remain reusable. Strip internal identities and configuration from every record.
pub(super) fn public_archive(mut archive: serde_json::Value, id: ContestId) -> serde_json::Value {
    fn project(value: &mut serde_json::Value, id: &str) {
        use serde_json::Value;
        match value {
            Value::Object(fields) => {
                fields.retain(|key, _| {
                    let key = key.replace('_', "").to_ascii_lowercase();
                    !matches!(
                        key.as_str(),
                        "contestid"
                            | "settings"
                            | "executor"
                            | "executorbinding"
                            | "executorsettings"
                            | "binding"
                            | "authorization"
                            | "requestbody"
                            | "apikey"
                    ) && !key.contains(id)
                });
                for value in fields.values_mut() {
                    project(value, id);
                }
            }
            Value::Array(items) => {
                for item in items {
                    project(item, id);
                }
            }
            Value::String(text) if text.contains(id) => {
                *text = text.replace(id, "[retained contest]");
            }
            _ => {}
        }
    }

    squad_protocol::public_failure::sanitize_value(&mut archive);
    project(&mut archive, &id.to_string());
    archive
}

/// Explain an existing terminal code; this formatter does not assign terminal state.
pub fn failure_result_line(terminal_code: &str) -> String {
    let explanation = squad_protocol::human::humanize(terminal_code);
    format!(
        "Tune failed: {}. The train champion was not verified; committed work remains exportable.",
        explanation.trim_end_matches('.')
    )
}

#[cfg(test)]
mod human_result_tests {
    use super::*;

    #[test]
    fn archive_projection_keeps_score_sheets_and_artifacts_private() {
        let id = ContestId::new();
        let private = serde_json::json!({
            "contestId": id,
            "settings": {"raw": "private settings"},
            "executor": {"model": "private model"},
            "executorSettings": {"prompt": "private prompt"},
            "note": format!("Run {id}"),
        });
        let completed = serde_json::json!({
            "tuneArchive": {
                "setup": private,
                "sheets": [{"sheet": {"cases": [{"outputs": [{"scores": [{"score": 4}]}]}]}}]
            }
        });
        let incomplete = serde_json::json!([{"artifactKind": "tune.setup", "body": private}]);
        let scrub = |archive, description| {
            let body = format!("# Tune\n{ARCHIVE_HEADING}{description}\n```json\n{archive}\n```\n");
            let markdown = super::super::scrub_report(
                &body,
                &ExportScope::Tune,
                Some(id),
                &Default::default(),
            );
            let (_, json) = markdown.split_once("\n```json\n").unwrap();
            let (json, _) = json.split_once("\n```\n").unwrap();
            serde_json::from_str::<serde_json::Value>(json).unwrap()
        };
        let completed = scrub(completed, format!("\n{ARCHIVE_DESCRIPTION}\n"));
        let incomplete = scrub(incomplete, String::new());
        assert_eq!(
            completed["tuneArchive"]["sheets"][0]["sheet"]["cases"][0]["outputs"][0]["scores"][0]["score"],
            4
        );
        assert_eq!(incomplete[0]["artifactKind"], "tune.setup");
        for public in [completed, incomplete] {
            let json = public.to_string();
            assert!(json.contains("[retained contest]"));
            for forbidden in [
                "contestId",
                "settings",
                "executor",
                "private",
                &id.to_string(),
            ] {
                assert!(!json.contains(forbidden), "{json}");
            }
        }
    }

    #[test]
    fn failure_explains_the_stop_without_claiming_verified_scores() {
        for reason in ["judge_failed", "holdout_unavailable", "insufficient_cases"] {
            let line = failure_result_line(reason);
            assert!(!line.contains(reason));
            assert!(!line.contains(".."));
            assert!(line.contains("The train champion was not verified"));
            assert!(line.contains("committed work remains exportable"));
        }
        assert!(
            failure_result_line("judge_failed").contains("The judge could not finish this step.")
        );
    }
}

// Saved parent identities are untrusted; a cycle must not hang result/export rendering.
fn candidate_lineage<'a>(
    candidates: &'a [TuneCandidate],
    winner: &str,
) -> Option<Vec<&'a TuneCandidate>> {
    let mut lineage = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut id = Some(winner);
    while let Some(current) = id {
        if !seen.insert(current) {
            return None;
        }
        let candidate = candidates
            .iter()
            .find(|candidate| candidate.id == current)?;
        lineage.push(candidate);
        id = candidate.parent.as_deref();
    }
    Some(lineage)
}

#[cfg(test)]
mod lineage_tests {
    use super::*;
    #[test]
    fn saved_tune_lineage_rejects_cycles_and_missing_parents() {
        let mut candidates = vec![TuneCandidate {
            id: "original".into(),
            parent: None,
            generation: 0,
            author: None,
            prompt: "original prompt".into(),
            changes: vec![],
            incomplete: false,
        }];
        assert_eq!(candidate_lineage(&candidates, "original").unwrap().len(), 1);
        candidates[0].parent = Some("original".into());
        assert!(candidate_lineage(&candidates, "original").is_none());
        candidates[0].parent = Some("missing".into());
        assert!(candidate_lineage(&candidates, "original").is_none());
        let mut child = candidates[0].clone();
        child.id = "child".into();
        child.parent = Some("original".into());
        candidates[0].parent = Some("child".into());
        candidates.push(child);
        assert!(candidate_lineage(&candidates, "child").is_none());
        candidates[0].parent = None;
        assert_eq!(candidate_lineage(&candidates, "child").unwrap().len(), 2);
    }
}
