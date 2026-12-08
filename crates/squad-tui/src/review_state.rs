//! Opt-in review telemetry. Only structural identifiers enter this channel.
use crate::{app::App, guided::Screen};
use serde_json::{Value, json};
use std::{
    fs::OpenOptions,
    io::Write,
    sync::{Mutex, OnceLock},
    time::Instant,
};

pub fn surface(app: &App) -> &'static str {
    if app.quit_confirmation {
        "quit-confirmation"
    } else if app.help.is_some() {
        "help"
    } else if app.palette.is_some() {
        "palette"
    } else if app.theme_picker.is_some() {
        "theme"
    } else if app.participant_details {
        "models"
    } else if app.stop_confirmation.is_some() {
        "cancellation"
    } else if app.guided.screen.is_some() {
        "wizard"
    } else if app.now_what.reading {
        "reader"
    } else if app.now_what.menu.is_some() {
        "decision"
    } else if app.search_open {
        "search"
    } else {
        "composer"
    }
}

pub fn snapshot(app: &App) -> Value {
    let (mut id, mode) = if app.viewport_size.width < crate::layout::MIN_WIDTH
        || app.viewport_size.height < crate::layout::MIN_HEIGHT
    {
        ("terminal.small", None)
    } else if app.palette.is_some() {
        ("palette", None)
    } else if app.theme_picker.is_some() {
        ("theme.picker", None)
    } else if app.transient.is_some() {
        ("details.status", None)
    } else if app.participant_details {
        ("models.details", None)
    } else {
        match &app.guided.screen {
            Some(Screen::Start) => ("wizard.start", None),
            Some(Screen::Modes(_)) => ("wizard.modes", None),
            Some(Screen::Input(_, mode)) => ("wizard.input", Some(mode.as_str())),
            Some(Screen::Participants(_, mode, _)) => ("wizard.participants", Some(mode.as_str())),
            Some(Screen::Offer) => ("wizard.expert_offer", None),
            None if app.now_what.reading => ("reader.ready", None),
            None if app.now_what.confirmation.is_some() => ("decision.admission", None),
            None if app.cost_review().is_some() => ("cost.confirmation", None),
            None if app.now_what.menu.is_some() => ("decision.ready", None),
            None if app.session.active_contest() => ("contest.running", None),
            None if app.session.last_error.is_some() => ("failure.ready", None),
            None => ("room.ready", None),
        }
    };
    if app.quit_confirmation {
        id = "quit.confirmation";
    }
    let help = help_snapshot(app.help.as_ref());
    let action = app
        .now_what
        .menu
        .as_ref()
        .and_then(|m| m.options.get(m.selected))
        .map(|o| o.action);
    let palette_entry = app
        .palette
        .as_ref()
        .and_then(|palette| palette.selected_entry())
        .map(|entry| {
            json!({"title": &entry.title, "key": &entry.key,
            "unavailable": &entry.unavailable, "effect": entry.effect.label()})
        });
    json!({"schema":1,"id":id,"surface":surface(app),"mode":mode,
        "selected":app.guided.selected,"action":action,"help":help,
        "input_length":app.input.text().chars().count(), "cursor":app.input.cursor(), "awaiting_ack":app.awaiting_ack,"pending_human":crate::help::pending_human(app).is_some(),"pending_pick":app.session.pick.is_some(),"patch_running":crate::help::patch_running(app),"focus_input":app.focus_input, "completion_open":app.completion_open,"completion_selected":app.completion.selected, "message_focus":app.msg_focus,"action_menu":app.action_menu, "search_current":app.search.current,"search_matches":app.search.matches.len(), "transcript_follow":app.session.transcript.follow,
        "export_open":app.export_path.is_some(),
        "menu_selected":app.now_what.menu.as_ref().map(|menu| menu.selected),
        "palette_selected":app.palette.as_ref().map(|palette| palette.selected),
        "palette_entry":palette_entry,
        "palette_filter_length":app.palette.as_ref().map(|palette| palette.query.chars().count()),
        "theme_selected":app.theme_picker.as_ref().map(|picker| picker.menu.selected),
        "reader_scroll":app.now_what.read_scroll, "status_scroll":app.status_scroll,
        "transcript_top":app.composed.top,"message_focused":app.msg_focus.is_some(),
        "participant_selected":app.composed.participants.focused,
        "recovery_menu":app.recovery_menu_view.is_some(),
        "readiness_pending":app.readiness_admission.pending.is_some(),
        "stop_confirmation":app.stop_confirmation.is_some(),
        "quit":app.quit,"error":app.session.last_error.is_some(),
        "saving":app.now_what.saving,"save_failed":app.now_what.retry_save.is_some(),
        "outcome":app.now_what.result.as_ref().map(|r|r.status.label())})
}

