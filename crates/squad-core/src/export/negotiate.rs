//! Human report and complete rehearsal evidence, rendered from committed events only.
use squad_protocol::negotiate::*;
use squad_protocol::*;
use std::fmt::Write;
fn section(out: &mut String, title: &str, value: &impl serde::Serialize) {
    let _ = writeln!(out, "\n## {title}\n");
    fn prose(out: &mut String, value: &serde_json::Value, depth: usize) {
        let pad = "  ".repeat(depth);
        if value.is_null()
            || value.as_array().is_some_and(Vec::is_empty)
            || value.as_object().is_some_and(serde_json::Map::is_empty)
        {
            let _ = writeln!(out, "{pad}None.");
            return;
        }
        match value {
            serde_json::Value::Object(fields) => {
                for (key, value) in fields {
                    let label = squad_protocol::human::humanize(key);
                    if value.is_object() || value.is_array() {
                        let _ = writeln!(out, "{pad}- {label}:");
                        prose(out, value, depth + 1);
                    } else {
                        let price_limit = fields
                            .get("issue")
                            .and_then(serde_json::Value::as_str)
                            .is_some_and(|issue| issue.eq_ignore_ascii_case("price"))
                            && key.to_lowercase().contains("limit");
                        let amount = value
                            .as_f64()
                            .or_else(|| value.as_str().and_then(|s| s.parse::<f64>().ok()));
                        let text = if let (true, Some(amount)) = (price_limit, amount) {
                            format!(
                                "ceiling {}",
                                squad_protocol::human_money::usd(
                                    amount,
                                    squad_protocol::human_money::Rounding::Up
                                )
                            )
                        } else if matches!(key.as_str(), "response" | "outcome") {
                            squad_protocol::human::humanize(value.as_str().unwrap_or_default())
                        } else {
                            value
                                .as_str()
                                .map(str::to_owned)
                                .unwrap_or_else(|| squad_protocol::human::label(value))
                        };
                        let text = if text.trim().is_empty() {
                            "None"
                        } else {
                            &text
                        };
                        if value.is_string()
                            && !matches!(key.as_str(), "response" | "outcome")
                            && !(price_limit && amount.is_some())
                        {
                            let _ = writeln!(out, "{pad}- {label}:\n");
                            for line in text.lines() {
                                let _ = writeln!(out, "{pad}  > {line}");
                            }
                        } else {
                            let _ = writeln!(out, "{pad}- {label}: {text}");
                        }
                    }
                }
            }
            serde_json::Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    if item.is_object() || item.is_array() {
                        let _ = writeln!(out, "{pad}- Item {}:", i + 1);
                        prose(out, item, depth + 1);
                    } else {
                        let text = item
                            .as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| squad_protocol::human::label(item));
                        if item.is_string() {
                            let _ = writeln!(out, "{pad}- Item {}:\n", i + 1);
                            for line in text.lines() {
                                let _ = writeln!(out, "{pad}  > {line}");
                            }
                        } else {
                            let _ = writeln!(out, "{pad}- {text}");
                        }
                    }
                }
            }
            serde_json::Value::String(text) => {
                for line in text.lines() {
                    let _ = writeln!(out, "{pad}> {line}");
                }
            }
            value => {
                let _ = writeln!(out, "{pad}{}", squad_protocol::human::label(value));
            }
        }
    }
    prose(
        out,
        &serde_json::to_value(value).expect("protocol serialization"),
        0,
    );
}
pub fn outcome_label(outcome: Option<NegotiateOutcome>) -> &'static str {
    match outcome {
        Some(NegotiateOutcome::Deal) => "deal",
        Some(NegotiateOutcome::NoDeal) => "no deal",
        Some(NegotiateOutcome::Unfinished) => "unfinished",
        Some(NegotiateOutcome::Abandoned) => "abandoned",
        None => "unfinished",
    }
}
pub fn report(r: &NegotiateReport) -> String {
    let mut out = String::from(
        "# NEGOTIATE\n\nRehearsal with modelled counterparts. Hypothetical counterpart, not a fact.\n",
    );
    out.push_str(super::advice::NEGOTIATE);
    out.push_str("\n## Our side\n\n");
    super::readable::verbatim(&mut out, r.setup.our_side.as_str());
    out.push_str("\n## Known counterpart information\n\n");
    super::readable::verbatim(&mut out, r.setup.counterpart.as_str());
    out.push_str("\n## Role draw\n\n| Table | Negotiator | Counterpart | Outcome | Rounds |\n|---|---|---|---|---|\n");
    for t in &r.tables {
        let _ = writeln!(
            out,
            "| {} | @{} | @{} | {} | {} |",
            t.table,
            t.negotiator,
            t.counterpart,
            outcome_label(t.outcome),
            t.rounds_used
        );
    }
    // A stopped report can retain tables without a committed outcome. They are
    // unfinished, rather than still pending; count the same labels we display.
    let mut counts = std::collections::BTreeMap::from([
        ("deal", 0_usize),
        ("no deal", 0),
        ("unfinished", 0),
        ("abandoned", 0),
    ]);
    for table in &r.tables {
        *counts.entry(outcome_label(table.outcome)).or_default() += 1;
    }
    section(&mut out, "Outcome counts", &counts);
    if r.no_rehearsal_evidence {
        out.push_str("\nNo rehearsal evidence.\n");
    }
    section(
        &mut out,
        "Interest maps — supplied and inferred; BATNA and ZOPA",
        &r.maps,
    );
    if let Some(b) = &r.brief {
        out.push_str("\n## Strategy sheet\n\n");
        super::readable::verbatim(&mut out, b.strategy_sheet.as_str());
        out.push_str("\n## Public scenario\n\n");
        super::readable::verbatim(&mut out, b.public_scenario.as_str());
        section(
            &mut out,
            "Assumptions to confirm",
            &b.assumptions_to_confirm,
        );
        for (i, brief) in b.counterpart_briefs.iter().enumerate() {
            section(
                &mut out,
                &format!("Table {} — Hypothetical counterpart, not a fact", i + 1),
                brief,
            );
        }
    }
    out.push_str("\nOriginal our-side limits beside proposed offers:\n\n");
    super::readable::verbatim(&mut out, r.setup.our_side.as_str());
    out.push_str(super::advice::NEGOTIATE);
    section(&mut out, "Packages", &r.packages);
    for t in &r.tables {
        let _ = writeln!(
            out,
            "\n## TABLE {} — {}\n",
            t.table,
            outcome_label(t.outcome)
        );
        out.push_str(super::advice::NEGOTIATE);
        out.push_str("\nOriginal our-side limits:\n\n");
        super::readable::verbatim(&mut out, r.setup.our_side.as_str());
        for turn in &t.turns {
            let _ = writeln!(
                out,
                "\nRound {} · {} · @{}\n",
                turn.round,
                if turn.counterpart {
                    "counterpart"
                } else {
                    "negotiator"
                },
                turn.actor
            );
            section(&mut out, "Exchange", &turn.body);
        }
    }
    if let Some(p) = &r.playbook {
        out.push_str("\n## PLAYBOOK\n\n");
        out.push_str(super::advice::NEGOTIATE);
        out.push_str("\n\nOriginal our-side limits:\n\n");
        super::readable::verbatim(&mut out, r.setup.our_side.as_str());
        out.push_str("\n### Opening\n\n");
        super::readable::verbatim(&mut out, p.opening.as_str());
        out.push_str("\n### Walk-away line\n\n");
        super::readable::verbatim(&mut out, p.walk_away_line.as_str());
        section(&mut out, "Anchors", &p.anchors);
        section(
            &mut out,
            "Concession ladder — give only for",
            &p.concession_ladder,
        );
        section(&mut out, "Objections and responses", &p.objections);
        section(&mut out, "ZOPA map — modelled limits", &p.zopa_map);
        section(&mut out, "Questions to ask", &p.questions_to_ask);
        section(
            &mut out,
            "Recommendations depending on assumptions",
            &p.depends_on_assumptions,
        );
        section(
            &mut out,
            "Table notes and reservation breaches",
            &p.table_notes,
        );
        for t in r
            .tables
            .iter()
            .filter(|t| t.outcome == Some(NegotiateOutcome::Deal))
        {
            let flagged = p
                .table_notes
                .iter()
                .find(|n| n.table == t.table)
                .is_some_and(|n| !n.unrealistic_concessions.is_empty());
            let _ = writeln!(
                out,
                "\nTable {} accepted deal: hidden reservation breach flagged by judge: {}. Compliance with original limits is unverified.",
                t.table, flagged
            );
        }
    }
    if !r.skipped.is_empty() {
        section(&mut out, "Skipped members and steps", &r.skipped);
    }
    out
}
fn evidence_section(out: &mut String, title: &str, value: &impl serde::Serialize) {
    let _ = writeln!(
        out,
        "\n## {title}\n\n```json\n{}\n```",
        serde_json::to_string_pretty(value).expect("protocol serialization")
    );
}
pub fn render(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
) -> Result<String, super::ExportError> {
    let mut events = snapshot.events.iter().collect::<Vec<_>>();
    events.sort_by_key(|e| e.commit.seq);
    let mut found = false;
    let mut state = None;
    let mut artifacts = vec![];
    let mut out = String::from("# NEGOTIATE\n\nHypothetical counterpart, not a fact.\n");
    for e in events {
        match &e.content {
            EnvelopePayload::NegotiateSetup(s) if s.contest_id == id => {
                found = true;
                evidence_section(&mut out, "Setup and role draw", &s.settings);
            }
            EnvelopePayload::NegotiateState(s) if s.contest_id == id => {
                found = true;
                state = Some(s);
            }
            EnvelopePayload::ContestArtifact(a)
                if a.contest_id == id && a.kind == Some(ContestKind::Negotiate) =>
            {
                found = true;
                if a.artifact_kind.as_str() == "negotiate.report" {
                    let r: NegotiateReport = serde_json::from_value(
                        a.body.clone().ok_or(super::ExportError::InvalidSnapshot)?,
                    )
                    .map_err(|_| super::ExportError::InvalidSnapshot)?;
                    out = report(&r);
                } else {
                    artifacts.push(a);
                }
            }
            _ => {}
        }
    }
    if !found {
        return Err(super::ExportError::ContestNotFound);
    }
    if let Some(s) = state {
        let _ = writeln!(
            out,
            "\nState: {} · {}",
            squad_protocol::human::label(&s.state),
            squad_protocol::human::label(&s.terminal_reason)
        );
        if let Some(reason) = &s.terminal_reason {
            super::terminal_reason_archive(&mut out, reason);
        }
    }
    for a in artifacts {
        if a.artifact_kind.as_str() == "negotiate.roles" {
            continue;
        }
        evidence_section(
            &mut out,
            &format!(
                "{} · {} · round {}",
                a.artifact_kind,
                squad_protocol::human::actor_label(&a.actor),
                a.round.unwrap_or(0)
            ),
            &a.body,
        );
    }
    Ok(out)
}
