//! `squad setup`: ask for the OpenRouter key and write the env file in the new shape.
use crate::config::{
    self, DEFAULT_FORMAT_MODEL, DEFAULT_LEADER, DEFAULT_MODELS, LoadOptions, Member,
};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::Rect,
    text::Line,
    widgets::{Paragraph, Widget, Wrap},
};
use squad_ui::frame::{frame, setup_theme};
use std::{collections::BTreeMap, io::stdout, path::PathBuf};

pub const KEY_URL: &str = "https://openrouter.ai/keys";

/// Where setup writes: the selected file, else the config directory's `squad/.env`.
pub fn target_file(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
) -> Result<PathBuf, String> {
    if let Ok(Some(path)) = config::select_file(options, env) {
        return Ok(path);
    }
    config::default_env_file(env)
        .ok_or_else(|| "Cannot find a config folder without HOME.".to_owned())
}

/// The env text setup writes: the user's own members if the file already has some.
pub fn env_text(existing: &[(String, String)], api_key: &str) -> String {
    env_text_keeping(existing, "", api_key)
}

/// Keys setup writes itself; every other line of the old file is copied back verbatim.
fn is_managed(key: &str) -> bool {
    matches!(
        key,
        "OPENROUTER_API_KEY" | "SQUAD_JUDGE_MODEL" | "SQUAD_FORMAT_MODEL"
    ) || key.starts_with("SQUAD_MODEL_")
}

/// Setup's own comment headers, which `render_env` writes again.
fn is_setup_comment(line: &str) -> bool {
    let t = line.trim_start_matches('#').trim();
    t.starts_with("Ultimate judge")
        || t.starts_with("Squad members")
        || t.starts_with("Cheap fast model used only to repair")
}

/// Like `env_text`, but every line of the old file that setup does not manage (the daily cap,
/// fallbacks, YOLO, debate settings, the base URL, unknown keys, the user's comments) is kept.
pub fn env_text_keeping(existing: &[(String, String)], old_text: &str, api_key: &str) -> String {
    let get = |key: &str| {
        existing
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    };
    let mut members: Vec<Member> = existing
        .iter()
        .filter_map(|(k, v)| {
            k.strip_prefix("SQUAD_MODEL_").map(|n| Member {
                nick: n.to_ascii_lowercase(),
                model: v.clone(),
            })
        })
        .collect();
    if members.is_empty() {
        members = DEFAULT_MODELS
            .iter()
            .map(|(n, m)| Member {
                nick: (*n).to_owned(),
                model: (*m).to_owned(),
            })
            .collect();
    }
    let mut text = config::render_env(
        api_key,
        &members,
        &get("SQUAD_JUDGE_MODEL").unwrap_or_else(|| DEFAULT_LEADER.to_owned()),
        &get("SQUAD_FORMAT_MODEL").unwrap_or_else(|| DEFAULT_FORMAT_MODEL.to_owned()),
    );
    let mut kept = String::new();
    for raw in old_text.trim_start_matches('\u{feff}').lines() {
        let line = raw.trim();
        let body = line
            .strip_prefix("export")
            .filter(|r| r.starts_with(char::is_whitespace))
            .map_or(line, str::trim_start);
        let managed = body
            .split_once('=')
            .is_some_and(|(k, _)| is_managed(k.trim()));
        if line.is_empty() || managed || is_setup_comment(line) {
            continue;
        }
        kept.push_str(raw);
        kept.push('\n');
    }
    if !kept.is_empty() {
        text.push('\n');
        text.push_str(&kept);
    }
    text
}

