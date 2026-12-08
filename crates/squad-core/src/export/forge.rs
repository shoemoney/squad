//! Deterministic human report plus the accepted evidence appendix.
use squad_protocol::forge::*;
use squad_protocol::*;
use std::fmt::Write;
#[derive(Debug, Clone)]
pub struct Candidate {
    pub author: String,
    pub fusion: bool,
    pub body: String,
}
impl Candidate {
    fn label(&self) -> String {
        format!(
            "{} by @{}",
            if self.fusion { "Fusion" } else { "Original" },
            self.author
        )
    }
}

pub fn report(r: &ForgeReport) -> String {
    report_with_candidates(r, &Default::default())
}

fn report_with_candidates(
    r: &ForgeReport,
    candidates: &std::collections::BTreeMap<String, Candidate>,
) -> String {
    let name = |label: &str| {
        candidates
            .get(label)
            .map(Candidate::label)
            .or_else(|| r.sources.get(label).map(|nick| format!("Draft by @{nick}")))
            .unwrap_or_else(|| {
                r.verdict
                    .as_ref()
                    .and_then(|v| v.ranking.iter().position(|id| id == label))
                    .map_or_else(
                        || "Candidate identity was not recorded".into(),
                        |i| format!("Candidate {}", i + 1),
                    )
            })
    };
    let mut out = format!("# FORGE\n\n{}\n\n", verdict_line(r));
    super::readable::verbatim(&mut out, &r.body);
    if !candidates.is_empty() {
        out.push_str(
            "## Candidates\n\nThese labels identify the same answers throughout the report.\n\n",
        );
        for candidate in candidates.values() {
            let _ = writeln!(out, "### {}\n", candidate.label());
            super::readable::verbatim(&mut out, &candidate.body);
        }
    }
    if !r.tally.scores.is_empty() {
        out.push_str(
            "## Borda\n\n| Author | Mean points | First places | Flaw voters |\n|---|---:|---:|---:|\n",
        );
        for s in &r.tally.scores {
            let _ = writeln!(
                out,
                "| @{} | {:.2} | {} | {} |",
                s.author, s.score, s.first_places, s.flaw_voters
            );
        }
    }
    if r.provenance
        .iter()
        .any(|entry| !entry.source_labels.is_empty())
    {
        out.push_str("\n## Provenance\n\n| Element | Source draft | Author |\n|---|---|---|\n");
        for p in &r.provenance {
            for label in &p.source_labels {
                let _ = writeln!(
                    out,
                    "| {} | {} | @{} |",
                    super::readable::inline(&p.element),
                    name(label),
                    r.sources
                        .get(label)
                        .map(ToString::to_string)
                        .unwrap_or_default()
                );
            }
        }
    }
    if !r.notes.is_empty() {
        out.push_str("\n## Steals and fatal flaws\n\n");
        for n in &r.notes {
            let _ = writeln!(
                out,
                "- {}: {}{}",
                name(&n.label),
                super::readable::inline(&n.steal),
                n.fatal_flaw
                    .as_ref()
                    .map(|f| format!("; fatal flaw: {}", super::readable::inline(f)))
                    .unwrap_or_default()
            );
        }
    }
    if !r.handled_flaws.is_empty() {
        out.push_str("\n## Handled flaws\n\n");
        for f in &r.handled_flaws {
            let _ = writeln!(
                out,
                "- {}: {} — {}",
                name(&f.label),
                super::readable::inline(&f.flaw),
                super::readable::inline(&f.handling)
            );
        }
    }
    if let Some(v) = &r.verdict
        && (!v.reasons.is_empty() || !v.seam_issues.is_empty())
    {
        out.push_str("\n## Judge reasons and seams\n\n");
        for reason in &v.reasons {
            let _ = writeln!(
                out,
                "- {}: {}",
                name(&reason.label),
                super::readable::inline(&reason.reason)
            );
        }
        for seam in &v.seam_issues {
            let _ = writeln!(
                out,
                "- {}: {}",
                name(&seam.label),
                super::readable::inline(&seam.issue)
            );
        }
    }
    if !r.skipped.is_empty() {
        let _ = writeln!(out, "\n## Skipped\n\n{}", r.skipped.join("\n"));
    }

    out
}
pub fn verdict_line(r: &ForgeReport) -> String {
    if r.verdict.is_none() {
        format!(
            "No judge ruling; the highest-ballot draft by @{} is shown.",
            r.winner
        )
    } else if r.reason == "fusion_won" {
        format!("Fusion by @{} beat the best draft.", r.winner)
    } else {
        format!("The best draft by @{} stands. No fusion beat it.", r.winner)
    }
}
pub fn render(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
) -> Result<String, super::ExportError> {
    let mut artifacts = vec![];
    let mut found = false;
    let mut state = None;
    let mut brief = None;
    let mut events = snapshot.events.iter().collect::<Vec<_>>();
    events.sort_by_key(|e| e.commit.seq);
    for e in events {
        match &e.content {
            EnvelopePayload::ForgeSetup(setup) if setup.contest_id == id => {
                found = true;
                brief = Some((
                    setup.settings["brief"].as_str().unwrap_or_default(),
                    setup.settings["constraints"].as_str().unwrap_or_default(),
                ));
            }
            EnvelopePayload::ForgeState(s) if s.contest_id == id => {
                found = true;
                state = Some(s);
            }
            EnvelopePayload::ContestArtifact(a)
                if a.contest_id == id && a.kind == Some(ContestKind::Forge) =>
            {
                artifacts.push(a);
                found = true;
            }
            _ => {}
        }
    }
    if !found {
        return Err(super::ExportError::ContestNotFound);
    }
    let mut out = String::from("# FORGE\n\n");
    for a in &artifacts {
        if a.artifact_kind.as_str() == "forge.report" {
            let r: ForgeReport =
                serde_json::from_value(a.body.clone().ok_or(super::ExportError::InvalidSnapshot)?)
                    .map_err(|_| super::ExportError::InvalidSnapshot)?;
            out = report_with_candidates(
                &r,
                snapshot
                    .forge_candidates
                    .get(&id)
                    .unwrap_or(&Default::default()),
            );
            out.push_str("\n## Ballot label maps\n\n```json\n");
            out.push_str(
                &serde_json::to_string_pretty(&r.ballot_maps)
                    .map_err(|_| super::ExportError::InvalidSnapshot)?,
            );
            out.push_str("\n```\n");
        }
    }
    if let Some((text, constraints)) = brief {
        let _ = writeln!(out, "\n## Brief\n\n{text}\n\n{constraints}\n");
    }
    if let Some(s) = state {
        let _ = writeln!(
            out,
            "\nState: {}{}\n",
            squad_protocol::human::label(&s.state),
            s.terminal_reason
                .as_ref()
                .map(|r| format!(" ({})", squad_protocol::human::label(r)))
                .unwrap_or_default()
        );
        if let Some(reason) = &s.terminal_reason {
            super::terminal_reason_archive(&mut out, reason);
        }
    }
    for a in artifacts {
        if a.artifact_kind.as_str() == "forge.report" {
            continue;
        }
        let _ = writeln!(
            out,
            "\n## {} · {}\n\n```json\n{}\n```",
            a.artifact_kind,
            squad_protocol::human::actor_label(&a.actor),
            serde_json::to_string_pretty(&a.body)
                .map_err(|_| super::ExportError::InvalidSnapshot)?
        );
    }
    Ok(out)
}
