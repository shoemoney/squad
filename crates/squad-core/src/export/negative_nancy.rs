//! Full human report with provenance and the complete rewritten plan.
use squad_protocol::{negative_nancy::*, *};
use std::fmt::Write;
pub fn report_text(r: &NegativeNancyReport, expanded: bool) -> String {
    report_text_for(r, expanded, true)
}
fn report_text_for(r: &NegativeNancyReport, expanded: bool, controls: bool) -> String {
    let mut out = format!("Reasons this will fail\n\n{}\n\n", r.summary);
    for (index, reason) in r.reasons.iter().enumerate() {
        let _ = writeln!(
            out,
            "### {} · {}{} · {} members · {}\nAlready raised: {}\n",
            human::label(&reason.severity),
            if expanded {
                format!("{} · ", reason.reason_id)
            } else {
                format!("Finding {} · ", index + 1)
            },
            reason.title,
            reason.member_count,
            if reason.status == ReasonStatus::FixedByRevision {
                "author proposes to address".into()
            } else {
                human::label(&reason.status)
            },
            reason.already_raised
        );
        for o in &reason.occurrences {
            let detail =
                human::distinct_finding_description(reason.title.as_str(), o.evidence.as_str())
                    .map(|text| format!(": {text}"))
                    .unwrap_or_default();
            let _ = writeln!(
                out,
                "- @{}, {} round {}{detail}",
                o.member,
                if o.after_revision {
                    "after revision"
                } else {
                    "before revision"
                },
                o.round
            );
        }
    }
    out.push_str("\nREVISED PLAN\n\n");
    out.push_str(&super::readable::visible_controls(r.revision.plan.as_str()));
    out.push_str("\n\nWhat the author proposes to address\n");
    for d in &r.revision.dispositions {
        let _ = writeln!(
            out,
            "- {} · {}: {}",
            if expanded {
                d.reason_id.to_string()
            } else {
                r.reasons
                    .iter()
                    .position(|reason| reason.reason_id == d.reason_id)
                    .map_or_else(
                        || "Finding".into(),
                        |index| format!("Finding {}", index + 1),
                    )
            },
            if d.addressed { "addressed" } else { "rejected" },
            d.why
        );
    }
    let mut rejected = Vec::new();
    for line in r.labelled_replies.iter().chain(&r.forfeits) {
        let shown = if line.contains("did not supply only failure reasons:") {
            if expanded {
                rejected.push(line.as_str());
            }
            let member = line
                .trim_start_matches('@')
                .split(',')
                .next()
                .unwrap_or("A model");
            let mut chars = member.chars();
            let name = chars
                .next()
                .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default();
            format!("{name}'s critique was off-task and was not counted")
        } else {
            line.clone()
        };
        let _ = writeln!(out, "\n{shown}");
    }
    if controls {
        let _ = writeln!(
            out,
            "\n{}\nSaved report: {}\nNext: > /save keep result · /export negative_nancy full evidence · Ctrl+C when idle: leave",
            r.summary,
            if expanded {
                r.finished
                    .saved_result_path
                    .as_deref()
                    .unwrap_or("not written; use /save to keep the result")
            } else if r.finished.saved_result_path.is_some() {
                "session folder"
            } else {
                "not written; use /save to keep the result"
            }
        );
    }
    if !rejected.is_empty() {
        out.push_str("\n## Raw answers\n\n");
        for reply in rejected {
            super::readable::verbatim(&mut out, reply);
        }
    }
    human::deduplicate_finding_descriptions(&out)
}
/// The native saved file uses the same human boundary as terminal Save.
pub fn saved_report_text(report: &NegativeNancyReport) -> String {
    saved_report_with_contributors(report, Vec::new())
}
pub fn saved_report_with_contributors(
    report: &NegativeNancyReport,
    changes: Vec<super::result::ContributorChange>,
) -> String {
    let (protected, sources) = super::owned::protect_typed(
        report,
        validation::schema::<NegativeNancyReport>(),
        "Accepted Nancy report",
    )
    .unwrap_or_else(|_| (report.clone(), Vec::new()));
    let full = report_text_for(&protected, true, false);
    super::result::render(
        &full,
        ContestKind::NegativeNancy,
        &super::result::ResultMeta {
            label: "Negative Nancy".into(),
            scope: "negative_nancy".into(),
            topic: "Revision and remaining risks".into(),
            contributor_changes: changes,
            sources,
            ..Default::default()
        },
    )
}
/// Canonical native publication uses frozen setup and the same committed facts as Save.
pub(crate) fn saved_report_with_metadata(
    report: &NegativeNancyReport,
    setup: &NegativeNancySetup,
    meta: &super::result::ResultMeta,
) -> String {
    let (protected, sources) = super::owned::protect_typed(
        report,
        validation::schema::<NegativeNancyReport>(),
        "Accepted Nancy report",
    )
    .unwrap_or_else(|_| (report.clone(), Vec::new()));
    let mut meta = meta.clone();
    meta.sources.extend(sources);
    let mut full = report_text_for(&protected, true, false);
    full.push_str("\n## Target snapshot\n\n");
    super::readable::verbatim(&mut full, &setup.target);
    full.push_str("\nScope:\n\n");
    if setup.scope.trim().is_empty() {
        full.push_str("None specified.\n");
    } else {
        super::readable::verbatim(&mut full, &setup.scope);
    }
    super::result::render(&full, ContestKind::NegativeNancy, &meta)
}

