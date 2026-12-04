//! Replace an unavailable model while retaining the step's logical role and inputs.
use super::*;
use rusqlite::{OptionalExtension, params};

pub(crate) fn try_next(
    tx: &rusqlite::Transaction<'_>,
    group: &mut squad_store::commit::CommitGroup,
    id: EventId,
    work: &Work,
    failure: &ErrorPayload,
) -> Result<bool> {
    if !(failure.provider_status.is_some()
        || matches!(
            failure.code,
            ErrorCode::PROVIDER_TIMEOUT
                | ErrorCode::RATE_LIMITED
                | ErrorCode::PROVIDER_ERROR
                | ErrorCode::PROVIDER_NETWORK_ERROR
                | ErrorCode::CONTEXT_TOO_LARGE
                | ErrorCode::MODE_INVALID_OUTPUT
                | ErrorCode::JUDGE_INVALID_MODE_OUTPUT
                | ErrorCode::JUDGE_INVALID_VERDICT
        ))
    {
        return Ok(false);
    }
    let normalized = super::quota_pause::normalize(failure, group.accepted_at);
    let failure = &normalized;
    let quota_reset =
        squad_protocol::free_quota::reset_at(failure, group.accepted_at.timestamp_millis());
    let quota = quota_reset.is_some();
    let quota_announced = squad_store::free_quota::active(tx, group.accepted_at)?.is_some();
    // Tune compares prompt versions using one frozen executor. Substituting a
    // different model would change the experiment and misattribute its outputs.
    if work.kind == WorkKind::TuneExecute && !quota {
        return Ok(false);
    }
    if !quota
        && work.kind == WorkKind::JudgeTournament
        && let Some(contest) = work.contest_id
    {
        // A peer ballot belongs to one entrant. Another entrant cannot vote in
        // that seat: its blind labels exclude the original voter's own entry.
        // The separate tie/quorum fallback judge has no voter and may fail over.
        let scope = format!(
            "tournament.jury.{}.{}.current",
            work.round.unwrap_or(0),
            work.replay.unwrap_or(0)
        );
        let fixed_voter: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM contest_private_maps WHERE contest_id=? AND scope_key=? AND json_type(map_json,'$.voter')='text')",
            params![contest.to_string(), scope], |r| r.get(0),
        )?;
        if fixed_voter {
            return Ok(false);
        }
    }
    let patch: bool = tx.query_row("SELECT json_extract(scheduling_meta,'$.patchValidation') IS NOT NULL FROM work WHERE work_id=?", [work.work_id.to_string()], |r| r.get(0))?;
    let single: bool = if let Some(step) = work.step_id {
        tx.query_row(
            "SELECT COUNT(*)=1 FROM contest_assignments WHERE step_id=?",
            [step.to_string()],
            |r| r.get(0),
        )?
    } else {
        false
    };
    if !quota && !patch
        && !matches!(
            work.kind,
            WorkKind::Judge | WorkKind::JudgeRound | WorkKind::JudgeTournament
        )
        && !single
        // PRD needs independent usable trees and completion criteria on its first
        // attempt too. Replace failed seats before the barrier counts quorum.
        && !matches!(work.kind, WorkKind::BassAckwardsPrdDone | WorkKind::BassAckwardsPrdTree)
    {
        return Ok(false);
    }
    let raw: String = tx.query_row(
        "SELECT scheduling_meta FROM work WHERE work_id=?",
        [work.work_id.to_string()],
        |r| r.get(0),
    )?;
    let meta: serde_json::Value = serde_json::from_str(&raw)?;
    let binding: ExecutorBinding = serde_json::from_value(meta["binding"].clone())?;
    let mut tried: Vec<String> = meta
        .get("failedModels")
        .cloned()
        .map(serde_json::from_value)
        .transpose()?
        .unwrap_or_default();
    if patch {
        let event = squad_store::events::by_id(tx, work.trigger_event_id)?;
        if let Some(EnvelopePayload::UserMessage(message)) =
            event.as_ref().map(|event| &event.content)
            && let Some(source) = saved_followup_source(message.input.text.as_str())
        {
            tried.extend(super::followups::failed_patch_models(tx, &source)?);
        }
    }
    tried.push(binding.model.to_string());
    // A PRD logical seat gets one alternate physical binding. Further
    // attempts require an explicit retained-step retry; its accepted siblings
    // and frozen inputs survive the decision. Existing per-binding repairs remain.
    if !quota && work.kind.new_mode_kind() == Some(ContestKind::BassAckwardsPrd) && tried.len() >= 2
    {
        return Ok(false);
    }

    let mut ranks = std::collections::BTreeMap::new();
    let mut rankings =
        tx.prepare("SELECT payload FROM events WHERE kind='tournament.ranking' ORDER BY seq")?;
    let rankings = rankings
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for raw in rankings {
        if let Ok(ranking) = serde_json::from_str::<TournamentRanking>(&raw) {
            for row in ranking.ranking {
                if !row.forfeited {
                    ranks.insert(row.nick.to_string(), row.rank);
                }
            }
        }
    }
    let mut query = tx.prepare(
        "SELECT nick,resolved_slug FROM models WHERE role='member' ORDER BY roster_order",
    )?;
    let mut members = query
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut ranked = Vec::new();
    for (nick, model) in members.drain(..) {
        ranked.push((recently_failed(tx, &model, group.accepted_at)?, nick, model));
    }
    ranked.sort_by_key(|(recent, nick, _)| (*recent, ranks.get(nick).copied().unwrap_or(u32::MAX)));
    let paid_map: Option<String> = if let Some(contest) = work.contest_id {
        tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='quota.paid'", [contest.to_string()], |r| r.get(0)).optional()?
    } else {
        None
    };
    let paid_map: serde_json::Value = paid_map
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    let mut eligible = Vec::new();
    let mut budget_blocked = 0usize;
    for (mut recent, nick, mut model) in ranked {
        // A paid continuation uses its approved variants for replacement seats
        // too; their free counterparts still share the exhausted account quota.
        if !quota && let Some(paid) = paid_map.get(&model).and_then(|value| value.as_str()) {
            model = paid.to_owned();
            recent = recently_failed(tx, &model, group.accepted_at)?;
        }
        if tried.contains(&model) {
            continue;
        }
        // A replacement uses an already previewed attempt slot. Free rooms may
        // exhaust the roster; paid replacements must fit the original call bound.
        let pricing: Option<String> = tx
            .query_row(
                "SELECT pricing_json FROM catalog WHERE slug=?",
                [&model],
                |r| r.get(0),
            )
            .optional()?;
        if pricing.is_none() {
            continue;
        }
        let free = pricing.is_some_and(|raw| {
            serde_json::from_str(&raw).is_ok_and(|p| squad_protocol::pricing_is_free(&p))
        });
        // Automatic Patch recovery stays in the admitted pricing class. An
        // explicit model change starts a newly checked request on that roster.
        if patch || work.kind.new_mode_kind() == Some(ContestKind::BassAckwardsPrd) {
            let original_pricing: Option<String> = tx
                .query_row(
                    "SELECT pricing_json FROM catalog WHERE slug=?",
                    [binding.model.as_str()],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(original_pricing) = original_pricing else {
                continue;
            };
            let original_free =
                squad_protocol::pricing_is_free(&serde_json::from_str(&original_pricing)?);
            if original_free != free {
                continue;
            }
        }
        let fallback_budget = if free {
            Some(0)
        } else {
            let candidate = ExecutorBinding {
                model: Text::new(model.clone()).map_err(|_| StoreError::Unavailable)?,
                ..binding.clone()
            };
            match squad_store::accounting::replacement_budget(
                tx,
                work,
                &binding,
                &candidate,
                meta.get("attemptReservationMicros")
                    .and_then(|v| v.as_i64()),
                meta.get("fallbackBudgetMicros").and_then(|v| v.as_i64()),
            ) {
                Ok(budget) => budget,
                // One unpriceable roster seat must not roll back settlement of
                // the failed work or hide a later affordable replacement.
                Err(error) if error.domain_code() == Some(ErrorCode::COST_UNKNOWN) => continue,
                Err(error) => return Err(error),
            }
        };
        let Some(fallback_budget) = fallback_budget else {
            budget_blocked += 1;
            continue;
        };
        eligible.push((recent, nick, model, fallback_budget));
    }
    if quota {
        eligible = vec![(false, work.target.to_string(), binding.model.to_string(), 0)];
    } else if quota_announced {
        eligible.retain(|(_, _, model, _)| {
            !squad_store::free_quota::blocked(tx, model, group.accepted_at).unwrap_or(true)
        });
    }
    eligible
        .sort_by_key(|(recent, nick, ..)| (*recent, ranks.get(nick).copied().unwrap_or(u32::MAX)));
    let fresh_available = eligible.iter().any(|(recent, ..)| !recent);
    for (recent, nick, model, fallback_budget) in eligible {
        if recent && fresh_available {
            continue;
        }
        let replacement_binding = ExecutorBinding {
            model: Text::new(model.clone()).map_err(|_| StoreError::Unavailable)?,
            ..binding.clone()
        };
        let mut replacement = work.clone();
        replacement.work_id = WorkId::new();
        replacement.message_id = MessageId::new();
        replacement.attempt = 1;
        if patch && !quota {
            let alternate: MemberNick = nick.parse().map_err(|_| StoreError::Unavailable)?;
            replacement.target = Target::Member(alternate.clone());
            replacement.context_id =
                ContextId(format!("followup:{}:{alternate}", work.trigger_event_id));
            for entry in squad_store::history::read(tx, &work.context_id, work.history_through)? {
                let HistoryMetadata::Attributed {
                    origin_event_id,
                    ref projection_key,
                    ..
                } = entry.meta
                else {
                    return Err(StoreError::Unavailable);
                };
                if let Some(boundary) = squad_store::history::project(
                    tx,
                    &HistoryProjection {
                        context_id: replacement.context_id.clone(),
                        origin_event_id,
                        projection_key: projection_key.clone(),
                        role: entry.role,
                        name: entry.name,
                        content: entry.content,
                        meta: entry.meta.clone(),
                    },
                )? {
                    replacement.history_through = boundary;
                }
            }
        }
        if work.kind.new_mode_kind() == Some(ContestKind::BassAckwardsPrd) {
            let contest = work.contest_id.ok_or(StoreError::Unavailable)?;
            let material: serde_json::Value = squad_store::bass_ackwards_prd::get(
                tx,
                contest,
                &format!("work:{}", work.work_id),
            )?;
            squad_store::bass_ackwards_prd::put(
                tx,
                contest,
                &format!("work:{}", replacement.work_id),
                &material,
            )?;
        }
        if work.kind.new_mode_kind() == Some(ContestKind::Decide) {
            let contest = work.contest_id.ok_or(StoreError::Unavailable)?;
            let material: serde_json::Value =
                squad_store::decide::get(tx, contest, &format!("input:{}", work.work_id))?;
            squad_store::decide::put(
                tx,
                contest,
                &format!("input:{}", replacement.work_id),
                &material,
            )?;
        }
        if let Some(contest) = work.contest_id {
            // Legacy executors keep their scoped input outside history. A new
            // work identity must inherit those exact per-work capabilities too.
            for prefix in ["grill.work:", "crosscheck.input:", "survey.work:"] {
                tx.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) SELECT contest_id,?,map_json FROM contest_private_maps WHERE contest_id=? AND scope_key=?", params![format!("{prefix}{}", replacement.work_id),contest.to_string(),format!("{prefix}{}",work.work_id)])?;
            }

            if work.kind.new_mode_kind() == Some(ContestKind::Tune) {
                let raw: Option<String> = tx
                    .query_row(
                        "SELECT run_json FROM tune_runs WHERE contest_id=?",
                        [contest.to_string()],
                        |r| r.get(0),
                    )
                    .optional()?;
                if let Some(raw) = raw {
                    let mut run: serde_json::Value = serde_json::from_str(&raw)?;
                    let corrupt = || {
                        StoreError::Domain(
                            ErrorCode::INVALID_REFERENCE,
                            "Saved Tune state is damaged. Keep the saved result, return to the room, and start a new Tune run.",
                        )
                    };
                    let jobs = run
                        .get_mut("jobs")
                        .and_then(serde_json::Value::as_array_mut)
                        .ok_or_else(corrupt)?;
                    let old_id = work.work_id.to_string();
                    for job in jobs {
                        let object = job.as_object_mut().ok_or_else(corrupt)?;
                        if object.get("workId").and_then(serde_json::Value::as_str)
                            == Some(old_id.as_str())
                        {
                            object.insert("workId".into(), serde_json::json!(replacement.work_id));
                        }
                    }
                    tx.execute(
                        "UPDATE tune_runs SET run_json=? WHERE contest_id=?",
                        params![run.to_string(), contest.to_string()],
                    )?;
                }
            }
        }
        let fallback_data = if work.kind == WorkKind::BlowItUpRule && !quota {
            let contest = work.contest_id.ok_or(StoreError::Unavailable)?;
            tx.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES (?,'blow_it_up.fallback',?) ON CONFLICT(contest_id,scope_key) DO UPDATE SET map_json=excluded.map_json",params![contest.to_string(),serde_json::json!({"member":nick,"binding":replacement_binding}).to_string()])?;
            Some(super::blow_it_up::stage_input(
                tx,
                &super::blow_it_up::load_state(tx, contest)?,
                &Target::Judge,
            )?)
        } else if quota {
            meta.get("fallbackData").cloned()
        } else {
            None
        };
        super::executor::terminal(tx, group, id, work, failure.clone())?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.replacedBy',?) WHERE work_id=?",params![replacement.work_id.to_string(),work.work_id.to_string()])?;
        if let Some(step) = work.step_id {
            tx.execute("UPDATE contest_assignments SET assignment_json=json_set(assignment_json,'$.workId',?) WHERE step_id=? AND target=? AND outcome='pending'", params![replacement.work_id.to_string(),step.to_string(),work.target.to_string()])?;
        }
        if let Some(case) = work.case_id {
            let followup: Option<String> = tx.query_row("SELECT payload FROM events WHERE kind='case.followup' AND json_extract(payload,'$.workId')=?", [work.work_id.to_string()], |r|r.get(0)).optional()?;
            if let Some(raw) = followup {
                let mut followup: CaseFollowup = serde_json::from_str(&raw)?;
                followup.work_id = replacement.work_id;
                let seq = group.push(
                    tx,
                    envelope(
                        id,
                        Actor::System,
                        vec![Recipient::Me],
                        EnvelopePayload::CaseFollowup(followup),
                    ),
                )?;
                squad_store::cases::associate(tx, case, seq)?;
            }
        }
        squad_store::work::insert(tx, &replacement, &replacement_binding, None)?;
        // Fresh ordinary replies defer their boundary until claim. This is an
        // already admitted request: its replacement must retain the exact input
        // snapshot even if more messages arrive while it waits for quota.
        tx.execute(
            "UPDATE work SET history_through=? WHERE work_id=?",
            params![
                replacement.history_through.get(),
                replacement.work_id.to_string()
            ],
        )?;
        // A pending question-first answer follows the retained logical reply.
        // Move it only after the replacement exists, preserving the foreign key.
        tx.execute(
            "UPDATE contest_answers SET work_id=? WHERE work_id=? AND outcome='pending'",
            params![replacement.work_id.to_string(), work.work_id.to_string()],
        )?;
        tx.execute("INSERT INTO census_work_inputs(work_id,values_json) SELECT ?,values_json FROM census_work_inputs WHERE work_id=?",params![replacement.work_id.to_string(),work.work_id.to_string()])?;
        for table in ["forge_inputs", "forecast_work_inputs", "negotiate_inputs"] {
            tx.execute(&format!("INSERT INTO {table}(work_id,input_json) SELECT ?,input_json FROM {table} WHERE work_id=?"), params![replacement.work_id.to_string(), work.work_id.to_string()])?;
        }
        if let Some(step) = work.step_id {
            tx.execute("UPDATE contest_assignments SET work_id=? WHERE step_id=? AND target=? AND outcome='pending'", params![replacement.work_id.to_string(),step.to_string(),work.target.to_string()])?;
        }
        if work.kind.census_composition().is_some() {
            super::census::replace_work(
                tx,
                group,
                id,
                work.contest_id.ok_or(StoreError::Unavailable)?,
                work.work_id,
                replacement.work_id,
            )?;
        }
        if work.kind == WorkKind::JudgeTournament {
            tx.execute(
                "UPDATE tournament_rounds SET judge_work_id=? WHERE judge_work_id=?",
                params![replacement.work_id.to_string(), work.work_id.to_string()],
            )?;
        }
        let replacement_meta: String = tx.query_row(
            "SELECT scheduling_meta FROM work WHERE work_id=?",
            [replacement.work_id.to_string()],
            |r| r.get(0),
        )?;
        let mut replacement_meta: serde_json::Value = serde_json::from_str(&replacement_meta)?;
        if !replacement_meta.is_object() {
            return Err(StoreError::Domain(
                ErrorCode::INVALID_REFERENCE,
                "Saved work metadata is damaged; start a new run",
            ));
        }
        super::quota_limits::copy_episode(&meta, &mut replacement_meta, quota, group.accepted_at);
        if let Some(bound) = meta.get("frozenInputBound") {
            replacement_meta["frozenInputBound"] = bound.clone();
        }
        // The granted substitution is an execution capability, not evidence
        // that the account-quota failure exhausted this physical model.
        if !quota {
            replacement_meta["substitutedModel"] = serde_json::json!(model);
            replacement_meta["failedModels"] = serde_json::json!(tried);
        } else {
            if let Some(substituted) = meta.get("substitutedModel") {
                replacement_meta["substitutedModel"] = substituted.clone();
            } else if meta.get("failedModels").is_some() || meta.get("fallbackData").is_some() {
                // Upgrade retained pre-marker fallbacks using their already
                // admitted current binding, without changing that binding.
                replacement_meta["substitutedModel"] = serde_json::json!(binding.model);
            }
            if let Some(failed) = meta.get("failedModels") {
                replacement_meta["failedModels"] = failed.clone();
            } else if work.kind.new_mode_kind() == Some(ContestKind::BassAckwardsPrd) {
                replacement_meta["failedModels"] = serde_json::json!([]);
            }
        }
        replacement_meta["fallbackBudgetMicros"] = serde_json::json!(fallback_budget);
        if let Some(data) = fallback_data {
            replacement_meta["fallbackData"] = data;
        }
        if let Some(patch) = meta.get("patchValidation") {
            replacement_meta["patchValidation"] = patch.clone();
        }
        tx.execute(
            "UPDATE work SET scheduling_meta=? WHERE work_id=?",
            params![
                serde_json::to_string(&replacement_meta)?,
                replacement.work_id.to_string()
            ],
        )?;
        if work.kind.new_mode_kind() == Some(ContestKind::BassAckwardsPrd) && !quota {
            super::bass_ackwards_prd::publish_retry_notice(
                tx,
                group,
                id,
                work,
                &replacement,
                failure,
                false,
                Some(&nick),
            )?;
        }
        super::contests::queued(tx, group, &replacement)?;
        if quota {
            super::quota_limits::park_if_expired(tx, group, id, &replacement)?;
        }
        let failed_nick: Option<String> = tx
            .query_row(
                "SELECT nick FROM models WHERE resolved_slug=? LIMIT 1",
                [binding.model.as_str()],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(reset) = quota_reset {
            crate::orchestrator::watchdog::suspend_quota_deadlines_in(tx, group.accepted_at)?;
            if !quota_announced {
                group.push(
                    tx,
                    envelope(
                        id,
                        Actor::System,
                        vec![Recipient::Me],
                        EnvelopePayload::SystemNotice(SystemNotice {
                            code: Text::new("FREE_QUOTA_EXHAUSTED").expect("code"),
                            text: Text::diagnostic(if super::quota_pause::fallback(failure) {
                                failure.text.to_string()
                            } else {
                                squad_protocol::free_quota::line(reset)
                            }),
                            work_id: Some(replacement.work_id),
                            debate_id: work.debate_id,
                            case_id: work.case_id,
                            contest_id: work.contest_id,
                        }),
                    ),
                )?;
            }
            return Ok(true);
        }
        group.push(
            tx,
            envelope(
                id,
                Actor::System,
                vec![Recipient::Me],
                EnvelopePayload::SystemNotice(SystemNotice {
                    code: Text::new("MODEL_FAILOVER").expect("code"),
                    text: Text::new(format!(
                        "{} {}. {} is {} instead.{}",
                        failed_nick.as_deref().unwrap_or(binding.model.as_str()),
                        if failure.provider_status == Some(429)
                            || failure.code == ErrorCode::RATE_LIMITED
                        {
                            "is rate-limited"
                        } else {
                            "could not answer"
                        },
                        nick,
                        if patch { "patching" } else { "answering" },
                        if recent { " Every other eligible model is unavailable; using a recently failed model only as a last resort." } else { "" }
                    ))
                    .map_err(|_| StoreError::Unavailable)?,
                    work_id: Some(work.work_id),
                    debate_id: work.debate_id,
                    case_id: work.case_id,
                    contest_id: work.contest_id,
                }),
            ),
        )?;
        return Ok(true);
    }
    if patch {
        let reason = if budget_blocked > 0 {
            "Automatic Patch failover stopped: remaining replacements exceed the admitted budget or call bound. Change models; the saved plan and findings are kept. An untried explicit retry is checked separately."
        } else {
            "Automatic Patch failover stopped: no untried eligible replacement remains in the admitted price class. Change models; the saved plan and findings are kept."
        };
        let mut query = tx.prepare("SELECT resolved_slug FROM models WHERE role='member'")?;
        let stopped_models = query
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<std::collections::BTreeSet<_>>>()?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.patchAutomaticStop',?,'$.patchAutomaticStopModels',json(?)) WHERE work_id=?",params![reason,serde_json::to_string(&stopped_models)?,work.work_id.to_string()])?;
    }
    Ok(false)
}

