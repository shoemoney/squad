#[path = "support/nancy_view.rs"]
mod nancy_view;
use ratatui::{Terminal, backend::TestBackend};
use squad_tui::{app::App, fx::TerminalCaps, ui};
use std::time::Duration;
#[test]
fn locators_do_not_disclose_temp_roots_and_summaries_drop_markers() {
    const CHILD: &str = "SQUAD_LOCATOR_NESTED_TMP_CHILD";
    const CHILD_PASSED: &str = "nested HOME/TMPDIR locator assertions passed";
    if std::env::var_os(CHILD).is_some() {
        let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap());
        let temporary = std::env::temp_dir();
        assert!(temporary.starts_with(&home));
        let path = temporary.join("results/result-prd.md");
        assert_eq!(
            squad_tui::startup::path_line(&path, 82),
            "result-prd.md · in this session's folder"
        );
        assert_eq!(squad_tui::startup::path_line(&path, 20), "result-prd.md");
        println!("{CHILD_PASSED}");
        return;
    }
    let shown = squad_tui::startup::path_line(
        std::path::Path::new("/data/cache/random/work/result-prd.md"),
        82,
    );
    assert_eq!(shown, "result-prd.md · in this session's folder");
    assert_eq!(
        squad_tui::startup::path_line(std::path::Path::new("/srv/project/result.md"), 82),
        "result.md"
    );
    let styled =
        squad_tui::widgets::contest_status::compact_styled_report(&[ratatui::text::Line::raw(
            "Saved report: /data/cache/temporary/session/result-prd.md",
        )]);
    assert!(!styled[0].to_string().contains("/data/"));
    assert_eq!(
        squad_tui::markdown::plain_summary("## Queue\n- Durable jobs\n.\n"),
        "Queue\n- Durable jobs"
    );
    for level in 1..=6 {
        let marker = "#".repeat(level);
        for label in ["Deliverable: ", "Champion: @alpha · ", ""] {
            assert_eq!(
                squad_tui::widgets::contest_status::fit_summary(
                    &format!("{label}{marker} Queue"),
                    82
                ),
                format!("{label}Queue")
            );
        }
    }
    assert_eq!(
        squad_tui::markdown::plain_summary("Language: C#"),
        "Language: C#"
    );
    // Re-exec this existing test so HOME/TMPDIR cannot race other test threads.
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    let temporary = home.join("actions-runner/_work/_temp/squad-nextest-tmpfs.fixture");
    std::fs::create_dir_all(&temporary).unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "locators_do_not_disclose_temp_roots_and_summaries_drop_markers",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .env("HOME", home)
        .env("TMPDIR", &temporary)
        .env("TMP", &temporary)
        .env("TEMP", &temporary)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains(CHILD_PASSED),
        "nested HOME/TMPDIR regression did not run and pass: {:?}\n{stdout}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}
