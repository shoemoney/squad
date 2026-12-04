use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad_core::ping::{
    PingReport, PingResult,
    readiness::{Check, Readiness, VERSION},
};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{TerminalCaps, palette::to_rgb},
    wizard::Picker,
};
use std::time::Duration;
fn check(status: Readiness) -> Check {
    Check {
        status,
        reason: match status {
            Readiness::NotReady => "Ballot labels or JSON invalid",
            Readiness::Shaky => "may fumble contests; fine for chat",
            _ => "Strict ballot passed",
        }
        .into(),
        catalog_version: VERSION.into(),
        checked_at: 1,
    }
}
fn picker(paid: bool, ready: usize) -> Picker {
    let rows: Vec<_> = (0..5)
        .map(|i| squad_protocol::roster::PickerCandidate {
            id: format!("fixture/model{i}"),
            nick: format!("model{i}"),
            free: !paid,
            note: Some("Offline fixture".into()),
            order: i,
            hidden: false,
        })
        .collect();
    let models = rows
        .iter()
        .enumerate()
        .map(|(i, c)| PingResult {
            readiness: Some(check(if i < ready {
                Readiness::Ready
            } else if i == 4 {
                Readiness::NotReady
            } else {
                Readiness::Shaky
            })),
            nick: c.nick.clone(),
            model: c.id.clone(),
            free: !paid,
            price_known: true,
            ok: true,
            detail: "ok".into(),
            response: None,
            latency_ms: 5,
            cached_age_seconds: None,
        })
        .collect();
    let mut picker = Picker::new(
        rows,
        PingReport {
            models,
            notice: None,
        },
        false,
    );
    for c in &picker.candidates {
        picker.reply_prices.insert(c.nick.clone(), 0.001);
    }
    picker
}
fn text(buf: &Buffer) -> String {
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn capture(name: &str, buf: &Buffer) {
    if let Ok(dir) = std::env::var("SQUAD_CAPTURE_DIR") {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        let stem = format!("{}x{}-{name}", buf.area.width, buf.area.height);
        std::fs::write(dir.join(format!("{stem}.txt")), text(buf)).unwrap();
        let cells: Vec<_> = buf.content.iter().map(|c| {
            let reverse = c.modifier.contains(ratatui::style::Modifier::REVERSED);
            let fg = to_rgb(c.fg).unwrap_or((220,220,220));
            let bg = to_rgb(c.bg).unwrap_or((18,18,24));
            serde_json::json!({"text":c.symbol(),"fg":if reverse {bg}else{fg},"bg":if reverse {fg}else{bg}})
        }).collect();
        std::fs::write(
            dir.join(format!("{stem}.json")),
            serde_json::to_vec(
                &serde_json::json!({"width":buf.area.width,"height":buf.area.height,"cells":cells}),
            )
            .unwrap(),
        )
        .unwrap();
    }
}
fn make_app() -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session.snapshot.context.roster = ["bad", "a", "b", "replacement"]
        .map(|n| n.parse().unwrap())
        .to_vec();
    app.session.snapshot.models = ["bad","a","b","replacement"].map(|n| serde_json::from_value(serde_json::json!({"nick":n,"requestedSlug":format!("fixture/{n}"),"resolvedSlug":format!("fixture/{n}"),"contextLength":1000,"pricing":{"prompt":"0","completion":"0"},"resolvedAt":"2026-12-01T00:00:00Z"})).unwrap()).to_vec();
    for name in ["bad", "a", "b", "replacement"] {
        app.readiness_admission.checks.insert(
            format!("fixture/{name}"),
            check(if name == "bad" {
                Readiness::NotReady
            } else {
                Readiness::Ready
            }),
        );
    }
    app
}
fn request(mode: FollowupMode) -> Request {
    Request::FollowupStart {
        request_id: EventId::new(),
        source: SavedFollowup {
            prd_staged: false,
            prd_free_roster: false,
            mode,
            question: EventId::new(),
            plan: None,
            final_entries: vec![],
            findings: vec![],
            participants: ["bad", "a", "b"].map(|n| n.parse().unwrap()).to_vec(),
            leader: None,
            summary: false,
        },
    }
}
fn press(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
#[test]
fn free_defaults_require_proof_and_reserve_a_distinct_judge() {
    let mut p = picker(false, 5);
    p.free_only = true;
    let proof = p.results.iter().take(4).map(|r| r.model.clone()).collect();
    p.apply_proven(proof);
    assert_eq!(p.count(), 3);
    assert!(
        p.results
            .iter()
            .zip(&p.checked)
            .all(|(r, checked)| !checked || p.proven.contains(&r.model))
    );
    assert!(
        p.results
            .iter()
            .zip(&p.checked)
            .any(|(r, checked)| !checked && p.proven.contains(&r.model))
    );

    p.apply_proven(Default::default());
    assert_eq!(
        p.count(),
        0,
        "ballot readiness alone cannot seed free defaults"
    );
    p.toggle_expert();
    p.selected = 0;
    p.toggle();
    assert_eq!(p.count(), 1, "explicit expert selection remains available");

    let proof = p.results.iter().map(|r| r.model.clone()).collect();
    for r in &mut p.results {
        r.readiness = Some(check(Readiness::NotReady));
    }
    p.apply_proven(proof);
    assert_eq!(p.count(), 0, "current failure overrides catalog proof");
}

#[test]
fn ready_defaults_shaky_warning_expert_fold_and_low_ready_choices() {
    let mut p = picker(false, 3);
    assert_eq!(p.count(), 3);
    p.selected = 4;
    p.toggle();
    assert_eq!(p.count(), 3, "not-ready model needs expert mode");
    p.toggle_expert();
    p.toggle();
    assert_eq!(p.count(), 4);
    p.toggle_expert();
    assert_eq!(p.count(), 3, "leaving expert mode unticks not-ready models");
    let mut low = picker(false, 2);
    assert!(low.low_ready());
    low.include_shaky();
    assert_eq!(low.count(), 4);
    assert!(!low.low_ready());
    let mut none_ready = picker(false, 0);
    assert_eq!(
        none_ready.low_ready_default(),
        1,
        "offer shaky models when no ready model exists"
    );
    for r in &mut none_ready.results {
        r.readiness = Some(check(Readiness::NotReady));
    }
    assert_eq!(
        none_ready.low_ready_default(),
        2,
        "offer a paid key when no ready or shaky model exists"
    );
    let mut empty = Buffer::empty(Rect::new(0, 0, 80, 24));
    none_ready.render(empty.area, &mut empty);
    assert!(
        text(&empty).contains("Expert: choose not-ready models"),
        "not-ready-only rosters retain a visible expert path"
    );
    let mut proven = picker(true, 0);
    proven.apply_proven(["fixture/model3".to_owned(), "fixture/model4".to_owned()].into());
    assert_eq!(
        proven.candidates[0].id, "fixture/model3",
        "catalog proof sorts ahead of shaky models"
    );
    assert!(proven.checked[0], "complete proof can preselect a model");
    assert_eq!(
        proven.count(),
        1,
        "current not-ready results still require expert mode despite older proof"
    );
    assert_eq!(proven.ready_count(), 1);
    let paid = picker(true, 3);
    assert_eq!(
        paid.count(),
        3,
        "approved paid scans preselect ready models"
    );
}
#[test]
fn admission_defaults_to_cancel_and_explicit_swap_keeps_chat_open() {
    let mut busy = make_app();
    busy.awaiting_ack = true;
    busy.queue(request(FollowupMode::Patch));
    assert!(
        busy.pending.is_none() && busy.readiness_admission.pending.is_none(),
        "an ignored busy queue request must not open a confirmation"
    );
    for mode in [
        FollowupMode::TournamentRematch,
        FollowupMode::DebateRematch,
        FollowupMode::BlowItUp,
        FollowupMode::NegativeNancy,
        FollowupMode::Patch,
        FollowupMode::Prd,
    ] {
        let mut app = make_app();
        app.queue(request(mode));
        assert!(app.pending.is_none());
        assert_eq!(app.readiness_admission.members, ["bad"]);
        assert_eq!(app.readiness_admission.selected, 2);
        press(&mut app, KeyCode::Char('s'));
        let Some(Request::FollowupStart { source, .. }) = app.pending else {
            panic!("swap must queue the contest");
        };
        assert!(
            source
                .participants
                .iter()
                .any(|n| n.as_str() == "replacement")
        );
        assert!(source.participants.iter().all(|n| n.as_str() != "bad"));
        let mut cancel = make_app();
        cancel.queue(request(mode));
        press(&mut cancel, KeyCode::Esc);
        assert!(cancel.pending.is_none() && cancel.readiness_admission.pending.is_none());
        let mut run = make_app();
        run.queue(request(mode));
        press(&mut run, KeyCode::Char('r'));
        assert!(run.pending.is_some());
    }
    let mut chat = make_app();
    chat.queue(request(FollowupMode::Ask));
    assert!(chat.pending.is_some() && chat.readiness_admission.pending.is_none());
}
#[test]
fn captures_every_requested_screen_at_both_sizes() {
    for (w, h) in [(80, 24), (140, 42)] {
        for (name, paid, ready) in [
            ("free-picker", false, 3),
            ("paid-picker", true, 3),
            ("fewer-than-three", false, 2),
        ] {
            let mut buf = Buffer::empty(Rect::new(0, 0, w, h));
            let p = picker(paid, ready);
            p.render(buf.area, &mut buf);
            let t = text(&buf);
            if ready < 3 {
                for label in [
                    "Use the ones that are ready (recommended)",
                    "Include shaky",
                    "Add a key",
                    "Esc/q  Back",
                ] {
                    assert!(t.contains(label), "{t}");
                }
            } else {
                assert!(
                    t.contains("0 proven") && t.contains("Not ready for contests"),
                    "{t}"
                );
            }
            capture(name, &buf);
        }
        let mut a = make_app();
        a.queue(request(FollowupMode::Patch));
        let mut buf = Buffer::empty(Rect::new(0, 0, w, h));
        buf.set_string(
            1,
            15,
            "OLD BACKGROUND CONTROL",
            ratatui::style::Style::default(),
        );
        squad_tui::readiness_admission::render(
            &a.readiness_admission,
            &a.theme,
            buf.area,
            &mut buf,
        );
        let t = text(&buf);
        for label in ["bad", "Swap them for ready models", "Run anyway", "Cancel"] {
            assert!(t.contains(label), "{t}");
        }
        assert!(
            !t.contains("OLD BACKGROUND CONTROL"),
            "confirmation must hide underlying controls"
        );
        capture("admission-confirmation", &buf);
        if w == 80 && h == 24 {
            insta::assert_snapshot!("refused_model_recovery_80x24", t);
        }
    }
}

#[test]
fn typed_contest_commands_warn_and_swap_but_typed_chat_does_not() {
    for raw in [
        "@bad @a @b $tournament Backup plan",
        "@bad @a @b $blow_it_up Anyone can delete backups.",
        "@bad @a @b $negative_nancy Anyone can delete backups.",
        "@bad @a @b $bass_ackwards_prd Safe backup service",
        "@bad @a $debate Backup every day",
    ] {
        let mut app = make_app();
        let meta = SubmissionMeta::default();
        let parsed = squad_protocol::parse(raw, &meta, &app.session.snapshot.context).unwrap();
        let request = Request::from_parsed_with_context(
            EventId::new(),
            parsed,
            &meta,
            &app.session.snapshot.context,
            false,
        )
        .unwrap();
        app.queue(request);
        assert!(app.pending.is_none(), "{raw}");
        assert!(app.readiness_admission.pending.is_some(), "{raw}");
        press(&mut app, KeyCode::Char('s'));
        assert!(app.pending.is_some(), "{raw}");
        let Request::UserMessage { parsed, .. } = app.pending.unwrap() else {
            panic!("typed contest request");
        };
        let value = serde_json::to_value(parsed).unwrap();
        for field in ["entrants", "participants", "debaters"] {
            if let Some(names) = value.get(field).and_then(|v| v.as_array()) {
                assert!(!names.iter().any(|n| n == "bad"), "{raw}");
                assert!(
                    names.iter().any(|n| n
                        == if field == "debaters" {
                            "b"
                        } else {
                            "replacement"
                        }),
                    "{raw}"
                );
            }
        }
    }
    let mut app = make_app();
    let meta = SubmissionMeta::default();
    let parsed = squad_protocol::parse("@bad hello", &meta, &app.session.snapshot.context).unwrap();
    let request = Request::from_parsed_with_context(
        EventId::new(),
        parsed,
        &meta,
        &app.session.snapshot.context,
        false,
    )
    .unwrap();
    app.queue(request);
    assert!(app.pending.is_some() && app.readiness_admission.pending.is_none());
}

#[test]
fn expert_model_list_change_is_visible_even_when_every_model_is_ready() {
    for (width, height) in [(80, 24), (120, 36)] {
        let mut p = picker(false, 5);
        let chosen = p.checked.clone();
        let area = Rect::new(0, 0, width, height);
        let text = |p: &Picker| {
            let mut buffer = Buffer::empty(area);
            p.render(area, &mut buffer);
            buffer
                .content()
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
        };
        assert!(!text(&p).contains("Expert ON"));
        p.toggle_expert();
        assert!(text(&p).contains("Expert ON"));
        assert!(p.message.contains("Expert model list on"));
        assert_eq!(p.checked, chosen);
        p.toggle_expert();
        assert!(!text(&p).contains("Expert ON"));
        assert!(p.message.contains("Expert model list off"));
        assert_eq!(p.checked, chosen);
    }
}

#[test]
fn picker_and_scan_decisions_name_one_recommendation() {
    for (width, height) in [(80, 24), (160, 50)] {
        for (paid, ready, expert, empty, failed) in [
            (false, 3, false, false, false),
            (false, 3, true, false, false),
            (true, 3, false, false, false),
            (false, 1, false, false, false),
            (false, 0, false, false, true),
            (false, 0, false, true, false),
        ] {
            let mut picker = picker(paid, ready);
            picker.expert = expert;
            if failed {
                for result in &mut picker.results {
                    result.ok = false;
                }
            }
            if empty {
                picker.candidates.clear();
                picker.results.clear();
                picker.checked.clear();
            }
            let area = Rect::new(0, 0, width, height);
            let mut buffer = Buffer::empty(area);
            picker.render(area, &mut buffer);
            let screen = text(&buffer);
            assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
            assert!(screen.contains("Back"), "{screen}");
            if width == 80 {
                insta::assert_snapshot!(
                    format!(
                        "model_picker_paid{paid}_ready{ready}_expert{expert}_empty{empty}_failed{failed}_80x24"
                    ),
                    screen
                );
            }
        }
        for paid in [false, true] {
            let area = Rect::new(0, 0, width, height);
            let mut buffer = Buffer::empty(area);
            squad_tui::wizard::render_scan_consent_with_default(
                &squad_tui::theme::Theme::new(squad_tui::fx::ColorTier::NoColor),
                area,
                &mut buffer,
                "At most $0.02",
                paid,
            );
            let screen = text(&buffer);
            assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
            assert!(screen.contains("Back"));
            if width == 80 {
                insta::assert_snapshot!(format!("scan_consent_paid{paid}_80x24"), screen);
            }
        }
    }
}

#[test]
fn working_key_check_names_only_live_controls() {
    for (width, height) in [(80, 24), (160, 50)] {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        squad_tui::wizard::render_key_at_destination(
            &squad_tui::theme::Theme::new(squad_tui::fx::ColorTier::NoColor),
            area,
            &mut buffer,
            12,
            "Checking saved key…",
            squad_tui::wizard::Tone::Working,
            None,
        );
        let screen = text(&buffer);
        assert!(screen.contains("Back to key entry"), "{screen}");
        assert!(screen.contains("Wait (recommended)"), "{screen}");
        assert!(!screen.contains("Enter Check key"));
        assert!(!screen.contains("Quit setup options"));
    }
}

#[test]
fn rejected_saved_and_new_key_full_frames() {
    for (name, status, tone) in [
        (
            "rejected_key",
            "Key rejected. Paste another key and retry.",
            squad_tui::wizard::Tone::Problem,
        ),
        (
            "saved_key_check",
            "Checking your key with OpenRouter… Ctrl+C cancels",
            squad_tui::wizard::Tone::Working,
        ),
        (
            "new_key_check",
            "Checking your key with OpenRouter… Ctrl+C cancels",
            squad_tui::wizard::Tone::Working,
        ),
    ] {
        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);
        squad_tui::wizard::render_key_at_destination(
            &squad_tui::theme::Theme::new(squad_tui::fx::ColorTier::NoColor),
            area,
            &mut buffer,
            if tone == squad_tui::wizard::Tone::Problem {
                0
            } else {
                12
            },
            status,
            tone,
            None,
        );
        let screen = text(&buffer);
        assert_eq!(
            screen.contains("••••"),
            tone != squad_tui::wizard::Tone::Problem
        );
        insta::assert_snapshot!(format!("{name}_80x24"), screen);
    }
}

