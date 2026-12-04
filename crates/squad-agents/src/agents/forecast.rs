//! One isolated forecast call per grant. The router owns retries and barriers.
use super::*;
use crate::worker::{ExecutionFuture, WorkExecutor};
use serde::Deserialize;
use serde_json::{Value, json};
use squad_protocol::{Actor, ArtifactAudience, ContestKind, Target};
#[derive(Deserialize)]
struct Composition {
    system: String,
    user: String,
    provider_user_name: String,
}
pub struct ForecastExecutor {
    pub client: OpenRouterClient,
    pub request: ChatRequest,
    pub context_length: u64,
}
impl WorkExecutor for ForecastExecutor {
    fn execute<'a>(
        &'a self,
        context: &'a AgentContext,
        grant: ExecutionGrant,
        cancel: CancellationToken,
    ) -> ExecutionFuture<'a> {
        Box::pin(async move {
            let kind = &grant.work.kind;
            if kind.new_mode_composition().is_none() || !grant.owner.owns(&grant.work) {
                return Err(ReaderError::Forbidden);
            }
            let history = context.history.for_work(grant.work.work_id).await?;
            let frozen: Value =
                serde_json::from_str(&history.last().ok_or(ReaderError::NotRunnable)?.content)
                    .map_err(|_| ReaderError::NotRunnable)?;
            let data = frozen["data"].clone();
            let schema =
                squad_protocol::forecast::output_schema(kind).ok_or(ReaderError::NotRunnable)?;
            let mut rendered: Composition = serde_json::from_value(frozen["rendered"].clone())
                .map_err(|_| ReaderError::NotRunnable)?;
            let mut repaired = false;
            if let Some(repair) = context
                .work
                .repair_for_attempt(grant.work.work_id, grant.work.attempt)
                .await?
            {
                repaired = true;
                rendered.user.push('\n');
                rendered.user.push_str(&repair_prompt(
                    frozen["repairTemplate"]
                        .as_str()
                        .ok_or(ReaderError::NotRunnable)?,
                    &repair,
                    kind.new_mode_composition()
                        .ok_or(ReaderError::NotRunnable)?,
                )?);
            }
            let mut request = self.request.clone();
            request.visible_ceiling = if kind.new_mode_judge() {
                squad_protocol::constants::NEW_MODE_JUDGE_VISIBLE_TOKENS
            } else {
                2048
            };
            request.response_format = Some(
                json!({"type":"json_schema","json_schema":{"name":"forecast_response","strict":true,"schema":schema}}),
            );
            request.messages = vec![
                ChatMessage {
                    role: "system".into(),
                    name: None,
                    content: rendered.system,
                },
                ChatMessage {
                    role: "user".into(),
                    name: Some(rendered.provider_user_name),
                    content: rendered.user,
                },
            ];
            let reservation = request.body().map_err(|_| ReaderError::NotRunnable)?["max_tokens"]
                .as_u64()
                .ok_or(ReaderError::NotRunnable)?;
            if crate::context::estimate(&request.messages)
                > crate::context::input_budget(self.context_length, reservation)
            {
                return failed(context, &grant, ErrorCode::CONTEXT_TOO_LARGE).await;
            }
            let output = match stream_attempt(context, &grant, &self.client, request, cancel, false)
                .await
            {
                Ok(output) => output,
                Err(ExecutionError::Reader(e)) => return Err(e),
                Err(ExecutionError::Transport(e) | ExecutionError::RetryAfter(e, _)) => {
                    return failed_with(context, &grant, ErrorCode::PROVIDER_ERROR, Some(&e)).await;
                }
            };
            let word_limit = data
                .get("wordLimit")
                .map(|value| {
                    value
                        .as_u64()
                        .and_then(|n| usize::try_from(n).ok())
                        .ok_or(ReaderError::NotRunnable)
                })
                .transpose()?
                .unwrap_or(500);
            let mut reason = String::from(
                "Response schema, references, citations or dispositions failed validation",
            );
            let result = match complete_json(&output) {
                Err(e) => {
                    reason = format!(
                        "The reply was not one complete JSON object ({} bytes, finish reason {:?}); it was probably cut off. Shorten every field and return the whole object.",
                        output.content.len(),
                        output.finish_reason
                    );
                    tracing::warn!(work_id = %grant.work.work_id, kind = ?kind, bytes = output.content.len(), error = %e, "forecast response is not a JSON object");
                    None
                }
                Ok(v) => match squad_protocol::forecast::validate_output(kind, &data, &v) {
                    Err(e) => {
                        reason = e.message.clone();
                        tracing::warn!(work_id = %grant.work.work_id, kind = ?kind, reason = %e.message, "forecast response failed validation");
                        None
                    }
                    Ok(()) if squad_protocol::forecast::prose_words(&v) > word_limit => {
                        reason = format!(
                            "prose word budget exceeded: {} > {word_limit}",
                            squad_protocol::forecast::prose_words(&v)
                        );
                        tracing::warn!(work_id = %grant.work.work_id, kind = ?kind, words = squad_protocol::forecast::prose_words(&v), word_limit, "forecast response exceeds the prose budget");
                        None
                    }
                    Ok(()) => Some(v),
                },
            };
            if let Some(data) = result {
                if matches!(kind, WorkKind::ForecastRevise)
                    && let Some(warning) = revision_prose_warning(&data)
                {
                    tracing::warn!(work_id = %grant.work.work_id, "{warning}");
                }
                return acknowledged(
                    context
                        .submit
                        .submit(ExecutorRequest::Result {
                            work_id: grant.work.work_id,
                            attempt: grant.work.attempt,
                            fence: grant.fence,
                            epoch: grant.epoch,
                            output: EnvelopePayload::ContestArtifact(ContestArtifact {
                                kind: Some(ContestKind::Forecast),
                                round: Some(0),
                                actor: Some(match &grant.work.target {
                                    Target::Judge => Actor::Judge,
                                    Target::Member(n) => Actor::Member(n.clone()),
                                }),
                                audience: Some(ArtifactAudience::Human),
                                body: Some(data.clone()),
                                contest_id: grant
                                    .work
                                    .contest_id
                                    .ok_or(ReaderError::NotRunnable)?,
                                step_id: grant.work.step_id.ok_or(ReaderError::NotRunnable)?,
                                artifact_kind: Text::new(
                                    kind.new_mode_composition().expect("checked"),
                                )
                                .map_err(|_| ReaderError::NotRunnable)?,
                                work_id: Some(grant.work.work_id),
                                source_refs: vec![],
                                data: if matches!(kind, WorkKind::ForecastRevise) {
                                    revision_event_data(&data)
                                } else {
                                    data
                                },
                            }),
                        })
                        .await,
                );
            }
            let code = if kind.new_mode_judge() {
                ErrorCode::JUDGE_INVALID_MODE_OUTPUT
            } else {
                ErrorCode::MODE_INVALID_OUTPUT
            };
            let repair = (grant.work.attempt < if kind.new_mode_judge() { 3 } else { 2 }
                && !repaired)
                .then(|| JudgeRepairData {
                    attempt: grant.work.attempt + 1,
                    rejected_output: output.content,
                    validation_errors: vec![reason.clone()],
                });
            acknowledged(
                context
                    .submit
                    .submit(ExecutorRequest::Failed {
                        work_id: grant.work.work_id,
                        attempt: grant.work.attempt,
                        fence: grant.fence,
                        epoch: grant.epoch,
                        repair,
                        error: ErrorPayload {
                            code,
                            text: Text::new("Invalid forecast response").expect("error"),
                            retryable: false,
                            related_event_id: Some(grant.work.trigger_event_id),
                            work_id: Some(grant.work.work_id),
                            debate_id: None,
                            case_id: grant.work.case_id,
                            earliest_cursor: None,
                            retry_action: None,
                            contest_id: grant.work.contest_id,
                            provider_status: None,
                            recovery: None,
                            provider_message: None,
                        },
                    })
                    .await,
            )
        })
    }
}
pub fn enabled() -> bool {
    squad_protocol::forecast::ENABLED
}

