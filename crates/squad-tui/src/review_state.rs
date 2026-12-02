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
    let (mut id, mode) = match &app.guided.screen {
        Some(Screen::Start) => ("wizard.start", None),
        Some(Screen::Modes(_)) => ("wizard.modes", None),
        Some(Screen::Input(_, mode)) => ("wizard.input", Some(mode.as_str())),
        Some(Screen::Participants(_, mode, _)) => ("wizard.participants", Some(mode.as_str())),
        Some(Screen::Offer) => ("wizard.expert_offer", None),
        None if app.now_what.reading => ("reader.ready", None),
        None if app.now_what.confirmation.is_some() => ("decision.admission", None),
        None if !app.session.snapshot.preflights.is_empty() => ("cost.confirmation", None),
        None if app.now_what.menu.is_some() => ("decision.ready", None),
        None if app.session.active_contest() => ("contest.running", None),
        None if app.session.last_error.is_some() => ("failure.ready", None),
        None => ("room.ready", None),
    };
    if app.quit_confirmation {
        id = "quit.confirmation";
    }
    let help = app.help.as_ref().map(|h| {
        json!({
            "topic": crate::help::topic(h.display_context()).id,
            "origin": crate::help::topic(h.opened_from()).id, "index": h.index_open,
            "filtering": h.filtering, "globals": h.globals,
            "selected": h.selected, "scroll": h.scroll,
            "filter_length": h.filter.chars().count()
        })
    });
    let action = app
        .now_what
        .menu
        .as_ref()
        .and_then(|m| m.options.get(m.selected))
        .map(|o| o.action);
    json!({"schema":1,"id":id,"surface":surface(app),"mode":mode,
        "selected":app.guided.selected,"action":action,"help":help,
        "quit":app.quit,"error":app.session.last_error.is_some(),
        "saving":app.now_what.saving,"save_failed":app.now_what.retry_save.is_some(),
        "outcome":app.now_what.result.as_ref().map(|r|r.status.label())})
}

struct Channel {
    file: std::fs::File,
    clock: Instant,
    previous: Value,
}
static CHANNEL: OnceLock<Option<Mutex<Channel>>> = OnceLock::new();

pub fn observe(app: &App, input_origin: Option<&'static str>) {
    publish(snapshot(app), input_origin);
    if std::env::var_os("SQUAD_REVIEW_FAULT").as_deref() == Some(std::ffi::OsStr::new("after-init"))
    {
        panic!("synthetic review fault after terminal initialization");
    }
}

pub fn setup(id: &'static str, selected: usize, problem: bool, help: bool) {
    publish(
        json!({"schema":1,"id":id,"selected":selected,"problem":problem,"help_open":help,"surface":"setup"}),
        None,
    );
}

fn publish(state: Value, input_origin: Option<&'static str>) {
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
    let _ = writeln!(channel.file, "{record}");
}

#[cfg(test)]
mod tests {
    use super::*;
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
