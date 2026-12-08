//! Catalog ceilings use engine step plans and retry policy, never flat multipliers.
use crate::{app::App, now_what::Action};
use squad_core::{
    prompts::PromptPack,
    router::{
        self,
        bounds::{self, Step},
    },
};
use squad_protocol::{
    bass_ackwards_prd::BassAckwardsPrdSetup, blow_it_up::BlowItUpSetup,
    negative_nancy::NegativeNancySetup, *,
};

pub(crate) fn preview(
    app: &App,
    action: Action,
    targets: Option<&[MemberNick]>,
    leader: Option<&MemberNick>,
) -> Option<f64> {
    let steps = planned_steps(app, action, targets, leader)?;
    bounds::catalog_ceiling(&app.session.snapshot.models, &steps).ok()
}
fn planned_steps(
    app: &App,
    action: Action,
    targets: Option<&[MemberNick]>,
    leader: Option<&MemberNick>,
) -> Option<Vec<Step>> {
    let members = targets.unwrap_or(&app.session.snapshot.context.roster);
    let author = leader.or_else(|| members.first())?.clone();
    if members.is_empty() {
        return None;
    }
    let pack = PromptPack::from_override_dir(None).ok()?;
    let step = |kind: WorkKind, target: String, calls| Step {
        repair_extra: None,
        attempts: u32::from(constants::attempt_limit(&kind)),
        kind,
        target,
        alternatives: vec![],
        template: 0,
        schema: 0,
        data: 0,
        visible: 0,
        calls,
    };
    let steps = match action {
        Action::Nancy => router::negative_nancy::steps(
            &pack,
            &NegativeNancySetup {
                contest_id: ContestId::new(),
                original_question: String::new(),
                target: String::new(),
                scope: String::new(),
                participants: members.to_vec(),
                author,
                // Saved follow-ups explicitly select three rounds in the engine.
                // Startup may select any supported round count, so cover all five.
                rounds: if targets.is_some() { 3 } else { 5 },
                source_event_ids: vec![],
                saved_result_path: String::new(),
            },
            0,
        )
        .ok()?,
        Action::BlowUp => router::blow_it_up::steps(
            &pack,
            &BlowItUpSetup {
                contest_id: ContestId::new(),
                target: String::new(),
                scope: String::new(),
                participants: members.to_vec(),
                lenses: Default::default(),
                source_event_ids: vec![],
            },
            0,
        )
        .ok()?,
        Action::Forge => router::forge::steps(members, "", "", &[0; 4], (0, 0)),
        Action::Prd => router::bass_ackwards_prd::steps(
            &BassAckwardsPrdSetup {
                contest_id: ContestId::new(),
                end_result: String::new(),
                today: None,
                participants: members.to_vec(),
                human_review: true,
                rotation: members.to_vec(),
                models: Default::default(),
                prompt_refs: Default::default(),
                room_words: 0,
                plan_words: 0,
                prd_words: 0,
                data_dir: String::new(),
                redaction_tokens: vec![],
            },
            &pack,
        )
        .ok()?,
        Action::Grill => {
            let setup = GrillSetup {
                contest_id: ContestId::new(),
                leader: author.clone(),
                grillers: members.iter().filter(|m| **m != author).cloned().collect(),
                source_message_id: MessageId::new(),
                initial_plan: String::new(),
                focus: String::new(),
                total_rounds: u32::from(
                    app.session
                        .snapshot
                        .context
                        .vars
                        .get(&VariableName::GrillRounds)
                        .copied()
                        .unwrap_or(VariableName::GrillRounds.spec().default),
                ),
            };
            let mut s = step(
                WorkKind::GrillQuestion,
                author.to_string(),
                setup.normal_calls(),
            );
            // Any member can run a question; answers and rebuilds use the leader.
            s.alternatives = members
                .iter()
                .filter(|m| **m != author)
                .map(ToString::to_string)
                .collect();
            vec![s]
        }
        Action::Patch | Action::Ask => vec![step(WorkKind::Reply, author.to_string(), 1)],
        Action::Rematch => {
            if let Some(result) = &app.now_what.result {
                let repeated = match result.kind {
                    ContestKind::BlowItUp => Some(Action::BlowUp),
                    ContestKind::NegativeNancy => Some(Action::Nancy),
                    ContestKind::Forge => Some(Action::Forge),
                    ContestKind::BassAckwardsPrd => Some(Action::Prd),
                    _ => None,
                };
                if let Some(action) = repeated {
                    return planned_steps(app, action, targets, leader);
                }
                let settings = app.session.snapshot.events.iter().find_map(|e| {
                    (Some(e.base.id) == result.repeat.as_ref().map(|s| s.question))
                        .then(|| stored_script_setup(&e.content))
                        .flatten()
                });
                let rounds = settings
                    .as_ref()
                    .and_then(|s| s.settings.get("rounds"))
                    .and_then(|v| v.as_u64())
                    .and_then(|n| u32::try_from(n).ok())
                    .unwrap_or(u32::from(constants::MAX_ROUNDS));
                match result.kind {
                    ContestKind::Forecast => {
                        return router::forecast::steps(
                            &forecast::ForecastSetup {
                                contest_id: ContestId::new(),
                                question: "preview".parse().ok()?,
                                background: String::new(),
                                participants: members.to_vec(),
                                models: Default::default(),
                                prompt_refs: Default::default(),
                                room_words: 0,
                                plan_words: 0,
                                redaction_tokens: vec![],
                            },
                            &pack,
                        )
                        .ok();
                    }
                    ContestKind::Decide => {
                        return Some(router::decide::steps(members, "", true, &[0; 6]));
                    }
                    ContestKind::Negotiate => {
                        return Some(router::negotiate::steps(
                            members, "", "", &[0; 6], 0, rounds,
                        ));
                    }
                    ContestKind::Readback => {
                        return Some(router::readback::steps(members, rounds, "", &[0; 4], 0));
                    }
                    ContestKind::Rank => {
                        return router::rank::steps(
                            &rank::RankSetup {
                                criterion: String::new(),
                                items: vec![],
                                participants: members.to_vec(),
                                pairs: vec![],
                                votes_per_pair: 0,
                                deal: Default::default(),
                                models: Default::default(),
                                prompt_refs: Default::default(),
                                room_words: 0,
                            },
                            &[0; 2],
                        )
                        .ok();
                    }
                    ContestKind::Debate => {
                        let rounds = u32::from(
                            app.session
                                .snapshot
                                .context
                                .vars
                                .get(&VariableName::Rounds)
                                .copied()
                                .unwrap_or(VariableName::Rounds.spec().default),
                        );
                        let preflight = DebatePreflight {
                            judge_only: false,
                            debate_id: DebateId::new(),
                            plan_id: PlanId::new(),
                            expires_at: "2026-12-01T00:00:00Z".parse().ok()?,
                            estimate: DebateEstimate {
                                estimated_usd: 0.,
                                reserved_usd: 0.,
                                remaining_usd: 0.,
                                model_calls: 0,
                            },
                            judge_model: None,
                            warning: None,
                            confirmation_required: false,
                            debaters: [members.first()?.clone(), members.get(1)?.clone()],
                            rounds,
                            judge_requested: true,
                            opening_round_required: true,
                        };
                        let mut bound = step(
                            WorkKind::DebateTurn,
                            "judge".into(),
                            preflight.reserved_calls(),
                        );
                        bound.attempts = 1; // reserved_calls already includes every repair.
                        bound.alternatives = members.iter().map(ToString::to_string).collect();
                        return Some(vec![bound]);
                    }
                    ContestKind::Tournament => (),
                    _ => return None,
                }
            }
            // Cover judge and peer tournaments, including replay and fallback.
            let mut steps =
                router::tournaments::planned_steps(&pack, members, "", 0, TournamentJury::Judge)
                    .ok()?;
            steps.extend(
                router::tournaments::planned_steps(&pack, members, "", 0, TournamentJury::Peers)
                    .ok()?,
            );
            steps
        }
        _ => return None,
    };
    Some(steps)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_followup_ceiling_covers_engine_reservation_with_repairs_and_fallbacks() {
        let mut app =
            App::new(crate::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        for count in [2, 4, 12] {
            let members: Vec<MemberNick> = (0..count)
                .map(|i| format!("m{i}").parse().unwrap())
                .collect();
            app.session.snapshot.context.roster = members.clone();
            let db = squad_store::open(":memory:").unwrap();
            db.execute_batch("CREATE TABLE catalog(slug TEXT, context_length INTEGER, pricing_json TEXT, supported_params_json TEXT, max_output INTEGER);").unwrap();
            let mut bindings = std::collections::BTreeMap::new();
            app.session.snapshot.models.clear();
            for (i, actor) in members
                .iter()
                .cloned()
                .map(Actor::Member)
                .chain(std::iter::once(Actor::Judge))
                .enumerate()
            {
                let slug = format!("fixture/model{i}");
                let pricing = serde_json::json!({"prompt":0.000001*(i+1) as f64,"completion":"0.000003","request":"0.0003"});
                db.execute(
                    "INSERT INTO catalog VALUES (?1,100000000,?2,'[\"reasoning\"]',NULL)",
                    [&slug, &pricing.to_string()],
                )
                .unwrap();
                bindings.insert(
                    actor.to_string(),
                    ExecutorBinding {
                        model: slug.parse().unwrap(),
                        effort: ReasoningEffort::High,
                    },
                );
                app.session.snapshot.models.push(Model {
                    nick: actor,
                    requested_slug: slug.parse().unwrap(),
                    resolved_slug: slug.parse().unwrap(),
                    roster_order: None,
                    context_length: 100000000,
                    pricing,
                    resolved_at: "2026-12-01T00:00:00Z".parse().unwrap(),
                });
            }
            for kind in [
                ContestKind::Tournament,
                ContestKind::Debate,
                ContestKind::Forge,
                ContestKind::BassAckwardsPrd,
                ContestKind::Forecast,
                ContestKind::Decide,
                ContestKind::Negotiate,
                ContestKind::Readback,
                ContestKind::Rank,
            ] {
                app.now_what.result = Some(serde_json::from_value(serde_json::json!({
                    "id": ContestId::new(), "kind": kind, "question": "task", "rematch_prompt": "task",
                    "members": members, "status": "Complete", "can_save": true,
                })).unwrap());
                let steps =
                    planned_steps(&app, Action::Rematch, Some(&members), members.first()).unwrap();
                let actual = bounds::price(&db, &bindings, &steps)
                    .unwrap()
                    .reserved_usd();
                assert!(
                    preview(&app, Action::Rematch, Some(&members), members.first()).unwrap()
                        >= actual,
                    "repeat {kind:?}"
                );
            }
            app.now_what.result = None;
            for rounds in [1, 3, 10] {
                app.session
                    .snapshot
                    .context
                    .vars
                    .insert(VariableName::GrillRounds, rounds);
                for action in [
                    Action::BlowUp,
                    Action::Nancy,
                    Action::Grill,
                    Action::Patch,
                    Action::Forge,
                    Action::Prd,
                    Action::Ask,
                    Action::Rematch,
                ] {
                    let mut steps =
                        planned_steps(&app, action, Some(&members), members.first()).unwrap();
                    // Give the engine non-empty prompts and schemas; all repairs
                    // and alternate judges are priced by the actual engine list.
                    for step in &mut steps {
                        step.template = 1000;
                        step.schema = 1000;
                        step.data += 1000;
                        step.visible = step.visible.max(8192);
                    }
                    let actual = bounds::price(&db, &bindings, &steps)
                        .unwrap()
                        .reserved_usd();
                    let shown = preview(&app, action, Some(&members), members.first()).unwrap();
                    assert!(
                        shown >= actual,
                        "{action:?}, members={count}, rounds={rounds}: {shown} < {actual}"
                    );
                    let label = crate::now_what::price_preview(&app, action, 1000);
                    assert_eq!(
                        label, "priced when you start",
                        "catalog bounds must never masquerade as material quotes"
                    );
                    assert!(!label.contains('$'));
                }
            }
        }
    }
}