/// Render frozen repair source exactly once; rejected data cannot inject slots.
pub fn repair_prompt(
    source: &str,
    repair: &JudgeRepairData,
    step: &str,
) -> Result<String, ReaderError> {
    let mut out = String::new();
    let mut rest = source;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let (key, tail) = rest[start + 2..]
            .split_once("}}")
            .ok_or(ReaderError::NotRunnable)?;
        match key {
            "mode_step" => out.push_str(step),
            "invalid_output_json" => out.push_str(&json!(repair.rejected_output).to_string()),
            "validation_errors_json" => out.push_str(&json!(repair.validation_errors).to_string()),
            _ => return Err(ReaderError::NotRunnable),
        }
        rest = tail;
    }
    out.push_str(rest);
    Ok(out)
}

/// Warning only: inspect revision prose, never the structured estimate or labels.
/// This recognizes explicit numeric forms, not every way to express probability.
pub fn revision_prose_warning(output: &Value) -> Option<String> {
    let prose = unquoted_prose(output.get("changeReason")?.as_str()?)
        .to_lowercase()
        .replace(':', " : ");
    let tokens: Vec<_> = prose
        .split(|c: char| {
            !c.is_ascii_alphanumeric() && !matches!(c, '.' | '%' | '$' | '-' | '/' | ':')
        })
        .filter(|s| !s.is_empty())
        .collect();
    let explicit = tokens.iter().enumerate().any(|(i, token)| {
        let rest = &tokens[i..];
        let owned_estimate = match rest {
            ["my", "estimate", "is" | "remains", value @ ..] | ["i", "assign", value @ ..] => {
                percentage_len(value).is_some_and(|len| ends_probability_value(value, len))
            }
            _ => false,
        };
        owned_estimate
            || probability_value_len(rest).is_some_and(|len| {
                !tokens[i + len - 1].ends_with('.')
                    && (i == 0 || tokens[i - 1] != "version")
                    && tokens.get(i + len).is_some_and(|t| probability_word(t))
            })
            || (probability_word(token)
                && !tokens[i].ends_with('.')
                && probability_assignment(&tokens[i + 1..]))
    });
    explicit.then(|| format!(
        "Revision prose contains an explicit numeric probability form; the structured estimate remains {}%. Review the original prose or keep this run with the warning. This checks wording only.",
        output["probabilityPct"]
    ))
}

