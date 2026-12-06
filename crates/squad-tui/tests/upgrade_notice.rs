use crossterm::event::KeyCode;
use ratatui::{buffer::Buffer, layout::Rect};
use squad_tui::upgrade_notice::{Action, Notice, Presentations, Screen};
fn legacy_fixture(root: &std::path::Path) -> std::path::PathBuf {
    let path = root.join("squad.db");
    let db = squad_store::open(&path).unwrap();
    // Build the real numbered version-27 catalog, without leaving version-28
    // tables behind by lowering user_version on a current database.
    let migrations =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../squad-store/migrations");
    let mut files = std::fs::read_dir(migrations)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    files.sort();
    for file in files {
        let name = file.file_name().unwrap().to_str().unwrap();
        if name.ends_with(".sql") && name[..4].parse::<i64>().unwrap() <= 27 {
            db.execute_batch(&std::fs::read_to_string(&file).unwrap())
                .unwrap();
        }
    }
    db.pragma_update(None, "user_version", 27).unwrap();
    drop(db);
    path
}
fn upgraded(root: &std::path::Path) -> squad_store::Store {
    squad_store::Store::open(legacy_fixture(root)).unwrap()
}
fn notice(store: &squad_store::Store) -> Option<Notice> {
    store.upgrade_notice().map(|text| Notice {
        text: text.into(),
        recovery_copy: store.recovery_copy().unwrap().to_owned(),
    })
}
fn render(screen: &Screen, w: u16, h: u16) -> String {
    let mut buffer = Buffer::empty(Rect::new(0, 0, w, h));
    screen.render(buffer.area, &mut buffer);
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn actual_upgrade_first_start_discloses_then_second_start_is_silent() {
    let dir = tempfile::tempdir().unwrap();
    let store = upgraded(dir.path());
    let n = notice(&store).unwrap();
    assert!(n.text.contains("version 27 to 28"));
    assert!(n.recovery_copy.is_file());
    let mut shown = Presentations::default();
    let mut screen = shown.take(Some(n.clone())).unwrap();
    assert!(render(&screen, 80, 24).contains("(recommended)"));
    assert_eq!(screen.key(KeyCode::Enter), Action::Continue);
    assert!(screen.confirm(|| {
        store
            .acknowledge_upgrade_notice()
            .map_err(|e| e.to_string())
    }));
    assert!(shown.take(Some(n)).is_none());
    store.close();
    drop(store);
    let reopened = squad_store::Store::open(dir.path().join("squad.db")).unwrap();
    assert!(Presentations::default().take(notice(&reopened)).is_none());
    reopened.close();
}
#[test]
fn choices_copy_exact_path_and_walkthrough_is_verbatim() {
    let store_dir = tempfile::tempdir().unwrap();
    let store = upgraded(store_dir.path());
    let n = notice(&store).unwrap();
    assert!(
        include_str!("../../../docs/data-compatibility.md")
            .contains(n.text.split_once("\n").unwrap().1)
    );
    let mut screen = Screen::new(n.clone());
    screen.key(KeyCode::Down);
    screen.key(KeyCode::Down);
    assert_eq!(screen.key(KeyCode::Enter), Action::Copy(n.recovery_copy));
    screen.key(KeyCode::Up);
    screen.key(KeyCode::Enter);
    assert!(render(&screen, 120, 36).contains("Close every Squad process"));
    screen.key(KeyCode::Esc);
    assert_eq!(screen.key(KeyCode::Esc), Action::Leave);
    store.close();
}
#[test]
fn snapshots_full_wrapped_path_recommended_text_and_rollback() {
    // The wrapped path is part of the snapshot, so its length and component layout must not depend on
    // the machine's TMPDIR (long CI paths, macOS /var/folders): root it at /tmp with a fixed-length name.
    let store_dir = tempfile::Builder::new()
        .prefix(".tmp")
        .rand_bytes(6)
        .tempdir_in("/tmp")
        .unwrap();
    let store = upgraded(store_dir.path());
    let n = notice(&store).unwrap();
    let first = n.text.split_once("\n").unwrap().1;
    let nested = store_dir.path().join("long-directory-name/".repeat(9));
    std::fs::create_dir_all(&nested).unwrap();
    let actual = nested.join("RECOVERY.db");
    std::fs::copy(&n.recovery_copy, &actual).unwrap();
    let path = actual.to_str().unwrap().to_owned();
    let normalize = |text: String| {
        // Same length as the real directory, so wrapping and box borders stay aligned in the snapshot.
        text.replace(store_dir.path().to_str().unwrap(), "/tmp/.tmpXXXXXX")
            .replace(actual.file_name().unwrap().to_str().unwrap(), "RECOVERY.db")
    };
    let n = Notice {
        text: format!(
            "Session upgraded from saved-data version 27 to 28. Recovery copy: {path:?}.\n{first}"
        ),
        recovery_copy: path.clone().into(),
    };
    for (w, h) in [(80, 24), (120, 36)] {
        let mut screen = Screen::new(n.clone());
        let text = render(&screen, w, h);
        assert!(text.contains("> selected 1. Continue (recommended)"));
        let plain = text
            .replace('│', "")
            .lines()
            .map(str::trim)
            .collect::<String>();
        let compact = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        assert!(compact(&plain).contains(&compact(&path)), "{text}");
        insta::assert_snapshot!(format!("upgrade_main_{w}x{h}"), normalize(text));
        screen.key(KeyCode::Down);
        screen.key(KeyCode::Enter);
        insta::assert_snapshot!(
            format!("upgrade_rollback_{w}x{h}"),
            normalize(render(&screen, w, h))
        );
    }
    store.close();
}

#[test]
fn taking_or_drawing_a_notice_does_not_acknowledge_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = upgraded(dir.path());
    let n = notice(&store).unwrap();
    let mut shown = Presentations::default();
    let screen = shown.take(Some(n.clone())).unwrap();
    let _ = render(&screen, 80, 24);
    assert!(
        shown.take(Some(n)).is_some(),
        "an unread notice must remain pending"
    );
    store.close();
}
#[test]
fn removed_copy_is_not_displayed_or_offered_for_copy() {
    let dir = tempfile::tempdir().unwrap();
    let store = upgraded(dir.path());
    let n = notice(&store).unwrap();
    std::fs::remove_file(&n.recovery_copy).unwrap();
    let mut screen = Screen::new(n.clone());
    let text = render(&screen, 120, 36);
    assert!(text.contains("Recovery copy is missing"));
    assert!(!text.contains(n.recovery_copy.file_name().unwrap().to_str().unwrap()));
    screen.key(KeyCode::Down);
    screen.key(KeyCode::Down);
    assert_eq!(screen.key(KeyCode::Enter), Action::Stay);
    store.close();
}
#[test]
fn upgrade_committed_before_first_frame_replays_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let store = upgraded(dir.path());
    store.close();
    drop(store);
    let reopened = squad_store::Store::open(dir.path().join("squad.db")).unwrap();
    assert!(
        notice(&reopened).is_some(),
        "upgrade committed but no person acted"
    );
    reopened.close();
}

