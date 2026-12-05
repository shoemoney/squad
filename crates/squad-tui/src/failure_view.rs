//! Clean the terminal read model on replay as well as on live delivery.
//! The durable log and recovery authority are never rewritten by rendering.
use squad_protocol::{EnvelopePayload, ErrorPayload, EventId};

fn clean(error: &ErrorPayload, reference: Option<EventId>) -> ErrorPayload {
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
    let mut updates = Vec::new();
    for (index, event) in app.session.snapshot.events.iter().enumerate() {
        let error = match &event.content {
            EnvelopePayload::Error(error) => Some(error),
            EnvelopePayload::WorkState(work) => work.error.as_ref(),
            _ => None,
        };
        if let Some(error) = error {
            let public = clean(error, Some(event.base.id));
            if *error != public {
                updates.push((index, public));
            }
        }
    }
    for (index, public) in updates {
        // Patch the view in place. Replaying the whole session here would erase
        // sibling streams that have not committed their final answer yet.
        let retry_hint = match &app.session.snapshot.events[index].content {
            EnvelopePayload::WorkState(work) if app.session.can_retry(work.work_id) => {
                Some(app.session.retry_next_action(work.work_id))
            }
            _ => None,
        };
        match &mut app.session.snapshot.events[index].content {
            EnvelopePayload::Error(error) => *error = public,
            EnvelopePayload::WorkState(work) => {
                for contest in app.session.contests.values_mut() {
                    if let Some(card) = contest.work.get_mut(&work.work_id) {
                        card.error = Some(public.text.to_string());
                    }
                }
                if let Some(case) = work.case_id.and_then(|id| app.session.cases.get_mut(&id)) {
                    case.failure = Some(public.text.to_string());
                }
                let mut changed = Vec::new();
                for card in app
                    .session
                    .transcript
                    .cards
                    .values_mut()
                    .filter(|card| card.work_id == Some(work.work_id))
                {
                    if let Some((body, _)) = card.text.split_once("\n\nError: ") {
                        card.text = format!("{body}\n\nError: {}", public.text);
                        if let Some(hint) = retry_hint {
                            card.text.push_str("\nOptional retry (may cost money): ");
                            card.text.push_str(hint);
                        }
                        changed.push(card.id);
                    }
                }
                for id in changed {
                    app.session.transcript.publish(id);
                }
                work.error = Some(public);
            }
            _ => unreachable!(),
        }
        app.composed.invalidate_artifacts();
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
