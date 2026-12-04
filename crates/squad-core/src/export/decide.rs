//! Human report and complete committed provenance for Decide.
use squad_protocol::{decide::*, *};
use std::fmt::Write;
pub fn matrix_text(m: &DecideMatrix) -> String {
    matrix_text_names(m, &str::to_owned, &str::to_owned)
}
fn matrix_text_names(
    m: &DecideMatrix,
    option: &impl Fn(&str) -> String,
    criterion: &impl Fn(&str) -> String,
) -> String {
    let mut s = String::new();
    if let Some(w) = &m.winner {
        writeln!(s, "Winner: {}", option(w)).expect("string");
    } else if let [first, second, ..] = m.ranking.as_slice() {
        writeln!(
            s,
            "Too close to call between {} and {}.",
            option(&first.option_id),
            option(&second.option_id)
        )
        .expect("string");
    }
    writeln!(
        s,
        "{} · margin {:.2} points · {} members rank the leader first.",
        if m.robust { "robust" } else { "fragile" },
        m.margin,
        m.member_support
    )
    .expect("string");
    s.push_str("\n| Option | Total points |\n|---|---:|\n");
    for t in &m.ranking {
        writeln!(s, "| {} | {:.2} |", option(&t.option_id), t.total).expect("string");
    }
    s.push_str("\nSCORES (* contested: score range ≥ 4)\n\n| Criterion |");
    for t in &m.ranking {
        write!(s, " {} |", option(&t.option_id)).expect("string");
    }
    s.push_str("\n|---|");
    for _ in &m.ranking {
        s.push_str("---:|");
    }
    s.push('\n');
    let mut cs = vec![];
    for c in &m.cells {
        if !cs.contains(&c.criterion_id) {
            cs.push(c.criterion_id.clone());
        }
    }
    for c in cs {
        write!(s, "| {} |", criterion(&c)).expect("string");
        for o in &m.ranking {
            let cell = m
                .cells
                .iter()
                .find(|x| x.option_id == o.option_id && x.criterion_id == c);
            let Some(cell) = cell else {
                s.push_str(" unavailable |");
                continue;
            };
            write!(
                s,
                " {:.2}{} |",
                cell.median,
                if cell.contested { "*" } else { "" }
            )
            .expect("string");
        }
        s.push('\n');
    }
    s.push_str("\nWHAT FLIPS IT\n\n");
    if m.leave_one_out.is_empty() {
        s.push_str("No criterion-removal scenarios found.\n");
    } else {
        s.push_str("Criterion-removal scenarios (including unchanged leaders):\n\n| Removed criterion | Ranking |\n|---|---|\n");
    }
    for l in &m.leave_one_out {
        writeln!(
            s,
            "| {} | {} |",
            criterion(&l.criterion_id),
            l.ranking
                .iter()
                .map(|x| format!("{} ({:.2} points)", option(&x.option_id), x.total))
                .collect::<Vec<_>>()
                .join(" > ")
        )
        .expect("string");
    }
    if m.flips.is_empty() {
        s.push_str("\nWeight changes that flip the leader: None found.\n");
    } else {
        s.push_str("\n| Criterion | Rival | Overtakes when weight |\n|---|---|---:|\n");
    }
    for f in &m.flips {
        writeln!(
            s,
            "| {} | {} | {} {:.4}% |",
            criterion(&f.criterion_id),
            option(&f.rival_option_id),
            if f.above { "above" } else { "below" },
            100.0 * f.threshold
        )
        .expect("string");
    }
    s
}
/// Readable report for the terminal; the export retains the original identifiers.
pub fn report_text(r: &DecideReport) -> String {
    let option = |id: &str| {
        r.options.iter().find(|o| o.option_id == id).map_or_else(
            || {
                r.matrix
                    .ranking
                    .iter()
                    .position(|row| row.option_id == id)
                    .map_or_else(
                        || "Option unavailable".into(),
                        |i| format!("Option {}", i + 1),
                    )
            },
            |o| o.name.clone(),
        )
    };
    let criterion = |id: &str| {
        r.rubric
            .kept
            .iter()
            .find(|c| c.criterion.criterion_id == id)
            .map_or_else(
                || {
                    r.matrix
                        .cells
                        .iter()
                        .map(|cell| &cell.criterion_id)
                        .collect::<std::collections::BTreeSet<_>>()
                        .iter()
                        .position(|key| key.as_str() == id)
                        .map_or_else(
                            || "Criterion unavailable".into(),
                            |i| format!("Criterion {}", i + 1),
                        )
                },
                |c| c.criterion.name.clone(),
            )
    };
    let mut out = String::from("DECIDE\n\nOPTIONS\n");
    for o in &r.options {
        if o.description.trim().is_empty() {
            writeln!(out, "- {}", o.name).expect("string");
        } else {
            writeln!(out, "- {} — {}", o.name, o.description).expect("string");
        }
    }
    out.push_str("\nRUBRIC\n\n");
    for c in &r.rubric.kept {
        writeln!(
            out,
            "- {}: {} (weight {:.0}%; support {})",
            c.criterion.name,
            c.criterion.definition,
            c.weight * 100.0,
            c.support
        )
        .expect("string");
    }
    out.push('\n');
    out.push_str(&matrix_text_names(&r.matrix, &option, &criterion));
    for c in &r.rubric.dropped {
        writeln!(
            out,
            "\nDropped criterion: {} (support {})",
            c.criterion.name, c.support
        )
        .expect("string");
    }
    if let Some(e) = &r.explanation {
        out.push_str("\nFlip conditions\n");
        if e.flip_conditions.is_empty() {
            out.push_str("None found.\n");
        }
        for f in &e.flip_conditions {
            writeln!(
                out,
                "- {} / {}: {}",
                criterion(&f.criterion_id),
                option(&f.rival_option_id),
                f.text
            )
            .expect("string");
        }
        out.push_str("\nDissents\n");
        if e.dissents.is_empty() {
            out.push_str("None found.\n");
        }
        for d in &e.dissents {
            writeln!(
                out,
                "- {}: {} ({})",
                option(&d.option_id),
                d.text,
                d.cell_refs
                    .iter()
                    .map(|c| format!("{} / {}", option(&c.option_id), criterion(&c.criterion_id)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
            .expect("string");
        }
        out.push_str("\nEvidence gaps\n");
        if e.evidence_gaps.is_empty() {
            out.push_str("None found.\n");
        }
        for gap in &e.evidence_gaps {
            writeln!(out, "- {gap}").expect("string");
        }
    }
    if !r.skipped.is_empty() {
        writeln!(out, "\nSkipped members: {}", r.skipped.join(", ")).expect("string");
    }
    out
}
pub fn render(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
) -> Result<String, super::ExportError> {
    let mut events = snapshot.events.iter().collect::<Vec<_>>();
    events.sort_by_key(|e| e.commit.seq);
    let found = events
        .iter()
        .any(|e| matches!(&e.content,EnvelopePayload::DecideSetup(s) if s.contest_id==id));
    if !found {
        return Err(super::ExportError::ContestNotFound);
    }
    let mut out = String::from("# Decide\n\n");
    if let Some(state) = events.iter().rev().find_map(|event| match &event.content {
        EnvelopePayload::DecideState(state) if state.contest_id == id => Some(state),
        _ => None,
    }) {
        writeln!(
            out,
            "Status: {}\n",
            squad_protocol::human::label(&state.state)
        )
        .expect("string");
    }
    let artifacts = events
        .iter()
        .filter_map(|e| match &e.content {
            EnvelopePayload::ContestArtifact(a)
                if a.contest_id == id
                    && a.kind == Some(ContestKind::Decide)
                    && a.audience == Some(ArtifactAudience::Human) =>
            {
                Some(a)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    if let Some(a) = artifacts
        .iter()
        .find(|a| a.artifact_kind.as_str() == "decide.report")
    {
        let r: DecideReport =
            serde_json::from_value(a.body.clone().ok_or(super::ExportError::InvalidSnapshot)?)
                .map_err(|_| super::ExportError::InvalidSnapshot)?;
        out.push_str(&report_text(&r));
    } else if let Some(a) = artifacts
        .iter()
        .find(|a| a.artifact_kind.as_str() == "decide.matrix")
    {
        let m: DecideMatrix =
            serde_json::from_value(a.body.clone().ok_or(super::ExportError::InvalidSnapshot)?)
                .map_err(|_| super::ExportError::InvalidSnapshot)?;
        let mut options = std::collections::BTreeMap::new();
        let mut criteria = std::collections::BTreeMap::new();
        for event in &events {
            if let EnvelopePayload::DecideSetup(setup) = &event.content
                && setup.contest_id == id
                && let Some(value) = setup.settings.get("options")
                && let Ok(named) = serde_json::from_value::<Vec<DecideOption>>(value.clone())
            {
                for option in named {
                    options.insert(option.option_id, option.name);
                }
            }
        }
        for artifact in &artifacts {
            let Some(body) = artifact.body.as_ref() else {
                continue;
            };
            match artifact.artifact_kind.as_str() {
                "decide.shortlist" => {
                    let named: DecideShortlist = serde_json::from_value(body.clone())
                        .map_err(|_| super::ExportError::InvalidSnapshot)?;
                    for option in named.options {
                        options.insert(option.option_id, option.name);
                    }
                }
                "decide.freeze" => {
                    let named: DecideFreeze = serde_json::from_value(body.clone())
                        .map_err(|_| super::ExportError::InvalidSnapshot)?;
                    for criterion in named.criteria {
                        criteria.insert(criterion.criterion_id, criterion.name);
                    }
                }
                "decide.rubric" => {
                    let named: DecideRubric = serde_json::from_value(body.clone())
                        .map_err(|_| super::ExportError::InvalidSnapshot)?;
                    for c in named.kept.into_iter().chain(named.dropped) {
                        criteria.insert(c.criterion.criterion_id, c.criterion.name);
                    }
                }
                _ => {}
            }
        }
        out.push_str(&matrix_text_names(
            &m,
            &|id| {
                options.get(id).cloned().unwrap_or_else(|| {
                    format!(
                        "Option {}",
                        m.ranking
                            .iter()
                            .position(|row| row.option_id == id)
                            .unwrap_or(0)
                            + 1
                    )
                })
            },
            &|id| {
                criteria
                    .get(id)
                    .cloned()
                    .unwrap_or_else(|| "Criterion unavailable".into())
            },
        ));
    }
    // Human evidence is projected from the accepted typed records before the
    // archive boundary, so the shareable builder retains every definition and score.
    let report = artifacts
        .iter()
        .find(|a| a.artifact_kind.as_str() == "decide.report")
        .and_then(|a| a.body.clone())
        .and_then(|v| serde_json::from_value::<DecideReport>(v).ok());
    let option = |id: &str| {
        report
            .as_ref()
            .and_then(|r| r.options.iter().find(|o| o.option_id == id))
            .map_or("Option not named in retained report", |o| o.name.as_str())
    };
    let criterion = |id: &str| {
        report
            .as_ref()
            .and_then(|r| {
                r.rubric
                    .kept
                    .iter()
                    .chain(&r.rubric.dropped)
                    .find(|c| c.criterion.criterion_id == id)
            })
            .map_or("Criterion not named in retained report", |c| {
                c.criterion.name.as_str()
            })
    };
    out.push_str("\n## Accepted criterion and scoring evidence\n\n");
    let mut recorded = false;
    for artifact in &artifacts {
        let Some(body) = artifact.body.as_ref() else {
            continue;
        };
        if artifact.artifact_kind.as_str() == "decide.criteria" {
            let proposal: DecideCriteria = serde_json::from_value(body.clone())
                .map_err(|_| super::ExportError::InvalidSnapshot)?;
            for c in proposal.criteria {
                recorded = true;
                let _ = writeln!(
                    out,
                    "### Criterion proposed by {}\n",
                    squad_protocol::human::actor_label(&artifact.actor)
                );
                super::readable::verbatim(&mut out, &c.name);
                super::readable::verbatim(&mut out, &c.definition);
                let _ = writeln!(out, "Proposed weight: {}\n", c.weight);
            }
        } else if artifact.artifact_kind.as_str() == "decide.score" {
            let scores: DecideScores = serde_json::from_value(body.clone())
                .map_err(|_| super::ExportError::InvalidSnapshot)?;
            for cell in scores.cells {
                recorded = true;
                let _ = writeln!(
                    out,
                    "### Score by {}\n\n{} / {}: {}\n",
                    squad_protocol::human::actor_label(&artifact.actor),
                    option(&cell.option_id),
                    criterion(&cell.criterion_id),
                    cell.score
                );
                if cell.evidence.trim().is_empty() {
                    out.push_str("Evidence: None recorded.\n");
                } else {
                    out.push_str("Evidence:\n\n");
                    super::readable::verbatim(&mut out, &cell.evidence);
                }
            }
        }
    }
    if !recorded {
        out.push_str("None recorded.\n");
    }
    out.push_str("\n## Committed proposals and tally inputs\n\n");
    for a in artifacts {
        writeln!(
            out,
            "### {} · {}\n\n```json\n{}\n```\n",
            a.artifact_kind,
            squad_protocol::human::actor_label(&a.actor),
            serde_json::to_string_pretty(
                a.body.as_ref().ok_or(super::ExportError::InvalidSnapshot)?
            )
            .map_err(|_| super::ExportError::InvalidSnapshot)?
        )
        .expect("string");
    }
    Ok(out)
}
