//! Line-oriented frontend using the shared engine and result controllers.
#[path = "plain_document.rs"]
mod reading;
use crate::room_api::{Progress, RoomApi, RoomError};
use squad_core::room::RoomHandle;
use squad_protocol::{config::*, *};
use squad_tui::{app::App, now_what::Action};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    time::Duration,
};

pub const HELP: &str = "Plain mode uses numbered choices and one line of input at a time.
Press Enter for the option marked default.
Type a number or the option name, then Enter.
Type back to return to the previous step.
Type quit to save the session and leave.
Type ? or help at any prompt to read these commands.
Press Ctrl+C to leave.
Resume command:
squad --plain -r
Choice prompts accept option numbers.
Text prompts accept numeric answers literally.
At text prompts prefix a literal command word with a backslash.
For example, \\back enters the word back.
Task entry accepts backslash n for a line break.
Document prompts offer more, skip to section, and done.
Pipes keep the non-interactive command behavior.
Headless commands: squad send, squad run plan, squad sessions, squad modes.";

fn error(message: impl Into<String>) -> RoomError {
    RoomError {
        code: ErrorCode::NOT_READY,
        message: message.into(),
        retryable: false,
    }
}
fn io_error(_: io::Error) -> RoomError {
    error("Cannot read or write the plain terminal.")
}
fn say(text: &str) -> Result<(), RoomError> {
    // Sanitize provider, filesystem and user text at the final output boundary.
    let text = squad_tui::markdown::sanitize(text);
    let text: String = text
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .collect();
    let mut out = io::stdout().lock();
    writeln!(out, "{text}").map_err(io_error)?;
    out.flush().map_err(io_error)
}

fn narration(text: &str) -> String {
    let text = text
        .replace('·', ".")
        .replace('→', " to ")
        .replace('←', " back ");
    let mut output = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' && chars.peek().is_some_and(char::is_ascii_digit) {
            let mut amount = String::new();
            while chars
                .peek()
                .is_some_and(|c| c.is_ascii_digit() || *c == '.')
            {
                amount.push(chars.next().unwrap_or_default());
            }
            let sentence_end = amount.ends_with('.');
            output.push_str(amount.trim_end_matches('.'));
            output.push_str(" dollars");
            if sentence_end {
                output.push('.');
            }
        } else if !(('\u{1f000}'..='\u{1ffff}').contains(&c) || c == '\u{fe0f}' || c == '\u{200d}')
        {
            output.push(c);
        }
    }
    output.trim().replace(". ", ".\n").replace("; ", ".\n")
}

#[derive(Debug, PartialEq)]
enum Answer {
    Text(String),
    Back,
    Quit,
}
#[derive(Default)]
struct Input {
    quitting: bool,
    returning: bool,
    models: bool,
    fresh: bool,
}
impl Input {
    async fn line(
        &mut self,
        label: &str,
        default: &str,
        secret: bool,
    ) -> Result<Answer, RoomError> {
        loop {
            let _echo = if secret { Some(Echo::hide()?) } else { None };
            if self.fresh {
                #[cfg(unix)]
                rustix::termios::tcflush(io::stdin(), rustix::termios::QueueSelector::IFlush)
                    .map_err(|_| error("Cannot discard queued approval input."))?;
            }
            say(label)?;
            let (tx, rx) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let result = read_input_line();
                let _ = tx.send(result);
            });
            let (count, line) = rx
                .await
                .map_err(|_| error("Input reader stopped."))?
                .map_err(io_error)?;
            drop(_echo);
            if secret {
                say("")?;
            }
            if count > 65536 {
                say(
                    "Input exceeded 65536 bytes. Use file: at a text prompt or enter a shorter line.",
                )?;
                continue;
            }
            if !secret && !line.trim().is_empty() {
                say(&line)?;
            }
            if count == 0 {
                self.quitting = true;
                return Ok(Answer::Quit);
            }
            let line = line.trim_end_matches(['\r', '\n']);
            if let Some(literal) = line.strip_prefix('\\') {
                return Ok(Answer::Text(literal.into()));
            }
            match line.to_ascii_lowercase().as_str() {
                "?" | "help" => {
                    say(HELP)?;
                    continue;
                }
                "quit" | "exit" => {
                    self.quitting = true;
                    return Ok(Answer::Quit);
                }
                "back" => return Ok(Answer::Back),
                _ => {
                    return Ok(Answer::Text(if line.is_empty() {
                        default.into()
                    } else {
                        line.into()
                    }));
                }
            }
        }
    }
    async fn text(
        &mut self,
        label: &str,
        default: &str,
        secret: bool,
    ) -> Result<Answer, RoomError> {
        self.fresh = false;
        say("Text prompt. Enter uses the displayed default.
Type back to return or quit to leave.
Prefix a literal answer with a backslash to enter command words literally.")?;
        loop {
            let answer = self.line(label, default, secret).await?;
            if !secret
                && let Answer::Text(text) = &answer
                && let Some(path) = text.strip_prefix("file:")
            {
                match std::fs::metadata(path).and_then(|metadata| {
                    if metadata.len() > 1024 * 1024 {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidInput,
                            "file too large",
                        ));
                    }
                    std::fs::read_to_string(path)
                }) {
                    Ok(text) => return Ok(Answer::Text(text)),
                    Err(_) => {
                        say(
                            "Cannot read that UTF-8 file. Limit: one mebibyte. Enter another path or text.",
                        )?;
                        continue;
                    }
                }
            }
            return Ok(answer);
        }
    }
    async fn menu(
        &mut self,
        title: &str,
        options: &[String],
        default: usize,
    ) -> Result<Answer, RoomError> {
        loop {
            say("Choice prompt. Enter chooses the marked default.")?;
            say(&narration(title))?;
            for (index, option) in options.iter().enumerate() {
                say(&format!(
                    "{}. {}{}",
                    index + 1,
                    narration(option),
                    if index == default { " (default)" } else { "" }
                ))?;
            }
            say(&format!("{}. Back", options.len() + 1))?;
            say(&format!("{}. Quit", options.len() + 2))?;
            self.fresh = matches!(
                title,
                "Approve work"
                    | "Save key and roster"
                    | "Model checks"
                    | "Next step"
                    | "Recovery"
                    | "Send message"
                    | "Free model quota exhausted"
            );
            if self.fresh {
                say("Queued input is discarded. Enter a fresh answer after the prompt.")?;
            }
            match self
                .line("Choice:", &(default + 1).to_string(), false)
                .await?
            {
                Answer::Text(text) => {
                    if text == (options.len() + 1).to_string() {
                        return Ok(Answer::Back);
                    }
                    if text == (options.len() + 2).to_string() {
                        self.quitting = true;
                        return Ok(Answer::Quit);
                    }
                    if let Some(index) = text
                        .parse::<usize>()
                        .ok()
                        .filter(|i| *i > 0 && *i <= options.len())
                        .map(|i| i - 1)
                        .or_else(|| {
                            options.iter().position(|option| {
                                option.eq_ignore_ascii_case(&text)
                                    || option
                                        .replace('_', " ")
                                        .eq_ignore_ascii_case(&text.replace('_', " "))
                                    || option
                                        .split(". ")
                                        .next()
                                        .is_some_and(|name| name.eq_ignore_ascii_case(&text))
                            })
                        })
                    {
                        return Ok(Answer::Text(index.to_string()));
                    }
                    say("Choose a listed number or name.")?;
                }
                other => return Ok(other),
            }
        }
    }
}
fn choices(labels: &[&str]) -> Vec<String> {
    labels.iter().map(|s| (*s).into()).collect()
}

