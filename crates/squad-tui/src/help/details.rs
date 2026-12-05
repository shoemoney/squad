//! Specific explanations for detail states; exhaustive matches guard new protocol variants.
use super::HelpContext;
#[derive(Clone, Debug)]
pub struct DetailHelp {
    pub id: String,
    pub wire: String,
    pub title: String,
    pub answer: &'static str,
    pub contexts: &'static [HelpContext],
}
pub fn all() -> &'static [DetailHelp] {
    static ROWS: std::sync::OnceLock<Vec<DetailHelp>> = std::sync::OnceLock::new();
    ROWS.get_or_init(build)
}
fn build() -> Vec<DetailHelp> {
    let mut rows = Vec::new();
    macro_rules! group { ($module:ident::$ty:ident, [$($ctx:ident),+], {$($variant:ident => $answer:literal),+ $(,)?}) => {{ use squad_protocol::$module::$ty; for value in [$($ty::$variant),+] { let (name, answer) = match value { $($ty::$variant => (stringify!($variant), $answer)),+ }; rows.push(DetailHelp { id: format!("detail/{}/{}", stringify!($ty), name), wire: serde_json::to_value(value).unwrap().as_str().unwrap().into(), title: super::states::words(name), answer, contexts: &[$(HelpContext::$ctx),+] }); } }}; }
    group!(blow_it_up::VectorStatus, [BlowItUp, Reports, Detail], {Killed => "The challenge disproved this attack. Review its ruling before removing the risk.",Contested => "This attack is disputed. Compare the attack, challenge and ruling before accepting its risk.",Standing => "This attack still stands after review. Patch the plan or explicitly accept the risk.",Unchallenged => "No usable challenge arrived. This is not proof that the attack is correct; inspect its evidence."});
    group!(blow_it_up::RebuttalStatus, [BlowItUp, Reports, Detail], {UnruledKept => "No usable ruling arrived. The finding was retained as unruled, rather than silently discarded. Review its evidence before patching.",Survived => "This concern survived review. Read its supporting evidence before patching or accepting the risk.",Weakened => "This challenge lost strength under review. Keep the remaining concern visible when patching."});
    group!(debate::PreflightStatus, [Confirm, Transcript, Detail], {Confirmed => "The preview was approved. Follow progress; /stop stops active work.",Cancelled => "This work was cancelled. Recall or edit the original message to start again. A cancelled reply cannot use retry.",Expired => "The preview expired before starting. Submit the draft again for a fresh preview.",Rejected => "The plan was refused. Read the specific refusal and correct it before submitting again."});
    group!(debate::ForfeitReason, [Debate, Tournament, Grill, Reports, Detail], {Timeout => "This participant missed the response deadline. Remaining work may continue. Check the final outcome before starting again.",Error => "This participant reported a problem. Read its diagnostic before choosing another model or retrying a failed ordinary reply."});
    group!(debugging::DebuggingHypothesisStatus, [Debugging, Reports, Detail], {Live => "This cause still fits the observations. Run the next proposed test and report what you observe.",Eliminated => "The observations ruled this cause out. Keep the observation as evidence; do not retest without new information."});
    group!(envelopes::FinishReason, [Transcript, Detail], {Stop => "The model finished its reply normally. Read it before quoting or asking a follow-up.",Length => "The reply reached its output limit and may be incomplete. Ask for a shorter answer or a focused continuation.",ContentFilter => "The provider filtered this reply. Rephrase the request or choose a suitable model; retrying unchanged may give the same result."});
    group!(envelopes::PresenceStatus, [Participants], {Idle => "This member is ready. Address it by name or choose it for a task.",Thinking => "This member is preparing a reply. Wait or stop the active work if it is no longer needed.",Streaming => "This member is sending its reply. Read incoming text or stop active work.",Error => "This participant reported a problem. Read its diagnostic before choosing another model or retrying a failed ordinary reply.",Offline => "This member is unavailable. Use /models or /ping to check it, or choose another member."});
    group!(envelopes::WorkStatus, [Transcript, Detail, Debug], {Queued => "This reply is queued. Wait for the result or stop it. Queued work can already be in provider execution.",Running => "This reply is in progress. Wait for the result or stop it.",Completed => "This reply completed. Read, quote or copy it. Final billing may settle later.",Failed => "This reply failed. Read its cause. Only an ordinary reply that still offers retry can be retried with t after focusing it.",Cancelled => "This work was cancelled. Recall or edit the original message to start again. A cancelled reply cannot use retry."});
    group!(free_quota::FreeQuotaReleaseReason, [FreeQuota, Transcript, Detail], {
        ProviderReset => "The provider's free allowance reset. Saved work is waiting to start again; no paid continuation was approved.",
        ManualReopen => "You reopened saved work on free models. It is waiting to start; no paid continuation was approved.",
        PaidApproval => "You approved paid continuation for this contest. Saved work is waiting to start within the approved quote and spending limits."
    });
    group!(grill::GrillPassReason, [Grill, Reports, Detail], {Pass => "The reviewer supplied no further question for this pass. Read the revised plan before continuing.",Timeout => "This participant missed the response deadline. Remaining work may continue. Check the final outcome before starting again.",Error => "This participant reported a problem. Read its diagnostic before choosing another model or retrying a failed ordinary reply."});
    group!(negative_nancy::ReasonStatus, [NegativeNancy, Reports, Detail], {FixedByRevision => "The revision addressed this reason. Check the change before treating the risk as resolved.",Survived => "This concern survived review. Read its supporting evidence before patching or accepting the risk.",NewAfterRevision => "This reason first appeared after the rewrite. Review it together with the revised plan."});
    group!(trace::TraceClaimStatus, [Trace, TraceClaim, Reports, Detail], {Supported => "The source supports this claim. Read the quotation in its original context before relying on it.",Disputed => "Sources or reviewers disagree about this claim. Compare quotations and qualify your conclusion.",Unsupported => "The supplied source does not support this claim. Remove it or supply better source material.",Unverified => "This claim has not been verified. Keep it uncertain until a source check succeeds."});
    group!(contest::QuestionReviewReason, [Confirm, Transcript, Detail], {
        Requested => "This request has a saved price review. Read the upper bound, then press Y to send or Enter or Esc to go back.",
        AboveThreshold => "The upper bound exceeds your confirmation limit. Press Y only if you want to approve this exact quote, or Enter or Esc to go back.",
        Changed => "The original quote no longer covers the request. Read the replacement price before approving, or go back and keep your draft.",
        Expired => "This quote expired before dispatch. Return to the draft and submit again for an updated quote.",
        PriceClassChange => "The request would use a different price class. Read the new bound before approving, or go back and choose another model."
    });
    group!(free_quota::FreeQuotaReleaseReason, [Detail, Transcript], {
        ManualReopen => "The saved quota pause was reopened manually. Inspect the next attempt and its price before proceeding.",
        PaidApproval => "The exact paid continuation was approved. It applies to the held work listed on that quote.",
        ProviderReset => "The provider quota reset released the hold. Wait for resumed replies or stop the remaining work."
    });
    rows
}
pub fn contains(value: &serde_json::Value, wire: &str) -> bool {
    match value {
        serde_json::Value::Array(values) => values.iter().any(|v| contains(v, wire)),
        serde_json::Value::Object(values) => values.iter().any(|(key, value)| {
            (matches!(
                key.as_str(),
                "state"
                    | "status"
                    | "rebuttalStatus"
                    | "finishReason"
                    | "forfeitReason"
                    | "reasonCode"
                    | "releaseReason"
                    | "passReason"
                    | "reason"
            ) && value.as_str() == Some(wire))
                || contains(value, wire)
        }),
        _ => false,
    }
}
pub fn reference(context: HelpContext) -> String {
    all()
        .iter()
        .filter(|row| row.contexts.contains(&context))
        .map(|row| format!("{}: {}", row.title, row.answer))
        .collect::<Vec<_>>()
        .join("\n")
}
fn selected_claim(value: &serde_json::Value, id: &str) -> Option<serde_json::Value> {
    match value {
        serde_json::Value::Object(fields)
            if fields.get("claimId").and_then(|v| v.as_str()) == Some(id)
                && fields.contains_key("status") =>
        {
            Some(value.clone())
        }
        serde_json::Value::Object(fields) => {
            fields.values().find_map(|value| selected_claim(value, id))
        }
        serde_json::Value::Array(values) => {
            values.iter().find_map(|value| selected_claim(value, id))
        }
        _ => None,
    }
}

