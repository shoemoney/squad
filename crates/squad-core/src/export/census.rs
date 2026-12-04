//! Human-only census evidence. Never serialize router maps or scheduling inputs.
use squad_protocol::*;
use std::fmt::Write;
pub fn report_text(report: &CensusReport) -> String {
    report_text_for(report, true, false)
}
pub fn report_text_with_details(report: &CensusReport, details: bool) -> String {
    report_text_for(report, details, true)
}
fn report_text_for(report: &CensusReport, details: bool, controls: bool) -> String {
    let mut out = format!(
        "CENSUS · pass {} · plan version {}\n\n{}\n",
        report.pass,
        report.plan_version,
        report.headline()
    );
    if !controls {
        let confirmed = report
            .gaps
            .iter()
            .filter(|gap| gap.disposition == CensusDisposition::Confirmed)
            .count();
        let unresolved = report
            .gaps
            .iter()
            .filter(|gap| gap.disposition == CensusDisposition::Unresolved)
            .count();
        let _ = writeln!(
            out,
            "Count qualifications: {confirmed} confirmed ledger gaps; {unresolved} unresolved ledger gaps; {} separate rating-stage discoveries. Unresolved gaps are not confirmed omissions.",
            report.additions.len()
        );
    }
    if report.estimate_low.is_some() {
        let _ = writeln!(out, "{CENSUS_RANGE_NOTE}");
    }
    let _ = writeln!(out, "{CENSUS_CAVEAT}");
    if report.quiet() {
        let _ = writeln!(out, "{CENSUS_QUIET}");
    }
    out.push('\n');
    for gap in &report.gaps {
        let _ = writeln!(
            out,
            "- {}: {} — {}",
            squad_protocol::human::label(&gap.disposition),
            gap.gap.omission,
            gap.gap.consequence
        );
        let _ = writeln!(
            out,
            "  Finders ({}): {} · lens: {} · accepted ratings: {} (covered {}, trivial {})",
            gap.finder_count,
            if details {
                gap.finders
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                "F7: member-by-gap details".into()
            },
            gap.gap
                .lenses
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", "),
            gap.votes,
            gap.covered,
            gap.trivial
        );
        if let Some(priority) = &gap.priority {
            let _ = writeln!(out, "  Priority: {priority}");
        }
        if gap.finder_count == 1 && gap.disposition == CensusDisposition::Confirmed {
            out.push_str("  Singleton: the other members missed this gap.\n");
        }
        for citation in &gap.citations {
            let _ = writeln!(
                out,
                "  Covered citation · {}: {}",
                citation.location, citation.quote
            );
        }
    }
    for addition in &report.additions {
        let _ = writeln!(
            out,
            "- Rating-stage discovery: {} — {}",
            addition.omission, addition.consequence
        );
    }
    for missing in &report.missing {
        let phase = match missing.step.as_str() {
            "census.hunt" => "gap search",
            "census.rate" => "gap review",
            other => other,
        };
        let _ = writeln!(out, "Missing: @{} · {phase}", missing.member);
    }
    if details {
        let _ = writeln!(
            out,
            "\nChao1 provenance: f1={}, f2={}, branch={}, unrounded U={}; found={}, estimate lower bound={}, estimate upper bound={}; input gaps: {}",
            report.f1,
            report.f2,
            report.formula_branch,
            report.unseen,
            report.found(),
            report.estimate_low.map_or("null".into(), |v| v.to_string()),
            report
                .estimate_high
                .map_or("null".into(), |v| v.to_string()),
            report
                .input_gap_ids
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    out.push_str("\nDiscovery curve\n");
    for point in &report.discovery {
        let _ = writeln!(
            out,
            "Pass {} · plan {}: new {}, cumulative {}, singletons {}",
            point.pass,
            point.plan_version,
            point.new_confirmed,
            point.cumulative_confirmed,
            point.singletons
        );
    }
    out.push_str(if controls {
        "\nSend singletons to $grill.\n"
    } else {
        "\nReview singleton findings separately.\n"
    });
    out
}
pub(super) fn render(out: &mut String, payload: &EnvelopePayload) -> bool {
    match payload {
        EnvelopePayload::CensusSetup(s) => {
            super::banner(out, crate::banner::Banner::Census);
            super::paragraph(
                out,
                &format!(
                    "Census · {} members · {} passes · {} normal calls · {} reserved attempts",
                    s.participants.len(),
                    s.passes,
                    s.normal_calls(),
                    s.reserved_calls()
                ),
            );
        }
        EnvelopePayload::CensusPlan(p) => {
            super::block(out, &format!("Plan version {}", p.version), p.text.as_str())
        }
        EnvelopePayload::CensusState(s) => {
            super::paragraph(
                out,
                &format!(
                    "Pass {} · plan {} · {}{}",
                    s.pass,
                    s.plan_version,
                    squad_protocol::human::label(&s.status),
                    s.terminal_reason
                        .as_ref()
                        .map(|r| format!(" · {}", squad_protocol::human::label(r)))
                        .unwrap_or_default()
                ),
            );
            if let Some(reason) = &s.terminal_reason {
                super::terminal_reason_archive(out, reason);
            }
        }
        EnvelopePayload::CensusHunt(h) => {
            super::heading(
                out,
                &format!("Hunt · @{} · pass {} · {}", h.member, h.pass, h.lens),
            );
            for gap in &h.output.gaps {
                super::paragraph(out, &format!("{} — {}", gap.omission, gap.consequence));
            }
        }
        EnvelopePayload::CensusLedger(l) => {
            super::heading(out, &format!("Anonymous ledger · pass {}", l.pass));
            for g in &l.output.ledger {
                super::paragraph(out, &format!("{} — {}", g.omission, g.consequence));
            }
        }
        EnvelopePayload::CensusRating(r) => {
            super::heading(out, &format!("Rating · @{} · pass {}", r.member, r.pass));
            for g in &r.output.ratings {
                super::paragraph(
                    out,
                    &format!(
                        "Gap review: {} — {}",
                        squad_protocol::human::label(&g.rating),
                        g.reason
                    ),
                );
                if let Some(c) = &g.citation {
                    super::paragraph(out, &format!("{}: {}", c.location, c.quote));
                }
            }
            for a in &r.output.additions {
                super::paragraph(
                    out,
                    &format!("Rating addition: {} — {}", a.omission, a.consequence),
                );
            }
        }
        EnvelopePayload::CensusReport(r) => super::paragraph(out, &report_text(r)),
        _ => return false,
    }
    true
}