#[test]
fn model_scan_progress_full_frame() {
    use squad_protocol::config::{LoadOptions, SquadConfig};
    let root = tempfile::tempdir().unwrap();
    let config = SquadConfig::load_with_env(
        &LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        },
        &std::collections::BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
            ("SQUAD_MEMBERS".into(), "a,b,c".into()),
        ]),
    )
    .unwrap();
    let mut startup = squad_tui::startup::StartupScreen::for_setup(&config);
    startup.update(squad_tui::startup::SeatProgress {
        free: true,
        nick: config.agents[0].nick.to_string(),
        result: Ok("ready".into()),
    });
    startup.update(squad_tui::startup::SeatProgress {
        free: true,
        nick: config.agents[1].nick.to_string(),
        result: Err("Timed out; retry scan".into()),
    });
    let area = Rect::new(0, 0, 80, 24);
    let mut buffer = Buffer::empty(area);
    startup.render(area, &mut buffer, Duration::from_secs(3));
    assert!(text(&buffer).contains("> Wait (recommended)"));
    insta::assert_snapshot!("model_scan_progress_80x24", text(&buffer));
}

#[test]
fn accepted_one_model_picker_has_a_recommended_save() {
    for (width, height) in [(80, 24), (120, 36), (160, 50)] {
        let mut picker = picker(false, 1);
        picker.use_ready();
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        picker.render(area, &mut buffer);
        let screen = text(&buffer);
        assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
        assert!(
            screen.contains("Enter saves (recommended)") && screen.contains("Enter Save and open"),
            "{screen}"
        );
        if width == 80 {
            insta::assert_snapshot!("one_model_picker_80x24", screen);
        }
    }
}

#[test]
fn context_repair_recommendation_stays_on_safe_back() {
    let mut picker = picker(false, 0);
    for result in &mut picker.results {
        result.ok = false;
    }
    picker.recovery_recommended = 3;
    picker.selected = 2;
    for (width, height) in [(80, 24), (160, 50)] {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        picker.render(area, &mut buffer);
        let frame = text(&buffer);
        assert!(frame.contains("[b] Back (recommended)"), "{frame}");
        assert_eq!(frame.matches("(recommended)").count(), 1);
        if width == 80 {
            insta::assert_snapshot!("context_repair_back_80x24", frame);
        }
    }
}
