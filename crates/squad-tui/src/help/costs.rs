//! Historical observations, never a quote for the current roster.
//! Every numeric observation is checked against docs/costs.md.
use super::HelpContext;
use squad_protocol::human_money::{Rounding as MoneyRounding, usd as human_usd};

/// A historical paid run from docs/costs.md, or no measurement.
pub fn paid_observation(context: HelpContext) -> Option<&'static str> {
    use HelpContext::*;
    match context {
        Debate => Some("$2.778–$2.845"),
        Tournament => Some("$1.707–$1.784"),
        Grill => Some("$0.897–$0.971"),
        Census => Some("$2.243–$2.418"),
        Crosscheck => Some("$2.516–$2.542"),
        Survey => Some("$1.500–$1.715"),
        Probe => Some("$0.854–$0.961"),
        Forge => Some("$0.441333"),
        Forecast => Some("$0.471815"),
        Decide => Some("$0.443567"),
        Negotiate => Some("$2.022003"),
        BlowItUp => Some("$1.765600"),
        Readback => Some("$0.420513"),
        Debugging => Some("$1.357046"),
        Trace => Some("$0.356130"),
        Rank => Some("$0.155734"),
        Tune => Some("$0.552148"),
        BassAckwardsPrd => Some("$2.146136"),
        _ => None,
    }
}

pub fn is_mode(context: HelpContext) -> bool {
    squad_protocol::parser::Verb::from_name(super::topic(context).id).is_some()
}

pub fn reference(context: HelpContext) -> String {
    if !is_mode(context) {
        return String::new();
    }
    let paid = paid_observation(context).map_or_else(
        || "Paid models: no measured total in the cost study.".to_owned(),
        |amount| {
            // Preserve paid_observation's exact study data; normalize only the
            // controlled USD endpoints as they become human reference text.
            let amount = amount
                .split('–')
                .map(|endpoint| {
                    endpoint
                        .strip_prefix('$')
                        .and_then(|number| number.parse::<f64>().ok())
                        .map_or_else(
                            || endpoint.to_owned(),
                            |number| human_usd(number, MoneyRounding::Nearest),
                        )
                })
                .collect::<Vec<_>>()
                .join("–");
            format!("Paid models: historical six-member study {amount} per run (cost study).")
        },
    );
    format!(
        "Cost before you start\n{paid}\nFree models: no measured run totals in that study. A paid judge or rewriter can still add cost.\nThese are historical observations, not current prices or limits. Review the current model and cost preview before approving.\nExpected cost is a forecast; the upper bound includes retries. The session limit still applies after approval.\nIf this went wrong\nKeep your draft. Read the refusal before changing participants or models. Wait while other work runs; after a failed contest, start again from its example. Reply retry does not restart a contest.\nRelated: /help error · /help participants · /help commands"
    )
}
