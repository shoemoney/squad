use std::path::PathBuf;

use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};
use squad_protocol::{ContestId, ExportScope};

#[derive(Debug, Args)]
#[command(
    name = "squad",
    version = concat!(env!("CARGO_PKG_VERSION"), " (commit ", env!("SQUAD_BUILD_COMMIT"), "; built ", env!("SQUAD_BUILD_DATE"), "; target ", env!("SQUAD_BUILD_TARGET"), ")"),
    about = "Chat with a team of models, or manage saved sessions",
    after_help = "Examples:\n  squad                     Start a new interactive session\n  squad -r                  Resume the newest session\n  squad -r <session-id>     Resume a selected session\n  squad sessions            List sessions and their ids\n  squad send '@all hello'   Send to the newest session\n  squad doctor              Check setup without opening a room\n\nExit codes: 0 success; 1 operation failed; 2 usage; 3 configuration/credentials; 4 storage/session; 5 unavailable/provider; 6 budget refusal; 7 daily free quota paused (resume after reset); 8 exact paid quote requires approval; 130 interrupted",
    propagate_version = true
)]
pub struct Cli {
    /// Emit versioned JSON for programs; never prompt
    #[arg(long, global = true)]
    pub json: bool,
    /// Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
    #[arg(long, global = true)]
    pub plain: bool,
    /// Suppress human command output and progress (JSON results remain available)
    #[arg(long, global = true)]
    pub quiet: bool,
    /// Colour theme (default: configured theme or automatic; see squad theme list)
    #[arg(long, global = true)]
    pub theme: Option<String>,
    /// Use compact decision menus (default: saved preference)
    #[arg(long, global = true, conflicts_with = "guided")]
    pub expert: bool,
    /// Show guided decision menus (default: saved preference)
    #[arg(long, global = true, conflicts_with = "expert")]
    pub guided: bool,
    /// Skip startup reachability requests (default: configured ping policy)
    #[arg(
        long = "no-ping",
        visible_alias = "skip-ping",
        global = true,
        conflicts_with = "force_ping"
    )]
    pub skip_ping: bool,
    /// Check every model even if it passed recently (default: reuse recent checks)
    #[arg(
        long = "ping",
        visible_alias = "force-ping",
        global = true,
        conflicts_with = "skip_ping"
    )]
    pub force_ping: bool,
    /// Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
    #[arg(short = 'r', long, global = true, num_args = 0..=1, default_missing_value = "", value_name = "session-id")]
    pub resume: Option<String>,
    /// Load this environment file (default: project .env, then user config)
    #[arg(long, global = true, value_name = "path")]
    pub env_file: Option<PathBuf>,
    /// Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
    #[arg(long, global = true, value_name = "path")]
    pub data_dir: Option<PathBuf>,
    /// Write message delivery diagnostics as JSON lines (default: no file)
    #[arg(long, global = true, value_name = "file")]
    pub bus_log: Option<PathBuf>,
    /// Include human-visible message bodies in bus diagnostics; requires --bus-log
    #[arg(long, global = true, requires = "bus_log")]
    pub bus_log_bodies: bool,
    /// Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
    #[arg(long, global = true)]
    pub no_catalog_update: bool,
    /// Serve MCP over authenticated HTTP (shortcut for mcp --http ADDR)
    #[arg(long, value_name = "ADDR")]
    pub mcp_http: Option<std::net::SocketAddr>,
    #[command(subcommand)]
    pub command: Option<Command>,
}

