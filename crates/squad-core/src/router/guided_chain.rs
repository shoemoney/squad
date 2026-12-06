//! Ahead-of-time guided-chain planning from admitted output ceilings.
//! Future source does not exist yet: quote its bounded size, not invented prose
//! or a guessed model token count. Every stage is re-quoted at admission.
use super::{
    bounds::{self, Step},
    *,
};
use crate::prompts::PromptPack;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StageForecast {
    pub stage: String,
    pub first_pass_bound_usd: Option<f64>,
    pub reserved_usd: Option<f64>,
    pub unavailable: Option<String>,
    #[serde(default)]
    pub source_coverage: Option<String>,
    #[serde(default)]
    pub context_warning: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Forecast {
    pub stages: Vec<StageForecast>,
    pub reserved_usd: Option<f64>,
    pub remaining_usd: f64,
    pub affordable: bool,
    pub next_stage_affordable: bool,
    pub method: String,
}
fn bounded_source(bytes: u64) -> Result<String> {
    let size = usize::try_from(bytes).map_err(|_| StoreError::Unavailable)?;
    // Backslashes exercise JSON's maximum two-byte escape expansion.
    Ok("\\".repeat(size))
}
#[allow(clippy::too_many_arguments)]
pub fn forecast(
    db: &Connection,
    bindings: &BTreeMap<String, ExecutorBinding>,
    pack: &PromptPack,
    entrants: &[MemberNick],
    prompt: &str,
    entry_tokens: u32,
    first: &[Step],
    remaining_usd: f64,
    config: Option<&SquadConfig>,
) -> Result<Forecast> {
    let contest = ContestId::new();
    let leader = entrants.first().ok_or(StoreError::Unavailable)?.clone();
    let plan = bounded_source(bounds::artifact(entry_tokens))?;
    let initial = FollowupContent {
        question: prompt.into(),
        plan,
        final_entries: vec![],
        findings: vec![],
    };
    let attack = super::blow_it_up::steps(
        pack,
        &squad_protocol::blow_it_up::BlowItUpSetup {
            contest_id: contest,
            target: initial.material(FollowupMode::BlowItUp, false),
            scope: String::new(),
            participants: entrants.to_vec(),
            lenses: Default::default(),
            source_event_ids: vec![],
        },
        constants::PLAN_WORDS,
    )?;
    let accepted_attack = attack.iter().try_fold(0u64, |sum, step| {
        sum.checked_add(bounds::artifact(step.visible).saturating_mul(u64::from(step.calls)))
            .ok_or(StoreError::Unavailable)
    })?;
    let ledger = bounded_source(bounds::project(accepted_attack))?;
    let retained = FollowupContent {
        findings: vec![ledger],
        ..initial
    };
    let patch_material = retained.material(FollowupMode::Patch, false);
    let roster = serde_json::json!(
        entrants
            .iter()
            .map(|nick| nick.as_str())
            .collect::<Vec<_>>()
    );
    let system = entrants
        .iter()
        .map(|nick| {
            let agent =
                config.and_then(|config| config.agents.iter().find(|agent| &agent.nick == nick));
            let inputs = crate::prompts::Inputs::from([
                ("nick".into(), serde_json::json!(nick)),
                (
                    "model_slug".into(),
                    serde_json::json!(
                        bindings
                            .get(nick.as_str())
                            .map(|binding| binding.model.as_str())
                            .unwrap_or("")
                    ),
                ),
                ("member_nicks_json".into(), roster.clone()),
                (
                    "user_name_json".into(),
                    serde_json::json!(
                        config
                            .map(|config| config.user.name.as_str())
                            .unwrap_or("you")
                    ),
                ),
                (
                    "persona_json".into(),
                    serde_json::json!(agent.map(|agent| agent.persona.as_str()).unwrap_or("")),
                ),
                (
                    "room_word_limit".into(),
                    serde_json::json!(config.map_or(constants::ROOM_WORDS, |config| {
                        config.prompts.limits.room_words
                    })),
                ),
            ]);
            pack.render_template("room.system", &inputs)
                .map(|system| system.len() as u64)
                .map_err(|_| StoreError::Unavailable)
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .max()
        .unwrap_or(0);
    // Same sizing rule as the real Patch work: a rewrite of the whole plan.
    let patch_visible = constants::patch_visible_tokens(patch_material.len() as u64);
    let patch = vec![Step {
        repair_extra: Some(bounds::artifact(patch_visible).saturating_add(1024)),
        kind: WorkKind::Reply,
        target: leader.to_string(),
        alternatives: entrants.iter().skip(1).map(ToString::to_string).collect(),
        template: system,
        schema: 0,
        data: bounds::json_text(&patch_material),
        visible: patch_visible,
        calls: 1,
        attempts: 2,
    }];
    let patched = bounded_source(bounds::artifact(patch_visible))?;
    let nancy = super::negative_nancy::steps(
        pack,
        &squad_protocol::negative_nancy::NegativeNancySetup {
            contest_id: contest,
            original_question: prompt.into(),
            target: patched.clone(),
            scope: String::new(),
            participants: entrants.to_vec(),
            author: leader,
            rounds: 3,
            source_event_ids: vec![],
            saved_result_path: String::new(),
        },
        constants::PLAN_WORDS,
    )?;
    let accepted_nancy = nancy.iter().try_fold(0u64, |sum, step| {
        sum.checked_add(bounds::artifact(step.visible).saturating_mul(u64::from(step.calls)))
            .ok_or(StoreError::Unavailable)
    })?;
    let final_material = FollowupContent {
        question: prompt.into(),
        // The revised plan the PRD reads is as long as the revision allowance.
        plan: bounded_source(bounds::artifact(constants::nancy_revision_visible_tokens(
            patched.len() as u64,
        )))?,
        final_entries: vec![],
        findings: vec![
            retained.findings[0].clone(),
            bounded_source(bounds::project(accepted_nancy))?,
        ],
    }
    .material(FollowupMode::Prd, false);
    // The closing write reads the same revised plan and findings the PRD stage does.
    let final_len = final_material.len() as u64;
    let final_data = bounds::json_text(&final_material);
    let human_review: i64 = db.query_row(
        "SELECT value FROM vars WHERE name='PRD_HUMAN_REVIEW'",
        [],
        |row| row.get(0),
    )?;
    let mut prd_setup = squad_protocol::bass_ackwards_prd::BassAckwardsPrdSetup {
        contest_id: contest,
        end_result: final_material,
        today: None,
        participants: entrants.to_vec(),
        human_review: human_review == 1,
        rotation: vec![],
        models: bindings.clone(),
        prompt_refs: Default::default(),
        room_words: config.map_or(constants::ROOM_WORDS, |config| {
            config.prompts.limits.room_words
        }),
        plan_words: config.map_or(constants::PLAN_WORDS, |config| {
            config.prompts.limits.plan_words
        }),
        prd_words: 2400,
        data_dir: ".".into(),
        redaction_tokens: vec![],
    };
    let mut stages = vec![];
    for (name, steps) in [
        ("tournament", first),
        ("attack", attack.as_slice()),
        ("patch", patch.as_slice()),
        ("nancy", nancy.as_slice()),
    ] {
        let low;
        let stage_bindings = if name == "patch" {
            low = bounds::patch_bindings(bindings);
            &low
        } else {
            bindings
        };
        stages.push(quote_stage(db, stage_bindings, name, steps, None)?);
    }
    let full_steps = super::bass_ackwards_prd::steps(&prd_setup, pack)?;
    let mut prd = quote_stage(db, bindings, "prd", &full_steps, None)?;
    let preceding = stages
        .iter()
        .map(|stage| stage.reserved_usd)
        .collect::<Option<Vec<_>>>()
        .map(|costs| costs.into_iter().sum::<f64>());
    if prd.reserved_usd.is_none()
        || prd.context_warning.is_some()
        || preceding
            .zip(prd.reserved_usd)
            .is_some_and(|(before, prd)| before + prd > remaining_usd)
    {
        let smallest = entrants
            .iter()
            .map(|nick| nick.as_str())
            .chain(std::iter::once("judge"))
            .filter_map(|nick| bindings.get(nick))
            .map(|binding| {
                db.query_row(
                    "SELECT context_length FROM catalog WHERE slug=?",
                    [binding.model.as_str()],
                    |row| row.get::<_, i64>(0),
                )
            })
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into_iter()
            .min()
            .unwrap_or(131072);
        let budget = squad_protocol::followup::context_summary_byte_budget(smallest);
        let mut alternatives = vec![];
        for staged in [false, true] {
            // Any canonical summary is at most this shared budget. Preserve maximum
            // JSON escape expansion rather than pretending its future prose is known.
            prd_setup.end_result = bounded_source(budget as u64)?;
            prd_setup.prd_words =
                squad_protocol::bass_ackwards_prd::context_word_limit(staged, smallest);
            prd_setup.plan_words = config
                .map_or(constants::PLAN_WORDS, |config| {
                    config.prompts.limits.plan_words
                })
                .min(prd_setup.prd_words);
            let steps = super::bass_ackwards_prd::steps(&prd_setup, pack)?;
            let coverage = Some(format!(
                "{} context-sized source summary; partial source coverage; complete originals remain saved; explicit approval required at the PRD stage",
                if staged {
                    "Smaller staged"
                } else {
                    "Extractive"
                }
            ));
            let quote = quote_stage(db, bindings, "prd", &steps, coverage)?;
            if quote.reserved_usd.is_some() && quote.context_warning.is_none() {
                alternatives.push(quote);
            }
        }
        if let Some(cheapest) = alternatives.into_iter().min_by(|left, right| {
            left.reserved_usd
                .unwrap_or(f64::INFINITY)
                .total_cmp(&right.reserved_usd.unwrap_or(f64::INFINITY))
        }) {
            prd = cheapest;
        }
    }
    stages.push(prd);
    // One closing call on the judge's model, sized and priced like the real work.
    let author = entrants.first().ok_or(StoreError::Unavailable)?;
    let seated = super::followups::final_write_bindings(bindings, author.as_str())?;
    let closing_visible = constants::final_write_visible_tokens(final_len);
    let closing = [Step {
        repair_extra: None,
        kind: WorkKind::Reply,
        target: author.to_string(),
        alternatives: vec![],
        template: constants::FINAL_WRITE_SYSTEM.len() as u64,
        schema: 0,
        data: final_data.saturating_add(4096),
        visible: closing_visible,
        calls: 1,
        attempts: u32::from(constants::attempt_limit(&WorkKind::Reply)),
    }];
    stages.push(quote_stage(db, &seated, "final_write", &closing, None)?);
    let reserved_usd = stages
        .iter()
        .map(|stage| stage.reserved_usd)
        .collect::<Option<Vec<_>>>()
        .map(|prices| prices.into_iter().sum::<f64>());
    let affordable = reserved_usd.is_some_and(|reserve| reserve <= remaining_usd);
    let next_stage_affordable = stages
        .first()
        .and_then(|first| first.first_pass_bound_usd)
        .zip(stages.get(1).and_then(|next| next.reserved_usd))
        .is_some_and(|(first, next)| first + next <= remaining_usd);
    Ok(Forecast{stages,reserved_usd,remaining_usd,affordable,next_stage_affordable,method:"Projected maximum source sizes from admitted output ceilings; shared stage schemas, prompts, reasoning and retry bounds. Future stages are checked again against their actual saved inputs; this is not a reservation or a promise of completion.".into()})
}

fn quote_stage(
    db: &Connection,
    bindings: &BTreeMap<String, ExecutorBinding>,
    name: &str,
    steps: &[Step],
    source_coverage: Option<String>,
) -> Result<StageForecast> {
    let strict = bounds::price(db, bindings, steps);
    let (price,context_warning)=match strict {
        Err(error) if error.domain_code()==Some(ErrorCode::CONTEXT_TOO_LARGE) => (
            bounds::price_projection(db,bindings,steps),
            Some("Maximum future source size may need an explicitly approved summary or a different model; actual source is checked again before admission.".to_string())
        ),
        price=>(price,None),
    };
    Ok(match price {
        Ok(price) => StageForecast {
            stage: name.into(),
            first_pass_bound_usd: Some(price.estimated_usd),
            reserved_usd: Some(price.reserved_usd()),
            unavailable: None,
            source_coverage,
            context_warning,
        },
        Err(error) if error.domain_code().is_some() => StageForecast {
            stage: name.into(),
            first_pass_bound_usd: None,
            reserved_usd: None,
            unavailable: Some(error.to_string()),
            source_coverage,
            context_warning,
        },
        Err(error) => return Err(error),
    })
}
