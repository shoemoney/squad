//! Plain-language explanations for every CLI error exit.
//!
//! Each failure explains what happened and gives a concrete command or setting.
//! Rich labelled choices are preserved; other failures receive a `Fix:` line.
//! Raw debug formatting is removed. The fallback fix table is
//! an exhaustive `match`, so a new `ErrorCode` cannot compile without a fix.
use squad_protocol::ErrorCode;

const CATALOG_PREFIX: &str = "MODEL_RESOLUTION_FAILED catalog:";

/// Stable process exit categories; runtime/member failures retain exit 1.
pub fn exit_code(code: ErrorCode) -> u8 {
    use ErrorCode::*;
    match code {
        INVALID_COMMAND | INVALID_REFERENCE | RECIPIENT_REQUIRED | UNKNOWN_RECIPIENT => 2,
        DAILY_MAX_REACHED | COST_UNKNOWN => 6,
        COST_EXCEEDED_APPROVAL => 8,
        WORK_CANCELLED => 130,
        CONFIG_INVALID | CREDENTIALS_MISSING => 3,
        DATA_DIR_NOT_WRITABLE | STORAGE_LIMIT | ROOM_NOT_FOUND | SESSION_NOT_FOUND => 4,
        UNAVAILABLE
        | NOT_READY
        | MODEL_CATALOG_UNAVAILABLE
        | PROVIDER_NETWORK_ERROR
        | PROVIDER_TIMEOUT
        | PROVIDER_ERROR
        | RATE_LIMITED => 5,
        _ => 1,
    }
}

/// Stable machine categories for CLI errors.
#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MachineCause {
    OperationFailed,
    Usage,
    Configuration,
    Storage,
    Unavailable,
    Budget,
    FreeQuotaExhausted,
    ApprovalRequired,
    Cancelled,
}

impl MachineCause {
    pub fn from_exit(exit: u8) -> Self {
        match exit {
            2 => Self::Usage,
            3 => Self::Configuration,
            4 => Self::Storage,
            5 => Self::Unavailable,
            6 => Self::Budget,
            7 => Self::FreeQuotaExhausted,
            8 => Self::ApprovalRequired,
            130 => Self::Cancelled,
            _ => Self::OperationFailed,
        }
    }
}
pub fn machine_cause(code: ErrorCode) -> MachineCause {
    MachineCause::from_exit(exit_code(code))
}

