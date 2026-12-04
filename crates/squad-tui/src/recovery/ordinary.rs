use crate::app::App;

#[derive(Clone, Debug)]
pub struct Repair {
    pub error: squad_protocol::ErrorPayload,
    pub member: squad_protocol::Nick,
    pub free: Option<bool>,
    pub input: String,
    pub quotes: crate::quotes::Quotes,
    pub visible_reply: Option<String>,
    pub change_key: bool,
    pub applied: bool,
}
use squad_protocol::human_money::{Rounding as MoneyRounding, usd as human_usd};
use squad_protocol::{
    EnvelopePayload, RecoveryAction, RecoveryDecision, RecoveryOption, UsageOutcome, WorkId,
};

pub(super) fn ensure(app: &mut App) {
    if let Some(repair) = app.restored_ordinary.take() {
        app.guided.screen = None;
        let durable = app.session.snapshot.events.iter().any(|e|matches!(&e.content,EnvelopePayload::MessageFinal(m) if Some(m.completed.generation.work_id)==repair.error.work_id));
        if !durable
            && let Some(text) = &repair.visible_reply
            && let Some(id) = app
                .session
                .transcript
                .cards
                .values()
                .find(|c| c.work_id == repair.error.work_id)
                .map(|c| c.id)
        {
            if let Some(card) = app.session.transcript.cards.get_mut(&id) {
                card.text = text.clone();
            }
            app.session.transcript.publish(id);
        }
        if repair.applied && !repair.change_key {
            app.session.dismiss_error();
            app.notice = Some(format!(
                "Model changed for @{}. Draft restored; Enter reviews it before any work starts. The previous failed reply and receipts are kept.",
                repair.member
            ));
        } else {
            let latest = app
                .session
                .snapshot
                .events
                .iter()
                .rev()
                .find_map(|e| match &e.content {
                    EnvelopePayload::WorkState(s) if Some(s.work_id) == repair.error.work_id => {
                        s.error.clone()
                    }
                    _ => None,
                });
            app.session.error_payload = Some(latest.unwrap_or(repair.error));
        }
    }
    let Some(error) = app.session.error_payload.as_ref() else {
        return;
    };
    let Some(work) = error.work_id else {
        return;
    };
    if crate::widgets::participants::replacement_work(&app.session.snapshot.events, work).is_some()
    {
        app.session.dismiss_error();
        return;
    }
    let followup = app
        .session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|e| match &e.content {
            EnvelopePayload::WorkState(state) if state.work_id == work => {
                Some(state.context_id.0.starts_with("followup:"))
            }
            _ => None,
        })
        .unwrap_or(false);
    if followup || error.contest_id.is_some() || error.case_id.is_some() {
        return;
    }
    let key_repaired = error
        .recovery
        .as_ref()
        .is_some_and(|r| r.details["keyRepaired"] == true);
    let hosted = app.key_repair_available && app.session.can_retry(work) && !app.awaiting_ack;
    // The Patch producer owns its saved-material recovery inventory.
    if error
        .recovery
        .as_ref()
        .is_some_and(|r| r.details["patchFailedModel"].is_string())
    {
        return;
    }
    let eligible = error.retryable && app.session.can_retry(work) && !app.awaiting_ack;
    let recommended = if error.provider_status == Some(401) && hosted && !key_repaired {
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
        .filter(|i| (*i != 0 || eligible) && (*i != 1 || hosted) && (*i != 2 || hosted))
        .unwrap_or(recommended);
    let mut options: Vec<RecoveryOption> = [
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
    // An unquoted retry needs its printed key. Keep its safe recommendation
    // independent of both the cursor and how often this overlay is rebuilt.
    let recommended = if options[recommended].action == RecoveryAction::Submit
        && super::repair_enter_decision(app, &options[recommended]) == super::EnterPolicy::Back
    {
        3
    } else {
        recommended
    };
    for (index, option) in options.iter_mut().enumerate() {
        option.label = option.label.replace(" (recommended)", "");
        if index == recommended {
            option.label.push_str(" (recommended)");
        }
    }
    let mut disabled = serde_json::Map::new();
    if !eligible {
        disabled.insert(
            "0".into(),
            "This work is not eligible for retry. Choose another model or leave.".into(),
        );
    }
    if !hosted {
        disabled.insert("1".into(), "Key replacement is unavailable in this host. Leave keeps the failed work; no request is sent.".into());
    }
    if !hosted {
        disabled.insert(
            "2".into(),
            "This host cannot replace the failed seat. Leave keeps the work and receipts.".into(),
        );
    }
    let accounting = accounting(app, work);
    let decision = RecoveryDecision {
        options,
        details: serde_json::json!({"ordinaryWork":work,"disabled":disabled,"accounting":accounting,"keyRepaired":key_repaired,"recommendedIndex":recommended}),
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
    let attempt_label = attempt.map_or_else(|| "unknown".into(), |n| n.to_string());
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
            || "unknown".into(),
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
        "Work: {work} · attempt {attempt_label}\ncharged: {charge}\nInput saved: {}\nPartial output saved: {}{}\nA retry is a new attempt and must pass the spending-limit check.",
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
            app.ordinary_repair = repair(app, work, true);
            if app.ordinary_repair.is_none() {
                return true;
            }
            app.picker_requested = true;
            app.quit = true;
            app.session.dismiss_error();
        }
        "m" => {
            app.ordinary_repair = repair(app, work, false);
            if app.ordinary_repair.is_none() {
                return true;
            }
            app.picker_requested = true;
            app.quit = true;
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

fn repair(app: &App, work: WorkId, change_key: bool) -> Option<Repair> {
    let state = app
        .session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|e| match &e.content {
            EnvelopePayload::WorkState(s) if s.work_id == work => Some(s),
            _ => None,
        })?;
    let squad_protocol::Target::Member(member) = &state.target else {
        return None;
    };
    let input = app
        .session
        .snapshot
        .events
        .iter()
        .find_map(|e| match &e.content {
            EnvelopePayload::UserMessage(m) if e.base.id == state.trigger_event_id => {
                Some(m.input.text.as_str().to_owned())
            }
            _ => None,
        })
        .unwrap_or_default();
    let quotes = app
        .session
        .snapshot
        .events
        .iter()
        .find_map(|e| match &e.content {
            EnvelopePayload::UserMessage(m) if e.base.id == state.trigger_event_id => {
                Some(crate::quotes::Quotes {
                    ids: m.input.quote.clone().unwrap_or_default(),
                    reply_to: m.input.reply_to.clone().unwrap_or_default(),
                })
            }
            _ => None,
        })
        .unwrap_or_default();
    let free = app
        .session
        .snapshot
        .models
        .iter()
        .find(|m| m.nick == squad_protocol::Actor::Member(member.clone()))
        .and_then(|m| {
            let p = m.pricing.get("prompt")?.as_str()?.parse::<f64>().ok()?;
            let c = m.pricing.get("completion")?.as_str()?.parse::<f64>().ok()?;
            (p.is_finite() && c.is_finite() && p >= 0.0 && c >= 0.0).then(|| m.free())
        });
    let visible_reply = app
        .session
        .transcript
        .cards
        .values()
        .find(|c| c.work_id == Some(work))
        .map(|c| format!("{}{}", c.text, c.pending_text));
    Some(Repair {
        error: app.session.error_payload.clone()?,
        member: member.clone(),
        free,
        input,
        quotes,
        visible_reply,
        change_key,
        applied: false,
    })
}