fn help_snapshot(help: Option<&crate::widgets::help::HelpState>) -> Option<Value> {
    help.map(|h| {
        json!({
            "topic": crate::help::topic(h.display_context()).id, "origin": crate::help::topic(h.opened_from()).id, "index": h.index_open,
            "filtering": h.filtering, "globals": h.globals,
            "selected": h.selected, "scroll": h.scroll,
            "filter_length": h.filter.chars().count()
        })
    })
}

struct Channel {
    file: std::fs::File,
    clock: Instant,
    previous: Value,
}
static CHANNEL: OnceLock<Option<Mutex<Channel>>> = OnceLock::new();

pub fn observe(app: &App, input_origin: Option<&'static str>) {
    record(snapshot(app), input_origin);
    if cfg!(feature = "review-state")
        && std::env::var_os("SQUAD_REVIEW_FAULT").as_deref()
            == Some(std::ffi::OsStr::new("after-init"))
    {
        panic!("synthetic review fault after terminal initialization");
    }
}

/// Setup uses the same structural, opt-in channel as the room. Never copies key text.
pub fn observe_setup(
    id: &'static str,
    help: Option<&crate::widgets::help::HelpState>,
    selected: usize,
    input_length: usize,
    problem: bool,
    checked: &[bool],
) {
    if cfg!(feature = "review-state") {
        record(
            json!({"schema":1,"id":id,"selected":selected,"input_length":input_length,"checked":checked,"help":help_snapshot(help),"problem":problem,"help_open":help.is_some(),"surface":"setup"}),
            None,
        );
    }
}

pub fn setup(id: &'static str, selected: usize, problem: bool, help: bool) {
    record(
        json!({"schema":1,"id":id,"selected":selected,"problem":problem,"help_open":help,"surface":"setup"}),
        None,
    );
}

fn record(state: Value, input_origin: Option<&'static str>) {
    if !cfg!(feature = "review-state") {
        return;
    }
    let channel = CHANNEL.get_or_init(|| {
        let path = std::env::var_os("SQUAD_REVIEW_STATE")?;
        let mut options = OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let file = options.open(path).ok()?;
        Some(Mutex::new(Channel {
            file,
            clock: Instant::now(),
            previous: Value::Null,
        }))
    });
    let Some(channel) = channel else { return };
    let Ok(mut channel) = channel.lock() else {
        return;
    };
    if state == channel.previous && input_origin.is_none() {
        return;
    }
    channel.previous = state.clone();
    let record = json!({"process_id":std::process::id(),"elapsed_ns":channel.clock.elapsed().as_nanos(),
        "state":state,"input_origin":input_origin});
    let _ = write_json_line(&mut channel.file, &record);
}

// Formatting a Value directly into File performs a write for each JSON token.
// Serialize first so an observation needs one write, not hundreds of syscalls.
fn write_json_line(writer: &mut impl Write, value: &Value) -> std::io::Result<()> {
    let mut bytes = serde_json::to_vec(value).map_err(std::io::Error::other)?;
    bytes.push(b'\n');
    writer.write_all(&bytes)
}