// Normalize optional resume values before clap can consume a command or message.
impl CommandFactory for Cli {
    fn command() -> clap::Command {
        Self::augment_args(clap::Command::new("squad"))
    }
    fn command_for_update() -> clap::Command {
        Self::augment_args_for_update(clap::Command::new("squad"))
    }
}
impl Parser for Cli {
    fn parse() -> Self {
        Self::parse_from(std::env::args_os())
    }
    fn try_parse() -> Result<Self, clap::Error> {
        Self::try_parse_from(std::env::args_os())
    }
    fn parse_from<I, T>(args: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        Self::try_parse_from(args).unwrap_or_else(|e| e.exit())
    }
    fn try_parse_from<I, T>(args: I) -> Result<Self, clap::Error>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        let mut args = args
            .into_iter()
            .map(Into::into)
            .collect::<Vec<_>>()
            .into_iter()
            .peekable();
        let mut send_message_seen = false;
        let mut option_value = false;
        let mut normalized = Vec::new();
        let command = Self::command();
        let mut active_command = &command;
        while let Some(arg) = args.next() {
            if option_value {
                normalized.push(arg);
                option_value = false;
                continue;
            }
            if arg == "--" {
                normalized.push(arg);
                normalized.extend(args);
                break;
            }
            if arg == "-r" || arg == "--resume" {
                let needs_message = active_command.get_name() == "send" && !send_message_seen;
                let is_command = |word: &str| {
                    active_command
                        .get_subcommands()
                        .any(|c| c.get_name() == word)
                        || (word == "help" && active_command.get_subcommands().next().is_some())
                };
                let lone_message = needs_message && !has_positional(args.clone().skip(1));
                let id = args.peek().and_then(|s| s.to_str()).filter(|s| {
                    !is_command(s)
                        && !s.starts_with('-')
                        && (!needs_message
                            || (!s.starts_with(['@', '$', '/'])
                                && !s.chars().any(char::is_whitespace)
                                && (!lone_message
                                    || (s.len() >= 8
                                        && s.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-')))))
                });
                let value = format!("--resume={}", id.unwrap_or(""));
                if id.is_some() {
                    args.next();
                }
                normalized.push(value.into());
            } else {
                if !normalized.is_empty()
                    && let Some(word) = arg.to_str()
                {
                    option_value = normalization_value_arg(word);
                    if !word.starts_with('-') {
                        if let Some(child) = active_command
                            .get_subcommands()
                            .find(|c| c.get_name() == word)
                        {
                            active_command = child;
                        } else if active_command.get_name() == "send" {
                            send_message_seen = true;
                        }
                    }
                }
                normalized.push(arg);
            }
        }
        // Clap's generated `help` treats --help as a topic. Match every other
        // subcommand's help flag without changing `help <topic>` routing.
        if normalized.len() >= 3
            && normalized[normalized.len() - 2] == "help"
            && normalized[normalized.len() - 1] == "--help"
        {
            normalized.remove(normalized.len() - 2);
        }
        let matches = Self::command().try_get_matches_from(normalized)?;
        let mut cli = Self::from_arg_matches(&matches)?;
        match &mut cli.command {
            Some(Command::Send(args)) => args.json = cli.json,
            Some(Command::Sessions { json, .. }) => *json = cli.json,
            Some(Command::Run {
                command: RunCommand::Plan(args),
            }) => args.json = cli.json,
            _ => {}
        }
        if matches!(&cli.command, Some(Command::Send(args))
            if args.message.is_empty()
                && args.file.is_none()
                && args.confirm_question.is_none()
                && args.cancel_question.is_none())
        {
            return Err(clap::Error::raw(
                clap::error::ErrorKind::MissingRequiredArgument,
                "Supply a message, - for stdin, or --file <path>",
            ));
        }
        Ok(cli)
    }
}

// Values of these flags must never be mistaken for a subcommand or message.
fn normalization_value_arg(arg: &str) -> bool {
    matches!(
        arg,
        "--env-file"
            | "--data-dir"
            | "--bus-log"
            | "--quote"
            | "--theme"
            | "--from"
            | "--file"
            | "-o"
            | "--output"
            | "--http"
            | "--mcp-http"
            | "--allow-path"
            | "--token-file"
            | "--public-url"
            | "--oauth-issuer"
            | "--oauth-audience"
            | "--oauth-subject"
            | "--max-usd"
            | "--confirm-question"
            | "--cancel-question"
            | "--tournament-entry-tokens"
    )
}

fn has_positional(args: impl Iterator<Item = std::ffi::OsString>) -> bool {
    let mut args = args;
    while let Some(arg) = args.next() {
        if arg == "--" {
            return args.next().is_some();
        }
        if arg.to_str().is_some_and(normalization_value_arg) {
            args.next();
        } else if !arg.to_string_lossy().starts_with('-') {
            return true;
        }
    }
    false
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Generate a shell completion script without configuration or provider calls
    #[command(
        after_help = "Examples:\n  squad completions bash > squad.bash\n  squad completions zsh > _squad"
    )]
    Completions {
        /// Shell whose completion script will be printed
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
    /// Print the squad manual page in roff format
    #[command(after_help = "Examples:\n  squad man > squad.1")]
    Man,

    /// List available modes without configuration or provider calls
    #[command(after_help = "Examples:\n  squad modes\n  squad modes --json")]
    Modes,
    /// Create a plan without opening the interactive screen
    #[command(after_help = "Examples:\n  squad run plan 'Build a task service' -o service-prd.md")]
    Run {
        #[command(subcommand)]
        command: RunCommand,
    },
    /// List themes or create a custom TOML theme
    #[command(
        after_help = "Examples:\n  squad theme list\n  squad theme new my-theme --from dracula"
    )]
    Theme {
        #[command(subcommand)]
        command: ThemeCommand,
    },
    /// Set up an OpenRouter key and choose a team of models
    #[command(
        after_help = "Examples:\n  squad setup\n  squad setup --env-file ~/.config/squad/.env"
    )]
    Setup,
    /// Serve tools to MCP clients using standard input/output or authenticated HTTP
    #[command(
        after_help = "Examples:\n  squad mcp\n  squad -r <session-id> mcp\n  squad mcp --http 127.0.0.1:8790 --token-file /private/token\n  squad mcp --http 127.0.0.1:8790 --public-url https://squad.example/mcp --oauth-issuer https://issuer.example --oauth-audience squad --oauth-subject owner"
    )]
    Mcp(Box<Mcp>),
    /// Check model reachability and review paid checks before they start
    #[command(after_help = "Examples:\n  squad ping\n  squad ping --yes")]
    Ping {
        /// Approve the exact quote shown for this run
        #[arg(long)]
        yes: bool,
    },
    /// Send one message to a saved session without opening the screen
    #[command(
        after_help = "Examples:\n  squad send '@all hello'\n  squad -r <session-id> send '@all hello' --json"
    )]
    Send(Send),
    /// Export saved conversation or contest results without starting model calls
    #[command(
        after_help = "Examples:\n  squad export room\n  squad -r <session-id> export room -o transcript.md"
    )]
    Export(Export),
    /// List free models from the local cache or public catalog
    #[command(
        after_help = "Examples:\n  squad catalog\n  squad catalog --refresh\n  squad --no-catalog-update catalog\nCached for one day. Set SQUAD_CATALOG=off in config or environment to disable fetches. Public catalog requests send no user data.\nProven models passed recorded ballot, attack, ruling and revision checks. Ready models passed your ballot check within seven days."
    )]
    Catalog {
        /// Ignore both one-day caches (the off switch still wins)
        #[arg(long)]
        refresh: bool,
        #[command(subcommand)]
        command: Option<CatalogCommand>,
    },
    /// List the configured models in team order
    #[command(
        after_help = "Examples:\n  squad models\nProven models passed recorded ballot, attack, ruling and revision checks. Ready models passed your ballot check within seven days."
    )]
    Models,
    /// List, rename or delete saved sessions (files are kept unless requested)
    #[command(
        after_help = "Examples:\n  squad sessions list --json\n  squad sessions rename <short-id> \"Project notes\"\n  squad sessions delete <short-id> --yes\n  squad sessions delete <short-id> --yes --with-files\nDeletion keeps daily spend and external exports. Without --yes, a terminal confirmation is required. Names contain 1 to 256 characters."
    )]
    Sessions {
        #[command(subcommand)]
        command: Option<SessionCommand>,
        /// Print a versioned sessions envelope instead of the table
        #[arg(skip)]
        json: bool,
    },
    /// Check local setup and show a labelled result and fix for each problem
    #[command(
        after_help = "Examples:\n  squad doctor\n  squad doctor --env\n  squad doctor --online"
    )]
    Doctor {
        /// Additionally print every supported variable, its default, effective nonsecret value, and source
        #[arg(long)]
        env: bool,
        /// Check free OpenRouter catalog and key endpoints (never generate)
        #[arg(long)]
        online: bool,
        /// Append a stable SQUAD_DOCTOR_STATUS=ready|missing_api_key|failed line for installers
        #[arg(long, conflicts_with = "online")]
        setup_status: bool,
    },
}

