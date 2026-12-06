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
    config::render_env(
        api_key,
        &members,
        &get("SQUAD_JUDGE_MODEL").unwrap_or_else(|| DEFAULT_LEADER.to_owned()),
        &get("SQUAD_FORMAT_MODEL").unwrap_or_else(|| DEFAULT_FORMAT_MODEL.to_owned()),
    )
}

struct Raw;
impl Drop for Raw {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), LeaveAlternateScreen);
    }
}

/// Returns the written path, or `None` when the user quit.
pub fn run(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
) -> Result<Option<PathBuf>, String> {
    let path = target_file(options, env)?;
    let existing = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| config::parse_env(&t, &path).ok())
        .unwrap_or_default();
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
                let body = frame(
                    &theme,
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
                if let Some(p) = &problem {
                    lines.push(Line::raw(""));
                    lines.push(Line::styled(p.clone(), theme.warning()));
                }
                lines.push(Line::raw(""));
                lines.push(Line::styled(
                    format!("It will be saved to {} (private to you).", path.display()),
                    theme.quiet_chrome(),
                ));
                Paragraph::new(lines)
                    .wrap(Wrap { trim: false })
                    .render(body, buf);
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
    config::write_private(&path, &env_text(&existing, &key))
        .map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
    drop(_raw);
    println!("Saved {} (mode 600). Run `squad` to start.", path.display());
    Ok(Some(path))
}