#[test]
fn every_path_character_and_rollback_step_can_be_paged_at_both_sizes() {
    let dir = tempfile::tempdir().unwrap();
    let store = upgraded(dir.path());
    let n = notice(&store).unwrap();
    let mut target = dir.path().to_owned();
    for i in 0..7 {
        target.push(format!("part-{i}-{}", "\u{1}".repeat(100)));
    }
    std::fs::create_dir_all(&target).unwrap();
    target.push(n.recovery_copy.file_name().unwrap());
    std::fs::copy(&n.recovery_copy, &target).unwrap();
    let text = n.text.replace(
        &format!("{:?}", n.recovery_copy.as_os_str()),
        &format!("{:?}", target.as_os_str()),
    );
    let compact = |s: &str| {
        s.replace('│', "")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    let expected = compact(&format!("{:?}", target.as_os_str()));
    for (w, h) in [(80, 24), (120, 36)] {
        let mut screen = Screen::new(Notice {
            text: text.clone(),
            recovery_copy: target.clone(),
        });
        let mut frames = Vec::new();
        for _ in 0..20 {
            frames.push(compact(&render(&screen, w, h)));
            screen.key(KeyCode::PageDown);
        }
        assert!(
            !frames[0].contains(&expected),
            "fixture must require scrolling"
        );
        for window in expected.as_bytes().windows(24) {
            let window = std::str::from_utf8(window).unwrap();
            assert!(
                frames.iter().any(|f| f.contains(window)),
                "missing path window {window}"
            );
        }
        screen.key(KeyCode::Home);
        screen.key(KeyCode::Down);
        screen.key(KeyCode::Enter);
        frames.clear();
        for _ in 0..20 {
            frames.push(compact(&render(&screen, w, h)));
            screen.key(KeyCode::PageDown);
        }
        for step in text.split_once('\n').unwrap().1.lines() {
            assert!(
                frames.iter().any(|f| f.contains(&compact(step))),
                "missing rollback step at {w}x{h}"
            );
        }
    }
    store.close();
}
#[cfg(unix)]
#[test]
fn a_non_utf8_copy_path_is_refused_instead_of_lossily_copied() {
    use std::os::unix::ffi::OsStringExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir
        .path()
        .join(std::ffi::OsString::from_vec(vec![b'r', 255]));

    let mut screen = Screen::new(Notice {
        text: format!("Recovery copy: {path:?}."),
        recovery_copy: path,
    });
    screen.key(KeyCode::Down);
    screen.key(KeyCode::Down);
    assert_eq!(screen.key(KeyCode::Enter), Action::Stay);
    assert!(render(&screen, 120, 36).contains("Copy failed"));
}

#[cfg(unix)]
#[test]
fn copy_failure_is_visible_without_scrolling_past_a_long_path() {
    let dir = tempfile::tempdir().unwrap();
    let mut path = dir.path().to_owned();
    for i in 0..7 {
        path.push(format!("part-{i}-{}", "\u{1}".repeat(100)));
    }
    std::fs::create_dir_all(&path).unwrap();
    path.push("recovery.db");
    std::fs::write(&path, b"copy").unwrap();
    let mut screen = Screen::new(Notice {
        text: format!("Session upgraded. Recovery copy: {path:?}."),
        recovery_copy: path,
    });
    screen.key(KeyCode::Down);
    screen.key(KeyCode::Down);
    assert!(matches!(screen.key(KeyCode::Enter), Action::Copy(_)));
    screen.copy_completed(Err("clipboard access denied".into()), true);
    assert!(
        render(&screen, 80, 24).contains("Copy failed"),
        "a failure must be immediately visible, even with a long wrapped path"
    );
}

#[test]
fn copy_failure_is_visible_with_upgrade_versions_when_copy_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    let store = upgraded(dir.path());
    let n = notice(&store).unwrap();
    std::fs::remove_file(&n.recovery_copy).unwrap();
    let screen = Screen::new(n);
    let text = render(&screen, 120, 36).replace('│', " ");
    assert!(text.contains("Recovery copy is missing"));
    assert!(
        text.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("version 27 to 28"),
        "missing-copy warning must retain the upgrade versions"
    );
    store.close();
}