#[derive(Debug, Default, Args)]
pub struct Mcp {
    /// Allow MCP clients to approve pending runs and dispatch direct reviews above the confirmation threshold
    #[arg(long)]
    pub allow_self_confirm: bool,
    /// Listen on this loopback HTTP address (default: standard input/output)
    #[arg(long, visible_alias = "mcp-http", value_name = "ADDR")]
    pub http: Option<std::net::SocketAddr>,
    /// Explicitly permit a non-loopback listener. Keep bearer authentication and use TLS off-host.
    #[arg(long, requires = "http")]
    pub allow_remote: bool,
    /// Allow mode tools to read files under this directory (repeatable; default: working directory only)
    #[arg(long, value_name = "DIR")]
    pub allow_path: Vec<PathBuf>,
    /// Private HTTP token file (default: generated in session data directory)
    #[arg(long, requires = "http", conflicts_with = "oauth_issuer")]
    pub token_file: Option<PathBuf>,
    /// Client-facing HTTPS /mcp URL behind a TLS proxy (required for OAuth)
    #[arg(long, requires = "http")]
    pub public_url: Option<reqwest::Url>,
    /// External OAuth issuer that signs access tokens for this server
    #[arg(long, requires_all = ["http", "public_url", "oauth_audience", "oauth_subject"], conflicts_with = "token_file")]
    pub oauth_issuer: Option<reqwest::Url>,
    /// Dedicated OAuth access-token audience for Squad
    #[arg(long, requires = "oauth_issuer")]
    pub oauth_audience: Option<String>,
    /// Exact owner subject authorized to use this single-owner room
    #[arg(long, requires = "oauth_issuer")]
    pub oauth_subject: Option<String>,
}

#[derive(Debug, Default, Args)]
pub struct Send {
    /// Hard complete job ceiling in USD; ordinary replies use an exact quote; skips startup model checks
    #[arg(long, value_parser=parse_budget, conflicts_with="no_wait")]
    pub max_usd: Option<f64>,
    /// Explicitly approve paid headless work above the confirmation threshold; ceilings still apply
    #[arg(long)]
    pub yes_paid: bool,
    /// Limit tokens per tournament entry (default: configured limit; range: 256..8192)
    #[arg(long, value_parser = clap::value_parser!(u32).range(256..=8192))]
    pub tournament_entry_tokens: Option<u32>,
    /// Message with recipients, for example @all hello
    #[arg(
        value_name = "message",
        default_value = "",
        hide_default_value = true,
        conflicts_with = "file"
    )]
    pub message: String,
    /// Approve the exact pending Question review in the selected session
    #[arg(long, value_name = "run-id", conflicts_with_all = ["cancel_question", "message", "file", "quote", "max_usd", "no_wait", "yes", "yes_paid"])]
    pub confirm_question: Option<squad_protocol::EventId>,
    /// Cancel the pending Question review in the selected session
    #[arg(long, value_name = "run-id", conflicts_with_all = ["message", "file", "quote", "max_usd", "no_wait", "yes", "yes_paid"])]
    pub cancel_question: Option<squad_protocol::EventId>,
    /// Read the message from a UTF-8 file; - reads stdin (default: message argument)
    #[arg(long, value_name = "path")]
    pub file: Option<PathBuf>,
    /// Quote up to 12 saved messages by sequence number
    #[arg(long, value_name = "seq", num_args = 1, value_delimiter = ',', value_parser = clap::value_parser!(u64).range(1..))]
    pub quote: Vec<u64>,
    /// Approve one shown question quote without prompting, within the daily limit and --max-usd
    #[arg(long)]
    pub yes: bool,
    /// Write JSON lines with schemaVersion 1 (ack, event, preflight, usage.total, error); never prompt
    #[arg(skip)]
    pub json: bool,
    /// Include additional progress; internal event payloads require --json
    #[arg(long)]
    pub verbose: bool,
    /// Save the message and exit before replies finish (default: wait for replies)
    #[arg(long)]
    pub no_wait: bool,
}

