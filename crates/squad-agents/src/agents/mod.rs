//! Per-kind executors share attempt-scoped streaming and ingress fencing.
pub mod census;
pub mod crosscheck;
pub mod grill;
pub mod member;
pub mod probe;
pub mod survey;
use crate::{
    accounting::{AttemptAccounting, acknowledged},
    openrouter::*,
};
use futures::{FutureExt, StreamExt};
use squad_protocol::*;
use tokio_util::sync::CancellationToken;

// Frozen JSON is saved data. These conversions reject wrong types and narrowing
// overflow instead of letting casts silently change executor limits or rounds.
fn stored_u32(value: &serde_json::Value) -> Result<u32, ReaderError> {
    value
        .as_u64()
        .and_then(|v| u32::try_from(v).ok())
        .ok_or(ReaderError::NotRunnable)
}
fn stored_usize(value: &serde_json::Value) -> Result<usize, ReaderError> {
    value
        .as_u64()
        .and_then(|v| usize::try_from(v).ok())
        .ok_or(ReaderError::NotRunnable)
}

pub struct StreamOutput {
    pub content: String,
    pub finish_reason: FinishReason,
    pub usage: Option<squad_protocol::Usage>,
}
/// A syntactically closed object can still be a provider-truncated answer.
fn complete_json(output: &StreamOutput) -> serde_json::Result<serde_json::Value> {
    if output.finish_reason == FinishReason::Length {
        return Err(<serde_json::Error as serde::de::Error>::custom(
            "The answer was cut off; return a shorter complete object",
        ));
    }
    serde_json::from_str(validation::strip_code_fence(&output.content))
}

/// Preserve the modes that already accept one unambiguous object inside prose.
fn complete_object(
    output: &StreamOutput,
) -> Result<serde_json::Value, validation::ValidationError> {
    if output.finish_reason == FinishReason::Length {
        return Err(validation::ValidationError {
            message: "The answer was cut off; return a shorter complete object".into(),
        });
    }
    validation::json_object(&output.content)
}

#[derive(Debug)]
pub enum ExecutionError {
    Reader(ReaderError),
    Transport(TransportError),
    RetryAfter(TransportError, std::time::Duration),
}
impl From<ReaderError> for ExecutionError {
    fn from(e: ReaderError) -> Self {
        Self::Reader(e)
    }
}
pub async fn provider_status(
    context: &AgentContext,
    grant: &ExecutionGrant,
    limits: bool,
    text: String,
) -> Result<(), ReaderError> {
    acknowledged(
        context
            .submit
            .submit(ExecutorRequest::ProviderStatus {
                work_id: grant.work.work_id,
                attempt: grant.work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                limits,
                text: Text::diagnostic(text),
            })
            .await,
    )
}

pub fn identity(grant: &ExecutionGrant) -> GenerationIdentity {
    GenerationIdentity {
        message_id: grant.work.message_id,
        work_id: grant.work.work_id,
        trigger_event_id: grant.work.trigger_event_id,
        attempt: grant.work.attempt,
    }
}
enum StreamEnd {
    Complete(FinishReason),
    Transport(TransportError),
}

fn visible_finish_reason(reason: &str) -> Option<FinishReason> {
    match reason {
        "stop" => Some(FinishReason::Stop),
        "length" => Some(FinishReason::Length),
        "content_filter" => Some(FinishReason::ContentFilter),
        _ => None,
    }
}

/// One durable generation attempt; pre-generation 429s are paced by the transport.
/// Reasoning never crosses the
/// transport boundary. Structured judge output may disable provisional deltas.
pub async fn stream_attempt(
    context: &AgentContext,
    grant: &ExecutionGrant,
    client: &OpenRouterClient,
    request: ChatRequest,
    cancel: CancellationToken,
    forward_deltas: bool,
) -> Result<StreamOutput, ExecutionError> {
    let final_write = crate::context::read_final_write(context, grant).await?;
    stream_attempt_for(
        context,
        grant,
        client,
        request,
        cancel,
        forward_deltas,
        final_write,
    )
    .await
}