#[test]
fn upgrade_notice_crash_child() {
    let Some(root) = std::env::var_os("SQUAD_UPGRADE_CRASH_FIXTURE") else {
        return;
    };
    let root = std::path::PathBuf::from(root);
    let store = upgraded(&root);
    if std::env::var_os("SQUAD_UPGRADE_DRAW_FRAME").is_some() {
        let mut shown = Presentations::default();
        let screen = shown.take(notice(&store)).unwrap();
        let _ = render(&screen, 80, 24);
    }
    std::fs::write(
        root.join("ready"),
        store.recovery_copy().unwrap().to_str().unwrap(),
    )
    .unwrap();
    loop {
        std::thread::park_timeout(std::time::Duration::from_secs(60));
    }
}
fn assert_crash_replay(draw: bool) {
    use std::{
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    let dir = tempfile::tempdir().unwrap();
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", "upgrade_notice_crash_child", "--nocapture"])
        .env("SQUAD_UPGRADE_CRASH_FIXTURE", dir.path())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if draw {
        command.env("SQUAD_UPGRADE_DRAW_FRAME", "1");
    }
    let mut child = command.spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !dir.path().join("ready").is_file() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = child.kill();
    let _ = child.wait();
    let expected = std::fs::read_to_string(dir.path().join("ready"))
        .expect("child must commit the upgrade before termination");
    let store = squad_store::Store::open(dir.path().join("squad.db")).unwrap();
    let n = notice(&store).expect("unread committed upgrade must survive SIGKILL");
    assert_eq!(n.recovery_copy, std::path::PathBuf::from(expected));
    store.close();
}

#[test]
fn killed_before_first_frame_replays_notice() {
    assert_crash_replay(false);
}
#[test]
fn killed_after_first_frame_replays_notice() {
    assert_crash_replay(true);
}
#[test]
fn schema_only_upgrade_is_replayed_by_next_store_open() {
    let dir = tempfile::tempdir().unwrap();
    let path = legacy_fixture(dir.path());
    let mut db = squad_store::open(&path).unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    drop(db);
    let store = squad_store::Store::open(path).unwrap();
    assert!(
        notice(&store).is_some(),
        "management migrations must leave a pending disclosure"
    );
    store.close();
}

#[test]
fn plain_press_only_can_activate_notice_actions() {
    use crossterm::event::{KeyEvent, KeyEventKind, KeyModifiers};
    let dir = tempfile::tempdir().unwrap();
    let store = upgraded(dir.path());
    let mut screen = Screen::new(notice(&store).unwrap());
    for modifier in [
        KeyModifiers::SHIFT,
        KeyModifiers::CONTROL,
        KeyModifiers::ALT,
        KeyModifiers::SUPER,
    ] {
        assert_eq!(
            screen.event(KeyEvent::new(KeyCode::Enter, modifier)),
            Action::Stay
        );
    }
    for kind in [KeyEventKind::Repeat, KeyEventKind::Release] {
        assert_eq!(
            screen.event(KeyEvent::new_with_kind(
                KeyCode::Enter,
                KeyModifiers::NONE,
                kind
            )),
            Action::Stay
        );
    }
    assert_eq!(
        screen.event(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Action::Continue
    );
    assert!(store.pending_upgrade_notice().unwrap().is_some());
    store.close();
}
#[test]
fn production_plain_adapter_replays_until_explicit_ack_and_then_stays_silent() {
    use squad_tui::upgrade_notice::plain::{Entry, ExplicitAction, StoreSource};
    let dir = tempfile::tempdir().unwrap();
    let store = upgraded(dir.path());
    let source = StoreSource {
        store: &store,
        rollback_steps_at: "docs/data-compatibility.md",
    };
    let mut bytes = Vec::new();
    let printed = Entry::default().emit(&source, &mut bytes).unwrap().unwrap();
    assert_eq!(String::from_utf8(bytes).unwrap().lines().count(), 1);
    assert!(store.pending_upgrade_notice().unwrap().is_some());
    printed
        .acknowledge(&source, ExplicitAction::Continue)
        .unwrap();
    printed
        .acknowledge(&source, ExplicitAction::Continue)
        .unwrap();
    store.close();
    let store = squad_store::Store::open(dir.path().join("squad.db")).unwrap();
    assert!(store.pending_upgrade_notice().unwrap().is_none());
    store.close();
}

#[test]
fn failed_durable_ack_stays_visible_and_pending_then_retry_succeeds() {
    let dir = tempfile::tempdir().unwrap();
    let store = upgraded(dir.path());
    let mut screen = Screen::new(notice(&store).unwrap());
    store.call(|db| { db.execute_batch("CREATE TRIGGER fail_notice_ack BEFORE DELETE ON upgrade_notice_pending BEGIN SELECT RAISE(ABORT,'injected ack failure'); END;")?; Ok(()) }).unwrap();
    assert!(!screen.confirm(|| {
        store
            .acknowledge_upgrade_notice()
            .map_err(|e| e.to_string())
    }));
    assert!(render(&screen, 80, 24).contains("Could not save acknowledgment"));
    assert!(store.pending_upgrade_notice().unwrap().is_some());
    store
        .call(|db| {
            db.execute_batch("DROP TRIGGER fail_notice_ack;")?;
            Ok(())
        })
        .unwrap();
    assert!(screen.confirm(|| {
        store
            .acknowledge_upgrade_notice()
            .map_err(|e| e.to_string())
    }));
    assert!(store.pending_upgrade_notice().unwrap().is_none());
    store.close();
}

#[test]
fn unavailable_copy_from_fresh_store_reader_preserves_facts_and_refuses_copy() {
    let dir = tempfile::tempdir().unwrap();
    let store = upgraded(dir.path());
    let path = store
        .pending_upgrade_notice()
        .unwrap()
        .unwrap()
        .recovery_copy
        .unwrap();
    std::fs::remove_file(&path).unwrap();
    let fresh = store.pending_upgrade_notice().unwrap().unwrap();
    assert!(fresh.recovery_copy.is_none());
    let mut screen = Screen::new(Notice {
        text: fresh.text,
        recovery_copy: fresh.recovery_copy.unwrap_or_default(),
    });
    let text = render(&screen, 80, 24);
    assert!(text.contains("version 27 to 28"));
    assert!(text.contains("unavailable"));
    assert!(!text.contains(path.to_str().unwrap()));
    screen.key(KeyCode::Down);
    screen.key(KeyCode::Down);
    assert_eq!(screen.key(KeyCode::Enter), Action::Stay);
    assert!(store.pending_upgrade_notice().unwrap().is_some());
    assert_eq!(screen.key(KeyCode::Esc), Action::Leave);
    store.close();
}