#[derive(Debug)]
pub struct Export {
    pub scope: ExportScope,
    pub id: Option<ContestId>,
    pub output: Option<PathBuf>,
}

impl Export {
    // ExportScope is a derived unit enum: serialization always yields a string.
    fn scopes() -> impl Iterator<Item = (ExportScope, String)> {
        [
            ExportScope::Room,
            ExportScope::Debate,
            ExportScope::Grill,
            ExportScope::Tournament,
            ExportScope::Census,
            ExportScope::Crosscheck,
            ExportScope::Survey,
            ExportScope::Probe,
            ExportScope::Forge,
            ExportScope::Tune,
            ExportScope::BassAckwardsPrd,
            ExportScope::Forecast,
            ExportScope::Decide,
            ExportScope::Negotiate,
            ExportScope::BlowItUp,
            ExportScope::NegativeNancy,
            ExportScope::Readback,
            ExportScope::Debugging,
            ExportScope::Trace,
            ExportScope::Rank,
        ]
        .into_iter()
        .map(|scope| {
            let name = serde_json::to_value(&scope)
                .expect("scope serializes")
                .as_str()
                .expect("scope is a string")
                .to_owned();
            (scope, name)
        })
    }
}

// Adapt the protocol enum to clap without coupling protocol to a CLI dependency.
impl Args for Export {
    fn augment_args(command: clap::Command) -> clap::Command {
        let mut command = command.subcommand_required(true).arg(
            clap::Arg::new("output")
                .short('o')
                .long("output")
                .global(true)
                .value_name("file")
                .help("Write UTF-8 markdown to that path and print the resulting path")
                .value_parser(clap::value_parser!(PathBuf)),
        );
        for (scope, name) in Self::scopes() {
            let mut subcommand = clap::Command::new(name.clone())
                .about(if scope == ExportScope::Room {
                    "Save the session transcript as Markdown".to_owned()
                } else {
                    format!(
                        "Save a {} result by run ID as Markdown",
                        name.replace('_', " ")
                    )
                })
                .after_help(format!(
                    "Examples:\n  squad export {name}{}",
                    if scope == ExportScope::Room {
                        ""
                    } else {
                        " <contest-id>"
                    }
                ));
            if scope != ExportScope::Room {
                subcommand = subcommand.arg(
                    clap::Arg::new("id")
                        .help("Contest ID to export")
                        .required(true)
                        .value_name("contest-id")
                        .value_parser(clap::value_parser!(ContestId)),
                );
            }
            command = command.subcommand(subcommand);
        }
        command
    }

    fn augment_args_for_update(command: clap::Command) -> clap::Command {
        Self::augment_args(command)
    }
}

impl FromArgMatches for Export {
    fn from_arg_matches(matches: &clap::ArgMatches) -> Result<Self, clap::Error> {
        let (name, args) = matches.subcommand().ok_or_else(|| {
            clap::Error::raw(
                clap::error::ErrorKind::MissingSubcommand,
                "An export scope is required",
            )
        })?;
        let scope = Self::scopes()
            .find(|(_, candidate)| candidate == name)
            .ok_or_else(|| {
                clap::Error::raw(
                    clap::error::ErrorKind::InvalidSubcommand,
                    "Unknown export scope",
                )
            })?
            .0;
        let id = if scope == ExportScope::Room {
            None
        } else {
            args.get_one::<ContestId>("id").copied()
        };
        Ok(Self {
            scope,
            id,
            output: args.get_one::<PathBuf>("output").cloned(),
        })
    }

    fn update_from_arg_matches(&mut self, matches: &clap::ArgMatches) -> Result<(), clap::Error> {
        *self = Self::from_arg_matches(matches)?;
        Ok(())
    }
}

