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
    #[allow(clippy::too_many_arguments)]
    async fn retry_input(
        &self,
        context: &AgentContext,
        grant: &ExecutionGrant,
        patch_validation: Option<&PatchValidation>,
        patch_reminder: Option<&str>,
        shorter_entry: bool,
        shorter_feedback: bool,
        final_write: bool,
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
                final_write,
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
        request.reasoning_effort =
            constants::effective_effort(&grant.work.kind, grant.binding.effort);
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
        messages.push(ChatMessage {role:"user".into(),name:Some("squad".into()),content:format!("Repair the patch answer once. Return the COMPLETE revised plan, not a summary: every section, milestone, phase, line item and done criterion of the current best plan stays, each finding is fixed in place{}, followed by one disposition for EVERY supplied finding ID. Exact Markdown format, filled example: \nRevised plan:\n<the whole plan, all of its sections>\n\n[F1] fixed: Every write now checks the caller's permission.\n[F2] accepted: Stolen credentials remain a risk; the operator monitors abuse.\nUse the actual finding IDs and explain each change or acceptance. Write compactly (terse sentences, no filler) but never drop or merge plan content. No refusal, placeholder or commentary instead of the plan.", patch_validation.map_or(String::new(), |p| if p.source_words >= squad_protocol::followup::PATCH_COVERAGE_MIN_WORDS { format!("; the plan is about {} words and the revision must be at least {} words", p.source_words, u64::from(p.source_words) * u64::from(squad_protocol::followup::PATCH_COVERAGE_PERCENT) / 100) } else { String::new() }))})
    }
    if shorter_entry {
        messages.push(ChatMessage { role: "user".into(), name: Some("squad".into()), content: format!("Your previous answer exceeded the plan allowance. Give the complete plan once more, shorter: at most {} JSON-encoded bytes, including quotes and escapes. Aim for half that size. Do not acknowledge this instruction.", u64::from(grant.work.max_output_tokens.unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS)) * 4) });
    }
}