// Skip Markdown block quotes and paired source quotation marks. An apostrophe
// inside a word is punctuation, not a quotation delimiter.
fn unquoted_prose(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let lower = line.to_lowercase();
        let owned = [
            "my estimate",
            "i assign",
            "i estimate",
            "my probability",
            "my likelihood",
            "my chance",
        ]
        .iter()
        .any(|s| lower.contains(s));
        if line.trim_start().starts_with('>') && !owned {
            continue;
        }
        let chars: Vec<_> = line.chars().collect();
        let mut close = None;
        for (i, &c) in chars.iter().enumerate() {
            if let Some(end) = close {
                if c == end {
                    close = None;
                    out.push(' ');
                }
                continue;
            }
            let end = match c {
                '"' => Some('"'),
                '“' => Some('”'),
                '‘' => Some('’'),
                '\'' if i == 0 || !chars[i - 1].is_alphanumeric() => Some('\''),
                _ => None,
            };
            let prefix = chars[..i].iter().collect::<String>().to_lowercase();
            let owner_at = [
                "my estimate",
                "i assign",
                "i estimate",
                "my probability",
                "my chance",
                "my likelihood",
            ]
            .iter()
            .filter_map(|s| prefix.rfind(s))
            .max();
            let source_at = [
                "source:",
                "source says",
                "literal example",
                "csv header",
                "excerpt:",
                "quoted source",
            ]
            .iter()
            .filter_map(|s| prefix.rfind(s))
            .max();
            let owned_quote = owner_at.is_some_and(|at| source_at.is_none_or(|source| at > source));
            if let Some(end) = end
                && !owned_quote
                && chars[i + 1..].contains(&end)
            {
                close = Some(end);
                out.push(' ');
                continue;
            }
            out.push(c);
        }
        out.push('\n');
    }
    out
}