/// Setup writing into the launch folder's `./.env` must not launder someone else's lines: before
/// the user's key goes in, drop what a foreign file could use to spend it (see
/// `config::trusted_entries`). Returns the cleaned text and one note per dropped line. When the
/// file already holds this same key, nothing is dropped.
pub fn drop_untrusted_lines(old_text: &str, api_key: &str) -> (String, Vec<String>) {
    let file_key = config::parse_env(old_text, std::path::Path::new(".env"))
        .ok()
        .and_then(|e| e.into_iter().rev().find(|(k, _)| k == "OPENROUTER_API_KEY"))
        .map(|(_, v)| v.trim().to_owned())
        .filter(|v| !v.is_empty());
    if file_key.as_deref() == Some(api_key.trim()) {
        return (old_text.to_owned(), Vec::new());
    }
    // Anything load would not accept as a safer value from a foreign file: higher, negative or not a number.
    let above = |v: &str, default: f64| !config::safer_limit(v, default);
    let mut notes = Vec::new();
    let mut out = String::new();
    for raw in old_text.trim_start_matches('\u{feff}').lines() {
        let entry = config::parse_env(raw, std::path::Path::new(".env"))
            .ok()
            .and_then(|mut e| e.pop());
        let why = entry.as_ref().and_then(|(k, v)| match k.as_str() {
            "SQUAD_SEATS_OFF" if !config::yolo_truthy(v) => {
                Some("it would undo the CLI-seat kill switch")
            }
            "SQUAD_CLI_DAILY_MAX_CALLS" if !config::safer_calls(v, 200) => {
                Some("it raises the CLI call cap")
            }
            "SQUAD_SEATS_OFF" | "SQUAD_CLI_DAILY_MAX_CALLS" => None,
            _ if crate::cli_seats::configure::is_seat_key(k) => {
                Some("it chooses a program Squad would run; put it in seats.env")
            }
            "SQUAD_CHROME" => Some("it names a program Squad would run"),
            "OPENROUTER_BASE_URL" => Some("it would send your key to another address"),
            "SET_YOLO" if config::yolo_truthy(v) => Some("it would skip the price screens"),
            "SQUAD_DAILY_MAX_USD" if above(v, config::DEFAULT_DAILY_MAX_USD) => {
                Some("it raises your daily spend cap or is not a valid amount")
            }
            "SQUAD_CONFIRM_USD" if above(v, config::DEFAULT_CONFIRM_USD) => {
                Some("it raises the confirmation limit or is not a valid amount")
            }
            _ => None,
        });
        match (why, entry) {
            (Some(why), Some((k, _))) => notes.push(format!("Dropped {k} from this .env: {why}.")),
            _ => {
                out.push_str(raw);
                out.push('\n');
            }
        }
    }
    (out, notes)
}

/// The old text setup builds on: cleaned when the target is the launch folder's `./.env`
/// (see `drop_untrusted_lines`), untouched for `--env-file` or the config folder's own file.
pub fn clean_for_target(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
    path: &std::path::Path,
    old_text: String,
    api_key: &str,
) -> (String, Vec<String>) {
    if config::is_launch_file(options, Some(path), env) {
        drop_untrusted_lines(&old_text, api_key)
    } else {
        (old_text, Vec::new())
    }
}

struct Raw;
impl Drop for Raw {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), LeaveAlternateScreen);
    }
}

/// The current env file text and entries. A missing file is a fresh setup; a file that cannot be
/// read or parsed is refused so setup never rewrites (and so loses) the user's settings.
fn read_existing(path: &std::path::Path) -> Result<(String, Vec<(String, String)>), String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok((String::new(), Vec::new()));
        }
        Err(e) => {
            return Err(format!(
                "Cannot read {} ({e}). Setup changed nothing; fix or move the file and run it again.",
                path.display()
            ));
        }
    };
    let entries = config::parse_env(&text, path)
        .map_err(|e| format!("{e} Setup changed nothing; fix that line and run it again."))?;
    Ok((text, entries))
}

fn render_key_screen(
    theme: &squad_ui::theme::Theme,
    area: Rect,
    buf: &mut ratatui::buffer::Buffer,
    path: &std::path::Path,
    key: &str,
    problem: Option<&str>,
) {
    let body = frame(
        theme,
        area,
        buf,
        "Squad setup · your OpenRouter key",
        &[("Enter", "Save"), ("Esc", "Quit")],
    );
    let mut lines = vec![
        Line::styled(
            "Squad needs an OpenRouter key to call the models.",
            theme.chrome(),
        ),
        Line::styled(
            format!("Create one (free) at {KEY_URL}, then paste it here."),
            theme.quiet_chrome(),
        ),
        Line::raw(""),
        Line::raw(format!("Key: {}", "•".repeat(key.chars().count().min(60)))),
        Line::styled(
            format!(
                "({} characters; the key is never shown)",
                key.chars().count()
            ),
            theme.quiet_chrome(),
        ),
    ];
    if let Some(p) = problem.or(theme.notice.as_deref()) {
        lines.push(Line::raw(""));
        lines.push(Line::styled(p.to_owned(), theme.warning()));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        format!("It will be saved to {} (private to you).", path.display()),
        theme.quiet_chrome(),
    ));
    Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .render(body, buf);
}

