//! Human report and complete evidence appendix, excluding frozen provider prompts.
use squad_protocol::blow_it_up::*;
use squad_protocol::*;
use std::fmt::Write;
pub fn report_text(report: &BlowItUpReport, expanded: bool) -> String {
    let mut out = String::from("BLOW IT UP\n\nWHAT SURVIVED\n\n");
    if let Some(member) = &report.participant_judge {
        let _ = writeln!(
            out,
            "Participant {member} ruled on other members’ findings. Its own findings are Unruled, kept.\n"
        );
    }
    if report.unruled {
        out.push_str("Unruled: treat as surviving. No accepted ruling is available; Patch the holes works from these raised findings, without a verified verdict.\n\n");
    }
    if let (Some(attacks), Some(challenges), Some(participants)) = (
        report.attack_answers,
        report.challenge_answers,
        report.participants,
    ) {
        let _ = writeln!(
            out,
            "Usable answers: {attacks}/{participants} attackers (quorum 2); {challenges}/{participants} rebuttals. Missing replies did not vote.\n"
        );
    }
    let mut residual_counts = std::collections::BTreeMap::new();
    for row in &report.findings {
        let residual = row.finding.residual.as_str().trim();
        if !residual.is_empty() {
            *residual_counts.entry(residual).or_insert(0usize) += 1;
        }
    }
    for row in &report.findings {
        let f = &row.finding;
        let description = human::distinct_finding_description(f.title.as_str(), f.exploit.as_str())
            .map(|detail| format!("{detail}\n\n"))
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "### {} / {} · {} · risk score {} points\n\n{description}Blast radius: {}\n\nMitigation: {}\n\nRebuttal: {}. Residual: {}\n",
            squad_protocol::human::label(&f.severity),
            squad_protocol::human::label(&f.likelihood),
            f.title,
            row.score,
            f.blast_radius,
            f.mitigation,
            squad_protocol::human::label(&f.rebuttal_status),
            f.residual
        );
        if residual_counts
            .get(f.residual.as_str().trim())
            .is_some_and(|count| *count > 1)
        {
            out.push_str("Source quality note: this residual was supplied unchanged for multiple findings. It is generic repeated material, not a verified per-finding explanation; review its relevance.\n\n");
        }
        let _ = writeln!(
            out,
            "Blind finders: {}{}{}\n",
            row.finder_count,
            if row.lone {
                " · Lone finding: the other attackers missed this"
            } else {
                ""
            },
            if row.addition {
                " · Includes challenge-stage addition (no finder count for additions)"
            } else {
                ""
            }
        );
        if let Some(why) = &f.challenge_rejection {
            let _ = writeln!(out, "Challenges rejected: {why}\n");
        }
    }
    if report.findings.is_empty() {
        out.push_str("No surviving findings were reported. This does not establish safety.\n\n");
    }
    for v in &report.additions {
        let detail = human::distinct_finding_description(v.title.as_str(), v.exploit.as_str())
            .map(|text| format!(": {text}"))
            .unwrap_or_default();
        let _ = writeln!(out, "Addition · {}{detail}\n", v.title);
    }
    if !report.unchallenged.is_empty() {
        let _ = writeln!(
            out,
            "Unchallenged vectors ({}): the false-positive filter did not run on these.\n{}\n",
            report.unchallenged.len(),
            report
                .unchallenged
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    let _ = writeln!(
        out,
        "Killed appendix · {} vectors{}\n",
        report.killed.len(),
        if expanded { "" } else { " (collapsed)" }
    );
    if expanded {
        for k in &report.killed {
            let _ = writeln!(
                out,
                "- {} · False positive: {} of {} accepted votes; weak votes: {}\n",
                k.vector.title, k.tally.false_positive, k.tally.accepted, k.tally.weak
            );
            for q in &k.defeating_quotes {
                let _ = writeln!(out, "  Defeating quote: {q}\n");
            }
            if let Some(n) = &k.judge_note {
                let _ = writeln!(out, "  Judge note: {n}\n");
            }
        }
    }
    for skip in &report.skipped {
        let _ = writeln!(
            out,
            "Skipped @{} · {}: forfeited; no usable answer after the allowed attempts.\n",
            skip.member, skip.step
        );
    }
    out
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
            EnvelopePayload::BlowItUpSetup(s) if s.contest_id == id => {
                found = true;
                let setup: BlowItUpSetup = serde_json::from_value(s.settings.clone())
                    .map_err(|_| super::ExportError::InvalidSnapshot)?;
                let _ = writeln!(
                    evidence,
                    "## Target snapshot\n\n{}\n\nScope: {}\n\n## Private lens draw\n",
                    setup.target,
                    if setup.scope.trim().is_empty() {
                        "None specified"
                    } else {
                        &setup.scope
                    }
                );
                for (n, l) in setup.lenses {
                    let _ = writeln!(evidence, "- @{n}: {l}");
                }
            }
            EnvelopePayload::BlowItUpState(s) if s.contest_id == id => {
                found = true;
                status = Some(status_text(s));
                if let Some(reason) = &s.terminal_reason {
                    super::terminal_reason_archive(&mut evidence, reason);
                }
            }
            EnvelopePayload::ContestArtifact(a)
                if a.contest_id == id && a.kind == Some(ContestKind::BlowItUp) =>
            {
                found = true;
                let body = a.body.as_ref().ok_or(super::ExportError::InvalidSnapshot)?;
                if a.artifact_kind.as_str() == "blow_it_up.report" {
                    let report: BlowItUpReport = serde_json::from_value(body.clone())
                        .map_err(|_| super::ExportError::InvalidSnapshot)?;
                    out = report_text(&report, true);
                } else if a.artifact_kind.as_str() != "blow_it_up.case" {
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
        out.push_str("# BLOW IT UP\n\nPartial evidence; the contest has no completed report.\n\n");
    }
    if let Some(status) = status {
        out.push_str(&status);
    }
    out.push_str(&evidence);
    Ok(out)
}

fn status_text(state: &BlowItUpState) -> String {
    let reason = state
        .terminal_reason
        .as_ref()
        .filter(|reason| reason.as_str() != "reported")
        .map(|reason| format!(" · {}", human::humanize(reason.as_str())))
        .unwrap_or_default();
    format!("Status: {}{reason}\n\n", human::label(&state.state))
}

#[cfg(test)]
mod review_tests {
    use super::*;
    #[test]
    fn human_status_omits_reported_and_explains_failure_codes() {
        let mut state = BlowItUpState {
            contest_id: ContestId::new(),
            state_version: 1,
            state: BlowItUpStatus::Complete,
            step_id: None,
            round: 0,
            artifact_event_ids: vec![],
            terminal_reason: Some("reported".parse().unwrap()),
        };
        assert_eq!(status_text(&state), "Status: complete\n\n");
        state.state = BlowItUpStatus::Failed;
        state.terminal_reason = Some("insufficient_attacks".parse().unwrap());
        let shown = status_text(&state);
        assert!(shown.contains("Too few members supplied usable findings."));
        assert!(!shown.contains("insufficient_attacks"));
    }
}