#[cfg(unix)]
fn read_input_line() -> io::Result<(usize, String)> {
    let mut bytes = Vec::new();
    let mut overflow = false;
    loop {
        let mut byte = [0];
        let count = rustix::io::read(io::stdin(), &mut byte)?;
        if count == 0 {
            break;
        }
        if byte[0] == b'\n' {
            bytes.push(b'\n');
            break;
        }
        if matches!(byte[0], 8 | 127) {
            while bytes.pop().is_some_and(|b| b & 0xc0 == 0x80) {}
        } else if byte[0] == 21 {
            bytes.clear();
        } else if bytes.len() < 65536 {
            bytes.push(byte[0]);
        } else {
            overflow = true;
        }
    }
    Ok((
        if overflow { 65538 } else { bytes.len() },
        String::from_utf8_lossy(&bytes).into_owned(),
    ))
}

#[cfg(not(unix))]
fn read_input_line() -> io::Result<(usize, String)> {
    let mut line = String::new();
    io::stdin().read_line(&mut line).map(|n| (n, line))
}

// Change only echo; canonical line editing and signal delivery remain enabled.
#[cfg(unix)]
struct Echo(rustix::termios::Termios);
#[cfg(unix)]
impl Echo {
    fn line_mode() -> Result<Self, RoomError> {
        use rustix::termios::{
            LocalModes, OptionalActions, SpecialCodeIndex, tcgetattr, tcsetattr,
        };
        let old = tcgetattr(io::stdin()).map_err(|_| error("Cannot configure line input."))?;
        let mut input = old.clone();
        input
            .local_modes
            .remove(LocalModes::ICANON | LocalModes::ECHO | LocalModes::ECHONL);
        input.special_codes[SpecialCodeIndex::VMIN] = 1;
        input.special_codes[SpecialCodeIndex::VTIME] = 0;
        tcsetattr(io::stdin(), OptionalActions::Now, &input)
            .map_err(|_| error("Cannot configure line input."))?;
        Ok(Self(old))
    }
    fn hide() -> Result<Self, RoomError> {
        use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};
        let old = tcgetattr(io::stdin()).map_err(|_| error("Cannot disable key echo."))?;
        let mut hidden = old.clone();
        hidden
            .local_modes
            .remove(LocalModes::ECHO | LocalModes::ECHONL);
        tcsetattr(io::stdin(), OptionalActions::Now, &hidden)
            .map_err(|_| error("Cannot disable key echo."))?;
        Ok(Self(old))
    }
}
#[cfg(unix)]
impl Drop for Echo {
    fn drop(&mut self) {
        let _ =
            rustix::termios::tcsetattr(io::stdin(), rustix::termios::OptionalActions::Now, &self.0);
    }
}
#[cfg(not(unix))]
struct Echo;
#[cfg(not(unix))]
impl Echo {
    fn hide() -> Result<Self, RoomError> {
        Err(error(
            "Hidden key entry is unavailable on this platform. Configure a key with squad setup first.",
        ))
    }
}

