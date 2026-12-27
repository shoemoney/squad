//! Tool arguments. Field names are the wire names (snake_case); results use camelCase.
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

/// A dollar amount as a JSON number or a decimal string.
fn amount<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    match Option::<serde_json::Value>::deserialize(d)? {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::Number(n)) => Ok(n.as_f64()),
        Some(serde_json::Value::String(s)) => s
            .trim()
            .parse::<f64>()
            .map(Some)
            .map_err(|_| serde::de::Error::custom("max_usd must be a decimal amount")),
        Some(_) => Err(serde::de::Error::custom("max_usd must be a decimal amount")),
    }
}

/// What a start call does when a model's context window cannot hold the code pack.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FitChoice {
    /// Swap in models whose window holds the pack (the problem and the swap are in `squad_quote`).
    Swap,
    /// Leave the tests out of the pack and price again.
    NoTests,
    /// Refuse with a clear error (default).
    #[default]
    Fail,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PlanIdeaArgs {
    /// What to plan, exactly as you would type it in the TUI.
    #[schemars(with = "String", required)]
    pub idea: Option<String>,
    /// Have every writer attack the Ultimate PRD, then rule and write v2 (default true).
    pub blow_it_up: Option<bool>,
    /// Hard ceiling in USD for the complete worst case. Omit it to get a quote only.
    #[serde(default, deserialize_with = "amount")]
    #[schemars(with = "Option<f64>")]
    pub max_usd: Option<f64>,
    /// Spend configured local plan quota for this call (requires stdio --allow-cli; a start also needs max_usd).
    pub use_cli_seats: Option<bool>,
    /// Consent to priced OpenRouter fallback if a CLI seat fails (default false).
    pub allow_openrouter_fallback: Option<bool>,
    /// A stable id (for example a UUID) so a retry never starts a second run.
    pub request_id: Option<String>,
    /// A receiptId from squad_quote for these exact arguments (optional; one use).
    pub receipt_id: Option<String>,
    /// Hold the call open, sending progress notifications, until the run ends (default false).
    pub wait: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PlanFeatureArgs {
    /// The repository folder (inside the server's allowed paths).
    #[schemars(with = "String", required)]
    pub repo_path: Option<String>,
    /// The feature to plan, in plain words.
    #[schemars(with = "String", required)]
    pub feature: Option<String>,
    /// Optional repo-relative files or folders; only their code is sent. Tests elsewhere are listed by path and test name.
    pub focus: Option<Vec<String>>,
    /// Offer the writers the newest earlier code review of this repo as context (default false).
    pub include_review: Option<bool>,
    /// Attack and rule on the result (default true).
    pub blow_it_up: Option<bool>,
    /// What to do when a model's window cannot hold the pack: "swap", "no_tests" or "fail" (default).
    pub fit: Option<FitChoice>,
    #[serde(default, deserialize_with = "amount")]
    #[schemars(with = "Option<f64>")]
    pub max_usd: Option<f64>,
    /// Spend configured local plan quota for this call (requires stdio --allow-cli; a start also needs max_usd).
    pub use_cli_seats: Option<bool>,
    /// Consent to priced OpenRouter fallback if a CLI seat fails (default false).
    pub allow_openrouter_fallback: Option<bool>,
    pub request_id: Option<String>,
    pub receipt_id: Option<String>,
    pub wait: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CodeReviewArgs {
    /// The repository folder (inside the server's allowed paths).
    #[schemars(with = "String", required)]
    pub repo_path: Option<String>,
    /// Optional repo-relative files or folders; only their code is sent. Tests elsewhere are listed by path and test name.
    pub focus: Option<Vec<String>>,
    /// Check the merged review against the code (default true).
    pub blow_it_up: Option<bool>,
    /// What to do when a model's window cannot hold the pack: "swap", "no_tests" or "fail" (default).
    pub fit: Option<FitChoice>,
    #[serde(default, deserialize_with = "amount")]
    #[schemars(with = "Option<f64>")]
    pub max_usd: Option<f64>,
    /// Spend configured local plan quota for this call (requires stdio --allow-cli; a start also needs max_usd).
    pub use_cli_seats: Option<bool>,
    /// Consent to priced OpenRouter fallback if a CLI seat fails (default false).
    pub allow_openrouter_fallback: Option<bool>,
    pub request_id: Option<String>,
    pub receipt_id: Option<String>,
    pub wait: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DesignReviewArgs {
    /// The page to review: an http or https address, or localhost (for example `localhost:3000`).
    #[schemars(with = "String", required)]
    pub url: Option<String>,
    /// Optional repository folder (inside the server's allowed paths); findings then cite `path:line`.
    pub repo_path: Option<String>,
    /// Check the merged review against the screenshots (default true).
    pub blow_it_up: Option<bool>,
    /// What to do when a model cannot take the screenshots or its window cannot hold the pack: "swap" or "fail" (default).
    pub fit: Option<FitChoice>,
    #[serde(default, deserialize_with = "amount")]
    #[schemars(with = "Option<f64>")]
    pub max_usd: Option<f64>,
    /// Spend configured local plan quota for this call (requires stdio --allow-cli; a start also needs max_usd).
    pub use_cli_seats: Option<bool>,
    /// Consent to priced OpenRouter fallback if a CLI seat fails (default false).
    pub allow_openrouter_fallback: Option<bool>,
    pub request_id: Option<String>,
    pub receipt_id: Option<String>,
    pub wait: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DebateArgs {
    /// The question to argue. "X or Y" gives each side one option; otherwise A argues for, B against.
    #[schemars(with = "String", required)]
    pub question: Option<String>,
    /// Model for Debater A (default: the TUI's default, or SQUAD_DEBATE_MODEL_A).
    pub model_a: Option<String>,
    /// Model for Debater B.
    pub model_b: Option<String>,
    /// Model that judges.
    pub judge: Option<String>,
    /// Rounds, 1 to 10 (default 3, or SQUAD_DEBATE_ROUNDS).
    pub rounds: Option<u32>,
    /// Have the Squad Leader write a summary after the ruling (default true).
    pub summarize: Option<bool>,
    #[serde(default, deserialize_with = "amount")]
    #[schemars(with = "Option<f64>")]
    pub max_usd: Option<f64>,
    /// Spend configured local plan quota for this call (requires stdio --allow-cli; a start also needs max_usd).
    pub use_cli_seats: Option<bool>,
    /// Consent to priced OpenRouter fallback if a CLI seat fails (default false).
    pub allow_openrouter_fallback: Option<bool>,
    pub request_id: Option<String>,
    pub receipt_id: Option<String>,
    pub wait: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QuoteArgs {
    /// Which tool to price: squad_plan_idea, squad_plan_feature, squad_code_review, squad_design_review or squad_debate.
    pub tool: String,
    /// That tool's arguments (max_usd is optional here; it only changes `wouldStart`, plan seats are priced without it).
    pub args: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunArgs {
    /// The runId a start call returned.
    pub run_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StatusArgs {
    /// The runId a start call returned.
    pub run_id: String,
    /// Keep the call open until the run ends, for at most this many seconds (0 to 600; default 0 answers at once).
    pub wait_seconds: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ResultArgs {
    /// The runId a start call returned.
    pub run_id: String,
    /// Return long texts whole instead of cutting them (default false).
    pub full_text: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EmptyArgs {}