/// `stream_attempt` for a caller that already read whether this is the closing
/// PRD write, so the flag is read once per attempt and carried through.
pub async fn stream_attempt_for(
    context: &AgentContext,
    grant: &ExecutionGrant,
    client: &OpenRouterClient,
    mut request: ChatRequest,
    cancel: CancellationToken,
    forward_deltas: bool,
    final_write: bool,
) -> Result<StreamOutput, ExecutionError> {
    // The closing PRD write is one long answer: its deadline scales with its allowance.
    request.policy = ExecutionPolicy::SingleAttempt(match grant.work.kind {
        WorkKind::TuneCases => DeadlineClass::DebateTurn,
        WorkKind::TuneFreeze => DeadlineClass::FinalJudge,
        WorkKind::TuneExecute => DeadlineClass::Executor,
        WorkKind::TuneScore => DeadlineClass::FinalJudge,
        WorkKind::TuneMutate => DeadlineClass::DebateTurn,
        WorkKind::BassAckwardsPrdDone => DeadlineClass::DebateTurn,
        WorkKind::BassAckwardsPrdFreeze => DeadlineClass::FinalJudge,
        WorkKind::BassAckwardsPrdTree => DeadlineClass::DebateTurn,
        WorkKind::BassAckwardsPrdMerge => DeadlineClass::FinalJudge,
        WorkKind::BassAckwardsPrdReview => DeadlineClass::DebateTurn,
        WorkKind::BassAckwardsPrdRevise => DeadlineClass::FinalJudge,
        WorkKind::BassAckwardsPrdMustHave => DeadlineClass::DebateTurn,
        WorkKind::BassAckwardsPrdFinalize => DeadlineClass::FinalJudge,
        WorkKind::BassAckwardsPrdApply => DeadlineClass::FinalJudge,

        WorkKind::ForgeDraft => DeadlineClass::DebateTurn,
        WorkKind::ForgeRank => DeadlineClass::DebateTurn,
        WorkKind::ForgeFuse => DeadlineClass::DebateTurn,
        WorkKind::ForgeJudge => DeadlineClass::FinalJudge,
        WorkKind::ForecastFrame => DeadlineClass::FinalJudge,
        WorkKind::ForecastEstimate => DeadlineClass::DebateTurn,
        WorkKind::ForecastRevise => DeadlineClass::DebateTurn,
        WorkKind::ForecastCruxes => DeadlineClass::FinalJudge,
        WorkKind::DecideOptions => DeadlineClass::DebateTurn,
        WorkKind::DecideShortlist => DeadlineClass::FinalJudge,
        WorkKind::DecideCriteria => DeadlineClass::DebateTurn,
        WorkKind::DecideFreeze => DeadlineClass::FinalJudge,
        WorkKind::DecideScore => DeadlineClass::DebateTurn,
        WorkKind::DecideExplain => DeadlineClass::FinalJudge,
        WorkKind::NegotiateMap => DeadlineClass::DebateTurn,
        WorkKind::NegotiateBrief => DeadlineClass::FinalJudge,
        WorkKind::NegotiatePackage => DeadlineClass::DebateTurn,
        WorkKind::NegotiateMove => DeadlineClass::DebateTurn,
        WorkKind::NegotiateCounter => DeadlineClass::DebateTurn,
        WorkKind::NegotiatePlaybook => DeadlineClass::FinalJudge,
        WorkKind::BlowItUpAttack => DeadlineClass::DebateTurn,
        WorkKind::NegativeNancyAttack => DeadlineClass::TournamentEntry {
            visible_tokens: grant.work.max_output_tokens.unwrap_or(2048),
        },
        WorkKind::BlowItUpChallenge => DeadlineClass::DebateTurn,
        WorkKind::NegativeNancyRevision => DeadlineClass::TournamentEntry {
            visible_tokens: grant.work.max_output_tokens.unwrap_or(8192),
        },
        WorkKind::BlowItUpRule => DeadlineClass::FinalJudge,
        WorkKind::ReadbackInterpret => DeadlineClass::DebateTurn,
        WorkKind::ReadbackDiff => DeadlineClass::FinalJudge,
        WorkKind::ReadbackRewrite => DeadlineClass::FinalJudge,
        WorkKind::DebuggingHypothesize => DeadlineClass::DebateTurn,
        WorkKind::DebuggingMerge => DeadlineClass::FinalJudge,
        WorkKind::DebuggingTest => DeadlineClass::DebateTurn,
        WorkKind::DebuggingSelect => DeadlineClass::FinalJudge,
        WorkKind::DebuggingReport => DeadlineClass::FinalJudge,
        WorkKind::TraceExtract => DeadlineClass::DebateTurn,
        WorkKind::TraceMerge => DeadlineClass::FinalJudge,
        WorkKind::TraceVerify => DeadlineClass::DebateTurn,
        WorkKind::TraceAssemble => DeadlineClass::FinalJudge,
        WorkKind::RankCompare => DeadlineClass::DebateTurn,
        WorkKind::RankExplain => DeadlineClass::FinalJudge,

        WorkKind::CensusHunt | WorkKind::CensusRate => DeadlineClass::DebateTurn,
        WorkKind::CensusMerge | WorkKind::CensusFinal => DeadlineClass::FinalJudge,
        WorkKind::CrosscheckInventory | WorkKind::CrosscheckCell | WorkKind::CrosscheckAudit => {
            DeadlineClass::DebateTurn
        }
        WorkKind::CrosscheckGoal | WorkKind::CrosscheckNormalize | WorkKind::CrosscheckRule => {
            DeadlineClass::FinalJudge
        }
        WorkKind::SurveyExtract | WorkKind::SurveyReport => DeadlineClass::FinalJudge,
        WorkKind::SurveyVote | WorkKind::SurveyRevote => DeadlineClass::FinalJudge,
        WorkKind::GrillQuestion | WorkKind::GrillAnswer | WorkKind::GrillRebuild => {
            DeadlineClass::DebateTurn
        }
        WorkKind::Reply if grant.work.round.is_some() => DeadlineClass::TournamentEntry {
            visible_tokens: grant
                .work
                .max_output_tokens
                .unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS),
        },
        WorkKind::Reply if final_write => DeadlineClass::TournamentEntry {
            visible_tokens: grant
                .work
                .max_output_tokens
                .unwrap_or(constants::FINAL_WRITE_MIN_VISIBLE_TOKENS),
        },
        WorkKind::Reply => DeadlineClass::Ordinary,
        WorkKind::ProbeExplain | WorkKind::ProbeCheck | WorkKind::ProbePredict => {
            DeadlineClass::DebateTurn
        }
        WorkKind::ProbeReport => DeadlineClass::FinalJudge,
        WorkKind::DebateTurn => DeadlineClass::DebateTurn,
        WorkKind::Judge => DeadlineClass::FinalJudge,
        WorkKind::JudgeTournament => DeadlineClass::TournamentJudge,
        WorkKind::JudgeRound => DeadlineClass::RoundJudge,
    });
    request.model = grant.binding.model.to_string();
    let structured_judge = grant.work.kind.census_judge()
        || grant.work.kind.is_crosscheck_judge()
        || matches!(
            grant.work.kind,
            WorkKind::SurveyExtract | WorkKind::SurveyReport | WorkKind::ProbeReport
        );
    if structured_judge || grant.work.kind.new_mode_judge() {
        request.visible_ceiling = if grant.work.kind.new_mode_judge() {
            grant
                .work
                .kind
                .new_mode_visible_tokens()
                .expect("mode judge ceiling")
        } else {
            squad_protocol::constants::NEW_MODE_JUDGE_VISIBLE_TOKENS
        };
    }
    // One rule for quote, reservation and request; `body()` lowers it to what
    // the model's output limit can fund.
    request.reasoning_effort = constants::effective_effort(&grant.work.kind, grant.binding.effort);
    // Native renderers know the immutable first/repair prompt only here.
    // Admit that completed request before creating any provider accounting.
    let rendered_grant;
    let grant = if grant.work.kind.new_mode_kind().is_some() && grant.price_ceiling.is_none() {
        rendered_grant = crate::worker::start_attempt_sized(
            context,
            grant,
            grant.work.attempt,
            Some(crate::context::estimate_request(&request)),
        )
        .await?;
        &rendered_grant
    } else {
        grant
    };
    let priced_client;
    let client = if let Some(ceiling) = &grant.price_ceiling {
        priced_client = client
            .clone()
            .with_price_limits(std::collections::BTreeMap::from([(
                grant.binding.model.to_string(),
                ceiling.clone(),
            )]));
        &priced_client
    } else {
        client
    };
    // The Started grant may carry a smaller output allowance funded from the
    // actual immutable prompt. Saved native material and profile defaults must
    // not restore a larger wire request after that accounting decision.
    if let Some(funded_visible) = grant.work.max_output_tokens {
        request.visible_ceiling = request.visible_ceiling.min(funded_visible);
    }
    let mut account = AttemptAccounting::new(
        grant,
        chrono::Utc::now(),
        chrono::Local::now().format("%Y-%m-%d").to_string(),
    );
    if grant.work.contest_id.is_some() {
        let pass = if grant.work.kind.census_composition().is_some() {
            context
                .work
                .prompt_values_for_work(grant.work.work_id)
                .await?
                .get("census_pass")
                .and_then(|value| value.parse::<u32>().ok())
        } else {
            None
        };
        account.attribution(grant, pass);
    }
    account.submit(context.submit.as_ref()).await?;
    let ExecutionPolicy::SingleAttempt(class) = request.policy else {
        unreachable!("attempt policy")
    };
    let mut limits_text = class.footer(request.supports_reasoning);
    if let Some(deadline) = grant.deadline {
        let remaining_ms = (deadline - chrono::Utc::now()).num_milliseconds().max(0) as u64;
        if remaining_ms < class.duration().as_millis() as u64 {
            let seconds = remaining_ms.div_ceil(1000);
            limits_text = format!("Execution cutoff: {seconds} s\nTransport policy: {limits_text}");
        }
    }
    provider_status(context, grant, true, limits_text.clone()).await?;
    let initial_silence = class.silent_ms(request.supports_reasoning) / 1000;
    let mut stream = Box::pin(
        client
            .stream_leased_native_generation(request, grant.clone(), cancel.clone())
            .fuse()
            .peekable(),
    );
    let mut last_activity = tokio::time::Instant::now();
    let mut got_activity = false;
    let mut warned = false;
    let mut progress_tick = tokio::time::interval_at(
        last_activity + std::time::Duration::from_secs(15),
        std::time::Duration::from_secs(15),
    );
    progress_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut content = String::new();
    let mut finish = None;
    let mut finish_observed = false;
    let mut last_metadata = None;
    let mut chunk_index = 0_u64;
    let mut retry_after = None;
    // Transport emits this marker only after validation and model cooldown.
    let mut transport_started = false;
    let checkpoint_bursts = forward_deltas
        && grant.work.contest_id.is_some()
        && grant.work.round.is_some()
        && grant.work.kind == WorkKind::Reply;
    // Reader errors from any operation inside this block also reach finalization.
    let exit: Result<StreamEnd, ReaderError> = async {
        loop {
            let event = tokio::select! {
                    biased;
                    event = stream.next() => { let Some(event) = event else { break Ok(StreamEnd::Transport(TransportError::Disconnected)); }; event },
                    _ = cancel.cancelled() => break Ok(StreamEnd::Transport(TransportError::Cancelled)),
                    _ = progress_tick.tick() => {
                        let silent = last_activity.elapsed().as_secs();
                        let bound = if got_activity { constants::IDLE_TIMEOUT_MS / 1000 } else { initial_silence };
                        if silent >= bound / 2 {
                            let warning = if grant.work.target.to_string().len() > 24 {
                                format!("{}: silent for {silent}s; limit {bound}s", grant.work.target)
                            } else {
                                format!("{}: no response for {silent}s; stops at {bound}s", grant.work.target)
                            };
                            provider_status(context, grant, true, format!("{warning}\n{limits_text}")).await?;
                            warned = true;
                        }
                        continue;
                    }
                };
            if matches!(
                event,
                StreamEvent::Activity
                    | StreamEvent::AttemptStarted { .. }
                    | StreamEvent::RateLimitWait { .. }
            ) {
                last_activity = tokio::time::Instant::now();
                if matches!(event, StreamEvent::AttemptStarted { .. }) {
                    got_activity = false;
                }
                if matches!(event, StreamEvent::Activity) {
                    got_activity = true;
                }
                if warned {
                    provider_status(context, grant, true, limits_text.clone()).await?;
                    warned = false;
                }
            }
            match event {
                StreamEvent::AttemptStarted { attempt } if attempt != 1 => {
                    break Ok(StreamEnd::Transport(TransportError::InvalidConfiguration));
                }
                StreamEvent::AttemptStarted { .. } => {
                    transport_started = true;
                    retry_after = None;
                }
                StreamEvent::Metadata {
                    attempt,
                    generation_id,
                    response_model,
                } => {
                    last_metadata = Some((attempt, generation_id.clone(), response_model.clone()));
                    if account.metadata(generation_id, response_model) {
                        account.submit(context.submit.as_ref()).await?;
                    }
                }
                StreamEvent::ResponseMetadata { fields } => {
                    // Coalesce source updates into the terminal accounting snapshot.
                    account.record.provider_metadata.extend(fields);
                }
                StreamEvent::Usage { usage, .. } => account.usage(&usage),
                StreamEvent::RateLimitWait { elapsed_ms } => {
                    acknowledged(
                        context
                            .submit
                            .submit(ExecutorRequest::CreditRateLimitWait {
                                work_id: grant.work.work_id,
                                attempt: grant.work.attempt,
                                fence: grant.fence,
                                epoch: grant.epoch,
                                waited_ms: elapsed_ms,
                            })
                            .await,
                    )?;
                }
                StreamEvent::RetryAfter { delay } => retry_after = Some(delay),
                StreamEvent::Delta { mut text, attempt } => {
                    if forward_deltas && chunk_index == u64::MAX {
                        break Ok(StreamEnd::Transport(TransportError::MalformedEvent));
                    }
                    // Publish the first text immediately. Batch only already-ready
                    // deltas, allowing activity and unchanged identity between them.
                    // A kill before acknowledgement can lose up to four consumed text deltas.
                    if checkpoint_bursts && chunk_index != 0 {
                        let mut deltas = 1;
                        // Bound lookahead even if the stream contains only activity.
                        for _ in 0..12 {
                            let Some(event) = stream.as_mut().peek().now_or_never().flatten() else {
                                break;
                            };
                            match event {
                                StreamEvent::Delta { attempt: next, .. } if attempt == *next => {
                                    let Some(StreamEvent::Delta { text: more, .. }) = stream.next().await else {
                                        unreachable!("peeked text delta");
                                    };
                                    text.push_str(&more);
                                    deltas += 1;
                                    if deltas == 4 {
                                        break;
                                    }
                                }
                                StreamEvent::Activity if !warned => {
                                    stream.next().await;
                                    last_activity = tokio::time::Instant::now();
                                    got_activity = true;
                                }
                                StreamEvent::Metadata { attempt: next, generation_id, response_model }
                                    if attempt == *next
                                    && last_metadata.as_ref().is_some_and(|(previous, id, model)| {
                                        previous == next && id == generation_id && model == response_model
                                    }) =>
                                {
                                    stream.next().await;
                                }
                                _ => break,
                            }
                        }
                    }
                    if forward_deltas {
                        if chunk_index == 0
                            && let ExecutorKey::Member(nick) = &context.executor
                        {
                            acknowledged(
                                context
                                    .submit
                                    .submit(ExecutorRequest::Presence(Presence {
                                        nick: nick.clone(),
                                        status: PresenceStatus::Streaming,
                                        work_id: Some(grant.work.work_id),
                                        queue_depth: context
                                            .work
                                            .unfinished()
                                            .await?
                                            .len()
                                            .saturating_sub(1)
                                            .min(constants::AGENT_QUEUE_DEPTH)
                                            as u32,
                                        error_code: None,
                                        observed_at: chrono::Utc::now(),
                                    }))
                                    .await,
                            )?;
                        }
                        acknowledged(
                            context
                                .submit
                                .submit(ExecutorRequest::Delta {
                                    fence: grant.fence,
                                    epoch: grant.epoch,
                                    delta: Delta {
                                        generation: identity(grant),
                                        chunk_index,
                                        text: text.clone(),
                                        debate_id: grant.work.debate_id,
                                        round: grant.work.round,
                                        case_id: grant.work.case_id,
                                        contest_id: grant.work.contest_id,
                                        step_id: grant.work.step_id,
                                    },
                                })
                                .await,
                        )?;
                        chunk_index += 1;
                    }
                    content.push_str(&text);
                }
                StreamEvent::Finish { reason, .. } => {
                    finish_observed = true;
                    finish = visible_finish_reason(&reason);
                }
                StreamEvent::Complete { .. } => {
                    break Ok(finish.clone().map_or(StreamEnd::Transport(TransportError::Disconnected), StreamEnd::Complete));
                }
                StreamEvent::AttemptFailed { error: failure, .. } => {
                    if failure.provider_raw().is_some() || failure.http_status().is_some() {
                        account.record.provider_metadata.insert("provider_error".into(), serde_json::json!({
                            "status": failure.http_status(), "message": squad_protocol::public_failure::cause(ErrorCode::PROVIDER_ERROR, failure.http_status(), failure.failure_kind().map(|kind| kind.message()).unwrap_or("")), "sizeRejected": failure.size_rejected(),
                        }));
                    }
                    break Ok(StreamEnd::Transport(failure));
                }
                _ => {}
            }
        }
    }
    .await;
    if finish_observed {
        account.record.provider_metadata.insert(
            "providerFinishReason".into(),
            finish.map_or_else(
                || serde_json::json!("unrecognized"),
                |reason| serde_json::json!(reason),
            ),
        );
    }
    let mut outcome_unknown = false;
    let outcome = match &exit {
        Ok(StreamEnd::Complete(reason)) => {
            account.record.provider_metadata.insert(
                "providerResult".into(),
                serde_json::json!({"content":content,"finishReason":reason}),
            );
            UsageOutcome::Completed
        }
        Err(_) => {
            cancel.cancel();
            UsageOutcome::Cancelled
        }
        Ok(StreamEnd::Transport(error)) => {
            use crate::openrouter::NativeFailureDisposition;
            let native = error.native_failure();
            let provider_evidence = finish_observed
                || account.record.provider_request_id.is_some()
                || account.record.usage.is_some()
                || squad_protocol::billing::reported_cost_usd(&account.record).is_some();
            let known_unsent = native.is_none()
                && !provider_evidence
                && (!transport_started || matches!(error, TransportError::RequestNotSent));
            // A call whose frozen price ceiling is exactly $0 (prompt, completion
            // and request all zero) cannot be billed, so a dead stream leaves no
            // unknown charge to protect: it fails as an ordinary provider error
            // and takes the stage's normal retry and failover.
            let provably_free = grant.price_ceiling.as_ref().is_some_and(|ceiling| {
                ["prompt", "completion", "request"]
                    .iter()
                    .all(|key| ceiling[*key].as_f64() == Some(0.0))
            });
            // The native sender seals a 404 routing refusal at zero before it
            // reports it as a definite failure: no provider ever generated.
            let routing_refusal = !provider_evidence
                && native.is_some_and(|(disposition, cause)| {
                    disposition == NativeFailureDisposition::DefiniteFailure
                        && matches!(
                            cause,
                            TransportError::Failure {
                                status: Some(404),
                                kind: crate::openrouter::ProviderFailureKind::NoProviderWithinPrice
                                    | crate::openrouter::ProviderFailureKind::UnsupportedParameters
                                    | crate::openrouter::ProviderFailureKind::ParameterCombinationRejected,
                                ..
                            }
                        )
                });
            let result_unknown = match native {
                _ if provably_free => false,
                Some((disposition, _)) => disposition == NativeFailureDisposition::OutcomeUnknown,
                None => {
                    (transport_started || provider_evidence)
                        && !known_unsent
                        && matches!(
                            error,
                            TransportError::RequestNotSent
                                | TransportError::Network
                                | TransportError::Disconnected
                                | TransportError::MalformedEvent
                                | TransportError::FirstTokenTimeout { .. }
                                | TransportError::IdleTimeout
                                | TransportError::Deadline
                                | TransportError::AccountingFailed { .. }
                                | TransportError::Cancelled
                        )
                }
            };
            let cause = native.map_or(error, |(_, cause)| cause);
            if result_unknown {
                account.record.provider_metadata.extend([
                    ("resultUnknown".into(), serde_json::json!(true)),
                    (
                        "resultUnknownCause".into(),
                        serde_json::json!(cause.to_string()),
                    ),
                    (
                        "resultUnknownCode".into(),
                        serde_json::json!(unknown_cause_code(cause)),
                    ),
                ]);
            } else if native.is_some() || (transport_started && !known_unsent) {
                account.record.provider_metadata.insert(
            "providerTerminalResponse".into(),
            serde_json::json!({"error": cause.to_string(), "status": cause.http_status(), "kind": format!("{:?}",cause.failure_kind())}),
        );
            }
            if routing_refusal {
                account.record.usage = Some(squad_protocol::Usage {
                    input_tokens: 0,
                    output_tokens: 0,
                    cost_usd: Some(0.0),
                });
            }
            if known_unsent {
                account
                    .record
                    .provider_metadata
                    .insert("knownUnsent".into(), serde_json::json!(true));
                account.record.usage = Some(squad_protocol::Usage {
                    input_tokens: 0,
                    output_tokens: 0,
                    cost_usd: Some(0.0),
                });
            }

            outcome_unknown = result_unknown;
            if matches!(cause, TransportError::Cancelled) {
                UsageOutcome::Cancelled
            } else {
                UsageOutcome::Failed
            }
        }
    };
    account.finish(outcome, chrono::Utc::now());
    account.submit(context.submit.as_ref()).await?;
    if !cancel.is_cancelled() {
        // The optional provider lookup can only update the already durable attempt.
        let previous = account.record.clone();
        tokio::select! { biased; _ = cancel.cancelled() => {}, _ = account.reconcile(client) => {} }
        if account.record != previous {
            account.submit(context.submit.as_ref()).await?;
        }
    }
    match exit {
        Err(error) => Err(error.into()),
        Ok(StreamEnd::Transport(_)) if outcome_unknown => {
            // The terminal record fenced the uncertain send against replacement.
            Err(ExecutionError::Reader(ReaderError::NotRunnable))
        }
        Ok(StreamEnd::Transport(error)) => Err(if let Some(delay) = retry_after {
            ExecutionError::RetryAfter(error, delay)
        } else {
            ExecutionError::Transport(error)
        }),
        Ok(StreamEnd::Complete(finish_reason)) => {
            if grant.work.kind == WorkKind::Reply
                && let Some(urls) = account
                    .record
                    .provider_metadata
                    .get("citations")
                    .and_then(serde_json::Value::as_array)
            {
                let sources = urls
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
                    .map(|url| format!("- {url}"))
                    .collect::<Vec<_>>();
                if !sources.is_empty() {
                    content.push_str(&format!("\n\nSources\n{}", sources.join("\n")));
                }
            }
            Ok(StreamOutput {
                content,
                finish_reason,
                usage: account.record.usage,
            })
        }
    }
}

