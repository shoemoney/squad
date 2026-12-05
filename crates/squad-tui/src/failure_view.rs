//! Clean the terminal read model on replay as well as on live delivery.
//! The durable log and recovery authority are never rewritten by rendering.
use squad_protocol::{CaseId, EnvelopePayload, ErrorPayload, EventId, WorkId};

pub(crate) fn clean(error: &ErrorPayload, reference: Option<EventId>) -> ErrorPayload {
    let mut value = serde_json::json!({"id":reference,"error":error});
    squad_protocol::public_failure::sanitize_value(&mut value);
    let mut public: ErrorPayload =
        serde_json::from_value(value["error"].take()).unwrap_or_else(|_| {
            let mut public = error.clone();
            public.text = squad_protocol::public_failure::message(
                error.code,
                error.provider_status,
                "",
                "saved event",
            )
            .parse()
            .expect("fixed public text");
            public.provider_message = None;
            public
        });
    // Save failures use a finite local IO classification. Preserve that cause
    // and save-only controls without trusting any other historical suffix.
    for cause in [
        "The save destination's folder does not exist.",
        "File permissions prevented saving the result.",
        "A file already exists at the save destination.",
        "The save destination has no free space.",
        "The result could not be written to the save destination.",
    ] {
        if error.text.as_str().lines().next()
            == Some(format!("{cause} Saved evidence is kept.").as_str())
        {
            public.text = crate::save::public_write_error(cause)
                .parse()
                .expect("fixed public text");
            if let Some(cause) = error.public_cause() {
                public.text = public.text.with_public_cause(cause.clone());
            }
        }
    }
    public.recovery = error.recovery.clone();
    if error
        .recovery
        .as_ref()
        .is_some_and(|recovery| recovery.details["preStart"] == true)
    {
        let cause = public.public_cause().cloned();
        public.text = public
            .text
            .as_str()
            .replace(
                squad_protocol::public_failure::UNKNOWN_CHARGE,
                squad_protocol::public_failure::NO_MODEL_CHARGE,
            )
            .parse()
            .expect("fixed public text");
        if let Some(cause) = cause {
            public.text = public.text.with_public_cause(cause);
        }
    }
    public
}
pub fn prepare(app: &mut crate::app::App) {
    // Clean each committed failure once per frame, but apply the result only
    // to derived display state (contest/case cards, transcript text, active
    // notice). The durable snapshot events stay immutable: their original
    // payload, billing identity and recovery metadata are preserved.
    struct Cleaned {
        work_id: Option<WorkId>,
        case_id: Option<CaseId>,
        public: ErrorPayload,
    }
    let mut cleaned = Vec::new();
    for event in &app.session.snapshot.events {
        let error = match &event.content {
            EnvelopePayload::Error(error) => Some(error),
            EnvelopePayload::WorkState(work) => work.error.as_ref(),
            _ => None,
        };
        if let Some(error) = error {
            let public = clean(error, Some(event.base.id));
            if *error != public {
                cleaned.push(Cleaned {
                    work_id: match &event.content {
                        EnvelopePayload::WorkState(work) => Some(work.work_id),
                        _ => None,
                    },
                    case_id: match &event.content {
                        EnvelopePayload::WorkState(work) => work.case_id,
                        _ => None,
                    },
                    public,
                });
            }
        }
    }
    for update in cleaned {
        let retry_hint = update.work_id.and_then(|work_id| {
            if app.session.can_retry(work_id) {
                Some(app.session.retry_next_action(work_id))
            } else {
                None
            }
        });
        let mut changed = false;
        if let Some(work_id) = update.work_id {
            for contest in app.session.contests.values_mut() {
                if let Some(card) = contest.work.get_mut(&work_id) {
                    if card.error.as_deref() != Some(update.public.text.as_str()) {
                        card.error = Some(update.public.text.to_string());
                        changed = true;
                    }
                }
            }
            if let Some(case_id) = update.case_id {
                if let Some(case) = app.session.cases.get_mut(&case_id) {
                    if case.failure.as_deref() != Some(update.public.text.as_str()) {
                        case.failure = Some(update.public.text.to_string());
                        changed = true;
                    }
                }
            }
            let mut published = Vec::new();
            for card in app
                .session
                .transcript
                .cards
                .values_mut()
                .filter(|card| card.work_id == Some(work_id))
            {
                if let Some((body, _)) = card.text.split_once("\n\nError: ") {
                    let mut new_text = format!("{body}\n\nError: {}", update.public.text);
                    if let Some(hint) = retry_hint {
                        new_text.push_str("\nOptional retry (may cost money): ");
                        new_text.push_str(hint);
                    }
                    if card.text != new_text {
                        card.text = new_text;
                        published.push(card.id);
                        changed = true;
                    }
                }
            }
            for id in published {
                app.session.transcript.publish(id);
            }
        }
        if changed {
            app.composed.invalidate_artifacts();
        }
    }
    if let Some(error) = &mut app.session.error_payload {
        *error = clean(error, None);
        if app.session.last_error.is_some() {
            app.session.last_error = Some(error.text.to_string());
        }
    }
    // F7 can be opened before the first frame after a replay. Rebuild that
    // generated details pane from the cleaned records, not its earlier string.
    if app
        .transient
        .as_deref()
        .is_some_and(|text| text.starts_with("Status details\n"))
    {
        let identity = app
            .session_id
            .as_ref()
            .map(|id| format!("Session: {id}\n"))
            .unwrap_or_default();
        app.transient = Some(format!(
            "Status details\n{identity}{}\n{}\nEsc: close; keep saved work.",
            app.session.provider_limit_details(),
            app.session.contest_call_details()
        ));
    }
}

/// The status strip has three rows. Keep cause, charge and safe controls visible
/// together; F7 retains the complete labelled explanation.
pub fn compact(error: &ErrorPayload, width: u16) -> Vec<String> {
    let cause = error
        .text
        .as_str()
        .lines()
        .next()
        .unwrap_or("The operation failed.");
    let charge = if error.text.as_str().contains("no new provider charge")
        || error
            .text
            .as_str()
            .contains("no provider charge is possible")
    {
        "No new model charge for this operation; earlier work may have charges."
    } else {
        "Cost unknown: started calls may remain billable."
    };
    [
        cause,
        charge,
        "F7 Recommended: evidence and usage · Esc dismiss",
    ]
    .into_iter()
    .map(|line| crate::widgets::menu::compact_text(line, usize::from(width)))
    .collect()
}
