//! A quoted stage has one explicit human approval, bound to its frozen contract.
use super::*;
use rusqlite::{OptionalExtension, Transaction};
use squad_store::commit::CommitGroup;
use std::collections::VecDeque;

#[derive(Clone)]
pub(super) struct Context {
    source: SavedFollowup,
    material: String,
    execution: String,
}
#[derive(Clone)]
pub(super) struct Receipt {
    context: Context,
    plan: String,
    ceiling: i64,
    calls: u32,
    expires: DateTime,
    disclosure: Option<String>,
    tournament: Option<TournamentQuoteConfirmation>,
}
pub(super) struct Approval {
    pub receipt: Option<Receipt>,
    pub fingerprint: String,
}

#[derive(Default)]
pub(super) struct Receipts(VecDeque<(EventId, Receipt)>);
impl Receipts {
    pub fn insert(&mut self, id: EventId, receipt: Receipt) {
        self.0
            .retain(|(key, prior)| *key != id && prior.expires > chrono::Utc::now());
        while self.0.len() >= 256 {
            self.0.pop_front();
        }
        self.0.push_back((id, receipt));
    }
    pub fn attach_recovery(&self, error: &mut ErrorPayload) -> Result<()> {
        let Some(recovery) = &mut error.recovery else {
            return Ok(());
        };
        let mut approvals = serde_json::Map::new();
        for option in &recovery.options {
            if option.action != RecoveryAction::Submit {
                continue;
            }
            let Some(source) = option
                .draft
                .as_deref()
                .and_then(|draft| serde_json::from_str::<SavedFollowup>(draft).ok())
            else {
                continue;
            };
            if let Some((id, receipt)) = self.0.iter().rev().find(|(_, receipt)| {
                receipt.expires > chrono::Utc::now() && receipt.context.source == source
            }) {
                approvals.insert(
                    option.key.clone(),
                    serde_json::to_value(receipt.authority(*id)?)?,
                );
            }
        }
        if !approvals.is_empty() {
            recovery.details["stageQuoteApprovals"] = approvals.into();
        }
        Ok(())
    }
    pub fn take(&mut self, id: EventId) -> Option<Receipt> {
        let index = self.0.iter().position(|(key, _)| *key == id)?;
        let (_, receipt) = self.0.remove(index)?;
        (receipt.expires > chrono::Utc::now()).then_some(receipt)
    }
}

pub(super) fn supported(resolved: &followups::Resolved) -> bool {
    resolved.grill.is_some()
        || resolved.parsed.as_ref().is_some_and(|parsed| {
            new_mode_parsed_kind(parsed).is_some()
                || matches!(parsed, ParsedInput::Tournament { .. })
        })
}

pub(super) fn context(
    db: &rusqlite::Connection,
    source: SavedFollowup,
    resolved: &followups::Resolved,
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: Option<&SquadConfig>,
) -> Result<Context> {
    let mut grill = serde_json::to_value(&resolved.grill)?;
    if let Some(grill) = grill.as_object_mut() {
        grill.remove("contestId");
    }
    let material = squad_store::commit::digest(
        &serde_json::json!({"parsed":resolved.parsed,"grill":grill,"entryTokens":resolved.input.tournament_entry_tokens}),
    )?;
    let mut catalog = BTreeMap::new();
    for binding in bindings.values() {
        let row: Option<(i64, Option<i64>, String, String)> = db.query_row("SELECT context_length,max_output,pricing_json,supported_params_json FROM catalog WHERE slug=?",[binding.model.as_str()],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?))).optional()?;
        let metadata = if let Some(row) = row {
            serde_json::json!({"context":row.0,"maxOutput":row.1,"prices":serde_json::from_str::<serde_json::Value>(&row.2)?,"supported":serde_json::from_str::<serde_json::Value>(&row.3)?})
        } else {
            serde_json::Value::Null
        };
        catalog.insert(binding.model.to_string(), metadata);
    }
    let pack = crate::prompts::PromptPack::from_override_dir(
        config.and_then(|config| config.prompts.directory.as_deref()),
    )
    .map_err(|_| StoreError::Unavailable)?;
    let settings = config.map(|config|serde_json::json!({"user":config.user.name,"personas":config.agents.iter().map(|agent|(agent.nick.as_str(),&agent.persona,agent.reasoning_effort)).collect::<Vec<_>>(),"limits":[config.prompts.limits.room_words,config.prompts.limits.turn_words,config.prompts.limits.final_turn_words,config.prompts.limits.plan_words]}));
    let execution = squad_store::commit::digest(&(bindings, catalog, pack, settings))?;
    Ok(Context {
        source,
        material,
        execution,
    })
}

