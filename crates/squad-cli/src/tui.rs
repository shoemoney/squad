//! The terminal loop: raw mode, the alternate screen, key reading and redraw.
use crate::app::{App, Look, Msg};
use crate::config::Config;
use crate::engine;
use crate::files;
use crate::money::{Ledger, SharedLedger};
use crossterm::{
    event::{self, DisableBracketedPaste, EnableBracketedPaste, Event},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{
    io::{Stdout, stdout},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::sync::mpsc::unbounded_channel;

/// Restores the terminal on every exit path, including panics.
struct Guard;
impl Guard {
    fn enter() -> std::io::Result<(Self, Terminal<CrosstermBackend<Stdout>>)> {
        enable_raw_mode()?;
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore();
            hook(info);
        }));
        let mut out = stdout();
        execute!(out, EnterAlternateScreen, EnableBracketedPaste)?;
        Ok((Self, Terminal::new(CrosstermBackend::new(out))?))
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        restore();
    }
}
fn restore() {
    let _ = disable_raw_mode();
    let _ = execute!(stdout(), DisableBracketedPaste, LeaveAlternateScreen);
}

/// A result folder to open instead of starting from the idea screen (`squad --open`).
pub struct Open {
    pub folder: std::path::PathBuf,
    pub idea: Option<String>,
}

/// Run the interactive app until the user quits. Returns the process exit code.
pub async fn run(config: Config, open: Option<Open>, yolo_flag: bool) -> Result<u8, String> {
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::open(&config.data_dir)));
    let cwd = std::env::current_dir().map_err(|_| "Cannot resolve the working directory.")?;
    let members = config.members.clone();
    let env = crate::config::process_env();
    let yolo_on = crate::config::yolo_at_start(
        yolo_flag,
        config.env_file.as_deref(),
        config.env_trust,
        &env,
    );
    let yolo_file = config
        .env_file
        .clone()
        .or_else(|| crate::config::default_env_file(&env));
    let yolo_cap = config.daily_max_usd;
    let config_trust = config.env_trust;
    // Read the folder before the terminal changes, so a mistake is a plain message.
    let saved = match &open {
        Some(open) => {
            let nicks: Vec<String> = members.iter().map(|m| m.nick.clone()).collect();
            Some(files::load_run(&open.folder, &nicks, open.idea.as_deref())?)
        }
        None => None,
    };
    let cwd_for_menu = cwd.clone();
    let env_file_flag = config.env_file.clone();
    let look_file: Vec<(String, String)> = yolo_file
        .as_deref()
        .and_then(|p| std::fs::read_to_string(p).ok().map(|t| (p.to_owned(), t)))
        .and_then(|(p, t)| crate::config::parse_env(&t, &p).ok())
        .unwrap_or_default();
    let rooms = |mode| {
        let nicks = members.iter().map(|m| m.nick.as_str());
        crate::cli_seats::plan::mode_rooms(&config.seats, &config.cli, nicks, mode)
    };
    let plan_rooms = rooms(crate::modes::Mode::Review);
    let feature_rooms = rooms(crate::modes::Mode::Feature);
    let (cmd_tx, mut ev_rx) = engine::spawn(config, cwd, ledger)?;
    let look = Look::detect(&look_file);
    let mut app = App::new(look, members, cmd_tx.clone());
    app.set_base(cwd_for_menu);
    app.set_plan_rooms(plan_rooms);
    app.set_feature_rooms(feature_rooms);
    app.set_env_file(env_file_flag);
    // A foreign launch-folder file is never written to, so the toggle cannot plant SET_YOLO=1 in it.
    let yolo_save = (config_trust != crate::config::EnvTrust::LaunchForeign)
        .then_some(yolo_file)
        .flatten();
    app.set_yolo(yolo_on, yolo_save, yolo_cap);
    if let Some(run) = &saved {
        let _ = cmd_tx.send(engine::Cmd::Restore(Box::new(engine::Restore {
            idea: run.idea.clone(),
            dir: run.dir.clone(),
            plans: run
                .plans
                .iter()
                .map(|p| p.as_ref().map(|f| f.text.clone()))
                .collect(),
            ultimate: run.ultimate.as_ref().map(|f| f.text.clone()),
        })));
        app.load(run);
    }
    let (guard, mut terminal) =
        Guard::enter().map_err(|e| format!("Cannot open the terminal: {e}"))?;
    // Keys come from a blocking thread; the loop wakes on keys, engine events and ticks.
    let (key_tx, mut key_rx) = unbounded_channel::<Event>();
    std::thread::spawn(move || {
        while let Ok(ev) = event::read() {
            if key_tx.send(ev).is_err() {
                break;
            }
        }
    });
    let started = Instant::now();
    // Streams can deliver hundreds of updates a second: apply them all, draw at most ~30 times.
    const FRAME: Duration = Duration::from_millis(33);
    let mut last_draw = Instant::now() - FRAME;
    let mut dirty = true;
    loop {
        if (dirty || app.animating()) && last_draw.elapsed() >= FRAME {
            last_draw = Instant::now();
            app.set_clock(started.elapsed());
            if app.take_repaint() {
                // Not terminal.clear(): it asks the terminal for the cursor position, and the key
                // thread's event::read() eats the reply, so it times out and the app exits.
                // A fullscreen resize clears the screen and forces a full redraw without asking.
                let size = terminal.size().map_err(|e| format!("Cannot draw: {e}"))?;
                terminal
                    .resize(ratatui::layout::Rect::new(0, 0, size.width, size.height))
                    .map_err(|e| format!("Cannot draw: {e}"))?;
            }
            terminal
                .draw(|frame| {
                    let area = frame.area();
                    app.render(area, frame.buffer_mut());
                })
                .map_err(|e| format!("Cannot draw: {e}"))?;
            dirty = false;
        }
        if app.quit {
            break;
        }
        let wait = if dirty {
            FRAME.saturating_sub(last_draw.elapsed())
        } else {
            Duration::from_millis(80)
        };
        tokio::select! {
            Some(ev) = key_rx.recv() => {
                match ev {
                    Event::Key(key) => app.update(Msg::Key(key)),
                    Event::Paste(text) => app.update(Msg::Paste(text)),
                    _ => {}
                }
                dirty = true;
            }
            Some(ev) = ev_rx.recv() => {
                app.update(Msg::Engine(ev));
                dirty = true;
            }
            _ = tokio::time::sleep(wait) => {}
            _ = tokio::signal::ctrl_c() => break,
        }
    }
    drop(guard);
    Ok(0)
}
