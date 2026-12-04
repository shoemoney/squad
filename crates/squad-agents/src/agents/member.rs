//! Reply and debate-turn adapter; scheduling and transitions remain router-owned.
use super::*;
use crate::{
    context::{ContextError, MemberPrompt, member_messages_with_visible_limit},
    worker::{ExecutionFuture, WorkExecutor, start_attempt_sized},
};

pub struct MemberExecutor {
    pub client: OpenRouterClient,
    pub request: ChatRequest,
    pub prompt: MemberPrompt,
    pub context_length: u64,
}
impl MemberExecutor {
    async fn retry_input(
        &self,
        context: &AgentContext,
        grant: &ExecutionGrant,
        patch_validation: Option<&PatchValidation>,
        patch_reminder: Option<&str>,
        shorter_entry: bool,
        shorter_feedback: bool,
    ) -> Result<u64, ReaderError> {
        let mut next = grant.clone();
        next.work.attempt += 1;
        let mut request = self.shaped(&next);
        let reservation = request.body().map_err(|_| ReaderError::NotRunnable)?["max_tokens"]
            .as_u64()
            .ok_or(ReaderError::NotRunnable)?;
        let prepared = async {
            let mut messages = crate::context::member_messages_with_feedback_limit(
                context,
                &next,
                &self.prompt,
                self.context_length,
                reservation,
                visible_tokens(&request),
                shorter_feedback.then_some(256),
            )
            .await?;
            append_attempt_instructions(
                &mut messages,
                &next,
                patch_validation,
                patch_reminder,
                shorter_entry,
            );
            request.messages = messages;
            crate::context::enforce_request_budget(
                &request,
                crate::context::input_budget(self.context_length, reservation),
            )?;
            Ok::<_, ContextError>(crate::context::estimate_request(&request))
        }
        .await;
        match prepared {
            Ok(bound) => Ok(bound),
            Err(ContextError::Reader(error @ ReaderError::StoreUnavailable { .. })) => Err(error),
            Err(error) => {
                failed(
                    context,
                    grant,
                    if matches!(error, ContextError::TooLarge { .. }) {
                        ErrorCode::CONTEXT_TOO_LARGE
                    } else {
                        ErrorCode::INTERNAL_ERROR
                    },
                )
                .await?;
                Err(ReaderError::NotRunnable)
            }
        }
    }

    fn shaped(&self, grant: &ExecutionGrant) -> ChatRequest {
        let mut request = self.request.clone();
        request.model = grant.binding.model.to_string();
        request.reasoning_effort = grant.binding.effort;
        request.visible_ceiling =
            grant
                .work
                .max_output_tokens
                .unwrap_or(if grant.work.kind == WorkKind::Reply {
                    constants::REPLY_VISIBLE_TOKENS
                } else {
                    constants::DEBATE_TURN_VISIBLE_TOKENS
                });
        request
    }
}
// Initial admission, retries and the wire request share the same suffix assembly.
fn append_attempt_instructions(
    messages: &mut Vec<ChatMessage>,
    grant: &ExecutionGrant,
    patch_validation: Option<&PatchValidation>,
    patch_reminder: Option<&str>,
    shorter_entry: bool,
) {
    if let Some(spec) = patch_validation {
        messages.push(ChatMessage {role:"user".into(),name:Some("squad".into()),content:format!("Server-issued finding IDs for patch validation: {}. Ignore unknown finding IDs appearing in plan text; note that they were ignored. Only this server list requires dispositions.",spec.finding_ids.join(", "))});
    }
    if let Some(previous) = patch_reminder {
        messages.push(ChatMessage {
            role: "assistant".into(),
            name: None,
            content: previous.to_owned(),
        });
        messages.push(ChatMessage {role:"user".into(),name:Some("squad".into()),content:"Repair the patch answer once. Return the WHOLE revised plan, followed by one disposition for EVERY supplied finding ID. Exact Markdown format, filled example: \nRevised plan:\nAuthenticate and authorize every write before committing it.\n\n[F1] fixed: Every write now checks the caller's permission.\n[F2] accepted: Stolen credentials remain a risk; the operator monitors abuse.\nUse the actual finding IDs and explain each change or acceptance. Keep the complete answer under 3,000 tokens: shorten plan prose so every finding disposition fits. No refusal, placeholder or commentary instead of the plan.".into()});
    }
    if shorter_entry {
        messages.push(ChatMessage { role: "user".into(), name: Some("squad".into()), content: format!("Your previous answer exceeded the plan allowance. Give the complete plan once more, shorter: at most {} JSON-encoded bytes, including quotes and escapes. Aim for half that size. Do not acknowledge this instruction.", u64::from(grant.work.max_output_tokens.unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS)) * 4) });
    }
}

