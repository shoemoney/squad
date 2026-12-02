//! Deterministic dedupe, provenance, ranking and durable engine driving.
use squad_protocol::negative_nancy::*;
use squad_protocol::*;
use std::collections::BTreeSet;
pub fn prepare(parsed: &ParsedInput) -> Result<(), crate::prompts::PromptError> {
    if matches!(parsed, ParsedInput::NegativeNancy { .. }) {
        Ok(())
    } else {
        Err(crate::prompts::PromptError::new(
            "negative_nancy",
            None,
            "wrong mode",
        ))
    }
}
fn key(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
pub fn collected(
    db: &rusqlite::Connection,
    id: ContestId,
) -> squad_store::Result<Vec<RankedReason>> {
    collect_through(db, id, u32::MAX)
}
/// A round can reference only reasons committed in earlier rounds. This is also
/// the commit gate's projection, so concurrent replies cannot enlarge its inputs.
pub fn collected_before(
    db: &rusqlite::Connection,
    id: ContestId,
    step: u32,
) -> squad_store::Result<Vec<RankedReason>> {
    collect_through(db, id, step.saturating_sub(1))
}
#[allow(clippy::unwrap_used)] // Generated reason IDs always start with the nonempty literal R.
fn collect_through(
    db: &rusqlite::Connection,
    id: ContestId,
    through: u32,
) -> squad_store::Result<Vec<RankedReason>> {
    let setup = squad_store::negative_nancy::setup(db, id)?;
    let mut rows: Vec<RankedReason> = vec![];
    for round in 1..=(2 * u32::from(setup.rounds) + 1).min(through) {
        if round == u32::from(setup.rounds) + 1 {
            continue;
        }
        for (nick, a) in squad_store::negative_nancy::ballots::<NegativeNancyAttack>(
            db,
            id,
            &format!("attack:{round}"),
        )? {
            for r in a.reasons {
                let found = rows.iter().position(|old| {
                    r.duplicate_of.as_ref() == Some(&old.reason_id)
                        || key(old.title.as_str()) == key(r.title.as_str())
                });
                let index = if let Some(i) = found {
                    rows[i].already_raised = rows[i].already_raised.saturating_add(1);
                    i
                } else {
                    let i = rows.len();
                    rows.push(RankedReason {
                        reason_id: Text::new(format!("R{}", i + 1)).unwrap(),
                        title: r.title,
                        severity: r.severity,
                        occurrences: vec![],
                        member_count: 0,
                        already_raised: 0,
                        status: if round > u32::from(setup.rounds) + 1 {
                            ReasonStatus::NewAfterRevision
                        } else {
                            ReasonStatus::Survived
                        },
                    });
                    i
                };
                if r.severity.weight() > rows[index].severity.weight() {
                    rows[index].severity = r.severity;
                }
                rows[index].occurrences.push(ReasonOccurrence {
                    member: nick
                        .parse()
                        .map_err(|_| squad_store::StoreError::Unavailable)?,
                    round: if round > u32::from(setup.rounds) + 1 {
                        round - u32::from(setup.rounds) - 1
                    } else {
                        round
                    },
                    after_revision: round > u32::from(setup.rounds) + 1,
                    evidence: r.evidence,
                });
                rows[index].member_count = u32::try_from(
                    rows[index]
                        .occurrences
                        .iter()
                        .map(|o| &o.member)
                        .collect::<BTreeSet<_>>()
                        .len(),
                )
                .unwrap_or(u32::MAX);
            }
        }
    }
    Ok(rows)
}
fn attack_phase(step: u32, rounds: u8) -> (&'static str, u32) {
    if step > u32::from(rounds) + 1 {
        ("after revision", step - u32::from(rounds) - 1)
    } else {
        ("before revision", step)
    }
}
pub fn report(
    db: &rusqlite::Connection,
    setup: &NegativeNancySetup,
) -> squad_store::Result<NegativeNancyReport> {
    let mut reasons = collected(db, setup.contest_id)?;
    let revision = squad_store::negative_nancy::ballots::<NegativeNancyRevision>(
        db,
        setup.contest_id,
        "revision",
    )?
    .into_iter()
    .next()
    .ok_or(squad_store::StoreError::Unavailable)?
    .1;
    for r in &mut reasons {
        if r.occurrences.iter().any(|o| o.after_revision) {
            continue;
        }
        if revision
            .dispositions
            .iter()
            .any(|d| d.reason_id == r.reason_id && d.addressed)
        {
            r.status = ReasonStatus::FixedByRevision;
        }
    }
    reasons.sort_by(|a, b| {
        b.severity
            .weight()
            .cmp(&a.severity.weight())
            .then(b.member_count.cmp(&a.member_count))
            .then(a.reason_id.as_str().cmp(b.reason_id.as_str()))
    });
    let mut labelled_replies = vec![];
    let mut forfeits = vec![];
    for round in 1..=2 * u32::from(setup.rounds) + 1 {
        if round == u32::from(setup.rounds) + 1 {
            continue;
        }
        let attacks = squad_store::negative_nancy::ballots::<NegativeNancyAttack>(
            db,
            setup.contest_id,
            &format!("attack:{round}"),
        )?;
        for n in &setup.participants {
            if !attacks.iter().any(|(nick, _)| nick == n.as_str()) {
                let (phase, number) = attack_phase(round, setup.rounds);
                forfeits.push(format!("@{n} could not finish {phase} attack round {number} before its attempts or time ran out."));
            }
        }
        for (n, a) in attacks {
            if let Some(reply) = a.off_task {
                let (phase, number) = attack_phase(round, setup.rounds);
                labelled_replies.push(format!(
                    "@{n}, {phase} round {number}: did not supply only failure reasons: {reply}"
                ));
            }
        }
    }
    let surviving_reasons = reasons
        .iter()
        .filter(|r| r.status != ReasonStatus::FixedByRevision)
        .cloned()
        .collect::<Vec<_>>();
    let mut summary = format!(
        "{} failure reason{} remain{}. Review the findings before using the revised plan.",
        surviving_reasons.len(),
        if surviving_reasons.len() == 1 {
            ""
        } else {
            "s"
        },
        if surviving_reasons.len() == 1 {
            "s"
        } else {
            ""
        }
    );
    if reasons.is_empty() {
        summary="No usable failure reasons were returned. Review the labelled replies and forfeits before using this plan.".into();
    }
    Ok(NegativeNancyReport {
        reasons,
        revision: revision.clone(),
        labelled_replies,
        forfeits,
        summary,
        finished: NancyFinished {
            saved_result_path: Some(setup.saved_result_path.clone()),
            revised_plan: revision.plan.to_string(),
            surviving_reasons,
        },
    })
}
pub fn drive(
    router: &mut crate::router::Router,
) -> squad_store::Result<Vec<squad_store::commit::CommitOutcome>> {
    let ids = router.store.call(|db| {
        let mut q =
            db.prepare("SELECT contest_id FROM contests WHERE active=1 AND kind='negative_nancy'")?;
        Ok(q.query_map([], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?)
    })?;
    let mut out = vec![];
    for id in ids {
        let id: ContestId = id
            .parse()
            .map_err(|_| squad_store::StoreError::Unavailable)?;
        if router
            .engine_scope
            .as_ref()
            .is_some_and(|s| !s.contains(&id))
        {
            continue;
        }
        for _ in 0..12 {
            if !router
                .store
                .call(move |db| crate::router::negative_nancy::needs_advance(db, id))?
            {
                break;
            }
            let request = EventId::new();
            let result = router.store.commit(
                request,
                "contest-engine".into(),
                squad_store::commit::digest(&(id, request))?,
                move |tx, group| {
                    crate::router::negative_nancy::advance(tx, group, request, id)?;
                    Ok(group.accepted(request))
                },
            )?;
            // Empty engine passes are harmless, but stop as soon as no canonical move occurred.
            let changed = !result.events.is_empty();
            out.push(result);
            if !changed {
                break;
            }
        }
    }
    Ok(out)
}
