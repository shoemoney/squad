//! Decide an invalid first-run save destination before any provider check.
use super::*;
use squad_tui::widgets::menu::{Choice, Menu, OptionRow};

#[derive(Clone)]
pub(super) enum DestinationAction {
    Session,
    File,
    Exit,
}

fn destination_reason(error: &io::Error) -> String {
    match error.kind() {
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem =>
            "The settings directory is read-only or not writable. Choose another file or continue session-only.".into(),
        io::ErrorKind::NotADirectory =>
            "The parent path is not a directory. Choose another file or continue session-only.".into(),
        _=>"Cannot create and atomically replace a private write-check file in the settings directory. Choose another file or continue session-only.".into(),
    }
}

/// Only disposable files belong to this guard. Never add the real destination
/// or a path whose exclusive creation failed, including a collision/symlink.
#[derive(Default)]
struct PrivateChecks(Vec<PathBuf>);
impl PrivateChecks {
    fn cleanup(&mut self) -> io::Result<()> {
        let mut result = Ok(());
        for path in std::mem::take(&mut self.0) {
            if let Err(error) = std::fs::remove_file(&path)
                && error.kind() != io::ErrorKind::NotFound
            {
                self.0.push(path);
                if result.is_ok() {
                    result = Err(error);
                }
            }
        }
        result
    }
    fn create(&mut self, path: &Path) -> io::Result<std::fs::File> {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options
                .mode(0o600)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        let file = options.open(path)?;
        self.0.push(path.to_path_buf());
        Ok(file)
    }
}
impl Drop for PrivateChecks {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}

fn probe_parent_with(
    parent: &Path,
    rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    let id = uuid::Uuid::new_v4();
    let first = parent.join(format!(".squad-setup-check-{id}-from"));
    let second = parent.join(format!(".squad-setup-check-{id}-to"));
    let mut checks = PrivateChecks::default();
    let result = (|| {
        let mut file = checks.create(&first)?;
        file.write_all(b"Squad private destination check\n")?;
        file.sync_all()?;
        drop(file);
        let mut replacement = checks.create(&second)?;
        replacement.write_all(b"Squad atomic replacement check\n")?;
        replacement.sync_all()?;
        drop(replacement);
        rename(&first, &second)
    })();
    // Attempt every owned cleanup even when the operation already failed.
    // Drop retries failed cleanup without touching unrelated existing paths.
    let cleanup = checks.cleanup();
    result.and(cleanup)
}

fn existing_file_readable(path: &Path, metadata: &std::fs::Metadata) -> Result<(), String> {
    let refusal = || {
        "The existing settings file cannot be read to preserve its current settings. Choose another file or continue session-only.".to_owned()
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o444 == 0 {
            return Err(refusal());
        }
    }
    #[cfg(not(unix))]
    let _ = metadata;
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let file = options.open(path).map_err(|_| refusal())?;
    if !file.metadata().map_err(|_| refusal())?.is_file() {
        return Err(refusal());
    }
    Ok(())
}

