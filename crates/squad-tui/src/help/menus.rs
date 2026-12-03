//! Plain names for the actions offered by the live result menus.
use crate::now_what::Action;
pub const ACTIONS: &[Action] = &[
    Action::Read,
    Action::ErrorDetails,
    Action::BlowUp,
    Action::Nancy,
    Action::Grill,
    Action::Patch,
    Action::Forge,
    Action::Prd,
    Action::Rematch,
    Action::Ask,
    Action::Models,
    Action::ChangeJudge,
    Action::CheckKey,
    Action::Save,
    Action::Leave,
    Action::Back,
    Action::WithoutSmallest,
    Action::UseSummary,
    Action::FreshChain,
    Action::ChainFolder,
    Action::EditPlan,
];
pub fn action_label(action: Action) -> &'static str {
    match action {
        Action::Read => "Read the result",
        Action::ErrorDetails => "Read the full error and recovery instructions",
        Action::BlowUp => "Attack the plan",
        Action::Nancy => "Run Negative Nancy",
        Action::Grill => "Cross-examine the plan",
        Action::Patch => "Patch the surviving findings",
        Action::Forge => "Combine the final plans",
        Action::Prd => "Write or revise the PRD",
        Action::Rematch => "Run a rematch",
        Action::Ask => "Ask the champion",
        Action::Models => "Choose different models",
        Action::ChangeJudge => "Change only the PRD judge; keep the room members and saved trees",
        Action::CheckKey => "Check or replace the key",
        Action::Save => "Save the result",
        Action::Leave => "Leave the result",
        Action::Back => "Back to result options",
        Action::WithoutSmallest => "Use fewer participants",
        Action::UseSummary => "Use a shorter summary",
        Action::FreshChain => "Start a new plan chain",
        Action::ChainFolder => "Choose the plan folder",
        Action::EditPlan => "Edit the plan or question before retrying",
    }
}
pub fn reference() -> String {
    format!(
        "Possible result options (only offered choices work in your menu):\n{}",
        ACTIONS
            .iter()
            .map(|action| action_label(*action))
            .collect::<Vec<_>>()
            .join("\n")
    )
}