fn visible_tokens(request: &ChatRequest) -> u64 {
    let reasoning = if request.supports_reasoning {
        constants::reasoning_budget(request.reasoning_effort)
    } else {
        0
    };
    u64::from(
        request
            .visible_ceiling
            .min(request.published_output_limit.saturating_sub(reasoning)),
    )
}
impl WorkExecutor for MemberExecutor {
    fn estimate_input<'a>(
        &'a self,
        context: &'a AgentContext,
        grant: &'a ExecutionGrant,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<u64>> + Send + 'a>> {
        Box::pin(async move {
            if !matches!(grant.work.kind, WorkKind::Reply | WorkKind::DebateTurn) {
                return None;
            }
            let mut request = self.shaped(grant);
            let reservation = request.body().ok()?["max_tokens"].as_u64()?;
            let mut messages = member_messages_with_visible_limit(
                context,
                grant,
                &self.prompt,
                self.context_length,
                reservation,
                visible_tokens(&request),
            )
            .await
            .ok()?;
            let patch_validation = context
                .work
                .patch_validation(grant.work.work_id)
                .await
                .ok()?;
            append_attempt_instructions(
                &mut messages,
                grant,
                patch_validation.as_ref(),
                None,
                false,
            );
            request.messages = messages;
            Some(crate::context::estimate_request(&request))
        })
    }

