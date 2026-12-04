//! Human report and reproducible audit export from committed events only.
pub use squad_agents::agents::forecast::{revision_event_data, revision_prose_warning};
use squad_protocol::{forecast::*, *};
use std::fmt::Write;
pub fn report_text(r: &ForecastReport) -> String {
    let mut out = String::from("# FORECAST\n\n");
    let _ = writeln!(
        out,
        "{}\n\nResolution: {} — {}\nSource: {}\nVoid rule: {}\n",
        r.frame.question,
        r.frame.resolution_date,
        r.frame.resolution_criteria,
        r.frame.resolution_source,
        r.frame.void_rule
    );
    if !r.as_of.is_empty() {
        let _ = writeln!(out, "As-of date (fixed): {}\n", r.as_of);
    }
    if !r.supplied_constraints.is_empty() {
        out.push_str("Supplied resolution conditions (fixed):\n\n");
        super::readable::verbatim(&mut out, &r.supplied_constraints);
    }
    for warning in &r.constraint_warnings {
        let _ = writeln!(out, "Constraint review: {warning}\n");
    }
    out.push_str(&qualification_text(r.cruxes.as_ref()));
    for m in &r.members {
        if let Some(revision) = &m.revision {
            let body = serde_json::to_value(revision).expect("revision serializes");
            if let Some(warning) = squad_agents::agents::forecast::revision_prose_warning(&body) {
                let _ = writeln!(out, "@{}: {warning}\n", m.member);
            }
        }
    }
    out.push_str(&aggregate_text(&r.final_aggregate));
    out.push_str("\n| Member | First | Final | Revision |\n|---|---:|---:|---|\n");
    for m in &r.members {
        let _ = writeln!(
            out,
            "| {} | {}% | {}% | {}{} |",
            m.member,
            m.first.probability_pct,
            m.final_probability_pct,
            if m.not_revised {
                "not revised"
            } else {
                "revised"
            },
            if m.uncited_move {
                "; uncited move (possible herding)"
            } else {
                ""
            }
        );
    }
    if let Some(c) = &r.cruxes {
        out.push_str("\n## Cruxes\n");
        for crux in &c.cruxes {
            let _ = writeln!(
                out,
                "- {} (higher: {}; lower: {})",
                crux.text,
                crux.higher_labels.join(", "),
                crux.lower_labels.join(", ")
            );
        }
        out.push_str("\n### Forecast reference key\n\n");
        for member in &r.members {
            let _ = writeln!(
                out,
                "- {}: @{} (initial forecast {}%).",
                member.label, member.member, member.first.probability_pct
            );
        }
        let recorded = r
            .members
            .iter()
            .map(|m| m.label.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        for label in c
            .cruxes
            .iter()
            .flat_map(|c| c.higher_labels.iter().chain(&c.lower_labels))
            .collect::<std::collections::BTreeSet<_>>()
        {
            if !recorded.contains(label.as_str()) {
                let _ = writeln!(
                    out,
                    "- {label}: original source assignment was not retained; do not infer its author."
                );
            }
        }
        out.push_str("\n## Update if you see\n");
        for signpost in &c.signposts {
            let _ = writeln!(
                out,
                "- {} — {}, by {}",
                signpost.observable,
                squad_protocol::human::label(&signpost.direction),
                signpost.by_when
            );
        }
    }
    if !r.skipped.is_empty() {
        let _ = writeln!(
            out,
            "\nSkipped first forecasts: {}",
            r.skipped
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    out
}
/// Evidence limits shown before pooled estimates, including partial runs.
pub fn qualification_text(cruxes: Option<&ForecastCruxes>) -> String {
    let mut out = String::new();
    out.push_str("Model estimates, not externally calibrated probabilities; resource sufficiency is an assumption to confirm.\n\n");
    if let Some(c) = cruxes {
        out.push_str("\n## Shared assumptions\n\nModels share training data and blind spots.\n");
        for assumption in &c.shared_assumptions {
            let _ = writeln!(out, "- {assumption}");
        }
        out.push_str("\n## Weak evidence\n");
        for item in &c.weak_evidence {
            let _ = writeln!(out, "- {item}");
        }
    }
    out
}
pub fn aggregate_text(a: &ForecastAggregate) -> String {
    let mut out = String::new();
    if let Some(split) = &a.split {
        let _ = writeln!(
            out,
            "The room is split.\n\nLower side: {:.1}%; higher side: {:.1}%.\n",
            100.0 * split.lower,
            100.0 * split.higher
        );
    }
    let _ = writeln!(
        out,
        "Pooled probability: **{:.1}%**\n\nSpread of the room: {:.1}%–{:.1}%; individual range: {}%–{}%.\nThe pool is not extremised. This spread is not a confidence interval.\n",
        100.0 * a.p,
        100.0 * a.low,
        100.0 * a.high,
        a.minimum_pct,
        a.maximum_pct
    );
    out
}
pub fn render(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
) -> Result<String, super::ExportError> {
    let mut events = snapshot
        .events
        .iter()
        .filter(|e| match &e.content {
            EnvelopePayload::ContestArtifact(a) => {
                a.contest_id == id && a.kind == Some(ContestKind::Forecast)
            }
            EnvelopePayload::ForecastState(s) => s.contest_id == id,
            EnvelopePayload::ForecastSetup(s) => s.contest_id == id,
            _ => false,
        })
        .collect::<Vec<_>>();
    events.sort_by_key(|e| e.commit.seq);
    if events.is_empty() {
        return Err(super::ExportError::ContestNotFound);
    }
    let report = events.iter().rev().find_map(|e| match &e.content {
        EnvelopePayload::ContestArtifact(a) if a.artifact_kind.as_str() == "forecast.report" => a
            .body
            .clone()
            .and_then(|v| serde_json::from_value::<ForecastReport>(v).ok()),
        _ => None,
    });
    let mut out = report
        .as_ref()
        .map(report_text)
        .unwrap_or_else(|| "# FORECAST\n\nPartial run; accepted evidence retained.\n".into());
    for e in events {
        match &e.content {
            EnvelopePayload::ForecastState(s) => {
                if let Some(reason) = &s.terminal_reason {
                    let _ = writeln!(
                        out,
                        "\nOutcome: {} ({reason})",
                        squad_protocol::human::label(&s.state)
                    );
                }
            }
            EnvelopePayload::ContestArtifact(a)
                if a.artifact_kind.as_str() != "forecast.report" =>
            {
                let body = a.body.as_ref().ok_or(super::ExportError::InvalidSnapshot)?;
                if a.artifact_kind.as_str() == "forecast.aggregate" && report.is_none() {
                    let aggregate: ForecastAggregate = serde_json::from_value(body.clone())
                        .map_err(|_| super::ExportError::InvalidSnapshot)?;
                    let cruxes = snapshot.events.iter().rev().find_map(|e| match &e.content {
                        EnvelopePayload::ContestArtifact(a)
                            if a.contest_id == id
                                && a.artifact_kind.as_str() == "forecast.cruxes" =>
                        {
                            a.body.as_ref().and_then(|v| {
                                serde_json::from_value::<ForecastCruxes>(v.clone()).ok()
                            })
                        }
                        _ => None,
                    });
                    out.push_str(&qualification_text(cruxes.as_ref()));
                    out.push_str(&aggregate_text(&aggregate));
                }
                if a.artifact_kind.as_str() == "forecast.revise"
                    && let Some(warning) =
                        squad_agents::agents::forecast::revision_prose_warning(body)
                {
                    let _ = writeln!(out, "\n{warning}\n");
                }
                let _ = writeln!(
                    out,
                    "\n## {} — {} — {}\n\n```json\n{}\n```",
                    a.artifact_kind,
                    squad_protocol::human::actor_label(&a.actor),
                    e.commit.accepted_at,
                    serde_json::to_string_pretty(
                        &if a.artifact_kind.as_str() == "forecast.revise" {
                            revision_event_data(body)
                        } else {
                            body.clone()
                        }
                    )
                    .map_err(|_| super::ExportError::InvalidSnapshot)?
                );
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Same numeric-prose and evidence disclosures for standalone JSON results.
pub fn event_data(kind: &str, body: &serde_json::Value) -> serde_json::Value {
    if kind == "forecast.revise" {
        return revision_event_data(body);
    }
    let mut data = body.clone();
    if kind == "forecast.report" {
        let warnings: Vec<_> = body["members"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| {
                revision_prose_warning(&m["revision"]).map(|warning| {
                    format!("@{}: {warning}", m["member"].as_str().unwrap_or("member"))
                })
            })
            .collect();
        data["warnings"] = serde_json::json!(warnings);
    }
    if matches!(kind, "forecast.report" | "forecast.aggregate") {
        data["evidenceQualification"] = serde_json::json!(
            "Model estimates, not externally calibrated probabilities; resource sufficiency is an assumption to confirm."
        );
    }
    data
}