/// Settle an attempt whose durable provider start was committed but whose call
/// was never made (stopped or cleared first), so its reservation is released.
pub async fn abandon(context: &AgentContext, grant: &ExecutionGrant) {
    let mut account = AttemptAccounting::new(
        grant,
        chrono::Utc::now(),
        chrono::Local::now().format("%Y-%m-%d").to_string(),
    );
    // This path is entered only before the HTTP call. Make that positive
    // evidence explicit; missing generation metadata elsewhere is ambiguous.
    account
        .record
        .provider_metadata
        .insert("knownUnsent".into(), serde_json::json!(true));
    account.record.usage = Some(squad_protocol::Usage {
        input_tokens: 0,
        output_tokens: 0,
        cost_usd: Some(0.0),
    });
    account.finish(UsageOutcome::Cancelled, chrono::Utc::now());
    let _ = account.submit(context.submit.as_ref()).await;
}
pub async fn failed(
    context: &AgentContext,
    grant: &ExecutionGrant,
    code: ErrorCode,
) -> Result<(), ReaderError> {
    failed_with(context, grant, code, None).await
}

/// Like [`failed`], carrying the transport's sanitized HTTP status and message
/// (never headers or credentials) so the CLI can show why the provider refused.
pub async fn failed_with(
    context: &AgentContext,
    grant: &ExecutionGrant,
    code: ErrorCode,
    transport: Option<&TransportError>,
) -> Result<(), ReaderError> {
    failed_detail(context, grant, code, transport, None).await
}
fn unknown_cause_code(cause: &TransportError) -> ErrorCode {
    match cause {
        TransportError::FirstTokenTimeout { .. }
        | TransportError::IdleTimeout
        | TransportError::Deadline => ErrorCode::PROVIDER_TIMEOUT,
        TransportError::Network | TransportError::Disconnected => ErrorCode::PROVIDER_NETWORK_ERROR,
        TransportError::Cancelled => ErrorCode::WORK_CANCELLED,
        _ => ErrorCode::PROVIDER_ERROR,
    }
}
pub async fn failed_detail(
    context: &AgentContext,
    grant: &ExecutionGrant,
    code: ErrorCode,
    transport: Option<&TransportError>,
    detail: Option<&str>,
) -> Result<(), ReaderError> {
    let unknown = match transport {
        Some(
            error @ TransportError::NativeFailure {
                disposition: crate::openrouter::NativeFailureDisposition::OutcomeUnknown,
                cause,
            },
        ) => Some((error.to_string(), unknown_cause_code(cause))),
        _ => None,
    };
    let admission_refusal = match transport {
        Some(TransportError::AdmissionRefused {
            message,
            receipt_id,
            ..
        }) => Some((message, receipt_id)),
        _ if unknown.is_some() => unknown.as_ref().map(|(message, _)| (message, &None)),
        _ => None,
    };
    let contest_overrun = match transport {
        Some(TransportError::ContestApprovalExceeded { message }) => Some(message),
        _ => None,
    };
    let code = if contest_overrun.is_some() {
        ErrorCode::COST_EXCEEDED_APPROVAL
    } else if let Some((_, code)) = &unknown {
        *code
    } else if let Some(TransportError::AdmissionRefused { code, .. }) = transport {
        *code
    } else if transport.and_then(TransportError::failure_kind)
        == Some(crate::openrouter::ProviderFailureKind::FreeQuotaExhausted)
    {
        ErrorCode::RATE_LIMITED
    } else {
        code
    };
    let provider_status = transport.and_then(TransportError::http_status);
    // Persist a local classification, never a provider body or reflected request.
    let provider_message = transport.and_then(|error| {
        if error.failure_kind() == Some(crate::openrouter::ProviderFailureKind::FreeQuotaExhausted)
        {
            error
                .provider_raw()
                .and_then(|raw| squad_protocol::free_quota::public_metadata(provider_status, raw))
                .or_else(|| error.failure_kind().map(|kind| kind.message().to_owned()))
        } else if matches!(error, TransportError::RateLimitDeadline { .. }) {
            Some(squad_protocol::public_failure::RATE_LIMIT_DEADLINE.to_owned())
        } else if matches!(error, TransportError::RequestNotSent) {
            Some(squad_protocol::public_failure::NOT_SENT.to_owned())
        } else {
            error.failure_kind().map(|kind| kind.message().to_owned())
        }
    });
    let rejected = transport.is_some_and(|error| error.request_rejected() || error.size_rejected());
    let retryable = grant.work.kind == WorkKind::Reply
        && admission_refusal.is_none()
        && !rejected
        && code != ErrorCode::CONTEXT_TOO_LARGE
        && transport
            .is_none_or(|error| error.recovery_class() == crate::openrouter::RecoveryClass::Retry);
    let summary = match code {
        ErrorCode::MODE_INVALID_OUTPUT
        | ErrorCode::JUDGE_INVALID_MODE_OUTPUT
        | ErrorCode::JUDGE_INVALID_VERDICT => "The answer did not match the required format",
        ErrorCode::PROVIDER_TIMEOUT => "The model ran out of time",
        ErrorCode::CONTEXT_TOO_LARGE => "The material is too large for this model",
        _ => "The model could not finish this step",
    };
    let text = if let Some(message) = contest_overrun {
        message.clone()
    } else if let Some((message, _)) = admission_refusal {
        message.clone()
    } else if let Some(transport) = transport {
        transport.to_string()
    } else if detail
        == Some(
            "The answer was cut off, including after a request for a shorter patch. Try another member, review the saved plan, or leave.",
        )
    {
        squad_protocol::public_failure::PATCH_CUT_OFF.to_owned()
    } else if detail == Some(squad_protocol::public_failure::PATCH_RETRY_UNFUNDED) {
        squad_protocol::public_failure::PATCH_RETRY_UNFUNDED.to_owned()
    } else if code == ErrorCode::MODE_INVALID_OUTPUT
        && grant.work.context_id.0.starts_with("followup:")
    {
        squad_protocol::public_failure::PATCH_INVALID.to_owned()
    } else {
        // Model-produced validation details can contain the complete request.
        let _ = detail;
        summary.to_owned()
    };
    let recovery = admission_refusal.map(|(_, receipt)| RecoveryDecision {
        options: vec![
            RecoveryOption {
                entry_tokens: None,
                key: "r".into(),
                label: if receipt.is_some() {
                    "Review exact quote (recommended)"
                } else {
                    "Review request and budget (recommended)"
                }
                .into(),
                selected: true,
                action: RecoveryAction::Edit,
                draft: None,
            },
            RecoveryOption {
                entry_tokens: None,
                key: "m".into(),
                label: "Choose cheaper or free models".into(),
                selected: false,
                action: RecoveryAction::Models,
                draft: None,
            },
            RecoveryOption {
                entry_tokens: None,
                key: "Esc".into(),
                label: "Cancel and keep saved work".into(),
                selected: false,
                action: RecoveryAction::Cancel,
                draft: None,
            },
        ],
        details: receipt.as_ref().map_or_else(
            || serde_json::json!({}),
            |id| serde_json::json!({"receiptId":id}),
        ),
    });
    acknowledged(
        context
            .submit
            .submit(ExecutorRequest::Failed {
                work_id: grant.work.work_id,
                attempt: grant.work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                repair: None,
                error: ErrorPayload {
                    code,
                    text: Text::diagnostic(text).with_public_cause(
                        transport
                            .map(TransportError::public_cause)
                            .unwrap_or_else(|| {
                                non_transport_cause(
                                    code,
                                    detail,
                                    grant.work.context_id.0.starts_with("followup:"),
                                )
                            }),
                    ),
                    retryable,
                    related_event_id: Some(grant.work.trigger_event_id),
                    work_id: Some(grant.work.work_id),
                    debate_id: grant.work.debate_id,
                    case_id: grant.work.case_id,
                    earliest_cursor: None,
                    retry_action: retryable.then_some(RetryAction {
                        kind: RetryKind::Retry,
                        work_id: grant.work.work_id,
                    }),
                    contest_id: grant.work.contest_id,
                    provider_status,
                    provider_message,
                    recovery,
                },
            })
            .await,
    )
}