/// Application annotation only; never changes the accepted response body.
pub fn revision_event_data(output: &Value) -> Value {
    let mut data = output.clone();
    let warnings: Vec<_> = revision_prose_warning(output).into_iter().collect();
    data["warnings"] = json!(warnings);
    data
}

fn probability_word(token: &str) -> bool {
    matches!(
        token.trim_end_matches('.'),
        "probability" | "chance" | "likelihood"
    )
}

fn percentage_len(tokens: &[&str]) -> Option<usize> {
    let first = tokens.first()?.trim_end_matches('.');
    let number =
        |s: &str| s.bytes().all(|b| b.is_ascii_digit() || b == b'.') && s.parse::<f64>().is_ok();
    if first
        .strip_suffix('%')
        .or_else(|| first.strip_suffix("percent"))
        .is_some_and(number)
    {
        Some(1)
    } else if number(first)
        && tokens
            .get(1)
            .is_some_and(|t| matches!(t.trim_end_matches('.'), "%" | "percent"))
    {
        Some(2)
    } else {
        None
    }
}

fn probability_value_len(tokens: &[&str]) -> Option<usize> {
    if let Some(len) = percentage_len(tokens) {
        return Some(len);
    }
    let first = tokens.first()?.trim_end_matches('.');
    if first.contains('.')
        && first.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && first.parse::<f64>().is_ok_and(|n| (0.0..=1.0).contains(&n))
    {
        return Some(1);
    }
    let (denominator, len) = match tokens {
        [_, "in", denominator, ..] => (denominator, 3),
        [_, "out", "of", denominator, ..] => (denominator, 4),
        _ => return None,
    };
    let whole_number = |token: &str| {
        if token.bytes().all(|b| b.is_ascii_digit()) {
            token.parse::<u64>().ok()
        } else {
            None
        }
    };
    let numerator = whole_number(tokens[0])?;
    let denominator = whole_number(denominator.trim_end_matches('.'))?;
    (denominator > 0 && numerator <= denominator).then_some(len)
}

fn ends_probability_value(tokens: &[&str], len: usize) -> bool {
    // A following noun or unit can make the numeric phrase a count.
    tokens[len - 1].ends_with('.')
        || tokens.get(len).is_none_or(|t| {
            matches!(
                *t,
                "." | "that"
                    | "because"
                    | "given"
                    | "based"
                    | "and"
                    | "but"
                    | "is"
                    | "equals"
                    | "not"
                    | "or"
            )
        })
}

fn probability_assignment(tokens: &[&str]) -> bool {
    if let Some([first, ..]) = tokens.strip_prefix(&[":"]) {
        let rest = &tokens[1..];
        let value = first.trim_end_matches('.');
        // An explicit label can express a percentage without a percent sign.
        return (value.bytes().all(|b| b.is_ascii_digit())
            && value.parse::<u8>().is_ok_and(|n| n <= 100)
            && ends_probability_value(rest, 1))
            || probability_value_len(rest).is_some_and(|len| ends_probability_value(rest, len));
    }
    let mut rest = tokens;
    if rest.first() == Some(&"of") {
        rest = &rest[1..];
        if probability_value_len(rest).is_some_and(|len| ends_probability_value(rest, len)) {
            return true;
        }
        let Some(at) = rest
            .iter()
            .take(5)
            .position(|t| matches!(*t, "is" | "equals"))
        else {
            return false;
        };
        if rest[..at]
            .iter()
            .any(|t| t.ends_with('.') || matches!(*t, "version" | "developers" | "review" | "date"))
        {
            return false;
        }
        rest = &rest[at..];
    }
    while rest.first().is_some_and(|t| {
        matches!(
            *t,
            "is" | "equals" | "at" | "about" | "around" | "approximately" | "roughly"
        )
    }) {
        rest = &rest[1..];
    }
    probability_value_len(rest).is_some_and(|len| ends_probability_value(rest, len))
}