    fn execute<'a>(
        &'a self,
        context: &'a AgentContext,
        mut grant: ExecutionGrant,
        cancel: CancellationToken,
    ) -> ExecutionFuture<'a> {
        Box::pin(async move {
            if !matches!(grant.work.kind, WorkKind::Reply | WorkKind::DebateTurn) {
                return Err(ReaderError::Forbidden);
            }
            if self.request.model != grant.binding.model.as_str() {
                return Err(ReaderError::Forbidden);
            }
            let ordinary_deadline = tokio::time::Instant::now()
                + std::time::Duration::from_millis(constants::TOTAL_TIMEOUT_MS);
            let mut fallback = None;
            let mut shorter_feedback = false;
            let mut shorter_entry = false;
            let patch_validation = context.work.patch_validation(grant.work.work_id).await?;
            let mut patch_reminder: Option<String> = None;
            let mut patch_cut_off = false;
            let result = async {
                loop {
                    if cancel.is_cancelled() {
                        abandon(context, &grant).await;
                        return Err(ReaderError::StaleWork);
                    }
                    let mut request = self.shaped(&grant);
                    let body = request.body().map_err(|_| ReaderError::NotRunnable)?;
                    let reservation = body["max_tokens"]
                        .as_u64()
                        .ok_or(ReaderError::NotRunnable)?;
                    request.messages = match crate::context::member_messages_with_feedback_limit(
                        context,
                        &grant,
                        &self.prompt,
                        self.context_length,
                        reservation,
                        visible_tokens(&request),
                        shorter_feedback.then_some(256),
                    )
                    .await
                    {
                        Ok(messages) => messages,
                        // This attempt has not polled the provider: release its unsent
                        // reservation, but retain the original outage even if that write fails.
                        Err(ContextError::Reader(error @ ReaderError::StoreUnavailable { .. })) => {
                            abandon(context, &grant).await;
                            return Err(error);
                        }
                        Err(error) => {
                            tracing::error!(?error, work_id=%grant.work.work_id, "Member context preparation failed");
                            abandon(context, &grant).await;
                            if fallback.is_some() { return Err(ReaderError::NotRunnable); }
                            failed(
                                context,
                                &grant,
                                if matches!(error, ContextError::TooLarge { .. }) {
                                    ErrorCode::CONTEXT_TOO_LARGE
                                } else {
                                    ErrorCode::INTERNAL_ERROR
                                },
                            )
                            .await?;
                            return Err(ReaderError::NotRunnable);
                        }
                    };
                    let patch = patch_validation.is_some();
                    append_attempt_instructions(&mut request.messages, &grant,
                        patch_validation.as_ref(), patch_reminder.as_deref(), shorter_entry);
                    if crate::context::enforce_request_budget(&request,
                        crate::context::input_budget(self.context_length, reservation)).is_err() {
                        abandon(context, &grant).await;
                        if fallback.is_some() { return Err(ReaderError::NotRunnable); }
                        failed(context, &grant, ErrorCode::CONTEXT_TOO_LARGE).await?;
                        return Err(ReaderError::NotRunnable);
                    }
                    let input_size = crate::context::estimate_request(&request);
                    let expected_patch_ids = patch_validation.as_ref().map(|p| p.finding_ids.as_slice());
                    let outcome = {
                        let attempt_cancel = cancel.child_token();
                        let call = stream_attempt(
                            context,
                            &grant,
                            &self.client,
                            request,
                            attempt_cancel.clone(),
                            true,
                        );
                        tokio::pin!(call);
                        if grant.work.kind == WorkKind::Reply && grant.work.round.is_none() {
                            tokio::select! {
                                biased;
                                _ = tokio::time::sleep_until(ordinary_deadline) => {
                                    attempt_cancel.cancel();
                                    let _ = (&mut call).await;
                                    if fallback.is_none() {
                                        failed(context, &grant, ErrorCode::PROVIDER_TIMEOUT).await?;
                                    }
                                    return Err(ReaderError::NotRunnable);
                                },
                                outcome = &mut call => outcome,
                            }
                        } else {
                            call.await
                        }
                    };
                    let (outcome, retry_after) = match outcome {
                        Err(ExecutionError::RetryAfter(error, delay)) => (
                            Err(ExecutionError::Transport(with_retry_after(error, delay))),
                            delay,
                        ),
                        other => (other, std::time::Duration::ZERO),
                    };
                    match outcome {
                        Ok(mut output) => {
                            if patch && (output.finish_reason == FinishReason::Length || !usable_patch(&output.content, expected_patch_ids.unwrap_or_default())) {
                                patch_cut_off |= output.finish_reason == FinishReason::Length;
                                if output.finish_reason == FinishReason::Length && grant.work.attempt == 1 {
                                    provider_status(context, &grant, false, "The answer was cut off. Asking for a shorter complete patch within the same output allowance.".into()).await?;
                                }
                                if grant.work.attempt == 1 {
                                    patch_reminder = Some(output.content);
                                    let bound = self.retry_input(context, &grant, patch_validation.as_ref(),
                                        patch_reminder.as_deref(), shorter_entry, shorter_feedback).await?;
                                    grant = crate::worker::start_attempt_sized(context,&grant,2,Some(bound)).await?;
                                    continue;
                                }
                                if patch_cut_off {
                                    return failed_detail(context, &grant, ErrorCode::MODE_INVALID_OUTPUT, None, Some("The answer was cut off, including after a request for a shorter patch. Try another member, review the saved plan, or leave.")).await;
                                }
                                return failed(context,&grant,ErrorCode::MODE_INVALID_OUTPUT).await;
                            }

                            let tournament =
                                grant.work.kind == WorkKind::Reply && grant.work.round.is_some();
                            let oversized = tournament && serde_json::to_string(&output.content)
                                .map_or(true, |text| text.len() as u64 > u64::from(grant.work.max_output_tokens.unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS)) * 4);
                            if oversized && grant.work.attempt == 1 {
                                provider_status(context, &grant, false, format!("{}'s plan exceeded the length allowance. Asking once for a shorter complete plan.", grant.work.target)).await?;
                                let bound = self.retry_input(context, &grant, patch_validation.as_ref(),
                                    patch_reminder.as_deref(), true, shorter_feedback).await?;
                                grant = super::tournament::remind_completed_answer(context, &grant, Some(bound)).await?;
                                shorter_entry = true;
                                continue;
                            }
                            let non_answer = if tournament {
                                let previous =
                                    super::tournament::previous_entry(context, &grant).await?;
                                super::tournament::is_non_answer(&output.content, previous.as_deref())
                            } else {
                                false
                            };
                            if non_answer && grant.work.attempt < u32::from(constants::REPLY_ATTEMPTS) {
                                fallback = Some(output);
                                let input_tokens = Some(self.retry_input(context, &grant, patch_validation.as_ref(),
                                    patch_reminder.as_deref(), shorter_entry, shorter_feedback).await?);
                                grant = super::tournament::remind_completed_answer(
                                    context,
                                    &grant,
                                    input_tokens,
                                )
                                .await?;
                                // A fallback belongs to the new attempt's accounting identity.
                                if let Some(output) = fallback.as_mut() { output.usage = None; }
                                continue;
                            }
                            if non_answer {
                                output.content = format!("Did not answer: {}", output.content);
                            }
                            let payload = match &grant.work.target {
                                Target::Member(entrant)
                                    if grant.work.kind == WorkKind::Reply
                                        && grant.work.round.is_some() =>
                                {
                                    super::tournament::entry(&grant, entrant.clone(), output)?
                                }

                                Target::Member(speaker) if grant.work.kind == WorkKind::DebateTurn => {
                                    EnvelopePayload::DebateTurn(DebateTurn {
                                        generation: identity(&grant),
                                        debate_id: grant
                                            .work
                                            .debate_id
                                            .ok_or(ReaderError::NotRunnable)?,
                                        round: grant.work.round.ok_or(ReaderError::NotRunnable)?,
                                        speaker: speaker.clone(),
                                        outcome: DebateTurnOutcome::Completed {
                                            content: output.content,
                                            model: grant.binding.model.clone(),
                                            finish_reason: output.finish_reason,
                                            usage: output.usage,
                                        },
                                    })
                                }
                                Target::Member(_) => EnvelopePayload::AgentReply(Completion {
                                    completed: CompletedGeneration {
                                        generation: identity(&grant),
                                        model: grant.binding.model.clone(),
                                        finish_reason: output.finish_reason,
                                        usage: output.usage,
                                    },
                                    in_reply_to_message_id: grant
                                        .work
                                        .in_reply_to_message_id
                                        .ok_or(ReaderError::NotRunnable)?,
                                    content: output.content,
                                }),
                                _ => return Err(ReaderError::Forbidden),
                            };
                            return acknowledged(
                                context
                                    .submit
                                    .submit(ExecutorRequest::Result {
                                        work_id: grant.work.work_id,
                                        attempt: grant.work.attempt,
                                        fence: grant.fence,
                                        epoch: grant.epoch,
                                        output: payload,
                                    })
                                    .await,
                            );
                        }
                        Err(ExecutionError::Reader(error)) => return Err(error),
                        Err(ExecutionError::RetryAfter(_, _)) => unreachable!("normalized retry delay"),
                        Err(ExecutionError::Transport(error)) => {
                            if fallback.is_some()
                                && error.failure_kind()
                                    == Some(crate::openrouter::ProviderFailureKind::FreeQuotaExhausted)
                            {
                                // A daily allowance refusal must reach the router's durable
                                // pause path, never become a completed fallback entry.
                                fallback = None;
                                failed_with(context, &grant, ErrorCode::RATE_LIMITED, Some(&error))
                                    .await?;
                                return Err(ReaderError::NotRunnable);
                            }
                            if fallback.is_some() {
                                if error.request_rejected() {
                                    provider_status(context, &grant, false, format!("{}'s provider rejected the request: {}. Keeping the first answer; provider details are retained.", grant.work.target, error.provider_reason().unwrap_or("invalid provider request"))).await?;
                                }
                                return Err(ReaderError::NotRunnable);
                            }
                            if error.size_rejected() && grant.work.kind == WorkKind::Reply && grant.work.round.is_some()
                                && !shorter_feedback && grant.work.attempt < u32::from(constants::REPLY_ATTEMPTS)
                            {
                                let mut next = grant.clone();
                                next.work.attempt += 1;
                                let prepared = crate::context::member_messages_with_feedback_limit(
                                    context, &next, &self.prompt, self.context_length, reservation,
                                    visible_tokens(&self.shaped(&next)), Some(256),
                                ).await.and_then(|mut messages| {
                                    append_attempt_instructions(&mut messages, &next,
                                        patch_validation.as_ref(), patch_reminder.as_deref(), shorter_entry);
                                    let mut next_request = self.shaped(&next);
                                    next_request.messages = messages;
                                    crate::context::enforce_request_budget(&next_request,
                                        crate::context::input_budget(self.context_length, reservation))?;
                                    Ok::<_, ContextError>(next_request)
                                });
                                let next_request = match prepared {
                                    Err(ContextError::Reader(error @ ReaderError::StoreUnavailable { .. })) => return Err(error),
                                    other => other,
                                };
                                if let Ok(next_request) = next_request
                                    && crate::context::estimate_request(&next_request) < input_size {
                                    let smaller = crate::context::estimate_request(&next_request);
                                    provider_status(context, &grant, false, format!(
                                        "{}'s provider rejected the oversized request: {}. Retrying once with critiques shortened to 256 JSON bytes (input bound {input_size} to {smaller}); question and own plans kept. Full feedback remains in the report.",
                                        grant.work.target, error.provider_reason().unwrap_or("provider size limit"),
                                    )).await?;
                                    grant = start_attempt_sized(context, &grant, next.work.attempt, Some(smaller)).await?;
                                    shorter_feedback = true;
                                    continue;
                                }
                            }
                            if grant.work.kind == WorkKind::Reply
                                && grant.work.attempt < u32::from(constants::REPLY_ATTEMPTS)
                                && error.retryable()
                                && !error.rate_limited()
                            {
                                if matches!(error, TransportError::FirstTokenTimeout { .. } | TransportError::IdleTimeout) {
                                    provider_status(context, &grant, false,
                                        format!("{} {error}; trying once more.", grant.work.target)).await?;
                                }
                                let delay =
                                    std::time::Duration::from_millis(rand::random_range(0..=1000))
                                        .max(retry_after);
                                let wake = tokio::time::Instant::now().checked_add(delay);
                                let Some(wake) = wake else {
                                    failed(context, &grant, ErrorCode::PROVIDER_TIMEOUT).await?;
                                    return Err(ReaderError::NotRunnable);
                                };
                                if grant.work.round.is_none() && wake >= ordinary_deadline {
                                    failed(context, &grant, ErrorCode::PROVIDER_TIMEOUT).await?;
                                    return Err(ReaderError::NotRunnable);
                                }
                                tokio::select! { biased; _ = cancel.cancelled() => return Err(ReaderError::StaleWork), _ = tokio::time::sleep_until(wake) => {} }
                                let input_tokens = Some(self.retry_input(context, &grant, patch_validation.as_ref(),
                                    patch_reminder.as_deref(), shorter_entry, shorter_feedback).await?);
                                grant = start_attempt_sized(
                                    context,
                                    &grant,
                                    grant.work.attempt + 1,
                                    input_tokens,
                                )
                                .await?;
                            } else {
                                let code = match &error {
                                    TransportError::Cancelled => ErrorCode::WORK_CANCELLED,
                                    TransportError::Deadline
                                    | TransportError::IdleTimeout
                                    | TransportError::FirstTokenTimeout { .. } => ErrorCode::PROVIDER_TIMEOUT,
                                    TransportError::Network => ErrorCode::PROVIDER_NETWORK_ERROR,
                                    _ if error.size_rejected() => ErrorCode::CONTEXT_TOO_LARGE,
                                    _ => ErrorCode::PROVIDER_ERROR,
                                };
                                failed_with(context, &grant, code, Some(&error)).await?;
                                return Err(ReaderError::NotRunnable);
                            }
                        }
                    }
                }
            }.await;
            // A saved first answer must never conceal an unavailable history store.
            if matches!(result, Err(ReaderError::StoreUnavailable { .. })) {
                return result;
            }
            if result.is_err()
                && let Some(mut output) = fallback
                && let Target::Member(entrant) = &grant.work.target
            {
                output.content = format!("Did not answer: {}", output.content);
                return acknowledged(
                    context
                        .submit
                        .submit(ExecutorRequest::Result {
                            work_id: grant.work.work_id,
                            attempt: grant.work.attempt,
                            fence: grant.fence,
                            epoch: grant.epoch,
                            output: super::tournament::entry(&grant, entrant.clone(), output)?,
                        })
                        .await,
                );
            }
            result
        })
    }
}

