#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]
mod cli;
mod doctor;
mod logging;
mod paths;
mod resource_limits;

use cli::{Cli, Command};
use squad_cli::failure::{PublicCause, PublicPhrase};
use squad_protocol::ErrorCode;
use std::{io::IsTerminal, process::ExitCode};

struct CliFailure {
    code: ErrorCode,
    message: String,
    session_reference: Option<String>,
    public_cause: Option<squad_cli::failure::PublicCause>,
}
impl From<String> for CliFailure {
    fn from(message: String) -> Self {
        Self {
            session_reference: None,
            public_cause: None,
            code: ErrorCode::INTERNAL_ERROR,
            message,
        }
    }
}
impl From<&str> for CliFailure {
    fn from(message: &str) -> Self {
        message.to_owned().into()
    }
}
impl CliFailure {
    /// Opening a room sends no provider request. A price refusal there says so,
    /// even where the diagnostic text is withheld from machine output.
    fn opening(error: squad_cli::room_api::RoomError) -> Self {
        let public_cause = (error.code == ErrorCode::COST_UNKNOWN)
            .then(|| PublicCause::fixed(squad_cli::failure::PublicPhrase::NoListedPrice));
        Self {
            session_reference: None,
            public_cause,
            code: error.code,
            message: error.message,
        }
    }
    fn public(code: ErrorCode, cause: PublicCause) -> Self {
        Self {
            code,
            message: cause.report(),
            public_cause: Some(cause),
            session_reference: None,
        }
    }
    fn session(error: impl Into<squad_cli::sessions::RoomError>) -> Self {
        let error = error.into();
        Self {
            code: error.code,
            message: error.message,
            session_reference: None,
            public_cause: error.public_cause,
        }
    }
    fn configuration(
        errors: &[squad_protocol::config::ConfigError],
        effective: &squad_protocol::config::EffectiveEnvironment,
    ) -> Self {
        match errors.first() {
            Some(error) => Self::public(
                ErrorCode::CONFIG_INVALID,
                PublicCause::configuration(
                    squad_cli::configuration_failure::ConfigurationFailure::from_error(
                        error, effective,
                    ),
                ),
            ),
            None => Self::config("Configuration validation failed".into()),
        }
    }
    fn config(message: String) -> Self {
        Self {
            session_reference: None,
            public_cause: None,
            code: ErrorCode::CONFIG_INVALID,
            message,
        }
    }
}

fn main() -> ExitCode {
    squad_cli::failure::install_panic_boundary();
    let cli = match squad_cli::failure::arguments() {
        Ok(cli) => cli,
        Err(code) => return ExitCode::from(code),
    };
    let json = cli.json
        || matches!(&cli.command, Some(Command::Send(args)) if args.json)
        || matches!(&cli.command, Some(Command::Sessions { json: true, .. }))
        || matches!(&cli.command, Some(Command::Run { command: cli::RunCommand::Plan(args) }) if args.json);
    let result = run(cli);
    squad_tui::startup::discard_handoff();
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            if json {
                let _ = squad_cli::output::Output {
                    quiet: false,
                    json: true,
                    stdout: &mut std::io::stdout(),
                    stderr: &mut std::io::stderr(),
                }
                .failure_cause(
                    None,
                    error.code,
                    &error.message,
                    false,
                    error.session_reference.as_deref(),
                    error.public_cause.as_ref(),
                );
            } else {
                eprintln!(
                    "{}",
                    human_literal(&match &error.public_cause {
                        Some(cause) => squad_cli::failure::render_public(error.code, cause),
                        None => squad_cli::failure::render_with_session(
                            error.code,
                            &error.message,
                            error.session_reference.as_deref()
                        ),
                    })
                );
            }
            ExitCode::from(squad_cli::explain::exit_code(error.code))
        }
    }
}

fn human_text(text: &str) -> String {
    human_literal(&squad_cli::presentation::text(text))
}

fn human_literal(text: &str) -> String {
    let text = squad_tui::markdown::sanitize(text);
    if squad_tui::accessibility::Presentation::detect().ascii {
        squad_tui::accessibility::ascii(&text)
    } else {
        text
    }
}

/// A closed reader (`squad export room | head`) is a normal way to stop, not a
/// crash: leave quietly with success. SIGPIPE stays untouched everywhere else.
fn output_failure(error: std::io::Error) -> CliFailure {
    if error.kind() == std::io::ErrorKind::BrokenPipe {
        std::process::exit(0);
    }
    CliFailure::from("Cannot write output")
}

fn write_stdout(text: &str) -> Result<(), CliFailure> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .map_err(output_failure)
}

fn emit(json: bool, quiet: bool, command: &str, text: &str) -> Result<(), CliFailure> {
    if json {
        squad_cli::output::Output {
            quiet: false,
            json: true,
            stdout: &mut std::io::stdout(),
            stderr: &mut std::io::stderr(),
        }
        .record(serde_json::json!({"type":"command.result", "command":command, "text":text}))
        .map_err(output_failure)?;
    } else if !quiet {
        write_stdout(&human_text(&if matches!(command, "completions" | "man") {
            // Generated static reference text contains no user diagnostics.
            text.to_owned()
        } else {
            squad_protocol::public_failure::redact_text(text)
        }))?;
    }
    Ok(())
}

fn emit_record(value: serde_json::Value) -> Result<(), CliFailure> {
    squad_cli::output::Output {
        quiet: false,
        json: true,
        stdout: &mut std::io::stdout(),
        stderr: &mut std::io::stderr(),
    }
    .record(value)
    .map_err(output_failure)
}

