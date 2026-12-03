//! Decide an invalid first-run save destination before any provider check.
use super::*;
use squad_tui::widgets::menu::{Choice, Menu, OptionRow};

#[derive(Clone)]
enum DestinationAction {
    Session,
    File,
    Exit,
}

fn unavailable(path: &Path) -> bool {
    path == Path::new("/dev/null")
        || path == Path::new("NUL")
        || match std::fs::metadata(path) {
            Ok(metadata) => !metadata.is_file() || metadata.permissions().readonly(),
            Err(error) => error.kind() != io::ErrorKind::NotFound,
        }
}

/// A null input file deliberately isolates the room. Never silently replace it
/// with an installation-wide credential file. Existing session repair already
/// has an authorized in-memory credential and nonsecret native roster.
pub(super) async fn choose(
    original: PathBuf,
    options: &LoadOptions,
    reuse_session: bool,
    terminal: &mut Terminal<squad_tui::terminal::FrameBackend<squad_tui::terminal::TerminalOutput>>,
    guard: &mut squad_tui::terminal::TerminalGuard,
    pending: &mut std::collections::VecDeque<Event>,
) -> Result<Option<(PathBuf, bool)>, String> {
    if session_only_destination(&original, reuse_session) {
        return Ok(Some((original, true)));
    }
    if !unavailable(&original) {
        return Ok(Some((original, false)));
    }
    let row = |key, label: &str, description: &str, action| OptionRow {
        key,
        label: label.into(),
        description: description.into(),
        compact_label: None,
        price: None,
        action,
    };
    let mut menu = Menu::new(
        vec![
            "Choose where to keep setup".into(),
            format!(
                "{} cannot save a private key and roster.",
                squad_tui::startup::path_line(&original, 72)
            ),
            "No model checks have started. Choose a destination before scanning.".into(),
        ],
        vec![
            row(
                's',
                "Continue for this session only",
                "Keep the key in memory; save only nonsecret model IDs in this session. Supply the key again after exit.",
                DestinationAction::Session,
            ),
            row(
                'p',
                "Choose a writable settings file",
                "Type an explicit path; the key is saved privately only after model selection.",
                DestinationAction::File,
            ),
            row(
                'q',
                "Exit setup",
                "Keep all existing files unchanged; no model scan starts.",
                DestinationAction::Exit,
            ),
        ],
        2,
    );
    menu.selected = 0;
    menu.hint =
        "↑/↓ choose · Enter select · s session only · p file path · Esc/q exit · F1/? help".into();
    let mut file = String::new();
    let mut editing = false;
    let mut problem = String::new();
    let mut help: Option<squad_tui::widgets::help::HelpState> = None;
    loop {
        let theme = setup_theme(guard.capabilities().background);
        squad_tui::review_state::observe_setup(
            "setup.destination",
            help.as_ref(),
            menu.selected,
            file.chars().count(),
            !problem.is_empty(),
            &[],
        );
        terminal.draw(|frame| {
            if editing {
                let area=squad_tui::wizard::frame(&theme,frame.area(),frame.buffer_mut(),"Choose a writable settings file",&[("Enter","Use path"),("Esc","Destination choices"),("F1","Help"),("Ctrl+C","Exit")]);
                Paragraph::new(format!("Type an absolute path or a path relative to this directory.\nNo model checks start until the destination is accepted.\n\n> {}\n\n{}\n\nEnter: use this path · Esc: destination choices · Ctrl+C: exit",squad_tui::markdown::sanitize(&file),problem)).style(theme.chrome()).wrap(Wrap{trim:false}).render(area,frame.buffer_mut());
            } else {menu.render(frame.area(),frame.buffer_mut(),&theme,false);}
            if let Some(help)=&help {squad_tui::widgets::help::render_themed(help,frame.area(),frame.buffer_mut(),&theme);}
        }).map_err(|_|"Cannot draw setup choices.")?;
        let event = next_event(guard, pending)
            .await
            .map_err(|_| "Cannot read setup choices.")?;
        if let Some(open) = &mut help {
            match event {
                Event::Paste(text) => open.paste(&text),
                Event::Key(key) => {
                    if open.key(&key) {
                        help = None;
                    }
                }
                _ => {}
            }
            continue;
        }
        if interrupted(&event) {
            return Ok(None);
        }
        match event {
            Event::Paste(text) if editing => file.extend(text.chars().filter(|c| !c.is_control())),
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                if key.code == KeyCode::F(1) || (!editing && key.code == KeyCode::Char('?')) {
                    let mut open = squad_tui::widgets::help::HelpState::read_only(if editing {
                        squad_tui::help::HelpContext::ExportPath
                    } else {
                        squad_tui::help::HelpContext::WizardKey
                    });
                    open.set_origin_notice(format!("Choose where to keep setup. Currently selected: {}. Session only keeps the credential in memory and retains nonsecret model IDs; it does not save a credential file. Choose a writable settings file opens a path editor, then normal model and cost choices. Exit keeps existing files unchanged. Enter chooses the highlighted row; Esc/q exits this decision. In the path editor, Enter accepts a regular file path and Esc returns here. No provider checks or saving happen while help is open. Esc closes help first.",if editing {"the explicit path editor"}else{&menu.options[menu.selected].label}));
                    help = Some(open);
                    continue;
                }
                if editing {
                    match key.code {
                        KeyCode::Esc => {
                            editing = false;
                            problem.clear();
                        }
                        KeyCode::Backspace => {
                            file.pop();
                        }
                        KeyCode::Enter => {
                            let candidate = PathBuf::from(file.trim());
                            let candidate = if candidate.is_absolute() {
                                candidate
                            } else {
                                options.working_dir.join(candidate)
                            };
                            if file.trim().is_empty() || unavailable(&candidate) {
                                problem="Choose a regular writable file path, or Esc for session-only and Exit choices.".into();
                            } else {
                                return Ok(Some((candidate, false)));
                            }
                        }
                        KeyCode::Char(character)
                            if !key
                                .modifiers
                                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                        {
                            file.push(character)
                        }
                        _ => {}
                    }
                } else if let Choice::Selected(action) = menu.key(key) {
                    match action {
                        DestinationAction::Session => return Ok(Some((original, true))),
                        DestinationAction::File => {
                            editing = true;
                            problem.clear();
                        }
                        DestinationAction::Exit => return Ok(None),
                    }
                }
            }
            _ => {}
        }
    }
}