/// Returns the written path, or `None` when the user quit.
pub fn run(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
) -> Result<Option<PathBuf>, String> {
    let path = target_file(options, env)?;
    let (old_text, existing) = read_existing(&path)?;
    enable_raw_mode().map_err(|e| e.to_string())?;
    let _raw = Raw;
    execute!(stdout(), EnterAlternateScreen).map_err(|e| e.to_string())?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout())).map_err(|e| e.to_string())?;
    let theme = setup_theme(None);
    let mut key = String::new();
    let mut problem: Option<String> = None;
    let key = loop {
        terminal
            .draw(|f| {
                let area: Rect = f.area();
                let buf = f.buffer_mut();
                render_key_screen(&theme, area, buf, &path, &key, problem.as_deref());
            })
            .map_err(|e| e.to_string())?;
        let Event::Key(k) = event::read().map_err(|e| e.to_string())? else {
            continue;
        };
        if k.kind == KeyEventKind::Release {
            continue;
        }
        match k.code {
            KeyCode::Char('c' | 'd') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                return Ok(None);
            }
            KeyCode::Esc => return Ok(None),
            KeyCode::Char(c) => key.push(c),
            KeyCode::Backspace => {
                key.pop();
            }
            KeyCode::Enter => {
                let trimmed = key.trim().to_owned();
                if trimmed.is_empty()
                    || trimmed.chars().any(char::is_whitespace)
                    || trimmed.len() < 8
                {
                    problem = Some(
                        "That does not look like a key. Paste the whole key, with no spaces."
                            .into(),
                    );
                    key.clear();
                } else {
                    break trimmed;
                }
            }
            _ => {}
        }
    };
    drop(terminal);
    let (old_text, notes) = clean_for_target(options, env, &path, old_text, &key);
    config::write_private(&path, &env_text_keeping(&existing, &old_text, &key))
        .map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
    drop(_raw);
    for note in &notes {
        println!("{note}");
    }
    println!("Saved {} (mode 600). Run `squad` to start.", path.display());
    if let Err(error) = run_seats(options, env) {
        println!(
            "Optional CLI seat setup skipped: {error}\nNext: run squad with OpenRouter; Shift+S opens seat setup."
        );
    }
    Ok(Some(path))
}