fn visible_tokens(request: &ChatRequest) -> u64 {
    let reasoning = if request.supports_reasoning {
        constants::reasoning_budget(request.sent_effort())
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
            // Read once and carried through. An unreadable flag must not run the
            // funded write as an ordinary reply: abandon the unsent attempt.
            let final_write = match crate::context::read_final_write(context, &grant).await {
                Ok(flag) => flag,
                Err(error) => {
                    abandon(context, &grant).await;
                    return Err(error);
                }
            };
            // The closing PRD write gets time in proportion to its funded allowance.
            let ordinary_deadline = tokio::time::Instant::now()
                + std::time::Duration::from_millis(if final_write {
                    constants::entry_generation_timeout_ms(
                        grant
                            .work
                            .max_output_tokens
                            .unwrap_or(constants::FINAL_WRITE_MIN_VISIBLE_TOKENS),
                    )
                } else {
                    constants::TOTAL_TIMEOUT_MS
                });
            let mut shorter_feedback = false;
            let mut shorter_entry = false;
            let patch_validation = context.work.patch_validation(grant.work.work_id).await?;
            let mut patch_reminder: Option<String> = None;
            let mut patch_cut_off = false;
            async {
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
                final_write,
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
                        failed(context, &grant, ErrorCode::CONTEXT_TOO_LARGE).await?;
                        return Err(ReaderError::NotRunnable);
                    }
                    let input_size = crate::context::estimate_request(&request);
                                        let outcome = {
                        let attempt_cancel = cancel.child_token();
                        let call = super::stream_attempt_for(
                            context,
                            &grant,
                            &self.client,
                            request,
                            attempt_cancel.clone(),
                            true,
                            final_write,
                        );
                        tokio::pin!(call);
                        if grant.work.kind == WorkKind::Reply && grant.work.round.is_none() {
                            tokio::select! {
                                biased;
                                _ = tokio::time::sleep_until(ordinary_deadline) => {
                                    attempt_cancel.cancel();
                                    let _ = (&mut call).await;
                                    failed(context, &grant, ErrorCode::PROVIDER_TIMEOUT).await?;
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
                        Ok(output) => {
                            if patch && (output.finish_reason == FinishReason::Length || !usable_patch(&output.content, patch_validation.as_ref())) {
                                patch_cut_off |= output.finish_reason == FinishReason::Length;
                                if output.finish_reason == FinishReason::Length && grant.work.attempt == 1 {
                                    provider_status(context, &grant, false, "The answer was cut off. Asking for a shorter complete patch within the same output allowance.".into()).await?;
                                }
                                if grant.work.attempt == 1 {
                                    patch_reminder = Some(output.content);
                                    let bound = self.retry_input(context, &grant, patch_validation.as_ref(),
                                        patch_reminder.as_deref(), shorter_entry, shorter_feedback, final_write).await?;
                                    grant = match crate::worker::start_attempt_sized(context,&grant,2,Some(bound)).await {
                                        Ok(next) => next,
                                        // The approved budget has no room for the second try. Say so,
                                        // instead of reporting an internal fault.
                                        Err(ReaderError::SubmissionRejected { error }) if error.code == ErrorCode::COST_EXCEEDED_APPROVAL && patch_cut_off => {
                                            return failed_detail(context, &grant, ErrorCode::MODE_INVALID_OUTPUT, None, Some(squad_protocol::public_failure::PATCH_RETRY_UNFUNDED)).await;
                                        }
                                        Err(error) => return Err(error),
                                    };
                                    continue;
                                }
                                if patch_cut_off {
                                    return failed_detail(context, &grant, ErrorCode::MODE_INVALID_OUTPUT, None, Some("The answer was cut off, including after a request for a shorter patch. Try another member, review the saved plan, or leave.")).await;
                                }
                                return failed(context,&grant,ErrorCode::MODE_INVALID_OUTPUT).await;
                            }

                            if final_write
                                && (output.finish_reason != FinishReason::Stop
                                    || output.content.trim().is_empty())
                            {
                                // A cut-off or empty PRD is never saved as the final document.
                                return failed_detail(context, &grant, ErrorCode::MODE_INVALID_OUTPUT, None, Some("The final PRD was cut off, filtered or empty.")).await;
                            }
                            let tournament =
                                grant.work.kind == WorkKind::Reply && grant.work.round.is_some();
                            let oversized = tournament && serde_json::to_string(&output.content)
                                .map_or(true, |text| text.len() as u64 > u64::from(grant.work.max_output_tokens.unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS)) * 4);
                            if oversized && grant.work.attempt == 1 {
                                provider_status(context, &grant, false, format!("{}'s plan exceeded the length allowance. Asking once for a shorter complete plan.", grant.work.target)).await?;
                                let bound = self.retry_input(context, &grant, patch_validation.as_ref(),
                                    patch_reminder.as_deref(), true, shorter_feedback, final_write).await?;
                                grant = super::tournament::remind_completed_answer(context, &grant, Some(bound)).await?;
                                shorter_entry = true;
                                continue;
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
                        Err(ExecutionError::Reader(error)) => {
                            return Err(error);
                        },
                        Err(ExecutionError::RetryAfter(_, _)) => unreachable!("normalized retry delay"),
                        Err(ExecutionError::Transport(error)) => {
                            if error.size_rejected() && grant.work.kind == WorkKind::Reply && grant.work.round.is_some()
                                && !shorter_feedback && grant.work.attempt < u32::from(constants::REPLY_ATTEMPTS)
                            {
                                let mut next = grant.clone();
                                next.work.attempt += 1;
                                let prepared = crate::context::member_messages_with_feedback_limit(
                                    context, &next, &self.prompt, self.context_length, reservation,
                                    visible_tokens(&self.shaped(&next)), Some(256), final_write,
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
                                        format!("{}: {error} Trying once more under this request's allowance. Already started calls may remain billable; inspect usage before approving further work.", grant.work.target)).await?;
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
                                    patch_reminder.as_deref(), shorter_entry, shorter_feedback, final_write).await?);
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
            }.await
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

fn usable_patch(text: &str, spec: Option<&PatchValidation>) -> bool {
    let expected: &[String] = spec.map_or(&[], |p| p.finding_ids.as_slice());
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
        && spec.is_none_or(|p| {
            squad_protocol::followup::patch_covers_plan(text, p.source_words, &p.source_sections)
        })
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