pub fn render(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
) -> Result<String, super::ExportError> {
    let mut out = String::new();
    let mut evidence = String::new();
    let mut found = false;
    let mut status = None;
    for e in &snapshot.events {
        match &e.content {
            EnvelopePayload::NegativeNancySetup(s) if s.contest_id == id => {
                found = true;
                let setup: NegativeNancySetup = serde_json::from_value(s.settings.clone())
                    .map_err(|_| super::ExportError::InvalidSnapshot)?;
                let _ = writeln!(
                    evidence,
                    "## Target snapshot\n\n{}\n\nScope: {}\n\n## Review setup\n",
                    setup.target,
                    if setup.scope.trim().is_empty() {
                        "None specified"
                    } else {
                        &setup.scope
                    }
                );
            }
            EnvelopePayload::NegativeNancyState(s) if s.contest_id == id => {
                found = true;
                status = Some(format!(
                    "Status: {}{}\n\n",
                    squad_protocol::human::label(&s.state),
                    s.terminal_reason
                        .as_ref()
                        .map(|r| format!(" · {}", squad_protocol::human::label(r)))
                        .unwrap_or_default()
                ));
                if let Some(reason) = &s.terminal_reason {
                    super::terminal_reason_archive(&mut evidence, reason);
                }
            }
            EnvelopePayload::ContestArtifact(a)
                if a.contest_id == id && a.kind == Some(ContestKind::NegativeNancy) =>
            {
                found = true;
                let body = a.body.as_ref().ok_or(super::ExportError::InvalidSnapshot)?;
                if a.artifact_kind.as_str() == "negative_nancy.report" {
                    let report: NegativeNancyReport = serde_json::from_value(body.clone())
                        .map_err(|_| super::ExportError::InvalidSnapshot)?;
                    out = report_text_for(&report, true, false);
                } else if a.artifact_kind.as_str() != "negative_nancy.case" {
                    let _ = writeln!(
                        evidence,
                        "\n## {} · {}\n\n```json\n{}\n```\n",
                        a.artifact_kind,
                        a.actor
                            .as_ref()
                            .map(ToString::to_string)
                            .unwrap_or_default(),
                        serde_json::to_string_pretty(body)
                            .map_err(|_| super::ExportError::InvalidSnapshot)?
                    );
                }
            }
            _ => {}
        }
    }
    if !found {
        return Err(super::ExportError::ContestNotFound);
    }
    if out.is_empty() {
        out.push_str(
            "# Reasons this will fail\n\nPartial evidence; the contest has no completed report.\n\n",
        );
    }
    if let Some(status) = status {
        out.push_str(&status);
    }
    out.push_str(&evidence);
    Ok(out)
}