pub(super) fn freeze_context(
    db: &rusqlite::Connection,
    mut context: Context,
    plan: &ContestPreflight,
) -> Result<Context> {
    let mut frozen = match plan.kind {
        ContestKind::BassAckwardsPrd => {
            serde_json::to_value(squad_store::bass_ackwards_prd::get::<
                squad_protocol::bass_ackwards_prd::BassAckwardsPrdSetup,
            >(db, plan.contest_id, "setup")?)?
        }
        ContestKind::Forge => {
            serde_json::to_value(squad_store::forge::setup(db, plan.contest_id)?)?
        }
        ContestKind::Tournament => {
            let raw:Option<String>=db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.member_prompts'",[plan.contest_id.to_string()],|row|row.get(0)).optional()?;
            raw.map(|raw| serde_json::from_str::<serde_json::Value>(&raw))
                .transpose()?
                .unwrap_or_default()
        }
        _ => serde_json::Value::Null,
    };
    if let Some(object) = frozen.as_object_mut() {
        object.remove("contestId");
        if plan.kind == ContestKind::BassAckwardsPrd {
            object.remove("rotation");
        }
    }
    normalize_allocations(&mut frozen, plan);
    // PRD may select a different affordable retained-merge judge during
    // preparation. Freeze that actual choice, not merely the outer room map.
    context.execution = squad_store::commit::digest(&(context.execution, frozen))?;
    Ok(context)
}

fn normalize_allocations(value: &mut serde_json::Value, plan: &ContestPreflight) {
    match value {
        serde_json::Value::String(value) => {
            *value = value
                .replace(&plan.contest_id.to_string(), "<contest allocation>")
                .replace(&plan.plan_id.to_string(), "<plan allocation>")
        }
        serde_json::Value::Array(values) => {
            for value in values {
                normalize_allocations(value, plan);
            }
        }
        serde_json::Value::Object(values) => {
            for value in values.values_mut() {
                normalize_allocations(value, plan);
            }
        }
        _ => {}
    }
}

pub(super) fn plan_digest(plan: &ContestPreflight) -> Result<String> {
    let mut settings = plan.settings.clone();
    if let Some(settings) = settings.as_object_mut() {
        // Available balance is rechecked at admission. It does not change an
        // already approved hard ceiling when that same ceiling still fits.
        settings.remove("admissionMaxMicros");
        settings.remove("approvalReviewReason");
        settings.remove("guidedChain");
        if let Some(setup) = settings
            .get_mut("setup")
            .and_then(serde_json::Value::as_object_mut)
        {
            setup.remove("contestId");
        }
    }
    normalize_allocations(&mut settings, plan);
    squad_store::commit::digest(&(plan.kind, &plan.participants, settings))
}
impl Receipt {
    pub fn fingerprint(&self) -> Result<String> {
        squad_store::commit::digest(&(
            &self.context.source,
            &self.context.material,
            &self.context.execution,
            &self.plan,
            self.ceiling,
            self.calls,
            self.expires,
            &self.disclosure,
            &self.tournament,
        ))
    }
    pub fn authority(&self, quote_request_id: EventId) -> Result<FollowupQuoteAuthority> {
        Ok(FollowupQuoteAuthority {
            quote_request_id,
            fingerprint: self.fingerprint()?,
            disclosure: self.disclosure.clone(),
            tournament: self.tournament.clone(),
        })
    }
    pub fn new(
        context: Context,
        plan: &ContestPreflight,
        entry_ceiling_requested: bool,
        threshold: f64,
    ) -> Result<Self> {
        // Quote preparation forces a speculative preflight even below the
        // live threshold. Reuse the actual Tournament admission rule here.
        let tournament = if plan.kind == ContestKind::Tournament {
            let worst_case_usd = plan.settings["worstCaseUsd"]
                .as_f64()
                .filter(|ceiling| ceiling.is_finite() && *ceiling >= plan.estimate.reserved_usd)
                .ok_or(StoreError::Unavailable)?;
            Some(TournamentQuoteConfirmation {
                worst_case_usd,
                confirmation_required: tournaments::requires_confirmation(
                    worst_case_usd,
                    threshold,
                    entry_ceiling_requested,
                ),
            })
        } else {
            None
        };
        Ok(Self {
            context,
            plan: plan_digest(plan)?,
            ceiling: squad_store::accounting::reported_micros(plan.estimate.reserved_usd)
                .map_err(|_| StoreError::Unavailable)?,
            calls: plan.estimate.model_calls,
            expires: plan.expires_at,
            disclosure: plan.warning.as_ref().map(ToString::to_string),
            tournament,
        })
    }
    fn changed(&self, context: &Context, plan: &ContestPreflight) -> Result<Option<&'static str>> {
        Ok(
            if self.context.source != context.source || self.context.material != context.material {
                Some("The saved material or stage options changed after the first quote.")
            } else if self.context.execution != context.execution {
                Some(
                    "The physical models, context/output limits, prices or prompt settings changed after the first quote.",
                )
            } else if self.plan != plan_digest(plan)? {
                Some(
                    "The frozen per-attempt caps, output budget or planner settings changed after the first quote.",
                )
            } else if self.ceiling
                != squad_store::accounting::reported_micros(plan.estimate.reserved_usd)
                    .map_err(|_| StoreError::Unavailable)?
                || self.calls != plan.estimate.model_calls
            {
                Some("The bounded maximum or number of calls changed after the first quote.")
            } else {
                None
            },
        )
    }
}