/// The one concrete next step for an error code.
pub fn fix(code: ErrorCode) -> String {
    use ErrorCode::*;
    match code {
        INVALID_ENVELOPE | UNSUPPORTED_VERSION => {
            "update squad and any MCP client to the same version, then retry.".into()
        }
        NOT_READY => "wait a few seconds and retry; squad doctor shows what is not ready.".into(),
        INVALID_COMMAND | COMMAND_NOT_IMPLEMENTED => {
            "run squad --help for supported commands, or open the room and press F1.".into()
        }
        RECIPIENT_REQUIRED | UNKNOWN_RECIPIENT => {
            "start the message with @all or a member name, for example squad send '@all hello'; squad models lists the members.".into()
        }
        MESSAGE_TOO_LARGE => "shorten the message, or put the long text in a file you quote.".into(),
        INVALID_REFERENCE | JUDGE_QUOTE_REQUIRED => {
            "quote a committed reply by its sequence number, for example squad send '@judge verdict' --quote 12; squad export room lists the sequences.".into()
        }
        ROOM_NOT_FOUND | SESSION_NOT_FOUND => {
            "run squad sessions to list your sessions, then squad -r <session-id>; a bare squad starts a new one.".into()
        }
        ROOM_CLEARED => "run squad -r <session-id> to reopen the session, or squad to start a new one.".into(),
        PRODUCER_FORBIDDEN => "run the command from the Squad that owns the session, or start a new one with squad.".into(),
        IDEMPOTENCY_CONFLICT => "send the message again as a new request.".into(),
        CURSOR_EXPIRED | CURSOR_INVALID => {
            "start again from the beginning; squad export room reads the whole session.".into()
        }
        CONFIG_INVALID => {
            "run squad doctor to find the setting, and squad doctor --env to list what is accepted.".into()
        }
        CREDENTIALS_MISSING => {
            "set OPENROUTER_API_KEY (get a key at https://openrouter.ai/keys), then run squad doctor.".into()
        }
        MODEL_CATALOG_UNAVAILABLE => {
            "retry when the catalog is reachable; squad doctor --online checks connectivity and your key.".into()
        }
        MODEL_UNAVAILABLE => {
            "choose another model in SQUAD_MODEL_<NICK> or SQUAD_JUDGE_MODEL; squad models shows what resolved.".into()
        }
        MODEL_PARAMETER_UNSUPPORTED => {
            "remove SQUAD_REASONING_EFFORT or pick a model that supports it; squad models shows the roster.".into()
        }
        AGENT_QUEUE_FULL => "wait for the running replies to finish, then send again.".into(),
        CONTEXT_TOO_LARGE => {
            "start a new session with squad, or lower SQUAD_ROOM_WORDS and SQUAD_TURN_WORDS.".into()
        }
        PROVIDER_TIMEOUT | PROVIDER_NETWORK_ERROR => {
            "check your connection with squad doctor --online, then retry.".into()
        }
        PROVIDER_ERROR => {
            "follow the provider retry time, or switch the model in SQUAD_MODEL_<NICK>; squad doctor --online checks your key.".into()
        }
        RATE_LIMITED => "follow the provider retry time before retrying, or switch the model in SQUAD_MODEL_<NICK>.".into(),
        DEBATE_SOURCE_MISSING | DEBATE_TOPIC_MISMATCH | DEBATE_BUSY | DEBATE_NOT_FOUND
        | DEBATE_PLAN_EXPIRED | DEBATE_PLAN_STALE | CONTEST_BUSY | CONTEST_NOT_FOUND
        | CONTEST_PLAN_EXPIRED | CONTEST_PLAN_STALE | CONTEST_PICK_INVALID
        | CONTEST_NOT_ENOUGH_ANSWERS | TOURNAMENT_ENTRANTS_REQUIRED | GRILL_SOURCE_MISSING
        | GRILL_PARTICIPANTS_REQUIRED | CENSUS_SOURCE_MISSING | CENSUS_PARTICIPANTS_REQUIRED
        | CROSSCHECK_SOURCE_MISSING | CROSSCHECK_PARTICIPANTS_REQUIRED
        | CROSSCHECK_ASSIGNMENT_INVALID | CROSSCHECK_ACCEPTANCE_STALE | SURVEY_SOURCE_MISSING
        | SURVEY_PARTICIPANTS_REQUIRED | PROBE_INPUT_REQUIRED | PROBE_PARTICIPANTS_REQUIRED => {
            squad_tui::help::recovery::repair(code).into()
        }
        INVALID_STATE_TRANSITION | STALE_WORK_ATTEMPT => {
            "wait for the current contest to finish or stop it, then retry.".into()
        }
        WORK_CANCELLED => {
            "you declined or interrupted this work; nothing more runs until you resume. Reopen it with squad -r <id>, then continue with squad run plan.".into()
        }
        JUDGE_INVALID_VERDICT | JUDGE_INVALID_RANKING | JUDGE_INVALID_MODE_OUTPUT
        | MODE_INVALID_OUTPUT => {
            "run the contest again, or choose a different judge in SQUAD_JUDGE_MODEL.".into()
        }
        CASE_NOT_FOUND | CASE_REFERENCE_AMBIGUOUS => {
            "name the case more exactly; squad export room lists what exists.".into()
        }
        REGEN_NOT_ALLOWED => "send a new message instead of regenerating this reply.".into(),
        NOTHING_TO_STOP => "nothing is running; send a message to start work.".into(),
        COST_EXCEEDED_APPROVAL => "re-run with --yes --max-usd <cap covering the shown worst case>, or approve the quote in a terminal.".into(),
        COST_UNKNOWN => {
            "wait for pending receipts to settle, or choose models with published prices; raising the daily cap does not fix missing prices.".into()
        }
        DAILY_MAX_REACHED => {
            "the request was not sent. Raise the limit with --max-usd on squad send or squad run plan, or set SQUAD_DAILY_MAX_USD before starting squad; the limit is tracked per session and resets each local calendar day. squad doctor shows spend.".into()
        }
        STORAGE_LIMIT => {
            "export what you need with squad export room -o transcript.md, then delete old sessions you no longer want.".into()
        }
        DATA_DIR_NOT_WRITABLE => {
            "choose a writable folder with squad --data-dir <writable-directory>, or fix the folder's owner and permissions.".into()
        }
        UNAVAILABLE => {
            "close any other Squad using this session, or start a new one with squad; squad doctor shows what is busy.".into()
        }
        INTERNAL_ERROR => "rerun the command; if it repeats, run squad doctor and keep its output.".into(),
    }
}