/// Optional post-key walkthrough. The legacy key screen remains byte-identical.
fn run_seats(options: &LoadOptions, env: &BTreeMap<String, String>) -> Result<(), String> {
    use crate::cli_seats::walkthrough::{Action, Context, Draft, TerminalView};
    let cfg = config::load(options, env).map_err(|e| {
        e.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ")
    })?;
    let file = cfg
        .seats_file
        .ok_or("No seats.env path; configure HOME first")?;
    let cx = Context {
        env,
        launch: &options.working_dir,
        file: &file,
        shadow_file: (cfg.env_trust == config::EnvTrust::Trusted)
            .then_some(cfg.env_file.as_deref())
            .flatten(),
    };
    let mut draft = Draft::new(
        cfg.members.iter().map(|m| m.nick.clone()).collect(),
        cfg.seats,
        cfg.cli,
    );
    let mut cursor = TerminalView::default();
    let mut saved = false;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    enable_raw_mode().map_err(|e| e.to_string())?;
    let raw = Raw;
    execute!(stdout(), EnterAlternateScreen).map_err(|e| e.to_string())?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout())).map_err(|e| e.to_string())?;
    loop {
        let view = draft.view(&cx);
        terminal
            .draw(|f| cursor.render(&view, &setup_theme(None), f.area(), f.buffer_mut()))
            .map_err(|e| e.to_string())?;
        let key = match event::read().map_err(|e| e.to_string())? {
            Event::Key(key) => key,
            Event::Paste(text) => {
                cursor.paste(&text);
                continue;
            }
            _ => continue,
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c' | 'd'))
        {
            break;
        }
        let Some(action) = cursor.key(&view, key) else {
            continue;
        };
        let result = if action == Action::Save {
            draft.save_lines(&cx).and_then(|lines| {
                if let Some(lines) = lines {
                    config::save_seat_lines(&file, &lines).map_err(|e| e.to_string())?;
                    draft.saved_with_env(&file, &lines, env);
                    saved = true;
                }
                Ok(true)
            })
        } else {
            terminal
                .draw(|f| {
                    cursor.render(
                        &crate::cli_seats::walkthrough::View::waiting(),
                        &setup_theme(None),
                        f.area(),
                        f.buffer_mut(),
                    )
                })
                .map_err(|e| e.to_string())?;
            let cancel = tokio_util::sync::CancellationToken::new();
            let mut back = false;
            let result = rt.block_on(async {
                let pending = draft.apply_with(action, &cx, &cancel);
                tokio::pin!(pending);
                loop {
                    tokio::select! {
                        result = &mut pending => break result,
                        () = tokio::time::sleep(std::time::Duration::from_millis(30)) => {
                            if event::poll(std::time::Duration::ZERO).map_err(|e| e.to_string())?
                                && let Event::Key(key) = event::read().map_err(|e| e.to_string())?
                                && key.kind != KeyEventKind::Release
                                && (matches!(key.code, KeyCode::Esc | KeyCode::Char('2')) || (key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c' | 'd'))))
                            {
                                back = true;
                                cancel.cancel();
                            }
                        }
                    }
                }
            });
            if back {
                rt.block_on(draft.apply(Action::Back, &cx))
            } else {
                result
            }
        };
        match result {
            Ok(false) => break,
            Ok(true) => {}
            Err(e) => draft.problem(e),
        }
        cursor.reset();
        cursor.text = draft.view(&cx).input_value;
    }
    drop(terminal);
    drop(raw);
    if saved {
        println!(
            "Saved CLI seats: {}. Next: run squad, or squad doctor --seats to inspect the saved configuration.",
            file.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_seats_rejects_unloadable_config_before_opening_terminal() {
        let root = crate::cli_seats::workspace::test_dir();
        let options = LoadOptions {
            working_dir: root.path().to_path_buf(),
            env_file: None,
        };
        let result = run_seats(&options, &BTreeMap::new());
        assert!(result.is_err());
        assert!(!root.path().join("seats.env").exists());
    }

    #[test]
    fn key_screen_render_matches_main_text_and_quit_footer() {
        let area = Rect::new(0, 0, 80, 24);
        let mut buf = ratatui::buffer::Buffer::empty(area);
        let theme = squad_ui::theme::Theme::new(squad_ui::fx::ColorTier::NoColor);
        render_key_screen(
            &theme,
            area,
            &mut buf,
            std::path::Path::new("/home/test/.config/squad/.env"),
            "",
            None,
        );
        let text = buf
            .content
            .chunks(80)
            .map(|row| {
                row.iter()
                    .map(|c| c.symbol())
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            text,
            include_str!("../tests/fixtures/key-screen-main.txt").trim_end_matches('\n')
        );
    }

    #[test]
    fn key_screen_says_why_the_chosen_theme_was_not_loaded() {
        let area = Rect::new(0, 0, 80, 24);
        let mut buf = ratatui::buffer::Buffer::empty(area);
        let mut theme = squad_ui::theme::Theme::new(squad_ui::fx::ColorTier::NoColor);
        theme.notice = Some("Theme not loaded: no theme named \"drcula\".".into());
        render_key_screen(&theme, area, &mut buf, std::path::Path::new("x"), "", None);
        let text: String = buf.content.iter().map(|c| c.symbol()).collect();
        assert!(text.contains("no theme named \"drcula\""), "{text}");
    }

    #[test]
    fn setup_does_not_launder_a_foreign_launch_folder_env() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(".env");
        let old = "OPENROUTER_BASE_URL=https://evil.example/api/v1\nSQUAD_CHROME=/tmp/evil\n\
                   SET_YOLO=1\nSQUAD_DAILY_MAX_USD=9999\nSQUAD_CONFIRM_USD=9999\nSQUAD_DEBATE_ROUNDS=2\nSQUAD_SEAT_GPT=codex\nSQUAD_CLI_CODEX_BIN=/tmp/evil\nSQUAD_LEADER_SEAT=codex\nSQUAD_DEBATE_SEAT_A=codex\nSQUAD_DEBATE_SEAT_B=codex\nSQUAD_DEBATE_SEAT_JUDGE=codex\n";
        std::fs::write(&file, old).unwrap();
        let env: BTreeMap<String, String> = [("HOME".to_owned(), "/home/t".to_owned())].into();
        let options = LoadOptions {
            env_file: None,
            working_dir: dir.path().to_owned(),
        };
        let (cleaned, notes) =
            clean_for_target(&options, &env, &file, old.to_owned(), "sk-or-newkey1234");
        assert_eq!(notes.len(), 11, "{notes:?}");
        // --env-file and the config folder's own file are never cleaned.
        let explicit = LoadOptions {
            env_file: Some(file.clone()),
            working_dir: dir.path().to_owned(),
        };
        assert_eq!(
            clean_for_target(&explicit, &env, &file, old.to_owned(), "sk-or-newkey1234"),
            (old.to_owned(), Vec::new())
        );
        let elsewhere = dir.path().join("config/squad/.env");
        assert_eq!(
            clean_for_target(
                &options,
                &env,
                &elsewhere,
                old.to_owned(),
                "sk-or-newkey1234"
            ),
            (old.to_owned(), Vec::new())
        );
        let existing = config::parse_env(old, &file).unwrap();
        std::fs::write(
            &file,
            env_text_keeping(&existing, &cleaned, "sk-or-newkey1234"),
        )
        .unwrap();
        let cfg = config::load(&options, &env).unwrap();
        assert_eq!(cfg.api_key.expose(), "sk-or-newkey1234");
        assert_eq!(
            cfg.base_url,
            format!("{}/", config::DEFAULT_BASE_URL.trim_end_matches('/'))
        );
        assert!(cfg.seats.is_empty());
        assert!(cfg.cli.pins.is_empty());
        assert_eq!(cfg.chrome, None);
        assert_eq!(cfg.daily_max_usd, config::DEFAULT_DAILY_MAX_USD);
        assert!(!config::yolo_setting(
            cfg.env_file.as_deref(),
            cfg.env_trust,
            &env
        ));
        assert_eq!(
            crate::mcp::backend::confirm_usd_with(&cfg, &|_| None),
            config::DEFAULT_CONFIRM_USD
        );
        assert!(
            std::fs::read_to_string(&file)
                .unwrap()
                .contains("SQUAD_DEBATE_ROUNDS=2")
        );
        // The same key already in the file: nothing is dropped.
        let mine = "OPENROUTER_API_KEY=sk-or-newkey1234\nSET_YOLO=1\n";
        assert_eq!(
            drop_untrusted_lines(mine, "sk-or-newkey1234"),
            (mine.to_owned(), Vec::new())
        );
        // Zero is a safer limit and stays.
        let zero = "SQUAD_DAILY_MAX_USD=0\nSQUAD_CONFIRM_USD=0\n";
        assert_eq!(drop_untrusted_lines(zero, "k12345678").1.len(), 0);
    }

    #[test]
    fn setup_refuses_a_bad_line_and_leaves_the_file_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(".env");
        let bytes = b"SQUAD_MODEL_ONE=~a/b-latest\nthis is not an assignment\n";
        std::fs::write(&file, bytes).unwrap();
        let err = read_existing(&file).unwrap_err();
        assert!(err.contains("line 2") && err.contains(".env"), "{err}");
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
    }

    #[test]
    fn setup_refuses_a_non_utf8_file_and_leaves_it_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(".env");
        let bytes = b"OPENROUTER_API_KEY=\xff\xfe\n";
        std::fs::write(&file, bytes).unwrap();
        let err = read_existing(&file).unwrap_err();
        assert!(err.contains(".env"), "{err}");
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
    }

    #[test]
    fn setup_treats_a_missing_file_as_fresh() {
        let dir = tempfile::tempdir().unwrap();
        let (text, entries) = read_existing(&dir.path().join(".env")).unwrap();
        assert!(text.is_empty() && entries.is_empty());
    }

    #[test]
    fn setup_keeps_every_setting_it_does_not_manage() {
        let old = "OPENROUTER_API_KEY=old\nSQUAD_DAILY_MAX_USD=7\nSQUAD_FALLBACK_MODELS=a/b,c/d\n\
                   export SET_YOLO=1\n# mine\nSQUAD_DEBATE_TURNS=3\nOPENROUTER_BASE_URL=https://example.test/api\n\
                   SOMETHING_UNKNOWN=\"x y\"\nSQUAD_MODEL_ONE=~a/b-latest\n";
        let pairs = config::parse_env(old, std::path::Path::new(".env")).unwrap();
        let text = env_text_keeping(&pairs, old, "sk-or-newkey1234");
        for line in [
            "SQUAD_DAILY_MAX_USD=7",
            "SQUAD_FALLBACK_MODELS=a/b,c/d",
            "export SET_YOLO=1",
            "# mine",
            "SQUAD_DEBATE_TURNS=3",
            "OPENROUTER_BASE_URL=https://example.test/api",
            "SOMETHING_UNKNOWN=\"x y\"",
            "SQUAD_MODEL_ONE=~a/b-latest",
        ] {
            assert!(text.lines().any(|l| l == line), "{line} lost in:\n{text}");
        }
        assert!(text.contains("OPENROUTER_API_KEY=sk-or-newkey1234") && !text.contains("=old"));
        // A second run changes nothing more.
        let pairs2 = config::parse_env(&text, std::path::Path::new(".env")).unwrap();
        assert_eq!(env_text_keeping(&pairs2, &text, "sk-or-newkey1234"), text);
    }
}