pub(super) fn quote(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    resolved: followups::Resolved,
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: Option<&SquadConfig>,
    max: i64,
) -> Result<ContestPreflight> {
    // A likely-affordable quote must freeze exactly the cap/quality the real
    // admission would use. Preparing may write a failed native stage, so an
    // unaffordable forecast retry needs a savepoint and a fresh event group.
    tx.execute_batch("SAVEPOINT stage_quote_effective_limit")?;
    match quote_once(tx, group, id, &resolved, bindings, config, max) {
        Ok(plan) => {
            tx.execute_batch("RELEASE stage_quote_effective_limit")?;
            Ok(plan)
        }
        Err(error) => {
            tx.execute_batch("ROLLBACK TO stage_quote_effective_limit")?;
            tx.execute_batch("RELEASE stage_quote_effective_limit")?;
            *group = CommitGroup::speculative(tx)?;
            if error.domain_code() == Some(ErrorCode::DAILY_MAX_REACHED) {
                quote_once(tx, group, id, &resolved, bindings, config, i64::MAX)
            } else {
                Err(error)
            }
        }
    }
}

fn quote_once(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    resolved: &followups::Resolved,
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: Option<&SquadConfig>,
    max: i64,
) -> Result<ContestPreflight> {
    let result = if let Some(setup) = resolved.grill.clone() {
        grill::prepare(
            tx,
            group,
            id,
            resolved.input.clone(),
            setup,
            bindings,
            max,
            -1.0,
            false,
            config.ok_or(StoreError::Unavailable)?,
            false,
        )?
    } else {
        let parsed = resolved.parsed.clone().ok_or(StoreError::Unavailable)?;
        if let Some(kind) = new_mode_parsed_kind(&parsed) {
            new_mode_prepare(
                kind,
                tx,
                group,
                id,
                &resolved.input,
                &parsed,
                &NewModeAdmission {
                    bindings,
                    config,
                    daily_max: max,
                    confirmation_threshold: -1.0,
                    preconfirmed: false,
                },
            )?
        } else if let ParsedInput::Tournament {
            input,
            entrants,
            prompt,
        } = &parsed
        {
            tournaments::prepare(
                tx,
                group,
                id,
                resolved.input.clone(),
                input,
                entrants,
                prompt,
                bindings,
                max,
                -1.0,
                config,
                false,
                true,
                None,
            )?
        } else {
            return Err(StoreError::Domain(
                ErrorCode::INVALID_COMMAND,
                "This action needs its own checked admission review; no authoritative stage quote is available.",
            ));
        }
    };
    match result {
        RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(plan),
            ..
        } => Ok(plan),
        RequestResult::Rejected { error, .. } => Err(StoreError::Refusal(Box::new(error))),
        _ => Err(StoreError::Unavailable),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn finish(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    result: RequestResult,
    context: Option<&Context>,
    approval: &Option<Approval>,
    saved_followup: bool,
    max: i64,
) -> Result<RequestResult> {
    if approval.is_none() && !saved_followup {
        return Ok(result);
    }
    let RequestResult::PendingConfirmation {
        request_id,
        preflight: PendingPreflight::Contest(mut plan),
        cursor,
    } = result
    else {
        return Ok(result);
    };
    let frozen_context = context
        .map(|context| freeze_context(tx, context.clone(), &plan))
        .transpose()?;
    let reason = if let Some(approval) = approval {
        if let (Some(receipt), Some(context)) = (approval.receipt.as_ref(), frozen_context.as_ref())
        {
            if receipt.fingerprint()? != approval.fingerprint {
                Some("The approval fingerprint does not match the authoritative quote.")
            } else {
                receipt.changed(context, &plan)?
            }
        } else {
            Some(
                "The prior authoritative quote is missing or expired, for example after a restart.",
            )
        }
    } else {
        Some("No earlier authoritative bounded quote approval was supplied for this stage.")
    };
    let Some(reason) = reason else {
        return match plan.kind {
            ContestKind::Tournament => {
                tournaments::resolve(tx, group, id, plan.contest_id, plan.plan_id, false, max)
            }
            ContestKind::Grill => {
                grill::resolve(tx, group, id, plan.contest_id, plan.plan_id, false, max)
            }
            _ => preflight::resolve(tx, group, id, plan.contest_id, plan.plan_id, false),
        };
    };
    let reason = format!("{reason} Review this current frozen plan; Enter confirms, Esc cancels.");
    let warning = plan
        .warning
        .as_ref()
        .map_or_else(|| reason.clone(), |warning| format!("{warning} {reason}"));
    plan.warning = Some(Text::diagnostic(warning));
    plan.settings["approvalReviewReason"] = serde_json::json!(reason);
    let raw: String = tx.query_row(
        "SELECT plan_json FROM contests WHERE contest_id=?",
        [plan.contest_id.to_string()],
        |row| row.get(0),
    )?;
    let mut frozen: serde_json::Value = serde_json::from_str(&raw)?;
    let target = if frozen.get("base").is_some() {
        &mut frozen["base"]
    } else {
        &mut frozen
    };
    target["warning"] = serde_json::to_value(&plan.warning)?;
    target["settings"]["approvalReviewReason"] = plan.settings["approvalReviewReason"].clone();
    tx.execute(
        "UPDATE contests SET plan_json=? WHERE contest_id=? AND plan_id=?",
        params![
            frozen.to_string(),
            plan.contest_id.to_string(),
            plan.plan_id.to_string()
        ],
    )?;
    Ok(RequestResult::PendingConfirmation {
        request_id,
        preflight: PendingPreflight::Contest(plan),
        cursor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn source() -> SavedFollowup {
        SavedFollowup {
            mode: FollowupMode::NegativeNancy,
            question: EventId::new(),
            plan: Some(EventId::new()),
            final_entries: vec![],
            findings: vec![],
            participants: vec![
                "member0".parse().unwrap(),
                "member1".parse().unwrap(),
                "member2".parse().unwrap(),
            ],
            leader: Some("member0".parse().unwrap()),
            summary: false,
            prd_staged: false,
            prd_free_roster: false,
        }
    }
    fn plan() -> ContestPreflight {
        ContestPreflight {
            contest_id: ContestId::new(),
            kind: ContestKind::NegativeNancy,
            plan_id: PlanId::new(),
            expires_at: chrono::Utc::now() + chrono::Duration::minutes(5),
            estimate: DebateEstimate {
                estimated_usd: 4.68,
                reserved_usd: 10.38,
                remaining_usd: 18.84,
                model_calls: 31,
            },
            participants: source().participants,
            confirmation_required: true,
            warning: None,
            settings: serde_json::json!({"attemptShares":{"attack":100000},"stepInputBounds":{"attack":12000},"outputTokens":2048,"planWords":1200,"prompts":{"attack":"frozen prompt"},"admissionMaxMicros":20000000}),
        }
    }
    #[test]
    fn tournament_receipt_reports_the_live_confirmation_rule() {
        let context = Context {
            source: source(),
            material: "material".into(),
            execution: "execution".into(),
        };
        let mut plan = plan();
        plan.kind = ContestKind::Tournament;
        plan.settings["worstCaseUsd"] = 9.0.into();
        plan.estimate.estimated_usd = 2.35;
        plan.estimate.reserved_usd = 3.52;
        for (limit, entry_ceiling, required) in
            [(4.0, false, true), (9.0, false, false), (12.0, true, true)]
        {
            let receipt = Receipt::new(context.clone(), &plan, entry_ceiling, limit).unwrap();
            let authority = receipt.authority(EventId::new()).unwrap();
            assert_eq!(
                authority.tournament,
                Some(TournamentQuoteConfirmation {
                    worst_case_usd: 9.0,
                    confirmation_required: required,
                })
            );
            assert!(
                plan.confirmation_required,
                "speculative planner forces a preview"
            );
        }
    }

    #[test]
    fn approval_contract_rejects_changed_source_material_models_cap_shape_and_output_quality() {
        let original = Context {
            source: source(),
            material: "material-v1".into(),
            execution: "physical-models-and-current-catalog-v1".into(),
        };
        let original_plan = plan();
        let receipt = Receipt::new(original.clone(), &original_plan, false, 2.0).unwrap();
        assert!(
            receipt
                .changed(&original, &original_plan)
                .unwrap()
                .is_none()
        );
        let mut material = original.clone();
        material.material = "same-size-different-material".into();
        assert!(
            receipt
                .changed(&material, &original_plan)
                .unwrap()
                .unwrap()
                .contains("material")
        );
        let mut models = original.clone();
        models.execution = "another-physical-judge-or-context-limit".into();
        assert!(
            receipt
                .changed(&models, &original_plan)
                .unwrap()
                .unwrap()
                .contains("physical models")
        );
        let mut source = original.clone();
        source.source.summary = true;
        assert!(receipt.changed(&source, &original_plan).unwrap().is_some());
        for (key, value) in [
            ("remainingBudgetCapMicros", serde_json::json!(10380000)),
            ("outputTokens", serde_json::json!(1024)),
            ("planWords", serde_json::json!(600)),
            ("attemptShares", serde_json::json!({"attack":50000})),
            ("stepInputBounds", serde_json::json!({"attack":24000})),
        ] {
            let mut changed = original_plan.clone();
            changed.settings[key] = value;
            assert!(
                receipt.changed(&original, &changed).unwrap().is_some(),
                "{key}: same price alone cannot approve changed caps/quality/context"
            );
        }
        let mut changed = original_plan.clone();
        changed.estimate.reserved_usd = 10.39;
        assert!(receipt.changed(&original, &changed).unwrap().is_some());
        let mut changed = original_plan.clone();
        changed.estimate.model_calls += 1;
        assert!(receipt.changed(&original, &changed).unwrap().is_some());
        let mut balance = original_plan.clone();
        balance.estimate.remaining_usd = 17.0;
        balance.settings["admissionMaxMicros"] = serde_json::json!(19000000);
        assert!(
            receipt.changed(&original, &balance).unwrap().is_none(),
            "an unchanged bound may remain approved when current admission still covers it"
        );
    }
    #[test]
    fn quote_capability_is_exact_one_use_expiring_and_not_durable() {
        let context = Context {
            source: source(),
            material: "material".into(),
            execution: "execution".into(),
        };
        let mut receipts = Receipts::default();
        let quote = EventId::new();
        let receipt = Receipt::new(context.clone(), &plan(), false, 2.0).unwrap();
        let fingerprint = receipt.fingerprint().unwrap();
        receipts.insert(quote, receipt);
        assert!(receipts.take(EventId::new()).is_none());
        assert_eq!(
            receipts.take(quote).unwrap().fingerprint().unwrap(),
            fingerprint
        );
        assert!(receipts.take(quote).is_none());
        let mut expired = plan();
        expired.expires_at = chrono::Utc::now() - chrono::Duration::seconds(1);
        receipts.insert(quote, Receipt::new(context, &expired, false, 2.0).unwrap());
        assert!(receipts.take(quote).is_none());
        assert!(
            Receipts::default().take(quote).is_none(),
            "a reopened router needs a visible checked review, never a replayed approval"
        );
    }
    #[test]
    fn material_and_physical_context_digest_reads_real_catalog_and_current_prompt_pack() {
        let store = Store::open(":memory:").unwrap();
        store.call(|db| {
            for model in ["fixture/old","fixture/new"] { db.execute("INSERT INTO catalog VALUES (?,128000,8192,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[]',?)",params![model,chrono::Utc::now().to_rfc3339()])?; }
            let source=source();
            let mut resolved=followups::Resolved {patch_validation:None,patch_visible_tokens:None,final_write_visible_tokens:None,input:UserMessageInput {message_id:MessageId::new(),text:Text::new("synthetic source").unwrap(),quote:None,reply_to:None,tournament_entry_tokens:None},parsed:None,grill:Some(GrillSetup {contest_id:ContestId::new(),leader:source.participants[0].clone(),grillers:source.participants[1..].to_vec(),source_message_id:MessageId::new(),initial_plan:"old material".into(),focus:"capacity".into(),total_rounds:1})};
            let mut bindings=BTreeMap::from([("judge".into(),ExecutorBinding {model:Text::new("fixture/old").unwrap(),effort:ReasoningEffort::Low})]);
            let first=context(db,source.clone(),&resolved,&bindings,None)?;
            resolved.grill.as_mut().unwrap().contest_id=ContestId::new();
            assert_eq!(context(db,source.clone(),&resolved,&bindings,None)?.material,first.material,"allocated attempt IDs do not change admitted material");
            resolved.grill.as_mut().unwrap().initial_plan="new material".into();
            assert_ne!(context(db,source.clone(),&resolved,&bindings,None)?.material,first.material);
            bindings.get_mut("judge").unwrap().model=Text::new("fixture/new").unwrap();
            let changed=context(db,source.clone(),&resolved,&bindings,None)?;
            assert_ne!(changed.execution,first.execution,"physical model changes must change the authority fingerprint");
            db.execute("UPDATE catalog SET max_output=4096 WHERE slug='fixture/new'",[])?;
            assert_ne!(context(db,source,&resolved,&bindings,None)?.execution,changed.execution,"context/output changes must invalidate prior approval even when prices stay identical");
            Ok(())
        }).unwrap();
    }
}

#[cfg(test)]
mod patch_quote_regressions {
    use super::*;
    #[test]
    fn paid_patch_quote_is_read_only_and_reprices_the_actual_repaired_author_binding() {
        patch_quote_fixture(None);
    }
    #[test]
    fn patch_quote_renders_repeated_persona_for_primary_and_every_alternate() {
        patch_quote_fixture(Some("repeated_override"));
    }
    #[test]
    fn patch_quote_omits_unrunnable_alternate_without_blocking_healthy_primary() {
        patch_quote_fixture(Some("unrunnable_alternate"));
    }
    #[test]
    fn patch_quote_refuses_unrunnable_primary_with_parameter_reason() {
        patch_quote_fixture(Some("unrunnable_primary"));
    }
    #[test]
    fn patch_allowance_follows_the_plan_and_the_quote_covers_it() {
        patch_quote_fixture(Some("long_plan"));
    }
    fn patch_quote_fixture(only: Option<&str>) {
        let plan_body: String = if only == Some("long_plan") {
            "Retain the canonical bounded queue plan. ".repeat(900)
        } else {
            "Retain the canonical bounded queue plan.".into()
        };
        let seed_body = plan_body.clone();
        let store = squad_store::Store::open(":memory:").unwrap();
        let question = EventId::new();
        let plan = EventId::new();
        let seed = EventId::new();
        store.commit(seed,"fixture".into(),"patch quote sources".into(),move |tx,group| {
        let mut question_event=envelope(seed,Actor::Me,vec![Recipient::Member("alice".parse().unwrap())],EnvelopePayload::UserMessage(UserMessage {
            input:UserMessageInput {message_id:question.to_string().parse().unwrap(),text:Text::new("Build an offline queue").unwrap(),quote:None,reply_to:None,tournament_entry_tokens:None},
            body:"Build an offline queue".into(),resolved_quotes:vec![],debate_id:None,case_id:None,contest_id:Some(ContestId::new()),
        }));
        question_event.base.id=question;
        question_event.validate().expect("fixture question must preserve input/event identity and real member delivery");
        group.push(tx,question_event)?;
        let mut plan_event=envelope(seed,Actor::System,vec![Recipient::Me],EnvelopePayload::ContestReport(ContestReport {
            contest_id:ContestId::new(),step_id:StepId::new(),artifact_event_ids:vec![],skipped_work_ids:vec![],
            data:serde_json::json!({"body":seed_body,"findings":[{"title":"Bound queue admission","evidence":"Admission can exceed capacity","severity":"high"}]}),
        }));
        plan_event.base.id=plan;
        plan_event.validate().expect("fixture plan/finding report must be a real durable human-facing report");
        group.push(tx,plan_event)?;
        for (model,rate) in [("fixture/cheap",0.000001),("fixture/repaired",0.00002),("fixture/alternate",0.0000015),("fixture/repaired-alternate",0.00003),("fixture/carol",0.000001),("fixture/dave",0.000001),("fixture/eve",0.000001),("fixture/repaired-carol",0.00002),("fixture/repaired-dave",0.00002),("fixture/repaired-eve",0.00002)] {
            let prices=serde_json::json!({"prompt":rate.to_string(),"completion":(rate*2.).to_string()});
            tx.execute("INSERT INTO catalog VALUES (?,1000000,65536,?,'[]',?)",rusqlite::params![model,prices.to_string(),chrono::Utc::now().to_rfc3339()])?;
        }
        tx.execute("INSERT INTO models VALUES ('alice','member',0,'fixture/cheap','fixture/cheap',1000000,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}',?)",[chrono::Utc::now().to_rfc3339()])?;
        tx.execute("INSERT INTO models VALUES ('bob','member',1,'fixture/alternate','fixture/alternate',1000000,'{\"prompt\":\"0.0000015\",\"completion\":\"0.000003\"}',?)",[chrono::Utc::now().to_rfc3339()])?;
        for (nick,order) in [("carol",2),("dave",3),("eve",4)] {
            let slug=format!("fixture/{nick}");
            tx.execute("INSERT INTO models VALUES (?,'member',?,?,?,1000000,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}',?)",rusqlite::params![nick,order,slug,slug,chrono::Utc::now().to_rfc3339()])?;
        }
        Ok(group.accepted(seed))
    }).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let options = squad_protocol::config::LoadOptions {
            env_file: None,
            data_dir: Some(dir.path().into()),
            working_dir: dir.path().into(),
            config_dir: Some(dir.path().join("config")),
            default_data_dir: dir.path().into(),
        };
        let mut config = SquadConfig::load_with_env(
            &options,
            &BTreeMap::from([
                ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
                ("SQUAD_MODEL_ALICE".into(), "fixture/cheap".into()),
                ("SQUAD_JUDGE_MODEL".into(), "fixture/cheap".into()),
                ("SQUAD_MODEL_BOB".into(), "fixture/alternate".into()),
                ("SQUAD_MODEL_CAROL".into(), "fixture/carol".into()),
                ("SQUAD_MODEL_DAVE".into(), "fixture/dave".into()),
                ("SQUAD_MODEL_EVE".into(), "fixture/eve".into()),
            ]),
        )
        .unwrap();
        let mut roster = vec![
            "alice".parse::<MemberNick>().unwrap(),
            "bob".parse::<MemberNick>().unwrap(),
            "carol".parse::<MemberNick>().unwrap(),
            "dave".parse::<MemberNick>().unwrap(),
            "eve".parse::<MemberNick>().unwrap(),
        ];
        let source = SavedFollowup {
            mode: FollowupMode::Patch,
            question,
            plan: Some(plan),
            final_entries: vec![],
            findings: vec![plan],
            participants: vec![roster[0].clone()],
            leader: Some(roster[0].clone()),
            summary: false,
            prd_staged: false,
            prd_free_roster: false,
        };
        let snapshot = |store: &squad_store::Store| {
            store
                .call(|db| {
                    Ok((
                        db.query_row("SELECT COUNT(*) FROM events", [], |row| {
                            row.get::<_, i64>(0)
                        })?,
                        db.query_row("SELECT COUNT(*) FROM work", [], |row| row.get::<_, i64>(0))?,
                        db.query_row(
                            "SELECT COALESCE(SUM(spent_micros+reserved_micros),0) FROM spend_daily",
                            [],
                            |row| row.get::<_, i64>(0),
                        )?,
                    ))
                })
                .unwrap()
        };
        let before = snapshot(&store);
        let mut estimates = vec![];
        for (phase, repaired) in [
            ("uniform", false),
            ("nonuniform", false),
            ("repaired", true),
            ("repeated_override", false),
            ("unrunnable_alternate", false),
            ("unrunnable_primary", false),
        ] {
            if let Some(wanted) =
                only.map(|only| if only == "long_plan" { "uniform" } else { only })
            {
                if phase != wanted {
                    continue;
                }
            } else if !matches!(phase, "uniform" | "nonuniform" | "repaired") {
                continue;
            }
            let slug = if repaired {
                "fixture/repaired"
            } else {
                "fixture/cheap"
            };
            store.call(move |db| {db.execute("UPDATE models SET requested_slug=?,resolved_slug=?,pricing_json=(SELECT pricing_json FROM catalog WHERE slug=?) WHERE nick='alice'",rusqlite::params![slug,slug,slug])?;Ok(())}).unwrap();
            let bindings = BTreeMap::from([(
                "alice".into(),
                ExecutorBinding {
                    model: Text::new(slug).unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )]);
            let alternate = if repaired {
                "fixture/repaired-alternate"
            } else {
                "fixture/alternate"
            };
            let alternate_rate = if repaired {
                0.00003
            } else if phase == "uniform" {
                0.000001
            } else {
                0.0000015
            };
            store.call(move |db| {
            db.execute("UPDATE catalog SET pricing_json=? WHERE slug=?",rusqlite::params![serde_json::json!({"prompt":alternate_rate.to_string(),"completion":(alternate_rate*2.).to_string()}).to_string(),alternate])?;
            db.execute("UPDATE models SET requested_slug=?,resolved_slug=?,pricing_json=(SELECT pricing_json FROM catalog WHERE slug=?) WHERE nick='bob'",rusqlite::params![alternate,alternate,alternate])?;Ok(())
        }).unwrap();
            let mut bindings = bindings;
            bindings.insert(
                "bob".into(),
                ExecutorBinding {
                    model: Text::new(alternate).unwrap(),
                    effort: ReasoningEffort::Low,
                },
            );
            for nick in ["carol", "dave", "eve"] {
                let slug = format!("fixture/{}{nick}", if repaired { "repaired-" } else { "" });
                let saved_slug = slug.clone();
                store.call(move |db| {db.execute("UPDATE models SET requested_slug=?,resolved_slug=?,pricing_json=(SELECT pricing_json FROM catalog WHERE slug=?) WHERE nick=?",rusqlite::params![saved_slug,saved_slug,saved_slug,nick])?;Ok(())}).unwrap();
                bindings.insert(
                    nick.into(),
                    ExecutorBinding {
                        model: Text::new(slug).unwrap(),
                        effort: ReasoningEffort::Low,
                    },
                );
            }
            if phase == "repeated_override" {
                let directory = dir.path().join("override-prompts");
                std::fs::create_dir(&directory).unwrap();
                let original = crate::prompts::PromptPack::embedded()
                    .unwrap()
                    .template("room.system")
                    .unwrap()
                    .to_owned();
                std::fs::write(directory.join("room.system.md"),format!("{original}\nRepeat persona: {{{{persona_json}}}}\nRepeat again: {{{{persona_json}}}}\n")).unwrap();
                config.prompts.directory = Some(directory);
                for member in &mut config.agents {
                    member.persona = "A careful long configured persona. ".repeat(2048);
                }
            }
            if matches!(phase, "unrunnable_alternate" | "unrunnable_primary") {
                roster.truncate(2);
                bindings.retain(|nick, _| nick == "alice" || nick == "bob");
                config
                    .agents
                    .retain(|member| matches!(member.nick.as_str(), "alice" | "bob"));
                store.call(|db| {db.execute("DELETE FROM models WHERE role='member' AND nick NOT IN ('alice','bob')",[])?;Ok(())}).unwrap();
                let bad = if phase == "unrunnable_primary" {
                    slug
                } else {
                    alternate
                };
                store.call(move |db| {db.execute("UPDATE catalog SET max_output=?,supported_params_json='[\"reasoning\"]' WHERE slug=?",rusqlite::params![constants::REASONING_LOW_TOKENS,bad])?;Ok(())}).unwrap();
            }
            let actual_rendered_floor = if phase == "repeated_override" {
                let pack = crate::prompts::PromptPack::from_override_dir(
                    config.prompts.directory.as_deref(),
                )
                .unwrap();
                let mut sum = 0.;
                for nick in &roster {
                    let member = config
                        .agents
                        .iter()
                        .find(|member| member.nick == *nick)
                        .unwrap();
                    let binding = &bindings[nick.as_str()];
                    let rendered = crate::runtime::test_render_member_system(
                        &pack,
                        &config,
                        member,
                        binding.model.as_str(),
                    )
                    .unwrap();
                    assert_eq!(
                        rendered
                            .matches(serde_json::to_string(&member.persona).unwrap().as_str())
                            .count(),
                        3,
                        "the valid override really repeats the full configured value three times"
                    );
                    let slug = binding.model.to_string();
                    let raw = store
                        .call(move |db| {
                            Ok(db.query_row(
                                "SELECT pricing_json FROM catalog WHERE slug=?",
                                [slug],
                                |row| row.get::<_, String>(0),
                            )?)
                        })
                        .unwrap();
                    let prices = squad_store::accounting::CatalogPrices::for_model(
                        binding.model.as_str(),
                        &serde_json::from_str(&raw).unwrap(),
                        &[],
                    )
                    .unwrap();
                    sum += prices.cost(
                        rendered.len() as u64,
                        u64::from(constants::REPLY_VISIBLE_TOKENS),
                    ) * f64::from(constants::attempt_limit(&WorkKind::Reply));
                }
                Some(sum)
            } else {
                None
            };
            let mut router =
                Router::new(store.clone(), roster.clone(), bindings, 100_000_000).unwrap();
            router.engine_config = Some(config.clone());
            let quoted = router
                .process(
                    Request::FollowupQuote {
                        request_id: EventId::new(),
                        source: source.clone(),
                    },
                    None,
                )
                .expect("paid Patch must have a numeric authoritative quote before dispatch");
            if phase == "unrunnable_primary" {
                assert!(
                    matches!(&quoted.result,RequestResult::Rejected {error,..} if error.code==ErrorCode::MODEL_PARAMETER_UNSUPPORTED),
                    "primary must retain its actual parameter refusal: {:?}",
                    quoted.result
                );
                assert_eq!(snapshot(&store), before);
                continue;
            }
            assert!(
                quoted.events.is_empty(),
                "a quote cannot create events or queued provider work"
            );
            let RequestResult::Internal(InternalResult::FollowupQuote { estimate, .. }) =
                quoted.result
            else {
                panic!("Patch quote missing: {:?}", quoted.result);
            };
            assert!(estimate.estimated_usd > 0. && estimate.reserved_usd >= estimate.estimated_usd);

            let alternate_output_floor =
                f64::from(constants::REPLY_VISIBLE_TOKENS) * alternate_rate * 2.;
            assert!(
                phase == "unrunnable_alternate" || estimate.reserved_usd >= alternate_output_floor,
                "the all-attempt maximum must cover an eligible differently priced alternate's output allowance; primary likely cost alone is insufficient"
            );
            assert!(
                estimate.model_calls
                    >= (if phase == "unrunnable_alternate" {
                        1
                    } else {
                        5
                    }) * u32::from(constants::attempt_limit(&WorkKind::Reply)),
                "the quote must expose the complete bounded five-author automatic attempt allowance"
            );
            if phase == "uniform" {
                let all_authors_output_floor = 5.
                    * f64::from(constants::attempt_limit(&WorkKind::Reply))
                    * f64::from(constants::REPLY_VISIBLE_TOKENS)
                    * 0.000002;
                assert!(
                    estimate.reserved_usd >= all_authors_output_floor,
                    "a stage maximum must cover all five possible authors, not just one author's per-work retry allowance"
                );
            }
            if phase == "unrunnable_alternate" {
                assert_eq!(
                    estimate.model_calls,
                    u32::from(constants::attempt_limit(&WorkKind::Reply)),
                    "an unrunnable sole spare contributes zero covered alternate authors"
                );
            }
            if let Some(actual) = actual_rendered_floor {
                assert!(
                    estimate.reserved_usd >= actual,
                    "maximum must cover the actual rendered repeated-persona input for primary and ALL alternates: {} < {actual}",
                    estimate.reserved_usd
                );
            }
            estimates.push(estimate);
            assert_eq!(
                snapshot(&store),
                before,
                "quoting may not queue provider work, persist speculative events, spend or reserve money"
            );
        }
        if matches!(only, Some("unrunnable_alternate" | "long_plan")) {
            let bindings = roster
                .iter()
                .map(|nick| {
                    let model = if nick.as_str() == "alice" {
                        "fixture/cheap".to_owned()
                    } else if nick.as_str() == "bob" {
                        "fixture/alternate".to_owned()
                    } else {
                        format!("fixture/{nick}")
                    };
                    (
                        nick.to_string(),
                        ExecutorBinding {
                            model: Text::new(model).unwrap(),
                            effort: ReasoningEffort::Low,
                        },
                    )
                })
                .collect();
            let mut router =
                Router::new(store.clone(), roster.clone(), bindings, 100_000_000).unwrap();
            router.engine_config = Some(config.clone());
            let started = router
                .process(
                    Request::FollowupStart {
                        request_id: EventId::new(),
                        source: source.clone(),
                    },
                    None,
                )
                .unwrap();
            assert!(
                matches!(started.result, RequestResult::Accepted { .. }),
                "healthy primary must still admit with one unrunnable spare: {:?}",
                started.result
            );
            let long_plan = only == Some("long_plan");
            let plan_len = plan_body.len() as u64;
            let reserved = estimates.first().map_or(0., |e| e.reserved_usd);
            store
                .call(move |db| {
                    let model: String = db.query_row(
                        "SELECT json_extract(scheduling_meta,'$.binding.model') FROM work",
                        [],
                        |row| row.get(0),
                    )?;
                    assert_eq!(model, "fixture/cheap");
                    if long_plan {
                        // The work is created with the allowance the quote priced: it holds the
                        // whole plan plus the fixes, is never below an ordinary reply, and the
                        // approved maximum covers every possible author's attempts at it.
                        let visible: u32 =
                            db.query_row("SELECT max_output_tokens FROM work", [], |row| {
                                row.get(0)
                            })?;
                        assert!(
                            u64::from(visible) >= plan_len / 3,
                            "the Patch allowance must hold the plan"
                        );
                        assert!(
                            visible > constants::REPLY_VISIBLE_TOKENS
                                && visible <= constants::PATCH_MAX_VISIBLE_TOKENS
                        );
                        assert!(visible.is_multiple_of(256));
                        let floor = 5.
                            * f64::from(constants::attempt_limit(&WorkKind::Reply))
                            * f64::from(visible)
                            * 0.000002;
                        assert!(
                            reserved >= floor,
                            "the quote must cover the larger allowance: {reserved} < {floor}"
                        );
                    }
                    Ok(())
                })
                .unwrap();
        }
        if only.is_some() {
            return;
        }
        assert!(
            estimates[2].estimated_usd > estimates[1].estimated_usd * 8.,
            "likely cost must follow the actually repaired expensive author"
        );
        assert!(
            estimates[2].reserved_usd > estimates[1].reserved_usd * 8.,
            "maximum must follow the actually repaired expensive author"
        );
    }
}
