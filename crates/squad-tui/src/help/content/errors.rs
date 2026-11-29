use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static Error: HelpTopic = HelpTopic {
    id: "error",
    title: "Errors and recovery",
    summary: "Read the diagnostic before retrying. Failed reply work can be selected and retried with t; /help lists recovery topics.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
