//! Human-visible survey artifacts; no executor metadata or private routing maps.
use squad_protocol::*;
use std::fmt::Write;
pub fn render(payload: &EnvelopePayload) -> Option<String> {
    render_named(payload, &[], false, &[])
}

fn render_named(
    payload: &EnvelopePayload,
    claims: &[SurveyClaim],
    document: bool,
    ballots: &[(bool, &SurveyVote)],
) -> Option<String> {
    let claim_name = |id: &str| {
        claims.iter().find(|claim| claim.id == id).map_or_else(
            || {
                if document {
                    "Unattributed claim".to_owned()
                } else {
                    id.to_owned()
                }
            },
            |claim| format!("“{}”", claim.claim),
        )
    };
    let mut out = String::new();
    match payload {
        EnvelopePayload::SurveySetup(s) => {
            writeln!(
                out,
                "## SURVEY{}\n\n{}\n\nSource: {}\n",
                if document {
                    String::new()
                } else {
                    format!(" {}", s.contest_id)
                },
                s.question,
                if s.collect {
                    "new question"
                } else {
                    "existing parallel answers"
                }
            )
            .ok()?;
            for a in &s.answers {
                if document {
                    writeln!(out, "### Source @{}\n", a.nick).ok()?;
                    super::readable::verbatim(&mut out, &a.text);
                    continue;
                }
                writeln!(
                    out,
                    "### Source @{}{}\n\n{}\n",
                    a.nick,
                    if document {
                        String::new()
                    } else {
                        format!(" · {}", a.message_id)
                    },
                    a.text
                )
                .ok()?;
            }
        }
        EnvelopePayload::SurveyState(s) => {
            writeln!(
                out,
                "Survey state: {}\n",
                squad_protocol::human::label(&s.state)
            )
            .ok()?;
            if let Some(c) = &s.completeness {
                writeln!(out, "{}\n", c.summary()).ok()?;
            } else if let Some(reason) = &s.terminal_reason {
                if document {
                    writeln!(out, "{}\n", squad_protocol::human::label(reason)).ok()?;
                    super::terminal_reason_archive(&mut out, reason);
                } else {
                    writeln!(out, "{reason}\n").ok()?;
                }
            }
        }
        EnvelopePayload::SurveyClaims(s) => {
            for c in &s.extraction.claims {
                if !document {
                    writeln!(
                        out,
                        "### {} · {}\n\nOrigins: {}\n",
                        c.id,
                        c.claim,
                        c.source_answer_ids
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                    .ok()?;
                    continue;
                }
                writeln!(
                    out,
                    "### {}\n\nOrigins: {} {}\n",
                    c.claim,
                    c.source_answer_ids.len(),
                    if c.source_answer_ids.len() == 1 {
                        "source"
                    } else {
                        "sources"
                    }
                )
                .ok()?;
            }
        }
        EnvelopePayload::SurveyVote(s) | EnvelopePayload::SurveyRevote(s) => {
            writeln!(
                out,
                "### {} · @{}\n",
                if matches!(payload, EnvelopePayload::SurveyRevote(_)) {
                    "Second ballot"
                } else {
                    "First ballot"
                },
                s.voter
            )
            .ok()?;
            for v in &s.ballot.votes {
                writeln!(
                    out,
                    "- {}: {} · confidence {}/5 · {}",
                    if document {
                        claim_name(&v.claim_id)
                    } else {
                        v.claim_id.clone()
                    },
                    squad_protocol::human::label(&v.vote),
                    v.confidence,
                    v.reason
                )
                .ok()?;
                if let Some(e) = &v.change_evidence {
                    writeln!(out, "  Change evidence: {e}").ok()?;
                }
            }
        }
        EnvelopePayload::SurveySelection(s) => {
            out.push_str("### Selected claims and anonymous reasons\n\n");
            for c in &s.claims {
                writeln!(
                    out,
                    "{}\n\nAGREE: {}\n\nDISAGREE: {}\n\nUNSURE: {}\n",
                    if document {
                        c.claim.to_string()
                    } else {
                        format!("{} · {}", c.claim_id, c.claim)
                    },
                    c.agree_reasons.join("; "),
                    c.disagree_reasons.join("; "),
                    c.unsure_reasons.join("; ")
                )
                .ok()?;
            }
        }
        EnvelopePayload::SurveyReport(s) => {
            out.push_str("## Survey claim map\n\n");
            writeln!(out, "{}\n", super::advice::SURVEY).ok()?;
            if let Some(summary) = s.participation_summary() {
                writeln!(out, "{summary}\n").ok()?;
            }
            for (label, entries) in [
                ("Consensus", &s.report.consensus),
                ("Contested", &s.report.contested),
                ("Lone insights", &s.report.lone_insights),
                ("Lone dissents", &s.report.lone_dissents),
                (
                    "Rejected outliers · likely errors, verify",
                    &s.report.rejected_outliers,
                ),
            ] {
                writeln!(out, "### {label}\n").ok()?;
                if entries.is_empty() {
                    out.push_str("None\n\n");
                }
                for e in entries {
                    writeln!(
                        out,
                        "- {}: {}\n  Settling question: {}",
                        claim_name(&e.claim_id),
                        e.explanation,
                        if e.settling_question.trim().is_empty() {
                            "None recorded"
                        } else {
                            &e.settling_question
                        }
                    )
                    .ok()?;
                    let mut count = 0;
                    for (revote, ballot) in ballots
                        .iter()
                        .filter(|(_, ballot)| ballot.contest_id == s.contest_id)
                    {
                        for vote in ballot
                            .ballot
                            .votes
                            .iter()
                            .filter(|vote| vote.claim_id == e.claim_id)
                        {
                            count += 1;
                            writeln!(
                                out,
                                "\nRecorded {} ballot @{}: {}\n",
                                if *revote { "second" } else { "first" },
                                ballot.voter,
                                human::label(&vote.vote).to_uppercase()
                            )
                            .ok()?;
                            super::readable::verbatim(&mut out, &vote.reason);
                            if let Some(change) = &vote.change_evidence {
                                out.push_str("Change evidence:\n\n");
                                super::readable::verbatim(&mut out, change);
                            }
                        }
                    }
                    if count == 0 {
                        out.push_str("Recorded ballots: not retained in this projection; attribution is unverified.\n\n");
                    }
                }
            }
            for m in &s.map {
                let first = &m.first;
                let t = &m.final_tally;
                writeln!(out,"### {}{}\n\nFirst: AGREE {} · DISAGREE {} · UNSURE {} · MISSING {}\n\nFinal: AGREE {} · DISAGREE {} · UNSURE {} · MISSING {}\n",claim_name(&m.claim_id),if m.bands.is_empty(){" · unresolved"}else{""},first.agree,first.disagree,first.unsure,first.missing,t.agree,t.disagree,t.unsure,t.missing).ok()?;
                for s in &m.switches {
                    writeln!(
                        out,
                        "Switch @{}: {} → {}",
                        s.voter,
                        squad_protocol::human::label(&s.from),
                        squad_protocol::human::label(&s.to)
                    )
                    .ok()?;
                }
                if !m.not_revoted.is_empty() {
                    writeln!(
                        out,
                        "Not re-voted (retained first ballot): {}",
                        m.not_revoted
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                    .ok()?;
                }
            }
            if document {
                out.push_str("\nLimitations:\n\n");
                for line in s.report.limitations.lines() {
                    writeln!(out, "> {line}").ok()?;
                }
                out.push('\n');
            } else {
                writeln!(out, "\nLimitations: {}\n", s.report.limitations).ok()?;
            }
        }
        _ => return None,
    }
    Some(out)
}

/// Shared human projection: report bands and tallies resolve only accepted claim
/// identities, atomically, so every finding names the statement it classifies.
pub fn render_with_claims(payload: &EnvelopePayload, claims: &[SurveyClaim]) -> Option<String> {
    render_named(payload, claims, false, &[])
}

/// Standalone document projection; live screen controls and transport labels are omitted.
pub(super) fn render_document(
    payload: &EnvelopePayload,
    claims: &[SurveyClaim],
    ballots: &[(bool, &SurveyVote)],
) -> Option<String> {
    render_named(payload, claims, true, ballots)
}
/// Canonical claim-keyed ballots remain next to the model's interpretation.
pub fn render_with_ballots(
    payload: &EnvelopePayload,
    claims: &[SurveyClaim],
    ballots: &[(bool, &SurveyVote)],
) -> Option<String> {
    render_named(payload, claims, false, ballots)
}
