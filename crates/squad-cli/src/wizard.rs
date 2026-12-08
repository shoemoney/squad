//! Setup writes credentials only after an explicit save choice.
mod credential;
mod quota;
mod setup_destination;
mod unavailable;
static KEY_SAVED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    Terminal,
    widgets::{Paragraph, Widget, Wrap},
};
use squad_core::ping::PingResult;
use squad_protocol::{
    config::{AgentConfig, LoadOptions, SquadConfig},
    roster::PickerCandidate,
};
use squad_tui::help::bindings::{self, Action};
use std::{
    collections::BTreeMap,
    io::{self, Write},
    path::{Path, PathBuf},
    time::Duration,
};

mod scan_admission;
mod scan_plan;

pub use squad_tui::wizard::{KEY_INTRO, KEY_URL, Picker, Tone, render_key};
use squad_tui::wizard::{render_key_at_destination as render_key_at, setup_theme};
pub async fn validate_key(base: &str, key: &str) -> Result<bool, String> {
    validate_key_inner(base, key).await.map_err(|message| {
        crate::failure::render(squad_protocol::ErrorCode::CONFIG_INVALID, &message)
    })
}

async fn validate_key_inner(base: &str, key: &str) -> Result<bool, String> {
    if key.trim() != key
        || key.is_empty()
        || key.chars().any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return Err("Paste a key without whitespace.".into());
    }
    let url = reqwest::Url::parse(base).map_err(|_| "Invalid provider URL.")?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Invalid provider URL.".into());
    }
    let mut header = reqwest::header::HeaderValue::from_str(&format!("Bearer {key}"))
        .map_err(|_| "Invalid key format.")?;
    header.set_sensitive(true);
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|_| "HTTP client unavailable.")?;
    let response = client
        .get(url.join("key").map_err(|_| "Invalid provider URL.")?)
        .header(reqwest::header::AUTHORIZATION, header)
        .send()
        .await
        .map_err(|_| "Network request failed during the free account check.")?;
    if !response.status().is_success() {
        return Err(match response.status().as_u16() {
            401 => crate::failure::KEY_REFUSED,
            403 => crate::failure::ACCESS_REFUSED,
            429 => "The provider is rate limiting this request.",
            500..=599 => "OpenRouter's account check service is temporarily unavailable.",
            _ => "OpenRouter could not complete this account check.",
        }
        .into());
    }
    let value: serde_json::Value = response
        .json()
        .await
        .map_err(|_| "OpenRouter returned an unreadable account check response.")?;
    let data = value
        .get("data")
        .filter(|v| v.is_object())
        .ok_or("OpenRouter returned an unreadable account check response.")?;
    Ok(data["is_free_tier"].as_bool().unwrap_or(false)
        || data["limit_remaining"].as_f64().is_some_and(|n| n <= 0.0))
}

/// Never try a desktop opener over SSH; always leave a copyable URL on failure.
pub fn open_key_page() -> String {
    if std::env::var_os("SSH_CONNECTION").is_some()
        || (cfg!(target_os = "linux")
            && std::env::var_os("DISPLAY").is_none()
            && std::env::var_os("WAYLAND_DISPLAY").is_none())
    {
        return format!("Copy this link on your computer: {KEY_URL}");
    }
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    match std::process::Command::new(opener)
        .arg(KEY_URL)
        .env_remove("OPENROUTER_API_KEY")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(mut child) => {
            // Desktop openers may stay in the foreground for the browser's
            // lifetime. Reap off the input thread; keep setup responsive.
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            format!("Opening key page. Or copy: {KEY_URL}")
        }
        _ => format!("Browser unavailable. Copy: {KEY_URL}"),
    }
}

fn destination(options: &LoadOptions) -> Result<PathBuf, String> {
    if let Some(path) = &options.env_file {
        return Ok(if path.is_absolute() {
            path.clone()
        } else {
            options.working_dir.join(path)
        });
    }
    Ok(options
        .selected_env_file()
        .map_err(|e| e.to_string())?
        .or_else(|| options.config_dir.as_ref().map(|p| p.join("squad/.env")))
        .unwrap_or_else(|| options.working_dir.join(".env")))
}
/// Replace only the key and roster, preserving unrelated configuration. Rename is atomic.
pub fn save(
    path: &Path,
    key: &str,
    candidates: &[PickerCandidate],
    checked: &[bool],
    judge: &str,
) -> Result<(), String> {
    if std::fs::metadata(path).is_ok_and(|m| !m.is_file()) {
        return Err("Setup destination must be a regular configuration file; choose --env-file with a writable file path.".into());
    }
    let old = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(_) => return Err("Cannot read configuration file.".into()),
    };
    let selected: std::collections::BTreeSet<_> = candidates
        .iter()
        .zip(checked)
        .filter(|(_, checked)| **checked)
        .map(|(c, _)| c.nick.to_uppercase())
        .collect();
    let mut body = old
        .lines()
        .filter(|line| {
            let key = setting_name(line);
            key != "OPENROUTER_API_KEY"
                && key != "SQUAD_JUDGE_MODEL"
                && key != "SQUAD_JUDGE_FALLBACKS"
                && !key.starts_with("SQUAD_MODEL_")
                && !key.starts_with("sk-or-")
                && member_setting_kept(key, &selected)
        })
        .collect::<Vec<_>>()
        .join("\n");
    body.push_str(&format!("\nOPENROUTER_API_KEY={key}\n"));
    for (c, checked) in candidates.iter().zip(checked) {
        if *checked {
            body.push_str(&format!("SQUAD_MODEL_{}={}\n", c.nick.to_uppercase(), c.id));
        }
    }
    body.push_str(&format!(
        "SQUAD_JUDGE_MODEL={judge}\nSQUAD_JUDGE_FALLBACKS={}\n",
        fallback_names(candidates, checked, judge)
    ));
    let parent = path.parent().ok_or("Invalid configuration path.")?;
    squad_core::room::create_private_dir(parent)
        .map_err(|_| "Cannot create configuration directory.")?;
    let tmp = parent.join(format!(".squad-setup-{}", uuid::Uuid::new_v4()));
    let result = (|| {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&tmp)
            .map_err(|_| "Cannot create private configuration.")?;
        file.write_all(body.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|_| "Cannot save configuration.")?;
        squad_store::document::replace_synced(&tmp, path)
            .map_err(|_| "Cannot replace configuration.")?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    result
}

pub struct SavedSetup {
    pub environment: BTreeMap<String, String>,
    pub path: PathBuf,
    pub resume: Option<String>,
    /// Exact active config for a judge-only handoff; never serialized to disk.
    pub session_config: Option<SquadConfig>,
}
fn stopped(event: &Event) -> bool {
    matches!(event,Event::Key(key) if key.kind != KeyEventKind::Release && (bindings::matches(key, Action::Escape) || bindings::matches(key, Action::Quit)))
}
fn append_key_text(text: &mut String, key: &crossterm::event::KeyEvent) -> bool {
    if key.kind != KeyEventKind::Release
        && !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        && let KeyCode::Char(c) = key.code
    {
        text.push(c);
        return true;
    }
    false
}