/// Fixes for the CLI's own fixed messages, checked before the per-code table.
/// Each entry is (message prefix, fix); the first match wins.
pub const MESSAGE_FIXES: &[(&str, &str)] = &[
    (
        "Non-loopback HTTP requires",
        "use a loopback --http address, or set an HTTPS --public-url behind your TLS proxy and explicitly pass --allow-remote.",
    ),
    (
        "MCP public URL",
        "set --public-url to the client-facing HTTPS /mcp URL with a hostname.",
    ),
    (
        "missing MCP public URL hostname",
        "set --public-url to an HTTPS /mcp URL with a hostname.",
    ),
    (
        "MCP OAuth",
        "check --oauth-issuer is the HTTPS issuer; verify its discovery metadata, audience, subject and signing keys.",
    ),
    (
        "could not create MCP OAuth",
        "check system TLS certificates and the --oauth-issuer URL, then restart squad mcp.",
    ),
    (
        "could not fetch MCP OAuth",
        "check the issuer URL, connectivity and its discovery metadata/signing keys, then restart squad mcp.",
    ),
    (
        "could not fetch MCP OIDC",
        "check the issuer URL and connectivity to its discovery metadata, then restart squad mcp.",
    ),
    (
        "invalid MCP OAuth",
        "check the issuer discovery metadata and supported RS256/ES256 signing keys.",
    ),
    (
        "MCP shutdown timed out",
        "restart the MCP client and server; accepted work is recovered on the next open.",
    ),
    (
        "Cannot resolve working directory",
        "change into a folder that still exists (cd ~), then run squad again.",
    ),
    (
        "Cannot start async runtime",
        "close other programs to free memory and threads, then run squad again.",
    ),
    (
        "Terminal application failed",
        "run squad in a real terminal window at least 80x24; squad doctor checks the terminal.",
    ),
    (
        "Could not read model cache",
        "run squad doctor; if the session database is damaged, restore squad.db from a backup or start a new session with squad.",
    ),
    (
        "Could not write export:",
        "choose a folder you can write to, for example squad export room -o transcript.md.",
    ),
    (
        "Could not write export output",
        "check that the output is still open and the disk is not full, or write a file with squad export room -o transcript.md.",
    ),
    (
        "contest export requires an ID",
        "add the contest ID, for example squad export debate <contest-id>; squad export room needs none.",
    ),
    (
        "--bus-log is not supported in MCP mode",
        "drop --bus-log, or use it with squad or squad send instead.",
    ),
    (
        "could not bind MCP HTTP listener",
        "pick a free loopback address, for example squad mcp --http 127.0.0.1:8790 --token-file <file>.",
    ),
    (
        "could not read MCP HTTP listener address",
        "pick a free loopback address, for example squad mcp --http 127.0.0.1:8790 --token-file <file>.",
    ),
    (
        "could not set the MCP HTTP listener port",
        "pick a free loopback address, for example squad mcp --http 127.0.0.1:8790 --token-file <file>.",
    ),
    (
        "MCP HTTP server failed",
        "restart squad mcp --http <address>; squad doctor checks the setup it needs.",
    ),
    (
        "MCP HTTP must listen on loopback",
        "listen on 127.0.0.1 with squad mcp --http 127.0.0.1:8790 and put an HTTPS proxy in front for outside access.",
    ),
    (
        "loopback MCP public URL port must match",
        "make the port in --public-url equal the port in --http.",
    ),
    (
        "invalid MCP resource metadata URL",
        "pass a valid https address to squad mcp --public-url.",
    ),
    (
        "Invalid MCP listener URL",
        "pass a valid address to squad mcp --http, for example 127.0.0.1:8790.",
    ),
    (
        "HTTP requires bearer or OAuth authentication",
        "add squad mcp --http <address> --token-file <file> (a private file, chmod 600).",
    ),
    (
        "OAuth requires",
        "pass all of --oauth-issuer, --oauth-audience, --oauth-subject and --public-url; squad mcp --help lists them.",
    ),
    (
        "MCP bearer token file",
        "create a private token file with chmod 600 and pass it as squad mcp --http <address> --token-file <file>.",
    ),
    (
        "could not open MCP bearer token file",
        "check the --token-file path exists and you can read it, then chmod 600 it.",
    ),
    (
        "could not inspect MCP bearer token file",
        "check the --token-file path exists and you can read it, then chmod 600 it.",
    ),
    (
        "could not read MCP bearer token file",
        "check the --token-file path exists and you can read it, then chmod 600 it.",
    ),
    (
        "MCP protocol startup failed",
        "start squad mcp from an MCP client over stdio, or use squad mcp --http <address> --token-file <file>.",
    ),
    (
        "MCP service task failed",
        "restart your MCP client; squad doctor checks the setup.",
    ),
];