/// Facts reconstructed from the argv parser, never from Clap's Display.
#[derive(Clone, Debug)]
pub struct ArgumentFailure {
    kind: clap::error::ErrorKind,
    path: Vec<String>,
    option: Option<String>,
    suggestion: Option<String>,
    budget: bool,
    quotes: bool,
}
impl ArgumentFailure {
    pub fn report(&self) -> String {
        use clap::error::ErrorKind::*;
        let phrase = match self.kind {
            UnknownArgument => "A command-line option is not recognized.",
            InvalidSubcommand => "The requested command is not recognized.",
            InvalidValue | ValueValidation => {
                "A command-line value is not accepted for this option."
            }
            MissingRequiredArgument | MissingSubcommand | TooFewValues => {
                "A required command-line value or option is missing."
            }
            TooManyValues => "A command-line option received more values than it accepts.",
            ArgumentConflict => "These command-line options cannot be combined.",
            _ => "The command could not be used with these arguments.",
        };
        let mut text = phrase.to_owned();
        if let Some(option) = &self.option {
            text.push_str(&format!(" Option: {option}."));
        }
        if self.budget {
            text.push_str(" The spending ceiling must be a finite nonnegative amount in USD. Choose a reviewed ceiling (recommended): --max-usd 1. For free-only work use --max-usd 0.");
        }
        if self.quotes {
            text.push(' ');
            text.push_str(crate::failure::PublicPhrase::TooManyQuotes.text());
        }
        if let Some(value) = &self.suggestion {
            text.push_str(&format!("\ndid you mean '{value}'?"));
        }
        text.push_str(&format!("\nFix: run {} --help.\n", self.path.join(" ")));
        text
    }
}
/// Rejected numeric/opaque values are never reflected: any can be a misplaced
/// credential, including credentials with no recognizable prefix. Report only
/// declared names and rules, even for unknown command and enum tokens.
pub fn argument_error(error: &clap::Error, args: &[String]) -> String {
    use clap::error::{ContextKind, ContextValue};
    let mut root = Cli::command();
    root.build();
    let mut active = &root;
    let mut path = vec!["squad".to_owned()];
    let mut values = args.iter().skip(1);
    while let Some(word) = values.next() {
        if normalization_value_arg(word) {
            values.next();
        } else if let Some(child) = active.get_subcommands().find(|c| c.get_name() == word) {
            path.push(child.get_name().to_owned());
            active = child;
        }
    }
    let context = error
        .get(ContextKind::InvalidValue)
        .or_else(|| error.get(ContextKind::InvalidSubcommand))
        .or_else(|| error.get(ContextKind::InvalidArg));
    // Context is used to find the original argv token; it is never printed.
    let invalid = context.map(ToString::to_string);
    let raw = invalid
        .as_ref()
        .and_then(|invalid| args.iter().skip(1).find(|arg| *arg == invalid));
    let candidates = if let Some(ContextValue::Strings(values)) = error.get(ContextKind::ValidValue)
    {
        // Restrict to clap's declared value list, rather than an error message.
        active
            .get_arguments()
            .flat_map(|arg| arg.get_possible_values())
            .map(|v| v.get_name().to_owned())
            .filter(|v| values.contains(v))
            .collect::<Vec<_>>()
    } else if error.get(ContextKind::InvalidSubcommand).is_some() {
        active
            .get_subcommands()
            .filter(|c| !c.is_hide_set())
            .map(|c| c.get_name().to_owned())
            .collect()
    } else {
        active
            .get_arguments()
            .filter(|a| !a.is_hide_set())
            .filter_map(|a| a.get_long().map(|v| format!("--{v}")))
            .collect()
    };
    let suggestion = raw
        .and_then(|raw| candidates.iter().min_by_key(|v| edit_distance(raw, v)))
        .cloned();
    let context_option = error.get(ContextKind::InvalidArg).map(ToString::to_string);
    let option = active
        .get_arguments()
        .filter_map(|arg| arg.get_long())
        .find(|name| {
            let flag = format!("--{name}");
            context_option.as_deref().is_some_and(|ctx| {
                ctx.strip_prefix(&flag)
                    .is_some_and(|tail| tail.is_empty() || tail.starts_with([' ', '=', '<']))
            })
        })
        .map(|name| format!("--{name}"));
    let facts = ArgumentFailure {
        kind: error.kind(),
        path,
        option,
        suggestion,
        budget: args
            .iter()
            .any(|a| a == "--max-usd" || a.starts_with("--max-usd=")),
        quotes: error.kind() == clap::error::ErrorKind::TooManyValues
            && args
                .iter()
                .any(|a| a == "--quote" || a.starts_with("--quote=")),
    };
    crate::failure::render_public(
        squad_protocol::ErrorCode::INVALID_COMMAND,
        &crate::failure::PublicCause::arguments(facts),
    )
}

fn edit_distance(left: &str, right: &str) -> usize {
    let right = right.chars().collect::<Vec<_>>();
    let mut row = (0..=right.len()).collect::<Vec<_>>();
    for (i, left) in left.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, right) in right.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (above + 1)
                .min(row[j] + 1)
                .min(diagonal + usize::from(left != *right));
            diagonal = above;
        }
    }
    row[right.len()]
}

impl Cli {
    fn exit_argument_error(error: clap::Error) -> ! {
        let usage = error.use_stderr();
        let json = std::env::args_os().any(|arg| arg == "--json");
        if !usage {
            if json {
                let _ = crate::output::Output {
                    quiet: false, json: true,
                    stdout: &mut std::io::stdout(), stderr: &mut std::io::stderr(),
                }.record(serde_json::json!({
                    "type": if error.kind() == clap::error::ErrorKind::DisplayVersion { "version" } else { "help" },
                    "text": error.to_string()
                }));
            } else {
                let _ = error.print();
            }
            std::process::exit(error.exit_code());
        }
        let args = std::env::args_os()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        let text = argument_error(&error, &args);
        if json {
            let _ = crate::output::Output {
                quiet: false,
                json: true,
                stdout: &mut std::io::stdout(),
                stderr: &mut std::io::stderr(),
            }
            .argument_error(&error);
        } else {
            eprint!("{text}");
        }
        std::process::exit(error.exit_code());
    }