fn setup_quit(event: &Event) -> bool {
    stopped(event)
        || matches!(event, Event::Key(key) if key.kind != KeyEventKind::Release && key.code == bindings::QUIT_LETTER)
}
fn quit_setup_menu() -> squad_tui::widgets::menu::Menu<bool> {
    use squad_tui::widgets::menu::{Menu, OptionRow};
    let mut menu = Menu::new(
        vec!["Quit setup? Unsaved changes will be lost.".into()],
        vec![
            OptionRow {
                key: 'n',
                label: "Continue setup".into(),
                description: "Keep editing".into(),
                compact_label: None,
                price: None,
                action: false,
            },
            OptionRow {
                key: 'q',
                label: "Quit setup".into(),
                description: "Discard unsaved setup".into(),
                compact_label: None,
                price: None,
                action: true,
            },
        ],
        0,
    );
    menu.recommended = Some(0);
    menu.hint = "↑/↓ choose · Enter selects · Esc / n continue · q Quit setup · F1 help".into();
    menu
}
async fn confirm_quit_setup(
    terminal: &mut Terminal<squad_tui::terminal::FrameBackend<squad_tui::terminal::TerminalOutput>>,
    guard: &mut squad_tui::terminal::TerminalGuard,
    pending: &mut std::collections::VecDeque<Event>,
) -> Result<bool, String> {
    use squad_tui::widgets::menu::Choice;
    let mut menu = quit_setup_menu();
    let mut help: Option<squad_tui::widgets::help::HelpState> = None;
    loop {
        #[cfg(feature = "review-state")]
        squad_tui::review_state::setup("setup.quit", menu.selected, false, false);
        let theme = setup_theme(guard.capabilities().background);
        terminal
            .draw(|f| {
                menu.render(f.area(), f.buffer_mut(), &theme, false);
                if let Some(help) = &help {
                    squad_tui::widgets::help::render_themed(help, f.area(), f.buffer_mut(), &theme);
                }
            })
            .map_err(|_| "Cannot draw setup choices.")?;
        if let Event::Key(key) = next_event(guard, pending)
            .await
            .map_err(|_| "Cannot read setup choices.")?
            && key.kind == KeyEventKind::Press
        {
            if let Some(reader) = &mut help {
                if reader.key(&key) {
                    help = None;
                }
                continue;
            }
            if bindings::matches(&key, Action::Help) {
                let mut reader = squad_tui::widgets::help::HelpState::read_only(
                    squad_tui::help::HelpContext::QuitConfirm,
                );
                reader.set_origin_notice(format!("Selected: {}. Close help, then Enter chooses this row; Esc or n keeps editing. q discards unsaved setup. Help never chooses either option.", menu.options[menu.selected].label));
                help = Some(reader);
                continue;
            }
            if bindings::matches(&key, Action::Quit) {
                INTERRUPTED.store(false, std::sync::atomic::Ordering::SeqCst);
                return Ok(false);
            }
            if let Choice::Selected(quit) = menu.key(key) {
                if !quit {
                    INTERRUPTED.store(false, std::sync::atomic::Ordering::SeqCst);
                }
                return Ok(quit);
            }
        }
    }
}
async fn next_event(
    guard: &mut squad_tui::terminal::TerminalGuard,
    pending: &mut std::collections::VecDeque<Event>,
) -> io::Result<Event> {
    loop {
        if let Some(event) = pending.pop_front() {
            if matches!(&event, Event::Key(k) if k.kind != KeyEventKind::Release && bindings::matches(k, Action::Quit))
            {
                INTERRUPTED.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            return Ok(event);
        }
        if event::poll(Duration::ZERO)? {
            pending.extend(guard.filter_event(event::read()?));
            continue;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

/// Dropping the pending load cancels its requests; input errors must also end the wait.
#[cfg(test)]
async fn catalog_until_quit<T>(
    load: impl std::future::Future<Output = T>,
    mut input: impl AsyncFnMut() -> io::Result<Event>,
) -> io::Result<Option<T>> {
    tokio::pin!(load);
    loop {
        tokio::select! {
            result = &mut load => return Ok(Some(result)),
            event = input() => {
                let event = event?;
                if setup_quit(&event) {
                    return Ok(None);
                }
            }
        }
    }
}

fn render_catalog_wait(
    theme: &squad_tui::theme::Theme,
    area: ratatui::layout::Rect,
    buffer: &mut ratatui::buffer::Buffer,
    operation: &str,
) {
    let body = squad_tui::wizard::frame(
        theme,
        area,
        buffer,
        operation,
        &[
            ("F1/?", "Help"),
            ("Esc/q", "Back"),
            ("Ctrl+C", "Cancel lookup"),
        ],
    );
    Paragraph::new("> Wait (recommended)\nReading model information. No model reply is being generated. Keep waiting, or use the labelled exit controls.").wrap(Wrap { trim: false }).render(body, buffer);
}

#[cfg(test)]
mod viewport_tests {
    use super::*;
    #[test]
    fn catalog_lookup_full_frame() {
        let area = ratatui::layout::Rect::new(0, 0, 80, 24);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        render_catalog_wait(
            &setup_theme(None),
            area,
            &mut buffer,
            "Getting the model list",
        );
        let screen = buffer
            .content
            .chunks(80)
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!("catalog_lookup_80x24", screen);
    }
}

async fn catalog_with_help<T>(
    load: impl std::future::Future<Output = T>,
    guard: &mut squad_tui::terminal::TerminalGuard,
    terminal: &mut squad_tui::startup::StartupTerminal,
    pending: &mut std::collections::VecDeque<Event>,
    operation: &str,
    summary: impl Fn(&T) -> String,
) -> io::Result<Option<T>> {
    tokio::pin!(load);
    let mut help: Option<squad_tui::widgets::help::HelpState> = None;
    let mut completed = None;
    loop {
        if help.is_none() && completed.is_some() {
            return Ok(completed.take());
        }
        let theme = setup_theme(guard.capabilities().background);
        terminal.draw(|frame| {
            render_catalog_wait(&theme, frame.area(), frame.buffer_mut(), operation);
            if let Some(help) = &help {
                squad_tui::widgets::help::render_themed(
                    help,
                    frame.area(),
                    frame.buffer_mut(),
                    &theme,
                );
            }
        })?;
        tokio::select! {
            result=&mut load, if completed.is_none() => {
                if let Some(help) = &mut help { help.set_origin_notice(format!("{operation}\n{}\nClose help to continue to the next step.", summary(&result))); }
                completed = Some(result);
            },
            input=next_event(guard, pending) => {
                let input = input?;
                if interrupted(&input) { return Ok(None); }
                if let Some(open) = &mut help {
                    match input {
                        Event::Key(key) if key.kind != KeyEventKind::Release => { if open.key(&key) { help = None; } },
                        Event::Paste(text) => open.paste(&text),
                        _ => (),
                    }
                } else if setup_quit(&input) { return Ok(None); }
                else if matches!(&input, Event::Key(key) if key.kind != KeyEventKind::Release && matches!(key.code, KeyCode::F(1) | KeyCode::Char('?'))) {
                    let mut page = squad_tui::widgets::help::HelpState::read_only(squad_tui::help::HelpContext::CatalogWait);
                    page.notice = Some(format!("{operation}\nWaiting for the read-only catalog request. No paid scan has been approved by opening help."));
                    help = Some(page);
                }
            },
            _=tokio::time::sleep(Duration::from_millis(30))=>(),
        }
    }
}

static INTERRUPTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn quit_exit_code() -> u8 {
    if INTERRUPTED.load(std::sync::atomic::Ordering::SeqCst) {
        130
    } else {
        0
    }
}
pub async fn run(
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    existing: Option<&SquadConfig>,
    reuse_session: bool,
) -> Result<Option<SavedSetup>, String> {
    run_with_min_context(options, environment, existing, reuse_session, None).await
}

pub async fn run_with_min_context(
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    existing: Option<&SquadConfig>,
    reuse_session: bool,
    minimum_context: Option<u64>,
) -> Result<Option<SavedSetup>, String> {
    run_with_recovery_class(
        options,
        environment,
        existing,
        reuse_session,
        minimum_context,
        false,
        &[],
        None,
        None,
    )
    .await
}

/// PRD budget recovery explicitly offers a free roster; its scan and defaults
/// must not silently inherit the paid session's selection or full-source bounds.
pub async fn run_prd_free_recovery(
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    existing: &SquadConfig,
) -> Result<Option<SavedSetup>, String> {
    run_with_recovery_class(
        options,
        environment,
        Some(existing),
        true,
        None,
        true,
        &[],
        None,
        None,
    )
    .await
}

/// Recheck working models without defaulting to physical bindings that already
/// failed this retained Patch. Other setup paths retain their normal defaults.
pub async fn run_patch_model_recovery(
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    existing: &SquadConfig,
    excluded: &[String],
) -> Result<Option<SavedSetup>, String> {
    run_with_recovery_class(
        options,
        environment,
        Some(existing),
        true,
        None,
        false,
        excluded,
        None,
        None,
    )
    .await
}

/// Open an explicitly requested cheaper paid preset without reusing a premium roster.
pub async fn run_paid_price_recovery(
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    existing: &SquadConfig,
    class: squad_tui::wizard::PaidPriceClass,
) -> Result<Option<SavedSetup>, String> {
    run_with_recovery_class(
        options,
        environment,
        Some(existing),
        true,
        None,
        false,
        &[],
        Some(class),
        None,
    )
    .await
}
/// Replace only the failed PRD judge. Members and retained tree sources stay intact.
pub async fn run_prd_judge_recovery(
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    existing: &SquadConfig,
    failed: &[String],
) -> Result<Option<SavedSetup>, String> {
    run_with_recovery_class(
        options,
        environment,
        Some(existing),
        true,
        None,
        false,
        &[],
        None,
        Some(failed),
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn run_with_recovery_class(
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    existing: Option<&SquadConfig>,
    reuse_session: bool,
    minimum_context: Option<u64>,
    prd_free_recovery: bool,
    excluded_patch_models: &[String],
    paid_class: Option<squad_tui::wizard::PaidPriceClass>,
    judge_recovery: Option<&[String]>,
) -> Result<Option<SavedSetup>, String> {
    run_with_recovery_task(
        options,
        environment,
        existing,
        reuse_session,
        minimum_context,
        prd_free_recovery,
        excluded_patch_models,
        paid_class,
        judge_recovery,
        "Patch",
        None,
    )
    .await
}

/// Recheck physical bindings for a failed member stage without altering readiness facts.
pub async fn run_member_model_recovery(
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    existing: &SquadConfig,
    excluded: &[String],
    task: &str,
) -> Result<(Option<SavedSetup>, bool), String> {
    let mut exhausted = false;
    let saved = run_with_recovery_task(
        options,
        environment,
        Some(existing),
        true,
        None,
        false,
        excluded,
        None,
        None,
        task,
        Some(&mut exhausted),
    )
    .await?;
    Ok((saved, exhausted))
}

#[allow(clippy::too_many_arguments)]
async fn run_with_recovery_task(
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    existing: Option<&SquadConfig>,
    reuse_session: bool,
    minimum_context: Option<u64>,
    prd_free_recovery: bool,
    excluded_patch_models: &[String],
    paid_class: Option<squad_tui::wizard::PaidPriceClass>,
    judge_recovery: Option<&[String]>,
    member_recovery_task: &str,
    exhausted_result: Option<&mut bool>,
) -> Result<Option<SavedSetup>, String> {
    INTERRUPTED.store(false, std::sync::atomic::Ordering::SeqCst);
    KEY_SAVED.store(false, std::sync::atomic::Ordering::SeqCst);
    let mut recovery_exhausted = false;
    let result = run_inner(
        options,
        environment,
        existing,
        reuse_session,
        minimum_context,
        prd_free_recovery,
        excluded_patch_models,
        paid_class,
        judge_recovery,
        member_recovery_task,
        &mut recovery_exhausted,
    )
    .await;
    if let Some(output) = exhausted_result {
        *output = recovery_exhausted;
    }
    if matches!(&result, Ok(None)) && quit_exit_code() == 0 && !recovery_exhausted {
        if KEY_SAVED.load(std::sync::atomic::Ordering::SeqCst) {
            println!(
                "A validated key was saved privately. No model selections were changed. Run squad again when you are ready."
            );
        } else {
            println!("No setup changes were saved. Run squad again when you are ready.");
        }
    }
    result
}
#[allow(clippy::too_many_arguments)]
async fn run_inner(
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    existing: Option<&SquadConfig>,
    reuse_session: bool,
    minimum_context: Option<u64>,
    prd_free_recovery: bool,
    excluded_patch_models: &[String],
    paid_class: Option<squad_tui::wizard::PaidPriceClass>,
    judge_recovery: Option<&[String]>,
    member_recovery_task: &str,
    recovery_exhausted: &mut bool,
) -> Result<Option<SavedSetup>, String> {
    if let Some(config) = existing {
        crate::sessions::remember_config(config).map_err(|error| error.message)?;
    }
    let path = destination(options)?;
    let mut guard = squad_tui::terminal::TerminalGuard::enter_startup()
        .map_err(|_| "Cannot start setup terminal.")?;
    let mut terminal = Terminal::new(squad_tui::terminal::FrameBackend::new(
        squad_tui::terminal::TerminalOutput::default(),
    ))
    .map_err(|_| "Cannot start setup screen.")?;
    let mut pending = std::collections::VecDeque::new();
    let Some((mut path, mut session_only)) = setup_destination::choose(
        path,
        options,
        reuse_session,
        &mut terminal,
        &mut guard,
        &mut pending,
    )
    .await?
    else {
        return Ok(None);
    };
    // The selected destination is also the source boundary for subsequent
    // loads. A session-only choice must never reopen the original unreadable
    // or nonregular input, and an explicit replacement file must be honored.
    let mut selected_options = options.clone();
    selected_options.env_file = Some(path.clone());
    let options = &mut selected_options;
    let mut key_destination = (!session_only).then(|| squad_tui::startup::tidy_path(&path));
    let mut seed_env = environment.clone();
    seed_env.insert(
        "OPENROUTER_API_KEY".into(),
        "setup-temporary-credential".into(),
    );
    let seed = existing
        .cloned()
        .or_else(|| load_scan_config(options, &seed_env).ok());
    let base = seed
        .as_ref()
        .map(|c| c.openrouter_base_url.clone())
        .unwrap_or_else(|| {
            format!(
                "{}/",
                environment
                    .get("OPENROUTER_BASE_URL")
                    .map_or("https://openrouter.ai/api/v1", String::as_str)
                    .trim_end_matches('/')
            )
        });
    let mut key = existing
        .and_then(|c| c.openrouter_api_key.authorization_header().ok())
        .and_then(|h| {
            h.to_str()
                .ok()
                .map(|s| s.trim_start_matches("Bearer ").to_owned())
        })
        .or_else(|| environment.get("OPENROUTER_API_KEY").cloned())
        .unwrap_or_default();
    let mut status = String::new();
    let mut tone = Tone::Plain;
    let mut free_only = prd_free_recovery;
    let mut validated = false;
    if existing.is_some() {
        // Reuse the interactive cancellable validation loop for saved keys too.
        // In particular, never await provider validation while advertising input.
        pending.push_front(Event::Key(crossterm::event::KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::NONE,
        )));
    }
    let mut scan_session: Option<crate::sessions::Session> = None;
    let mut force_scan = false;
    let mut prefer_paid_scan = false;
    'setup: loop {
        let mut key_help: Option<squad_tui::widgets::help::HelpState> = None;
        while !validated {
            let theme = setup_theme(guard.capabilities().background);
            squad_tui::review_state::observe_setup(
                "setup.key",
                key_help.as_ref(),
                0,
                key.chars().count(),
                tone == Tone::Problem,
                &[],
            );
            terminal
                .draw(|f| {
                    render_key_at(
                        &theme,
                        f.area(),
                        f.buffer_mut(),
                        key.chars().count(),
                        &status,
                        tone,
                        key_destination.as_deref(),
                    );
                    if let Some(help) = &key_help {
                        squad_tui::widgets::help::render_themed(
                            help,
                            f.area(),
                            f.buffer_mut(),
                            &theme,
                        );
                    }
                })
                .map_err(|_| "Cannot draw setup.")?;
            guard.detect_background();
            let input = next_event(&mut guard, &mut pending)
                .await
                .map_err(|_| "Cannot read setup input.")?;
            if matches!(&input, Event::Paste(_))
                && let Some(help) = &mut key_help
            {
                help.refuse_private_paste();
                continue;
            }
            if let Event::Key(event) = &input {
                if event.kind == KeyEventKind::Release {
                    continue;
                }
                if let Some(help) = &mut key_help {
                    if interrupted(&input) {
                        return Ok(None);
                    }
                    if help.key(event) {
                        key_help = None;
                    }
                    continue;
                }
                if event.code == bindings::HELP_FUNCTION {
                    let mut help = squad_tui::widgets::help::HelpState::read_only(
                        squad_tui::help::HelpContext::WizardKey,
                    );
                    if tone == Tone::Problem {
                        let cause = crate::explain::scrub(&status);
                        help.notice = Some(match squad_tui::help::setup::repair(&cause) {
                            Some(fix) => format!("{cause}\n{fix}"),
                            None => cause,
                        });
                    }
                    key_help = Some(help);
                    continue;
                }
            }
            if stopped(&input) {
                if interrupted(&input) && key.is_empty() {
                    return Ok(None);
                }
                if confirm_quit_setup(&mut terminal, &mut guard, &mut pending).await? {
                    return Ok(None);
                }
                continue;
            }
            match input {
                Event::Paste(text) => key.extend(text.chars().filter(|c| !c.is_control())),
                Event::Key(event) if event.kind != KeyEventKind::Release => match event.code {
                    bindings::OPEN_KEY_PAGE if event.modifiers.contains(KeyModifiers::ALT) => {
                        status = open_key_page();
                        tone = Tone::Plain;
                    }
                    bindings::HELP_FUNCTION => {
                        status="Paste your key, then press Enter to check it. Nothing is saved until you finish setup or explicitly choose to save the key and try later. Esc opens Quit setup; Enter keeps editing.".into();
                        tone = Tone::Plain;
                    }
                    KeyCode::Char(_) if append_key_text(&mut key, &event) => {}
                    bindings::BACKSPACE => {
                        key.pop();
                    }
                    bindings::ENTER => {
                        terminal
                            .draw(|f| {
                                render_key_at(
                                    &theme,
                                    f.area(),
                                    f.buffer_mut(),
                                    key.chars().count(),
                                    "Checking your key with OpenRouter… Ctrl+C cancels",
                                    Tone::Working,
                                    key_destination.as_deref(),
                                )
                            })
                            .map_err(|_| "Cannot draw setup.")?;
                        let candidate_key = key.clone();
                        let validation = validate_key(&base, &candidate_key);
                        tokio::pin!(validation);
                        let mut checking_help: Option<squad_tui::widgets::help::HelpState> = None;
                        let mut completed: Option<Result<bool, String>> = None;
                        let result = loop {
                            if checking_help.is_none() && completed.is_some() {
                                break completed.take();
                            }
                            let theme = setup_theme(guard.capabilities().background);
                            squad_tui::review_state::observe_setup(
                                "setup.key-check",
                                checking_help.as_ref(),
                                0,
                                key.chars().count(),
                                false,
                                &[],
                            );
                            terminal
                                .draw(|frame| {
                                    render_key_at(
                                        &theme,
                                        frame.area(),
                                        frame.buffer_mut(),
                                        key.chars().count(),
                                        "Checking your key with OpenRouter… Ctrl+C cancels",
                                        Tone::Working,
                                        key_destination.as_deref(),
                                    );
                                    if let Some(help) = &checking_help {
                                        squad_tui::widgets::help::render_themed(
                                            help,
                                            frame.area(),
                                            frame.buffer_mut(),
                                            &theme,
                                        );
                                    }
                                })
                                .map_err(|_| "Cannot draw setup.")?;
                            tokio::select! {
                                result=&mut validation, if completed.is_none() => {
                                    if let Some(help) = &mut checking_help {
                                        help.set_origin_notice(match &result {
                                            Ok(_) => "The key was accepted. Close help to continue to model checks. Nothing is saved yet.".into(),
                                            Err(cause) => format!("{}
{}
Close help to return to key entry.", crate::explain::scrub(cause), squad_tui::help::setup::repair(cause).unwrap_or("Check the provider and retry, or exit setup.")),
                                        });
                                    }
                                    completed = Some(result);
                                },
                                input=next_event(&mut guard, &mut pending) => {
                                    let input = input.map_err(|_| "Cannot read setup input.")?;
                                    if interrupted(&input) { break None; }
                                    match input {
                                        Event::Key(event) if event.kind != KeyEventKind::Release => {
                                            if let Some(help) = &mut checking_help { if help.key(&event) { checking_help = None; } }
                                            else if matches!(event.code, KeyCode::F(1) | KeyCode::Char('?')) { checking_help = Some(squad_tui::widgets::help::HelpState::read_only(squad_tui::help::HelpContext::KeyCheck)); }
                                            else if bindings::matches(&event, Action::Escape) { break None; }
                                        },
                                        Event::Paste(_) => if let Some(help) = &mut checking_help { help.refuse_private_paste(); },
                                        _ => (),
                                    }
                                },
                                _=tokio::time::sleep(Duration::from_millis(30))=>(),
                            }
                        };
                        match result {
                            None => {
                                INTERRUPTED.store(false, std::sync::atomic::Ordering::SeqCst);
                                status =
                                    "Key check cancelled. Enter retries · Esc opens Quit setup."
                                        .into();
                                tone = Tone::Plain;
                            }
                            Some(Ok(free)) => {
                                free_only = prd_free_recovery || free;
                                validated = !(prefer_paid_scan && free_only);
                                if !validated {
                                    status="This key still has no paid credits. Add credits or enter a funded key, then press Enter to check again. Esc opens Quit setup.".into();
                                    tone = Tone::Problem;
                                }
                            }
                            Some(Err(message)) => {
                                status = message;
                                tone = Tone::Problem;
                                key.clear();
                            }
                        }
                    }
                    _ => (),
                },
                _ => (),
            }
            if status.starts_with("Key rejected") && !key.is_empty() {
                status = "Previous key was rejected. Press Enter to check this one.".into();
                tone = Tone::Plain;
            }
        }
        // Keep the room's original price class across the scan consent screen.
        // Choosing a free scan changes the scan, not the roster being replaced.
        let paid_context_repair =
            minimum_context.is_some() && session_scan_includes_paid(existing, false);
        let mut include_paid = !free_only
            && (std::mem::take(&mut prefer_paid_scan)
                || session_scan_includes_paid(existing, free_only));
        {
            let theme = setup_theme(guard.capabilities().background);
            terminal
                .draw(|f| {
                    let body = squad_tui::wizard::frame(&theme, f.area(), f.buffer_mut(), "Squad setup · 2 of 3 · Getting the model list", &[("Esc","Back")]);
                    Paragraph::new(vec![
                        ratatui::text::Line::styled("Fetching the free-model list from OpenRouter and the Squad repository…", theme.chrome()),
                        ratatui::text::Line::styled("If you are offline, Squad uses the list included with this version.", theme.quiet_chrome()),
                    ]).wrap(Wrap{trim:false}).render(body, f.buffer_mut())
                })
                .map_err(|_| "Cannot draw catalog update.")?;
        }
        let Some(catalog) = catalog_with_help(
            crate::catalog::for_setup(options, environment, &base),
            &mut guard,
            &mut terminal,
            &mut pending,
            "Getting the model list",
            |catalog| crate::catalog::status_line(catalog, &base),
        )
        .await
        .map_err(|_| "Cannot read catalog input.")?
        else {
            INTERRUPTED.store(false, std::sync::atomic::Ordering::SeqCst);
            validated = false;
            status =
                "Model lookup cancelled. Key kept; Enter retries · Esc opens Quit setup.".into();
            continue 'setup;
        };
        let mut candidates =
            recovery_candidates(crate::catalog::picker_candidates(&catalog), existing);
        let mut env = environment.clone();
        env.insert("OPENROUTER_API_KEY".into(), key.clone());
        env.insert("OPENROUTER_BASE_URL".into(), base.clone());
        let mut scan = accepted_scan_config(options, &env, existing)?;
        scan.ping.force |= force_scan;
        prepare_scan_session(&mut scan, &mut scan_session, reuse_session)?;
        let Some(metadata) = catalog_with_help(
            squad_core::ping::scan_catalog(&scan),
            &mut guard,
            &mut terminal,
            &mut pending,
            "Reading model identities and scan prices",
            |result| {
                if result.is_ok() {
                    "Model identities and prices are ready.".into()
                } else {
                    "Model identities or prices are unavailable. No model checks were sent.".into()
                }
            },
        )
        .await
        .map_err(|_| "Cannot read catalog input.")?
        else {
            validated = false;
            status =
                "Model lookup cancelled. Key kept; Enter retries · Esc opens Quit setup.".into();
            continue 'setup;
        };
        let metadata = match metadata {
            Ok(metadata) => metadata,
            Err(_) => {
                validated = false;
                status = "Model prices could not be loaded. No model checks were sent. Enter retries; Esc opens Quit setup.".into();
                continue 'setup;
            }
        };
        for candidate in &mut candidates {
            if let Some(model) = metadata.models.get(candidate.id.trim_start_matches('~')) {
                candidate.free = model.is_free();
            }
        }
        let paid_judge = scan_judge_model(&catalog, existing, true)?;
        let paid_plan =
            scan_plan::ScanPlan::build(metadata.clone(), &candidates, &paid_judge, true);
        let mut paid_admission = if !free_only && paid_plan.paid_roles > 0 {
            match scan_admission::ScanAdmission::prepare(&scan, &paid_plan.snapshot) {
                Ok(admission) => Some(admission),
                Err(reason) => {
                    validated = false;
                    status = format!(
                        "Scan refused: {reason}. No checks sent; Enter retries, Esc returns."
                    );
                    continue 'setup;
                }
            }
        } else {
            None
        };
        if !free_only {
            use scan_admission::ClippedConsent;
            let mut scan_help: Option<squad_tui::widgets::help::HelpState> = None;
            loop {
                let estimate = match &paid_admission {
                    Some(admission) => admission.quote_text()?,
                    None => paid_plan.consent(scan.budget.daily_max_usd),
                };
                let theme = setup_theme(guard.capabilities().background);
                squad_tui::review_state::observe_setup(
                    "setup.consent",
                    scan_help.as_ref(),
                    0,
                    0,
                    false,
                    &[],
                );
                let mut painted_quote = None;
                let mut clipped = None;
                terminal
                    .draw(|f| {
                        if paid_admission
                            .as_ref()
                            .is_some_and(|a| a.refused() || include_paid && a.requires_approval())
                        {
                            if let Some(admission) = &mut paid_admission {
                                // The quote was checked before drawing; no provider call occurs here.
                                let _ = admission.render(
                                    &theme,
                                    f.area(),
                                    f.buffer_mut(),
                                    include_paid,
                                );
                            }
                        } else if paid_admission.is_none() {
                            scan_admission::render_free_consent(&theme, f.area(), f.buffer_mut());
                        } else {
                            squad_tui::wizard::render_scan_consent_with_default(
                                &theme,
                                f.area(),
                                f.buffer_mut(),
                                &estimate,
                                include_paid,
                            );
                        }
                        if scan_help.is_none()
                            && let Some(admission) = &paid_admission
                        {
                            painted_quote = admission.painted_quote(f.area(), f.buffer_mut());
                            if painted_quote.is_none() && !admission.refused() {
                                clipped = Some(scan_admission::render_resize_consent(
                                    f.area(),
                                    f.buffer_mut(),
                                    include_paid,
                                ));
                            }
                        }
                        if let Some(help) = &scan_help {
                            squad_tui::widgets::help::render_themed(
                                help,
                                f.area(),
                                f.buffer_mut(),
                                &theme,
                            );
                        }
                    })
                    .map_err(|_| "Cannot draw setup.")?;
                let input = next_event(&mut guard, &mut pending)
                    .await
                    .map_err(|_| "Cannot read setup input.")?;
                if interrupted(&input) {
                    if confirm_quit_setup(&mut terminal, &mut guard, &mut pending).await? {
                        return Ok(None);
                    }
                    continue;
                }
                if let Some(help) = &mut scan_help {
                    match input {
                        Event::Key(key) if key.kind != KeyEventKind::Release => {
                            if help.key(&key) {
                                scan_help = None;
                            }
                        }
                        Event::Paste(text) => help.paste(&text),
                        _ => (),
                    }
                    continue;
                }
                if stopped(&input) {
                    validated = false;
                    status = "Key not saved. Edit it or press Enter to check again.".into();
                    tone = Tone::Plain;
                    continue 'setup;
                }
                if let Event::Key(event) = input
                    && event.kind == KeyEventKind::Press
                    && event.modifiers.is_empty()
                {
                    match event.code {
                        bindings::HELP_QUESTION | bindings::HELP_FUNCTION => {
                            let mut help = squad_tui::widgets::help::HelpState::read_only(
                                squad_tui::help::HelpContext::ScanConsent,
                            );
                            let scope = if paid_admission.as_ref().is_some_and(|a| !a.refused()) {
                                squad_store::accounting::SESSION_LIMIT_SCOPE
                            } else {
                                ""
                            };
                            help.notice = Some(format!(
                                "{} Esc or q returns to key entry.\n{estimate} {scope}",
                                if paid_admission.is_none() {
                                    "Enter or f checks free models. No paid models are available to check."
                                } else if paid_admission.as_ref().is_some_and(|a| a.refused()) {
                                    "Paid checks are unavailable. Press f for free checks or Esc to go Back."
                                } else if let Some(layout) = clipped {
                                    match (layout, include_paid) {
                                        (ClippedConsent::ResizeOnly, _) => {
                                            "Make the window larger to see the scan choices."
                                        }
                                        (ClippedConsent::Compact, true) => {
                                            "Enter goes Back without checks. Make the window larger to see the scan choices."
                                        }
                                        (ClippedConsent::Compact, false) => {
                                            "Enter checks free models. Make the window larger to see the paid choice."
                                        }
                                        (ClippedConsent::Full, true) => {
                                            "Enter goes Back without checks. Make the window larger to read the paid maximum. Press f for free checks."
                                        }
                                        (ClippedConsent::Full, false) => {
                                            "Enter or f checks free models. Make the window larger to read the paid maximum and see the paid choice."
                                        }
                                    }
                                } else if include_paid
                                    && paid_admission
                                        .as_ref()
                                        .is_some_and(|a| a.requires_approval())
                                {
                                    "Enter/Esc/q goes Back without checks. Only a accepts this exact review; f checks only free models. A refusal cannot be overridden."
                                } else if include_paid {
                                    "The shared admission policy allows this exact scan. Enter runs; f checks only free models."
                                } else {
                                    "Free-only scan is selected. Enter or f checks free models; a approves the paid scan described below."
                                }
                            ));
                            scan_help = Some(help);
                        }
                        bindings::FREE_MODELS
                            if matches!(
                                clipped,
                                Some(ClippedConsent::Compact | ClippedConsent::ResizeOnly)
                            ) =>
                        {
                            continue;
                        }
                        bindings::ENTER if clipped == Some(ClippedConsent::ResizeOnly) => continue,
                        bindings::FREE_MODELS => {
                            include_paid = false;
                            break;
                        }
                        bindings::ENTER => {
                            if include_paid
                                && let Some(admission) = &mut paid_admission
                                && !admission.start_painted_event(event, painted_quote.as_ref())?
                            {
                                validated = false;
                                continue 'setup;
                            }
                            break;
                        }
                        bindings::APPROVE_PAID if clipped.is_some() => continue,
                        bindings::APPROVE_PAID => {
                            let Some(admission) = &mut paid_admission else {
                                continue;
                            };
                            if !admission.start_painted_event(event, painted_quote.as_ref())? {
                                continue;
                            }
                            include_paid = true;
                            break;
                        }
                        bindings::QUIT_LETTER => {
                            validated = false;
                            continue 'setup;
                        }
                        _ => (),
                    }
                }
            }
        }
        if !include_paid {
            paid_admission = None;
        }
        let preserve_room_judge =
            existing.is_some_and(|config| include_paid || judge_is_free(config));
        scan.judge.model = scan_judge_model(&catalog, existing, include_paid)?;
        let scan_plan = if include_paid {
            paid_plan
        } else {
            scan_plan::ScanPlan::build(metadata, &candidates, &scan.judge.model, false)
        };
        scan.agents = candidates
            .iter()
            .filter(|c| !c.hidden && (include_paid || c.free))
            .map(|c| {
                Ok(AgentConfig {
                    nick: c.nick.parse().map_err(|_| "Invalid candidate nick.")?,
                    model: c.id.clone(),
                    persona: String::new(),
                    reasoning_effort: None,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        if paid_admission.is_none() && scan_admission::has_targets(&scan_plan.snapshot) {
            let admission = match scan_admission::ScanAdmission::prepare(&scan, &scan_plan.snapshot)
            {
                Ok(admission) => admission,
                Err(reason) => {
                    validated = false;
                    status = format!(
                        "Free scan unavailable: {reason}. No checks sent; refresh prices or go Back."
                    );
                    continue 'setup;
                }
            };
            // A free-only snapshot cannot gain paid authority from a refreshed
            // price. Admission must allow its exact zero-cost job before checks.
            if admission.requires_approval() {
                validated = false;
                status = format!(
                    "Free scan not admitted: {}. No checks sent; refresh the catalog or go Back.",
                    admission.quote_text()?
                );
                continue 'setup;
            }
            paid_admission = Some(admission);
        }
        // Keep scan authority and settlement durably in the selected data root.
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let progress = |seat: &squad_agents::resolver::PinnedModel| {
            let _ = tx.send(squad_tui::startup::SeatProgress {
                free: seat.free,
                nick: seat.nick.clone(),
                result: if seat.model.is_some() {
                    Ok(format!(
                        "{}{}",
                        seat.error.as_deref().unwrap_or("resolved"),
                        if seat.free { " [free]" } else { "" }
                    ))
                } else {
                    Err(seat
                        .error
                        .clone()
                        .unwrap_or_else(|| "provider error; retry".into()))
                },
            });
        };
        let mut screen = squad_tui::startup::StartupScreen::for_setup(&scan);
        screen.set_catalog_status(Some(crate::catalog::status_line(&catalog, &base)));
        let started = std::time::Instant::now();
        let check = async {
            if let Some(admission) = &mut paid_admission {
                admission.run(&scan, &progress).await
            } else {
                Ok(scan_admission::unavailable_report(
                    &scan_plan.snapshot,
                    &progress,
                ))
            }
        };
        tokio::pin!(check);
        let mut scan_help: Option<squad_tui::widgets::help::HelpState> = None;
        let mut completed_scan = None;
        let mut report = loop {
            if scan_help.is_none()
                && let Some(result) = completed_scan.take()
            {
                break result;
            }
            let theme = setup_theme(guard.capabilities().background);
            screen.set_background(guard.capabilities().background);
            squad_tui::review_state::observe_setup(
                "setup.scan",
                scan_help.as_ref(),
                0,
                0,
                false,
                &[],
            );
            terminal
                .draw(|f| {
                    if let Some(help) = &scan_help {
                        squad_tui::widgets::help::render_themed(
                            help,
                            f.area(),
                            f.buffer_mut(),
                            &theme,
                        );
                    } else {
                        screen.render(f.area(), f.buffer_mut(), started.elapsed());
                    }
                })
                .map_err(|_| "Cannot draw setup scan.")?;
            tokio::select! {
                result=&mut check, if completed_scan.is_none()=>{
                    let result = result.map_err(|e|e.to_string())?;
                    if let Some(help) = &mut scan_help {
                        help.set_origin_notice("Model checks finished. Close help to inspect the results and choose models. Nothing is saved yet.".into());
                        completed_scan = Some(result);
                    } else { break result; }
                },
                update=rx.recv()=>if let Some(update)=update{screen.update(update);},
                input=next_event(&mut guard,&mut pending)=>{
                    let input=input.map_err(|_| "Cannot read scan input.")?;
                    if let Some(help) = &mut scan_help {
                        if interrupted(&input) {
                            scan_help = None;
                        } else {
                            match input {
                                Event::Key(key) if key.kind != KeyEventKind::Release => { if help.key(&key) { scan_help = None; } },
                                Event::Paste(text) => help.paste(&text),
                                _ => (),
                            }
                            continue;
                        }
                    }
                    if setup_quit(&input) {
                        INTERRUPTED.store(false, std::sync::atomic::Ordering::SeqCst);
                        validated = !free_only;
                        status = "Model scan cancelled. Key kept; Enter retries · Esc opens Quit setup.".into();
                        continue 'setup;
                    }
                    if matches!(&input, Event::Key(k) if k.kind!=KeyEventKind::Release && matches!(k.code,bindings::HELP_QUESTION|bindings::HELP_FUNCTION)) {scan_help = Some(screen.help());}
                },
                _=tokio::time::sleep(Duration::from_millis(30))=>(),
            }
        };
        // Unscanned paid candidates remain visible, clearly labelled and unticked.
        for c in candidates.iter().filter(|c| !c.free && !include_paid) {
            report.models.push(PingResult {
                nick: c.nick.clone(),
                model: c.id.clone(),
                free: false,
                price_known: false,
                ok: false,
                // No paid request was made. Do not infer an account-credit
                // failure from the user's choice of a free-only scan.
                detail: "provider error; paid scan not approved".into(),
                response: None,
                latency_ms: 0,
                cached_age_seconds: None,
                readiness: None,
            });
        }
        let stale = report
            .models
            .iter()
            .filter(|m| !m.ok && m.detail.contains("not found"))
            .map(|m| m.nick.as_str())
            .collect::<Vec<_>>();
        let stale_notice = (!stale.is_empty()).then(||format!("Dropped unavailable bindings: {}. Choose the working models below, retry the scan, or go back.", stale.join(", ")));
        // Picker eligibility follows the scan the user approved, rather than
        // whether their account happens to have paid credits available.
        let quota_notice = quota::for_report(&report, chrono::Utc::now());
        let mut picker = Picker::new(candidates, report, !include_paid);
        picker.preferred_judge = catalog
            .candidates
            .iter()
            .find(|candidate| {
                candidate.recommended_judge
                    && candidate.proven.as_ref().is_some_and(|proof| proof.ruling)
            })
            .map(|candidate| candidate.model_id.clone());
        let preserve_room_judge =
            preserve_room_judge && scanned_room_judge_is_usable(&picker, include_paid);
        restore_picker_selection(&mut picker, existing);
        picker.proof_checked_dates = catalog
            .candidates
            .iter()
            .filter_map(|candidate| {
                candidate
                    .proven
                    .as_ref()
                    .filter(|proof| proof.complete())
                    .map(|proof| (candidate.model_id.clone(), proof.checked.clone()))
            })
            .collect();
        picker.apply_proven(catalog.proven.clone());
        apply_member_recovery_selection(&mut picker, excluded_patch_models, member_recovery_task);
        if picker.nothing_works() {
            picker.selected = 0;
        }
        // The picker and context/price presets consume the consented snapshot;
        // refreshing here could silently change availability or quoted prices.
        let prices = Some(scan_plan.snapshot.catalog.models.clone());
        if let Some(minimum) = minimum_context {
            apply_context_repair(
                &mut picker,
                prices.as_ref().unwrap_or(&Default::default()),
                minimum,
                paid_context_repair,
            );
        }
        if let Some(prices) = prices {
            for c in &picker.candidates {
                if c.free {
                    continue;
                }
                let r = picker.results.iter().find(|r| r.nick == c.nick);
                if let Some(model) = r
                    .and_then(|r| prices.get(&r.model))
                    .or_else(|| prices.get(c.id.trim_start_matches('~')))
                    && let Ok(p) = squad_store::accounting::CatalogPrices::for_model(
                        &model.id,
                        &model.pricing,
                        &model.supported_parameters,
                    )
                {
                    picker.reply_prices.insert(c.nick.clone(), p.cost(500, 500));
                }
            }
        }

        if include_paid && minimum_context.is_none() && excluded_patch_models.is_empty() {
            if let Some(class) = paid_class {
                picker.apply_paid_price_class(class);
            } else if session_scan_includes_paid(existing, false) {
                restore_picker_selection(&mut picker, existing);
                picker.paid_price_class = None;
            } else {
                picker.apply_paid_price_class(squad_tui::wizard::PaidPriceClass::Mid);
            }
        }
        if picker.nothing_works() && minimum_context.is_some() {
            picker.selected = 3;
            picker.message = if include_paid {
                "No checked replacement fits this step. Use free models ($0.00) is selected; the paid roster will be replaced only after confirmation.".into()
            } else {
                "No proven free replacement fits this step. Back is selected: return to edit the brief; the original material is kept.".into()
            };
        }
        if !reuse_session && quota_notice.is_some() && unavailable::no_usable(&picker) {
            loop {
                match unavailable::choose(
                    &picker,
                    quota_notice.as_ref(),
                    session_only,
                    &mut terminal,
                    &mut guard,
                    &mut pending,
                )
                .await?
                {
                    unavailable::Decision::Later => {
                        if session_only {
                            return Ok(None);
                        }
                        match credential::save(&path, &key) {
                            Ok(()) => {
                                KEY_SAVED.store(true, std::sync::atomic::Ordering::SeqCst);
                                return Ok(None);
                            }
                            Err(reason) => {
                                let Some((chosen, memory_only)) =
                                    setup_destination::choose_after_failure(
                                        path.clone(),
                                        reason,
                                        options,
                                        &mut terminal,
                                        &mut guard,
                                        &mut pending,
                                    )
                                    .await?
                                else {
                                    return Ok(None);
                                };
                                path = chosen;
                                session_only = memory_only;
                                options.env_file = Some(path.clone());
                                key_destination =
                                    (!session_only).then(|| squad_tui::startup::tidy_path(&path));
                            }
                        }
                    }
                    unavailable::Decision::Quit => return Ok(None),
                    unavailable::Decision::Paid => {
                        if free_only {
                            validated = false;
                            status="This key has no paid credits. Add credits at OpenRouter or enter a funded key, then check it to review the paid scan price. Esc opens Quit setup. Nothing is saved yet.".into();
                            tone = Tone::Plain;
                        }
                        prefer_paid_scan = true;
                        force_scan = true;
                        continue 'setup;
                    }
                }
            }
        }
        if let Some(failed) = judge_recovery {
            let current = existing.ok_or("Judge repair requires an active room.")?;
            let choices = judge_recovery_choices(&picker, current, failed);
            let mut menu = judge_recovery_menu(&picker, current, &choices, 0);
            let mut recovery_help = None;
            loop {
                let theme = setup_theme(guard.capabilities().background);
                terminal
                    .draw(|f| {
                        menu.render(f.area(), f.buffer_mut(), &theme, false);
                        if let Some(help) = &recovery_help {
                            squad_tui::widgets::help::render_themed(
                                help,
                                f.area(),
                                f.buffer_mut(),
                                &theme,
                            );
                        }
                    })
                    .map_err(|_| "Cannot draw judge selection.")?;
                let event = next_event(&mut guard, &mut pending)
                    .await
                    .map_err(|_| "Cannot read judge selection.")?;
                if interrupted(&event) {
                    if confirm_quit_setup(&mut terminal, &mut guard, &mut pending).await? {
                        return Ok(None);
                    }
                    continue;
                }
                if member_recovery_help_event(&mut recovery_help, &event, &menu, &picker) {
                    continue;
                }
                if stopped(&event) {
                    return Ok(None);
                }
                if let Event::Key(event) = event
                    && event.kind != KeyEventKind::Release
                {
                    use squad_tui::widgets::menu::Choice;
                    if let Choice::Selected(action) = menu.key(event) {
                        match action {
                            JudgeSelection::Back => return Ok(None),
                            JudgeSelection::Rescan => {
                                force_scan = true;
                                continue 'setup;
                            }
                            JudgeSelection::Page(page) => {
                                menu = judge_recovery_menu(&picker, current, &choices, page)
                            }
                            JudgeSelection::Model(index) => {
                                let judge = &choices[index].model;
                                let members = session_member_candidates(current);
                                let checked = vec![true; members.len()];
                                if !session_only {
                                    save(&path, &key, &members, &checked, judge)?;
                                }
                                env = judge_recovery_environment(env, current, judge);
                                let mut next = current.clone();
                                next.judge.model = judge.clone();
                                next.openrouter_api_key = scan.openrouter_api_key.clone();
                                crate::sessions::remember_config(&next)
                                    .map_err(|error| error.message)?;
                                squad_tui::startup::handoff(guard, terminal);
                                return Ok(Some(SavedSetup {
                                    environment: env,
                                    path,
                                    resume: scan_session.as_ref().map(|session| session.id.clone()),
                                    session_config: Some(next),
                                }));
                            }
                        }
                    }
                }
            }
        }
        if member_recovery_task == "Participants" {
            prepare_participant_recovery(&mut picker, 4);
        }
        if !excluded_patch_models.is_empty() {
            let available = eligible_member_recovery_models(&picker, excluded_patch_models).len();
            let required = required_member_recovery_count(member_recovery_task);
            if available < required {
                let mut menu =
                    member_recovery_exhausted_menu(member_recovery_task, available, required);
                let mut recovery_help = None;
                loop {
                    let theme = setup_theme(guard.capabilities().background);
                    terminal
                        .draw(|frame| {
                            menu.render(frame.area(), frame.buffer_mut(), &theme, false);
                            if let Some(help) = &recovery_help {
                                squad_tui::widgets::help::render_themed(
                                    help,
                                    frame.area(),
                                    frame.buffer_mut(),
                                    &theme,
                                );
                            }
                        })
                        .map_err(|_| "Cannot draw exhausted member recovery.")?;
                    let event = next_event(&mut guard, &mut pending)
                        .await
                        .map_err(|_| "Cannot read exhausted recovery input.")?;
                    if interrupted(&event) {
                        if confirm_quit_setup(&mut terminal, &mut guard, &mut pending).await? {
                            return Ok(None);
                        }
                        continue;
                    }
                    if member_recovery_help_event(&mut recovery_help, &event, &menu, &picker) {
                        continue;
                    }
                    if stopped(&event) {
                        return Ok(None);
                    }
                    if let Event::Key(event) = event
                        && event.kind != KeyEventKind::Release
                        && let squad_tui::widgets::menu::Choice::Selected(action) = menu.key(event)
                    {
                        match action {
                            MemberRecoveryExhaustedAction::Return => {
                                *recovery_exhausted = true;
                                return Ok(None);
                            }
                            MemberRecoveryExhaustedAction::Rescan => {
                                force_scan = true;
                                continue 'setup;
                            }
                        }
                    }
                }
            }
        }
        let mut picker_help: Option<squad_tui::widgets::help::HelpState> = None;
        loop {
            let theme = setup_theme(guard.capabilities().background);
            let judge_notice = match (
                stale_notice.as_deref(),
                debate_judge_with_existing(
                    &picker,
                    preserve_room_judge && picker.paid_price_class.is_none(),
                )
                .and_then(|(_, notice)| notice),
            ) {
                (Some(stale), Some(judge)) => Some(format!("{stale} {judge}")),
                (Some(stale), None) => Some(stale.to_owned()),
                (None, judge) => judge,
            };
            if let Some(minimum) = minimum_context
                && !paid_context_repair
                && !picker.nothing_works()
            {
                picker.message = free_context_repair_message(&picker, minimum);
            }
            squad_tui::review_state::observe_setup(
                "setup.picker",
                picker_help.as_ref(),
                picker.selected,
                0,
                picker.ready_count() == 0,
                &picker.checked,
            );
            terminal
                .draw(|f| {
                    picker.render_themed_with_judge(
                        &theme,
                        f.area(),
                        f.buffer_mut(),
                        judge_notice.as_deref(),
                    );
                    if let Some(help) = &picker_help {
                        squad_tui::widgets::help::render_themed(
                            help,
                            f.area(),
                            f.buffer_mut(),
                            &theme,
                        );
                    }
                })
                .map_err(|_| "Cannot draw model picker.")?;
            let input = next_event(&mut guard, &mut pending)
                .await
                .map_err(|_| "Cannot read picker input.")?;
            if interrupted(&input) {
                if confirm_quit_setup(&mut terminal, &mut guard, &mut pending).await? {
                    return Ok(None);
                }
                continue;
            }
            if let Event::Paste(text) = &input
                && let Some(help) = &mut picker_help
            {
                help.paste(text);
                continue;
            }
            if let Event::Key(event) = &input {
                if event.kind == KeyEventKind::Release {
                    continue;
                }
                if let Some(help) = &mut picker_help {
                    if help.key(event) {
                        picker_help = None;
                    }
                    continue;
                }
                if matches!(event.code, KeyCode::F(1) | KeyCode::Char('?')) {
                    picker_help = Some(picker.help());
                    continue;
                }
            }
            if stopped(&input) {
                if reuse_session {
                    return Ok(None);
                }
                validated = !free_only;
                status = "Nothing saved. Check your key again; Esc opens Quit setup.".into();
                tone = Tone::Plain;
                continue 'setup;
            }
            if let Event::Key(event) = input
                && event.kind != KeyEventKind::Release
            {
                if picker.nothing_works() {
                    match event.code {
                        KeyCode::Up => picker.selected = picker.selected.saturating_sub(1),
                        KeyCode::Down => picker.selected = (picker.selected + 1).min(3),
                        KeyCode::Enter
                        | KeyCode::Char('r')
                        | KeyCode::Char('k')
                        | KeyCode::Char('f')
                        | KeyCode::Char('b')
                        | KeyCode::Char('q') => {
                            let action = match event.code {
                                KeyCode::Char('r') => 0,
                                KeyCode::Char('k') => 1,
                                KeyCode::Char('f') => 2,
                                KeyCode::Char('b') | KeyCode::Char('q') => 3,
                                _ => picker.selected,
                            };
                            if action == 0 || action == 2 {
                                if action == 2 {
                                    free_only = true;
                                }
                                force_scan = true;
                                continue 'setup;
                            }
                            if reuse_session && action == 3 {
                                return Ok(None);
                            }
                            validated = false;
                            key.clear();
                            continue 'setup;
                        }
                        _ => {}
                    }
                    continue;
                }
                if picker.low_ready() {
                    let choice = match event.code {
                        bindings::EXPERT => {
                            if !picker.expert {
                                picker.toggle_expert();
                            }
                            picker.low_ready_ack = true;
                            continue;
                        }
                        bindings::ENTER => picker.low_ready_default(),
                        bindings::USE_READY if picker.ready_count() > 0 => 0,
                        bindings::INCLUDE_SHAKY => 1,
                        bindings::APPROVE_PAID => 2,
                        bindings::ESCAPE | bindings::QUIT_LETTER => {
                            if reuse_session {
                                return Ok(None);
                            }
                            validated = !free_only;
                            continue 'setup;
                        }
                        _ => continue,
                    };
                    match choice {
                        0 => picker.use_ready(),
                        1 => picker.include_shaky(),
                        _ => {
                            validated = !free_only;
                            continue 'setup;
                        }
                    }
                    continue;
                }
                match event.code {
                    KeyCode::Char('1'|'2'|'3') if picker.paid_scanned()=> {
                        let class=match event.code {KeyCode::Char('1')=>squad_tui::wizard::PaidPriceClass::Cheap,KeyCode::Char('3')=>squad_tui::wizard::PaidPriceClass::Premium,_=>squad_tui::wizard::PaidPriceClass::Mid};
                        picker.apply_paid_price_class(class);
                        apply_member_recovery_selection(&mut picker,excluded_patch_models,member_recovery_task);
                    },
                    bindings::EXPERT=>{picker.toggle_expert();},
                    bindings::QUIT_LETTER=>{if reuse_session {return Ok(None);} validated= !free_only; continue 'setup;},
                    bindings::SETUP_RETRY=>{force_scan=true; continue 'setup;},
                    bindings::UP|bindings::PREVIOUS_ROW=>picker.move_row(false),
                    bindings::DOWN|bindings::NEXT_ROW=>picker.move_row(true),
                    bindings::SELECT=>picker.toggle(),
                    bindings::FREE_MODELS=>picker.select_free(),
                    bindings::HELP_QUESTION=>picker.message="Tick 1 to 12 members. FREE models cost nothing; PAID ones are charged to your OpenRouter credits. Enter saves and opens the room.".into(),
                    bindings::ENTER if picker.valid()=>{
                        if member_recovery_task == "Participants" && let Err(message) = participant_recovery_selection(&picker, 4) { picker.message = message; continue; }
                        if !excluded_patch_models.is_empty() && picker.count()<required_member_recovery_count(member_recovery_task) {
                            picker.message=format!("Choose at least {} fresh ready models for this {member_recovery_task}; Space changes a tick, r rescans, Esc returns with saved evidence.",required_member_recovery_count(member_recovery_task));
                            continue;
                        }

                        if !excluded_patch_models.is_empty() && !fresh_patch_selection(&picker,excluded_patch_models) {
                            picker.message=format!("Failed {member_recovery_task} bindings cannot be saved as replacements. Space unticks them; choose fresh ready models, r rescan, or Esc return with saved evidence.");
                            continue;
                        }
                        let selected:Vec<_>=picker.candidates.iter().zip(&picker.checked).filter_map(|(c,t)|t.then_some(c)).collect();
                        let Some((judge, _))=debate_judge_with_existing(&picker, preserve_room_judge && picker.paid_price_class.is_none()) else {
                            if !excluded_patch_models.is_empty() {
                                let mut menu=member_recovery_exhausted_menu(member_recovery_task,0,1);
                                menu.title=vec![format!("No working {member_recovery_task} judge is ready"),"The scan found no eligible judge; saved work is kept.".into()];
                                let mut recovery_help = None;
                                loop {
                                    let theme=setup_theme(guard.capabilities().background);
                                    terminal.draw(|frame| {
                                        menu.render(frame.area(),frame.buffer_mut(),&theme,false);
                                        if let Some(help)=&recovery_help {squad_tui::widgets::help::render_themed(help,frame.area(),frame.buffer_mut(),&theme);}
                                    }).map_err(|_|"Cannot draw judge recovery choices.")?;
                                    let event=next_event(&mut guard,&mut pending).await.map_err(|_|"Cannot read judge recovery choices.")?;
                                    if interrupted(&event) {
                                        if confirm_quit_setup(&mut terminal,&mut guard,&mut pending).await? {return Ok(None);}
                                        continue;
                                    }
                                    if member_recovery_help_event(&mut recovery_help,&event,&menu,&picker) {continue;}
                                    if stopped(&event) {return Ok(None);}
                                    if let Event::Key(event)=event && event.kind!=KeyEventKind::Release
                                        && let squad_tui::widgets::menu::Choice::Selected(action)=menu.key(event) {
                                        match action {
                                            MemberRecoveryExhaustedAction::Return=>{*recovery_exhausted=true;return Ok(None);},
                                            MemberRecoveryExhaustedAction::Rescan=>{force_scan=true;continue 'setup;},
                                        }
                                    }
                                }
                            }
                            picker.message="No working judge answered. Press r to rescan (recommended), q to change your key, or Esc to go back.".into();
                            continue;
                        };
                        if !session_only {
                            save(&path,&key,&picker.candidates,&picker.checked,judge)?;
                        }
                        let selected_names=selected.iter().map(|c|c.nick.to_uppercase()).collect();
                        env.retain(|k,_|!k.starts_with("SQUAD_MODEL_") && k!="SQUAD_JUDGE_FALLBACKS" && member_setting_kept(k,&selected_names));
                        for c in selected {env.insert(format!("SQUAD_MODEL_{}",c.nick.to_uppercase()),c.id.clone());}
                        env.insert("SQUAD_JUDGE_FALLBACKS".into(),fallback_names(&picker.candidates,&picker.checked,judge));
                        env.insert("SQUAD_JUDGE_MODEL".into(),judge.into());
                        remember_selected_roster(&scan, options, &env, &path)?;
                        if !session_only {
                            squad_tui::startup::announce_saved(&path);
                        }
                        squad_tui::startup::handoff(guard, terminal);
                        return Ok(Some(SavedSetup{environment:env,path,resume:scan_session.as_ref().map(|s|s.id.clone()),session_config:None}));
                    }
                    _=>(),
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum JudgeSelection {
    Model(usize),
    Page(usize),
    Rescan,
    Back,
}

fn judge_recovery_menu(
    picker: &Picker,
    current: &SquadConfig,
    choices: &[&PingResult],
    page: usize,
) -> squad_tui::widgets::menu::Menu<JudgeSelection> {
    use squad_tui::widgets::menu::{Menu, OptionRow};
    const PAGE: usize = 8;
    let row = |key, label: String, description: String, action| OptionRow {
        key,
        label,
        compact_label: None,
        description,
        price: None,
        action,
    };
    let mut rows = choices.iter().enumerate().skip(page * PAGE).take(PAGE).enumerate().map(|(offset, (index, result))| {
        let paid_to_free = !judge_is_free(current) && result.free;
        let mut description = if paid_to_free { "PAID → FREE judge replacement. All paid members stay unchanged. Free judges are limited. Review the PRD quote before approval.".to_owned() } else { "Save only this fresh judge; keep all room members and saved PRD trees. Review the PRD quote before provider work.".to_owned() };
        if !picker.proven.contains(&result.model) { description.push_str(" The full model check has not finished. F1 shows this judge’s check results."); }
        row(['a','b','c','d','e','f','g','i'][offset], format!("{} ({})", result.model, if result.free { "FREE $0.00" } else { "PAID" }), description, JudgeSelection::Model(index))
    }).collect::<Vec<_>>();
    if page > 0 {
        rows.push(row(
            'p',
            "Previous judges".into(),
            "Keep the current room unchanged".into(),
            JudgeSelection::Page(page - 1),
        ));
    }
    if (page + 1) * PAGE < choices.len() {
        rows.push(row(
            'n',
            "More judges".into(),
            "See the next fresh ready judges".into(),
            JudgeSelection::Page(page + 1),
        ));
    }
    rows.push(row(
        'r',
        "Rescan judges".into(),
        "Recheck health within the same approved budget".into(),
        JudgeSelection::Rescan,
    ));
    rows.push(row(
        'q',
        "Back to the failed PRD".into(),
        "No judge, member or saved tree changes".into(),
        JudgeSelection::Back,
    ));
    let exit = rows.len() - 1;
    let mut title = vec![
        "Change the judge".into(),
        format!("Current judge: {}", current.judge.model),
        format!(
            "All {} room members and saved PRD trees are kept. Same price class first.",
            current.agents.len()
        ),
    ];
    if choices.is_empty() {
        title.push(
            "No fresh ready judge answered. Back is selected; saved evidence is kept.".into(),
        );
    }
    let mut menu = Menu::new(title, rows, exit);
    menu.selected = exit;
    menu.recommended = Some(exit);
    menu.hint = if choices.is_empty() {
        "Enter/q Back · r Rescan · Esc Back · F1/? help"
    } else {
        "↑/↓ j/k · Enter selected action · Esc/q back · F1/? help"
    }
    .into();
    menu
}

// Explicit null input isolates a room from global configuration. Repairs are
// durable in its nonsecret session-roster; the credential remains in memory.
fn session_only_destination(path: &Path, reuse_session: bool) -> bool {
    reuse_session && (path == Path::new("/dev/null") || path == Path::new("NUL"))
}

fn judge_is_free(config: &SquadConfig) -> bool {
    crate::sessions::saved_resolution(&config.data_dir)
        .ok()
        .flatten()
        .and_then(|snapshot| {
            let model = snapshot.judge.model.as_ref()?;
            (snapshot.judge.configured == config.judge.model || model.id == config.judge.model)
                .then(|| model.is_free())
        })
        .unwrap_or_else(|| config.judge.model.ends_with(":free"))
}

fn judge_recovery_choices<'a>(
    picker: &'a Picker,
    existing: &SquadConfig,
    failed: &[String],
) -> Vec<&'a PingResult> {
    let mut seen = std::collections::BTreeSet::new();
    let mut choices = picker
        .results
        .iter()
        .chain(picker.judge.iter())
        .filter(|result| {
            result.ok
                && result.price_known
                && (result.contest_readiness() == squad_core::ping::readiness::Readiness::Ready
                    || (picker.preferred_judge.as_deref() == Some(result.model.as_str())
                        && result.contest_readiness()
                            != squad_core::ping::readiness::Readiness::NotReady))
                && result.model != existing.judge.model
                && !failed.contains(&result.model)
                && seen.insert(result.model.clone())
        })
        .collect::<Vec<_>>();
    let free = judge_is_free(existing);
    choices.sort_by(|a, b| {
        (a.free != free)
            .cmp(&(b.free != free))
            .then_with(|| {
                let pa = picker
                    .reply_prices
                    .get(&a.nick)
                    .copied()
                    .unwrap_or(f64::MAX);
                let pb = picker
                    .reply_prices
                    .get(&b.nick)
                    .copied()
                    .unwrap_or(f64::MAX);
                pa.total_cmp(&pb)
            })
            .then_with(|| a.model.cmp(&b.model))
    });
    choices
}

fn session_member_candidates(config: &SquadConfig) -> Vec<PickerCandidate> {
    config
        .agents
        .iter()
        .enumerate()
        .map(|(order, agent)| PickerCandidate {
            id: agent.model.clone(),
            nick: agent.nick.to_string(),
            free: agent.model.ends_with(":free"),
            note: Some("Current room member; kept unchanged".into()),
            order: order as u32,
            hidden: false,
        })
        .collect()
}

fn judge_recovery_environment(
    mut env: BTreeMap<String, String>,
    current: &SquadConfig,
    judge: &str,
) -> BTreeMap<String, String> {
    env.retain(|name, _| {
        !name.starts_with("SQUAD_MODEL_")
            && !name.starts_with("SQUAD_PERSONA_")
            && !name.starts_with("SQUAD_REASONING_EFFORT_")
    });
    for agent in &current.agents {
        let nick = agent.nick.to_string().to_uppercase();
        env.insert(format!("SQUAD_MODEL_{nick}"), agent.model.clone());
        env.insert(format!("SQUAD_PERSONA_{nick}"), agent.persona.clone());
        if let Some(effort) = agent.reasoning_effort
            && let Ok(serde_json::Value::String(effort)) = serde_json::to_value(effort)
        {
            env.insert(format!("SQUAD_REASONING_EFFORT_{nick}"), effort);
        }
    }
    env.insert("SQUAD_JUDGE_MODEL".into(), judge.into());
    env.insert(
        "SQUAD_JUDGE_FALLBACKS".into(),
        current
            .judge
            .conflict_fallbacks
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(","),
    );
    if let Ok(serde_json::Value::String(effort)) =
        serde_json::to_value(current.judge.reasoning_effort)
    {
        env.insert("SQUAD_JUDGE_REASONING_EFFORT".into(), effort);
    }
    env
}

fn remember_selected_roster(
    scan: &SquadConfig,
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    path: &Path,
) -> Result<(), String> {
    let mut selected_options = options.clone();
    selected_options.env_file = Some(path.to_path_buf());
    selected_options.data_dir = Some(scan.data_dir.clone());
    let selected = load_scan_config(&selected_options, environment)?;
    crate::sessions::remember_config(&selected).map_err(|error| error.message)
}

fn prepare_scan_session(
    scan: &mut SquadConfig,
    scan_session: &mut Option<crate::sessions::Session>,
    reuse_session: bool,
) -> Result<(), String> {
    if !reuse_session {
        if scan_session.is_none() {
            *scan_session =
                Some(crate::sessions::select(&scan.data_dir, None, true).map_err(|e| e.message)?);
        }
        scan.data_dir = scan_session
            .as_ref()
            .expect("scan session")
            .data_dir
            .clone();
    }
    Ok(())
}

fn accepted_scan_config(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
    existing: Option<&SquadConfig>,
) -> Result<SquadConfig, String> {
    let accepted = load_scan_config(options, env)?;
    let mut scan = if let Some(config) = existing {
        let mut config = config.clone();
        config.openrouter_api_key = accepted.openrouter_api_key;
        config
    } else {
        accepted
    };
    // Setup is a recovery scan, even when the room inherited --no-ping.
    scan.ping.enabled = true;
    Ok(scan)
}

fn session_scan_includes_paid(existing: Option<&SquadConfig>, free_only: bool) -> bool {
    if free_only {
        return false;
    }
    existing.is_some_and(|config| {
        if let Some(paid) = crate::sessions::saved_paid_class(config) {
            return paid;
        }
        crate::sessions::saved_resolution(&config.data_dir)
            .ok()
            .flatten()
            .is_some_and(|snapshot| {
                snapshot
                    .members
                    .iter()
                    .chain(std::iter::once(&snapshot.judge))
                    .any(|seat| {
                        (config
                            .agents
                            .iter()
                            .any(|agent| agent.model == seat.configured)
                            || config.judge.model == seat.configured)
                            && seat.model.as_ref().is_some_and(|model| !model.is_free())
                    })
            })
    })
}

fn recovery_candidates(
    mut candidates: Vec<PickerCandidate>,
    existing: Option<&SquadConfig>,
) -> Vec<PickerCandidate> {
    if let Some(config) = existing {
        let snapshot = crate::sessions::saved_resolution(&config.data_dir)
            .ok()
            .flatten();
        for agent in &config.agents {
            let saved_free = snapshot
                .as_ref()
                .and_then(|snapshot| {
                    snapshot
                        .members
                        .iter()
                        .find(|seat| seat.configured == agent.model)
                })
                .and_then(|seat| seat.model.as_ref())
                .map(|model| model.is_free());
            if let Some(candidate) = candidates
                .iter_mut()
                .find(|candidate| candidate.nick == agent.nick.as_str())
            {
                candidate.free =
                    saved_free.unwrap_or(candidate.id == agent.model && candidate.free);
                candidate.id = agent.model.clone();
                candidate.hidden = false;
            } else {
                candidates.push(PickerCandidate {
                    id: agent.model.clone(),
                    nick: agent.nick.to_string(),
                    free: saved_free.unwrap_or(false),
                    note: Some("Saved room model".into()),
                    order: candidates.len() as u32,
                    hidden: false,
                });
            }
        }
    }
    candidates
}

fn free_context_repair_message(picker: &Picker, minimum: u64) -> String {
    if picker
        .results
        .iter()
        .zip(&picker.checked)
        .any(|(result, checked)| *checked && !result.free)
    {
        "This replaces the free roster with paid models. Enter saves this price change; Esc goes back.".into()
    } else {
        format!(
            "Proven replacements need at least {minimum} context tokens; Enter saves the selected roster."
        )
    }
}

fn apply_context_repair(
    picker: &mut Picker,
    models: &std::collections::BTreeMap<String, squad_agents::resolver::Model>,
    minimum: u64,
    paid: bool,
) {
    for (index, result) in picker.results.iter_mut().enumerate() {
        let fits = models
            .get(&result.model)
            .is_some_and(|model| u64::from(model.context_length) >= minimum);
        if !fits
            || !picker.proven.contains(&result.model)
            || result.contest_readiness() == squad_core::ping::readiness::Readiness::NotReady
        {
            result.ok = false;
            result.detail = format!(
                "No proven context fit: this step needs at least {minimum} tokens. Original material is kept."
            );
            picker.checked[index] = false;
        }
    }
    let same_class = picker
        .results
        .iter()
        .filter(|r| r.ok && r.price_known && r.free != paid)
        .count()
        >= 3;
    picker.checked.fill(false);
    let mut count = 0;
    for (index, result) in picker.results.iter().enumerate() {
        if result.ok
            && result.price_known
            && count < squad_tui::wizard::DEFAULT_ROSTER_SIZE
            && (if same_class {
                result.free != paid
            } else {
                result.free
            })
        {
            picker.checked[index] = true;
            count += 1;
        }
    }
    if let Some(judge) = &mut picker.judge
        && (!models
            .get(&judge.model)
            .is_some_and(|model| u64::from(model.context_length) >= minimum)
            || !picker.proven.contains(&judge.model))
    {
        judge.ok = false;
    }
    if paid && !same_class {
        // The disclosed $0 fallback applies to the whole room, including its judge.
        picker.free_only = true;
        picker.judge = picker
            .results
            .iter()
            .find(|result| {
                result.ok
                    && result.price_known
                    && result.free
                    && picker.proven.contains(&result.model)
                    && result.contest_readiness()
                        != squad_core::ping::readiness::Readiness::NotReady
            })
            .cloned();
    }
    if same_class && paid {
        picker.judge = picker
            .results
            .iter()
            .find(|result| result.ok && result.price_known && !result.free)
            .cloned();
    }
    if count < 3
        && !paid
        && !picker.free_only
        && picker
            .results
            .iter()
            .filter(|r| r.ok && r.price_known && !r.free)
            .count()
            >= 3
    {
        picker.checked.fill(false);
    } else if count < 3 {
        for result in &mut picker.results {
            result.ok = false;
        }
        picker.checked.fill(false);
    }
    picker.low_ready_ack = false;
    picker.selected = picker
        .checked
        .iter()
        .position(|checked| *checked)
        .unwrap_or(0);
    picker.message = if paid && !same_class && count > 0 {
        "Use the proven free roster ($0.00 per model reply), replacing the paid roster. Enter saves this price change; Esc goes back.".into()
    } else {
        format!(
            "Proven replacements need at least {minimum} context tokens; Enter saves the selected roster."
        )
    };
}

fn fresh_patch_selection(picker: &Picker, excluded: &[String]) -> bool {
    let mut any = false;
    for ((candidate, result), checked) in picker
        .candidates
        .iter()
        .zip(&picker.results)
        .zip(&picker.checked)
    {
        if *checked {
            any = true;
            if excluded.contains(&candidate.id) || excluded.contains(&result.model) {
                return false;
            }
        }
    }
    any
}

#[cfg(test)]
fn apply_patch_recovery_selection(picker: &mut Picker, excluded: &[String]) {
    apply_member_recovery_selection(picker, excluded, "Patch");
}
fn eligible_member_recovery_models(picker: &Picker, excluded: &[String]) -> Vec<usize> {
    let mut seen = std::collections::BTreeSet::new();
    picker
        .candidates
        .iter()
        .zip(&picker.results)
        .enumerate()
        .filter_map(|(index, (candidate, result))| {
            let ready = result.contest_readiness() == squad_core::ping::readiness::Readiness::Ready
                || result.free && result.readiness.is_none()
                || picker.proven.contains(&result.model);
            (result.ok
                && result.price_known
                && ready
                && result.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
                && (!picker.free_only || result.free)
                && !excluded.contains(&candidate.id)
                && !excluded.contains(&result.model)
                && seen.insert(result.model.clone()))
            .then_some(index)
        })
        .collect::<Vec<_>>()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemberRecoveryExhaustedAction {
    Return,
    Rescan,
}
fn required_member_recovery_count(task: &str) -> usize {
    if matches!(task, "attack" | "PRD") {
        3
    } else {
        1
    }
}
fn member_recovery_help_event<A: Clone>(
    help: &mut Option<squad_tui::widgets::help::HelpState>,
    event: &Event,
    menu: &squad_tui::widgets::menu::Menu<A>,
    picker: &Picker,
) -> bool {
    if let Event::Paste(text) = event
        && let Some(help) = help
    {
        help.paste(text);
        return true;
    }
    let Event::Key(key) = event else {
        return false;
    };
    if key.kind == KeyEventKind::Release {
        return false;
    }
    if let Some(open) = help {
        if open.key(key) {
            *help = None;
        }
        return true;
    }
    if !matches!(key.code, KeyCode::F(1) | KeyCode::Char('?')) {
        return false;
    }
    let mut open = picker.help();
    let mut explanation = menu.title.join("\n");
    explanation.push_str(&format!(
        "\nEnter chooses {} (preselected).",
        menu.options[menu.selected].label
    ));
    for option in &menu.options {
        explanation.push_str(&format!(
            "\n{}: {}. {}",
            option.key, option.label, option.description
        ));
    }
    explanation.push_str("\nFailed physical bindings remain excluded. No provider work or configuration change starts while reading help. Esc closes help and restores this decision.");
    if let Some(detail) = open.notice.take() {
        explanation.push('\n');
        explanation.push_str(&detail);
    }
    open.notice = Some(explanation);
    *help = Some(open);
    true
}

fn member_recovery_exhausted_menu(
    task: &str,
    available: usize,
    required: usize,
) -> squad_tui::widgets::menu::Menu<MemberRecoveryExhaustedAction> {
    use squad_tui::widgets::menu::{Menu, OptionRow};
    let mut menu=Menu::new(vec![format!("No fresh {task} roster is ready"),format!("{available} untried ready models found; {required} required. Failed bindings stay excluded.")],vec![
        OptionRow {key:'q',label:"Return to saved recovery".into(),compact_label:None,description:"Keep the saved plan and findings. Continue with the next available recovery path.".into(),price:Some("free".into()),action:MemberRecoveryExhaustedAction::Return},
        OptionRow {key:'r',label:"Rescan models".into(),compact_label:None,description:"Recheck availability within scan limits. Paid checks may be billed.".into(),price:None,action:MemberRecoveryExhaustedAction::Rescan},
    ],0);
    menu.selected = 0;
    menu.recommended = Some(0);
    menu
}

fn apply_member_recovery_selection(picker: &mut Picker, excluded: &[String], task: &str) {
    if excluded.is_empty() {
        return;
    }
    let classes = picker
        .candidates
        .iter()
        .zip(&picker.results)
        .filter(|(candidate, result)| {
            excluded.contains(&candidate.id) || excluded.contains(&result.model)
        })
        .map(|(_, result)| result.free)
        .collect::<std::collections::BTreeSet<_>>();
    let preferred = (classes.len() == 1).then(|| *classes.iter().next().expect("one class"));
    let eligible = eligible_member_recovery_models(picker, excluded);
    let same = eligible
        .iter()
        .copied()
        .filter(|index| preferred == Some(picker.results[*index].free))
        .collect::<Vec<_>>();
    let preserve = same.len() >= 3;
    let fresh_free = eligible
        .iter()
        .copied()
        .filter(|index| picker.results[*index].free)
        .collect::<Vec<_>>();
    let selected = if preserve {
        &same
    } else if fresh_free.len() >= 3 {
        &fresh_free
    } else {
        &eligible
    };
    picker.checked.fill(false);
    for index in selected.iter().take(3) {
        picker.checked[*index] = true;
    }
    let count = picker.count();
    if let Some(index) = picker.checked.iter().position(|checked| *checked) {
        picker.selected = index;
    }
    let class = preferred.map(|free| if free { "free" } else { "paid" });
    picker.message = if count == 0 {
        format!(
            "These bindings already failed this {task}. No untried ready model is available. r rescans; Space reviews another selection; Esc returns with the saved plan and findings."
        )
    } else if preserve {
        format!(
            "{count} fresh {} {task} replacements selected; failed bindings are unticked. Enter saves; Space changes a tick; r rescans; Esc returns with saved evidence.",
            class.expect("preserved class")
        )
    } else {
        let reason = class
            .map(|class| format!("Only {} untried {class} models are ready", same.len()))
            .unwrap_or_else(|| {
                "The failed bindings span price classes or are no longer in this scan".into()
            });
        let free = picker
            .results
            .iter()
            .zip(&picker.checked)
            .filter(|(result, checked)| **checked && result.free)
            .count();
        let paid = count - free;
        let previous = class
            .map(|class| format!("{class} roster"))
            .unwrap_or_else(|| "previous roster".into());
        let prices = if paid == 0 {
            format!(
                "{previous} → free roster: {free} fresh free models selected instead ($0.00 replies)"
            )
        } else if free == 0 {
            format!(
                "{previous} → paid roster: {paid} fresh paid models selected instead; paid replies are billed"
            )
        } else {
            format!(
                "{previous} → mixed roster: {free} free + {paid} paid fresh models selected instead; paid replies are billed"
            )
        };
        format!(
            "{reason}. {prices}. Enter saves; Space changes a tick; r rescans; Esc keeps saved evidence."
        )
    };
    picker.no_selection_reason = (count == 0).then(|| picker.message.clone());
}

fn restore_picker_selection(picker: &mut Picker, existing: Option<&SquadConfig>) {
    let Some(config) = existing else {
        return;
    };
    let checked: Vec<_> = picker
        .candidates
        .iter()
        .zip(&picker.results)
        .map(|(candidate, result)| {
            result.ok
                && result.price_known
                && (!picker.free_only || result.free)
                && config.agents.iter().any(|agent| {
                    agent.nick.as_str() == candidate.nick
                        && (agent.model == candidate.id || agent.model == result.model)
                })
        })
        .collect();
    if checked.iter().any(|checked| *checked) {
        picker.checked = checked;
        picker.selected = picker
            .checked
            .iter()
            .position(|checked| *checked)
            .unwrap_or(0);
        picker.message = "Working models from this saved room are selected. Space changes a tick; f selects free models; Enter saves; Esc returns.".into();
    }
}

fn scan_judge_model(
    catalog: &squad_agents::catalog::LoadedCatalog,
    existing: Option<&SquadConfig>,
    include_paid: bool,
) -> Result<String, String> {
    if let Some(config) = existing.filter(|config| include_paid || judge_is_free(config)) {
        return Ok(config.judge.model.clone());
    }
    catalog
        .candidates
        .iter()
        .find(|candidate| {
            !include_paid
                && candidate.free
                && candidate.model_id == squad_protocol::roster::DEFAULT_FREE_JUDGE
                && candidate.recommended_judge
                && candidate.proven.as_ref().is_some_and(|proof| proof.ruling)
        })
        .or_else(|| {
            catalog.candidates.iter().find(|candidate| {
                candidate.recommended_judge
                    && candidate.proven.as_ref().is_some_and(|proof| proof.ruling)
            })
        })
        .or_else(|| catalog.candidates.first())
        .map(|candidate| candidate.model_id.clone())
        .ok_or_else(|| "No free models available; retry catalog update.".into())
}

/// Price only paid picker candidates, retaining useful estimates when another
/// candidate has unsupported fees or an alias whose target is not known yet.
#[cfg(test)]
fn scan_estimate(
    catalog: &squad_agents::resolver::Catalog,
    budget: f64,
) -> Option<(f64, usize, usize)> {
    scan_estimate_for_candidates(catalog, budget, squad_protocol::roster::picker_candidates())
}

#[cfg(test)]
fn scan_estimate_for_candidates(
    catalog: &squad_agents::resolver::Catalog,
    budget: f64,
    candidates: impl IntoIterator<Item = PickerCandidate>,
) -> Option<(f64, usize, usize)> {
    let mut total = 0.0;
    let mut priced = 0;
    let mut unpriced = 0;
    for candidate in candidates.into_iter().filter(|c| !c.free && !c.hidden) {
        let model = catalog.get(candidate.id.trim_start_matches('~'));
        let prices = model.and_then(|m| {
            squad_store::accounting::CatalogPrices::for_model(
                &m.id,
                &m.pricing,
                &m.supported_parameters,
            )
            .ok()
        });
        if let Some(p) = prices {
            total += if candidate.id.starts_with('~') {
                p.cost(32, 16) + p.cost(32, 2048) + p.cost(32, 2048)
            } else {
                p.cost(32, 2048)
            };
            total += 2.0
                * p.cost(
                    u64::from(squad_agents::readiness::INPUT_TOKENS),
                    u64::from(squad_agents::readiness::TOKENS),
                );
            priced += 1;
        } else {
            unpriced += 1;
        }
    }
    (priced > 0).then_some((total.min(budget), priced, unpriced))
}

#[cfg(test)]
async fn paid_scan_estimate(base: &str, key: &str, budget: f64) -> String {
    let catalog = tokio::time::timeout(squad_agents::catalog::FETCH_TIMEOUT, async {
        let client = squad_agents::openrouter::OpenRouterClient::new(base, key).ok()?;
        let value = client.fetch_catalog().await.ok()?;
        squad_agents::resolver::normalize_catalog(value).ok()
    })
    .await
    .ok()
    .flatten();
    match catalog.as_ref().and_then(|c| scan_estimate(c, budget)) {
        Some((estimate, priced, unpriced)) => {
            let missing = if unpriced > 0 {
                format!("; {unpriced} could not be priced")
            } else {
                String::new()
            };
            format!(
                "Paid option only: about {} at most for {priced} models{missing}. Session limit: {}.",
                squad_protocol::human_money::usd(
                    estimate,
                    squad_protocol::human_money::Rounding::Up
                ),
                squad_protocol::human_money::usd(budget, squad_protocol::human_money::Rounding::Up)
            )
        }
        None => {
            format!(
                "Scan price unavailable right now; session limit bounds it to {}.",
                squad_protocol::human_money::usd(budget, squad_protocol::human_money::Rounding::Up)
            )
        }
    }
}

/// Select a scanned judge without adding it to the speaking roster.
pub fn debate_judge(picker: &Picker) -> Option<(&str, Option<String>)> {
    debate_judge_with_existing(picker, false)
}

fn scanned_room_judge_is_usable(picker: &Picker, include_paid: bool) -> bool {
    picker.judge.as_ref().is_some_and(|judge| {
        judge.ok
            && judge.price_known
            && (include_paid || judge.free)
            && judge.contest_readiness() == squad_core::ping::readiness::Readiness::Ready
    })
}

fn debate_judge_with_existing(
    picker: &Picker,
    preserve_judge: bool,
) -> Option<(&str, Option<String>)> {
    let selected: Vec<_> = picker
        .candidates
        .iter()
        .zip(&picker.checked)
        .filter_map(|(c, checked)| checked.then_some(c))
        .collect();
    let matches = |c: &PickerCandidate, id: &str| {
        c.id == id
            || picker
                .results
                .iter()
                .any(|r| r.nick == c.nick && r.model == id)
    };
    let outside = |id: &str| !selected.iter().any(|c| matches(c, id));
    // A live result explicitly assigned the default judge role preserves
    // that recommendation without claiming full catalog proof.
    let role_default = |r: &PingResult| {
        r.model == squad_protocol::roster::DEFAULT_FREE_JUDGE
            && picker.judge.as_ref().is_some_and(|judge| {
                judge.model == r.model
                    && judge.ok
                    && judge.price_known
                    && judge.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
            })
    };
    let eligible = |r: &&PingResult| {
        let preset = picker.free_only || picker.paid_price_class.is_some();
        let retained_ready = preserve_judge
            && picker
                .judge
                .as_ref()
                .is_some_and(|judge| judge.model == r.model)
            && r.contest_readiness() == squad_core::ping::readiness::Readiness::Ready;
        r.ok && r.price_known
            && (!picker.free_only || r.free)
            && (!preset
                || (r.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
                    && (picker.proven.contains(&r.model)
                        || retained_ready
                        || role_default(r)
                        || picker.preferred_judge.as_deref() == Some(r.model.as_str()))))
    };
    let recommended = picker.judge.as_ref().filter(eligible);
    let free_spare = picker
        .results
        .iter()
        .filter(eligible)
        .find(|r| r.free && outside(&r.model));
    let judge_result = recommended
        .filter(|_| preserve_judge)
        .or_else(|| {
            (picker.free_only || picker.paid_price_class.is_some())
                .then(|| {
                    picker
                        .judge
                        .iter()
                        .chain(picker.results.iter())
                        .filter(eligible)
                        .find(|r| {
                            r.model == squad_protocol::roster::DEFAULT_FREE_JUDGE
                                && outside(&r.model)
                                && (role_default(r)
                                    || picker.preferred_judge.as_deref() == Some(r.model.as_str()))
                        })
                })
                .flatten()
        })
        .or(free_spare)
        .or(recommended.filter(|r| r.free))
        .or_else(|| picker.results.iter().filter(eligible).find(|r| r.free))
        // Paid judges require an explicitly ticked paid model.
        .or_else(|| {
            picker
                .results
                .iter()
                .filter(eligible)
                .find(|r| selected.iter().any(|c| matches(c, &r.model)))
        });
    let judge = judge_result.map(|r| r.model.as_str()).or_else(|| {
        (!picker.free_only)
            .then(|| selected.first().map(|c| c.id.as_str()))
            .flatten()
    })?;
    let distinct = picker
        .results
        .iter()
        .filter(eligible)
        .map(|r| &r.model)
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let notice = (selected.len() >= 2 && (outside(judge) || distinct >= 3)).then(|| {
        let nick = picker
            .candidates
            .iter()
            .find(|c| matches(c, judge))
            .map_or("judge", |c| c.nick.as_str());
        let tier = if judge_result.is_some_and(|r| r.free) {
            "FREE"
        } else {
            "PAID"
        };
        if outside(judge) {
            format!("{nick} will judge debates; it is not in the room ({tier})")
        } else {
            format!("Debate judge: {nick} ({tier})")
        }
    });
    let notice = notice.map(|notice| {
        if judge == squad_protocol::roster::DEFAULT_FREE_JUDGE && !picker.proven.contains(judge) {
            format!("{notice}; full catalog proof incomplete (contest-chain evidence only)")
        } else {
            notice
        }
    });
    Some((judge, notice))
}

// Fallbacks must be selected seats: configuration resolves these by nick. Never
// restore paid defaults that the user did not approve/select.
fn fallback_names(candidates: &[PickerCandidate], checked: &[bool], judge: &str) -> String {
    candidates
        .iter()
        .zip(checked)
        .filter(|(c, t)| **t && c.id != judge)
        .map(|(c, _)| c.nick.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

fn member_setting_kept(name: &str, selected: &std::collections::BTreeSet<String>) -> bool {
    name.strip_prefix("SQUAD_PERSONA_")
        .or_else(|| name.strip_prefix("SQUAD_REASONING_EFFORT_"))
        .is_none_or(|nick| selected.contains(nick))
}
fn load_scan_config(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
) -> Result<SquadConfig, String> {
    let mut options = options.clone();
    if let Some(path) = &options.env_file
        && !path.is_absolute()
    {
        options.env_file = Some(options.working_dir.join(path));
    }
    if options.env_file.as_ref().is_some_and(|p| !p.exists()) {
        options.env_file = Some(PathBuf::from(if cfg!(windows) {
            "NUL"
        } else {
            "/dev/null"
        }));
    }
    match SquadConfig::load_with_env(&options, env) {
        Ok(config) => Ok(config),
        Err(squad_protocol::config::ConfigError::EnvironmentFileSyntax { path, .. }) => {
            let old = std::fs::read_to_string(&path)
                .map_err(|_| "Cannot read existing settings; choose a new --env-file for setup.")?;
            let cleaned = old
                .lines()
                .filter(|line| {
                    let name = setting_name(line);
                    name != "OPENROUTER_API_KEY" && !name.starts_with("sk-or-")
                })
                .collect::<Vec<_>>()
                .join("\n");
            struct Scratch(PathBuf);
            impl Drop for Scratch {
                fn drop(&mut self) {
                    let _ = std::fs::remove_file(&self.0);
                }
            }
            let scratch =
                Scratch(path.with_file_name(format!(".squad-settings-{}", uuid::Uuid::new_v4())));
            let mut create = std::fs::OpenOptions::new();
            create.create_new(true).write(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                create.mode(0o600);
            }
            create
                .open(&scratch.0)
                .and_then(|mut f| f.write_all(cleaned.as_bytes()))
                .map_err(|_| "Cannot prepare existing settings privately.")?;
            options.env_file = Some(scratch.0.clone());
            let mut config=SquadConfig::load_with_env(&options,env).map_err(|_|"Existing settings need repair. Run squad setup --env-file with a new writable file path.")?;
            config.env_file = Some(path);
            Ok(config)
        }
        Err(error) => Err(error.to_string()),
    }
}

fn interrupted(event: &Event) -> bool {
    matches!(event,Event::Key(key) if key.kind != KeyEventKind::Release && bindings::matches(key, Action::Quit))
}

fn setting_name(line: &str) -> &str {
    let line = line.trim_start();
    let line = line
        .strip_prefix("export")
        .filter(|s| s.starts_with(char::is_whitespace))
        .map(str::trim_start)
        .unwrap_or(line);
    line.split('=').next().unwrap_or("").trim()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fresh_picker_confirmation_beats_paid_provisional_scan() {
        let root = tempfile::tempdir().unwrap();
        let options = LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        };
        let env = BTreeMap::from([("OPENROUTER_API_KEY".into(), "synthetic".into())]);
        let scan = load_scan_config(&options, &env).unwrap();
        let db = squad_store::open(root.path().join("squad.db")).unwrap();
        db.execute_batch(
            "CREATE TABLE startup_resolution (id INTEGER PRIMARY KEY, snapshot_json TEXT NOT NULL)",
        )
        .unwrap();
        let scanned_seat = serde_json::json!({
            "nick":"paid", "configured":"fixture/paid", "model":null,
            "error":null, "probes":[], "free":false
        });
        let provisional = serde_json::json!({
            "catalog":{"fetched_at":0,"models":{}}, "cached":false,
            "members":[scanned_seat], "judge":scanned_seat, "diagnostics":[]
        });
        db.execute(
            "INSERT INTO startup_resolution VALUES (1, ?1)",
            [provisional.to_string()],
        )
        .unwrap();
        let mut selected_env = env.clone();
        selected_env.insert("SQUAD_MODEL_FREE".into(), "fixture/free".into());
        selected_env.insert("SQUAD_JUDGE_MODEL".into(), "fixture/free".into());
        remember_selected_roster(&scan, &options, &selected_env, Path::new("/dev/null")).unwrap();
        // Main treats the scan's allocated session as a resume. Its restore
        // must use the confirmed ticks rather than all provisional candidates.
        let mut resumed = load_scan_config(&options, &env).unwrap();
        crate::sessions::restore_config(&mut resumed).unwrap();
        assert_eq!(resumed.agents.len(), 1);
        assert_eq!(resumed.agents[0].nick.as_str(), "free");
        assert_eq!(resumed.agents[0].model, "fixture/free");
        assert_eq!(resumed.judge.model, "fixture/free");
        assert!(!session_scan_includes_paid(Some(&resumed), false));
    }

    #[test]
    fn paid_recovery_restores_session_roster_before_scan() {
        let root = tempfile::tempdir().unwrap();
        let options = LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        };
        let env = BTreeMap::from([("OPENROUTER_API_KEY".into(), "synthetic".into())]);
        let mut existing = load_scan_config(&options, &env).unwrap();
        let db = squad_store::open(root.path().join("squad.db")).unwrap();
        db.execute_batch(
            "CREATE TABLE startup_resolution (id INTEGER PRIMARY KEY, snapshot_json TEXT NOT NULL)",
        )
        .unwrap();
        let model = squad_agents::resolver::Model {
            id: "fixture/paid".into(),
            context_length: 32000,
            output_limit: 4000,
            supported_parameters: vec![],
            reasoning_efforts: vec![],
            pricing: serde_json::json!({"prompt":"0.000001", "completion":"0.000002"}),
        };
        let seat = squad_agents::resolver::PinnedModel {
            nick: "paid".into(),
            configured: model.id.clone(),
            model: Some(model),
            error: None,
            probes: vec![],
            free: false,
        };
        let snapshot = squad_agents::resolver::ResolutionSnapshot {
            catalog: squad_agents::resolver::CatalogSnapshot {
                fetched_at: 0,
                models: BTreeMap::new(),
            },
            cached: false,
            members: vec![seat.clone()],
            judge: squad_agents::resolver::PinnedModel {
                nick: "judge".into(),
                ..seat
            },
            diagnostics: vec![],
        };
        db.execute(
            "INSERT INTO startup_resolution VALUES (1, ?1)",
            [serde_json::to_string(&snapshot).unwrap()],
        )
        .unwrap();
        crate::sessions::restore_config(&mut existing).unwrap();
        let scan = accepted_scan_config(&options, &env, Some(&existing)).unwrap();
        assert_eq!(
            scan.agents.len(),
            1,
            "resume must retain the saved roster instead of scanning the current free defaults"
        );
        assert_eq!(scan.agents[0].model, "fixture/paid");
        assert_eq!(scan.judge.model, "fixture/paid");
        assert!(session_scan_includes_paid(Some(&scan), false));
        assert!(
            !session_scan_includes_paid(Some(&scan), true),
            "a key without credits must stay free-only"
        );
        assert!(
            !session_scan_includes_paid(None, false),
            "new setup still defaults to free"
        );
        let candidates = recovery_candidates(Vec::new(), Some(&scan));
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].id, "fixture/paid");
        assert!(!candidates[0].free);
        let mut picker = Picker::new(
            candidates,
            squad_core::ping::PingReport {
                models: vec![PingResult {
                    nick: "paid".into(),
                    model: "fixture/paid".into(),
                    free: false,
                    price_known: true,
                    ok: true,
                    detail: "fixture".into(),
                    response: None,
                    latency_ms: 0,
                    cached_age_seconds: None,
                    readiness: None,
                }],
                notice: None,
            },
            false,
        );
        restore_picker_selection(&mut picker, Some(&scan));
        assert_eq!(
            picker.checked,
            vec![true],
            "working saved paid models remain selected"
        );
        picker.judge = Some(picker.results[0].clone());
        let mut free_spare = picker.results[0].clone();
        free_spare.nick = "free".into();
        free_spare.model = "fixture/free".into();
        free_spare.free = true;
        picker.results.push(free_spare);
        assert_eq!(debate_judge(&picker).unwrap().0, "fixture/free");
        assert_eq!(
            debate_judge_with_existing(&picker, true).unwrap().0,
            "fixture/paid"
        );
        assert_eq!(scan.budget, existing.budget);
        assert_eq!(scan.openrouter_api_key, existing.openrouter_api_key);
        crate::sessions::remember_config(&scan).unwrap();
        // A cancelled free-only scan may replace the provisional resolution,
        // but must never replace the active room or its paid recovery default.
        let mut provisional = snapshot;
        provisional.members[0].nick = "free".into();
        for seat in provisional
            .members
            .iter_mut()
            .chain(std::iter::once(&mut provisional.judge))
        {
            seat.configured = "fixture/free".into();
            seat.free = true;
            let model = seat.model.as_mut().unwrap();
            model.id = "fixture/free".into();
            model.pricing = serde_json::json!({"prompt":"0", "completion":"0"});
        }
        db.execute(
            "UPDATE startup_resolution SET snapshot_json=?1 WHERE id=1",
            [serde_json::to_string(&provisional).unwrap()],
        )
        .unwrap();
        let mut reopened = load_scan_config(&options, &env).unwrap();
        crate::sessions::restore_config(&mut reopened).unwrap();
        assert_eq!(reopened.agents.len(), 1);
        assert_eq!(reopened.agents[0].model, "fixture/paid");
        assert_eq!(reopened.judge.model, "fixture/paid");
        crate::sessions::remember_config(&reopened).unwrap();
        assert!(session_scan_includes_paid(Some(&reopened), false));
        let saved: serde_json::Value = serde_json::from_slice(
            &std::fs::read(root.path().join("session-roster.json")).unwrap(),
        )
        .unwrap();
        assert!(saved.get("openrouter_api_key").is_none());
        assert!(saved["members"][0].get("persona").is_none());
        let area = ratatui::layout::Rect::new(0, 0, 80, 24);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        squad_tui::wizard::render_scan_consent_with_default(
            &setup_theme(None),
            area,
            &mut buffer,
            "Fixture estimate: $0.01",
            true,
        );
        let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("Enter/a"));
        assert!(text.contains("This saved room uses paid models"));
    }

    #[test]
    fn setup_quit_ignores_keyboard_release_events() {
        for (code, modifiers) in [
            (bindings::QUIT_LETTER, KeyModifiers::NONE),
            (bindings::ESCAPE, KeyModifiers::NONE),
            (KeyCode::Char('c'), KeyModifiers::CONTROL),
        ] {
            let mut key = crossterm::event::KeyEvent::new(code, modifiers);
            assert!(setup_quit(&Event::Key(key)));
            key.kind = KeyEventKind::Release;
            assert!(!setup_quit(&Event::Key(key)));
        }
    }

    #[test]
    fn replacement_scan_uses_accepted_credential_and_destination_settings() {
        let root = tempfile::tempdir().unwrap();
        let options = LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        };
        let mut env = BTreeMap::from([("OPENROUTER_API_KEY".into(), "old-synthetic".into())]);
        let mut existing = load_scan_config(&options, &env).unwrap();
        existing.data_dir = root.path().join("destination");
        existing.defaults.rounds = 3;
        existing.budget.daily_max_usd = 0.0;
        env.insert("OPENROUTER_API_KEY".into(), "accepted-synthetic".into());
        let scan = accepted_scan_config(&options, &env, Some(&existing)).unwrap();
        assert!(
            scan.openrouter_api_key.authorization_header().unwrap() == "Bearer accepted-synthetic"
        );
        assert_eq!(scan.data_dir, existing.data_dir);
        assert_eq!(scan.defaults.rounds, 3);
        assert_eq!(scan.budget.daily_max_usd, 0.0);
        assert_eq!(scan.openrouter_base_url, existing.openrouter_base_url);
    }

    #[test]
    fn setup_after_session_migration_scans_in_the_session_it_will_open() {
        let root = tempfile::tempdir().unwrap();
        let legacy = squad_store::Store::open(root.path().join("squad.db")).unwrap();
        drop(legacy);
        let migrated = crate::sessions::select(root.path(), None, true).unwrap();
        assert!(migrated.data_dir.join("squad.db").is_file());
        assert!(!root.path().join("squad.db").exists());
        let options = LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        };
        let env = BTreeMap::from([("OPENROUTER_API_KEY".into(), "synthetic".into())]);
        let mut scan = accepted_scan_config(&options, &env, None).unwrap();
        let mut session = None;
        prepare_scan_session(&mut scan, &mut session, false).unwrap();
        assert_eq!(scan.data_dir, session.as_ref().unwrap().data_dir);
        assert_ne!(scan.data_dir, root.path());
        assert!(!root.path().join("squad.db").exists());
        let first = scan.data_dir.clone();
        prepare_scan_session(&mut scan, &mut session, false).unwrap();
        assert_eq!(scan.data_dir, first);
    }

    #[tokio::test]
    async fn catalog_load_quits_without_waiting_for_network() {
        for code in [bindings::ESCAPE, bindings::QUIT_LETTER, KeyCode::Char('c')] {
            let modifiers = if code == KeyCode::Char('c') {
                KeyModifiers::CONTROL
            } else {
                KeyModifiers::NONE
            };
            let result = tokio::time::timeout(
                Duration::from_millis(200),
                catalog_until_quit(std::future::pending::<()>(), async || {
                    Ok(Event::Key(crossterm::event::KeyEvent::new(code, modifiers)))
                }),
            )
            .await
            .unwrap()
            .unwrap();
            assert!(result.is_none());
        }
        let error = catalog_until_quit(std::future::pending::<()>(), async || {
            Err(io::Error::from(io::ErrorKind::UnexpectedEof))
        })
        .await;
        assert_eq!(error.unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn malformed_key_repair_preserves_budget_and_ping_policy_without_writing_a_key() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings");
        let original = "export\tOPENROUTER_API_KEY=\"unfinished\nSQUAD_DAILY_MAX_USD=0\nSQUAD_PING=off\nOPENROUTER_BASE_URL=http://127.0.0.1:9/api/v1\n";
        std::fs::write(&path, original).unwrap();
        let env = BTreeMap::from([
            ("HOME".into(), root.path().to_string_lossy().into_owned()),
            ("OPENROUTER_API_KEY".into(), "offline-fixture-key".into()),
        ]);
        let mut options = LoadOptions::from_environment(root.path().into(), &env);
        options.env_file = Some("settings".into());
        let config = load_scan_config(&options, &env).unwrap();
        assert_eq!(config.budget.daily_max_usd, 0.0);
        assert!(!config.ping.enabled);
        assert_eq!(config.openrouter_base_url, "http://127.0.0.1:9/api/v1/");
        assert_eq!(std::fs::read_to_string(path).unwrap(), original);
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    }
}

#[cfg(test)]
mod recheck_tests {
    use super::*;
    use squad_core::ping::PingReport;
    #[test]
    fn small_rosters_prefer_a_working_judge_outside_the_room() {
        for count in [1, 2, 3, 12] {
            for recommended in ["ticked", "unticked", "offline"] {
                let candidates = (0..13)
                    .map(|i| PickerCandidate {
                        id: format!("fixture/m{i}"),
                        nick: format!("m{i}"),
                        free: true,
                        note: None,
                        order: i,
                        hidden: false,
                    })
                    .collect::<Vec<_>>();
                let mut results = candidates
                    .iter()
                    .map(|c| PingResult {
                        nick: c.nick.clone(),
                        model: c.id.clone(),
                        free: true,
                        price_known: true,
                        ok: true,
                        detail: "answered".into(),
                        response: None,
                        latency_ms: 0,
                        cached_age_seconds: None,
                        readiness: None,
                    })
                    .collect::<Vec<_>>();
                let mut judge = results[if recommended == "unticked" { 12 } else { 0 }].clone();
                judge.nick = "judge".into();
                judge.ok = recommended != "offline";
                results.push(judge);
                let mut picker = Picker::new(
                    candidates,
                    PingReport {
                        models: results,
                        notice: None,
                    },
                    true,
                );
                picker.checked = (0..13).map(|i| i < count).collect();
                assert!(
                    debate_judge(&picker).is_none(),
                    "unproven seats cannot judge a free default"
                );
                picker.proven = picker.results.iter().map(|r| r.model.clone()).collect();
                let (judge, notice) = debate_judge(&picker).unwrap();
                assert!(
                    !picker
                        .candidates
                        .iter()
                        .zip(&picker.checked)
                        .any(|(c, t)| *t && c.id == judge),
                    "{count} {recommended}: {judge}"
                );
                if count >= 2 {
                    assert!(
                        notice
                            .unwrap()
                            .contains("will judge debates; it is not in the room")
                    );
                } else {
                    assert!(notice.is_none(), "One member cannot debate.");
                }
                for result in &mut picker.results {
                    result.readiness = Some(squad_core::ping::readiness::Check {
                        status: squad_core::ping::readiness::Readiness::NotReady,
                        reason: "fixture failure".into(),
                        catalog_version: "fixture".into(),
                        checked_at: 0,
                    });
                }
                if let Some(judge) = &mut picker.judge {
                    judge.ok = false;
                }
                assert!(
                    debate_judge(&picker).is_none(),
                    "current failure overrides old proof"
                );
            }
        }
    }
}

#[cfg(test)]
mod alias_judge_recheck {
    use super::*;
    use squad_core::ping::PingReport;
    #[test]
    fn judge_selection_compares_resolved_alias_identities() {
        let candidates = (0..3)
            .map(|i| PickerCandidate {
                id: format!("~fixture/m{i}-latest"),
                nick: format!("m{i}"),
                free: true,
                note: None,
                order: i,
                hidden: false,
            })
            .collect::<Vec<_>>();
        let mut results = candidates
            .iter()
            .enumerate()
            .map(|(i, c)| PingResult {
                nick: c.nick.clone(),
                model: format!("fixture/m{i}"),
                free: true,
                price_known: true,
                ok: true,
                detail: "answered".into(),
                response: None,
                latency_ms: 0,
                cached_age_seconds: None,
                readiness: None,
            })
            .collect::<Vec<_>>();
        let mut recommended = results[0].clone();
        recommended.nick = "judge".into();
        results.push(recommended);
        let mut picker = Picker::new(
            candidates,
            PingReport {
                models: results,
                notice: None,
            },
            true,
        );
        picker.checked = vec![true, true, false];
        picker.proven = picker.results.iter().map(|r| r.model.clone()).collect();
        let (judge, notice) = debate_judge(&picker).unwrap();
        assert_eq!(judge, "fixture/m2");
        assert_eq!(
            notice.as_deref(),
            Some("m2 will judge debates; it is not in the room (FREE)")
        );
    }
}

#[cfg(test)]
mod scan_price_tests {
    use super::*;
    #[tokio::test]
    async fn missing_scan_price_preserves_a_one_microdollar_limit() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .respond_with(wiremock::ResponseTemplate::new(503))
            .mount(&server)
            .await;
        let shown =
            paid_scan_estimate(&format!("{}/api/v1/", server.uri()), "synthetic", 0.000001).await;
        assert_eq!(
            shown,
            "Scan price unavailable right now; session limit bounds it to $0.000001."
        );
        assert!(!shown.contains("$0.00."));
    }

    #[tokio::test]
    async fn stalled_price_catalog_can_quit_and_times_out_to_consent_fallback() {
        use tokio::io::AsyncReadExt;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/api/v1/", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                tokio::spawn(async move {
                    let mut bytes = [0; 4096];
                    let _ = stream.read(&mut bytes).await;
                    std::future::pending::<()>().await;
                    drop(stream);
                });
            }
        });
        for code in [bindings::ESCAPE, bindings::QUIT_LETTER] {
            let result = tokio::time::timeout(
                std::time::Duration::from_millis(500),
                catalog_until_quit(paid_scan_estimate(&base, "synthetic", 2.0), async || {
                    tokio::time::sleep(std::time::Duration::from_millis(30)).await;
                    Ok(Event::Key(crossterm::event::KeyEvent::new(
                        code,
                        KeyModifiers::NONE,
                    )))
                }),
            )
            .await
            .unwrap()
            .unwrap();
            assert!(result.is_none());
        }
        let text = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            paid_scan_estimate(&base, "synthetic", 2.0),
        )
        .await
        .unwrap();
        assert_eq!(
            text,
            "Scan price unavailable right now; session limit bounds it to $2.00."
        );
        server.abort();
    }

    #[test]
    fn paid_scan_consent_prices_the_expanded_dispatched_catalog_instead_of_seven_defaults() {
        let proof = (0..6).map(|i| format!("fixture/proven-paid-{i}")).collect();
        let loaded = squad_agents::catalog::LoadedCatalog {
            proven: proof,
            candidates: vec![],
            status: squad_agents::catalog::Status::Disabled { count: 0 },
        };
        let dispatched = crate::catalog::picker_candidates(&loaded);
        assert_eq!(
            dispatched.len(),
            13,
            "the public proof list expands seven defaults"
        );
        let catalog = dispatched
            .iter()
            .map(|candidate| {
                let model = squad_agents::resolver::Model {
                    id: candidate.id.clone(),
                    context_length: 100_000,
                    output_limit: 4096,
                    supported_parameters: vec![],
                    reasoning_efforts: vec![],
                    pricing: serde_json::json!({"prompt":"0", "completion":"0", "request":"0.001"}),
                };
                (model.id.clone(), model)
            })
            .collect();
        let exact = scan_estimate_for_candidates(&catalog, 5.0, dispatched.clone()).unwrap();
        let plan = scan_plan::ScanPlan::build(
            squad_agents::resolver::CatalogSnapshot {
                fetched_at: 1,
                models: catalog,
            },
            &dispatched,
            "fixture/unlisted-judge",
            true,
        );
        let consent = (plan.bound_usd, plan.paid_models.len());
        assert_eq!(
            consent.1, exact.1,
            "paid consent and generation dispatch must share one expanded resolved model list"
        );
        assert!(
            (consent.0 - exact.0).abs() < 1e-12,
            "the same list must include each role's ping, ballot repair and fixed fees"
        );
    }

    #[test]
    fn paid_scan_quote_uses_actual_catalog_prices_even_with_a_stale_free_hint() {
        let model = squad_agents::resolver::Model {
            id: "fixture/changed-to-paid".into(),
            context_length: 100_000,
            output_limit: 4096,
            supported_parameters: vec![],
            reasoning_efforts: vec![],
            pricing: serde_json::json!({"prompt":"0.000001", "completion":"0.000002"}),
        };
        let catalog = BTreeMap::from([(model.id.clone(), model)]);
        let candidate = PickerCandidate {
            id: "fixture/changed-to-paid".into(),
            nick: "changed".into(),
            free: true,
            note: None,
            order: 0,
            hidden: false,
        };
        let plan = scan_plan::ScanPlan::build(
            squad_agents::resolver::CatalogSnapshot {
                fetched_at: 1,
                models: catalog,
            },
            &[candidate],
            "fixture/changed-to-paid",
            true,
        );
        assert!(
            plan.bound_usd > 0.0 && plan.paid_models.len() == 1 && plan.paid_roles == 2,
            "stale free hints must never omit a currently paid generation from consent"
        );
    }

    #[test]
    fn unsupported_candidate_and_unrelated_expensive_model_do_not_erase_estimate() {
        let catalog = squad_agents::resolver::normalize_catalog(serde_json::json!({"data": [
            {"id":"google/gemini-4-neon", "context_length":4096, "pricing":{"prompt":"0", "completion":"0", "request":"0.01"}},
            {"id":"perplexity/sonar-pro-search", "context_length":4096, "pricing":{"prompt":"-1", "completion":"0"}},
            {"id":"meta/muse-wonder", "context_length":4096, "pricing":{"prompt":"0", "completion":"0", "web_search":"0.5"}},
            {"id":"unrelated/expensive", "context_length":4096, "pricing":{"prompt":"100", "completion":"100"}}
        ]})).unwrap();
        // Optional web-search prices do not make a text-only candidate unpriceable.
        assert_eq!(scan_estimate(&catalog, 2.0), Some((0.03, 2, 5)));
    }

    #[test]
    fn concrete_default_scan_prices_one_ping_and_ballot_repair_without_alias_requests() {
        let id = squad_protocol::config::DEFAULT_MODELS[0].1;
        assert!(!id.starts_with('~'));
        let model = squad_agents::resolver::Model {
            id: id.into(),
            context_length: 10000,
            output_limit: 4096,
            supported_parameters: vec![],
            reasoning_efforts: vec![],
            pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002","request":"0.001"}),
        };
        let catalog = BTreeMap::from([(model.id.clone(), model)]);
        let expected = (32.0 + 2.0 * 1024.0) * 0.000001 + (2048.0 + 2.0 * 512.0) * 0.000002 + 0.003;
        let (actual, priced, unpriced) = scan_estimate(&catalog, 150.0).unwrap();
        assert!((actual - expected).abs() < 1e-9);
        assert_eq!((priced, unpriced), (1, 6));
    }

    #[test]
    fn estimate_covers_identity_retry_ping_ballot_repair_and_fixed_fees() {
        let model = squad_agents::resolver::Model {
            id: "anthropic/claude-opus-latest".into(),
            context_length: 10000,
            output_limit: 4096,
            supported_parameters: vec![],
            reasoning_efforts: vec![],
            pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002","request":"0.001"}),
        };
        let catalog = BTreeMap::from([(model.id.clone(), model)]);
        // Alias recovery remains supported for saved rooms, even though new
        // rooms now use concrete default model IDs.
        let mut candidates = squad_protocol::roster::picker_candidates();
        candidates
            .iter_mut()
            .find(|candidate| candidate.nick == "claude")
            .unwrap()
            .id = "~anthropic/claude-opus-latest".into();
        // Existing alias retry + ping, plus a 1024-input/512-output ballot and repair.
        // Every one of the five requests also incurs its fixed fee.
        let expected = (96.0 + 2.0 * 1024.0) * 0.000001 + (4112.0 + 2.0 * 512.0) * 0.000002 + 0.005;
        assert!(
            (scan_estimate_for_candidates(&catalog, 150.0, candidates.clone())
                .unwrap()
                .0
                - expected)
                .abs()
                < 1e-9
        );
        assert_eq!(
            scan_estimate_for_candidates(&catalog, 0.01, candidates),
            Some((0.01, 1, 6))
        );
        assert_eq!(scan_estimate(&BTreeMap::new(), 150.0), None);
    }
}

#[cfg(test)]
mod stale_scan_tests {
    use super::*;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };
    #[tokio::test]
    async fn room_recovery_scan_drops_unknown_seat_and_keeps_healthy_seat_with_catalog_on_or_off() {
        for catalog_enabled in ["on", "off"] {
            let root = tempfile::tempdir().unwrap();
            let server = MockServer::start().await;
            Mock::given(method("GET")).and(path("/api/v1/models")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{"id":"fixture/healthy","context_length":100000,"top_provider":{"max_completion_tokens":8192},"supported_parameters":[],"pricing":{"prompt":"0","completion":"0"}}]}))).mount(&server).await;
            Mock::given(method("POST")).and(path("/api/v1/chat/completions")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":"fixture","choices":[{"message":{"content":"Ping!"}}],"usage":{"prompt_tokens":1,"completion_tokens":1,"cost":0}}))).mount(&server).await;
            let options = LoadOptions {
                env_file: Some("/dev/null".into()),
                data_dir: Some(root.path().into()),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().into(),
            };
            let env = BTreeMap::from([
                ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
                (
                    "OPENROUTER_BASE_URL".into(),
                    format!("{}/api/v1/", server.uri()),
                ),
                ("SQUAD_PING".into(), "off".into()),
                ("SQUAD_CATALOG".into(), catalog_enabled.into()),
                (
                    "SQUAD_MODEL_STALE".into(),
                    "particle-ai/particle-1:free".into(),
                ),
                ("SQUAD_MODEL_HEALTHY".into(), "fixture/healthy".into()),
                ("SQUAD_JUDGE_MODEL".into(), "fixture/healthy".into()),
            ]);
            let existing = load_scan_config(&options, &env).unwrap();
            assert!(!existing.ping.enabled);
            let scan = accepted_scan_config(&options, &env, Some(&existing)).unwrap();
            assert!(scan.ping.enabled);
            let report = squad_core::ping::diagnose(&scan)
                .await
                .expect("recovery returns a picker report instead of a fatal unknown-model error");
            assert!(report.models.iter().any(|m| m.nick == "stale" && !m.ok));
            assert!(report.models.iter().any(|m| m.nick == "healthy" && m.ok));
        }
    }
}

#[cfg(test)]
mod printable_key_tests {
    use super::*;
    #[test]
    fn every_printable_ascii_character_is_key_text() {
        for byte in b' '..=b'~' {
            let key =
                crossterm::event::KeyEvent::new(KeyCode::Char(byte as char), KeyModifiers::NONE);
            let mut text = String::new();
            assert!(!stopped(&Event::Key(key)));
            assert!(append_key_text(&mut text, &key));
            assert_eq!(text, (byte as char).to_string());
        }
    }
}

#[cfg(test)]
mod context_repair_tests {
    use super::*;
    fn context_repair_picker(
        paid_available: bool,
    ) -> (Picker, BTreeMap<String, squad_agents::resolver::Model>) {
        let mut models = BTreeMap::new();
        let mut candidates = Vec::new();
        let mut results = Vec::new();
        for (prefix, free, context) in [
            ("small", false, 8192),
            ("paid", false, if paid_available { 1_000_000 } else { 8192 }),
            ("free", true, 1_000_000),
        ] {
            for index in 0..3 {
                let nick = format!("{prefix}{index}");
                let id = format!("fixture/{nick}");
                models.insert(id.clone(), squad_agents::resolver::Model {
                    id: id.clone(), context_length: context, output_limit: 65536,
                    supported_parameters: vec![], reasoning_efforts: vec![],
                    pricing: serde_json::json!({"prompt":if free {"0"} else {"0.000001"},"completion":if free {"0"} else {"0.000002"}}),
                });
                candidates.push(PickerCandidate {
                    id: id.clone(),
                    nick: nick.clone(),
                    free,
                    note: None,
                    order: candidates.len() as u32,
                    hidden: false,
                });
                results.push(PingResult {
                    nick,
                    model: id,
                    free,
                    price_known: true,
                    ok: true,
                    detail: "ready".into(),
                    response: None,
                    latency_ms: 0,
                    cached_age_seconds: None,
                    readiness: None,
                });
            }
        }
        let proven = models.keys().cloned().collect();
        let mut picker = Picker::new(
            candidates,
            squad_core::ping::PingReport {
                models: results,
                notice: None,
            },
            false,
        );
        picker.apply_proven(proven);
        (picker, models)
    }

    #[test]
    fn paid_scan_in_free_room_requires_a_separate_disclosed_roster_choice() {
        let (mut picker, models) = context_repair_picker(true);
        apply_context_repair(&mut picker, &models, 200_000, false);
        assert_eq!(picker.count(), 3);
        assert!(
            picker
                .results
                .iter()
                .zip(&picker.checked)
                .all(|(result, checked)| !checked || result.free)
        );
        assert!(!free_context_repair_message(&picker, 200_000).contains("paid"));
        for (result, checked) in picker.results.iter().zip(&mut picker.checked) {
            *checked = result.nick.starts_with("paid");
        }
        assert!(
            free_context_repair_message(&picker, 200_000)
                .contains("replaces the free roster with paid models")
        );
    }

    #[test]
    fn small_paid_roster_prefers_larger_proven_paid_then_disclosed_free_then_back() {
        for paid_available in [true, false] {
            let (mut picker, models) = context_repair_picker(paid_available);
            apply_context_repair(&mut picker, &models, 200_000, true);
            assert!(picker.valid());
            let selected: Vec<_> = picker
                .results
                .iter()
                .zip(&picker.checked)
                .filter_map(|(r, checked)| checked.then_some(r))
                .collect();
            assert_eq!(selected.len(), 3);
            assert!(selected.iter().all(|r| r.free != paid_available && models[&r.model].context_length >= 200_000));
            if paid_available {
                assert!(picker.judge.as_ref().is_some_and(
                    |judge| !judge.free && models[&judge.model].context_length >= 200_000
                ));
            }
            if !paid_available {
                assert!(picker.message.contains("$0") && picker.message.contains("paid roster"));
            }
            apply_context_repair(&mut picker, &models, 2_000_000, true);
            assert!(picker.nothing_works());
            assert_eq!(picker.count(), 0);
        }
    }
    #[test]
    fn free_context_repair_replaces_a_fitting_paid_judge() {
        let mut models = BTreeMap::new();
        let mut results = Vec::new();
        let mut candidates = Vec::new();
        for index in 0..3 {
            let id = format!("fixture/free{index}");
            models.insert(
                id.clone(),
                squad_agents::resolver::Model {
                    id: id.clone(),
                    context_length: 1_000_000,
                    output_limit: 65536,
                    supported_parameters: vec![],
                    reasoning_efforts: vec![],
                    pricing: serde_json::json!({"prompt":"0","completion":"0"}),
                },
            );
            candidates.push(PickerCandidate {
                id: id.clone(),
                nick: format!("free{index}"),
                free: true,
                note: None,
                order: index,
                hidden: false,
            });
            results.push(PingResult {
                nick: format!("free{index}"),
                model: id,
                free: true,
                price_known: true,
                ok: true,
                detail: "ready".into(),
                response: None,
                latency_ms: 0,
                cached_age_seconds: None,
                readiness: None,
            });
        }
        let mut paid = results[0].clone();
        paid.model = "fixture/paid-judge".into();
        paid.nick = "paid-judge".into();
        paid.free = false;
        let mut model = models[&results[0].model].clone();
        model.id = paid.model.clone();
        model.pricing = serde_json::json!({"prompt":"0.000001","completion":"0.000002"});
        models.insert(paid.model.clone(), model);
        candidates.push(PickerCandidate {
            id: paid.model.clone(),
            nick: paid.nick.clone(),
            free: false,
            note: None,
            order: 3,
            hidden: false,
        });
        results.push(paid.clone());
        let mut picker = Picker::new(
            candidates,
            squad_core::ping::PingReport {
                models: results,
                notice: None,
            },
            false,
        );
        picker.apply_proven(models.keys().cloned().collect());
        picker.judge = Some(paid);
        apply_context_repair(&mut picker, &models, 200_000, true);
        let (judge, _) =
            debate_judge_with_existing(&picker, true).expect("free fallback has a judge");
        assert!(
            models[judge].is_free(),
            "advertised free roster retained {judge}"
        );
        assert!(picker.free_only);
        assert!(picker.valid());
    }
}

#[cfg(test)]
mod ernie_default_tests {
    use super::*;
    use squad_core::ping::PingReport;

    #[test]
    fn ernie_default_is_independent_of_full_proof_and_keeps_selected_fallbacks() {
        for unavailable in [false, true] {
            let ids = [
                ("super", "nvidia/nemotron-3.5-super-vl:free"),
                ("ultra", "nvidia/nemotron-3-ultra-550b-a55b:free"),
                ("nano", "nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free"),
                ("ernie", "baidu/ernie-5.5-flash-preview:free"),
            ];
            let candidates = ids
                .iter()
                .enumerate()
                .map(|(order, (nick, id))| PickerCandidate {
                    id: (*id).into(),
                    nick: (*nick).into(),
                    free: true,
                    note: None,
                    order: order as u32,
                    hidden: false,
                })
                .collect();
            let mut results: Vec<_> = ids
                .iter()
                .map(|(nick, id)| PingResult {
                    nick: (*nick).into(),
                    model: (*id).into(),
                    free: true,
                    price_known: true,
                    ok: *nick != "ernie" || !unavailable,
                    detail: "fixture".into(),
                    response: None,
                    latency_ms: 0,
                    cached_age_seconds: None,
                    readiness: None,
                })
                .collect();
            let mut judge = results[3].clone();
            judge.nick = "judge".into();
            results.push(judge);
            let mut picker = Picker::new(
                candidates,
                PingReport {
                    models: results,
                    notice: None,
                },
                true,
            );
            picker.proven = ids[..3].iter().map(|(_, id)| (*id).into()).collect();
            picker.checked = vec![true, true, true, false];
            let (judge, notice) = debate_judge(&picker).unwrap();
            assert!(!picker.proven.contains(ids[3].1));
            if unavailable {
                assert_eq!(
                    judge, ids[0].1,
                    "an unavailable judge must retain the existing entrant fallback"
                );
            } else {
                assert_eq!(judge, ids[3].1);
                assert_eq!(
                    fallback_names(&picker.candidates, &picker.checked, judge),
                    "super,ultra,nano"
                );
                assert!(notice.unwrap().contains("full catalog proof incomplete"));
            }
        }
    }
}
#[cfg(test)]
mod patch_recovery_tests {
    #[test]
    fn exhausted_member_and_judge_decisions_open_and_close_real_help_before_returning() {
        for judge_missing in [false, true] {
            let picker = picker(0, 0);
            let mut menu = member_recovery_exhausted_menu("attack", 0, 3);
            if judge_missing {
                menu.title = vec![
                    "No working attack judge is ready".into(),
                    "The scan found no eligible judge; saved work is kept.".into(),
                ];
            }
            for code in [KeyCode::F(1), KeyCode::Char('?')] {
                let mut help = None;
                let key =
                    |code| Event::Key(crossterm::event::KeyEvent::new(code, KeyModifiers::NONE));
                assert!(member_recovery_help_event(
                    &mut help,
                    &key(code),
                    &menu,
                    &picker
                ));
                let opened = help.as_ref().unwrap();
                assert_eq!(
                    opened.opened_from(),
                    squad_tui::help::HelpContext::ModelPicker
                );
                let notice = opened.notice.as_deref().unwrap();
                assert!(notice.contains(&menu.title[0]));
                assert!(notice.contains("Enter chooses Return to saved recovery (preselected)"));
                assert!(notice.contains("Paid checks may be billed"));
                assert!(notice.contains("Failed physical bindings remain excluded"));
                assert_eq!(menu.selected, 0);
                assert!(member_recovery_help_event(
                    &mut help,
                    &key(KeyCode::Esc),
                    &menu,
                    &picker
                ));
                assert!(help.is_none());
                assert!(!member_recovery_help_event(
                    &mut help,
                    &key(KeyCode::Enter),
                    &menu,
                    &picker
                ));
                assert_eq!(
                    menu.key(crossterm::event::KeyEvent::new(
                        KeyCode::Enter,
                        KeyModifiers::NONE
                    )),
                    squad_tui::widgets::menu::Choice::Selected(
                        MemberRecoveryExhaustedAction::Return
                    )
                );
            }
        }
    }
    #[test]
    fn saved_free_judge_alias_retains_its_actual_resolved_price_class() {
        let root = tempfile::tempdir().unwrap();
        let options = LoadOptions {
            env_file: None,
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: Some(root.path().join("empty-config")),
            default_data_dir: root.path().into(),
        };
        let mut config = SquadConfig::load_with_env(
            &options,
            &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fixture-key".into())]),
        )
        .unwrap();
        config.data_dir = root.path().into();
        config.judge.model = "~saved-free-judge".into();
        let mut snapshot = squad_agents::resolver::ResolutionSnapshot {
            catalog: squad_agents::resolver::CatalogSnapshot {
                fetched_at: 0,
                models: Default::default(),
            },
            cached: true,
            members: vec![],
            diagnostics: vec![],
            judge: squad_agents::resolver::PinnedModel {
                nick: "judge".into(),
                configured: "~saved-free-judge".into(),
                model: Some(squad_agents::resolver::Model {
                    id: "fixture/concrete-judge".into(),
                    context_length: 100000,
                    output_limit: 4096,
                    supported_parameters: vec![],
                    reasoning_efforts: vec![],
                    pricing: serde_json::json!({"prompt":"0","completion":"0"}),
                }),
                error: None,
                probes: vec![],
                free: false,
            },
        };
        let db = rusqlite::Connection::open(root.path().join("squad.db")).unwrap();
        db.execute(
            "CREATE TABLE startup_resolution(id INTEGER PRIMARY KEY,snapshot_json TEXT NOT NULL)",
            [],
        )
        .unwrap();
        let save = |snapshot: &squad_agents::resolver::ResolutionSnapshot| {
            db.execute(
                "INSERT OR REPLACE INTO startup_resolution VALUES(1,?)",
                [serde_json::to_string(snapshot).unwrap()],
            )
            .unwrap();
        };
        save(&snapshot);
        assert!(
            judge_is_free(&config),
            "a matching saved requested alias must retain its canonical model's published zero prices"
        );
        config.judge.model = "fixture/concrete-judge".into();
        assert!(
            judge_is_free(&config),
            "the canonical requested identity remains valid too"
        );
        config.judge.model = "~unrelated-judge".into();
        assert!(
            !judge_is_free(&config),
            "unrelated aliases cannot inherit another seat's price class"
        );
        config.judge.model = "~saved-free-judge".into();
        snapshot.judge.free = true;
        snapshot.judge.model.as_mut().unwrap().pricing =
            serde_json::json!({"prompt":"0.000001","completion":"0.000002"});
        save(&snapshot);
        assert!(
            !judge_is_free(&config),
            "actual published paid prices override a stale free hint"
        );
        snapshot.judge.model.as_mut().unwrap().pricing = serde_json::json!({});
        save(&snapshot);
        assert!(
            !judge_is_free(&config),
            "missing prices do not establish a free class"
        );
    }

    #[test]
    fn free_room_recovery_keeps_a_live_ready_judge_without_fabricating_catalog_proof() {
        let mut picker = picker(0, 3);
        picker.free_only = true;
        apply_member_recovery_selection(&mut picker, &excluded(), "attack");
        let mut judge = picker
            .results
            .iter()
            .find(|result| result.free)
            .unwrap()
            .clone();
        judge.model = "fixture/kept-room-judge".into();
        judge.nick = "judge".into();
        picker.judge = Some(judge);
        picker.preferred_judge = None;
        picker.proven.clear();
        assert!(scanned_room_judge_is_usable(&picker, false));
        assert_eq!(
            debate_judge_with_existing(&picker, true).unwrap().0,
            "fixture/kept-room-judge"
        );
        assert!(
            picker.proven.is_empty(),
            "live role readiness is not full catalog proof"
        );
        picker
            .judge
            .as_mut()
            .unwrap()
            .readiness
            .as_mut()
            .unwrap()
            .status = squad_core::ping::readiness::Readiness::NotReady;
        assert!(!scanned_room_judge_is_usable(&picker, false));
        assert!(
            debate_judge_with_existing(&picker, true).is_none(),
            "a failed live role check cannot be preferred"
        );
    }

    #[test]
    fn attack_recovery_with_fewer_than_three_ready_bindings_defaults_to_return() {
        use squad_tui::widgets::menu::Choice;
        for count in 0..3 {
            let mut picker = picker(count, 0);
            apply_member_recovery_selection(&mut picker, &excluded(), "attack");
            let available = eligible_member_recovery_models(&picker, &excluded()).len();
            assert_eq!(available, count);
            assert!(available < required_member_recovery_count("attack"));
            let mut menu = member_recovery_exhausted_menu("attack", available, 3);
            assert_eq!(
                menu.options[menu.selected].action,
                MemberRecoveryExhaustedAction::Return
            );
            assert!(matches!(
                menu.key(crossterm::event::KeyEvent::new(
                    crossterm::event::KeyCode::Enter,
                    crossterm::event::KeyModifiers::NONE
                )),
                Choice::Selected(MemberRecoveryExhaustedAction::Return)
            ));
            assert!(menu.title.iter().any(|line| line.contains("attack")));
            assert!(
                picker.results.iter().all(|result| result.ok
                    && result.contest_readiness() == squad_core::ping::readiness::Readiness::Ready),
                "do not fabricate failed readiness to create exhaustion"
            );
        }
        assert_eq!(
            required_member_recovery_count("Patch"),
            1,
            "single-author Patch keeps its existing contract"
        );
    }

    use super::*;
    fn picker(paid_fresh: usize, free_fresh: usize) -> Picker {
        let rows = [("failed0".to_owned(), false), ("failed1".to_owned(), false)]
            .into_iter()
            .chain((0..paid_fresh).map(|n| (format!("paid{n}"), false)))
            .chain((0..free_fresh).map(|n| (format!("free{n}"), true)))
            .collect::<Vec<_>>();
        let candidates = rows
            .iter()
            .enumerate()
            .map(|(n, (nick, free))| PickerCandidate {
                id: format!("fixture/{nick}"),
                nick: nick.clone(),
                free: *free,
                note: None,
                order: n as u32,
                hidden: false,
            })
            .collect();
        let report = squad_core::ping::PingReport {
            models: rows
                .into_iter()
                .map(|(nick, free)| PingResult {
                    model: format!("fixture/{nick}"),
                    nick,
                    free,
                    price_known: true,
                    ok: true,
                    detail: "Healthy fixture".into(),
                    response: None,
                    latency_ms: 0,
                    cached_age_seconds: None,
                    readiness: Some(squad_core::ping::readiness::Check {
                        status: squad_core::ping::readiness::Readiness::Ready,
                        reason: "Fixture contracts passed".into(),
                        catalog_version: "fixture".into(),
                        checked_at: 0,
                    }),
                })
                .collect(),
            notice: None,
        };
        let mut picker = Picker::new(candidates, report, false);
        // Reproduce the old healthy saved paid defaults before repair filtering.
        picker.checked = picker
            .results
            .iter()
            .map(|r| r.model.starts_with("fixture/failed"))
            .collect();
        picker
    }
    fn excluded() -> Vec<String> {
        vec!["fixture/failed0".into(), "fixture/failed1".into()]
    }
    #[test]
    fn patch_recovery_keeps_three_fresh_ready_models_in_the_original_price_class() {
        let mut picker = picker(3, 3);
        apply_patch_recovery_selection(&mut picker, &excluded());
        let selected = picker
            .results
            .iter()
            .zip(&picker.checked)
            .filter(|(_, checked)| **checked)
            .map(|(result, _)| result)
            .collect::<Vec<_>>();
        assert_eq!(selected.len(), 3);
        assert!(
            selected
                .iter()
                .all(|result| !result.free && result.model.starts_with("fixture/paid"))
        );
        assert!(fresh_patch_selection(&picker, &excluded()));
        assert!(picker.message.contains("paid") && picker.message.contains("failed"));
    }
    #[test]
    fn patch_recovery_discloses_class_fallback_and_selects_three_fresh_ready_models() {
        let mut picker = picker(1, 3);
        apply_patch_recovery_selection(&mut picker, &excluded());
        let selected = picker
            .results
            .iter()
            .zip(&picker.checked)
            .filter(|(_, checked)| **checked)
            .map(|(result, _)| result)
            .collect::<Vec<_>>();
        assert_eq!(selected.len(), 3);
        assert!(
            selected
                .iter()
                .all(|result| result.free && result.model.starts_with("fixture/free"))
        );
        assert!(
            picker.message.contains("Only 1")
                && picker.message.contains("paid roster → free roster")
                && picker.message.contains("$0.00 replies")
        );
    }
    #[test]
    fn patch_recovery_discloses_exact_mix_when_three_fresh_free_models_are_unavailable() {
        let mut picker = picker(2, 1);
        apply_patch_recovery_selection(&mut picker, &excluded());
        let selected = picker
            .results
            .iter()
            .zip(&picker.checked)
            .filter(|(_, checked)| **checked)
            .map(|(result, _)| result)
            .collect::<Vec<_>>();
        assert_eq!(selected.len(), 3);
        assert_eq!(selected.iter().filter(|result| result.free).count(), 1);
        assert_eq!(selected.iter().filter(|result| !result.free).count(), 2);
        assert!(
            picker.message.contains("paid roster → mixed roster")
                && picker.message.contains("1 free + 2 paid")
                && picker.message.contains("paid replies are billed")
        );
    }
    #[test]
    fn patch_recovery_filters_requested_and_resolved_failed_binding_ids() {
        let mut picker = picker(3, 0);
        for (candidate, result) in picker.candidates.iter_mut().zip(&mut picker.results) {
            if result.model == "fixture/failed0" {
                candidate.id = "alias/old_author".into();
            }
            if result.model == "fixture/failed1" {
                result.model = "fixture/new_resolution".into();
            }
        }
        apply_patch_recovery_selection(&mut picker, &excluded());
        assert!(
            picker
                .candidates
                .iter()
                .zip(&picker.results)
                .zip(&picker.checked)
                .all(|((candidate, result), checked)| !(*checked
                    && (excluded().contains(&candidate.id) || excluded().contains(&result.model))))
        );
        assert_eq!(picker.count(), 3);
        picker.checked = picker
            .candidates
            .iter()
            .zip(&picker.results)
            .map(|(candidate, result)| {
                excluded().contains(&candidate.id) || excluded().contains(&result.model)
            })
            .collect();
        assert!(
            !fresh_patch_selection(&picker, &excluded()),
            "manual rechecking cannot save the identical exhausted bindings"
        );
        let fresh = picker
            .results
            .iter()
            .position(|result| result.model == "fixture/paid0")
            .unwrap();
        picker.checked[fresh] = true;
        assert!(
            !fresh_patch_selection(&picker, &excluded()),
            "mixing a fresh model with failed bindings must not resave the unchanged exhausted room"
        );
    }
    #[test]
    fn patch_recovery_does_not_change_normal_picker_defaults_and_does_not_recycle_when_empty() {
        let mut picker = picker(0, 0);
        let normal = picker.checked.clone();
        let message = picker.message.clone();
        apply_patch_recovery_selection(&mut picker, &[]);
        assert_eq!(picker.checked, normal);
        assert_eq!(picker.message, message);
        apply_patch_recovery_selection(&mut picker, &excluded());
        assert_eq!(picker.count(), 0);
        assert!(!picker.valid() && !fresh_patch_selection(&picker, &excluded()));
        assert!(picker.message.contains("r rescans") && picker.message.contains("Esc"));
        let reason = picker.message.clone();
        assert!(!picker.valid());
        assert_eq!(
            picker.message, reason,
            "pressing Enter again must retain the available recovery paths"
        );
    }
}

#[cfg(test)]
mod session_c_judge_tests {
    fn judge_recovery_vocabulary(size: (u16, u16)) {
        let root = tempfile::tempdir().unwrap();
        let options = LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: Some(root.path().join("config")),
            default_data_dir: root.path().into(),
        };
        let env = BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
            ("SQUAD_MODEL_FREE".into(), "fixture/current:free".into()),
            ("SQUAD_JUDGE_MODEL".into(), "fixture/current:free".into()),
        ]);
        let config = load_scan_config(&options, &env).unwrap();
        let mut result = ready("fresh", "fixture/fresh-judge:free", true);
        result.readiness.as_mut().unwrap().reason = "Strict ballot JSON and labels passed".into();
        let mut picker = Picker::new(
            vec![PickerCandidate {
                id: result.model.clone(),
                nick: result.nick.clone(),
                free: true,
                note: None,
                order: 0,
                hidden: false,
            }],
            squad_core::ping::PingReport {
                models: vec![result],
                notice: None,
            },
            true,
        );
        for proven in [false, true] {
            if proven {
                picker.proven.insert(picker.results[0].model.clone());
            }
            let choices = vec![&picker.results[0]];
            let mut menu = judge_recovery_menu(&picker, &config, &choices, 0);
            let description = &menu.options[0].description;
            assert_eq!(
                description.contains("full model check has not finished"),
                !proven,
                "{description}"
            );
            assert!(
                !description.contains("catalog proof") && !description.contains("role/readiness"),
                "{description}"
            );
            assert_eq!(menu.recommended, Some(menu.selected));
            assert!(matches!(
                menu.options[menu.selected].action,
                JudgeSelection::Back
            ));
            assert!(menu.hint.contains("Enter selected action"), "{}", menu.hint);
            let theme = squad_tui::theme::Theme::new(squad_tui::fx::ColorTier::NoColor);
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
            terminal
                .draw(|f| menu.render(f.area(), f.buffer_mut(), &theme, false))
                .unwrap();
            let screen: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(
                !screen.contains("catalog proof") && !screen.contains("role/readiness"),
                "{screen}"
            );
            assert!(
                screen.contains("recommended") && screen.contains("Back to the failed PRD"),
                "{screen}"
            );
            let key = |code| Event::Key(crossterm::event::KeyEvent::new(code, KeyModifiers::NONE));
            menu.selected = 0; // Open check details for the candidate.
            let mut help = None;
            assert!(member_recovery_help_event(
                &mut help,
                &key(KeyCode::F(1)),
                &menu,
                &picker
            ));
            let notice = help.as_ref().unwrap().notice.as_deref().unwrap();
            assert!(
                notice.contains("Strict ballot JSON and labels passed"),
                "{notice}"
            );
            menu.key(crossterm::event::KeyEvent::new(
                KeyCode::Down,
                KeyModifiers::NONE,
            ));
            assert!(matches!(
                menu.key(crossterm::event::KeyEvent::new(
                    KeyCode::Enter,
                    KeyModifiers::NONE
                )),
                squad_tui::widgets::menu::Choice::Selected(JudgeSelection::Rescan)
            ));
        }
        let menu = judge_recovery_menu(&picker, &config, &[], 0);
        assert_eq!(menu.recommended, Some(menu.selected));
        assert!(matches!(
            menu.options[menu.selected].action,
            JudgeSelection::Back
        ));
        assert!(menu.hint.contains("Enter/q Back"));
    }
    #[test]
    fn judge_recovery_vocabulary_80x24() {
        judge_recovery_vocabulary((80, 24));
    }
    #[test]
    fn judge_recovery_vocabulary_120x36() {
        judge_recovery_vocabulary((120, 36));
    }
    #[test]
    fn all_menu_callers_cli_draw_one_persistent_recommendation() {
        fn check<A: Clone>(menu: squad_tui::widgets::menu::Menu<A>) {
            assert!(menu.recommended.is_some());
            let mut menu = menu;
            for row in &mut menu.options {
                row.label.push_str(&" Long identity 界".repeat(30));
            }
            menu.full_list = true;
            for cursor in 0..menu.options.len() {
                menu.selected = cursor;
                let area = ratatui::layout::Rect::new(0, 0, 80, 24);
                let mut buffer = ratatui::buffer::Buffer::empty(area);
                menu.render(area, &mut buffer, &setup_theme(None), false);
                let frame = buffer
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect::<String>();
                assert_eq!(frame.matches("(recommended)").count(), 1, "{frame}");
            }
        }
        check(quit_setup_menu());
        check(setup_destination::destination_menu(
            Path::new("/unwritable/settings"),
            "Not writable",
        ));
        check(unavailable::menu(None, false));
        check(member_recovery_exhausted_menu("Patch", 0, 3));
        let root = tempfile::tempdir().unwrap();
        let (_, config) = room(root.path());
        let picker = Picker::new(
            vec![],
            squad_core::ping::PingReport {
                models: vec![],
                notice: None,
            },
            false,
        );
        check(judge_recovery_menu(&picker, &config, &[], 0));
        let results = (0..12)
            .map(|i| ready(&format!("j{i}"), &format!("fixture/j{i}"), false))
            .collect::<Vec<_>>();
        for page in [0, 1] {
            check(judge_recovery_menu(
                &picker,
                &config,
                &results.iter().collect::<Vec<_>>(),
                page,
            ));
        }
    }
    #[tokio::test]
    async fn row21_saved_paid_scan_enter_requires_fresh_above_threshold_approval() {
        use squad_agents::resolver::{CatalogSnapshot, Model};
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        let server = MockServer::start().await;
        Mock::given(method("POST")).and(path("/api/v1/chat/completions")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":"scan-fixture","choices":[{"message":{"content":"OK"}}],"usage":{"prompt_tokens":1,"completion_tokens":1,"total_tokens":2,"cost":0.1}}))).mount(&server).await;
        let root = tempfile::tempdir().unwrap();
        let (_, mut config) = room(root.path());
        config.openrouter_base_url = format!("{}/api/v1/", server.uri());
        config.budget.daily_max_usd = 5.;
        config.budget.debate_confirm_usd = 0.01;
        std::fs::write(config.data_dir.join("session-roster.json"),serde_json::to_vec(&serde_json::json!({"members":[],"judge":config.judge.model,"judge_effort":config.judge.reasoning_effort,"paid":true})).unwrap()).unwrap();
        assert!(session_scan_includes_paid(Some(&config), false));
        let model = Model {
            id: "fixture/paid".into(),
            context_length: 100000,
            output_limit: 4096,
            supported_parameters: vec![],
            reasoning_efforts: vec![],
            pricing: serde_json::json!({"prompt":"0","completion":"0","request":"0.1"}),
        };
        let snapshot = CatalogSnapshot {
            fetched_at: 1,
            models: BTreeMap::from([(model.id.clone(), model)]),
        };
        let plan = scan_plan::ScanPlan::build(snapshot, &[], "fixture/paid", true);
        let mut gate = scan_admission::ScanAdmission::prepare(&config, &plan.snapshot).unwrap();
        assert!(gate.requires_approval());
        let quoted = gate.quote_text().unwrap();
        let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
        db.execute(
            "UPDATE catalog SET pricing_json=?",
            [r#"{"prompt":"0","completion":"0","request":"0.2"}"#],
        )
        .unwrap();
        assert_eq!(
            gate.quote_text().unwrap(),
            quoted,
            "display must retain the accepted review"
        );
        for (width, height) in [(80, 24), (120, 36)] {
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            gate.render(&setup_theme(None), area, &mut buffer, true)
                .unwrap();
            let screen = buffer
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            assert!(screen.contains("Back (recommended)"), "{screen}");
            assert!(screen.contains("$0.300000"), "{screen}");
            use crossterm::event::{KeyEvent, KeyModifiers};
            for code in [KeyCode::Char('a'), KeyCode::Enter] {
                for modifiers in [
                    KeyModifiers::SHIFT,
                    KeyModifiers::CONTROL,
                    KeyModifiers::ALT,
                    KeyModifiers::SUPER,
                    KeyModifiers::HYPER,
                    KeyModifiers::META,
                ] {
                    assert!(!gate.start_event(KeyEvent::new(code, modifiers)).unwrap());
                }
                for kind in [KeyEventKind::Repeat, KeyEventKind::Release] {
                    assert!(
                        !gate
                            .start_event(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind))
                            .unwrap()
                    );
                }
            }
            for code in [
                KeyCode::Char('y'),
                KeyCode::Char('Y'),
                KeyCode::Char('A'),
                KeyCode::Char(' '),
            ] {
                assert!(
                    !gate
                        .start_event(KeyEvent::new(code, KeyModifiers::NONE))
                        .unwrap()
                );
            }
            assert!(
                !gate
                    .start_event(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
                    .unwrap()
            );
            assert!(gate.run(&config, &|_| {}).await.is_err());
            assert!(server.received_requests().await.unwrap().is_empty());
        }
        for height in [4, 6] {
            for include_paid in [false, true] {
                let area = ratatui::layout::Rect::new(0, 0, 80, height);
                let theme = setup_theme(None);
                let mut buffer = ratatui::buffer::Buffer::empty(area);
                if include_paid {
                    gate.render(&theme, area, &mut buffer, true).unwrap();
                } else {
                    squad_tui::wizard::render_scan_consent_with_default(
                        &theme,
                        area,
                        &mut buffer,
                        &quoted,
                        false,
                    );
                }
                let painted = gate.painted_quote(area, &buffer);
                assert!(painted.is_none());
                assert!(
                    !gate
                        .start_painted_event(
                            crossterm::event::KeyEvent::new(
                                KeyCode::Char('a'),
                                crossterm::event::KeyModifiers::NONE
                            ),
                            painted.as_ref()
                        )
                        .unwrap()
                );
                assert!(server.received_requests().await.unwrap().is_empty());
            }
        }
        db.execute(
            "UPDATE catalog SET pricing_json=?",
            [r#"{"prompt":"0","completion":"0","request":"0.1"}"#],
        )
        .unwrap();
        drop(db);
        let area = ratatui::layout::Rect::new(0, 0, 80, 24);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        gate.render(&setup_theme(None), area, &mut buffer, true)
            .unwrap();
        let mut free_frame = ratatui::buffer::Buffer::empty(area);
        squad_tui::wizard::render_scan_consent_with_default(
            &setup_theme(None),
            area,
            &mut free_frame,
            &gate.quote_text().unwrap(),
            false,
        );
        assert!(gate.painted_quote(area, &free_frame).is_some());
        let painted = gate.painted_quote(area, &buffer);
        assert!(
            gate.start_painted_event(
                crossterm::event::KeyEvent::new(
                    KeyCode::Char('a'),
                    crossterm::event::KeyModifiers::NONE
                ),
                painted.as_ref()
            )
            .unwrap()
        );
        gate.run(&config, &|_| {}).await.unwrap();
        assert_eq!(server.received_requests().await.unwrap().len(), 3);
        assert!(
            gate.run(&config, &|_| {}).await.is_err(),
            "a consumed scan cannot be replayed"
        );
        assert_eq!(server.received_requests().await.unwrap().len(), 3);
        drop(gate);
        // Reopen against the real durable choice written by the approved scan.
        // This time the only new review cause is its above-threshold bound.
        let mut above = scan_admission::ScanAdmission::prepare(&config, &plan.snapshot).unwrap();
        assert!(above.requires_approval());
        assert!(!above.start_key(KeyCode::Enter).unwrap());
        assert_eq!(server.received_requests().await.unwrap().len(), 3);
        drop(above);
        config.budget.debate_confirm_usd = 1.;
        let mut within = scan_admission::ScanAdmission::prepare(&config, &plan.snapshot).unwrap();
        assert!(!within.requires_approval());
        assert!(within.start_key(KeyCode::Enter).unwrap());
        let funded_text = within.quote_text().unwrap();
        let catalog = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
        catalog
            .execute(
                "UPDATE catalog SET pricing_json=?",
                [r#"{"prompt":"0","completion":"0","request":"0.2"}"#],
            )
            .unwrap();
        assert_eq!(within.quote_text().unwrap(), funded_text);
        catalog
            .execute(
                "UPDATE catalog SET pricing_json=?",
                [r#"{"prompt":"0","completion":"0","request":"0.1"}"#],
            )
            .unwrap();
        drop(catalog);
        drop(within); // cancels an automatically funded but definitely unstarted job
        let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
        let held: i64 = db
            .query_row(
                "SELECT COALESCE(SUM(held_micros),0) FROM admission_jobs",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(held, 0, "Back/drop must release unused funding");
        drop(db);
        // Force each adapter error edge after authority has been funded.
        config.ping.force = true;
        for step in 1..=6 {
            let mut faulted =
                scan_admission::ScanAdmission::prepare(&config, &plan.snapshot).unwrap();
            faulted.fault = Some(step);
            assert!(faulted.run(&config, &|_| {}).await.is_err());
            drop(faulted);
            let mut db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
            squad_core::admission::restore_admission(&mut db).unwrap();
            let held: i64 = db
                .query_row(
                    "SELECT COALESCE(SUM(held_micros),0) FROM admission_jobs",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            let prepared: i64 = db
                .query_row(
                    "SELECT COUNT(*) FROM admission_starts WHERE state='prepared'",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!((held, prepared), (0, 0), "fault step {step}");
        }
        // A failed Drop write must be repaired by exclusive reopen restoration.
        let mut faulted = scan_admission::ScanAdmission::prepare(&config, &plan.snapshot).unwrap();
        faulted.fault = Some(1);
        assert!(faulted.run(&config, &|_| {}).await.is_err());
        let mut db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
        db.execute_batch("BEGIN EXCLUSIVE").unwrap();
        drop(faulted);
        db.execute_batch("ROLLBACK").unwrap();
        squad_core::admission::restore_admission(&mut db).unwrap();
        let held: i64 = db
            .query_row(
                "SELECT COALESCE(SUM(held_micros),0) FROM admission_jobs",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let prepared: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM admission_starts WHERE state='prepared'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!((held, prepared), (0, 0));
        drop(db);
        // Cancel an unpolled scan, then a scan whose provider send is in flight.
        let mut unpolled = scan_admission::ScanAdmission::prepare(&config, &plan.snapshot).unwrap();
        drop(unpolled.run(&config, &|_| {}));
        drop(unpolled);
        server.reset().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_delay(std::time::Duration::from_secs(5)))
            .mount(&server)
            .await;
        let mut sending = scan_admission::ScanAdmission::prepare(&config, &plan.snapshot).unwrap();
        assert!(
            tokio::time::timeout(
                std::time::Duration::from_millis(500),
                sending.run(&config, &|_| {})
            )
            .await
            .is_err()
        );
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
        drop(sending);
        let mut db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
        let unknown = squad_core::admission::restore_admission(&mut db).unwrap();
        assert_eq!(unknown.len(), 1, "possibly sent exposure must be retained");
        let prepared: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM admission_starts WHERE state='prepared'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(prepared, 0);
        drop(db);
        let sent_before_refusal = server.received_requests().await.unwrap().len();
        config.budget.daily_max_usd = 0.;
        let mut refused = scan_admission::ScanAdmission::prepare(&config, &plan.snapshot).unwrap();
        assert!(refused.refused());
        assert!(!refused.start_key(KeyCode::Char('a')).unwrap());
        for (width, height) in [(80, 24), (120, 36)] {
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            refused
                .render(&setup_theme(None), area, &mut buffer, false)
                .unwrap();
            let screen = buffer
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert!(
                screen.contains("Free scan: $0.00 (recommended)"),
                "{screen}"
            );
            assert!(!screen.contains("Approve this exact paid scan"));
            assert!(
                screen.contains("Enter/f Free scan") && !screen.contains("Enter/Esc/q Back"),
                "{screen}"
            );
        }
        assert_eq!(
            server.received_requests().await.unwrap().len(),
            sent_before_refusal
        );
        drop(refused);
        server.reset().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;
        config.budget.daily_max_usd = 5.;
        config.ping.force = false;
        config.ping.cache_ttl_seconds = 120;
        let cache =
            squad_store::model_ping::PingCache::open(&root.path().join("model-ping.db")).unwrap();
        let scope = squad_core::ping::cache_scope(&config);
        let original = chrono::Utc::now().timestamp() - 60;
        cache.save(&scope, "fixture/paid", original, "OK").unwrap();
        let mut before = scan_admission::ScanAdmission::prepare(&config, &plan.snapshot).unwrap();
        assert!(
            before.run(&config, &|_| {}).await.unwrap().models[0]
                .cached_age_seconds
                .is_some()
        );
        assert_eq!(
            cache.cached(&scope, "fixture/paid").unwrap().unwrap().0,
            original
        );
        drop(before);
        server.reset().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;
        config.ping.cache_ttl_seconds = 1;
        let mut expired = scan_admission::ScanAdmission::prepare(&config, &plan.snapshot).unwrap();
        let report = expired.run(&config, &|_| {}).await.unwrap();
        assert!(!report.models[0].ok);
        assert!(report.models[0].cached_age_seconds.is_none());
        assert!(!server.received_requests().await.unwrap().is_empty());
    }
    #[test]
    fn empty_judge_menu_names_its_real_enter_action() {
        let root = tempfile::tempdir().unwrap();
        let (_, config) = room(root.path());
        let picker = Picker::new(
            vec![],
            squad_core::ping::PingReport {
                models: vec![],
                notice: None,
            },
            false,
        );
        for (width, height) in [(80, 24), (120, 36)] {
            let mut menu = judge_recovery_menu(&picker, &config, &[], 0);
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            menu.render(area, &mut buffer, &setup_theme(None), false);
            let text = buffer
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            assert!(text.contains("Enter/q Back"), "{text}");
            assert!(matches!(
                menu.key(crossterm::event::KeyEvent::new(
                    KeyCode::Enter,
                    KeyModifiers::NONE
                )),
                squad_tui::widgets::menu::Choice::Selected(JudgeSelection::Back)
            ));
        }
    }
    #[test]
    fn judge_paging_legend_describes_selected_action() {
        let root = tempfile::tempdir().unwrap();
        let (_, config) = room(root.path());
        let results = (0..10)
            .map(|i| ready(&format!("model{i}"), &format!("fixture/model{i}"), true))
            .collect::<Vec<_>>();
        let picker = Picker::new(
            vec![],
            squad_core::ping::PingReport {
                models: vec![],
                notice: None,
            },
            false,
        );
        let choices = results.iter().collect::<Vec<_>>();
        for (width, height) in [(80, 24), (160, 50)] {
            for page in [0, 1] {
                let mut menu = judge_recovery_menu(&picker, &config, &choices, page);
                menu.selected = menu
                    .options
                    .iter()
                    .position(|o| matches!(o.action, JudgeSelection::Page(_)))
                    .unwrap();
                let area = ratatui::layout::Rect::new(0, 0, width, height);
                let mut buffer = ratatui::buffer::Buffer::empty(area);
                menu.render(area, &mut buffer, &setup_theme(None), false);
                let screen = buffer
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect::<String>();
                if width == 80 {
                    let rows = buffer
                        .content
                        .chunks(80)
                        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
                        .collect::<Vec<_>>()
                        .join("\n");
                    insta::assert_snapshot!(format!("judge_page{page}_80x24"), rows);
                }
                assert!(!screen.contains("Enter save judge"), "{screen}");
                assert!(screen.contains("Enter selected action"), "{screen}");
                assert!(matches!(
                    menu.key(crossterm::event::KeyEvent::new(
                        KeyCode::Enter,
                        KeyModifiers::NONE
                    )),
                    squad_tui::widgets::menu::Choice::Selected(JudgeSelection::Page(_))
                ));
            }
        }
    }
    #[test]
    fn judge_recovery_decision_help_preserves_selected_judge_and_saved_tree_choices() {
        let root = tempfile::tempdir().unwrap();
        let (_, config) = room(root.path());
        let result = ready("fresh", "fixture/fresh-judge", false);
        let picker = Picker::new(
            vec![PickerCandidate {
                id: result.model.clone(),
                nick: result.nick.clone(),
                free: false,
                note: None,
                order: 0,
                hidden: false,
            }],
            squad_core::ping::PingReport {
                models: vec![result],
                notice: None,
            },
            false,
        );
        for empty in [false, true] {
            let choices = if empty {
                vec![]
            } else {
                vec![&picker.results[0]]
            };
            let mut menu = judge_recovery_menu(&picker, &config, &choices, 0);
            for code in [KeyCode::F(1), KeyCode::Char('?')] {
                let key =
                    |code| Event::Key(crossterm::event::KeyEvent::new(code, KeyModifiers::NONE));
                let mut help = None;
                assert!(member_recovery_help_event(
                    &mut help,
                    &key(code),
                    &menu,
                    &picker
                ));
                let notice = help.as_ref().unwrap().notice.as_deref().unwrap();
                assert!(notice.contains("Change the judge"));
                assert!(notice.contains("Back to the failed PRD"));
                assert!(notice.contains("No judge, member or saved tree changes"));
                assert!(notice.contains(&format!(
                    "Enter chooses {} (preselected)",
                    menu.options[menu.selected].label
                )));
                assert!(member_recovery_help_event(
                    &mut help,
                    &key(KeyCode::Esc),
                    &menu,
                    &picker
                ));
                assert!(help.is_none());
                assert_eq!(menu.selected, menu.exit);
                let chosen = menu.key(crossterm::event::KeyEvent::new(
                    KeyCode::Enter,
                    KeyModifiers::NONE,
                ));
                assert!(matches!(
                    chosen,
                    squad_tui::widgets::menu::Choice::Selected(JudgeSelection::Back)
                ));
            }
        }
    }
    use super::*;

    fn room(root: &Path) -> (LoadOptions, SquadConfig) {
        let options = LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.into()),
            working_dir: root.into(),
            config_dir: None,
            default_data_dir: root.into(),
        };
        let env = BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
            (
                "SQUAD_MODEL_CLAUDE".into(),
                "anthropic/claude-haiku-5.5".into(),
            ),
            ("SQUAD_MODEL_OPENAI".into(), "openai/gpt-6.1-sol".into()),
            ("SQUAD_MODEL_GEMINI".into(), "google/gemini-4-neon".into()),
            ("SQUAD_MODEL_GROK".into(), "x-ai/grok-4.3".into()),
            (
                "SQUAD_MODEL_DEEPSEEK".into(),
                "deepseek/deepseek-v4.1-flash".into(),
            ),
            (
                "SQUAD_JUDGE_MODEL".into(),
                "anthropic/claude-haiku-5.5".into(),
            ),
            (
                "SQUAD_JUDGE_FALLBACKS".into(),
                "openai,gemini,grok,deepseek".into(),
            ),
        ]);
        let config = load_scan_config(&options, &env).unwrap();
        (options, config)
    }

    fn ready(nick: &str, model: &str, free: bool) -> PingResult {
        PingResult {
            nick: nick.into(),
            model: model.into(),
            free,
            price_known: true,
            ok: true,
            detail: "fixture".into(),
            response: None,
            latency_ms: 0,
            cached_age_seconds: None,
            readiness: Some(squad_core::ping::readiness::Check {
                status: squad_core::ping::readiness::Readiness::Ready,
                reason: "fixture".into(),
                catalog_version: "fixture".into(),
                checked_at: 0,
            }),
        }
    }

    #[test]
    fn session_c_judge_repair_excludes_failed_physical_bindings_and_prefers_paid() {
        let root = tempfile::tempdir().unwrap();
        let (_, config) = room(root.path());
        let results = vec![
            ready("free", "baidu/ernie-5.5-flash-preview:free", true),
            ready("claude", &config.judge.model, false),
            ready("deepseek", "deepseek/deepseek-v4.1-flash", false),
            ready("openai", "openai/gpt-6.1-sol", false),
            ready("alias", "openai/gpt-6.1-sol", false),
        ];
        let candidates = results
            .iter()
            .enumerate()
            .map(|(i, result)| PickerCandidate {
                id: result.model.clone(),
                nick: result.nick.clone(),
                free: result.free,
                note: None,
                order: i as u32,
                hidden: false,
            })
            .collect();
        let picker = Picker::new(
            candidates,
            squad_core::ping::PingReport {
                models: results,
                notice: None,
            },
            false,
        );
        let failed = vec!["deepseek/deepseek-v4.1-flash".into()];
        let choices = judge_recovery_choices(&picker, &config, &failed);
        assert_eq!(
            choices.iter().map(|r| r.model.as_str()).collect::<Vec<_>>(),
            vec!["openai/gpt-6.1-sol", "baidu/ernie-5.5-flash-preview:free"]
        );
        let all_paid_failed = vec![
            "deepseek/deepseek-v4.1-flash".into(),
            "openai/gpt-6.1-sol".into(),
        ];
        let free = judge_recovery_choices(&picker, &config, &all_paid_failed);
        assert_eq!(free.len(), 1);
        assert!(
            free[0].free,
            "free fallback is offered only when the paid bindings are exhausted"
        );
        let menu = judge_recovery_menu(&picker, &config, &free, 0);
        assert_eq!(menu.selected, menu.exit);
        assert!(
            menu.title
                .iter()
                .any(|line| line.contains(&config.judge.model))
        );
        assert!(menu.options[0].description.contains("PAID → FREE"));
        assert!(
            menu.options[0]
                .description
                .contains("members stay unchanged")
        );
        assert!(matches!(
            menu.options[menu.exit].action,
            JudgeSelection::Back
        ));
    }

    #[test]
    fn session_c_judge_save_keeps_all_five_members_and_native_session_only() {
        let root = tempfile::tempdir().unwrap();
        let (options, mut config) = room(root.path());
        config.agents[0].persona = "Keep this member instruction".into();
        config.agents[0].reasoning_effort = Some(squad_protocol::config::ReasoningEffort::High);
        let env = judge_recovery_environment(
            BTreeMap::from([
                ("OPENROUTER_API_KEY".into(), "synthetic".into()),
                ("SQUAD_MODEL_OLD".into(), "fixture/obsolete".into()),
            ]),
            &config,
            "openai/gpt-6.1-sol",
        );
        let next = load_scan_config(&options, &env).unwrap();
        assert_eq!(next.agents, config.agents);
        assert_eq!(next.judge.model, "openai/gpt-6.1-sol");
        assert_eq!(
            next.judge.conflict_fallbacks,
            config.judge.conflict_fallbacks
        );
        assert_eq!(next.judge.reasoning_effort, config.judge.reasoning_effort);
        let prior = serde_json::json!({
            "members": config.agents.iter().map(|agent| serde_json::json!({"nick":agent.nick.to_string(),"model":agent.model,"effort":agent.reasoning_effort})).collect::<Vec<_>>(),
            "judge":config.judge.model,"judge_effort":config.judge.reasoning_effort,"paid":true
        });
        std::fs::write(root.path().join("session-roster.json"), prior.to_string()).unwrap();
        crate::sessions::remember_config(&next).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(
            &std::fs::read(root.path().join("session-roster.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(saved["members"], prior["members"]);
        assert_eq!(saved["judge"], "openai/gpt-6.1-sol");
        assert!(saved.get("openrouter_api_key").is_none());
        assert!(session_only_destination(Path::new("/dev/null"), true));
        assert!(!session_only_destination(Path::new("/dev/null"), false));
        assert!(!session_only_destination(
            &root.path().join("settings"),
            true
        ));
    }
}

#[cfg(test)]
mod session_c_roster_tests {
    use super::*;

    #[test]
    fn session_c_picker_restores_exact_member_nicks_without_ticking_catalog_aliases() {
        let root = tempfile::tempdir().unwrap();
        let options = LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        };
        let exact = [
            ("claude", "anthropic/claude-haiku-5.5"),
            ("openai", "openai/gpt-6.1-sol"),
            ("gemini", "google/gemini-4-neon"),
            ("grok", "x-ai/grok-4.3"),
            ("deepseek", "deepseek/deepseek-v4.1-flash"),
        ];
        let mut env = BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
            ("SQUAD_JUDGE_MODEL".into(), exact[0].1.into()),
        ]);
        for (nick, model) in exact {
            env.insert(format!("SQUAD_MODEL_{}", nick.to_uppercase()), model.into());
        }
        let config = load_scan_config(&options, &env).unwrap();
        let aliases = [
            ("claude", "anthropic/claude-opus-5.5"),
            ("openai", "openai/gpt-6.2-sol"),
            ("grok", "x-ai/grok-4.7"),
            ("haiku", exact[0].1),
            ("sol", exact[1].1),
            ("neon", exact[2].1),
            ("flash", exact[4].1),
        ];
        let candidates = recovery_candidates(
            aliases
                .into_iter()
                .enumerate()
                .map(|(i, (nick, id))| PickerCandidate {
                    nick: nick.into(),
                    id: id.into(),
                    free: false,
                    note: None,
                    order: i as u32,
                    hidden: false,
                })
                .collect(),
            Some(&config),
        );
        let results = candidates
            .iter()
            .map(|candidate| PingResult {
                nick: candidate.nick.clone(),
                model: candidate.id.clone(),
                free: false,
                price_known: true,
                ok: true,
                detail: "fixture".into(),
                response: None,
                latency_ms: 0,
                cached_age_seconds: None,
                readiness: None,
            })
            .collect();
        let mut picker = Picker::new(
            candidates,
            squad_core::ping::PingReport {
                models: results,
                notice: None,
            },
            false,
        );
        picker.apply_proven(exact.iter().map(|(_, id)| id.to_string()).collect());
        restore_picker_selection(&mut picker, Some(&config));
        let selected = picker
            .candidates
            .iter()
            .zip(&picker.checked)
            .filter(|(_, checked)| **checked)
            .map(|(candidate, _)| (candidate.nick.clone(), candidate.id.clone()))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(
            selected,
            exact
                .into_iter()
                .map(|(nick, id)| (nick.to_string(), id.to_string()))
                .collect(),
            "each exact session seat must survive catalog aliases and proof sorting once"
        );
    }
}

pub async fn run_participant_recovery(
    options: &LoadOptions,
    environment: &BTreeMap<String, String>,
    existing: &SquadConfig,
    minimum_context: Option<u64>,
) -> Result<Option<SavedSetup>, String> {
    run_with_recovery_task(
        options,
        environment,
        Some(existing),
        true,
        minimum_context,
        false,
        &[],
        None,
        None,
        "Participants",
        None,
    )
    .await
}
/// Admission recovery cannot save a roster that repeats the original refusal.
pub fn participant_recovery_selection(picker: &Picker, minimum: usize) -> Result<(), String> {
    let working = picker.ready_count();
    let selected_working = picker
        .results
        .iter()
        .zip(&picker.checked)
        .filter(|(r, checked)| {
            **checked
                && r.ok
                && r.price_known
                && r.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
        })
        .count();
    if working < minimum {
        Err(format!(
            "No fourth working model is available: {working} working models found; this mode needs {minimum} participants and a separate judge. Press r to rescan, or Esc to return with your brief."
        ))
    } else if selected_working < minimum {
        Err(format!(
            "Choose at least {minimum} working participants; the judge is separate. Space selects models; Esc returns with your brief."
        ))
    } else {
        Ok(())
    }
}

/// Keep selected working members and add only the missing ready seats.
pub fn prepare_participant_recovery(picker: &mut Picker, minimum: usize) {
    if minimum <= 1 {
        return;
    }
    let mut selected = std::collections::BTreeSet::new();
    for (row, checked) in picker.results.iter().zip(&mut picker.checked) {
        if *checked && row.ok && row.price_known {
            selected.insert(row.model.clone());
        }
    }
    for (row, checked) in picker.results.iter().zip(&mut picker.checked) {
        if selected.len() >= minimum {
            break;
        }
        if !*checked
            && row.ok
            && row.price_known
            && (!picker.free_only || row.free)
            && row.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
            && selected.insert(row.model.clone())
        {
            *checked = true;
        }
    }
    if let Err(message) = participant_recovery_selection(picker, minimum) {
        picker.message = message;
    }
}
