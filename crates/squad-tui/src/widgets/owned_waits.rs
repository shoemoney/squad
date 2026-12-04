//! Exact-work clocks and non-generation waits for PRD and Negative Nancy.
use crate::session::Session;
use squad_protocol::*;

fn elapsed(now: DateTime, since: DateTime) -> String {
    let seconds = now.signed_duration_since(since).num_seconds().max(0);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

pub fn timed_work_notice(session: &Session, work: WorkId, text: String, now: DateTime) -> String {
    // Usage retains the real attempt start even when progress/limit copy changes.
    let durable_start = session
        .snapshot
        .events
        .iter()
        .filter_map(|event| {
            if let EnvelopePayload::UsageRecord(record) = &event.content {
                (record.work_id == work).then_some((record.attempt, record.started_at))
            } else {
                None
            }
        })
        .max_by_key(|(attempt, start)| (*attempt, *start))
        .map(|(_, start)| start);
    let notice_start = session.snapshot.events.iter().rev().find_map(|event| {
        let EnvelopePayload::SystemNotice(n) = &event.content else {
            return None;
        };
        (n.work_id == Some(work)
            && ((n.code.as_str().starts_with("NANCY_") || n.code.as_str().starts_with("PRD_"))
                && (n.code.as_str().contains("RETRY") || n.code.as_str().contains("REPAIR"))
                || n.code.as_str() == "PROVIDER_RETRY"
                    && n.text.as_str().starts_with("Nancy critique")))
        .then_some(event.base.created_at)
    });
    let limits = session
        .snapshot
        .events
        .iter()
        .rev()
        .filter_map(|event| {
            let EnvelopePayload::SystemNotice(n) = &event.content else {
                return None;
            };
            (n.work_id == Some(work) && n.code.as_str() == "PROVIDER_LIMITS")
                .then_some((event.base.created_at, n.text.as_str()))
        })
        .collect::<Vec<_>>();
    let start = durable_start.or_else(|| limits.first().map(|(at,_)|*at)).or_else(|| session.snapshot.events.iter().rev().find_map(|event| {
        matches!(&event.content,EnvelopePayload::WorkState(w) if w.work_id==work && matches!(w.status,WorkStatus::Queued|WorkStatus::Running)).then_some(event.base.created_at)
    })).unwrap_or(now);
    let start = notice_start.map_or(start, |notice| start.max(notice));
    let limit = limits
        .iter()
        .find_map(|(_, value)| {
            value
                .lines()
                .find_map(|line| line.strip_prefix("each model has up to "))
                .map(str::to_owned)
        })
        .or_else(|| {
            limits.iter().find_map(|(_, value)| {
                value.lines().find_map(|line| {
                    line.strip_prefix("Each attempt: up to ")
                        .and_then(|tail| tail.split_once(" s total"))
                        .map(|(seconds, _)| format!("{seconds}s"))
                })
            })
        })
        .unwrap_or_else(|| "not started yet".into());
    let cooldown = limits
        .iter()
        .any(|(_, value)| value.contains("Model cooldown can add up to"));
    let clock = if limit == "not started yet" {
        format!("queued {}", elapsed(now, start))
    } else {
        format!("{} / {limit}", elapsed(now, start))
    };
    format!(
        "{clock}{} · {text}",
        if cooldown {
            format!(
                " (+ up to {}s model cooldown)",
                constants::TOURNAMENT_WAIT_CREDIT_MS / 1000
            )
        } else {
            String::new()
        }
    )
}

pub fn receipt_notice(session: &Session, now: DateTime) -> Option<String> {
    let mut finished = std::collections::BTreeSet::new();
    for event in session.snapshot.events.iter().rev() {
        let EnvelopePayload::SystemNotice(n) = &event.content else {
            continue;
        };
        let Some(work) = n.work_id else { continue };
        if n.code.as_str() == "COST_RECEIPT_DONE" {
            finished.insert(work);
        }
        if n.code.as_str() == "COST_RECEIPT_WAIT"
            && !finished.contains(&work)
            && session.work_in_flight(work)
        {
            let who = n
                .text
                .as_str()
                .strip_prefix("Waiting for cost receipt from ")
                .and_then(|s| s.split_once(" (generation"))
                .map_or("Model", |(who, _)| who);
            return Some(format!(
                "{who}: waiting for cost receipt {} / {}s; generation finished. /stop cancels.",
                elapsed(now, event.base.created_at),
                constants::RECONCILE_TIMEOUT_MS / 1000
            ));
        }
    }
    None
}

pub fn participant_notice(session: &Session, now: DateTime) -> Option<String> {
    session.contests.iter().find_map(|(id,view)| {
        let waiting = matches!(&view.state,Some(ContestState::BassAckwardsPrd(s)) if s.state==bass_ackwards_prd::BassAckwardsPrdStatus::WaitingForParticipants)
            || matches!(&view.state,Some(ContestState::NegativeNancy(s)) if s.state==negative_nancy::NegativeNancyStatus::WaitingForParticipants);
        if !waiting {return None}
        let latest = session.snapshot.events.iter().rev().find(|event| matches!(&event.content,EnvelopePayload::SystemNotice(n) if n.code.as_str()=="PARTICIPANTS_WAIT" && n.contest_id==Some(*id)))?;
        let since = session.snapshot.events.iter().rev().find_map(|event| {
            let entered = match &event.content {
                EnvelopePayload::BassAckwardsPrdState(s) | EnvelopePayload::ContestState(ContestState::BassAckwardsPrd(s)) => s.contest_id==*id && s.state==bass_ackwards_prd::BassAckwardsPrdStatus::WaitingForParticipants,
                EnvelopePayload::NegativeNancyState(s) | EnvelopePayload::ContestState(ContestState::NegativeNancy(s)) => s.contest_id==*id && s.state==negative_nancy::NegativeNancyStatus::WaitingForParticipants,
                _=>false,
            };
            entered.then_some(event.base.created_at)
        }).unwrap_or(latest.base.created_at);
        let EnvelopePayload::SystemNotice(notice)=&latest.content else {return None};
        Some(format!("Waiting {} · {}",elapsed(now,since),notice.text))
    })
}

pub fn generation_notice(session: &Session, now: DateTime) -> Option<String> {
    session.snapshot.events.iter().find_map(|event| {
        let EnvelopePayload::WorkState(work) = &event.content else {
            return None;
        };
        if !session.work_in_flight(work.work_id) {
            return None;
        }
        let id = work.contest_id?;
        let view = session.contests.get(&id)?;
        let purpose = match &view.state {
            Some(ContestState::NegativeNancy(state))
                if state.state == negative_nancy::NegativeNancyStatus::Attacking =>
            {
                "Nancy critique".to_owned()
            }
            Some(ContestState::NegativeNancy(state))
                if state.state == negative_nancy::NegativeNancyStatus::Revising =>
            {
                "Nancy revision".to_owned()
            }
            Some(ContestState::BassAckwardsPrd(state))
                if !state.state.is_terminal()
                    && state.state
                        != bass_ackwards_prd::BassAckwardsPrdStatus::WaitingForParticipants =>
            {
                format!("PRD {}", human::label(&state.state))
            }
            _ => return None,
        };
        let who = view
            .work
            .get(&work.work_id)
            .map(|current| current.target.clone())
            .unwrap_or_else(|| work.target.to_string());
        Some(timed_work_notice(
            session,
            work.work_id,
            format!("{who}: {purpose}; wait or /stop cancels."),
            now,
        ))
    })
}
