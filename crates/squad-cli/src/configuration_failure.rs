//! Public configuration facts selected by the typed validation variant.
use squad_protocol::config::ConfigError;
#[derive(Clone, Debug)]
pub struct ConfigurationFailure {
    phrase: &'static str,
    variable: Option<String>,
    numeric_value: Option<String>,
}
impl ConfigurationFailure {
    pub fn from_error(
        error: &ConfigError,
        environment: &squad_protocol::config::EffectiveEnvironment,
    ) -> Self {
        use ConfigError::*;
        let (phrase, variable): (&'static str, Option<&str>) = match error {
            MissingHome => (
                "Cannot resolve data directory without HOME; set SQUAD_DATA_DIR or --data-dir.",
                Some("SQUAD_DATA_DIR"),
            ),
            MissingApiKey => (
                "No OpenRouter key is configured. OPENROUTER_API_KEY is required. Run squad setup (recommended). Get a key: https://openrouter.ai/keys.",
                None,
            ),
            InvalidApiKey => (
                "OPENROUTER_API_KEY has an invalid format. Replace it with your key using squad setup.",
                None,
            ),
            Rounds => (
                "SQUAD_ROUNDS must be an integer from 1 to 20.",
                Some("SQUAD_ROUNDS"),
            ),
            MemberCount => (
                "Configure 1 to 12 members with SQUAD_MODEL_<NICK>.",
                Some("SQUAD_MODEL_"),
            ),
            EmptyUserName => ("SQUAD_USER_NAME must be nonempty.", Some("SQUAD_USER_NAME")),
            DailyMax => (
                "SQUAD_DAILY_MAX_USD must be a nonnegative finite number.",
                Some("SQUAD_DAILY_MAX_USD"),
            ),
            OrdinaryConfirm => (
                "SQUAD_CONFIRM_USD must be a nonnegative finite amount in USD.",
                Some("SQUAD_CONFIRM_USD"),
            ),
            DebateConfirm => (
                "SQUAD_DEBATE_CONFIRM_USD must be a nonnegative finite number.",
                Some("SQUAD_DEBATE_CONFIRM_USD"),
            ),
            Ping => (
                "SQUAD_PING must be on, off, or force; SQUAD_PING_CACHE_TTL_SECONDS must be nonnegative and SQUAD_PING_TIMEOUT_SECONDS must be 1 to 60.",
                Some("SQUAD_PING"),
            ),
            AliasCacheTtl => (
                "SQUAD_ALIAS_CACHE_TTL_SECONDS must be a nonnegative integer.",
                Some("SQUAD_ALIAS_CACHE_TTL_SECONDS"),
            ),
            LogLevel => (
                "SQUAD_LOG_LEVEL must be trace, debug, info, warn, error, or off.",
                Some("SQUAD_LOG_LEVEL"),
            ),
            Banners => (
                "SQUAD_BANNERS must be on, compact, or off.",
                Some("SQUAD_BANNERS"),
            ),
            Tips => ("SQUAD_TIPS must be on or off.", Some("SQUAD_TIPS")),
            Effects => ("SQUAD_FX must be full, lite, or off.", Some("SQUAD_FX")),
            NegotiateRounds => (
                "SQUAD_NEGOTIATE_ROUNDS must be an integer from 1 to 6.",
                Some("SQUAD_NEGOTIATE_ROUNDS"),
            ),
            ReadbackRounds => (
                "SQUAD_READBACK_ROUNDS must be an integer from 1 to 4.",
                Some("SQUAD_READBACK_ROUNDS"),
            ),
            DebugRounds => (
                "SQUAD_DEBUG_ROUNDS must be an integer from 1 to 6.",
                Some("SQUAD_DEBUG_ROUNDS"),
            ),
            PrdHumanReview => (
                "SQUAD_PRD_HUMAN_REVIEW must be 0 or 1.",
                Some("SQUAD_PRD_HUMAN_REVIEW"),
            ),
            TuneGenerations => (
                "SQUAD_TUNE_GENERATIONS must be an integer from 1 to 6.",
                Some("SQUAD_TUNE_GENERATIONS"),
            ),
            CensusPasses => (
                "SQUAD_CENSUS_PASSES must be an integer from 1 to 5.",
                Some("SQUAD_CENSUS_PASSES"),
            ),
            GrillRounds => (
                "SQUAD_GRILL_ROUNDS must be an integer from 1 to 10.",
                Some("SQUAD_GRILL_ROUNDS"),
            ),
            EnvironmentFileNotFound(_) => (
                "Environment file not found. Choose a readable --env-file or use /dev/null for process-only settings.",
                None,
            ),
            EnvironmentFileUnreadable(_) => (
                "Cannot read environment file. Choose a readable --env-file.",
                None,
            ),
            EnvironmentFileSyntax { .. } => (
                "Invalid environment file syntax. Repair the selected file or choose --env-file /dev/null.",
                None,
            ),
            NonUtf8Environment(_) => (
                "A supported environment variable must contain valid UTF-8.",
                None,
            ),
            InvalidNick { .. } | ReservedNick { .. } | DuplicateNick(_) => (
                "Invalid member nick: use lowercase letters and digits; names must be unique and not reserved.",
                None,
            ),
            EmptyModel(_) | UnknownModel { .. } => (
                "A configured model must contain a known OpenRouter model slug.",
                None,
            ),
            UnconfiguredMember { .. }
            | InvalidFallback(_)
            | MissingFallback(_)
            | DuplicateFallback(_) => (
                "SQUAD_JUDGE_FALLBACKS must refer to distinct configured members.",
                Some("SQUAD_JUDGE_FALLBACKS"),
            ),
            WordLimit(variable) => (
                "must be a positive integer.",
                match variable.as_str() {
                    "SQUAD_ROOM_WORDS" => Some("SQUAD_ROOM_WORDS"),
                    "SQUAD_TURN_WORDS" => Some("SQUAD_TURN_WORDS"),
                    "SQUAD_FINAL_TURN_WORDS" => Some("SQUAD_FINAL_TURN_WORDS"),
                    "SQUAD_PLAN_WORDS" => Some("SQUAD_PLAN_WORDS"),
                    _ => None,
                },
            ),
            ReasoningEffort(variable) => (
                "must be low, medium, or high.",
                (environment.source(variable) != squad_protocol::config::VariableSource::Default)
                    .then_some(variable.as_str()),
            ),
            EmptyPath(_) => (
                "A configured path must be nonempty. Set --data-dir or --env-file explicitly.",
                None,
            ),
            DataDirectoryNotWritable(_) => (
                "Data directory is not writable. Choose --data-dir <writable-directory>.",
                None,
            ),
        };
        let variable = variable
            .filter(|v| {
                v.len() <= 100
                    && v.starts_with("SQUAD_")
                    && v.bytes()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
            })
            .map(str::to_owned);
        let numeric_value = variable
            .as_deref()
            .and_then(std::env::var_os)
            .and_then(|v| v.into_string().ok())
            .filter(|v| {
                !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || "-+.".contains(c))
            });
        Self {
            phrase,
            variable,
            numeric_value,
        }
    }
    pub fn report(&self) -> String {
        let mut text = if self.phrase.starts_with("must ") {
            format!(
                "{} {}",
                self.variable.as_deref().unwrap_or("Configuration value"),
                self.phrase
            )
        } else {
            self.phrase.into()
        };
        if let Some(value) = &self.numeric_value {
            text.push_str(&format!(" Supplied value: {value}."));
        }
        if let Some(variable) = &self.variable {
            text.push_str(&format!("\nFix: correct {variable} or unset {variable}; inspect accepted values: squad doctor --env."));
        } else {
            text.push_str("\nFix: review configuration (recommended): squad doctor --env; run squad setup to repair credentials; or cancel without starting work.");
        }
        text
    }
}
