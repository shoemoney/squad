//! Explicit public typed artifacts; private permutations and raw work never render.
use squad_protocol::*;
use std::fmt::Write;
pub(super) fn render(payload: &EnvelopePayload) -> Option<String> {
    let mut out = String::new();
    match payload {
        EnvelopePayload::CrosscheckSetup(s) => {
            let _ = writeln!(
                out,
                "## CROSSCHECK · {}\n\nPlan version {}\n\n{}\n",
                s.contest_id, s.plan_version, s.plan
            );
            if let Some(goal) = &s.goal {
                let _ = writeln!(out, "Goal: {}\n", goal.goal);
                for c in &goal.constraints {
                    let _ = writeln!(out, "- Constraint: {c}");
                }
            }
        }
        EnvelopePayload::CrosscheckState(s) => {
            let _ = writeln!(
                out,
                "### Crosscheck {} · version {}\n",
                squad_protocol::human::label(&s.status),
                s.state_version
            );
        }
        EnvelopePayload::CrosscheckPreflight(p) => {
            let _ = writeln!(
                out,
                "{} normal calls; {} reserved attempts; extraction {}.\n",
                p.base.estimate.model_calls, p.reserved_attempts, p.extraction_required
            );
        }
        EnvelopePayload::CrosscheckGoal(s) => {
            let _ = writeln!(out, "### Extracted goal\n\n{}\n", s.goal.goal);
            for c in &s.goal.constraints {
                let _ = writeln!(out, "- Constraint: {c}");
            }
            for u in &s.goal.uncertainties {
                let _ = writeln!(out, "- Uncertainty: {u}");
            }
        }
        EnvelopePayload::CrosscheckInventory(s) => {
            let _ = writeln!(
                out,
                "### Inventory · {} · {}\n",
                s.member,
                squad_protocol::human::label(&s.lens)
            );
            for i in &s.response.items {
                let display = legacy_case(i.item.as_str()).unwrap_or_else(|| i.item.to_string());
                let _ = writeln!(out, "- {}: {} — {}", i.local_id, display, i.rationale);
            }
            preserve_case_labels(
                &mut out,
                s.contest_id,
                &s.response
                    .items
                    .iter()
                    .map(|item| item.item.clone())
                    .collect::<Vec<_>>(),
            );
        }
        EnvelopePayload::CrosscheckGrid(g) => {
            let _ = writeln!(
                out,
                "### Grid v{} · {} retained · {} omitted by 200-cell cap\n",
                g.grid_version,
                g.cells.len(),
                g.omitted.len()
            );
            for item in &g.items {
                let _ = writeln!(
                    out,
                    "- Normalized {} · {}: {} · sources {}",
                    item.id,
                    squad_protocol::human::label(&item.lens),
                    legacy_case(item.item.as_str()).unwrap_or_else(|| item.item.to_string()),
                    item.source_item_ids
                        .iter()
                        .map(|s| s.local_id.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
            preserve_case_labels(
                &mut out,
                g.contest_id,
                &g.items
                    .iter()
                    .map(|item| item.item.clone())
                    .collect::<Vec<_>>(),
            );
            for c in &g.cells {
                let _ = writeln!(
                    out,
                    "- {} · {} · {} · reviewer {} · contributors {}",
                    c.cell_id,
                    c.key,
                    case_labels(&c.items),
                    c.reviewer
                        .as_ref()
                        .map(|n| n.as_str())
                        .unwrap_or("unassignable; open"),
                    squad_protocol::human::list_label(&c.originators)
                );
            }
            for c in &g.omitted {
                let _ = writeln!(
                    out,
                    "- Cap omission {} · {} · {}",
                    c.cell_id,
                    c.key,
                    case_labels(&c.items)
                );
            }
        }
        EnvelopePayload::CrosscheckReview(r) => {
            let _ = writeln!(out, "### Review · {}\n", r.reviewer);
            for c in &r.response.cells {
                cell(&mut out, c);
            }
        }
        EnvelopePayload::CrosscheckAudit(a) => {
            let _ = writeln!(
                out,
                "### Audit · {} · {}/5 closures sampled\n",
                a.auditor,
                a.sample.len()
            );
            for f in &a.response.audits {
                let _ = writeln!(
                    out,
                    "- {} · {}: {} · citation {}",
                    f.cell_id,
                    squad_protocol::human::label(&f.verdict),
                    f.reason,
                    f.citation.as_ref().map_or_else(
                        || "none".to_string(),
                        |c| format!("{}: {}", c.location, c.quote)
                    )
                );
            }
            let c = &a.response.missed_case;
            let _ = writeln!(
                out,
                "Missing-case proposal: {} · {} · fix {}\n",
                c.case, c.reason, c.proposed_fix
            );
        }
        EnvelopePayload::CrosscheckRuling(r) => {
            let _ = writeln!(out, "### Ruling\n");
            for c in &r.ruling.cells {
                cell(&mut out, c);
            }
            for a in &r.ruling.additions {
                let _ = writeln!(
                    out,
                    "- Addition {} · {}: {}",
                    a.audit_work_id,
                    squad_protocol::human::label(&a.decision),
                    a.reason
                );
            }
            for risk in &r.ruling.residual_risks {
                let _ = writeln!(out, "- Residual risk: {risk}");
            }
        }
        EnvelopePayload::CrosscheckAcceptance(a) => {
            let _ = writeln!(
                out,
                "### Explicit human risk acceptance\n\nPlan {} v{}, grid v{} · cells {} · residuals {}\n\n{}\n",
                a.plan_id,
                a.plan_version,
                a.grid_version,
                squad_protocol::human::list_label(&a.cell_ids),
                squad_protocol::human::list_label(&a.residual_risk_ids),
                a.reason
            );
        }
        EnvelopePayload::CrosscheckReport(r) => {
            let _ = writeln!(out, "### Coverage ledger\n");
            for c in &r.ledger {
                let _ = writeln!(
                    out,
                    "- {} · {} · acceptance {}",
                    c.cell.cell_id,
                    case_labels(&c.cell.items),
                    c.acceptance_event_id
                        .map_or_else(|| "none".to_string(), |id| id.to_string())
                );
                if let Some(review) = c.ruling.as_ref().or(c.review.as_ref()) {
                    cell(&mut out, review);
                } else {
                    out.push_str("  Open: no accepted review.\n");
                }
                preserve_case_labels(&mut out, r.contest_id, &c.cell.items);
            }
            for risk in &r.residual_risks {
                let _ = writeln!(
                    out,
                    "- Residual {}: {} · fix {}",
                    risk.id,
                    risk.case,
                    if risk.case == risk.proposed_fix {
                        crate::orchestrator::crosscheck::MISSING_REMEDIATION
                    } else {
                        risk.proposed_fix.as_str()
                    }
                );
            }
            let _ = writeln!(
                out,
                "Missing inventories: {}\n",
                if r.failed_inventories.is_empty() {
                    "None".into()
                } else {
                    squad_protocol::human::list_label(&r.failed_inventories)
                }
            );
            let _ = writeln!(
                out,
                "\nFailed reviewers: {}\n\nFailed auditors: {}\n\nCap omissions: {}\n\nClean audit: {}\n\nBounded stop: {}. COMPLETE means script execution finished. This is not proof of completeness.\n",
                if r.failed_reviewers.is_empty() {
                    "None".into()
                } else {
                    squad_protocol::human::list_label(&r.failed_reviewers)
                },
                if r.failed_auditors.is_empty() {
                    "None".into()
                } else {
                    squad_protocol::human::list_label(&r.failed_auditors)
                },
                r.omitted.len(),
                r.audit_clean,
                r.bounded_stop
            );
        }
        _ => return None,
    }
    Some(out)
}
fn cell(out: &mut String, c: &CrosscheckCellReview) {
    let _ = writeln!(
        out,
        "- {} · {}: {}",
        c.cell_id,
        squad_protocol::human::label(&c.status),
        c.reason
    );
    if let Some(cite) = &c.citation {
        let _ = writeln!(out, "  Citation {}: {}", cite.location, cite.quote);
    }
    if let Some(fix) = &c.proposed_fix {
        let _ = writeln!(out, "  Proposed fix: {fix}");
    }
}

/// Decode only the public response contracts, never opaque work metadata.
pub(super) fn partial(a: &ContestArtifact, actor: &Actor) -> Option<String> {
    let work_id = a.work_id?;
    let Actor::Member(member) = actor else {
        return None;
    };
    match a.artifact_kind.as_str() {
        "crosscheck.cell" => render(&EnvelopePayload::CrosscheckReview(CrosscheckReview {
            contest_id: a.contest_id,
            work_id,
            reviewer: member.clone(),
            response: validation::decode(&a.data).ok()?,
        })),
        "crosscheck.audit" => {
            let response: CrosscheckAuditResponse = validation::decode(&a.data).ok()?;
            render(&EnvelopePayload::CrosscheckAudit(CrosscheckAudit {
                contest_id: a.contest_id,
                work_id,
                auditor: member.clone(),
                sample: response.audits.iter().map(|f| f.cell_id).collect(),
                response,
            }))
        }
        "crosscheck.inventory" => {
            let response: CrosscheckInventoryResponse = validation::decode(&a.data).ok()?;
            let mut out = format!("### Partial inventory · {member}\n\n");
            for item in response.items {
                let _ = writeln!(
                    out,
                    "- {}: {} — {}",
                    item.local_id, item.item, item.rationale
                );
            }
            Some(out)
        }
        _ => None,
    }
}

fn legacy_case(text: &str) -> Option<String> {
    static CASE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r#"\A"([a-z_]+)" case ([0-9]+)\z"#).expect("constant legacy lens label")
    });
    let captures = CASE.captures(text)?;
    let lens: CrosscheckLens =
        serde_json::from_value(serde_json::Value::String(captures[1].to_owned())).ok()?;
    let number = captures[2].parse::<u64>().ok()?.checked_add(1)?;
    Some(format!(
        "{} · case {number}",
        squad_protocol::human::label(&lens)
    ))
}
fn case_labels(items: &[Text]) -> String {
    items
        .iter()
        .map(|item| legacy_case(item.as_str()).unwrap_or_else(|| item.to_string()))
        .collect::<Vec<_>>()
        .join(", ")
}
fn preserve_case_labels(out: &mut String, contest: ContestId, items: &[Text]) {
    if items
        .iter()
        .any(|item| legacy_case(item.as_str()).is_some())
    {
        // The shared document projection moves this exact structured source to
        // Run details; the durable original remains untouched.
        let evidence = serde_json::json!({"contestId":contest,"originalCrosscheckLabels":items});
        let _ = writeln!(out, "\n```json\n{evidence}\n```\n");
    }
}
#[cfg(test)]
mod legacy_label_tests {
    use super::*;
    #[test]
    fn captured_zero_based_lens_labels_get_a_scoped_display_and_exact_evidence() {
        let items = vec![
            Text::new("\"decision_rights\" case 0").unwrap(),
            Text::new("\"operating_conditions\" case 0").unwrap(),
        ];
        let display = case_labels(&items);
        assert!(display.contains("decision rights · case 1"), "{display}");
        assert!(
            display.contains("operating conditions · case 1"),
            "{display}"
        );
        let mut source = format!("# Crosscheck\n\n## Coverage ledger\n\n- {display}\n");
        preserve_case_labels(&mut source, ContestId::new(), &items);
        let rendered = super::super::readable::document(&source);
        let (body, details) = rendered.split_once("## Run details").unwrap();
        assert!(!body.contains("decision_rights") && !body.contains("case 0"));
        assert!(details.contains(r#"\"decision_rights\" case 0"#));
        for text in [
            "Do not split deployment into four milestones.",
            "See case 42 and case 0.",
            "https://example.com/decision_rights",
            "\"unknown_lens\" case 0",
        ] {
            assert_eq!(legacy_case(text), None);
        }
    }
}