    pub fn validated() -> Self {
        use clap::CommandFactory;
        let cli = match Self::try_parse() {
            Ok(cli) => cli,
            Err(error) => Self::exit_argument_error(error),
        };
        if let Some(Command::Send(send)) = &cli.command
            && send.quote.len() > 12
        {
            Self::exit_argument_error(Self::command().error(
                clap::error::ErrorKind::TooManyValues,
                "--quote accepts at most 12 sequences",
            ));
        }
        cli
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn clap_definition_is_consistent() {
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_every_command() {
        assert!(Cli::try_parse_from(["squad"]).unwrap().command.is_none());
        let cli = Cli::try_parse_from([
            "squad",
            "send",
            "@all hello",
            "--quote",
            "1,2",
            "--quote",
            "3",
            "--yes",
            "--json",
            "--no-wait",
        ])
        .unwrap();
        let Some(Command::Send(send)) = cli.command else {
            panic!("expected send")
        };
        assert_eq!(send.message, "@all hello");
        assert_eq!(send.quote, [1, 2, 3]);
        assert!(send.yes && send.json && send.no_wait);
        for scope in [
            "room",
            "debate",
            "tournament",
            "grill",
            "census",
            "crosscheck",
            "survey",
            "probe",
        ] {
            let mut args = vec!["squad", "export", scope];
            if scope != "room" {
                args.push("01900000-0000-7000-8000-000000000001");
            }
            args.extend(["-o", "out.md"]);
            let cli = Cli::try_parse_from(args).unwrap();
            let Some(Command::Export(export)) = cli.command else {
                panic!("expected export")
            };
            assert_eq!(export.output, Some(PathBuf::from("out.md")));
            assert_eq!(export.id.is_some(), scope != "room");
            assert_eq!(serde_json::to_value(export.scope).unwrap(), scope);
        }
        assert!(matches!(
            Cli::try_parse_from(["squad", "models"]).unwrap().command,
            Some(Command::Models)
        ));
        assert!(matches!(
            Cli::try_parse_from(["squad", "doctor", "--env"])
                .unwrap()
                .command,
            Some(Command::Doctor {
                env: true,
                online: false,
                setup_status: false
            })
        ));
    }

    #[test]
    fn mcp_transports_require_complete_auth_configuration() {
        for args in [
            vec!["squad", "mcp"],
            vec![
                "squad",
                "mcp",
                "--http",
                "127.0.0.1:8790",
                "--token-file",
                "token",
            ],
            vec![
                "squad",
                "mcp",
                "--http",
                "127.0.0.1:8790",
                "--public-url",
                "https://squad.example/mcp",
                "--oauth-issuer",
                "https://issuer.example",
                "--oauth-audience",
                "squad",
                "--oauth-subject",
                "owner",
            ],
        ] {
            assert!(matches!(
                Cli::try_parse_from(args).unwrap().command,
                Some(Command::Mcp(_))
            ));
        }
        for args in [
            vec!["squad", "mcp", "--token-file", "token"],
            vec!["squad", "mcp", "--oauth-subject", "owner"],
            vec![
                "squad",
                "mcp",
                "--http",
                "127.0.0.1:8790",
                "--oauth-issuer",
                "https://issuer.example",
            ],
            vec![
                "squad",
                "mcp",
                "--http",
                "127.0.0.1:8790",
                "--token-file",
                "token",
                "--public-url",
                "https://squad.example/mcp",
                "--oauth-issuer",
                "https://issuer.example",
                "--oauth-audience",
                "squad",
                "--oauth-subject",
                "owner",
            ],
        ] {
            assert!(Cli::try_parse_from(args).is_err());
        }
    }

    #[test]
    fn globals_work_before_and_after_subcommands() {
        for args in [
            vec![
                "squad",
                "--env-file",
                "custom",
                "--data-dir",
                "data",
                "--bus-log",
                "bus",
                "--bus-log-bodies",
                "doctor",
            ],
            vec![
                "squad",
                "doctor",
                "--env-file",
                "custom",
                "--data-dir",
                "data",
                "--bus-log",
                "bus",
                "--bus-log-bodies",
            ],
        ] {
            let cli = Cli::try_parse_from(args).unwrap();
            assert_eq!(cli.env_file, Some("custom".into()));
            assert_eq!(cli.data_dir, Some("data".into()));
            assert_eq!(cli.bus_log, Some("bus".into()));
            assert!(cli.bus_log_bodies);
        }
    }

    #[test]
    fn rejects_invalid_combinations() {
        for args in [
            vec!["squad", "--bus-log-bodies"],
            vec!["squad", "doctor", "--bus-log-bodies"],
            vec!["squad", "export", "room", "extra-id"],
            vec!["squad", "export", "debate"],
            vec!["squad", "export", "tournament"],
            vec!["squad", "export", "grill"],
            vec!["squad", "send"],
            vec!["squad", "send", "hello", "--quote", "0"],
        ] {
            assert_eq!(Cli::try_parse_from(args).unwrap_err().exit_code(), 2);
        }
    }
}

#[cfg(test)]
mod resume_tests {
    use super::*;
    #[test]
    fn resume_help_and_documentation_use_space_form() {
        let help = Cli::command().render_long_help().to_string();
        assert!(help.contains("-r, --resume [<session-id>]"), "{help}");
        for doc in [
            include_str!("../../../README.md"),
            include_str!("../../../docs/mcp.md"),
            include_str!("../../../CHANGELOG.md"),
            include_str!("../../../docs/prd/05-foundations-room-api-and-cli.md"),
        ] {
            assert!(!doc.contains("-r="));
            assert!(doc.contains("-r <"));
        }
        assert!(
            !std::path::Path::new(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/session-migration-verification.md"
            ))
            .exists()
        );
    }
    #[test]
    fn resume_accepts_space_separated_ids_and_equals() {
        for id in ["01900000-0000-7000-8000-000000000001", "aBcDeF12"] {
            for flag in ["-r", "--resume"] {
                assert_eq!(
                    Cli::try_parse_from(["squad", flag, id])
                        .unwrap()
                        .resume
                        .as_deref(),
                    Some(id)
                );
                assert_eq!(
                    Cli::try_parse_from(["squad", &format!("{flag}={id}")])
                        .unwrap()
                        .resume
                        .as_deref(),
                    Some(id)
                );
            }
        }
        assert_eq!(
            Cli::try_parse_from(["squad", "-r"])
                .unwrap()
                .resume
                .as_deref(),
            Some("")
        );
    }
    #[test]
    fn saved_question_review_actions_need_no_message() {
        let id = "01900000-0000-7000-8000-000000000001";
        for flag in ["--confirm-question", "--cancel-question"] {
            let cli = Cli::try_parse_from(["squad", "-r", "send", flag, id]).unwrap();
            let Some(Command::Send(send)) = cli.command else {
                panic!("expected send");
            };
            assert_eq!(
                send.confirm_question.or(send.cancel_question),
                Some(id.parse().unwrap())
            );
            assert!(send.message.is_empty());
            assert!(Cli::try_parse_from(["squad", "send", "another question", flag, id]).is_err());
        }
    }

    #[test]
    fn resume_never_consumes_commands_or_messages() {
        let cli = Cli::try_parse_from(["squad", "-r", "doctor"]).unwrap();
        assert_eq!(cli.resume.as_deref(), Some(""));
        assert!(matches!(cli.command, Some(Command::Doctor { .. })));
        let cli = Cli::try_parse_from(["squad", "send", "-r", "@a hi"]).unwrap();
        assert_eq!(cli.resume.as_deref(), Some(""));
        assert!(
            matches!(cli.command, Some(Command::Send(Send { message, .. })) if message == "@a hi")
        );
        assert_eq!(
            Cli::try_parse_from(["squad", "--resume=abcdef12"])
                .unwrap()
                .resume
                .as_deref(),
            Some("abcdef12")
        );
        assert_eq!(
            Cli::try_parse_from(["squad", "-r", "1234567"])
                .unwrap()
                .resume
                .as_deref(),
            Some("1234567")
        );
        let cli = Cli::try_parse_from(["squad", "send", "-r", "1234567"]).unwrap();
        assert_eq!(cli.resume.as_deref(), Some(""));
        assert!(
            matches!(cli.command, Some(Command::Send(Send { message, .. })) if message == "1234567")
        );
    }
    #[test]
    fn expert_and_guided_flags_are_global_and_exclusive() {
        assert!(Cli::try_parse_from(["squad", "--expert"]).unwrap().expert);
        assert!(Cli::try_parse_from(["squad", "--guided"]).unwrap().guided);
        assert!(Cli::try_parse_from(["squad", "--guided", "--expert"]).is_err());
        assert!(
            Cli::try_parse_from(["squad", "doctor", "--expert"])
                .unwrap()
                .expert
        );
    }
}

#[derive(Debug, Subcommand)]
pub enum ThemeCommand {
    /// Print built-in and custom theme names without opening a room
    #[command(after_help = "Examples:\n  squad theme list")]
    List,
    /// Create a TOML starter without replacing an existing file
    #[command(
        after_help = "Examples:\n  squad theme new my-theme --from dracula\n  squad --theme my-theme"
    )]
    New {
        /// New theme name: lowercase letters, digits, hyphens or underscores
        name: String,
        /// Built-in palette to inherit and copy into the starter
        #[arg(long, default_value = "dracula")]
        from: String,
    },
}