pub(super) fn prepare_destination(path: &Path) -> Result<(), String> {
    if path == Path::new("/dev/null") || path == Path::new("NUL") {
        return Err("This input file cannot store private settings. Choose another file or continue session-only.".into());
    }
    match std::fs::metadata(path) {
        Ok(metadata) if !metadata.is_file() => {
            return Err("Choose a regular settings file, or continue session-only.".into());
        }
        Ok(metadata) if metadata.permissions().readonly() => {
            return Err(
                "The settings file is read-only. Choose another file or continue session-only."
                    .into(),
            );
        }
        Ok(metadata) => {
            existing_file_readable(path, &metadata)?;
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(destination_reason(&error)),
    }
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut ancestor = parent;
    let mut missing = Vec::new();
    loop {
        match std::fs::metadata(ancestor) {
            Ok(metadata) if !metadata.is_dir()=>return Err("The parent path is not a directory. Choose another file or continue session-only.".into()),
            Ok(metadata) if metadata.permissions().readonly()=>return Err("The settings directory is read-only. Choose another file or continue session-only.".into()),
            Ok(_)=>break,
            Err(error) if error.kind()==io::ErrorKind::NotFound=>{
                missing.push(ancestor.to_path_buf());
                ancestor=ancestor.parent().filter(|ancestor|!ancestor.as_os_str().is_empty()).ok_or_else(||"Cannot prepare the settings parent directory. Choose another file or continue session-only.".to_owned())?;
            },
            Err(error)=>return Err(destination_reason(&error)),
        }
    }
    // Never invoke a permission-setting helper on an existing directory.
    // Each missing component is created once, privately; existing ancestors
    // and directories created concurrently retain their original permissions.
    for directory in missing.iter().rev() {
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(directory) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(destination_reason(&error)),
        }
        let metadata = std::fs::metadata(directory).map_err(|error| destination_reason(&error))?;
        if !metadata.is_dir() {
            return Err(
                "The parent path is not a directory. Choose another file or continue session-only."
                    .into(),
            );
        }
        if metadata.permissions().readonly() {
            return Err("The settings directory is read-only. Choose another file or continue session-only.".into());
        }
    }
    let metadata = std::fs::metadata(parent).map_err(|error| destination_reason(&error))?;
    if !metadata.is_dir() {
        return Err(
            "The parent path is not a directory. Choose another file or continue session-only."
                .into(),
        );
    }
    if metadata.permissions().readonly() {
        return Err(
            "The settings directory is read-only. Choose another file or continue session-only."
                .into(),
        );
    }
    probe_parent_with(parent, |from, to| std::fs::rename(from, to))
        .map_err(|error| destination_reason(&error))
}

#[cfg(test)]
fn unavailable(path: &Path) -> bool {
    prepare_destination(path).is_err()
}

fn destination_title(path: &Path, reason: &str) -> Vec<String> {
    vec!["Choose where to keep setup".into(),format!("{} cannot save a private key and roster.",squad_tui::startup::path_line(path,72)),reason.into(),"Choose a destination before any further provider checks. No model scan starts until this is resolved.".into(), squad_protocol::public_failure::UNKNOWN_CHARGE.into()]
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
    let reason = match prepare_destination(&original) {
        Ok(()) => return Ok(Some((original, false))),
        Err(reason) => reason,
    };
    choose_after_failure(original, reason, options, terminal, guard, pending).await
}

