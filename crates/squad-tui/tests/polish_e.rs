//! Product evidence from the real reader and room renderer at 80 by 24.
#[path = "support/nancy_view.rs"]
mod nancy_view;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};
use squad_protocol::*;
use squad_tui::{
    app::App, fx::TerminalCaps, now_what::ResultPlan, save::SavedResult, session::LifecycleStatus,
};
use std::{path::PathBuf, time::Duration};

fn app() -> App {
    let mut app = App::new(
        TerminalCaps::resolve(
            |k| match k {
                "TERM" => Some("xterm-256color".into()),
                "COLORTERM" => Some("truecolor".into()),
                "SQUAD_THEME" => Some("dark".into()),
                "SQUAD_FX" => Some("off".into()),
                _ => None,
            },
            false,
            (80, 24).into(),
        )
        .unwrap(),
    );
    app.session = nancy_view::session(negative_nancy::NegativeNancyStatus::Complete);
    app.session.snapshot.context.roster = ["alpha", "beta"].map(|s| s.parse().unwrap()).into();
    app
}
fn draw(app: &mut App) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    terminal.backend().buffer().clone()
}
fn text(buffer: &Buffer) -> String {
    buffer
        .content
        .chunks(80)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn capture(name: &str, buffer: &Buffer) {
    if let Ok(dir) = std::env::var("POLISH_E_CAPTURE") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(format!("{dir}/{name}.txt"), text(buffer)).unwrap();
        let cells = buffer.content.iter().map(|c| serde_json::json!({"text":c.symbol(), "fg":format!("{:?}",c.fg), "bg":format!("{:?}",c.bg)})).collect::<Vec<_>>();
        std::fs::write(
            format!("{dir}/{name}.json"),
            serde_json::to_vec(&cells).unwrap(),
        )
        .unwrap();
    }
}
#[test]
fn theme_preview_retains_populated_room_and_restores_on_escape() {
    let mut app = app();
    let original = app.theme.name().to_owned();
    app.open_themes();
    for name in ["dracula", "github-light", "mono"] {
        let picker = app.theme_picker.as_mut().unwrap();
        let index = picker
            .menu
            .options
            .iter()
            .position(|o| o.action == name)
            .unwrap();
        // Exercise the real preview event, including palette/cache invalidation.
        picker.menu.selected = if index == 0 {
            picker.menu.options.len() - 1
        } else {
            index - 1
        };
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert_eq!(app.theme.name(), name);
        let buffer = draw(&mut app);
        let visible = text(&buffer);
        assert!(
            visible.contains("alpha") && visible.contains("Capacity"),
            "{visible}"
        );
        assert!(
            visible.contains("Themes") && visible.contains("Esc restore previous"),
            "{visible}"
        );
        assert!(
            visible.contains("Input · To"),
            "status/input rows stay visible: {visible}"
        );
        capture(&format!("theme-{name}-80x24"), &buffer);
    }
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert_eq!(app.theme.name(), original);
}
#[test]
fn reader_footer_lists_g_and_capital_g_for_top_and_bottom() {
    let mut app = app();
    app.now_what.result = Some(ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind: ContestKind::BassAckwardsPrd,
        question: "Queue".into(),
        rematch_prompt: "Queue".into(),
        rematch_command: None,
        plan: Some("# Queue\n\nBody\n".into()),
        action: None,
        champion: Some("alpha".into()),
        members: vec!["alpha".into(), "beta".into()],
        saved: Some(SavedResult {
            path: PathBuf::from("/tmp/queue-prd.md"),
            markdown: "# Queue\n\nBody\n".into(),
            acknowledgement: "saved".into(),
        }),
        root: None,
        findings: None,
        status: LifecycleStatus::Complete,
        error: None,
        can_save: true,
    });
    app.rebuild_now_what();
    app.now_what.reading = true;
    let shown = text(&draw(&mut app));
    let footer = shown.lines().last().unwrap();
    assert!(footer.contains("PgUp/Dn Home/End g/G"), "{footer}");
    assert!(
        unicode_width::UnicodeWidthStr::width(footer) <= 80,
        "{footer}"
    );
}
#[test]
fn reader_starts_at_title_hides_legacy_comments_and_preserves_filename() {
    let mut app = app();
    let markdown = std::env::var("POLISH_E_PRD").ok().map(|p| std::fs::read_to_string(p).unwrap())
        .unwrap_or_else(|| "# Crash-safe job queue\n\nDurable jobs with fenced leases and bounded retries.\n\n## Overview\nCommit jobs before acknowledging enqueue.\n\n## Requirements\n- Fence stale workers.\n\n## Definition of done\n- Stale workers cannot commit.\n".into());
    app.now_what.result = Some(ResultPlan {
        repeat:None, chain:None, id:ContestId::new(), kind:ContestKind::BassAckwardsPrd,
        question:"Crash-safe job queue".into(), rematch_prompt:"Crash-safe job queue".into(), rematch_command:None,
        plan:Some(markdown.clone()), action:None, champion:Some("alpha".into()), members:vec!["alpha".into(),"beta".into()],
        saved:Some(SavedResult { path: PathBuf::from(std::env::var("HOME").unwrap()).join("Library/Caches/squad/a-very-long-internal-session-location/results/status-page-prd.md"), markdown:format!("<!-- old metadata\nnot content -->\n{markdown}"), acknowledgement:"saved".into() }),
        root:None, findings:None, status:LifecycleStatus::Complete, error:None, can_save:true,
    });
    app.rebuild_now_what();
    app.now_what.reading = true;
    let buffer = draw(&mut app);
    let visible = text(&buffer);
    let rows = visible.lines().collect::<Vec<_>>();
    assert!(
        rows[0].contains("status-page-prd.md")
            && rows[0].contains("~/Library/")
            && rows[0].contains("file missing"),
        "{}",
        rows[0]
    );
    assert_eq!(
        rows[1].trim(),
        markdown
            .lines()
            .find(|line| line.starts_with("# "))
            .unwrap()
            .trim_start_matches("# "),
        "{visible}"
    );
    assert!(
        !visible.contains("<!--")
            && !visible.contains("metadata")
            && !visible.contains(&std::env::var("HOME").unwrap())
    );
    capture("saved-prd-reader-80x24", &buffer);
    app.now_what.result.as_mut().unwrap().saved.as_mut().unwrap().path = PathBuf::from(std::env::var("HOME").unwrap()).join("Library/Caches/squad/results/status-page-with-alerts-and-durable-outage-notifications-prd.md");
    let buffer = draw(&mut app);
    let shown = text(&buffer);
    let header = shown.lines().next().unwrap();
    assert!(header.starts_with("status-page-with-alerts-and-durable-outage-notifications-prd.md"));
    assert!(
        !header.contains("in this session's folder")
            && app
                .now_what
                .result
                .as_ref()
                .unwrap()
                .saved
                .as_ref()
                .unwrap()
                .reader_location(80)
                .contains("~/Library/Caches/squad/results/"),
        "{header}"
    );
    assert!(unicode_width::UnicodeWidthStr::width(header) <= 80);
    capture("saved-prd-long-filename-80x24", &buffer);
    let name = format!("status-page-{}-prd.md", "durable-alerts-".repeat(12));
    app.now_what
        .result
        .as_mut()
        .unwrap()
        .saved
        .as_mut()
        .unwrap()
        .path = PathBuf::from(std::env::var("HOME").unwrap())
        .join("Library/Caches/squad/results")
        .join(name);
    let buffer = draw(&mut app);
    let shown = text(&buffer);
    let header = shown.lines().next().unwrap().trim_end();
    assert!(
        header.starts_with("status-page-") && header.ends_with("prd.md") && header.contains('…'),
        "{header}"
    );
    assert!(
        !header.contains("in this session's folder")
            && app
                .now_what
                .result
                .as_ref()
                .unwrap()
                .saved
                .as_ref()
                .unwrap()
                .reader_location(80)
                .contains("~/Library/Caches/squad/results/"),
        "{header}"
    );
    assert!(unicode_width::UnicodeWidthStr::width(header) <= 80);
    capture("saved-prd-overwide-filename-80x24", &buffer);
}
#[test]
fn path_and_comment_helpers_handle_unicode_and_multiline_metadata() {
    assert_eq!(
        squad_tui::markdown::without_comments(
            "<!-- one -->\n# Title\nText <!-- hidden\nacross rows -->end"
        ),
        "# Title\nText end"
    );
    for width in 0..80 {
        let short = squad_tui::startup::shorten_middle("長いファイル名/queue-prd.md", width);
        assert!(unicode_width::UnicodeWidthStr::width(short.as_str()) <= width);
    }
    let line = squad_tui::startup::saved_line(std::path::Path::new("/tmp/setup/settings"));
    assert_eq!(line.lines().count(), 1);
}