/// Explicit proof uses model generations; catalog discovery alone never does.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum CatalogCommand {
    /// Validate ballot, attack, ruling and revise contracts; use --json for the catalog patch
    #[command(
        group(clap::ArgGroup::new("models").args(["free", "cheap", "model_ids"]).required(true).multiple(true)),
        after_help = "Examples:\n  squad catalog prove --free\n  squad catalog prove --cheap --max-usd 0.25\n  squad catalog prove vendor/model --max-usd 0.05\nCheap means input + output prices total at most $2 per million tokens. Paid proof requires --max-usd. No catalog file is changed."
    )]
    Prove {
        /// Test current free models without paid generations
        #[arg(long, conflicts_with = "cheap")]
        free: bool,
        /// Include models with combined input/output text cost at most $2 per million tokens
        #[arg(long)]
        cheap: bool,
        /// Exact provider model IDs to prove instead of an inventory selector
        #[arg(value_name = "model-id")]
        model_ids: Vec<String>,
        /// Maximum proof spend in USD (default: 0 for free models; required for paid models)
        #[arg(long, value_parser = parse_budget)]
        max_usd: Option<f64>,
    },
}

fn parse_budget(value: &str) -> Result<f64, String> {
    value
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .ok_or_else(|| "The spending ceiling must be a finite nonnegative amount in USD. Choose a reviewed ceiling (recommended): --max-usd 1. For free-only work use --max-usd 0. Cancel: leave without submitting work.".into())
}

