#[path = "support/nancy_view.rs"]
mod nancy_view;
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect};
use squad_protocol::{ContestId, ContestKind};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    now_what::{Action, ResultPlan},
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
fn recovery_without_a_plan_only_offers_recovery_and_preserves_auth_repair() {
    for (w, h) in [(80, 24), (120, 36)] {
        for status in [401, 429, 504] {
            let mut a = app(w, h);
            let r = result(LifecycleStatus::Failed, None);
            a.session.error_payload=Some(serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","text":"Offline provider failure", "retryable":status!=401,"contestId":r.id,"providerStatus":status})).unwrap());
            a.now_what.result = Some(r);
            a.rebuild_now_what();
            let m = a.now_what.menu.as_ref().unwrap();
            if status == 401 {
                assert_eq!(m.options[m.selected].action, Action::Leave);
                assert!(m.options.iter().any(|row| row.action == Action::CheckKey));
            }
            assert!(m.options.iter().all(|o| !matches!(
                o.action,
                Action::BlowUp
                    | Action::Patch
                    | Action::Ask
                    | Action::Prd
                    | Action::Nancy
                    | Action::Grill
                    | Action::Forge
            )));
            let b = frame(&mut a, w, h, &format!("failure-{status}"));
            assert!(!text(&b).contains("Write the PRD"));
            assert!(
                !a.status_notices.is_empty(),
                "full recovery copy remains available in F7 details"
            );
        }
    }
}
#[test]
fn narrow_room_and_drawer_preserve_useful_prose_width() {
    for (w, h) in [(80, 24), (120, 36)] {
        let mut a = app(w, h);
        frame(&mut a, w, h, "room");
        assert!(a.composed.viewport.width >= squad_tui::layout::MIN_PROSE_PANE);
        if w == 80 {
            assert_eq!(a.composed.roster_area.height, 1);
        }
        a.open_themes();
        let b = frame(&mut a, w, h, "theme");
        assert!(a.composed.viewport.width >= squad_tui::layout::MIN_PROSE_PANE);
        assert!(text(&b).contains("Enter keep"));
    }
}
#[test]
fn guided_and_reader_captures_and_visible_setup_defaults() {
    for (w, h) in [(80, 24), (120, 36)] {
        let mut a = app(w, h);
        a.open_start_menu();
        a.guided.screen = Some(squad_tui::guided::Screen::Modes(
            squad_tui::guided::Door::Build,
        ));
        frame(&mut a, w, h, "guided");
        a.guided.screen = None;
        let md = "# Durable job queue\n\n## Overview\nA durable queue with bounded retries and fenced writes.\n\n## Requirements\n- Preserve accepted jobs after a crash.\n- Reject writes from expired leases.\n\n## Definition of done\n**Crash recovery:** every accepted job is accounted for.\n";
        let mut r = result(LifecycleStatus::Complete, Some(md.into()));
        r.saved = Some(squad_tui::save::SavedResult {
            path: "queue-prd.md".into(),
            markdown: md.into(),
            acknowledgement: "Saved".into(),
        });
        a.now_what.result = Some(r);
        a.rebuild_now_what();
        a.now_what.reading = true;
        let b = frame(&mut a, w, h, "reader");
        assert!(text(&b).contains("Durable job queue"));
        let mut b = Buffer::empty(Rect::new(0, 0, w, h));
        squad_tui::wizard::render_scan_consent(
            &a.theme,
            b.area,
            &mut b,
            "Paid scan only: about $0.18",
        );
        capture("consent", &b);
        let index = b.content.iter().position(|c| c.symbol() == ">").unwrap();
        assert!(
            b.content[index]
                .modifier
                .contains(ratatui::style::Modifier::REVERSED)
        );
    }
}

#[test]
fn setup_and_no_match_search_have_visible_defaults() {
    use ratatui::style::Modifier;
    for (w, h) in [(80, 24), (120, 36)] {
        let a = app(w, h);
        for (name, length, status, tone) in [
            ("no-key", 0, "", squad_tui::wizard::Tone::Plain),
            (
                "empty-key",
                0,
                "Paste a key before checking",
                squad_tui::wizard::Tone::Problem,
            ),
            (
                "bad-key",
                8,
                "Key rejected",
                squad_tui::wizard::Tone::Problem,
            ),
        ] {
            let mut b = Buffer::empty(Rect::new(0, 0, w, h));
            squad_tui::wizard::render_key_themed(&a.theme, b.area, &mut b, length, status, tone);
            assert!(text(&b).contains("> [Enter] Check this key"));
            assert!(
                b.content
                    .iter()
                    .any(|c| c.symbol() == ">" && c.modifier.contains(Modifier::REVERSED))
            );
            capture(name, &b);
        }
        let mut palette = squad_tui::palette::Palette::from_app(&a);
        palette.query = "no-such-action-fixture".into();
        let mut b = Buffer::empty(Rect::new(0, 0, w, h));
        squad_tui::widgets::palette::render_themed(&palette, b.area, &mut b, &a.theme);
        assert!(text(&b).contains("> [Enter] Clear search"));
        assert!(
            b.content
                .iter()
                .any(|cell| cell.symbol() == ">" && cell.modifier.contains(Modifier::REVERSED))
        );
        capture("empty-search", &b);
    }
}

#[test]
fn completion_clears_whole_room_lines_and_marks_shortened_descriptions() {
    for (w, h) in [(80, 24), (120, 36)] {
        let mut a = app(w, h);
        a.completion_open = true;
        a.completion.items = vec!["$tournament".into()];
        a.completion.descriptions=vec!["A complete explanation with wide 界 characters and a deliberately long final description ".repeat(5)];
        let b = frame(&mut a, w, h, "completion");
        let row = b
            .content
            .chunks(w as usize)
            .position(|r| {
                r.iter()
                    .map(|c| c.symbol())
                    .collect::<String>()
                    .contains("$tournament")
            })
            .unwrap();
        assert_eq!(b[(0, row as u16)].symbol(), " ");
        assert_eq!(b[(1, row as u16)].symbol(), " ");
        let line = b.content[row * w as usize..(row + 1) * w as usize]
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(line.ends_with('…'), "{line}");
    }
}

#[test]
fn complete_recovery_copy_remains_readable_in_details() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    for (w, h) in [(80, 24), (120, 36)] {
        let mut a = app(w, h);
        a.session = Default::default();
        let full = "Saving failed. Repair the destination and retry. /Users/fixture/Documents/a-long-project-folder/results/queue-plan.md FULL_RECOVERY_END";
        let mut r = result(LifecycleStatus::Failed, None);
        r.error = Some(full.into());
        a.now_what.result = Some(r);
        a.rebuild_now_what();
        frame(&mut a, w, h, "save-recovery");
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            a.transient.as_ref().is_some_and(|s| s.contains(full)),
            "full recovery text must remain available"
        );
        let b = frame(&mut a, w, h, "recovery-details");
        assert!(text(&b).contains("FULL_RECOVERY_END"));
    }
}