/// Reopen the same explicit destination choices after a late persistence failure.
pub(super) async fn choose_after_failure(
    original: PathBuf,
    reason: String,
    options: &LoadOptions,
    terminal: &mut Terminal<squad_tui::terminal::FrameBackend<squad_tui::terminal::TerminalOutput>>,
    guard: &mut squad_tui::terminal::TerminalGuard,
    pending: &mut std::collections::VecDeque<Event>,
) -> Result<Option<(PathBuf, bool)>, String> {
    let mut menu = destination_menu(&original, &reason);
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
                let area=squad_tui::wizard::frame(&theme,frame.area(),frame.buffer_mut(),"Choose a writable settings file (Recommended)",&[("Enter","Use path"),("Esc","Destination choices"),("F1","Help"),("Ctrl+C","Exit")]);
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
                Event::Key(key) if open.key(&key) => {
                    help = None;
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
                    open.set_origin_notice(format!("{} Currently selected: {}. Session only keeps the credential in memory and retains nonsecret model IDs; it does not save a credential file. Choose a writable settings file opens a path editor, then normal model and cost choices. Exit keeps existing files unchanged. Enter chooses the highlighted row; Esc/q exits this decision. In the path editor, Enter accepts a regular file path and Esc returns here. No provider checks or saving happen while help is open. Esc closes help first.",menu.title.join("\n"),if editing {"the explicit path editor"}else{&menu.options[menu.selected].label}));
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
                            let result = if file.trim().is_empty() {
                                Err("The settings file path is empty. Choose a file or continue session-only.".into())
                            } else {
                                prepare_destination(&candidate)
                            };
                            match result {
                                Ok(()) => return Ok(Some((candidate, false))),
                                Err(reason) => {
                                    menu.title = destination_title(&candidate, &reason);
                                    menu.selected = 0;
                                    menu.recommended = Some(0);
                                    problem = reason;
                                    editing = false;
                                }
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
                        DestinationAction::Session => {
                            return Ok(Some((
                                PathBuf::from(if cfg!(windows) { "NUL" } else { "/dev/null" }),
                                true,
                            )));
                        }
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

#[cfg(test)]
mod parent_preflight_tests {
    use super::*;
    #[test]
    fn missing_parent_is_prepared_privately_before_a_destination_is_accepted() {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("new/private/parent");
        let target = parent.join("settings.conf");
        assert!(!unavailable(&target));
        assert!(
            parent.is_dir(),
            "a missing settings parent must be prepared and proved before provider checks"
        );
        assert_eq!(
            std::fs::read_dir(&parent).unwrap().count(),
            0,
            "private create/rename probes must leave no scratch files"
        );
        assert!(
            !target.exists(),
            "preflight must never create the actual settings file"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for created in [
                root.path().join("new"),
                root.path().join("new/private"),
                parent.clone(),
            ] {
                assert_eq!(
                    std::fs::metadata(created).unwrap().permissions().mode() & 0o777,
                    0o700,
                    "every newly created parent must be private"
                );
            }
        }
    }
    #[cfg(unix)]
    #[test]
    fn missing_destination_rejects_readonly_parent_even_for_privileged_processes() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("readonly");
        std::fs::create_dir(&parent).unwrap();
        std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o555)).unwrap();
        let direct = unavailable(&parent.join("settings.conf"));
        let missing = unavailable(&parent.join("missing/child/settings.conf"));
        std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(
            direct,
            "readonly parent permission bits are an explicit refusal, including under privileged CI"
        );
        assert!(
            missing,
            "nonexistent children cannot bypass the readonly nearest existing ancestor"
        );
        assert_eq!(std::fs::read_dir(&parent).unwrap().count(), 0);
    }
    #[cfg(unix)]
    #[test]
    fn existing_parent_permissions_are_preserved_by_the_probe() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("existing-parent");
        std::fs::create_dir(&parent).unwrap();
        std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o755)).unwrap();
        let before = std::fs::metadata(&parent).unwrap().permissions();
        assert!(!unavailable(&parent.join("settings.conf")));
        assert_eq!(
            std::fs::metadata(&parent).unwrap().permissions(),
            before,
            "a writable existing parent must never be chmodded while checking a setup destination"
        );
        assert_eq!(std::fs::read_dir(&parent).unwrap().count(), 0);
    }
    #[cfg(unix)]
    #[test]
    fn unreadable_existing_file_is_rejected_without_touching_its_contents() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("existing.conf");
        std::fs::write(&target, b"synthetic settings to preserve").unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o200)).unwrap();
        let before = std::fs::metadata(&target).unwrap();
        let rejected = unavailable(&target);
        let after = std::fs::metadata(&target).unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).unwrap();
        assert!(
            rejected,
            "a later read/preserve operation must be possible before any model check, including under privileged CI"
        );
        assert_eq!(before.modified().unwrap(), after.modified().unwrap());
        assert_eq!(before.permissions(), after.permissions());
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"synthetic settings to preserve"
        );
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    }
    #[test]
    fn destination_parent_file_is_not_changed_or_accepted() {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("parent-file");
        std::fs::write(&parent, b"unrelated synthetic contents").unwrap();
        let before = std::fs::metadata(&parent).unwrap();
        assert!(unavailable(&parent.join("settings.conf")));
        assert_eq!(
            std::fs::metadata(&parent).unwrap().modified().unwrap(),
            before.modified().unwrap()
        );
        assert_eq!(
            std::fs::read(&parent).unwrap(),
            b"unrelated synthetic contents"
        );
    }
    #[test]
    fn destination_probe_preserves_existing_file_contents_and_metadata() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("existing.conf");
        std::fs::write(&target, b"synthetic configuration content\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        let before = std::fs::metadata(&target).unwrap();
        assert!(!unavailable(&target));
        let after = std::fs::metadata(&target).unwrap();
        assert_eq!(before.modified().unwrap(), after.modified().unwrap());
        assert_eq!(before.len(), after.len());
        assert_eq!(before.permissions(), after.permissions());
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(
                (before.ino(), before.atime(), before.atime_nsec()),
                (after.ino(), after.atime(), after.atime_nsec())
            );
        }
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"synthetic configuration content\n"
        );
        assert_eq!(
            std::fs::read_dir(root.path()).unwrap().count(),
            1,
            "all probe scratch files must be removed"
        );
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn pseudo_filesystem_destination_is_refused_before_provider_checks() {
        for root in ["/sys", "/proc"] {
            let target =
                Path::new(root).join(format!("squad-first-run-{}.conf", uuid::Uuid::new_v4()));
            assert!(
                unavailable(&target),
                "a nonexistent leaf on a pseudo filesystem is not evidence of writable settings"
            );
            assert!(!target.exists());
        }
    }
}

