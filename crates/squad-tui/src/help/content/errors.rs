use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static Error: HelpTopic = HelpTopic {
    id: "error",
    title: "Errors and recovery",
    summary: "Read the diagnostic before retrying. Only failed ordinary replies that have not been retried offer t; cancelled replies: send again (with composer focus, at the top line and suggestions closed, Up recalls it); contest work: wait while it runs, or rerun after it ends; /help lists recovery topics.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        (
            super::super::bindings::hint(super::super::bindings::Action::Focus).0,
            "Outside recovery choices: focus transcript",
        ),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &[
        "401/403: key wrong or revoked; run squad doctor. Check OPENROUTER_API_KEY in the selected --env-file (default .env) or environment.",
        "429: rate limited; wait for any provider retry-after detail before retrying.",
        "5xx or network: temporary provider problem; retry or ask another member.",
        "Daily spending limit: raise SQUAD_DAILY_MAX_USD and restart, or wait for tomorrow's reset.",
        "Malformed contest output: wait while remaining work runs; rerun the contest command after it ends.",
        "Pending is a held cost reserve. Unknown counts calls whose final cost has not arrived; accounting settles later. Esc dismisses the accounting notice after current errors and other overlays.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};

#[allow(non_upper_case_globals)]
pub static Retry: HelpTopic = HelpTopic {
    id: "retry",
    title: "Retry a failed reply",
    summary: "Press F6, then Up/Down to the failed ordinary reply, then t to retry it once. A cancelled reply must be sent again; a failed contest must be rerun from its mode example.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Focus),
        super::super::bindings::hint(super::super::bindings::Action::Up),
        super::super::bindings::hint(super::super::bindings::Action::Down),
        super::super::bindings::hint(super::super::bindings::Action::Retry),
    ],
    commands: &[("/help error", "Find the cause and fix before retrying")],
    tips: &[
        "Only a failed, ordinary, non-superseded reply is retryable. A retry that already replaced the reply cannot be repeated on that original.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Error, HelpContext::Transcript],
};