#[test]
fn patch_save_preserves_literal_dispositions_and_names_the_risk() {
    let chain = squad_tui::plan_chain::PlanChain {
        references:None, id:EventId::new(), question:"Queue".into(), files:vec![], plan:"Old queue".into(), plan_label:"plan".into(),
        findings:vec![squad_tui::plan_chain::ChainFinding { id:"F1".into(), source:PathBuf::from("internal-evidence.md"), detail:serde_json::json!({"title":"Stale worker", "exploit":"An expired worker can commit.", "occurrences":[{"member":"alpha"}]}).to_string(), fixed:false, handling:"Unresolved".into() }],
    };
    let hidden = squad_tui::plan_chain::patch_document(
        "Fence every commit. <!--\n[F1] fixed: hidden example\n-->",
        Some(&chain),
    );
    assert!(hidden.contains("## Risks still open"), "{hidden}");
    assert!(
        hidden.contains("## Risks addressed\n- None recorded."),
        "{hidden}"
    );
    assert!(hidden.contains("[F1] fixed: hidden example"));
    let mut chain = chain;
    let mut second = chain.findings[0].clone();
    second.id = "F2".into();
    second.detail =
        serde_json::json!({"title":"Late writes","exploit":"An old write can land."}).to_string();
    chain.findings.push(second);
    let split = squad_tui::plan_chain::patch_document(
        "[F<!-- note -->1] fixed: editorial example\n\n[F2] fixed: replaced the <br> marker <!-- hidden rationale -->",
        Some(&chain),
    );
    let (addressed, open) = split.split_once("## Risks still open").unwrap();
    let (_, addressed) = addressed.split_once("## Risks addressed").unwrap();
    assert!(
        open.contains("Stale worker") && !addressed.contains("Stale worker"),
        "{split}"
    );
    assert!(
        addressed.contains("Late writes") && addressed.contains("replaced the <br> marker"),
        "{split}"
    );
    assert!(!addressed.contains("hidden rationale"), "{split}");

    let saved = squad_tui::plan_chain::patch_document(
        "## Queue\nFence every commit.\n\n[F1] fixed: Reject expired <br> lease tokens.",
        Some(&chain),
    );
    assert!(saved.starts_with("# Patched plan\n"));
    assert!(
        saved.contains("## Risks addressed")
            && saved.contains("**`\"Stale worker\"`:**")
            && saved.contains("Raised by alpha.")
    );
    assert!(
        saved.contains("[F1] fixed: Reject expired <br> lease tokens.")
            && !saved.lines().any(|line| line.starts_with("**F1"))
            && !saved.contains("internal-evidence")
    );
}
