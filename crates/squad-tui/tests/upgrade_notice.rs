use crossterm::event::KeyCode;
use ratatui::{buffer::Buffer, layout::Rect};
use squad_tui::upgrade_notice::{Action, Notice, Presentations, Screen};
fn upgraded(root: &std::path::Path) -> squad_store::Store {
    let path = root.join("squad.db");
    let mut db = squad_store::open(&path).unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    db.execute_batch(
        "ALTER TABLE attempts DROP COLUMN settled_cost_micros; PRAGMA user_version=27;",
    )
    .unwrap();
    drop(db);
    squad_store::Store::open(path).unwrap()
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
    let store_dir = tempfile::tempdir().unwrap();
    let store = upgraded(store_dir.path());
    let n = notice(&store).unwrap();
    let first = n.text.split_once("\n").unwrap().1;
    let path = format!(
        "/Users/person/Squad saved data/{}/squad.db.v27-recovery-20261204.db",
        "long-directory-name/".repeat(9)
    );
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
        insta::assert_snapshot!(format!("upgrade_main_{w}x{h}"), text);
        screen.key(KeyCode::Down);
        screen.key(KeyCode::Enter);
        insta::assert_snapshot!(format!("upgrade_rollback_{w}x{h}"), render(&screen, w, h));
    }
    store.close();
}