#[test]
fn captures_reflowed_room_and_consent_at_both_widths() {
    for width in [80, 82] {
        let mut app = App::new(
            TerminalCaps::resolve(
                |k| match k {
                    "TERM" => Some("xterm-256color".into()),
                    "COLORTERM" => Some("truecolor".into()),
                    "SQUAD_FX" => Some("off".into()),
                    _ => None,
                },
                false,
                (width, 24).into(),
            )
            .unwrap(),
        );
        app.session =
            nancy_view::session(squad_protocol::negative_nancy::NegativeNancyStatus::Complete);
        app.session.snapshot.context.roster = ["alpha", "beta"].map(|s| s.parse().unwrap()).into();
        app.session.snapshot.context.active_contest = app
            .session
            .contests
            .values()
            .next()
            .and_then(|v| v.state.clone());
        app.open_themes();
        let mut terminal = Terminal::new(TestBackend::new(width, 24)).unwrap();
        terminal
            .draw(|f| ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        assert_eq!(
            app.composed.viewport.width, width,
            "compact drawer overlays whole lines and preserves useful reading width"
        );
        let screen = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert_eq!(screen.matches("F1").count(), 1, "picker owns its help hint");
        let mut consent =
            ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, 24));
        squad_tui::wizard::render_scan_consent(
            &app.theme,
            consent.area,
            &mut consent,
            "Paid option only: about $0.18",
        );
        let rows = consent
            .content
            .chunks(usize::from(width))
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>();
        let free = rows
            .iter()
            .position(|row| row.contains("Free scan: $0.00 (Enter/f Check free models)"))
            .unwrap();
        let paid = rows
            .iter()
            .position(|row| row.contains("Optional paid scan (billed)"))
            .unwrap();
        let estimate = rows
            .iter()
            .position(|row| row.contains("Paid option only: about $0.18"))
            .unwrap();
        assert!(
            free + 1 < paid && paid < estimate,
            "free choice must lead and paid pricing stays with the paid choice"
        );
        if let Ok(dir) = std::env::var("POLISH_F_CAPTURE") {
            std::fs::create_dir_all(&dir).unwrap();
            let save = |name: &str, b: &ratatui::buffer::Buffer| {
                let cells=b.content.iter().map(|c|serde_json::json!({"text":c.symbol(),"fg":format!("{:?}",c.fg),"bg":format!("{:?}",c.bg)})).collect::<Vec<_>>();
                std::fs::write(
                    format!("{dir}/{name}-{width}.json"),
                    serde_json::to_vec(&cells).unwrap(),
                )
                .unwrap();
            };
            save("theme", terminal.backend().buffer());
            for name in ["dracula", "github-light", "mono"] {
                let picker = app.theme_picker.as_ref().unwrap();
                let target = picker
                    .menu
                    .options
                    .iter()
                    .position(|o| o.action == name)
                    .unwrap();
                while app.theme_picker.as_ref().unwrap().menu.selected != target {
                    let code = if app.theme_picker.as_ref().unwrap().menu.selected < target {
                        crossterm::event::KeyCode::Down
                    } else {
                        crossterm::event::KeyCode::Up
                    };
                    app.handle(
                        crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
                            code,
                            crossterm::event::KeyModifiers::NONE,
                        )),
                        Duration::ZERO,
                    );
                }
                terminal
                    .draw(|f| ui::render(&mut app, f, Duration::ZERO))
                    .unwrap();
                assert_eq!(app.theme.name(), name);
                save(&format!("theme-{name}"), terminal.backend().buffer());
            }
            app.handle(
                crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
                    crossterm::event::KeyCode::Esc,
                    crossterm::event::KeyModifiers::NONE,
                )),
                Duration::ZERO,
            );
            app.notice = None;
            terminal
                .draw(|f| ui::render(&mut app, f, Duration::ZERO))
                .unwrap();
            save("complete", terminal.backend().buffer());
            terminal
                .draw(|f| {
                    squad_tui::wizard::render_scan_consent(
                        &app.theme,
                        f.area(),
                        f.buffer_mut(),
                        "Paid option only: about $0.18",
                    )
                })
                .unwrap();
            save("consent", terminal.backend().buffer());
            app.theme_picker = None;
            let markdown = std::env::var("POLISH_F_PRD")
                .ok().map(|p| std::fs::read_to_string(p).unwrap())
                .unwrap_or_else(|| "# Queue PRD\n\n## Overview\nDurable jobs and bounded retries.\n\n## Requirements\n- Fence stale writes.\n".to_owned());
            app.now_what.result = Some(squad_tui::now_what::ResultPlan {
        repeat:None, chain:None, id:squad_protocol::ContestId::new(), kind:squad_protocol::ContestKind::BassAckwardsPrd,
        question:"Crash-safe job queue".into(), rematch_prompt:"Crash-safe job queue".into(), rematch_command:None,
        plan:Some(markdown.clone()), action:None, champion:Some("alpha".into()), members:vec!["alpha".into(),"beta".into()],
        saved:Some(squad_tui::save::SavedResult { path: std::path::PathBuf::from(std::env::var("HOME").unwrap()).join("Library/Caches/squad/a-very-long-internal-session-location/results/status-page-prd.md"), markdown:format!("<!-- old metadata\nnot content -->\n{markdown}"), acknowledgement:"saved".into() }),
        root:None, findings:None, status:squad_tui::session::LifecycleStatus::Complete, error:None, can_save:true,
    });
            app.rebuild_now_what();
            app.now_what.reading = true;

            terminal
                .draw(|f| ui::render(&mut app, f, Duration::ZERO))
                .unwrap();
            save("reader", terminal.backend().buffer());
        }
    }
}

#[test]
fn complete_room_hint_rows_have_unique_keys_and_no_dangling_separators() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (82, 24).into()).unwrap());
    app.session =
        nancy_view::session(squad_protocol::negative_nancy::NegativeNancyStatus::Complete);
    app.session.snapshot.context.active_contest = app
        .session
        .contests
        .values()
        .next()
        .and_then(|v| v.state.clone());
    let mut terminal = Terminal::new(TestBackend::new(82, 24)).unwrap();
    terminal
        .draw(|f| ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let rows = terminal
        .backend()
        .buffer()
        .content
        .chunks(82)
        .map(|r| r.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>();
    let hints = rows
        .iter()
        .filter(|r| {
            r.contains("F7")
                || r.contains("Ctrl+G")
                || r.contains("Ctrl+C")
                || r.contains("F1 help")
                || r.contains("/save")
                || r.contains("/export")
        })
        .collect::<Vec<_>>();
    for row in &hints {
        assert!(!row.trim_end().ends_with('·'), "{row}");
    }
    for key in ["F1", "F7", "Ctrl+G", "Ctrl+C", "/save", "/export"] {
        assert!(
            if matches!(key, "F7" | "Ctrl+G") {
                hints.iter().map(|r| r.matches(key).count()).sum::<usize>() <= 1
            } else {
                hints.iter().map(|r| r.matches(key).count()).sum::<usize>() == 1
            },
            "duplicate {key}: {hints:?}"
        );
    }
}

#[test]
fn completion_hint_scopes_fit_without_duplicate_controls() {
    for width in [80, 82] {
        for scope in ["tournament", "negative_nancy", "bass_ackwards_prd"] {
            let row = ui::completion_hints(scope, width, true);
            assert!(
                unicode_width::UnicodeWidthStr::width(row.as_str()) <= width,
                "{row}"
            );
            assert!(row.contains(&format!("/export {scope}")));
            assert!(!row.ends_with('·'));
            let scrolled = ui::completion_hints(scope, width, false);
            assert!(scrolled.contains("Esc dismiss") && scrolled.contains("Ctrl+C"));
            assert!(unicode_width::UnicodeWidthStr::width(scrolled.as_str()) <= width);
            for key in ["/save", "/export", "Esc", "Ctrl+C"] {
                assert_eq!(row.matches(key).count(), 1, "{row}");
            }
            for key in ["F7", "Ctrl+G"] {
                assert!(row.matches(key).count() <= 1, "{row}");
            }
        }
    }
}