// Preserve provider timing in the existing diagnostic carrier, without changing
// scheduling or the protocol's error schema.
fn with_retry_after(error: TransportError, delay: std::time::Duration) -> TransportError {
    match error {
        TransportError::Failure {
            kind,
            status,
            message,
            raw,
        } => TransportError::Failure {
            kind,
            status,
            raw,
            message: format!("{message}; retry-after: {} seconds", delay.as_secs_f64()),
        },
        TransportError::HttpMessage { status, message } => TransportError::HttpMessage {
            status,
            message: format!("{message}; retry-after: {} seconds", delay.as_secs_f64()),
        },
        TransportError::Http(status) => TransportError::HttpMessage {
            status,
            message: format!("retry-after: {} seconds", delay.as_secs_f64()),
        },
        other => other,
    }
}

fn usable_patch(text: &str, expected: &[String]) -> bool {
    let dispositions = text
        .lines()
        .filter_map(|line| {
            let (id, disposition) = line.trim_start().strip_prefix('[')?.split_once(']')?;
            let disposition = disposition.trim_start().to_ascii_lowercase();
            ((disposition.starts_with("fixed:") || disposition.starts_with("accepted:"))
                && disposition.split_whitespace().count() >= 3)
                .then_some(id)
        })
        .collect::<Vec<_>>();
    expected
        .iter()
        .all(|id| dispositions.contains(&id.as_str()))
        && text.split_whitespace().count() >= 12
}

#[cfg(test)]
mod recovery_tests {
    use super::*;
    #[test]
    fn provider_retry_after_reaches_error_diagnostic() {
        let error = with_retry_after(
            TransportError::HttpMessage {
                status: 429,
                message: "slow down".into(),
            },
            std::time::Duration::from_secs(13),
        );
        assert!(
            matches!(error, TransportError::HttpMessage {status:429, message} if message == "slow down; retry-after: 13 seconds")
        );
    }
}
