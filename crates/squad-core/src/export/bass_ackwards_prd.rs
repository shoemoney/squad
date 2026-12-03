//! Deterministic house-style PRD and complete committed contest export.
use squad_protocol::bass_ackwards_prd::identity;
use squad_protocol::bass_ackwards_prd::*;
use squad_protocol::*;
use std::{collections::BTreeMap, fmt::Write};
pub fn render_document(
    s: &BassAckwardsPrdSetup,
    done: &BassAckwardsPrdDone,
    d: &BassAckwardsPrdDocument,
    c: &BassAckwardsPrdChecks,
) -> String {
    let mut numbers = BTreeMap::new();
    for milestone in &d.milestones {
        for phase in &milestone.phases {
            for item in &phase.line_items {
                let label = format!("Task {}", numbers.len() + 1);
                numbers.insert(identity(&item.key, &item.local_id).to_owned(), label);
            }
        }
    }
    let done_labels: BTreeMap<_, _> = done
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| (item.id.as_str(), format!("Done item {}", i + 1)))
        .collect();
    let done_refs = |ids: &[String]| {
        ids.iter()
            .map(|id| {
                done_labels
                    .get(id.as_str())
                    .map(String::as_str)
                    .unwrap_or("Unrecorded acceptance check")
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let refs = |ids: &[String]| {
        ids.iter()
            .map(|id| {
                numbers
                    .get(id)
                    .cloned()
                    .unwrap_or_else(|| "Unrecorded task".into())
            })
            .collect::<Vec<_>>()
            .join(" → ")
    };
    let checkline = if c.mapped && c.covered && c.dependencies && c.acyclic {
        "Checks passed: 4/4."
    } else {
        "Checks have findings; review the checks below."
    };
    // The setup goal is model input, including the follow-up ledger. It is not
    // document prose. Keep that machine record in the full contest export.
    let mut out = format!(
        "# {}\n\nA PRD with {} milestones and {} acceptance checks.\n{checkline}\n\n## Overview\n{}\n\n## Requirements\n",
        d.title,
        d.milestones.len(),
        done.items.len(),
        d.overview
    );
    if s.end_result.contains("[Context-sized extractive summary:") {
        out.push_str("\nInput coverage: partial coverage from an extractive summary. Complete original plan and findings remain saved; verify omitted evidence before implementation.\n\n");
    }
    for item in &done.items {
        let _ = writeln!(out, "- {}", item.test);
    }
    out.push_str("\n## Definition of done\n");
    for item in &done.items {
        let _ = writeln!(
            out,
            "- {} — {} (verified by: {}; support: {} members){}",
            done_labels[item.id.as_str()],
            item.test,
            item.verified_by,
            item.support,
            if item.support < 2 {
                "; not agreed by the squad"
            } else {
                ""
            }
        );
    }
    let _ = write!(
        out,
        "\n## Dependency order\n**Critical path:** {}\n**Can run in parallel:** {}\n\n## Milestones\n",
        refs(&c.critical_path),
        c.levels
            .iter()
            .enumerate()
            .map(|(i, l)| format!("level {}: {}", i + 1, refs(l)))
            .collect::<Vec<_>>()
            .join(" · ")
    );
    for (mi, m) in d.milestones.iter().enumerate() {
        let serves = m
            .phases
            .iter()
            .flat_map(|p| &p.line_items)
            .flat_map(|l| {
                l.serves.iter().map(|id| {
                    done_labels
                        .get(id.as_str())
                        .cloned()
                        .unwrap_or_else(|| "Unrecorded acceptance check".into())
                })
            })
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(", ");
        let _ = write!(
            out,
            "\n### Milestone {} — {}\n**Goal:** {}\n**Serves:** {}\n",
            mi + 1,
            m.title,
            m.goal,
            serves
        );
        for (pi, p) in m.phases.iter().enumerate() {
            let _ = write!(
                out,
                "\n#### Phase {} of milestone {} — {}\n",
                pi + 1,
                mi + 1,
                p.title
            );
            for l in &p.line_items {
                let _ = writeln!(
                    out,
                    "- [ ] {} — {} (owner: {}; needs: {}; after: {}; done: {}; risk: {})",
                    numbers[identity(&l.key, &l.local_id)],
                    l.text,
                    l.owner_role,
                    l.precondition,
                    refs(&l.depends_on),
                    done_refs(&l.serves),
                    l.risk
                );
            }
        }
    }
    out.push_str("\n## Open questions\n");
    for q in &d.open_questions {
        let _ = writeln!(out, "- {q}");
    }
    out.push_str(&readable_risks(&s.end_result));
    out.push_str("\n## Appendix\n\n### Single-source done items\n");
    for g in &done.single_source {
        let _ = writeln!(out, "- {}", g.text);
    }
    let _ = write!(
        out,
        "\n### Checks\n- Every line maps to DoD: {}\n- Every DoD item served: {}\n- No missing dependency: {}\n- No dependency cycle: {}\n- Uncovered DoD: {}\n",
        c.mapped,
        c.covered,
        c.dependencies,
        c.acyclic,
        done_refs(&c.uncovered)
    );
    out
}
pub fn render(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
) -> Result<String, super::ExportError> {
    let mut records = vec![];
    let mut report = None;
    let mut saved = None;
    let mut state = None;
    for e in &snapshot.events {
        if let EnvelopePayload::BassAckwardsPrdSetup(setup) = &e.content
            && setup.contest_id == id
        {
            records.push((
                "bass_ackwards_prd.setup".into(),
                serde_json::json!({
                    "endResult":setup.settings.get("endResult"), "today":setup.settings.get("today")
                }),
            ));
        }
        if let EnvelopePayload::BassAckwardsPrdState(s) = &e.content
            && s.contest_id == id
        {
            state = Some(s.clone());
        }

        if let EnvelopePayload::ContestArtifact(a) = &e.content
            && a.contest_id == id
            && a.kind == Some(ContestKind::BassAckwardsPrd)
        {
            let body = a.body.as_ref().ok_or(super::ExportError::InvalidSnapshot)?;
            if a.artifact_kind.as_str() == "bass_ackwards_prd.report" {
                report = Some(
                    serde_json::from_value::<BassAckwardsPrdReport>(body.clone())
                        .map_err(|_| super::ExportError::InvalidSnapshot)?,
                );
            }
            if a.artifact_kind.as_str() == "bass_ackwards_prd.saved" {
                saved = Some(
                    serde_json::from_value::<BassAckwardsPrdSaved>(body.clone())
                        .map_err(|_| super::ExportError::InvalidSnapshot)?,
                );
            }
            records.push((a.artifact_kind.to_string(), body.clone()));
        }
    }
    if records.is_empty() && state.is_none() {
        return Err(super::ExportError::ContestNotFound);
    }
    let mut out = String::new();
    if report.is_none()
        && let Some(s) = state
    {
        let _ = writeln!(
            out,
            "# Bass ackwards PRD\n\nNo PRD saved. State: {}; result: {}.\n",
            squad_protocol::human::label(&s.state),
            s.terminal_reason.as_ref().map_or("pending", |r| r.as_str())
        );
    }

    if let Some(saved) = saved {
        let _ = writeln!(out, "PRD saved to {}\n", saved.path);
    }
    if let Some(r) = report {
        if let Some(e) = r.save_error {
            let _ = writeln!(
                out,
                "Could not save the PRD. Use /export bass_ackwards_prd {id}.\n{e}\n"
            );
        }
        out.push_str(&r.markdown);
    }
    out.push_str("\n## Full contest record\n");
    for (kind, body) in records {
        let _ = write!(
            out,
            "\n### {kind}\n\n```json\n{}\n```\n",
            serde_json::to_string_pretty(&body).map_err(|_| super::ExportError::InvalidSnapshot)?
        );
    }
    Ok(out)
}

/// Summarize retained findings once, without source IDs or repeated occurrences.
pub fn readable_risks(material: &str) -> String {
    let mut addressed = Vec::new();
    let mut open = Vec::new();
    for chunk in material.split("\nSaved evidence ").skip(1) {
        let Some((_, raw)) = chunk.split_once('\n') else {
            continue;
        };
        let mut stream = serde_json::Deserializer::from_str(raw).into_iter::<serde_json::Value>();
        let Some(Ok(finding)) = stream.next() else {
            continue;
        };
        let detail = &finding["detail"];
        let title = detail["title"].as_str().unwrap_or("Retained risk");
        let evidence = detail["exploit"]
            .as_str()
            .or_else(|| detail["occurrences"][0]["evidence"].as_str())
            .unwrap_or("Review before release.");
        let mut members = std::collections::BTreeSet::new();
        if let Some(occurrences) = detail["occurrences"].as_array() {
            for occurrence in occurrences {
                if let Some(member) = occurrence["member"].as_str() {
                    members.insert(member);
                }
            }
        }
        if let Some(member) = detail["raisedBy"].as_str() {
            members.insert(member);
        }
        let who = if members.is_empty() {
            String::new()
        } else {
            format!(
                " Raised by {}.",
                members.into_iter().collect::<Vec<_>>().join(", ")
            )
        };
        let handling = finding["handling"]
            .as_str()
            .unwrap_or("Unresolved; verify before release.");
        let caption = squad_protocol::human::distinct_finding_description(title, evidence)
            .map_or_else(
                || {
                    format!(
                        "**{title}**{}",
                        if title.ends_with(['.', '!', '?', '。', '！', '？']) {
                            ""
                        } else {
                            "."
                        }
                    )
                },
                |detail| format!("**{title}:** {}", detail.replace('\n', " ")),
            );
        let line = format!("- {caption}{who} {}\n", handling.replace('\n', " "));
        let target = if finding["status"].as_str() == Some("fixed") {
            &mut addressed
        } else {
            &mut open
        };
        if !target.contains(&line) {
            target.push(line);
        }
    }
    if addressed.is_empty() && open.is_empty() {
        return String::new();
    }
    format!(
        "\n## Risks addressed\n{}\n## Risks still open\n{}",
        if addressed.is_empty() {
            "- None recorded.\n".into()
        } else {
            addressed.concat()
        },
        if open.is_empty() {
            "- None recorded.\n".into()
        } else {
            open.concat()
        }
    )
}