pub async fn run(
    mut options: LoadOptions,
    mut environment: BTreeMap<String, String>,
    resume: Option<String>,
    setup: bool,
) -> Result<u8, RoomError> {
    #[cfg(unix)]
    let _input_terminal = Echo::line_mode()?;
    say(
        "Input limit: 65536 bytes per line. Text prompts also accept file: followed by a UTF-8 file path. Text is echoed only after submission. Backspace edits the current line.",
    )?;
    let mut input = Input::default();
    // Install the signal listener before reading the first prompt.
    let interrupt = tokio::signal::ctrl_c();
    tokio::pin!(interrupt);
    let mut current: Option<std::sync::Arc<RoomHandle>> = None;
    let result = tokio::select! {
        result = launch(&mut input, &mut options, &mut environment, resume, setup, &mut current) => result,
        signal = &mut interrupt => {
            signal.map_err(io_error)?;
            say("Interrupted.\nSaved work is kept.\nResume command:\nsquad --plain -r")?;
            Ok(130)
        }
    };
    if let Some(room) = current {
        RoomApi::shutdown(room.as_ref()).await?;
    }
    result
}
async fn launch(
    input: &mut Input,
    options: &mut LoadOptions,
    environment: &mut BTreeMap<String, String>,
    resume: Option<String>,
    setup: bool,
    current: &mut Option<std::sync::Arc<RoomHandle>>,
) -> Result<u8, RoomError> {
    say("Squad plain mode.\nType ? for help at any prompt.")?;
    let effective = EffectiveEnvironment::load(options, environment);
    let config = effective.validate(options);
    let needs_setup = setup
        || config.as_ref().err().is_some_and(|errors| {
            errors
                .iter()
                .any(|e| matches!(e, ConfigError::MissingApiKey | ConfigError::InvalidApiKey))
        });
    if needs_setup && !setup_plain(input, options, environment).await? {
        return Ok(0);
    }
    let mut config = SquadConfig::load_with_env(options, environment)
        .map_err(|errors| error(errors.to_string()))?;
    // A plain session requests confirmation for every paid engine admission.
    // The daily cap is unchanged and remains authoritative in the engine.
    config.budget.debate_confirm_usd = 0.0;
    let root = config.data_dir.clone();
    let mut selected = resume;
    let mut changed_models = false;
    'sessions: loop {
        if selected.is_none() {
            match input
                .menu("Start", &choices(&["New session", "Sessions"]), 0)
                .await?
            {
                Answer::Text(n) if n == "1" => {
                    let all = crate::sessions::list(&root).map_err(crate::adapter::error)?;
                    if all.is_empty() {
                        say("No saved sessions.")?;
                        continue;
                    }
                    let labels = all
                        .iter()
                        .map(|s| {
                            format!(
                                "{} opened {}",
                                squad_protocol::room_title(None, Some(&s.first_prompt)),
                                s.last_opened
                            )
                        })
                        .collect::<Vec<_>>();
                    match input.menu("Sessions", &labels, 0).await? {
                        Answer::Text(n) => {
                            selected = Some(
                                all[n
                                    .parse::<usize>()
                                    .map_err(|_| error("Invalid session choice."))?]
                                .id
                                .clone(),
                            )
                        }
                        Answer::Quit => return Ok(0),
                        _ => continue,
                    }
                }
                Answer::Quit | Answer::Back => return Ok(0),
                _ => {}
            }
        }
        let session = crate::sessions::select(&root, selected.as_deref(), selected.is_none())
            .map_err(crate::adapter::error)?;
        config.data_dir = session.data_dir;
        if selected.is_some() && !changed_models {
            crate::sessions::restore_config(&mut config).map_err(crate::adapter::error)?;
        }
        crate::writer_version::observe(&root, env!("CARGO_PKG_VERSION"), true).map_err(io_error)?;
        say(&format!(
            "Session saved.\nResume command:\nsquad --plain -r {}",
            session.id
        ))?;
        if changed_models {
            crate::sessions::remember_config(&config).map_err(crate::adapter::error)?;
            changed_models = false;
        }
        say("Opening models.")?;
        let room = loop {
            match RoomHandle::open(config.clone(), "main", OpenMode::Interactive).await {
                Ok(room) => break std::sync::Arc::new(room),
                Err(failure) => {
                    say(&failure.message)?;
                    match input
                        .menu(
                            "Opening models failed",
                            &choices(&["Retry opening models", "Change models"]),
                            0,
                        )
                        .await?
                    {
                        Answer::Text(n) if n == "0" => continue,
                        Answer::Text(_) => {
                            if !setup_plain(input, options, environment).await? {
                                return Ok(0);
                            }
                            config = SquadConfig::load_with_env(options, environment)
                                .map_err(|e| error(e.to_string()))?;
                            config.budget.debate_confirm_usd = 0.0;
                            selected = Some(session.id.clone());
                            changed_models = true;
                            continue 'sessions;
                        }
                        Answer::Back => {
                            selected = None;
                            continue 'sessions;
                        }
                        Answer::Quit => return Ok(0),
                    }
                }
            }
        };
        *current = Some(room.clone());
        let code = session_loop(input, room.as_ref(), &config, &session.id).await?;
        RoomApi::shutdown(room.as_ref()).await?;
        *current = None;
        if code == 0 {
            say("Session saved.\nResume command:\nsquad --plain -r")?;
            return Ok(0);
        }
        if code == 2 {
            input.models = false;
            if !setup_plain(input, options, environment).await? {
                return Ok(0);
            }
            config = SquadConfig::load_with_env(options, environment)
                .map_err(|e| error(e.to_string()))?;
            config.budget.debate_confirm_usd = 0.0;
            selected = Some(session.id);
            changed_models = true;
        } else {
            selected = None;
        }
    }
}
async fn setup_plain(
    input: &mut Input,
    options: &mut LoadOptions,
    environment: &mut BTreeMap<String, String>,
) -> Result<bool, RoomError> {
    say(
        "Setup.\nGet an OpenRouter key at https://openrouter.ai/keys.\nThe key will not be echoed.\nEnter without a key leaves setup.",
    )?;
    let mut path = crate::wizard::destination(options).map_err(error)?;
    let mut session_only = false;
    loop {
        match crate::wizard::setup_destination::prepare_destination(&path) {
            Ok(()) => break,
            Err(reason) => say(&reason)?,
        }
        match input
            .menu(
                "Setup destination",
                &choices(&[
                    "Choose another file",
                    "This session only",
                    "Quit without saving",
                ]),
                0,
            )
            .await?
        {
            Answer::Text(n) if n == "0" => match input
                .text("Settings file:", "squad-settings.conf", false)
                .await?
            {
                Answer::Text(file) => {
                    path = options.working_dir.join(file);
                }
                _ => return Ok(false),
            },
            Answer::Text(n) if n == "1" => {
                session_only = true;
                break;
            }
            _ => return Ok(false),
        }
    }
    options.env_file = Some(if session_only {
        std::path::PathBuf::from("/dev/null")
    } else {
        path.clone()
    });
    let key = loop {
        let key = match input.text("Key:", "", true).await? {
            Answer::Text(s) if !s.is_empty() => s,
            _ => return Ok(false),
        };
        let base = environment
            .get("OPENROUTER_BASE_URL")
            .map(String::as_str)
            .unwrap_or("https://openrouter.ai/api/v1");
        match crate::wizard::validate_key(base, &key).await {
            Ok(_) => break key,
            Err(message) => say(&message)?,
        }
    };
    let mut free = match input
        .menu(
            "Choose model prices",
            &choices(&["Free models", "Paid models"]),
            0,
        )
        .await?
    {
        Answer::Text(n) => n == "0",
        _ => return Ok(false),
    };
    let base = environment
        .get("OPENROUTER_BASE_URL")
        .map(String::as_str)
        .unwrap_or("https://openrouter.ai/api/v1");
    let catalog = crate::catalog::for_setup(options, environment, base).await;
    let candidates = loop {
        let candidates = crate::catalog::picker_candidates(&catalog)
            .into_iter()
            .filter(|c| c.free == free)
            .collect::<Vec<_>>();
        let mut scan_env = environment.clone();
        scan_env.insert("OPENROUTER_API_KEY".into(), key.clone());
        let mut scan =
            crate::wizard::accepted_scan_config(options, &scan_env, None).map_err(error)?;
        let judge = catalog
            .candidates
            .iter()
            .find(|c| c.free == free && c.recommended_judge)
            .or_else(|| catalog.candidates.iter().find(|c| c.free == free))
            .ok_or_else(|| error("No setup judge is available."))?;
        scan.judge.model = judge.model_id.clone();
        let metadata = squad_core::ping::scan_catalog(&scan)
            .await
            .map_err(|e| error(e.message))?;
        let plan = crate::wizard::scan_plan::ScanPlan::build(
            metadata,
            &candidates,
            &scan.judge.model,
            !free,
        );
        say(&narration(&plan.consent(scan.budget.daily_max_usd)))?;
        if input
            .menu(
                "Model checks",
                &choices(&["Check models", "Cancel setup without saving"]),
                0,
            )
            .await?
            != Answer::Text("0".into())
        {
            return Ok(false);
        }
        if free {
            scan.budget.daily_max_usd = 0.0;
        }
        let report =
            squad_core::ping::diagnose_snapshot_with_progress(&scan, &plan.snapshot, &|_| {})
                .await
                .map_err(|e| error(e.message))?;
        if let Some(notice) = crate::wizard::quota::for_report(&report, chrono::Utc::now()) {
            say(&notice.message())?;
            if notice.all_free_blocked {
                match input
                    .menu(
                        "Free model quota exhausted",
                        &choices(&[
                            "Save my key and try again later",
                            "Choose paid models",
                            "Quit without saving",
                        ]),
                        0,
                    )
                    .await?
                {
                    Answer::Text(n) if n == "0" => {
                        if !session_only {
                            crate::wizard::save(
                                &path,
                                &key,
                                &candidates,
                                &vec![true; candidates.len()],
                                &scan.judge.model,
                            )
                            .map_err(error)?;
                        }
                        say("No work started. Try setup again later.")?;
                        return Ok(false);
                    }
                    Answer::Text(n) if n == "1" => {
                        free = false;
                        continue;
                    }
                    _ => return Ok(false),
                }
            }
        }
        break candidates;
    };
    if candidates.is_empty() {
        say("No models are available.\nSetup was not saved.")?;
        return Ok(false);
    }
    let default = if candidates.len() <= constants::MAX_MEMBERS {
        "all".into()
    } else {
        (1..=constants::MAX_MEMBERS)
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    };
    say("Roster.\nEnter uses the listed default.\nOr type model numbers separated by spaces.")?;
    for (i, c) in candidates.iter().enumerate() {
        say(&format!("{}. {}", i + 1, c.nick))?;
    }
    say(&format!("Default models: {default}."))?;
    let checked = loop {
        let chosen = match input.text("Models (default all):", &default, false).await? {
            Answer::Text(s) => s,
            _ => return Ok(false),
        };
        let checked = candidates
            .iter()
            .enumerate()
            .map(|(i, _)| {
                chosen == "all"
                    || chosen
                        .split_whitespace()
                        .any(|n| n.parse::<usize>().ok() == Some(i + 1))
            })
            .collect::<Vec<_>>();
        if (constants::MIN_MEMBERS..=constants::MAX_MEMBERS)
            .contains(&checked.iter().filter(|c| **c).count())
        {
            break checked;
        }
        say(&format!(
            "Choose {} to {} models.",
            constants::MIN_MEMBERS,
            constants::MAX_MEMBERS
        ))?;
    };
    let judge = if free {
        catalog
            .candidates
            .iter()
            .find(|c| c.recommended_judge && c.free)
            .or_else(|| catalog.candidates.iter().find(|c| c.free))
            .map(|c| c.model_id.as_str())
            .ok_or_else(|| error("No free judge is available."))?
    } else {
        squad_protocol::config::DEFAULT_MODELS[0].1
    };
    if input
        .menu(
            "Save key and roster",
            &choices(&[if session_only {
                "Use setup for this session only"
            } else {
                "Save setup"
            }]),
            0,
        )
        .await?
        != Answer::Text("0".into())
    {
        return Ok(false);
    }
    while !session_only {
        match crate::wizard::setup_destination::prepare_destination(&path)
            .and_then(|()| crate::wizard::save(&path, &key, &candidates, &checked, judge))
        {
            Ok(()) => break,
            Err(reason) => say(&reason)?,
        }
        match input
            .menu(
                "Setup could not be saved",
                &choices(&[
                    "Choose another file",
                    "This session only",
                    "Quit without saving",
                ]),
                0,
            )
            .await?
        {
            Answer::Text(n) if n == "0" => {
                let Answer::Text(file) = input
                    .text("Settings file:", "squad-settings.conf", false)
                    .await?
                else {
                    return Ok(false);
                };
                path = options.working_dir.join(file);
                if let Err(reason) = crate::wizard::setup_destination::prepare_destination(&path) {
                    say(&reason)?;
                    continue;
                }
                if input
                    .menu("Save key and roster", &choices(&["Save setup"]), 0)
                    .await?
                    != Answer::Text("0".into())
                {
                    return Ok(false);
                }
            }
            Answer::Text(n) if n == "1" => session_only = true,
            _ => return Ok(false),
        }
    }
    // The process snapshot takes precedence over files; remove its old roster.
    environment.retain(|name, _| {
        !name.starts_with("SQUAD_MODEL_")
            && name != "OPENROUTER_API_KEY"
            && name != "SQUAD_JUDGE_MODEL"
            && name != "SQUAD_JUDGE_FALLBACKS"
    });
    if session_only {
        environment.insert("OPENROUTER_API_KEY".into(), key);
        for (candidate, checked) in candidates.iter().zip(&checked) {
            if *checked {
                environment.insert(
                    format!("SQUAD_MODEL_{}", candidate.nick.to_uppercase()),
                    candidate.id.clone(),
                );
            }
        }
        environment.insert("SQUAD_JUDGE_MODEL".into(), judge.into());
        say("Setup is available for this session only. Nothing was saved.")?;
    } else {
        options.env_file = Some(path);
        say("Setup saved.")?;
    }
    Ok(true)
}