fn non_transport_cause(
    code: ErrorCode,
    detail: Option<&str>,
    followup: bool,
) -> squad_protocol::PublicCause {
    if detail
        == Some(
            "The answer was cut off, including after a request for a shorter patch. Try another member, review the saved plan, or leave.",
        )
    {
        squad_protocol::PublicCause::source(squad_protocol::public_failure::PATCH_CUT_OFF)
    } else if detail == Some(squad_protocol::public_failure::PATCH_RETRY_UNFUNDED) {
        squad_protocol::PublicCause::source(squad_protocol::public_failure::PATCH_RETRY_UNFUNDED)
    } else if code == ErrorCode::MODE_INVALID_OUTPUT && followup {
        squad_protocol::PublicCause::source(squad_protocol::public_failure::PATCH_INVALID)
    } else {
        // The stable family is public; arbitrary validator detail is private.
        squad_protocol::PublicCause::Code { code }
    }
}

#[cfg(test)]
mod public_family_tests {
    #[test]
    fn a_private_detail_never_replaces_the_known_failure_family() {
        for (code, expected) in [
            (squad_protocol::ErrorCode::MODEL_UNAVAILABLE, "unavailable"),
            (
                squad_protocol::ErrorCode::JUDGE_INVALID_RANKING,
                "required format",
            ),
            (squad_protocol::ErrorCode::COST_UNKNOWN, "cost information"),
        ] {
            let cause = super::non_transport_cause(code, Some("PRIVATE_VALIDATOR_BODY"), false);
            let text = cause.sentence();
            assert!(text.contains(expected), "{text}");
            assert!(!text.contains("PRIVATE_VALIDATOR_BODY"));
        }
    }
}

