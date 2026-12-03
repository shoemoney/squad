//! Offline saved-result reader timings; no provider or terminal required.
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::{ContestId, ContestKind};
use squad_tui::{
    app::App, fx::TerminalCaps, now_what::ResultPlan, save::SavedResult, session::LifecycleStatus,
};
use std::time::{Duration, Instant};
fn main() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap());
    app.guided.screen = None;
    let source = (0..1250)
        .map(|i| {
            format!("## Section {i}\n\nA **bounded** queue preserves evidence and ordering. A worker keeps the original request, records its progress, and retries failed work while preserving accepted results and a clear explanation of every decision.\n\n")
        })
        .collect::<String>();
    app.now_what.result = Some(ResultPlan {
        chain: None,
        repeat: None,
        id: ContestId::new(),
        kind: ContestKind::Tournament,
        question: "Queue".into(),
        rematch_prompt: "Queue".into(),
        rematch_command: None,
        plan: Some(source.clone()),
        action: None,
        champion: None,
        members: vec![],
        saved: Some(SavedResult {
            path: "queue.md".into(),
            markdown: source,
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
    let mut terminal = Terminal::new(TestBackend::new(120, 36)).unwrap();
    let started = Instant::now();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    println!(
        "reader first_ms={:.3}",
        started.elapsed().as_secs_f64() * 1000.
    );
    let frames = std::env::var("PERF_FRAMES").map_or(100, |s| s.parse().unwrap());
    for mode in ["scroll", "resize"] {
        if std::env::var("PERF_MODE").is_ok_and(|s| s != mode) {
            continue;
        }
        let before = app.now_what.reader_markdown.as_ref().unwrap().stats();
        let mut timings = Vec::new();
        for i in 0..frames {
            let started = Instant::now();
            app.now_what.read_scroll = i * 3;
            if mode == "resize" {
                let width = if i % 2 == 0 { 80 } else { 120 };
                terminal.backend_mut().resize(width, 36);
                terminal
                    .resize(ratatui::layout::Rect::new(0, 0, width, 36))
                    .unwrap();
            }
            terminal
                .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
                .unwrap();
            timings.push(started.elapsed().as_secs_f64() * 1000.);
        }
        timings.sort_by(f64::total_cmp);
        let after = app.now_what.reader_markdown.as_ref().unwrap().stats();
        assert_eq!(
            before.parse_passes, after.parse_passes,
            "scroll/resize must not parse"
        );
        println!(
            "reader mode={mode} frames={frames} p50_ms={:.3} p95_ms={:.3} max_ms={:.3} parses={} wraps={}",
            timings[frames / 2],
            timings[frames * 95 / 100],
            timings[frames - 1],
            after.parse_passes - before.parse_passes,
            after.wrapped_blocks - before.wrapped_blocks
        );
    }
}
