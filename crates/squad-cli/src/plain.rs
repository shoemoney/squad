//! Line-oriented frontend. All admissions, human answers, results and follow-ups
//! use the same engine and saved-result controllers as the fullscreen frontend.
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
Type back to return to the start menu.
Type quit to save the session and leave.
Type ? or help at any prompt to read these commands.
Press Ctrl+C to leave; resume with squad --plain -r.
Task and answer prompts accept a single line of text.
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
            say(label)?;
            let (tx, rx) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let mut line = String::new();
                let result = io::stdin().read_line(&mut line).map(|n| (n, line));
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
            if count == 0 {
                self.quitting = true;
                return Ok(Answer::Quit);
            }
            let line = line.trim();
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
    async fn menu(
        &mut self,
        title: &str,
        options: &[String],
        default: usize,
    ) -> Result<Answer, RoomError> {
        loop {
            say(title)?;
            for (index, option) in options.iter().enumerate() {
                say(&format!(
                    "{}. {}{}",
                    index + 1,
                    option,
                    if index == default { " (default)" } else { "" }
                ))?;
            }
            say(&format!("{}. Back", options.len() + 1))?;
            say(&format!("{}. Quit", options.len() + 2))?;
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
                            options
                                .iter()
                                .position(|option| option.eq_ignore_ascii_case(&text))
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

// Change only echo; canonical line editing and signal delivery remain enabled.
#[cfg(unix)]
struct Echo(rustix::termios::Termios);
#[cfg(unix)]
impl Echo {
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
    let mut input = Input::default();
    // Install the signal listener before reading the first prompt.
    let interrupt = tokio::signal::ctrl_c();
    tokio::pin!(interrupt);
    let mut current: Option<std::sync::Arc<RoomHandle>> = None;
    let result = tokio::select! {
        result = launch(&mut input, &mut options, &mut environment, resume, setup, &mut current) => result,
        signal = &mut interrupt => {
            signal.map_err(io_error)?;
            say("Interrupted. Saved work is kept.\nResume with squad --plain -r.")?;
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
    if setup
        || config.as_ref().err().is_some_and(|errors| {
            errors
                .iter()
                .any(|e| matches!(e, ConfigError::MissingApiKey | ConfigError::InvalidApiKey))
        })
    {
        if !setup_plain(input, options, environment).await? {
            return Ok(0);
        }
    }
    let mut config = SquadConfig::load_with_env(options, environment)
        .map_err(|errors| error(errors.to_string()))?;
    let root = config.data_dir.clone();
    let mut selected = resume;
    loop {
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
                        .map(|s| format!("{}", s.first_prompt))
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
        if selected.is_some() {
            crate::sessions::restore_config(&mut config).map_err(crate::adapter::error)?;
        }
        crate::writer_version::observe(&root, env!("CARGO_PKG_VERSION"), true).map_err(io_error)?;
        say(&format!(
            "Session saved.\nResume with squad --plain -r {}.",
            session.id
        ))?;
        say("Opening models.")?;
        let room = std::sync::Arc::new(
            RoomHandle::open(config.clone(), "main", OpenMode::Interactive)
                .await
                .map_err(crate::adapter::error)?,
        );
        *current = Some(room.clone());
        let code = session_loop(input, room.as_ref(), &config, &session.id).await?;
        RoomApi::shutdown(room.as_ref()).await?;
        *current = None;
        if code == 0 {
            say("Session saved.\nResume with squad --plain -r.")?;
            return Ok(0);
        }
        selected = None;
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
    let key = loop {
        let key = match input.line("Key:", "", true).await? {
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
    let free = match input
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
    let candidates = squad_protocol::roster::picker_candidates()
        .into_iter()
        .filter(|c| c.free == free)
        .collect::<Vec<_>>();
    say("Roster.\nEnter uses all listed models.\nOr type model numbers separated by spaces.")?;
    for (i, c) in candidates.iter().enumerate() {
        say(&format!("{}. {}", i + 1, c.nick))?;
    }
    let chosen = match input.line("Models (default all):", "all", false).await? {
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
    if checked.iter().filter(|c| **c).count() < 2 {
        say("Choose at least two models.\nSetup was not saved.")?;
        return Ok(false);
    }
    let judge = if free {
        squad_protocol::roster::DEFAULT_FREE_JUDGE
    } else {
        squad_protocol::config::DEFAULT_MODELS[0].1
    };
    if input
        .menu("Save key and roster", &choices(&["Save setup"]), 0)
        .await?
        != Answer::Text("0".into())
    {
        return Ok(false);
    }
    let path = if let Some(path) = &options.env_file {
        if path.is_absolute() {
            path.clone()
        } else {
            options.working_dir.join(path)
        }
    } else {
        options
            .selected_env_file()
            .map_err(|e| error(e.to_string()))?
            .or_else(|| options.config_dir.as_ref().map(|p| p.join("squad/.env")))
            .unwrap_or_else(|| options.working_dir.join(".env"))
    };
    crate::wizard::save(&path, &key, &candidates, &checked, judge).map_err(error)?;
    // The process snapshot takes precedence over files; remove its old roster.
    environment.retain(|name, _| {
        !name.starts_with("SQUAD_MODEL_")
            && name != "OPENROUTER_API_KEY"
            && name != "SQUAD_JUDGE_MODEL"
            && name != "SQUAD_JUDGE_FALLBACKS"
    });
    options.env_file = Some(path);
    say("Setup saved.")?;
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
    // Restore durable pending approvals and human pauses before offering new work.
    let state = RoomApi::state(room).await;
    let snapshot = squad_tui::room_adapter::snapshot(&state.room, state.events.clone());
    app.session.restore(snapshot);
    if let Some(preflight) = app.session.snapshot.preflights.last().cloned() {
        next = approve(input, &preflight).await?;
    } else if RoomHandle::parse_context(&state).pending_human.is_some()
        || RoomHandle::parse_context(&state).pending_pick.is_some()
    {
        next = human(input, &state).await?;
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
                match room.submit(request).await {
                    RequestResult::Accepted { request_id, .. } => {
                        wait(input, room, request_id).await?;
                        break;
                    }
                    RequestResult::PendingConfirmation { preflight, .. } => {
                        match approve(input, &preflight).await? {
                            Some(next_request) => request = next_request,
                            None => return Ok(0),
                        }
                    }
                    RequestResult::Rejected { error: refusal, .. } => {
                        say(&format!("Work was not started.\n{}", refusal.text))?;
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
                    format!("{}{}", row.label, reason)
                })
                .collect::<Vec<_>>();
            let default = menu
                .folded_primary
                .unwrap_or(menu.selected)
                .min(rows.len().saturating_sub(1));
            match input.menu("Next step", &labels, default).await? {
                Answer::Quit => return Ok(0),
                Answer::Back => {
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
                        Action::Leave | Action::Back | Action::FreshChain => {
                            app.now_what.menu = None;
                        }
                        _ => {
                            if let Some(result) = &app.now_what.result {
                                match squad_tui::now_what::followup_request(
                                    result,
                                    action,
                                    &RoomHandle::parse_context(&state),
                                ) {
                                    Ok(request) => {
                                        if let Request::FollowupStart { request_id, source } =
                                            &request
                                            && matches!(
                                                source.mode,
                                                FollowupMode::Patch | FollowupMode::Ask
                                            )
                                        {
                                            app.now_what.pending_reply = Some((
                                                request_id.to_string().parse().map_err(|_| {
                                                    error("Invalid reply identity.")
                                                })?,
                                                *request_id,
                                            ));
                                        }
                                        app.now_what.lineage = Some((result.clone(), action));
                                        app.now_what.pending_request = Some(request.clone());
                                        app.persist_plan_chains().map_err(error)?;
                                        next = Some(request);
                                        app.now_what.menu = None;
                                        continue;
                                    }
                                    Err(message) => {
                                        say(&message)?;
                                        continue;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let modes = parser::export_scopes()
            .into_iter()
            .filter(|name| *name != "room")
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let mode = match input
            .menu(
                "Choose a mode",
                &modes,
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
        say(
            "Type the task on one line.\nEnter uses Build a task service.\nType back to choose a mode, or quit to leave.",
        )?;
        let task = match input.line("Task:", "Build a task service", false).await? {
            Answer::Text(s) => s,
            Answer::Back => continue,
            Answer::Quit => return Ok(0),
        };
        let state = RoomApi::state(room).await;
        let message = if mode == "crosscheck" {
            format!("@all $crosscheck {task}\n--\n{task}")
        } else {
            format!("@all ${mode} {task}")
        };
        match parse_request(&state, &message) {
            Ok(request) => next = Some(request),
            Err(message) => say(&message.message)?,
        }
    }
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
            Answer::Text(n) if n == "0" => return parse_request(state, "/continue").map(Some),
            Answer::Text(_) => {
                return match input
                    .line("Answer (Enter continues with defaults):", "", false)
                    .await?
                {
                    Answer::Text(s) => parse_request(
                        state,
                        &if s.is_empty() {
                            "/continue".into()
                        } else {
                            format!("/answer {s}")
                        },
                    )
                    .map(Some),
                    _ => Ok(None),
                };
            }
            _ => return Ok(None),
        }
    }
    if let Some(pick) = &context.pending_pick {
        let options = pick
            .eligible
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        match input.menu("Choose an answer", &options, 0).await? {
            Answer::Text(n) => {
                let index = n
                    .parse::<usize>()
                    .map_err(|_| error("Invalid answer choice."))?;
                // The parser enforces the number of picks required by the mode.
                return parse_request(state, &format!("/pick @{}", options[index])).map(Some);
            }
            _ => return Ok(None),
        }
    }
    Ok(None)
}
async fn wait(input: &mut Input, room: &RoomHandle, mut id: EventId) -> Result<(), RoomError> {
    let mut seen = BTreeSet::new();
    loop {
        let state = RoomApi::state(room).await;
        let mut updates = Vec::new();
        for event in &state.events {
            if !RoomHandle::relevant(&state, id, event) || !seen.insert(event.base.id) {
                continue;
            }
            if let EnvelopePayload::WorkState(work) = &event.content {
                let who = serde_json::to_value(&work.target)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_else(|| "Model".into());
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
                    .filter(|e| RoomHandle::relevant(&state, id, e))
                    .take(20)
                {
                    if let EnvelopePayload::Error(refusal) = &event.content {
                        say(refusal.text.as_str())?;
                        break;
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
    let text = crate::presentation::document(markdown);
    let lines = text.lines().collect::<Vec<_>>();
    let mut offset = 0;
    loop {
        let end = (offset + 24).min(lines.len());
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
                let headings = lines
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.starts_with('#'))
                    .collect::<Vec<_>>();
                if headings.is_empty() {
                    say("No sections in this document.")?;
                    continue;
                }
                let labels = headings
                    .iter()
                    .map(|(_, s)| s.trim_start_matches('#').trim().to_owned())
                    .collect::<Vec<_>>();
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
