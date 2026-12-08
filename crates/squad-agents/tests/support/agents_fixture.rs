// Shared provider-execution fixture for integration and tracing audit binaries.
struct Fixture {
    patch: Mutex<Option<PatchValidation>>,
    frozen_instruction: Mutex<Option<String>>,
    grant: Mutex<ExecutionGrant>,
    history: Mutex<Vec<HistoryEntry>>,
    requests: Mutex<Vec<ExecutorRequest>>,
    status: Mutex<WorkStatus>,
    reject_result: bool,
    reject_checkpoint: Option<u64>,
    reject_progress: bool,
    reject_account_after_start: bool,
    explicit_account_rejection: bool,
    /// Refuse StartAttempt for this attempt number with a budget refusal.
    reject_start_budget_at: Option<u32>,
}
impl Fixture {
    fn new(nick: &str, text: &str) -> Arc<Self> {
        let work: Work = serde_json::from_value(serde_json::json!({
            "workId": WorkId::new(), "messageId": MessageId::new(), "inReplyToMessageId": MessageId::new(),
            "kind":"reply", "target":nick,"contextId":nick,"triggerEventId":EventId::new(),"historyThrough":"1","attempt":1
        })).unwrap();
        Arc::new(Self {
            patch: Mutex::new(None),
            frozen_instruction: Mutex::new(None),
            grant: Mutex::new(ExecutionGrant {
                price_ceiling: None,
                binding: ExecutorBinding {
                    model: Text::new(fake::MODEL).unwrap(),
                    effort: ReasoningEffort::Low,
                },
                owner: ExecutorKey::Member(MemberNick::new(nick).unwrap()),
                work,
                fence: 1,
                epoch: 1,
                lease_until: chrono::Utc::now() + chrono::Duration::seconds(60),
                deadline: None,
            }),
            history: Mutex::new(vec![history(1, Actor::Me, text)]),
            requests: Mutex::new(vec![]),
            status: Mutex::new(WorkStatus::Queued),
            reject_result: false,
            reject_checkpoint: None,
            reject_progress: false,
            reject_account_after_start: false,
            explicit_account_rejection: false,
            reject_start_budget_at: None,
        })
    }
    fn context(self: &Arc<Self>) -> (AgentContext, tokio::sync::mpsc::Sender<Wakeup>) {
        let (tx, mailbox) = tokio::sync::mpsc::channel(1);
        (
            AgentContext {
                executor: self.grant.lock().unwrap().owner.clone(),
                mailbox,
                history: self.clone(),
                work: self.clone(),
                submit: self.clone(),
                render: self.clone(),
                cancel: CancellationToken::new(),
            },
            tx,
        )
    }
}
fn history(position: u64, author: Actor, content: &str) -> HistoryEntry {
    serde_json::from_value(serde_json::json!({"position":position.to_string(),"role":"user","name":"FORGED", "content":content,
        "meta":{"originEventId": EventId::new(),"originSeq":position.to_string(),"author":author,"projectionKey":"fixture"}})).unwrap()
}
impl HistoryReader for Fixture {
    fn for_work(&self, id: WorkId) -> ReaderFuture<'_, Vec<HistoryEntry>> {
        Box::pin(async move {
            if id != self.grant.lock().unwrap().work.work_id {
                return Err(ReaderError::Forbidden);
            }
            Ok(self.history.lock().unwrap().clone())
        })
    }
}
impl WorkReader for Fixture {
    fn patch_validation(&self, _: WorkId) -> ReaderFuture<'_, Option<PatchValidation>> {
        Box::pin(async { Ok(self.patch.lock().unwrap().clone()) })
    }

    fn prompt_values_for_work(&self, _: WorkId) -> ReaderFuture<'_, BTreeMap<String, String>> {
        Box::pin(async {
            if let Some(round) = self.grant.lock().unwrap().work.round {
                return Ok(BTreeMap::from([
                    ("tournament_frozen_system".into(), "FROZEN SYSTEM".into()),
                    (
                        "tournament_frozen_instruction".into(),
                        if let Some(instruction) = self.frozen_instruction.lock().unwrap().clone() {
                            instruction
                        } else if round == 3 {
                            "Round 3.\n\nOriginal question:\nExplain the rule: Keep ordinary replies within 500 words.".into()
                        } else if round == 4 {
                            // A contest admitted before questions were embedded in frozen instructions.
                            "Round 4.".into()
                        } else {
                            format!("Round {round}. Original question: What makes a useful CLI?")
                        },
                    ),
                ]));
            }
            Ok(BTreeMap::from([
                ("opponent".into(), "bob".into()),
                ("rounds".into(), "3".into()),
            ]))
        })
    }

    fn unfinished(&self) -> ReaderFuture<'_, Vec<WorkRecord>> {
        Box::pin(async {
            let grant = self.grant.lock().unwrap();
            let status = self.status.lock().unwrap().clone();
            Ok(
                if matches!(status, WorkStatus::Completed | WorkStatus::Cancelled) {
                    vec![]
                } else {
                    vec![WorkRecord {
                        work_id: grant.work.work_id,
                        message_id: grant.work.message_id,
                        in_reply_to_message_id: grant.work.in_reply_to_message_id,
                        kind: grant.work.kind.clone(),
                        target: grant.work.target.clone(),
                        context_id: grant.work.context_id.clone(),
                        status,
                        attempt: grant.work.attempt,
                        runnable: true,
                        executable: Some(grant.work.clone()),
                        lease_until: None,
                        deadline: None,
                        error: None,
                    }]
                },
            )
        })
    }
    fn get(&self, _: WorkId) -> ReaderFuture<'_, Option<WorkRecord>> {
        Box::pin(async { Ok(self.unfinished().await?.into_iter().next()) })
    }
    fn repair_for_attempt(&self, _: WorkId, _: u32) -> ReaderFuture<'_, Option<JudgeRepairData>> {
        Box::pin(async { Ok(None) })
    }
}
impl PromptRenderer for Fixture {
    fn render(
        &self,
        _: &PromptRef,
        values: &BTreeMap<String, String>,
    ) -> Result<String, ReaderError> {
        Ok(serde_json::to_string(values).unwrap())
    }
}
impl ExecutorSubmit for Fixture {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            self.requests.lock().unwrap().push(request.clone());
            let mut grant = self.grant.lock().unwrap();
            match request {
                ExecutorRequest::Claim { .. } => {
                    RequestResult::Internal(InternalResult::Claimed(grant.clone()))
                }
                ExecutorRequest::StartAttempt { attempt, .. }
                    if self.reject_start_budget_at == Some(attempt) =>
                {
                    RequestResult::Rejected {
                        request_id: EventId::new(),
                        error: serde_json::from_value(serde_json::json!({"code":"COST_EXCEEDED_APPROVAL","text":"This fallback would exceed the step's previewed maximum.","retryable":false})).unwrap(),
                    }
                }
                ExecutorRequest::StartAttempt { attempt, fence, .. } if fence == grant.fence => {
                    grant.work.attempt = attempt;
                    *self.status.lock().unwrap() = WorkStatus::Running;
                    RequestResult::Internal(InternalResult::Started(grant.clone()))
                }
                ExecutorRequest::RenewLease { .. } => {
                    RequestResult::Internal(InternalResult::LeaseRenewed {
                        work_id: grant.work.work_id,
                        fence: grant.fence,
                        lease_until: grant.lease_until,
                    })
                }
                ExecutorRequest::ProviderStatus { text, .. }
                    if self.reject_progress && (text.as_str().contains("silent for") || text.as_str().contains("no response for")) =>
                {
                    RequestResult::Internal(InternalResult::NoWork)
                }
                ExecutorRequest::Delta { delta, .. }
                    if self.reject_checkpoint == Some(delta.chunk_index) =>
                {
                    RequestResult::Internal(InternalResult::NoWork)
                }
                ExecutorRequest::Result { attempt, fence, .. }
                    if attempt != grant.work.attempt
                        || fence != grant.fence
                        || self.reject_result
                        || *self.status.lock().unwrap() == WorkStatus::Cancelled =>
                {
                    RequestResult::Internal(InternalResult::NoWork)
                }
                ExecutorRequest::Result { .. } => {
                    *self.status.lock().unwrap() = WorkStatus::Completed;
                    accepted()
                }
                ExecutorRequest::Account { record, .. }
                    if self.reject_account_after_start && record.provider_request_id.is_some() =>
                {
                    if self.explicit_account_rejection {
                        RequestResult::Rejected { request_id: EventId::new(), error: serde_json::from_value(serde_json::json!({"code":"INTERNAL_ERROR", "text":"fixture accounting failed", "retryable":true})).unwrap() }
                    } else {
                        RequestResult::Internal(InternalResult::NoWork)
                    }
                }
                ExecutorRequest::Failed { .. } => {
                    *self.status.lock().unwrap() = WorkStatus::Failed;
                    accepted()
                }
                _ => accepted(),
            }
        })
    }
}
fn accepted() -> RequestResult {
    RequestResult::Accepted {
        request_id: EventId::new(),
        event_ids: vec![],
        cursor: None,
    }
}
fn prompt() -> MemberPrompt {
    MemberPrompt {
        system: PromptRef {
            template_id: Text::new("room.system.md").unwrap(),
            pack_version: Text::new("fixture").unwrap(),
            template_hash: Text::new("fixture").unwrap(),
        },
        roster: vec![
            MemberNick::new("alice").unwrap(),
            MemberNick::new("bob").unwrap(),
        ],
        user_name: "Jeremy".into(),
        persona: "precise".into(),
    }
}
fn executor(server: &fake::FakeOpenRouter) -> Arc<MemberExecutor> {
    Arc::new(MemberExecutor {
        client: OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap(),
        request: ChatRequest {
            model: fake::MODEL.into(),
            messages: vec![],
            visible_ceiling: 100,
            published_output_limit: 8192,
            supports_reasoning: true,
            supports_structured_output: true,
            reasoning_effort: ReasoningEffort::Low,
            reasoning_explicit: false,
            response_format: None,
            policy: ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary),
        },
        prompt: prompt(),
        context_length: 32768,
    })
}
async fn wait_completed(fixture: &Fixture) {
    squad_test_support::timeout(
        Duration::from_secs(3),
        "agents_integration.rs::wait_completed",
        async {
            loop {
                if *fixture.status.lock().unwrap() == WorkStatus::Completed {
                    break;
                }
                tokio::task::yield_now().await;
            }
        },
    )
    .await
    .unwrap();
}