#[cfg(test)]
mod atomic_parent_probe_tests {
    use super::*;
    fn exercise(fail: bool) {
        let root = tempfile::tempdir().unwrap();
        let observed = std::cell::Cell::new(false);
        let result = probe_parent_with(root.path(), |from, to| {
            observed.set(true);
            assert_eq!(from.parent(), Some(root.path()));
            assert_eq!(to.parent(), Some(root.path()));
            assert_ne!(from, to);
            assert!(from.is_file() && to.is_file());
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                for path in [from, to] {
                    assert_eq!(
                        std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
                        0o600
                    );
                }
            }
            if fail {
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "synthetic rename refusal",
                ))
            } else {
                std::fs::rename(from, to)
            }
        });
        assert!(
            observed.get(),
            "the probe must exercise replacement, not only creation"
        );
        assert_eq!(result.is_err(), fail);
        assert_eq!(
            std::fs::read_dir(root.path()).unwrap().count(),
            0,
            "success and failure must clean every owned scratch path"
        );
    }
    #[test]
    fn private_parent_probe_checks_atomic_replace_and_cleans_success() {
        exercise(false);
    }
    #[test]
    fn private_parent_probe_cleans_both_files_after_rename_failure() {
        exercise(true);
    }
}

pub(super) fn destination_menu(original: &Path, reason: &str) -> Menu<DestinationAction> {
    let row = |key, label: &str, description: &str, action| OptionRow {
        key,
        label: label.into(),
        description: description.into(),
        compact_label: None,
        price: None,
        action,
    };
    let mut menu = Menu::new(
        destination_title(original, reason),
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
                "Type an explicit writable path. Nothing is saved until you choose to save.",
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
    menu.recommended = Some(0);
    menu.hint =
        "↑/↓ choose · Enter select · s session only · p file path · Esc/q exit · F1/? help".into();
    menu
}

#[cfg(test)]
mod viewport_tests {
    use super::*;
    #[test]
    fn unwritable_destination_full_frame() {
        let area = ratatui::layout::Rect::new(0, 0, 80, 24);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        destination_menu(
            Path::new("/read-only/settings"),
            "Settings directory is read-only.",
        )
        .render(area, &mut buffer, &setup_theme(None), false);
        let screen = buffer
            .content
            .chunks(80)
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(screen.contains("session only"));
        assert!(screen.contains("Esc/q exit"));
        insta::assert_snapshot!("destination_repair_80x24", screen);
    }
}