#[cfg(any(feature = "review-state", test))]
fn frame_record(app: &App, draws: u64, elapsed: std::time::Duration) -> Value {
    let state = snapshot(app);
    // Keep the timing driver's state-id field compatible; structural consumers
    // use the complete snapshot captured only after the terminal draw returns.
    json!({"draw":draws,"elapsed_us":elapsed.as_micros(),"state":state["id"],"structural_state":state})
}

/// Optional completed-frame timings for the offline release measurement driver.
/// Compiled out of ordinary builds; no content or typed input is recorded.
pub fn frame(app: &App, draws: u64, elapsed: std::time::Duration) {
    #[cfg(feature = "review-state")]
    {
        static FRAMES: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
        let file = FRAMES.get_or_init(|| {
            let path = std::env::var_os("SQUAD_REVIEW_FRAMES")?;
            let mut options = OpenOptions::new();
            options.create(true).append(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            options.open(path).ok().map(Mutex::new)
        });
        if let Some(file) = file
            && let Ok(mut file) = file.lock()
        {
            let _ = write_json_line(&mut *file, &frame_record(app, draws, elapsed));
        }
    }
    #[cfg(not(feature = "review-state"))]
    let _ = (app, draws, elapsed);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observation_is_one_write_and_preserves_the_json_line() {
        #[derive(Default)]
        struct Counted {
            writes: usize,
            bytes: Vec<u8>,
        }
        impl Write for Counted {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.writes += 1;
                self.bytes.extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let value = json!({"state":{"id":"reader.ready","selected":3,"help":null},"elapsed_ns":123,"input_origin":null});
        let mut output = Counted::default();
        write_json_line(&mut output, &value).unwrap();
        assert_eq!(
            output.writes, 1,
            "one observation must not issue a write per JSON token"
        );
        assert_eq!(output.bytes.iter().filter(|&&b| b == b'\n').count(), 1);
        assert_eq!(
            serde_json::from_slice::<Value>(&output.bytes).unwrap(),
            value
        );
    }
    #[test]
    fn completed_frames_keep_full_structural_state_without_material() {
        let caps =
            crate::fx::TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(80, 24))
                .unwrap();
        let mut app = App::new(caps);
        app.input.restore_submission("PRIVATE FRAME MATERIAL");
        app.composed.top = 27;
        let first = frame_record(&app, 3, std::time::Duration::from_micros(10));
        // The renderer settles a following transcript's viewport. Sampling
        // before this draw would mix a new surface with the old scroll row.
        app.guided.screen = None;
        app.session.transcript.follow = true;
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|frame| crate::ui::render(&mut app, frame, std::time::Duration::ZERO))
            .unwrap();
        assert_eq!(app.composed.top, 0);
        let next = frame_record(&app, 4, std::time::Duration::from_micros(11));
        assert_eq!(first["structural_state"]["transcript_top"], 27);
        assert_eq!(next["structural_state"], snapshot(&app));
        assert_eq!(next["state"], snapshot(&app)["id"]);
        assert_eq!(next["draw"], 4);
        assert!(!next.to_string().contains("PRIVATE"));
    }

    #[test]
    fn structural_payload_does_not_copy_material() {
        let caps =
            crate::fx::TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(80, 24))
                .unwrap();
        let mut app = App::new(caps);
        app.guided.screen = Some(Screen::Participants(
            crate::guided::Door::Build,
            "$tournament".into(),
            "PRIVATE SENTINEL".into(),
        ));
        app.notice = Some("PRIVATE NOTICE".into());
        let mut help = crate::widgets::help::HelpState::new(crate::help::HelpContext::Composer);
        help.filter = "PRIVATE FILTER".into();
        app.help = Some(help);
        let encoded = snapshot(&app).to_string();
        assert!(!encoded.contains("PRIVATE"));
        assert!(encoded.contains("wizard.participants"));
        assert_eq!(snapshot(&app)["help"]["filter_length"], 14);
    }
}