pub mod tournament;

pub mod forge;

pub mod forecast;

pub mod decide;

pub mod negotiate;

pub mod blow_it_up;
pub mod negative_nancy;

pub mod readback;

pub mod debugging;

pub mod trace;

pub mod rank;

pub mod tune;

pub mod bass_ackwards_prd;

/// A frozen executor request has no prompt-pack, persona, history or redaction inputs.
/// `supports_reasoning` is the resolved model's capability: a reasoning model gets a
/// separate reasoning allowance on top of the 1,024 visible tokens (D90), so hidden
/// reasoning can never consume the visible budget.
pub fn bare_executor_request(
    grant: &ExecutionGrant,
    prompt: &str,
    input: &str,
    published_output_limit: u32,
    supports_reasoning: bool,
    supports_structured_output: bool,
) -> Result<ChatRequest, TransportError> {
    if !grant.work.kind.is_executor()
        || grant.work.validate().is_err()
        || !grant.owner.owns(&grant.work)
        || prompt.matches("{{input}}").count() > 1
    {
        return Err(TransportError::InvalidConfiguration);
    }
    let message = |role: &str, content: String| ChatMessage {
        role: role.into(),
        name: None,
        content,
    };
    let messages = if prompt.contains("{{input}}") {
        vec![message("user", prompt.replacen("{{input}}", input, 1))]
    } else {
        vec![
            message("system", prompt.into()),
            message("user", input.into()),
        ]
    };
    let request = ChatRequest {
        model: grant.binding.model.to_string(),
        messages,
        visible_ceiling: constants::TUNE_EXEC_VISIBLE_TOKENS,
        published_output_limit,
        supports_reasoning,
        supports_structured_output,
        reasoning_effort: constants::effective_effort(&grant.work.kind, grant.binding.effort),
        reasoning_explicit: false,
        response_format: None,
        policy: ExecutionPolicy::SingleAttempt(DeadlineClass::Executor),
    };
    request.body()?;
    Ok(request)
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutorOutput {
    pub text: String,
    pub truncated: bool,
}
pub fn executor_output(output: StreamOutput) -> Result<ExecutorOutput, ExecutionError> {
    if output.content.trim().is_empty() {
        return Err(ExecutionError::Reader(ReaderError::NotRunnable));
    }
    Ok(ExecutorOutput {
        text: output.content,
        truncated: output.finish_reason == FinishReason::Length,
    })
}

/// Execute one already admitted bare attempt; the router owns any plain retry.
#[allow(clippy::too_many_arguments)]
pub async fn execute_bare(
    context: &AgentContext,
    grant: &ExecutionGrant,
    client: &OpenRouterClient,
    prompt: &str,
    input: &str,
    published_output_limit: u32,
    supports_reasoning: bool,
    supports_structured_output: bool,
    cancel: CancellationToken,
) -> Result<ExecutorOutput, ExecutionError> {
    let request = bare_executor_request(
        grant,
        prompt,
        input,
        published_output_limit,
        supports_reasoning,
        supports_structured_output,
    )
    .map_err(ExecutionError::Transport)?;
    executor_output(stream_attempt(context, grant, client, request, cancel, false).await?)
}

#[cfg(test)]
mod complete_answer_tests {
    use super::*;
    #[test]
    fn cutoff_guard_keeps_the_existing_wrapped_object_contract() {
        let mut output = StreamOutput {
            content: "Here is my answer:\n```json\n{\"plan\":\"complete\"}\n```\nEnd.".into(),
            finish_reason: FinishReason::Stop,
            usage: None,
        };
        assert_eq!(complete_object(&output).unwrap()["plan"], "complete");
        assert!(
            complete_json(&output).is_err(),
            "strict modes retain their strict contract"
        );
        output.finish_reason = FinishReason::Length;
        assert!(
            complete_object(&output)
                .unwrap_err()
                .message
                .contains("cut off")
        );
        output.finish_reason = FinishReason::Stop;
        output.content = "{\"a\":1} and {\"b\":2}".into();
        assert!(
            complete_object(&output).is_err(),
            "ambiguous objects remain invalid"
        );
    }
    #[test]
    fn provider_cutoff_is_rejected_even_when_json_is_closed() {
        let mut output = StreamOutput {
            content: "{\"plan\":\"partial\"}".into(),
            finish_reason: FinishReason::Length,
            usage: None,
        };
        assert!(
            complete_json(&output)
                .unwrap_err()
                .to_string()
                .contains("cut off")
        );
        output.finish_reason = FinishReason::Stop;
        assert_eq!(complete_json(&output).unwrap()["plan"], "partial");
    }
}

#[cfg(test)]
mod saved_count_tests {
    #[test]
    fn frozen_counts_reject_wrong_types_negative_and_oversized_values() {
        for value in [
            serde_json::Value::Null,
            serde_json::json!(-1),
            serde_json::json!(1.5),
            serde_json::json!("1"),
            serde_json::json!([]),
            serde_json::json!({}),
        ] {
            assert_eq!(
                super::stored_u32(&value),
                Err(squad_protocol::ReaderError::NotRunnable)
            );
            assert_eq!(
                super::stored_usize(&value),
                Err(squad_protocol::ReaderError::NotRunnable)
            );
        }
        for value in [0, 1, u64::from(u32::MAX)] {
            assert_eq!(
                super::stored_u32(&serde_json::json!(value)).unwrap(),
                u32::try_from(value).unwrap()
            );
        }
        for value in [u64::from(u32::MAX) + 1, u64::MAX] {
            assert!(super::stored_u32(&serde_json::json!(value)).is_err());
        }
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    proptest! {
        #![proptest_config(squad_test_support::property::config())]
        #[test]
        fn property_complete_reply(value in squad_test_support::property::json()) {
            let content = serde_json::to_string(&value).unwrap();
            let mut output = StreamOutput { content, finish_reason: FinishReason::Stop, usage: None };
            prop_assert_eq!(complete_json(&output).unwrap(), value.clone());
            output.finish_reason = FinishReason::Length;
            prop_assert!(complete_json(&output).is_err());
            prop_assert!(complete_object(&output).is_err());
        }
    }
}