pub fn current(app: &crate::app::App, context: HelpContext) -> String {
    let value = if context == HelpContext::TraceClaim {
        app.session
            .contests
            .values()
            .next_back()
            .and_then(|contest| {
                let view = &contest.trace;
                let state = view.state.as_ref()?;
                let id = view.selected_claim.as_deref()?;
                view.artifacts
                    .values()
                    .filter(|artifact| artifact.contest_id == state.contest_id)
                    .filter_map(|artifact| artifact.body.as_ref())
                    .find_map(|body| selected_claim(body, id))
            })
    } else if context == HelpContext::Participants {
        app.session
            .snapshot
            .participants
            .get(app.composed.participants.focused)
            .and_then(|p| serde_json::to_value(p).ok())
    } else if let Some(event) = app
        .msg_focus
        .and_then(|id| app.session.snapshot.events.iter().find(|e| e.base.id == id))
    {
        serde_json::to_value(&event.content).ok()
    } else {
        None
    };
    let Some(value) = value else {
        return if context == HelpContext::TraceClaim {
            "The selected claim has no retained evidence. F9 selects another claim when available; /help trace shows how to start a source check. Esc closes help; Ctrl+C exits.".into()
        } else {
            String::new()
        };
    };
    all()
        .iter()
        .filter(|row| row.contexts.contains(&context) && contains(&value, &row.wire))
        .map(|row| format!("{}: {}", row.title, row.answer))
        .collect::<Vec<_>>()
        .join("\n")
}