fn runtime_error(error: squad_cli::async_runtime::BuildError) -> CliFailure {
    match error {
        squad_cli::async_runtime::BuildError::InvalidWorkers(value) => {
            CliFailure::public(ErrorCode::CONFIG_INVALID, PublicCause::runtime(value))
        }
        squad_cli::async_runtime::BuildError::Builder(_) => {
            CliFailure::from("Cannot start async runtime")
        }
    }
}

fn run(mut cli: Cli) -> Result<u8, CliFailure> {
    if let Some(Command::Completions { shell }) = cli.command.as_ref() {
        use clap::CommandFactory;
        let mut bytes = Vec::new();
        clap_complete::generate(*shell, &mut Cli::command(), "squad", &mut bytes);
        let text = String::from_utf8(bytes).map_err(|_| "Cannot encode shell completions")?;
        emit(cli.json, cli.quiet, "completions", &text)?;
        return Ok(0);
    }
    if cli.json && matches!(cli.command, None | Some(Command::Setup | Command::Mcp(_))) {
        return Err(CliFailure::public(
            ErrorCode::INVALID_COMMAND,
            PublicCause::fixed(PublicPhrase::HeadlessJson),
        ));
    }
    if matches!(cli.command, Some(Command::Man)) {
        use clap::CommandFactory;
        let mut page = Vec::new();
        clap_mangen::Man::new(Cli::command().version(env!("CARGO_PKG_VERSION")))
            .render(&mut page)
            .map_err(|_| "Cannot write manual page.")?;
        let page = String::from_utf8(page).map_err(|_| "Cannot encode manual page.")?;
        let page = format!(
            "{}\n",
            page.lines()
                .map(str::trim_end)
                .collect::<Vec<_>>()
                .join("\n")
        );
        emit(cli.json, cli.quiet, "man", &page)?;
        return Ok(0);
    }
    // Refuse fullscreen before configuration, setup, session allocation or probes.
    let presentation = squad_tui::accessibility::Presentation::detect();
    if cli.mcp_http.is_none()
        && matches!(cli.command, None | Some(Command::Setup))
        && (cli.plain || !presentation.fullscreen)
    {
        let plain =
            cli.plain || presentation.plain || std::env::var("TERM").as_deref() == Ok("dumb");
        let message = if plain {
            squad_cli::onboarding::PLAIN_HELP.to_owned()
        } else {
            format!(
                "Full-screen UI unavailable: no interactive TTY. {}",
                squad_cli::onboarding::TERMINAL_HELP
            )
        };
        if plain && cli.command.is_none() {
            if !cli.quiet && !cli.json {
                write_stdout(&format!("{message}\n"))?;
            }
            return Ok(0);
        }
        return Err(CliFailure::public(
            ErrorCode::INVALID_COMMAND,
            PublicCause::fixed(if plain {
                PublicPhrase::Plain
            } else {
                PublicPhrase::Fullscreen
            }),
        ));
    }
    if matches!(cli.command, Some(Command::Modes)) {
        let modes = squad_protocol::parser::export_scopes()
            .into_iter()
            .filter(|mode| *mode != "room")
            .collect::<Vec<_>>();
        emit(
            cli.json,
            cli.quiet,
            "modes",
            &format!("{}\n", modes.join("\n")),
        )?;
        return Ok(0);
    }
    if let Some(Command::Ping { yes }) = &cli.command {
        cli.command = Some(Command::Send(cli::Send {
            message: "/ping".into(),
            yes: *yes,
            json: cli.json,
            ..Default::default()
        }));
    }
    let mut plan = None;
    if matches!(cli.command, Some(Command::Run { .. })) {
        let Some(Command::Run {
            command: cli::RunCommand::Plan(mut args),
        }) = cli.command.take()
        else {
            unreachable!()
        };
        if !args.goal.is_empty() || args.file.is_some() {
            args.goal =
                squad_cli::material::read(&args.goal, args.file.as_deref()).map_err(|message| {
                    CliFailure {
                        session_reference: None,
                        public_cause: None,
                        code: ErrorCode::INVALID_COMMAND,
                        message,
                    }
                })?;
        }
        if args.start_over && (args.goal.trim().is_empty() || cli.resume.is_some()) {
            return Err(CliFailure::public(
                ErrorCode::INVALID_COMMAND,
                PublicCause::fixed(PublicPhrase::StartOver),
            ));
        }
        if args
            .output
            .as_ref()
            .is_some_and(|p| !p.to_string_lossy().ends_with("-prd.md"))
        {
            return Err(CliFailure {
                session_reference: None,
                public_cause: None,
                code: ErrorCode::INVALID_COMMAND,
                message: "Plan output must end in -prd.md, for example: squad run plan 'goal' -o service-prd.md".into(),
            });
        }
        cli.command = Some(Command::Send(cli::Send {
            message: "@all plan".into(),
            ..Default::default()
        }));
        plan = Some(args);
    } else if let Some(Command::Send(args)) = &mut cli.command
        && args.confirm_question.is_none()
        && args.cancel_question.is_none()
    {
        args.message =
            squad_cli::material::read(&args.message, args.file.as_deref()).map_err(|message| {
                CliFailure {
                    session_reference: None,
                    public_cause: None,
                    code: ErrorCode::INVALID_COMMAND,
                    message,
                }
            })?;
    }

    if let Some(Command::Theme { command }) = &cli.command {
        let dir = squad_tui::theme::data::config_dir();
        match command {
            cli::ThemeCommand::List => {
                emit(
                    cli.json,
                    cli.quiet,
                    "theme.list",
                    &format!("{}\n", squad_tui::theme::data::names(&dir).join("\n")),
                )?;
                if !cli.quiet && !cli.json {
                    eprintln!(
                        "Next (recommended): squad --theme <name>\nCreate a theme: squad theme new my-theme --from dracula\nDone: this command has exited."
                    );
                }
            }
            cli::ThemeCommand::New { name, from } => {
                let path = squad_cli::themes::create(name, from, &dir)
                    .map_err(|error| CliFailure::public(error.code(), error.public_cause()))?;
                emit(
                    cli.json,
                    cli.quiet,
                    "theme.new",
                    &format!(
                        "Created {}\nNext: edit the file, then squad --theme {name}. squad theme list lists alternatives.\n",
                        path.display()
                    ),
                )?;
            }
        }
        return Ok(0);
    }
    if let Some(addr) = cli.mcp_http {
        match &mut cli.command {
            None => {
                cli.command = Some(Command::Mcp(Box::new(cli::Mcp {
                    http: Some(addr),
                    ..Default::default()
                })))
            }
            Some(Command::Mcp(args)) => args.http = Some(addr),
            _ => {
                return Err("--mcp-http is used alone or with the mcp command"
                    .to_owned()
                    .into());
            }
        }
    }
    let cwd =
        std::env::current_dir().map_err(|_| "Cannot resolve working directory.".to_owned())?;
    // One snapshot is passed to the sole configuration loader. Terminal detection
    // below reads only terminal variables, never application configuration.
    let (mut environment, environment_errors) =
        squad_protocol::config::snapshot_environment(std::env::vars_os());
    if cli.no_catalog_update {
        environment.insert("SQUAD_CATALOG".into(), "off".into());
    }
    if cli.skip_ping {
        environment.insert("SQUAD_PING".into(), "off".into());
    }
    if cli.force_ping {
        environment.insert("SQUAD_PING".into(), "force".into());
    }
    let mut options = squad_protocol::config::LoadOptions::from_environment(cwd, &environment);
    options.env_file = cli.env_file;
    options.data_dir = cli.data_dir;
    let mut effective = squad_protocol::config::EffectiveEnvironment::load(&options, &environment);
    effective.errors.extend(environment_errors);
    // Catalog discovery needs neither credentials nor a room/session allocation.
    if let Some(Command::Catalog { refresh, command }) = &cli.command {
        if !effective.errors.is_empty() {
            return Err(CliFailure::configuration(&effective.errors, &effective));
        }
        if let Some(squad_cli::args::CatalogCommand::Prove {
            free,
            cheap,
            model_ids,
            max_usd,
        }) = command
        {
            let config = effective
                .validate(&options)
                .map_err(|errors| match errors.first() {
                    Some(error) => CliFailure::public(
                        ErrorCode::CONFIG_INVALID,
                        PublicCause::configuration(
                            squad_cli::configuration_failure::ConfigurationFailure::from_error(
                                error, &effective,
                            ),
                        ),
                    ),
                    None => CliFailure::config("Configuration validation failed".into()),
                })?;
            if !cli.quiet && !cli.json {
                eprintln!(
                    "Contest proof: four checks per model; paid calls require --max-usd.\n> Wait for the model check results (default, automatic)\n  Ctrl+C  Cancel and exit; completed requests remain accounted."
                );
            }
            let output = squad_cli::async_runtime::build()
                .map_err(runtime_error)?
                .block_on(squad_cli::catalog::prove_typed(
                    &config,
                    *free,
                    *cheap,
                    model_ids,
                    *max_usd,
                    !cli.quiet && !cli.json,
                ))
                .map_err(|error| match error {
                    squad_cli::catalog::ProofFailure::Cancelled => CliFailure::public(
                        ErrorCode::WORK_CANCELLED,
                        PublicCause::fixed(PublicPhrase::ProofCancelled),
                    ),
                    squad_cli::catalog::ProofFailure::Retired(cause) => {
                        CliFailure::public(ErrorCode::UNAVAILABLE, cause)
                    }
                    squad_cli::catalog::ProofFailure::Other(diagnostic) => {
                        CliFailure::from(diagnostic)
                    }
                })?;
            let human = output
                .split("\nRFC 7396 JSON merge patch for catalog.json:")
                .next()
                .unwrap_or(&output);
            emit(
                cli.json,
                cli.quiet,
                "catalog.prove",
                if cli.json { &output } else { human },
            )?;
            return Ok(0);
        }
        let root = effective.data_dir(&options).map_err(|e| e.to_string())?;
        let mut catalog_options = squad_agents::catalog::LoadOptions::new(root);
        catalog_options.enabled = effective.catalog_enabled() && !cli.no_catalog_update;
        catalog_options.refresh = *refresh;
        if !cli.quiet && !cli.json {
            eprintln!("Loading model catalog");
        }
        let catalog = squad_cli::async_runtime::build()
            .map_err(runtime_error)?
            .block_on(squad_cli::catalog::load_catalog(
                &catalog_options,
                &environment,
            ));
        emit(
            cli.json,
            cli.quiet,
            "catalog",
            &squad_cli::catalog::render(&catalog),
        )?;
        return Ok(0);
    }
    let mut config = effective.validate(&options).map_err(|mut errors| {
        // The snapshot blanks invalid UTF-8 values to keep them out of diagnostics.
        // Preserve the specific encoding error without claiming the key is missing.
        if errors.iter().any(|error| {
            matches!(error,
            squad_protocol::config::ConfigError::NonUtf8Environment(name)
                if name == "OPENROUTER_API_KEY")
        }) {
            errors.retain(|error| {
                !matches!(error, squad_protocol::config::ConfigError::MissingApiKey)
            });
        }
        errors
    });
    // A process credential is not a saved model choice. Fresh interactive
    // launches must scan and select a roster before resolving paid defaults.
    let first_model_setup = cli.resume.is_none()
        && config.as_ref().is_ok_and(|config| {
            config.agents.iter().all(|agent| {
                effective.source(&format!(
                    "SQUAD_MODEL_{}",
                    agent.nick.as_str().to_ascii_uppercase()
                )) == squad_protocol::config::VariableSource::Default
            })
        });
    let needs_setup = first_model_setup
        || config.as_ref().err().is_some_and(|errors| {
            errors.iter().any(|e| {
                matches!(
                    e,
                    squad_protocol::config::ConfigError::MissingApiKey
                        | squad_protocol::config::ConfigError::InvalidApiKey
                )
            })
        });
    if matches!(cli.command, Some(Command::Setup))
        || (cli.command.is_none()
            && needs_setup
            && std::io::stdin().is_terminal()
            && std::io::stdout().is_terminal())
    {
        if !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
            return Err(CliFailure::config("Setup requires a terminal. Run `squad setup` in an interactive terminal to configure OPENROUTER_API_KEY.".into()));
        }
        // A credential-only file is not roster consent. Carry its accepted
        // credential in memory while starting the fresh model-choice flow.
        if first_model_setup
            && let Ok(accepted) = &config
            && let Ok(header) = accepted.openrouter_api_key.authorization_header()
            && let Ok(value) = header.to_str()
            && let Some(key) = value.strip_prefix("Bearer ")
        {
            environment.insert("OPENROUTER_API_KEY".into(), key.to_owned());
        }
        let saved = squad_cli::async_runtime::build()
            .map_err(runtime_error)?
            .block_on(squad_cli::wizard::run(
                &options,
                &environment,
                if first_model_setup {
                    None
                } else {
                    config.as_ref().ok()
                },
                false,
            ))?;
        let Some(saved) = saved else {
            return Ok(squad_cli::wizard::quit_exit_code());
        };
        if let Some(id) = saved.resume {
            cli.resume = Some(id);
        }
        environment = saved.environment;
        options.env_file = Some(saved.path);
        effective = squad_protocol::config::EffectiveEnvironment::load(&options, &environment);
        config = effective.validate(&options);
        if matches!(cli.command, Some(Command::Setup)) {
            cli.command = None;
        }
    }
    if let Ok(config) = &mut config {
        if cli.skip_ping {
            config.ping.enabled = false;
        }
        if cli.force_ping {
            config.ping.enabled = true;
            config.ping.force = true;
        }
    }
    let diagnostic = matches!(
        cli.command,
        Some(Command::Doctor { .. } | Command::Models | Command::Sessions { .. })
    );
    if !diagnostic
        && !matches!(cli.command, Some(Command::Export(_) | Command::Mcp(_)))
        && let Err(errors) = &config
    {
        return Err(CliFailure::configuration(errors, &effective));
    }
    if cli.command.is_none()
        && cli.resume.is_none()
        && !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal())
    {
        return Err(CliFailure::public(
            ErrorCode::INVALID_COMMAND,
            PublicCause::fixed(PublicPhrase::Fullscreen),
        ));
    }
    let root = effective.data_dir(&options);
    let log_dir = root.as_ref().ok().cloned();
    let writing_data =
        config.is_ok() && matches!(cli.command, None | Some(Command::Send(_) | Command::Mcp(_)));
    let mut writer_notice = match &root {
        Ok(root) => squad_cli::writer_version::observe(root, env!("CARGO_PKG_VERSION"), false)
            .map_err(|_| "Could not read data directory writer version.")?,
        _ => None,
    };
    if !cli.quiet
        && !cli.json
        && !writing_data
        && let Some(notice) = &writer_notice
    {
        eprintln!("{}", human_text(&squad_cli::failure::notice(notice)));
    }

    if let Some(Command::Sessions { json, command }) = &cli.command {
        let root = root.map_err(|error| error.to_string())?;
        use squad_cli::args::SessionCommand;
        let outcome = match command {
            Some(SessionCommand::Recover {id,action,with_files}) => squad_cli::sessions::recover_with_files(&root,id,action,*with_files),
            Some(SessionCommand::Rename { id, name }) => {
                squad_cli::sessions::rename(&root, id, name).map(|()| format!("Renamed session {id} to {}.", name.trim()))
            }
            Some(SessionCommand::RenameMember { id, old, new }) => {
                squad_cli::sessions::rename_member(&root, id, old, new)
                    .map(|()| format!("Renamed saved member @{old} to @{new}."))
            }
            Some(SessionCommand::Delete { id, yes, with_files }) => {
                let session = squad_cli::sessions::select_named(&root, id).map_err(CliFailure::session)?;
                if !yes {
                    if *json || !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
                        return Err(CliFailure::public(ErrorCode::INVALID_COMMAND, PublicCause::fixed(PublicPhrase::DeleteConfirmation)));
                    }
                    let rows = squad_cli::sessions::list(&root).map_err(CliFailure::session)?;
                    let name = rows.iter().find(|r| r.id == session.id).map(|r| r.name.as_str()).unwrap_or(id);
                    eprintln!("{}", human_text(&format!("Delete session {name} ({})? {}\n{}\nType delete to confirm; Enter keeps it:", session.id, if *with_files { "Also remove session directory files." } else { "Keep saved files." }, squad_cli::sessions::files_location(&root, &session.id))));
                    let mut answer = String::new();
                    std::io::stdin().read_line(&mut answer).map_err(|e| e.to_string())?;
                    if answer.trim() != "delete" { return Ok(0); }
                }
                Ok(squad_cli::sessions::delete_presented(&root, id, *with_files).map_err(|failure|match failure {
                    squad_cli::sessions::SessionFailure::Public {error,cause} => CliFailure {code:error.code,message:error.message,session_reference:None,public_cause:Some(cause)},
                    squad_cli::sessions::SessionFailure::Private(error) => CliFailure::session(error),
                })?)
            }
            _ => Ok(String::new()),
        }.map_err(CliFailure::session)?;
        if !outcome.is_empty() {
            // Lifecycle commands also write data. The advisory read above has
            // already displayed any downgrade notice; retain the highest writer.
            if !matches!(command,Some(SessionCommand::Recover{action,..}) if action=="later") {
                squad_cli::writer_version::observe(&root, env!("CARGO_PKG_VERSION"), true)
                    .map_err(|_| "Could not record data directory writer version.")?;
            }
            if *json {
                emit_record(serde_json::json!({"type":"session.updated","message":outcome}))?;
            } else {
                emit(false, cli.quiet, "session.updated", &outcome)?;
            }
            return Ok(0);
        }
        let listed = if cli.quiet {
            squad_cli::sessions::list_silent(&root)
        } else if *json {
            squad_cli::sessions::list_json(&root)
        } else {
            squad_cli::sessions::list(&root)
        };
        let sessions = listed.map_err(CliFailure::session)?;
        if *json {
            emit_record(serde_json::json!({"type":"sessions","sessions":sessions}))?;
        } else {
            emit(
                false,
                cli.quiet,
                "sessions",
                &squad_cli::sessions::render(&sessions),
            )?;
        }
        return Ok(0);
    }
    let skip_selection = cli.resume.is_none()
        && ((matches!(cli.command, Some(Command::Mcp(_))) && config.is_err())
            || (diagnostic
                && root.as_ref().map_or(true, |root| {
                    !root.join("sessions.db").exists()
                        && !root.join("squad.db").exists()
                        && !root.join("sessions").exists()
                })));
    if !skip_selection
        && !matches!(cli.command, Some(Command::Doctor { .. }))
        && let Ok(root) = &root
    {
        squad_cli::sessions::preflight_format(
            root,
            cli.resume.as_deref(),
            cli.resume.is_none() && cli.command.is_none(),
        )
        .map_err(CliFailure::session)?;
        squad_core::room::check_data_dir(root).map_err(|error| CliFailure {
            session_reference: None,
            public_cause: None,
            code: error.code,
            message: error.message,
        })?;
    }
    let mut selection_problem = None;
    let session = if skip_selection {
        None
    } else {
        let root = root.map_err(|error| error.to_string())?;
        let selected = if plan.as_ref().is_some_and(|p| p.start_over) {
            squad_cli::sessions::select(&root, None, true)
        } else if matches!(cli.command, Some(Command::Send(_) | Command::Mcp(_))) {
            squad_cli::sessions::select_or_create(&root, cli.resume.as_deref())
        } else {
            squad_cli::sessions::select(&root, cli.resume.as_deref(), cli.command.is_none())
        };
        match selected {
            Ok(session) => Some(session),
            Err(error)
                if diagnostic
                    && cli.resume.is_none()
                    && error.code == ErrorCode::SESSION_NOT_FOUND
                    && error.message == squad_cli::onboarding::NO_SESSIONS =>
            {
                None
            }
            Err(error) if matches!(cli.command, Some(Command::Doctor { .. })) => {
                selection_problem = Some(error.message);
                None
            }
            Err(error) => {
                return Err(CliFailure::session(error));
            }
        }
    };
    if !diagnostic && let Some(session) = &session {
        squad_store::session_lifecycle::ensure_resumable(&session.data_dir).map_err(|error| {
            CliFailure {
                session_reference: None,
                public_cause: None,
                code: error.domain_code().unwrap_or(ErrorCode::NOT_READY),
                message: error.to_string(),
            }
        })?;
    }
    let mut startup_allocation = if cli.command.is_none() && cli.resume.is_none() {
        log_dir
            .as_ref()
            .zip(session.as_ref())
            .map(|(root, session)| squad_cli::sessions::StartupAllocation::new(root, session))
    } else {
        None
    };
    if let Some(allocation) = &startup_allocation {
        squad_tui::terminal::set_startup_exit_cleanup(Some(allocation.exit_cleanup()));
    }
    // Selection can fail without creating a session (for example send -r on an
    // empty directory). Do not stamp writer metadata on those read-only failures.
    if writing_data
        && session.is_some()
        && let Some(root) = &log_dir
    {
        writer_notice = squad_cli::writer_version::observe(root, env!("CARGO_PKG_VERSION"), true)
            .map_err(|_| CliFailure { session_reference: None, public_cause: None,
                code: ErrorCode::DATA_DIR_NOT_WRITABLE,
                message: "Could not save data directory writer version. Retry or use --data-dir /path/to/separate-folder.".into(),
            })?;
        if !cli.quiet
            && !cli.json
            && let Some(notice) = &writer_notice
        {
            eprintln!("{}", human_text(&squad_cli::failure::notice(notice)));
        }
    }
    if let Some(session) = &session {
        for notice in &session.notices {
            if !cli.quiet && !cli.json {
                eprintln!("{}", human_text(&squad_cli::failure::notice(notice)));
            }
        }
        options.data_dir = Some(session.data_dir.clone());
        if let Ok(config) = &mut config {
            config.data_dir = session.data_dir.clone();
            // Send and MCP reuse the newest session without requiring -r.
            // Every reused room must retain its saved roster, while credentials
            // and budget preferences continue to come from this launch.
            if cli.resume.is_some()
                || matches!(cli.command, Some(Command::Send(_) | Command::Mcp(_)))
            {
                squad_cli::sessions::restore_config(config).map_err(|error| CliFailure {
                    session_reference: None,
                    public_cause: None,
                    code: error.code,
                    message: error.message,
                })?;
            }
        }
    }
    let mut upgrade_notice =
        if matches!(cli.command, None | Some(Command::Send(_) | Command::Mcp(_))) {
            if let Ok(config) = &config {
                // An explicitly saved copy of the shipped roster needs the
                // same fee disclosure as an implicit legacy default roster.
                let configured_default_roster = config.agents.len()
                    == squad_protocol::config::DEFAULT_MODELS.len()
                    && squad_protocol::config::DEFAULT_MODELS
                        .iter()
                        .all(|(nick, model)| {
                            config.agents.iter().any(|agent| {
                                agent.nick.as_str().eq_ignore_ascii_case(nick)
                                    && agent.model == *model
                            })
                        });
                let default_roster = config
                    .agents
                    .iter()
                    .any(|a| a.nick.as_str() == "perplexity")
                    && (effective.source("SQUAD_MODEL_PERPLEXITY")
                        == squad_protocol::config::VariableSource::Default
                        || configured_default_roster);
                squad_cli::onboarding::perplexity_upgrade_notice(
                    log_dir.as_deref().unwrap_or(&config.data_dir),
                    default_roster,
                )
                .map_err(|_| "Could not save upgrade notice state.")?
            } else {
                None
            }
        } else {
            None
        };
    if let Some(notice) = &upgrade_notice
        && !cli.quiet
        && !cli.json
    {
        eprintln!("{}", human_text(&squad_cli::failure::notice(notice)));
    }
    if let Some(notice) = writer_notice {
        upgrade_notice = Some(match upgrade_notice {
            Some(existing) => format!("{notice}\n{existing}"),
            None => notice,
        });
    }
    if let Some(Command::Export(export)) = &cli.command {
        let data_dir = effective
            .data_dir(&options)
            .map_err(|error| error.to_string())?;
        let mut bytes = Vec::new();
        squad_cli::export::run_with_prompt(&data_dir, export, &mut bytes, !cli.json && !cli.quiet)
            .map_err(|error| CliFailure {
                session_reference: None,
                public_cause: None,
                code: error.code,
                message: error.message,
            })?;
        // A saved filename is a filesystem value, not a protocol reference.
        // Keep it copyable even when it contains UUIDs or non-ASCII characters.
        if !cli.json && export.output.is_some() {
            if !cli.quiet {
                write_stdout(&squad_tui::markdown::sanitize(&String::from_utf8_lossy(
                    &bytes,
                )))?;
            }
            return Ok(0);
        }
        if cli.json {
            emit(true, cli.quiet, "export", &String::from_utf8_lossy(&bytes))?;
        } else if !cli.quiet {
            let body = squad_cli::presentation::document(&String::from_utf8_lossy(&bytes));
            write_stdout(&human_literal(&body))?;
        }
        return Ok(0);
    }
    if let Some(Command::Models) = &cli.command {
        if let Err(errors) = &config {
            let errors: Vec<_> = errors
                .iter()
                .filter(|error| {
                    !matches!(error, squad_protocol::config::ConfigError::MissingApiKey)
                })
                .cloned()
                .collect();
            if !errors.is_empty() {
                return Err(CliFailure::configuration(&errors, &effective));
            }
        }
        let data_dir = effective
            .data_dir(&options)
            .map_err(|error| error.to_string())?;
        emit(
            cli.json,
            cli.quiet,
            "models",
            &squad_cli::models::run(&data_dir, config.as_ref().ok())?,
        )?;
        return Ok(0);
    }
    if let Some(Command::Doctor {
        env: show_env,
        online,
        setup_status,
    }) = cli.command
    {
        let mut report = doctor::run(
            &config,
            &options,
            &effective,
            &|name| std::env::var_os(name),
            std::io::stdin().is_terminal() && std::io::stdout().is_terminal(),
            crossterm::terminal::size().ok(),
            show_env,
        );
        if let Some(problem) = selection_problem {
            report
                .text
                .push_str(&format!("Session selection: FAIL - {problem}\nFix: run squad to create a session, or squad -r <id> with a listed session.\n"));
            report.code = 1;
            report.missing_key_only = false;
            report.text = report.text.replace("Overall: PASS", "Overall: FAIL");
        }
        if let Some(session) = &session {
            for notice in &session.notices {
                report.text.push_str(&format!("{notice}\n"));
            }
        }
        #[cfg(unix)]
        if let Some(root) = &log_dir {
            use std::os::unix::fs::PermissionsExt;
            if std::fs::metadata(root).is_ok_and(|m| m.permissions().mode() & 0o077 != 0) {
                report.text.push_str("Root data directory: WARN - group/world access enabled; restrict the selected root directory to mode 0700 before storing private work.\n");
            }
        }
        if let Ok(root) = effective.data_dir(&options) {
            let mut catalog_options = squad_agents::catalog::LoadOptions::new(root);
            catalog_options.enabled = false; // Doctor inspects local copies; catalog --refresh fetches.
            let catalog = squad_cli::async_runtime::build()
                .map_err(runtime_error)?
                .block_on(squad_cli::catalog::load_catalog(
                    &catalog_options,
                    &environment,
                ));
            let status = if effective.catalog_enabled() && !cli.no_catalog_update {
                format!(
                    "{} free models available locally (updates not checked)",
                    catalog.candidates.len()
                )
            } else {
                catalog.status.to_string()
            };
            report.text.push_str(&format!("Model catalog: {status}\n"));
            if effective.catalog_enabled() && !cli.no_catalog_update {
                report
                    .text
                    .push_str("Catalog network check not run; use squad catalog --refresh.\n");
            }
        }
        if online {
            report.text = report
                .text
                .replace("Online checks not run (use --online).\n", "");
            if let Ok(config) = &config {
                let checks = squad_cli::async_runtime::build()
                    .map_err(runtime_error)?
                    .block_on(doctor::online(
                        config,
                        effective.catalog_enabled() && !cli.no_catalog_update,
                    ));
                report.code |= checks.code;
                report.text.push_str(&checks.text);
            } else {
                report.text.push_str("Online checks: SKIPPED - fix invalid configuration first, then run squad doctor --online.\n");
            }
        }
        // Keep the verdict immediately before closing guidance after every check.
        report.text = report
            .text
            .replace("Overall: PASS\n", "")
            .replace("Overall: FAIL\n", "");
        report.text.push_str(if report.code == 0 {
            "Overall: PASS\n"
        } else {
            "Overall: FAIL\n"
        });
        report
            .text
            .push_str(&doctor::summary(&report.text, report.code));
        emit(cli.json, cli.quiet, "doctor", &report.text)?;
        if setup_status && !cli.json {
            let status = if report.code == 0 {
                "ready"
            } else if report.missing_key_only {
                "missing_api_key"
            } else {
                "failed"
            };
            write_stdout(&format!("SQUAD_DOCTOR_STATUS={status}\n"))?;
        }
        // Doctor never opens the room, so there are no bus events to record; the
        // log is still created (owner-only) so the flag is honored consistently.
        if let Some(path) = &cli.bus_log {
            squad_cli::buslog::BusLog::open(path, cli.bus_log_bodies, Vec::new())?;
        }
        if cli.json
            && let Err(errors) = &config
        {
            return Err(CliFailure::configuration(errors, &effective));
        }
        return Ok(report.code);
    }
    if let Some(Command::Mcp(args)) = cli.command {
        if cli.bus_log.is_some() {
            return Err(CliFailure::config(
                "--bus-log is not supported in MCP mode".into(),
            ));
        }
        let config =
            config.map_err(|errors| squad_cli::onboarding::config_errors(&errors, &options));
        let stdio = args.http.is_none();
        let runtime = squad_cli::async_runtime::build().map_err(runtime_error)?;
        let result = runtime.block_on(squad_cli::mcp::run(config, *args));
        if stdio {
            // The blocking stdio fallback can leave a read pending until EOF.
            // The MCP service and room have completed their shutdown by now.
            runtime.shutdown_timeout(std::time::Duration::from_secs(1));
        }
        return result.map(|()| 0).map_err(|message| CliFailure {
            session_reference: None,
            public_cause: None,
            code: ErrorCode::UNAVAILABLE,
            message,
        });
    }
    let mut config = config.map_err(|errors| CliFailure::configuration(&errors, &effective))?;
    resource_limits::warn_if_low(config.agents.len());
    config.guided_menus = if cli.expert {
        Some(false)
    } else if cli.guided {
        Some(true)
    } else {
        None
    };
    squad_core::room::check_data_dir(&config.data_dir).map_err(|error| CliFailure {
        session_reference: None,
        public_cause: None,
        code: error.code,
        message: error.message,
    })?;
    let bus_log = cli
        .bus_log
        .as_deref()
        .map(|path| {
            squad_cli::buslog::BusLog::open(
                path,
                cli.bus_log_bodies,
                logging::secrets(&config.openrouter_api_key)?,
            )
        })
        .transpose()?;
    logging::init_with_bus(
        log_dir.as_deref().unwrap_or(&config.data_dir),
        logging::level(config.log_level),
        &config.openrouter_api_key,
        bus_log.as_ref(),
    )?;
    tracing::info!("CLI initialized");
    if cli.command.is_none() && !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal())
    {
        return Err(CliFailure::public(
            ErrorCode::INVALID_COMMAND,
            PublicCause::fixed(PublicPhrase::Fullscreen),
        ));
    }
    let mut startup = if cli.command.is_none() {
        Some(
            squad_tui::startup::StartupSession::begin_with_notice(&config, upgrade_notice)
                .map_err(|_| "Terminal application failed.")?,
        )
    } else {
        None
    };
    let runtime = squad_cli::adapter::Runtime {
        config: config.clone(),
    };
    let interactive = cli.command.is_none();
    let mut exit_session = session.as_ref().map(|s| s.id.clone());
    let result = squad_cli::async_runtime::build()
        .map_err(runtime_error)?
        .block_on(async {
            if let Some(startup) = &mut startup {
                startup.set_catalog_status(Some("Loading model catalog".into()));
                startup
                    .redraw()
                    .map_err(|_| CliFailure::from("Cannot draw startup catalog."))?;
                let catalog = startup
                    .wait_catalog(squad_cli::catalog::for_setup(
                        &options,
                        &environment,
                        &config.openrouter_base_url,
                    ))
                    .await;
                let catalog = match catalog {
                    Ok(Some(catalog)) => catalog,
                    Ok(None) => return Ok(130),
                    Err(error) => {
                        if let Some(signal) = error
                            .get_ref()
                            .and_then(|e| e.downcast_ref::<squad_tui::startup::Interrupted>())
                        {
                            return Ok((128 + signal.0) as u8);
                        }
                        return Err(CliFailure::from("Cannot read startup catalog input."));
                    }
                };
                startup.set_catalog_status(Some(squad_cli::catalog::status_line(
                    &catalog,
                    &config.openrouter_base_url,
                )));
            }
            let result = match cli.command {
                None => runtime
                    .interactive_started(
                        config,
                        startup.expect("interactive startup"),
                        session.as_ref().map(|s| s.id.clone()),
                        &environment,
                    )
                    .await
                    .map(|(code, id)| {
                        exit_session = id;
                        code
                    }),
                Some(Command::Send(args)) => {
                    let json = plan.as_ref().map_or(args.json, |p| p.json);
                    if !cli.quiet && !json && std::io::stderr().is_terminal() {
                        eprintln!("Resolving {} models...", config.agents.len() + 1);
                    }
                    let mut stdout = std::io::stdout();
                    let mut human_stdout = squad_tui::accessibility::TextOutput { inner: std::io::stdout(), ascii: presentation.ascii };
                    let mut human_stderr = squad_tui::accessibility::TextOutput { inner: std::io::stderr(), ascii: presentation.ascii };
                    let mut sink_out = std::io::sink();
                    let mut output = squad_cli::output::Output {
                        quiet: cli.quiet,
                        json,
                        stdout: if cli.quiet && !json {
                            &mut sink_out
                        } else if json {
                            &mut stdout
                        } else {
                            &mut human_stdout
                        },
                        stderr: &mut human_stderr,
                    };
                    if let Some(plan) = &plan {
                        if cli.force_ping {return Err(CliFailure::public(ErrorCode::INVALID_COMMAND,PublicCause::fixed(PublicPhrase::PlanPing)));}
                        let interrupt = squad_cli::interruption::interrupted();
                        tokio::pin!(interrupt);
                        let room = tokio::select! {
                            biased;
                            signal = &mut interrupt => return signal.map(|()| 130).map_err(|_| CliFailure { session_reference: None, public_cause: None, code: ErrorCode::NOT_READY, message: "Cannot install interrupt handler".into() }),
                            room = squad_cli::deferred::DeferredRoom::open(config,true) => room.map_err(CliFailure::opening)?,
                        };
                        return squad_cli::plan::run_until(&room, plan, &mut output, session.as_ref().map(|s| s.id.as_str()), interrupt)
                            .await
                            .map_err(|e| CliFailure { session_reference: None, public_cause: e.public_cause,
                                code: e.error.code,
                                message: e.error.message,
                            });
                    }
                    let existing_review = args.confirm_question.is_some() || args.cancel_question.is_some();
                    let ping = args.message.trim() == "/ping";
                    if ping && args.no_wait {
                        return Err(CliFailure::public(ErrorCode::INVALID_COMMAND, PublicCause::fixed(PublicPhrase::PingNoWait)));
                    }
                    use squad_protocol::parser::lexer::{TokenKind, tokenize};
                    let contest = args.quote.is_empty() && !args.message.trim_start().starts_with('/')
                        && tokenize(&args.message).is_ok_and(|tokens| tokens.iter().any(|token|
                            matches!(&token.kind, TokenKind::Command(verb) if matches!(
                                verb.as_str(), "tournament" | "forge" | "negative_nancy" | "blow_it_up"))));
                    let exact_review = existing_review || ping || ((contest || args.yes || args.yes_paid) && !args.no_wait && !cli.force_ping);
                    if args.max_usd.is_some() || exact_review {
                        if cli.force_ping {return Err(CliFailure::public(ErrorCode::INVALID_COMMAND,PublicCause::fixed(PublicPhrase::BudgetPing)));}
                        let interrupt=tokio::signal::ctrl_c();tokio::pin!(interrupt);
                        let mut room=tokio::select!{biased;signal=&mut interrupt=>return signal.map(|()|130).map_err(|_|CliFailure { session_reference: None, public_cause: None, code:ErrorCode::NOT_READY,message:"Cannot install interrupt handler".into()}),room=squad_cli::deferred::DeferredRoom::open_for_send(config,args.max_usd.is_some())=>room.map_err(CliFailure::opening)?};
                        room.replay_env_file = options.env_file.as_ref().map(|path| std::path::absolute(path).unwrap_or_else(|_| path.clone()));
                        room.replay_no_catalog_update = cli.no_catalog_update;
                        room.replay_skip_ping = cli.skip_ping;
                        room.replay_raw_stdio = true;
                        return squad_cli::send::run_until(&room,&args,&mut output,||None,interrupt).await.map_err(|e|CliFailure { session_reference: None, public_cause: None, code:e.code,message:e.message});
                    }
                    // The send executor reads approval asynchronously so SIGINT
                    // can cancel an unpaid preflight while stdin stays open.
                    squad_cli::lifecycle::send(&runtime, config, &args, &mut output, || None)
                    .await
                }
                _ => unreachable!(),
            };
            result.map_err(|e| CliFailure { session_reference: None, public_cause: None,
                code: e.code,
                message: e.message,
            })
        });
    if matches!(&result, Ok(0))
        && let Some(allocation) = &mut startup_allocation
    {
        allocation.preserve();
    }
    if interactive && matches!(&result, Ok(0)) {
        let id = exit_session.clone().expect("interactive session");
        let short = log_dir
            .as_deref()
            .and_then(|root| squad_cli::sessions::list(root).ok())
            .map(|all| {
                let ids: Vec<String> = all.into_iter().map(|s| s.id).collect();
                squad_cli::sessions::short_id(&id, &ids)
            })
            .unwrap_or(id);
        eprintln!("{}", human_text(&squad_cli::sessions::exit_hint(&short)));
    }
    result.map_err(|mut error| {
        error.session_reference = exit_session;
        error
    })
}

#[cfg(test)]
mod runtime_source_tests {
    #[test]
    fn builder_invalid_input_does_not_certify_its_display() {
        let error = super::runtime_error(squad_cli::async_runtime::BuildError::Builder(
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "BUILDER_PRIVATE_CAUSE_CANARY_791",
            ),
        ));
        assert!(error.public_cause.is_none());
        assert!(!error.message.contains("BUILDER_PRIVATE_CAUSE_CANARY_791"));
    }
}
