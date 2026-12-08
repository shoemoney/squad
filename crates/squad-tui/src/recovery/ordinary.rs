use crate::app::App;
use squad_protocol::human_money::{Rounding as MoneyRounding, usd as human_usd};
use squad_protocol::{
    EnvelopePayload, RecoveryAction, RecoveryDecision, RecoveryOption, UsageOutcome, WorkId,
    WorkStatus,
};

pub(super) fn ensure(app: &mut App) {
    let Some(error) = app.session.error_payload.as_ref() else {
        return;
    };
    let Some(work) = error.work_id else {
        return;
    };
    if error.contest_id.is_some() || error.case_id.is_some() {
        return;
    }
    if crate::widgets::participants::replacement_work(&app.session.snapshot.events, work).is_some()
    {
        app.session.dismiss_error();
        return;
    }
    // The Patch producer owns its saved-material recovery inventory.
    if error
        .recovery
        .as_ref()
        .is_some_and(|r| r.details["patchFailedModel"].is_string())
    {
        return;
    }
    let eligible = error.retryable && app.session.can_retry(work) && !app.awaiting_ack;
    let recommended = if error.provider_status == Some(401) {
        1
    } else if eligible {
        0
    } else {
        3
    };
    let selected = error
        .recovery
        .as_ref()
        .filter(|r| r.details["ordinaryWork"] == work.to_string())
        .and_then(|r| r.options.iter().position(|o| o.selected))
        .unwrap_or(recommended);
    let options = [
        ("r", "Retry", RecoveryAction::Submit),
        ("k", "Change key", RecoveryAction::Edit),
        ("m", "Choose another model", RecoveryAction::Models),
        ("q", "Leave", RecoveryAction::Cancel),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (key, label, action))| RecoveryOption {
        key: key.into(),
        label: format!(
            "{label}{}",
            if i == recommended {
                " (recommended)"
            } else {
                ""
            }
        ),
        action,
        selected: i == selected,
        entry_tokens: None,
        draft: None,
    })
    .collect();
    let mut disabled = serde_json::Map::new();
    if !eligible {
        disabled.insert(
            "0".into(),
            "This work is not eligible for retry. Choose another model or leave.".into(),
        );
    }
    if !app.key_repair_available {
        disabled.insert("1".into(), "Key replacement is unavailable in this host. Leave keeps the failed work; no request is sent.".into());
    }
    let accounting = accounting(app, work);
    let decision = RecoveryDecision {
        options,
        details: serde_json::json!({"ordinaryWork":work,"disabled":disabled,"accounting":accounting}),
    };
    if let Some(error) = app.session.error_payload.as_mut() {
        error.recovery = Some(decision);
    }
}

pub fn accounting(app: &App, work: WorkId) -> String {
    let state = app
        .session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|e| match &e.content {
            EnvelopePayload::WorkState(s) if s.work_id == work => Some(s),
            _ => None,
        });
    let attempt = state.map(|s| s.attempt);
    let usage = app
        .session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|e| match &e.content {
            EnvelopePayload::UsageRecord(r)
                if r.work_id == work && attempt.is_none_or(|a| r.attempt == a) =>
            {
                Some(r)
            }
            _ => None,
        });
    let charge = usage
        .filter(|r| r.ended_at.is_some() && r.outcome != UsageOutcome::Unknown)
        .and_then(|r| r.usage.as_ref())
        .and_then(|u| u.cost_usd)
        .filter(|n| n.is_finite() && *n >= 0.0)
        .map_or_else(
            || {
                // A refusal before dispatch records an attempt ordinal but never
                // starts a provider call, so the ledger charge is known to be zero.
                // Only when no attempt of this work item has a usage record: an
                // earlier attempt may have been sent and billed.
                let refused_before_dispatch = usage.is_none()
                    && !app.session.snapshot.events.iter().any(|e| {
                        matches!(&e.content, EnvelopePayload::UsageRecord(r) if r.work_id == work)
                    })
                    && state.is_some_and(|s| {
                        s.status == WorkStatus::Failed
                            && s.error.as_ref().is_some_and(|e| {
                                e.text.as_str().contains("no provider call was started")
                            })
                    });
                if refused_before_dispatch {
                    human_usd(0.0, MoneyRounding::Nearest)
                } else {
                    "unknown".into()
                }
            },
            |n| human_usd(n, MoneyRounding::Nearest),
        );
    let events = &app.session.snapshot.events;
    let complete_prefix = events.first().is_some_and(|e| e.commit.seq.get() == 1)
        && events
            .windows(2)
            .all(|w| w[1].commit.seq.get() == w[0].commit.seq.get() + 1)
        && events
            .last()
            .is_some_and(|e| Some(e.commit.seq) == app.session.snapshot.cursor);
    let input = state.is_some_and(|s| {
        app.session.snapshot.events.iter().any(|e| {
            e.base.id == s.trigger_event_id && matches!(e.content, EnvelopePayload::UserMessage(_))
        })
    });
    let partial = app.session.snapshot.events.iter().any(|e| matches!(&e.content, EnvelopePayload::MessageFinal(m) if m.completed.generation.work_id == work && !m.content.is_empty()));
    let visible = app
        .session
        .transcript
        .cards
        .values()
        .any(|c| c.work_id == Some(work) && !c.text.is_empty());
    format!(
        "Work: {work}\ncharged: {charge}\nInput saved: {}\nPartial output saved: {}{}\nA retry is a new attempt and must pass the spending-limit check.",
        if input { "yes" } else { "unknown" },
        if partial {
            "yes"
        } else if complete_prefix {
            "no"
        } else {
            "unknown"
        },
        if visible && !partial {
            "; visible text is kept in this open room"
        } else {
            ""
        }
    )
}

pub(super) fn choose(app: &mut App, option: &RecoveryOption) -> bool {
    let Some(work) = app
        .session
        .error_payload
        .as_ref()
        .filter(|e| {
            e.recovery
                .as_ref()
                .is_some_and(|r| r.details["ordinaryWork"].is_string())
        })
        .and_then(|e| e.work_id)
    else {
        return false;
    };
    match option.key.as_str() {
        "r" => {
            if app.session.can_retry(work)
                && app
                    .session
                    .error_payload
                    .as_ref()
                    .is_some_and(|e| e.retryable)
            {
                app.session.dismiss_error();
                app.queue(crate::actions::retry(work));
            }
        }
        "k" if app.key_repair_available => {
            if !app.request_model_picker() {
                return true;
            }
            app.key_repair_requested = true;
            app.session.dismiss_error();
        }
        "m" => {
            if !app.request_model_picker() {
                return true;
            }
            app.session.dismiss_error();
        }
        "q" => {
            app.session.dismiss_error();
        }
        _ => {}
    }
    app.notice = None;
    app.dirty = true;
    true
}