fn app(config: &SquadConfig, id: &str) -> Result<App, RoomError> {
    // This is a pure capability resolver. No terminal probes or drawing occur.
    let caps =
        squad_tui::fx::TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(80, 24))
            .map_err(|_| error("Cannot initialize result controller."))?;
    let mut app = App::new(caps);
    app.session_id = Some(id.into());
    app.configure_readiness(config);
    app.configure_plan_chains(&config.data_dir);
    Ok(app)
}
fn parse_request(state: &crate::adapter::State, message: &str) -> Result<Request, RoomError> {
    let context = RoomHandle::parse_context(state);
    let meta = parser::SubmissionMeta::default();
    let parsed = parse(message, &meta, &context).map_err(|e| error(e.message))?;
    Request::from_parsed_with_context(EventId::new(), parsed, &meta, &context, false)
        .map_err(|e| error(e.message))
}
async fn session_loop(
    input: &mut Input,
    room: &RoomHandle,
    config: &SquadConfig,
    id: &str,
) -> Result<u8, RoomError> {
    let mut app = app(config, id)?;
    let mut next: Option<Request> = None;
    let mut draft: Option<String> = None;
    let mut chatting = false;
    // Restore durable pending approvals and human pauses before offering new work.
    let state = RoomApi::state(room).await;
    let snapshot = squad_tui::room_adapter::snapshot(&state.room, state.events.clone());
    app.session.restore(snapshot);
    app.restore_plan_chain_intent();
    app.refresh_chain_references();
    if app.now_what.chain_error.is_none() {
        app.restore_now_what();
    }
    if let Some(preflight) = app.session.snapshot.preflights.last().cloned() {
        next = approve(input, &preflight).await?;
    } else if RoomHandle::parse_context(&state).pending_human.is_some()
        || RoomHandle::parse_context(&state).pending_pick.is_some()
    {
        next = human(input, &state).await?;
    } else if let Some((_, request)) = app.now_what.pending_reply {
        wait(input, room, request).await?;
    } else if app.session.active_contest() {
        // The engine has recovered active work on opening the saved room.
        next = None;
        if let Some(event) = state
            .events
            .iter()
            .rev()
            .find(|e| matches!(e.content, EnvelopePayload::UserMessage(_)))
        {
            wait(input, room, event.base.id).await?;
        }
    }
    loop {
        if let Some(request) = next.take() {
            let mut request = request;
            loop {
                let cancelled = matches!(
                    request,
                    Request::ContestCancel { .. } | Request::DebateCancel { .. }
                );
                let result = room.submit(request).await;
                app.acknowledge(result.clone());
                match result {
                    RequestResult::Accepted { request_id, .. } => {
                        wait(input, room, request_id).await?;
                        if chatting {
                            let state = RoomApi::state(room).await;
                            let related = crate::adapter::related(&state, request_id);
                            for event in state
                                .events
                                .iter()
                                .filter(|event| related.contains(&event.base.id))
                            {
                                if let EnvelopePayload::MessageFinal(reply)
                                | EnvelopePayload::AgentReply(reply) = &event.content
                                {
                                    let name = match &event.base.sender {
                                        Actor::Member(name) => name.to_string(),
                                        _ => "Judge".into(),
                                    };
                                    say(&format!("Reply from {name}."))?;
                                    if !document(input, &reply.content).await? {
                                        return Ok(0);
                                    }
                                }
                            }
                        }
                        if !cancelled {
                            draft = None;
                        }
                        break;
                    }
                    RequestResult::PendingConfirmation { preflight, .. } => {
                        match approve(input, &preflight).await? {
                            Some(next_request) => request = next_request,
                            None => return Ok(0),
                        }
                    }
                    RequestResult::Rejected { error: refusal, .. } => {
                        let current = RoomApi::state(room).await;
                        if let Some(pending) = RoomHandle::parse_context(&current).pending_human {
                            say(refusal
                                .text
                                .to_string()
                                .lines()
                                .next()
                                .unwrap_or("That answer is not valid."))?;
                            match input
                                .text("Answer (Enter continues with defaults):", "", false)
                                .await?
                            {
                                Answer::Text(text) => {
                                    request = Request::HumanAnswer {
                                        request_id: EventId::new(),
                                        contest_id: pending.contest_id,
                                        expected_state_version: pending.state_version,
                                        text: (!text.is_empty()).then_some(text),
                                    };
                                    continue;
                                }
                                _ => break,
                            }
                        }
                        say(&format!("Work was not started.\n{}", refusal.text))?;
                        if let Some(recovery) = recover(input, &mut app, refusal).await? {
                            request = recovery;
                            continue;
                        }
                        if input.quitting {
                            return Ok(0);
                        }
                        break;
                    }
                    RequestResult::Internal(InternalResult::Text { text }) => {
                        say(&text)?;
                        break;
                    }
                    _ => break,
                }
            }
        }
        if input.quitting {
            return Ok(0);
        }
        if input.models {
            return Ok(2);
        }
        if input.returning {
            input.returning = false;
            return Ok(1);
        }
        let state = RoomApi::state(room).await;
        app.session.restore(squad_tui::room_adapter::snapshot(
            &state.room,
            state.events.clone(),
        ));
        if let Some((contest, job)) = app.prepare_now_what() {
            let saved = squad_tui::save::save_artifact(room, job).await;
            if let Ok(saved) = &saved {
                say(&format!("Saved file: {}", saved.path.display()))?;
                if !document(input, &saved.markdown).await? {
                    return Ok(0);
                }
            } else if let Err(message) = &saved {
                say(message)?;
            }
            app.finish_now_what_save(contest, saved);
            app.refresh_chain_references();
        }
        if let Some(menu) = &app.now_what.menu {
            // Render the existing controller's decisions in their existing order.
            for line in &menu.title {
                say(&narration(line))?;
            }
            let rows = menu.options.clone();
            let labels = rows
                .iter()
                .enumerate()
                .map(|(i, row)| {
                    let reason = menu
                        .unavailable
                        .get(&i)
                        .map(|s| format!(". Unavailable: {s}"))
                        .unwrap_or_default();
                    format!(
                        "{}. {}{}{}",
                        row.label,
                        row.description,
                        row.price
                            .as_ref()
                            .map(|p| format!(". {p}"))
                            .unwrap_or_default(),
                        reason
                    )
                })
                .collect::<Vec<_>>();
            let default = menu
                .folded_primary
                .unwrap_or(menu.selected)
                .min(rows.len().saturating_sub(1));
            match input.menu("Next step", &labels, default).await? {
                Answer::Quit => return Ok(0),
                Answer::Back => {
                    if let Some(index) = rows
                        .iter()
                        .position(|row| row.action == Action::Back)
                        .or_else(|| rows.iter().position(|row| row.action == Action::Leave))
                    {
                        next = select_result(&mut app, index);
                        continue;
                    }
                    app.now_what.menu = None;
                }
                Answer::Text(n) => {
                    let index = n
                        .parse::<usize>()
                        .map_err(|_| error("Invalid next step."))?;
                    if let Some(reason) = menu.unavailable.get(&index) {
                        say(reason)?;
                        continue;
                    }
                    let action = rows[index].action;
                    match action {
                        Action::Read => {
                            if let Some(saved) =
                                app.now_what.result.as_ref().and_then(|r| r.saved.as_ref())
                                && !document(input, &saved.markdown).await?
                            {
                                return Ok(0);
                            }
                            continue;
                        }
                        Action::Models | Action::CheckKey => {
                            if let Err(message) = app.prepare_prd_model_change() {
                                say(&message)?;
                                continue;
                            }
                            input.models = true;
                            return Ok(2);
                        }
                        Action::ErrorDetails => {
                            if let Some(message) = app
                                .now_what
                                .result
                                .as_ref()
                                .and_then(|r| r.error.as_deref())
                            {
                                say(message)?;
                            }
                            continue;
                        }
                        _ => {
                            next = select_result(&mut app, index);
                            if let Some(message) = app.notice.take() {
                                say(&narration(&message))?;
                            }
                            continue;
                        }
                    }
                }
            }
        }
        if chatting {
            say(
                "Chat. Address a model by name, or use @all. Back returns to mode choices. A message can spend within your daily limit.",
            )?;
            let message = match input.text("Room message:", "@all hello", false).await? {
                Answer::Text(message) => {
                    if message.starts_with('@') {
                        message
                    } else {
                        format!("@all {message}")
                    }
                }
                Answer::Back => {
                    chatting = false;
                    continue;
                }
                Answer::Quit => return Ok(0),
            };
            match parse_request(&state, &message) {
                Ok(request) => {
                    if input
                        .menu(
                            "Send message",
                            &choices(&["Send within my daily limit", "Cancel message"]),
                            0,
                        )
                        .await?
                        == Answer::Text("0".into())
                    {
                        next = Some(request);
                    }
                    if input.quitting {
                        return Ok(0);
                    }
                }
                Err(reason) => say(&reason.message)?,
            }
            continue;
        }
        if let Some(saved) = draft.take() {
            say("Draft request. Mode, targets and text are retained.")?;
            say(&saved)?;
            match input
                .menu(
                    "Draft request",
                    &choices(&["Edit request", "Run request", "Discard request"]),
                    0,
                )
                .await?
            {
                Answer::Quit => return Ok(0),
                Answer::Back => {
                    draft = Some(saved);
                    continue;
                }
                Answer::Text(n) if n == "2" => continue,
                answer => {
                    let message = if answer == Answer::Text("0".into()) {
                        say(
                            "Edit the complete request, including targets and mode. Type backslash n for a line break.",
                        )?;
                        match input.text("Request:", &saved, false).await? {
                            Answer::Text(text) => text.replace("\\n", "\n"),
                            Answer::Back => {
                                draft = Some(saved);
                                continue;
                            }
                            Answer::Quit => return Ok(0),
                        }
                    } else {
                        saved
                    };
                    let state = RoomApi::state(room).await;
                    match parse_request(&state, &message) {
                        Ok(request) => next = Some(request),
                        Err(message) => say(&message.message)?,
                    }
                    draft = Some(message);
                    continue;
                }
            }
        }
        let modes = parser::export_scopes()
            .into_iter()
            .filter(|name| *name != "room")
            .chain(std::iter::once("chat"))
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let labels = modes
            .iter()
            .map(|mode| {
                if mode == "chat" {
                    "Just chat".into()
                } else if mode == "bass_ackwards_prd" {
                    "Write the PRD".into()
                } else {
                    mode.replace('_', " ")
                }
            })
            .collect::<Vec<_>>();
        let mode = match input
            .menu(
                "Choose a mode",
                &labels,
                modes.iter().position(|m| m == "tournament").unwrap_or(0),
            )
            .await?
        {
            Answer::Text(n) => modes[n
                .parse::<usize>()
                .map_err(|_| error("Invalid mode choice."))?]
            .clone(),
            Answer::Back => return Ok(1),
            Answer::Quit => return Ok(0),
        };
        if mode == "chat" {
            chatting = true;
            continue;
        }
        say(
            "Type the task on one line.\nUse backslash n for a line break.\nOptionally begin with target names such as @member0.\nEnter uses Build a task service.\nType back to choose a mode, or quit to leave.",
        )?;
        let task = match input.text("Task:", "Build a task service", false).await? {
            Answer::Text(s) => s,
            Answer::Back => continue,
            Answer::Quit => return Ok(0),
        };
        let task = task.replace("\\n", "\n");
        let mut offset = 0;
        while task[offset..].starts_with('@') {
            let Some(end) = task[offset..].find(' ') else {
                break;
            };
            offset += end + 1;
        }
        let (targets, task) = if offset > 0 {
            (&task[..offset - 1], &task[offset..])
        } else {
            ("@all", task.as_str())
        };
        let state = RoomApi::state(room).await;
        let message = if matches!(mode.as_str(), "crosscheck" | "rank" | "trace" | "tune") {
            let default = if mode == "rank" {
                "Repair data loss; Improve search; Refresh icons"
            } else {
                "Keep the service reliable."
            };
            say(
                "Provide source material on one line.\nFor rank, separate items with semicolons.\nEnter uses the example material.",
            )?;
            let material = match input.text("Material:", default, false).await? {
                Answer::Text(s) => s,
                Answer::Back => continue,
                Answer::Quit => return Ok(0),
            };
            let material = if mode == "rank" {
                material.replace(';', "\n")
            } else {
                material
            };
            let task = if mode == "tune" {
                format!("PROMPT {task}")
            } else {
                task.to_owned()
            };
            format!("{targets} ${mode} {task}\n--\n{material}")
        } else {
            format!("{targets} ${mode} {task}")
        };
        draft = Some(message.clone());
        match parse_request(&state, &message) {
            Ok(request) => next = Some(request),
            Err(message) => say(&message.message)?,
        }
    }
}
fn select_result(app: &mut App, index: usize) -> Option<Request> {
    if let Some(menu) = &mut app.now_what.menu {
        menu.full_list = true;
        menu.selected = index;
    }
    app.now_what_event(&crossterm::event::Event::Key(
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::NONE,
        ),
    ));
    app.pending.take()
}