/// Rewrites the transport layer's debug-formatted variants, such as
/// `OpenRouter transport: Http(503)`, into words.
fn transport_words(message: &str) -> String {
    const MARK: &str = "OpenRouter transport: ";
    let Some(start) = message.find(MARK) else {
        return message.to_owned();
    };
    let tail = &message[start + MARK.len()..];
    let end = tail
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '(' || c == ')'))
        .unwrap_or(tail.len());
    let variant = &tail[..end];
    let words = match variant {
        "Network" => "OpenRouter could not be reached".to_owned(),
        "Deadline" | "FirstTokenTimeout" | "IdleTimeout" => {
            "OpenRouter took too long to answer".to_owned()
        }
        "Disconnected" => "OpenRouter closed the connection early".to_owned(),
        v if v.starts_with("Http(")
            && v.ends_with(')')
            && v[5..v.len() - 1].bytes().all(|b| b.is_ascii_digit()) =>
        {
            format!("OpenRouter HTTP {}", &v[5..v.len() - 1])
        }
        _ => "OpenRouter returned an unexpected response".to_owned(),
    };
    format!("{}{words}{}", &message[..start], &tail[end..])
}

/// Plain text only: drop low-level debug fragments such as `(os error 2)`.
pub fn scrub(message: &str) -> String {
    let message = transport_words(message);
    let message = message.as_str();
    let mut out = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(start) = rest.find("(os error ") {
        let tail = &rest[start + "(os error ".len()..];
        match tail.find(')') {
            Some(end) if tail[..end].bytes().all(|b| b.is_ascii_digit()) => {
                out.push_str(rest[..start].trim_end_matches(' '));
                rest = &tail[end + 1..];
            }
            _ => {
                out.push_str(&rest[..start + 1]);
                rest = &rest[start + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Explains a catalog failure; `None` when the message is not one.
fn catalog(message: &str, retry: &str) -> Option<String> {
    let detail = message
        .strip_prefix(CATALOG_PREFIX)
        .map(str::trim)
        .or_else(|| {
            message
                .starts_with("MODEL_RESOLUTION_FAILED invalid catalog")
                .then_some("")
        })?;
    let status = detail
        .split("HTTP ")
        .nth(1)
        .map(|s| {
            s.chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
        })
        .filter(|s| !s.is_empty());
    if status.as_deref() == Some("403") {
        return Some(crate::failure::render(
            ErrorCode::CONFIG_INVALID,
            crate::failure::ACCESS_REFUSED,
        ));
    }
    if status.as_deref() == Some("401") {
        return Some("OpenRouter key was refused while loading the model list.\nFix: replace OPENROUTER_API_KEY with a valid key from https://openrouter.ai/keys, then run squad doctor --online.".into());
    }
    let what = match (&status, detail.is_empty()) {
        (_, true) => "OpenRouter's model list could not be read".to_owned(),
        (Some(status), _) => {
            format!("Could not load the model list from OpenRouter (HTTP {status})")
        }
        (None, _) if detail.contains("took too long") => {
            "OpenRouter took too long to send the model list".to_owned()
        }
        (None, _) => "Could not reach OpenRouter to load the model list".to_owned(),
    };
    Some(format!(
        "{what}, so Squad did not start.\n\
         This is usually temporary. Squad starts from a saved model list less than a day old when one exists; none was usable this time.\n\
         Fix: run `{retry}` again in a minute. `squad doctor --online` checks your connection and key."
    ))
}

/// What the user ran, for a copyable retry line.
pub fn retry_command(args: &[String]) -> String {
    let quote = |arg: &String| {
        if !arg.is_empty()
            && arg
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_./=:@,".contains(&b))
        {
            arg.clone()
        } else {
            format!("'{}'", arg.replace('\'', "'\\''"))
        }
    };
    let mut parts = vec!["squad".to_owned()];
    parts.extend(args.iter().skip(1).map(quote));
    parts.join(" ")
}

/// The text a person sees for a failed command: one sentence, a `Fix:` line,
/// no debug formatting. Owned fix lines and labelled recommendations are kept.
pub fn human(code: ErrorCode, message: &str, retry: &str) -> String {
    let message = scrub(message);
    if let Some(text) = catalog(&message, retry) {
        return text;
    }
    let message = message.trim_end();
    if message
        .lines()
        .any(|line| line.trim_start().starts_with("Fix:") || line.contains("(recommended):"))
    {
        message.to_owned()
    } else {
        let fix = squad_tui::help::setup::repair(message)
            .or_else(|| squad_tui::help::mcp::repair(message))
            .map(str::to_owned)
            .unwrap_or_else(|| {
                MESSAGE_FIXES
                    .iter()
                    .find(|(prefix, _)| message.starts_with(prefix))
                    .map_or_else(|| fix(code), |(_, fix)| (*fix).to_owned())
            });
        format!("{message}\nFix: {fix}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    fn all_codes() -> Vec<ErrorCode> {
        let schema = serde_json::to_value(schemars::schema_for!(ErrorCode)).unwrap();
        let mut names = Vec::new();
        fn collect(value: &serde_json::Value, names: &mut Vec<String>) {
            match value {
                serde_json::Value::Object(map) => {
                    if let Some(serde_json::Value::Array(items)) = map.get("enum") {
                        names.extend(items.iter().filter_map(|v| v.as_str().map(str::to_owned)));
                    }
                    if let Some(name) = map.get("const").and_then(|v| v.as_str()) {
                        names.push(name.to_owned());
                    }
                    map.values().for_each(|v| collect(v, names));
                }
                serde_json::Value::Array(items) => items.iter().for_each(|v| collect(v, names)),
                _ => {}
            }
        }
        collect(&schema, &mut names);
        names
            .into_iter()
            .map(|name| serde_json::from_value(serde_json::json!(name)).unwrap())
            .collect()
    }

    #[test]
    fn labelled_recovery_is_not_followed_by_a_generic_fix() {
        let message = "Receipt already exists.\nKeep data (recommended): choose another session.\nRecover: restore this session from backup.";
        assert_eq!(human(ErrorCode::UNAVAILABLE, message, "squad"), message);
    }

    #[test]
    fn every_error_code_has_a_fix_line() {
        let codes = all_codes();
        assert!(codes.len() > 60, "enumerated only {} codes", codes.len());
        for code in codes {
            let text = human(code, "Something happened.", "squad");
            let last = text.lines().last().unwrap();
            assert!(
                last.starts_with("Fix: ") && last.len() > 20,
                "{code:?}: {text}"
            );
            assert_eq!(text.lines().next(), Some("Something happened."));
        }
    }

    #[test]
    fn fixes_name_only_real_commands_and_flags() {
        let command = crate::args::Cli::command();
        let subcommands: Vec<_> = command
            .get_subcommands()
            .map(|c| c.get_name().to_owned())
            .collect();
        for code in all_codes() {
            let text = fix(code);
            let words: Vec<_> = text.split_whitespace().collect();
            for (i, pair) in words.windows(2).enumerate() {
                if pair[0] == "squad" && !(i > 0 && words[i - 1] == "bare") {
                    let next = pair[1].trim_matches(|c: char| !c.is_alphanumeric() && c != '-');
                    let known = subcommands.iter().any(|name| name == next)
                        || next.starts_with('-')
                        || matches!(next, "to" | "and" | "in" | "or" | "shows" | "lists");
                    assert!(
                        known,
                        "{code:?} names unknown command `squad {next}`: {text}"
                    );
                }
            }
            for flag in words.iter().filter(|w| w.starts_with("--")) {
                let name = flag.trim_matches(|c: char| !c.is_alphanumeric() && c != '-');
                let known = command
                    .get_arguments()
                    .any(|a| a.get_long() == Some(&name[2..]))
                    || command
                        .get_subcommands()
                        .any(|c| c.get_arguments().any(|a| a.get_long() == Some(&name[2..])))
                    || name == "--help";
                assert!(known, "{code:?} names unknown flag {name}: {text}");
            }
        }
    }

    #[test]
    fn no_fix_or_explanation_contains_debug_formatting() {
        for code in all_codes() {
            let text = human(code, "Cannot open it (os error 13).", "squad");
            for bad in ["Some(", "Err(", "Ok(", "os error", "{:?}", "Error {"] {
                assert!(!text.contains(bad), "{code:?}: {text}");
            }
        }
        assert_eq!(scrub("No such file (os error 2)."), "No such file.");
        for (raw, plain) in [
            ("OpenRouter transport: Http(503)", "OpenRouter HTTP 503"),
            (
                "OpenRouter transport: Network",
                "OpenRouter could not be reached",
            ),
            (
                "OpenRouter transport: Deadline",
                "OpenRouter took too long to answer",
            ),
            (
                "OpenRouter transport: InvalidModel",
                "OpenRouter returned an unexpected response",
            ),
        ] {
            assert_eq!(scrub(raw), plain);
            assert_eq!(
                scrub(&format!("MODEL_RESOLUTION_FAILED catalog: {raw}")),
                format!("MODEL_RESOLUTION_FAILED catalog: {plain}")
            );
        }
        assert_eq!(scrub("keep (os error x) this"), "keep (os error x) this");
    }

    #[test]
    fn existing_fix_lines_are_kept_not_doubled() {
        let text = human(
            ErrorCode::CONFIG_INVALID,
            "Bad.\nFix: do the thing.",
            "squad",
        );
        assert_eq!(text.matches("Fix:").count(), 1);
    }

    #[test]
    fn catalog_down_explains_cause_cache_retry_and_doctor() {
        let text = human(
            ErrorCode::MODEL_CATALOG_UNAVAILABLE,
            "MODEL_RESOLUTION_FAILED catalog: OpenRouter HTTP 503: Synthetic fixture failure",
            "squad send '@all hi'",
        );
        assert!(text.starts_with("Could not load the model list from OpenRouter (HTTP 503)"));
        assert!(text.contains("usually temporary"));
        assert!(text.contains("saved model list less than a day old"));
        assert!(text.contains("Fix: run `squad send '@all hi'` again"));
        assert!(text.contains("squad doctor --online"));
        assert!(!text.contains("MODEL_RESOLUTION_FAILED"));
    }

    #[test]
    fn retry_command_quotes_what_the_user_ran() {
        let args = ["squad", "send", "@all hi there", "--json"].map(String::from);
        assert_eq!(retry_command(&args), "squad send '@all hi there' --json");
        assert_eq!(retry_command(&["squad".to_owned()]), "squad");
    }
}
