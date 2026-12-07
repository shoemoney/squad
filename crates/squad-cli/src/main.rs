use clap::Parser;
use squad::{cli::*, config, doctor, setup, tui, web};
use std::{io::IsTerminal, process::ExitCode};

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn options(cli: &Cli) -> Result<config::LoadOptions, String> {
    Ok(config::LoadOptions {
        env_file: cli.env_file.clone(),
        working_dir: std::env::current_dir()
            .map_err(|_| "Cannot resolve the working directory.")?,
    })
}

fn runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|_| "Cannot start the async runtime.".to_owned())
}

/// The process environment plus the lines of the env file Squad will read (`--env-file`, else
/// `./.env`, else the config directory's). A variable already in the environment wins. A missing
/// or broken file adds nothing here; `config::load` reports it next.
fn with_env_file(
    cli: &Cli,
    env: &std::collections::BTreeMap<String, String>,
) -> std::collections::BTreeMap<String, String> {
    let mut merged = env.clone();
    let Ok(options) = options(cli) else {
        return merged;
    };
    if let Ok(Some(path)) = config::select_file(&options, env)
        && let Ok(text) = std::fs::read_to_string(&path)
        && let Ok(entries) = config::parse_env(&text, &path)
    {
        for (key, value) in entries {
            merged.entry(key).or_insert(value);
        }
    }
    merged
}

/// `squad -w` and `squad web`: check every option first, so a refusal names everything missing.
fn run_web(
    cli: &Cli,
    scope: web::WebBind,
    env: &std::collections::BTreeMap<String, String>,
) -> Result<u8, String> {
    let merged = with_env_file(cli, env);
    let validated = web::validate_options(&cli.web_options(), &merged).map_err(|problems| {
        let name = match scope {
            web::WebBind::Local => "-w local",
            web::WebBind::All => "-w all",
        };
        let mut text = format!("Squad web: `{name}` cannot start. Fix these and run it again:\n");
        for problem in problems {
            text.push_str(&format!("  - {problem}\n"));
        }
        text.trim_end().to_owned()
    })?;
    let config = config::load(&options(cli)?, env).map_err(render_errors)?;
    runtime()?.block_on(web::run(config, validated, cli.open.clone()))
}

fn run(cli: Cli) -> Result<u8, String> {
    let env = config::process_env();
    if cli.web.is_some() && cli.command.is_some() {
        return Err(
            "-w starts the web front end by itself; it cannot be combined with another command."
                .to_owned(),
        );
    }
    match cli.web_scope() {
        Some(scope) => return run_web(&cli, scope, &env),
        None if cli.web_args.any() => {
            return Err("--port, --no-open, --web-allow-path, --tls-cert, --tls-key, --public-origin and --web-token-file only work with -w (or `squad web`).".to_owned());
        }
        None => {}
    }
    match &cli.command {
        Some(Command::Web { .. }) => unreachable!("handled by web_scope"),
        Some(Command::Theme { command }) => {
            let dir = squad_ui::theme::data::config_dir();
            match command {
                ThemeCommand::List => {
                    println!("{}", squad_ui::theme::data::names(&dir).join("\n"));
                    eprintln!(
                        "Use one with: squad --theme <name>   Create one: squad theme new my-theme --from dracula"
                    );
                }
                ThemeCommand::New { name, from } => {
                    let path = squad_ui::theme::data::starter(name, from, &dir)?;
                    println!(
                        "Created {}\nEdit it, then run: squad --theme {name}",
                        path.display()
                    );
                }
            }
            Ok(0)
        }
        Some(Command::Doctor { online }) => {
            let (text, code) = runtime()?.block_on(doctor::run(&options(&cli)?, &env, *online));
            print!("{text}");
            Ok(code)
        }
        Some(Command::Mcp(args)) => {
            let config = config::load(&options(&cli)?, &env).map_err(render_errors)?;
            let rt = runtime()?;
            let served = rt.block_on(squad::mcp::run(
                config,
                squad::mcp::Serve {
                    http: args.http,
                    allow_remote: args.allow_remote,
                    public_url: args.public_url.clone(),
                    token_file: args.token_file.clone(),
                    allow_path: args.allow_path.clone(),
                    allow_self_confirm: args.allow_self_confirm,
                },
            ));
            // A read of stdin cannot be cancelled; do not wait for it.
            rt.shutdown_timeout(std::time::Duration::from_secs(2));
            served.map(|()| 0)
        }
        Some(Command::Setup) => {
            need_terminal()?;
            setup::run(&options(&cli)?, &env).map(|_| 0)
        }
        None => {
            let options = options(&cli)?;
            let config = match config::load(&options, &env) {
                Ok(config) => config,
                Err(errors)
                    if errors.contains(&config::ConfigError::MissingApiKey)
                        && std::io::stdin().is_terminal()
                        && std::io::stdout().is_terminal() =>
                {
                    // First run: collect the key, then continue.
                    if setup::run(&options, &env)?.is_none() {
                        return Ok(130);
                    }
                    config::load(&options, &env).map_err(render_errors)?
                }
                Err(errors) => return Err(render_errors(errors)),
            };
            need_terminal()?;
            let open = cli.open.clone().map(|folder| tui::Open {
                folder,
                idea: cli.idea.clone(),
            });
            runtime()?.block_on(tui::run(config, open, cli.yolo))
        }
    }
}

fn need_terminal() -> Result<(), String> {
    let presentation = squad_ui::accessibility::Presentation::detect();
    if presentation.fullscreen {
        Ok(())
    } else {
        Err("Squad needs an interactive terminal (a real TTY, TERM not dumb, no SQUAD_PLAIN). Run it in a terminal window.".to_owned())
    }
}

fn render_errors(errors: Vec<config::ConfigError>) -> String {
    let mut text = String::from("Squad cannot start:\n");
    for error in errors {
        text.push_str(&format!("  - {error}\n"));
    }
    text.push_str("Run `squad doctor` to see your configuration, or `squad setup`.");
    text
}