async fn approve(
    input: &mut Input,
    preflight: &PendingPreflight,
) -> Result<Option<Request>, RoomError> {
    let estimate = match preflight {
        PendingPreflight::Contest(p) => &p.estimate,
        PendingPreflight::Debate(p) => &p.estimate,
    };
    say(&format!(
        "Cost preview.\nEstimated cost {:.6} dollars.\nReserved cost {:.6} dollars.\nRemaining daily limit {:.6} dollars.\nModel calls {}.\nEnter approves only within your daily limit.",
        estimate.estimated_usd, estimate.reserved_usd, estimate.remaining_usd, estimate.model_calls
    ))?;
    let answer = input
        .menu("Approve work", &choices(&["Run work", "Cancel work"]), 0)
        .await?;
    let yes = answer == Answer::Text("0".into());
    let id = EventId::new();
    let request = match preflight {
        PendingPreflight::Contest(p) if yes => Request::ContestConfirm {
            request_id: id,
            contest_id: p.contest_id,
            plan_id: p.plan_id,
        },
        PendingPreflight::Contest(p) => Request::ContestCancel {
            request_id: id,
            contest_id: p.contest_id,
            plan_id: p.plan_id,
        },
        PendingPreflight::Debate(p) if yes => Request::DebateConfirm {
            request_id: id,
            debate_id: p.debate_id,
            plan_id: p.plan_id,
        },
        PendingPreflight::Debate(p) => Request::DebateCancel {
            request_id: id,
            debate_id: p.debate_id,
            plan_id: p.plan_id,
        },
    };
    // Quit leaves the durable pending approval resumable without admitting work.
    Ok(if answer == Answer::Quit {
        None
    } else {
        Some(request)
    })
}
async fn human(
    input: &mut Input,
    state: &crate::adapter::State,
) -> Result<Option<Request>, RoomError> {
    let context = RoomHandle::parse_context(state);
    if let Some(pending) = &context.pending_human {
        say(&pending.prompt)?;
        for (i, item) in pending.items.iter().enumerate() {
            say(&format!("Item {}. {item}", i + 1))?;
            if let Some(options) = pending.choices.get(i) {
                for (j, option) in options.iter().enumerate() {
                    say(&format!("{}. {option}", j + 1))?;
                }
            }
        }
        match input
            .menu(
                "Human input",
                &choices(&["Continue with defaults", "Answer"]),
                0,
            )
            .await?
        {
            Answer::Text(n) if n == "0" => {
                return Ok(Some(Request::HumanAnswer {
                    request_id: EventId::new(),
                    contest_id: pending.contest_id,
                    expected_state_version: pending.state_version,
                    text: None,
                }));
            }
            Answer::Text(_) => loop {
                match input
                    .text("Answer (Enter continues with defaults):", "", false)
                    .await?
                {
                    Answer::Text(text) => {
                        let message = if text.is_empty() {
                            "/continue".into()
                        } else {
                            format!("/answer {text}")
                        };
                        match parse_request(state, &message) {
                            Ok(request) => return Ok(Some(request)),
                            Err(reason) => say(reason
                                .message
                                .lines()
                                .next()
                                .unwrap_or("That answer is not valid."))?,
                        }
                    }
                    _ => return Ok(None),
                }
            },
            _ => return Ok(None),
        }
    }
    if let Some(pick) = &context.pending_pick {
        let required = match &context.active_contest {
            Some(ContestState::Selection(s)) => usize::from(s.required_picks),
            _ => 1,
        };
        let groups = if required == 2 {
            pick.eligible
                .iter()
                .enumerate()
                .flat_map(|(i, a)| {
                    pick.eligible
                        .iter()
                        .skip(i + 1)
                        .map(move |b| vec![a.clone(), b.clone()])
                })
                .collect::<Vec<_>>()
        } else {
            pick.eligible.iter().map(|n| vec![n.clone()]).collect()
        };
        let options = groups
            .iter()
            .map(|group| {
                group
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" and ")
            })
            .collect::<Vec<_>>();
        match input.menu("Choose answers", &options, 0).await? {
            Answer::Text(n) => {
                let index = n
                    .parse::<usize>()
                    .map_err(|_| error("Invalid answer choice."))?;
                return Ok(Some(Request::ContestPick {
                    request_id: EventId::new(),
                    contest_id: pick.contest_id,
                    nicks: groups[index].clone(),
                }));
            }
            _ => return Ok(None),
        }
    }
    if matches!(&context.active_contest, Some(ContestState::Census(s)) if s.status == CensusStatus::WaitingForPlan)
    {
        return match input
            .menu(
                "Census pause",
                &choices(&["Continue with saved plan", "Provide a plan"]),
                0,
            )
            .await?
        {
            Answer::Text(n) if n == "0" => parse_request(state, "/continue").map(Some),
            Answer::Text(_) => match input
                .text("Plan (Enter keeps the saved plan):", "", false)
                .await?
            {
                Answer::Text(plan) => parse_request(
                    state,
                    &if plan.is_empty() {
                        "/continue".into()
                    } else {
                        format!(
                            "/continue {}",
                            serde_json::to_string(&plan)
                                .map_err(|_| error("Cannot encode plan."))?
                        )
                    },
                )
                .map(Some),
                _ => Ok(None),
            },
            _ => Ok(None),
        };
    }
    Ok(None)
}
async fn wait(input: &mut Input, room: &RoomHandle, mut id: EventId) -> Result<(), RoomError> {
    let mut seen = BTreeSet::new();
    loop {
        let state = RoomApi::state(room).await;
        let related = crate::adapter::related(&state, id);
        let mut updates = Vec::new();
        for event in &state.events {
            if !related.contains(&event.base.id) || !seen.insert(event.base.id) {
                continue;
            }
            if let EnvelopePayload::SystemNotice(notice) = &event.content
                && notice.code.as_str() == "MODEL_FAILOVER"
            {
                updates.push(narration(notice.text.as_str()));
            }
            if let EnvelopePayload::WorkState(work) = &event.content {
                let who = match &work.target {
                    Target::Member(nick) => nick.to_string(),
                    Target::Judge => "Judge".into(),
                };
                let status = match work.status {
                    WorkStatus::Running => "is working",
                    WorkStatus::Completed => "answered",
                    WorkStatus::Failed => "failed",
                    WorkStatus::Cancelled => "was cancelled",
                    WorkStatus::Queued => continue,
                };
                updates.push(format!("{who} {status}."));
            }
        }
        // One appended batch per second, independent of token arrival rate.
        if !updates.is_empty() {
            say(&updates.join("\n"))?;
        }
        let context = RoomHandle::parse_context(&state);
        if context.pending_human.is_some()
            || context.pending_pick.is_some()
            || matches!(&context.active_contest, Some(ContestState::Census(s)) if s.status == CensusStatus::WaitingForPlan)
        {
            let Some(mut request) = human(input, &state).await? else {
                input.returning = !input.quitting;
                return Ok(());
            };
            loop {
                match room.submit(request).await {
                    RequestResult::Accepted { request_id, .. } => {
                        id = request_id;
                        break;
                    }
                    RequestResult::PendingConfirmation { preflight, .. } => {
                        let Some(confirmed) = approve(input, &preflight).await? else {
                            return Ok(());
                        };
                        request = confirmed;
                    }
                    RequestResult::Rejected { error: refusal, .. } => {
                        say(refusal.text.as_str())?;
                        break;
                    }
                    _ => break,
                }
            }
            continue;
        }
        match RoomHandle::progress(&state, id) {
            Progress::Running => {}
            Progress::AwaitingHuman => match human(input, &state).await {
                Ok(Some(request)) => match room.submit(request).await {
                    RequestResult::Accepted { request_id, .. } => id = request_id,
                    RequestResult::Rejected { error: refusal, .. } => say(refusal.text.as_str())?,
                    _ => {}
                },
                Ok(None) => {
                    input.returning = !input.quitting;
                    return Ok(());
                }
                Err(message) => say(&message.message)?,
            },
            Progress::Failed => {
                say("Work stopped.\nSaved results are kept.")?;
                for event in state
                    .events
                    .iter()
                    .rev()
                    .filter(|e| related.contains(&e.base.id))
                    .take(20)
                {
                    if let EnvelopePayload::Error(refusal) = &event.content {
                        say(refusal.text.as_str())?;
                        break;
                    }
                }
                if let Some(refusal) = state
                    .events
                    .iter()
                    .rev()
                    .filter(|e| related.contains(&e.base.id))
                    .find_map(|e| match &e.content {
                        EnvelopePayload::WorkState(w) => w.error.as_ref(),
                        EnvelopePayload::Error(e) => Some(e),
                        _ => None,
                    })
                    && let Some(retry) = squad_tui::actions::retry_for(refusal)
                {
                    match input
                        .menu(
                            "Recovery",
                            &choices(&["Keep saved results", "Retry failed work"]),
                            0,
                        )
                        .await?
                    {
                        Answer::Text(n) if n == "1" => {
                            if let RequestResult::Accepted { request_id, .. } =
                                room.submit(retry).await
                            {
                                id = request_id;
                                continue;
                            }
                        }
                        Answer::Back => input.returning = true,
                        _ => {}
                    }
                }
                return Ok(());
            }
            Progress::Succeeded => {
                say("Work completed.")?;
                return Ok(());
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
async fn document(input: &mut Input, markdown: &str) -> Result<bool, RoomError> {
    let rendered = reading::render(markdown);
    let lines = &rendered.lines;
    say("Document sections.")?;
    if rendered.sections.is_empty() {
        say("This document has no section headings.")?;
    }
    for (index, (_, title)) in rendered.sections.iter().enumerate() {
        say(&format!("{}. {}", index + 1, title))?;
    }
    let mut offset = 0;
    loop {
        let end = (offset + 10).min(lines.len());
        say(&lines[offset..end].join("\n"))?;
        offset = end;
        if offset == lines.len() {
            say("End of document.")?;
            return Ok(true);
        }
        match input
            .menu(
                "Read document",
                &choices(&["More", "Skip to section", "Done"]),
                0,
            )
            .await?
        {
            Answer::Quit => return Ok(false),
            Answer::Back => return Ok(true),
            Answer::Text(n) if n == "2" => return Ok(true),
            Answer::Text(n) if n == "1" => {
                let headings = &rendered.sections;
                if headings.is_empty() {
                    say("No sections in this document.")?;
                    continue;
                }
                let labels = headings.iter().map(|(_, s)| s.clone()).collect::<Vec<_>>();
                match input.menu("Choose a section", &labels, 0).await? {
                    Answer::Text(n) => {
                        offset = headings[n
                            .parse::<usize>()
                            .map_err(|_| error("Invalid section choice."))?]
                        .0
                    }
                    Answer::Quit => return Ok(false),
                    _ => return Ok(true),
                }
            }
            _ => {}
        }
    }
}

async fn recover(
    input: &mut Input,
    app: &mut App,
    refusal: ErrorPayload,
) -> Result<Option<Request>, RoomError> {
    app.session.error_payload = Some(refusal);
    squad_tui::recovery::ensure_decision(app);
    let Some(decision) = squad_tui::recovery::decision(app).cloned() else {
        return Ok(None);
    };
    let labels = decision
        .options
        .iter()
        .map(|o| o.label.clone())
        .collect::<Vec<_>>();
    let default = decision
        .options
        .iter()
        .position(|o| o.selected && o.action != RecoveryAction::RaiseLimit)
        .or_else(|| {
            decision
                .options
                .iter()
                .position(|o| o.action == RecoveryAction::Cancel)
        })
        .unwrap_or(0);
    let index = match input.menu("Recovery", &labels, default).await? {
        Answer::Text(n) => n
            .parse::<usize>()
            .map_err(|_| error("Invalid recovery choice."))?,
        _ => return Ok(None),
    };
    let option = &decision.options[index];
    let code = match option.key.as_str() {
        "enter" => crossterm::event::KeyCode::Enter,
        "esc" | "escape" => crossterm::event::KeyCode::Esc,
        _ => crossterm::event::KeyCode::Char(option.key.chars().next().unwrap_or('q')),
    };
    squad_tui::recovery::key(
        app,
        &crossterm::event::KeyEvent::new(code, crossterm::event::KeyModifiers::NONE),
    );
    if option.action == RecoveryAction::Models && app.picker_requested {
        input.models = true;
    }
    if let Some(message) = app.notice.take() {
        say(&message)?;
    }
    Ok(app.pending.take())
}

#[cfg(test)]
mod tests {
    #[test]
    fn cost_quotes_keep_sentence_punctuation_after_the_currency() {
        assert_eq!(
            super::narration("Likely $0.67; at most $1.91. Remaining today: $200.00."),
            "Likely 0.67 dollars.\nat most 1.91 dollars.\nRemaining today: 200.00 dollars."
        );
    }
}
