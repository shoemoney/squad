#[path = "support/nancy_view.rs"]
mod nancy_view;
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};
use squad_protocol::{ContestId, ContestKind};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    now_what::ResultPlan,
    session::LifecycleStatus,
    ui,
};
use std::time::Duration;
fn app(w: u16, h: u16) -> App {
    let mut a = App::new(
        TerminalCaps::resolve(
            |key| match key {
                "TERM" => Some("xterm-256color".into()),
                "COLORTERM" => Some("truecolor".into()),
                "SQUAD_FX" => Some("off".into()),
                _ => None,
            },
            false,
            (w, h).into(),
        )
        .unwrap(),
    );
    a.session = nancy_view::session(squad_protocol::negative_nancy::NegativeNancyStatus::Complete);
    a.session.snapshot.context.roster = ["alpha", "beta", "gamma", "delta"]
        .map(|n| n.parse().unwrap())
        .to_vec();
    a
}
fn result(status: LifecycleStatus, plan: Option<String>) -> ResultPlan {
    ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind: ContestKind::Tournament,
        question: "Design a durable job queue".into(),
        rematch_prompt: "Design a durable job queue".into(),
        rematch_command: None,
        plan,
        action: None,
        champion: None,
        members: vec!["alpha".into(), "beta".into()],
        saved: None,
        root: None,
        findings: None,
        status,
        error: None,
        can_save: false,
    }
}
fn capture(name: &str, b: &Buffer) {
    if let Ok(dir) = std::env::var("UX_C_CAPTURE") {
        std::fs::create_dir_all(&dir).unwrap();
        let cells = b.content.iter().map(|c| serde_json::json!({"text":c.symbol(), "fg":format!("{:?}",c.fg), "bg":format!("{:?}",c.bg), "modifier":format!("{:?}",c.modifier)})).collect::<Vec<_>>();
        std::fs::write(
            format!("{dir}/{name}-{}x{}.json", b.area.width, b.area.height),
            serde_json::to_vec(&cells).unwrap(),
        )
        .unwrap();
    }
}
fn frame(a: &mut App, w: u16, h: u16, name: &str) -> Buffer {
    let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
    t.draw(|f| ui::render(a, f, Duration::ZERO)).unwrap();
    let b = t.backend().buffer().clone();
    capture(name, &b);
    b
}
fn text(b: &Buffer) -> String {
    b.content.iter().map(|c| c.symbol()).collect()
}
#[test]
fn completed_patch_transcript_deduplicates_risk_prose_but_keeps_the_committed_source() {
    let title = "Stale worker can commit twice";
    let source = format!(
        "# Patched plan\n\n## Risks addressed\n- **{title}:** {title}. Raised by alpha. Fence writes.\n"
    );
    let mut a = app(80, 24);
    a.session = Default::default();
    let id = squad_protocol::MessageId::new();
    a.session.transcript.complete(
        id,
        squad_protocol::Actor::Member("alpha".parse().unwrap()),
        1,
        source.clone(),
    );
    let b = frame(&mut a, 80, 24, "patch-findings");
    assert_eq!(text(&b).matches(title).count(), 1);
    assert_eq!(
        a.composed
            .transcript
            .message(id)
            .unwrap()
            .source
            .matches(title)
            .count(),
        1
    );
    assert_eq!(
        a.session.transcript.cards[&id].text, source,
        "raw evidence is preserved"
    );
    let before = a.composed.transcript.cache_stats(id).unwrap();
    frame(&mut a, 80, 24, "patch-findings-cached");
    assert_eq!(
        a.composed.transcript.cache_stats(id).unwrap(),
        before,
        "quiet frames reuse the prepared layout"
    );
}

#[test]
fn reader_normalizes_legacy_risk_lists_once_and_keeps_the_original_file_bytes() {
    let title = "Stale worker can commit twice";
    let source = format!(
        "# Patched plan\n\n## Risks addressed\n- **{title}:** {title}. Raised by alpha. Fence writes.\n"
    );
    let mut a = app(80, 24);
    let mut r = result(LifecycleStatus::Complete, Some(source.clone()));
    r.saved = Some(squad_tui::save::SavedResult {
        path: "patch.md".into(),
        markdown: source.clone(),
        acknowledgement: "Saved".into(),
    });
    a.now_what.result = Some(r);
    a.rebuild_now_what();
    a.now_what.reading = true;
    let b = frame(&mut a, 80, 24, "reader-findings");
    assert_eq!(text(&b).matches(title).count(), 1);
    assert_eq!(a.now_what.reader_source.as_ref().unwrap().0, source);
    let before = a.now_what.reader_markdown.as_ref().unwrap().stats();
    frame(&mut a, 80, 24, "reader-findings-cached");
    assert_eq!(a.now_what.reader_markdown.as_ref().unwrap().stats(), before);
}