#[derive(Debug, Subcommand)]
pub enum RunCommand {
    /// Draft, critique and revise a plan, then save a product requirements document
    #[command(
        after_help = "Examples:\n  squad run plan 'Build a task service' -o service-prd.md\n  squad run plan --file goal.txt --json"
    )]
    Plan(Plan),
}
#[derive(Debug, Default, clap::Args)]
pub struct Plan {
    /// Hard complete-chain ceiling in USD, retained when resuming
    #[arg(long, value_parser=parse_budget)]
    pub max_usd: Option<f64>,
    /// Compatibility flag for --yes; requires --max-usd
    #[arg(long)]
    pub yes_paid: bool,
    /// Approve paid stages headlessly; requires --max-usd (terminals still prompt)
    #[arg(long)]
    pub yes: bool,
    /// Start a new chain in a new session, retaining the previous job and its results
    #[arg(long)]
    pub start_over: bool,
    /// Goal to plan, or - for stdin; omit to resume the saved chain
    #[arg(default_value = "", hide_default_value = true, conflicts_with = "file")]
    pub goal: String,
    /// Read the goal from a UTF-8 file; - reads stdin (default: goal argument)
    #[arg(long)]
    pub file: Option<PathBuf>,
    /// Output file ending in -prd.md (default: saved result path)
    #[arg(short = 'o', long)]
    pub output: Option<PathBuf>,
    /// Approve paid stages headlessly; requires --max-usd (terminals still prompt)
    #[arg(long, requires = "max_usd")]
    pub yes: bool,
    /// Hard total planning allowance in USD; each stage must fit the remaining allowance
    #[arg(long, value_parser = parse_budget)]
    pub max_usd: Option<f64>,
    /// Emit schemaVersion 1 JSON lines
    #[arg(skip)]
    pub json: bool,
}

#[cfg(test)]
mod malformed_export_matches {
    use super::*;
    #[test]
    fn missing_and_unrecognized_export_scopes_return_clap_errors() {
        let error = Export::from_arg_matches(&clap::ArgMatches::default()).unwrap_err();
        assert_eq!(error.kind(), clap::error::ErrorKind::MissingSubcommand);
        let matches = clap::Command::new("export")
            .subcommand(clap::Command::new("unknown"))
            .try_get_matches_from(["export", "unknown"])
            .unwrap();
        let error = Export::from_arg_matches(&matches).unwrap_err();
        assert_eq!(error.kind(), clap::error::ErrorKind::InvalidSubcommand);
        assert!(error.to_string().contains("export scope"));
    }
}

/// Manage saved sessions without opening a provider connection.
#[derive(Debug, clap::Subcommand)]
pub enum SessionCommand {
    /// Resolve an interrupted deletion before reopening the session
    #[command(
        after_help = "Examples:\n  squad sessions recover <short-id> --action restore\n  squad sessions recover <short-id> --action finish\n  squad sessions recover <short-id> --action later"
    )]
    Recover {
        /// Saved session UUID or unique prefix of at least 8 characters
        id: String,
        /// Restore an uncommitted deletion, finish cleanup, or decide later
        #[arg(long, value_parser=["restore","finish","later"])]
        action: String,
        /// Finish removing saved files from a committed deletion
        #[arg(long, requires = "action")]
        with_files: bool,
    },
    /// List saved sessions (also the default for `squad sessions`)
    #[command(after_help = "Examples:\n  squad sessions list\n  squad sessions list --json")]
    List,
    /// Change a display name without rewriting conversation history
    #[command(
        after_help = "Examples:\n  squad sessions rename <short-id> \"Project notes\"\n  squad sessions rename <short-id> \"Project notes\" --json"
    )]
    Rename {
        /// Saved session UUID or unique prefix of at least 8 characters
        id: String,
        /// New display name (1 to 256 characters; quote names containing spaces)
        name: String,
    },
    /// Rename a saved Tournament selector or its replacement.
    #[command(
        after_help = "Examples:\n  squad sessions rename-member <short-id> old-name new-name"
    )]
    RenameMember {
        /// Saved session UUID or unique prefix of at least 8 characters
        id: String,
        /// Reserved nickname or its current replacement, without @
        old: String,
        /// New, unused member nickname
        new: String,
    },
    /// Delete conversation data, retaining daily spend and exported files
    #[command(
        after_help = "Examples:\n  squad sessions delete <short-id>\n  squad sessions delete <short-id> --yes --json\n  squad sessions delete <short-id> --yes --with-files\nEnter keeps the session at the terminal prompt. JSON never prompts and requires --yes. Daily spend and external exports are retained."
    )]
    Delete {
        /// Saved session UUID or unique prefix of at least 8 characters
        id: String,
        /// Confirm deletion without a terminal prompt (required for scripts)
        #[arg(long)]
        yes: bool,
        /// Also remove files inside the session directory; external exports stay
        #[arg(long)]
        with_files: bool,
    },
}

#[cfg(test)]
#[test]
fn invalid_budget_names_a_valid_repair_and_a_way_out() {
    for value in ["NaN", "-1", "infinity", "oops"] {
        let error = parse_budget(value).unwrap_err();
        for text in ["USD", "recommended", "--max-usd 0", "Cancel"] {
            assert!(error.contains(text), "{error}");
        }
    }
}
