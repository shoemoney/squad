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

#[cfg(test)]
thread_local! { static SNAPSHOTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
pub fn snapshot(app: &App) -> Value {
    #[cfg(test)]
    SNAPSHOTS.with(|n| n.set(n.get() + 1));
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
            Some(Screen::Input(_, mode)) => ("wizard.input", closed_mode(mode)),
            Some(Screen::Participants(_, mode, _)) => ("wizard.participants", closed_mode(mode)),
            Some(Screen::Offer) => ("wizard.expert_offer", None),
            None if app.now_what.reading => ("reader.ready", None),
            None if app.now_what.confirmation.is_some() => ("decision.admission", None),
            None if app.cost_review().is_some_and(|plan| match plan {
                squad_protocol::PendingPreflight::Debate(plan) => plan.confirmation_required,
                squad_protocol::PendingPreflight::Contest(plan) => plan.confirmation_required,
            }) =>
            {
                ("cost.confirmation", None)
            }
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
            let (id, index) = match &entry.effect {
                crate::palette::Effect::Key(index) => ("binding", Some(*index)),
                crate::palette::Effect::Sessions => ("sessions", None),
                crate::palette::Effect::Theme => ("theme", None),
                crate::palette::Effect::Local(_) => ("local-command", None),
                crate::palette::Effect::Insert(_) => ("insert", None),
                crate::palette::Effect::Topic(_) => ("help-topic", None),
            };
            json!({"id":id,"binding_index":index,"key":entry.key,
                "reason":entry.unavailable.as_ref().map(|_| "unavailable"),
                "unavailable":entry.unavailable.is_some(),"effect":entry.effect.label()})
        });
    json!({"schema":1,"id":id,"surface":surface(app),"mode":mode,
        "selected":app.guided.selected,"action":action,"help":help,
        "input_length":app.input.text().chars().count(), "cursor":app.input.cursor(), "awaiting_ack":app.awaiting_ack,"pending_human":crate::help::pending_human(app).is_some(),"pending_pick":app.session.pick.is_some(),"patch_running":crate::help::patch_running(app),"focus_input":app.focus_input, "completion_open":app.completion_open,"completion_selected":app.completion.selected, "message_focus":app.msg_focus.map(|id| id.to_string().bytes().fold(0xcbf29ce484222325u64, |n,b| (n ^ u64::from(b)).wrapping_mul(0x100000001b3))),"action_menu":app.action_menu, "search_current":app.search.current,"search_matches":app.search.matches.len(), "transcript_follow":app.session.transcript.follow,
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

fn closed_mode(mode: &str) -> Option<&'static str> {
    match mode.trim_start_matches('$') {
        "tournament" => Some("$tournament"),
        "forge" => Some("$forge"),
        "debate" => Some("$debate"),
        "decide" => Some("$decide"),
        "forecast" => Some("$forecast"),
        "bass_ackwards_prd" => Some("$bass_ackwards_prd"),
        "negotiate" => Some("$negotiate"),
        "rank" => Some("$rank"),
        "survey" => Some("$survey"),
        "census" => Some("$census"),
        "blow_it_up" => Some("$blow_it_up"),
        "negative_nancy" => Some("$negative_nancy"),
        "grill" => Some("$grill"),
        "debug" => Some("$debug"),
        "trace" => Some("$trace"),
        "probe" => Some("$probe"),
        "crosscheck" => Some("$crosscheck"),
        "readback" => Some("$readback"),
        "tune" => Some("$tune"),
        _ => None,
    }
}

const LIMIT: usize = 16 * 1024 * 1024;
struct Channel {
    sender: std::sync::mpsc::SyncSender<Vec<u8>>,
    active: std::sync::Arc<std::sync::atomic::AtomicBool>,
    clock: Instant,
    previous: Mutex<Value>,
}
static CHANNEL: OnceLock<Option<Channel>> = OnceLock::new();
static FRAMES: OnceLock<Option<Channel>> = OnceLock::new();

fn open_channel(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::other("journal is not a regular file"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(file)
}
fn write_bounded(
    writer: &mut impl Write,
    written: &mut usize,
    bytes: &[u8],
) -> std::io::Result<()> {
    if bytes.len() > LIMIT.saturating_sub(*written) {
        return Err(std::io::Error::other("size limit"));
    }
    writer.write_all(bytes)?;
    *written += bytes.len();
    Ok(())
}
fn stop(active: &std::sync::atomic::AtomicBool, reason: &str) {
    if active.swap(false, std::sync::atomic::Ordering::Relaxed) {
        eprintln!("Squad structural journal disabled: {reason}.");
    }
}
fn channel(variable: &str, slot: &'static OnceLock<Option<Channel>>) -> Option<&'static Channel> {
    slot.get_or_init(|| {
        if !cfg!(feature = "review-state") { return None; }
        let path = std::env::var_os(variable)?;
        let mut file = match open_channel(std::path::Path::new(&path)) {
            Ok(file) => file,
            Err(_) => { eprintln!("Squad structural journal disabled: cannot create a new private regular file ({variable})."); return None; }
        };
        let (sender, receiver) = std::sync::mpsc::sync_channel::<Vec<u8>>(64);
        let active = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        let worker_active = active.clone();
        let spawn = std::thread::Builder::new().name("squad-journal".into()).spawn(move || {
            let mut written = 0;
            while let Ok(bytes) = receiver.recv() {
                if !worker_active.load(std::sync::atomic::Ordering::Relaxed) { break; }
                if bytes.len() > LIMIT - written { stop(&worker_active, "16 MiB limit reached"); break; }
                if write_bounded(&mut file,&mut written,&bytes).is_err() { stop(&worker_active, "write failed"); break; }
            }
        });
        if spawn.is_err() { stop(&active, "writer unavailable"); return None; }
        Some(Channel { sender, active, clock: Instant::now(), previous: Mutex::new(Value::Null) })
    }).as_ref().filter(|c| c.active.load(std::sync::atomic::Ordering::Relaxed))
}
/// Initialize before entering terminal mode; failures name only the fixed variable.
pub fn initialize() {
    let _ = channel("SQUAD_REVIEW_STATE", &CHANNEL);
    let _ = channel("SQUAD_REVIEW_FRAMES", &FRAMES);
}
pub fn enabled() -> bool {
    channel("SQUAD_REVIEW_STATE", &CHANNEL).is_some()
}
fn send(channel: &Channel, value: &Value) {
    let Ok(mut bytes) = serde_json::to_vec(value) else {
        stop(&channel.active, "serialization failed");
        return;
    };
    bytes.push(b'\n');
    if channel.sender.try_send(bytes).is_err() {
        stop(&channel.active, "writer queue full or disconnected");
    }
}
pub fn observe(app: &App, input_origin: Option<&'static str>) {
    #[cfg(feature = "review-faults")]
    if std::env::var_os("SQUAD_REVIEW_FAULT").as_deref() == Some(std::ffi::OsStr::new("after-init"))
    {
        panic!("synthetic review fault after terminal initialization");
    }
    let Some(channel) = channel("SQUAD_REVIEW_STATE", &CHANNEL) else {
        return;
    };
    let state = snapshot(app);
    let Ok(mut previous) = channel.previous.try_lock() else {
        return;
    };
    if state == *previous && input_origin.is_none() {
        return;
    }
    *previous = state.clone();
    send(
        channel,
        &json!({"process_id":std::process::id(),"elapsed_ns":channel.clock.elapsed().as_nanos(),"state":state,"input_origin":input_origin}),
    );
}
pub fn observe_setup(
    id: &'static str,
    help: Option<&crate::widgets::help::HelpState>,
    selected: usize,
    _input_length: usize,
    problem: bool,
    checked: &[bool],
) {
    let Some(channel) = channel("SQUAD_REVIEW_STATE", &CHANNEL) else {
        return;
    };
    send(
        channel,
        &json!({"process_id":std::process::id(),"elapsed_ns":channel.clock.elapsed().as_nanos(),"input_origin":null,
        "state":{"schema":1,"id":id,"selected":selected,"checked":checked,"help":help_snapshot(help),"problem":problem,"help_open":help.is_some(),"surface":"setup"}}),
    );
}
pub fn setup(id: &'static str, selected: usize, problem: bool, help: bool) {
    let Some(channel) = channel("SQUAD_REVIEW_STATE", &CHANNEL) else {
        return;
    };
    send(
        channel,
        &json!({"state":{"schema":1,"id":id,"selected":selected,"problem":problem,"help_open":help,"surface":"setup"}}),
    );
}
#[cfg(test)]
fn write_json_line(writer: &mut impl Write, value: &Value) -> std::io::Result<()> {
    let mut bytes = serde_json::to_vec(value).map_err(std::io::Error::other)?;
    bytes.push(b'\n');
    writer.write_all(&bytes)
}
fn frame_record(app: &App, draws: u64, elapsed: std::time::Duration) -> Value {
    let state = snapshot(app);
    json!({"draw":draws,"elapsed_us":elapsed.as_micros(),"state":state["id"],"structural_state":state})
}
pub fn frame(app: &App, draws: u64, elapsed: std::time::Duration) {
    let Some(channel) = channel("SQUAD_REVIEW_FRAMES", &FRAMES) else {
        return;
    };
    send(channel, &frame_record(app, draws, elapsed));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> App {
        App::new(
            crate::fx::TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(80, 24))
                .unwrap(),
        )
    }
    #[test]
    fn auto_confirmed_preflight_is_not_a_confirmation_screen() {
        use squad_protocol::*;
        let mut app = app();
        let mut plan = ContestPreflight {
            contest_id: ContestId::new(),
            kind: ContestKind::Decide,
            plan_id: PlanId::new(),
            expires_at: "2099-01-01T00:00:00Z".parse().unwrap(),
            estimate: DebateEstimate {
                estimated_usd: 0.0,
                reserved_usd: 0.0,
                remaining_usd: 10.0,
                model_calls: 3,
            },
            participants: vec!["a".parse().unwrap()],
            confirmation_required: false,
            warning: None,
            settings: json!({}),
        };
        app.session.snapshot.preflights = vec![PendingPreflight::Contest(plan.clone())];
        assert_eq!(snapshot(&app)["id"], "room.ready");
        plan.confirmation_required = true;
        app.session.snapshot.preflights = vec![PendingPreflight::Contest(plan)];
        assert_eq!(snapshot(&app)["id"], "cost.confirmation");
    }
    #[test]
    fn disabled_observers_do_not_build_snapshots() {
        let app = app();
        if !enabled() && channel("SQUAD_REVIEW_FRAMES", &FRAMES).is_none() {
            let before = SNAPSHOTS.with(|n| n.get());
            for _ in 0..100 {
                observe(&app, None);
                frame(&app, 1, std::time::Duration::ZERO);
            }
            assert_eq!(SNAPSHOTS.with(|n| n.get()), before);
        } else {
            panic!("privacy test must run without journal variables");
        }
    }
    #[test]
    fn budgets_and_failed_writers_stop_without_extra_output() {
        let mut out = Vec::new();
        let mut written = LIMIT - 2;
        write_bounded(&mut out, &mut written, b"12").unwrap();
        assert!(write_bounded(&mut out, &mut written, b"3").is_err());
        assert_eq!(out, b"12");
        struct Failed;
        impl Write for Failed {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("full"))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        assert!(write_bounded(&mut Failed, &mut 0, b"record").is_err());
        let active = std::sync::atomic::AtomicBool::new(true);
        stop(&active, "test failure");
        assert!(!active.load(std::sync::atomic::Ordering::Relaxed));
    }
    #[test]
    fn files_are_new_regular_private_and_never_follow_links() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("journal");
        let file = open_channel(&path).unwrap();
        assert!(file.metadata().unwrap().is_file());
        assert!(open_channel(&path).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::fs::{PermissionsExt, symlink};
            assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600);
            let link = root.path().join("link");
            symlink(&path, &link).unwrap();
            assert!(open_channel(&link).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), b"");
        }
    }
    #[test]
    fn all_content_fields_are_excluded_from_both_records() {
        let sentinels = [
            "zQ7vN2xK8mP4",
            "yR9wL3aB6cD5",
            "xS8kJ4fH2gV7",
            "wT6nM9pQ3rZ1",
            "vU5bC7dE8fG2",
        ];
        let mut app = app();
        let material = sentinels.join(" ");
        app.input.restore_submission(&material);
        app.search.query = material.clone();
        app.notice = Some(material.clone());
        app.palette = Some(crate::palette::Palette {
            query: String::new(),
            selected: 0,
            entries: vec![crate::palette::Entry {
                title: material.clone(),
                description: material.clone(),
                key: "Enter",
                effect: crate::palette::Effect::Local(material.clone()),
                unavailable: Some(material.clone()),
            }],
            notice: Some(material.clone()),
        });
        let mut help = crate::widgets::help::HelpState::new(crate::help::HelpContext::Composer);
        help.filter = material.clone();
        app.help = Some(help);
        for screen in [
            Some(Screen::Input(crate::guided::Door::Build, material.clone())),
            Some(Screen::Participants(
                crate::guided::Door::Build,
                material.clone(),
                material.clone(),
            )),
            None,
        ] {
            app.guided.screen = screen;
            let records = [
                snapshot(&app),
                frame_record(&app, 1, std::time::Duration::ZERO),
            ];
            for record in records {
                let text = record.to_string();
                for secret in sentinels {
                    for chunk in secret.as_bytes().windows(6) {
                        assert!(!text.contains(std::str::from_utf8(chunk).unwrap()));
                    }
                }
                assert!(record.pointer("/mode").is_none_or(Value::is_null));
            }
        }
    }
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