fn recently_failed(db: &rusqlite::Connection, model: &str, now: DateTime) -> Result<bool> {
    Ok(db.query_row("SELECT EXISTS(SELECT 1 FROM attempts WHERE model=? AND outcome='failed' AND COALESCE(ended_at,started_at)>?)",params![model,now.checked_sub_signed(chrono::Duration::minutes(5)).ok_or_else(|| StoreError::Domain(ErrorCode::INVALID_REFERENCE, "Stored failure timestamp overflow"))?.to_rfc3339()],|r|r.get(0))?)
}
#[cfg(test)]
mod tests {
    #[test]
    fn recent_failure_is_timed_from_the_end_of_a_long_call() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE attempts(model TEXT,outcome TEXT,started_at TEXT,ended_at TEXT)",
        )
        .unwrap();
        let now = chrono::Utc::now();
        db.execute(
            "INSERT INTO attempts VALUES ('fixture/model','failed',?,?)",
            rusqlite::params![
                (now - chrono::Duration::minutes(10)).to_rfc3339(),
                (now - chrono::Duration::seconds(5)).to_rfc3339()
            ],
        )
        .unwrap();
        assert!(super::recently_failed(&db, "fixture/model", now).unwrap());
        db.execute(
            "UPDATE attempts SET ended_at=?",
            [(now - chrono::Duration::minutes(6)).to_rfc3339()],
        )
        .unwrap();
        assert!(!super::recently_failed(&db, "fixture/model", now).unwrap());
        db.execute(
            "UPDATE attempts SET ended_at=NULL,started_at=?",
            [(now - chrono::Duration::seconds(5)).to_rfc3339()],
        )
        .unwrap();
        assert!(super::recently_failed(&db, "fixture/model", now).unwrap());
    }
}

#[cfg(test)]
#[path = "failover_tests.rs"]
mod coverage;

#[cfg(test)]
#[path = "failover_resume_tests.rs"]
mod resume_coverage;

#[cfg(test)]
#[path = "quota_limits_tests.rs"]
mod quota_limit_coverage;
