use squad_protocol::*;
use squad_tui::{
    app::App, followup_sources::ChainReferences, now_what::ResultPlan, plan_chain::PlanChain,
};
pub fn attach(app: &mut App, result: &mut ResultPlan) {
    let question = committed(EnvelopePayload::UserMessage(UserMessage {
        input: UserMessageInput {
            message_id: MessageId::new(),
            text: Text::new(&result.question).unwrap(),
            quote: None,
            reply_to: None,
            tournament_entry_tokens: None,
        },
        body: result.question.clone(),
        resolved_quotes: vec![],
        debate_id: None,
        case_id: None,
        contest_id: Some(result.id),
    }));
    let plan = committed(EnvelopePayload::ContestReport(ContestReport {
        contest_id: result.id,
        step_id: StepId::new(),
        artifact_event_ids: vec![],
        skipped_work_ids: vec![],
        data: serde_json::json!({"body":result.plan.clone().unwrap_or_default()}),
    }));
    let findings = result.findings.as_ref().map(|finding| {
        committed(EnvelopePayload::ContestReport(ContestReport {
            contest_id: result.id,
            step_id: StepId::new(),
            artifact_event_ids: vec![],
            skipped_work_ids: vec![],
            data: serde_json::json!({"findings":[{"finding":finding}]}),
        }))
    });
    let refs = ChainReferences {
        question: question.base.id,
        plan: Some(plan.base.id),
        final_entries: vec![plan.base.id],
        findings: findings.iter().map(|e| e.base.id).collect(),
    };
    result
        .chain
        .get_or_insert_with(|| PlanChain {
            references: None,
            id: EventId::new(),
            question: result.question.clone(),
            files: vec![],
            plan: result.plan.clone().unwrap_or_default(),
            plan_label: "plan".into(),
            findings: vec![],
        })
        .references = Some(refs);
    app.session.snapshot.events.extend([question, plan]);
    app.session.snapshot.events.extend(findings);
}
pub fn committed(content: EnvelopePayload) -> CommittedEnvelope {
    let now = std::time::SystemTime::now().into();
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::System,
            recipients: vec![Recipient::Me],
            created_at: now,
        },
        content,
        commit: CommitFields {
            seq: Cursor::new(1).unwrap(),
            accepted_at: now,
            commit_index: 0,
            commit_size: 1,
        },
    }
}