#[test]
fn folded_roster_row_carries_the_focused_transcript_title() {
    let mut a = app(80, 24);
    a.focus_input = false;
    let b = frame(&mut a, 80, 24, "transcript-focus");
    let y = a.composed.roster_area.y;
    let row = (0..80).map(|x| b[(x, y)].symbol()).collect::<String>();
    assert!(row.starts_with("Transcript · Members"));
    assert!(b[(0, y)].modifier.contains(ratatui::style::Modifier::BOLD));
    assert_eq!(b[(0, y)].fg, a.theme.palette.chrome());
    assert_eq!(a.composed.roster_area.height, 1);
}

#[test]
fn transcript_findings_omit_descriptions_that_only_repeat_their_title() {
    let title = "Stale worker can commit twice";
    for (w, h) in [(80, 24), (120, 36)] {
        let mut a = app(w, h);
        let view = a.session.contests.values_mut().next().unwrap();
        for artifact in view.negative_nancy.artifacts.values_mut() {
            if let Some(body) = &mut artifact.body {
                body["reasons"][0]["title"] = title.into();
                body["reasons"][0]["occurrences"][0]["evidence"] = format!("{title}.").into();
                body["reasons"][0]["occurrences"][1]["evidence"] = format!("  {title}!  ").into();
            }
        }
        let lines = squad_tui::widgets::negative_nancy::render(&view.negative_nancy).join("\n");
        assert_eq!(lines.matches(title).count(), 1, "{lines}");
        assert!(lines.contains("@alpha") && lines.contains("@beta"));
        let b = frame(&mut a, w, h, "distinct-findings");
        assert_eq!(text(&b).matches(title).count(), 1);
    }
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
