#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    now_what::Action,
    session::RoomPort,
};
use std::{collections::BTreeMap, time::Duration};
fn key(app: &mut App, c: char) {
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
async fn open(root: &std::path::Path, server: &offline::OfflineServer) -> RoomHandle {
    open_sized(root, server, 4).await
}
async fn open_sized(
    root: &std::path::Path,
    server: &offline::OfflineServer,
    members: usize,
) -> RoomHandle {
    open_with_limit(root, server, members, 200.).await
}
async fn open_with_limit(
    root: &std::path::Path,
    server: &offline::OfflineServer,
    members: usize,
    limit: f64,
) -> RoomHandle {
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(root.join("data")),
        working_dir: root.into(),
        config_dir: None,
        default_data_dir: root.join("data"),
    };
    let mut cfg = SquadConfig::load_with_env(
        &options,
        &BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
            ("SQUAD_ROUNDS".into(), "1".into()),
            ("SQUAD_PLAN_WORDS".into(), "10000".into()),
            ("SQUAD_PING".into(), "off".into()),
        ]),
    )
    .unwrap();
    cfg.agents = (0..members)
        .map(|i| config::AgentConfig {
            nick: format!("member{i}").parse().unwrap(),
            model: format!("fixture/member{i}"),
            persona: String::new(),
            reasoning_effort: None,
        })
        .collect();
    cfg.judge.model = "fixture/judge".into();
    cfg.budget.daily_max_usd = limit;
    cfg.budget.debate_confirm_usd = 100.;
    RoomHandle::open_with_client(
        cfg,
        "main",
        OpenMode::Interactive,
        OpenRouterClient::new(&server.base_url, "fixture-key").unwrap(),
    )
    .await
    .unwrap()
}
async fn refresh(app: &mut App, room: &RoomHandle) {
    app.session.restore(RoomPort::state(room).await);
}
async fn send(app: &mut App, room: &RoomHandle, text: &str) {
    refresh(app, room).await;
    let request = squad_tui::validation::request(
        text,
        &Default::default(),
        &app.session.snapshot.context,
        EventId::new(),
    )
    .unwrap();
    let result = room.submit(request).await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
}
async fn settle(app: &mut App, room: &RoomHandle) {
    squad_test_support::timeout(Duration::from_secs(45), "menu follow-up terminal", async {
    // Subscribe before the initial snapshot, then use the same incremental
    // reducer as the live UI. Replaying the entire growing saved history after
    // every commit made this observer compete with the workflow it measured.
    let mut feed = room.subscribe();
    let mut queue = FxQueue::new();
    refresh(app, room).await;
    let mut authoritative = true;
    loop {
        if let Some(pick) = app.session.pick.as_ref() {
            let request = Request::ContestPick {
                request_id: EventId::new(),
                contest_id: pick.request.contest_id,
                nicks: pick
                    .request
                    .eligible
                    .iter()
                    .take(pick.request.required_picks as usize)
                    .cloned()
                    .collect(),
            };
            authoritative = false;
            let result = room.submit(request).await;
            assert!(
                matches!(result, RequestResult::Accepted { .. }),
                "{result:?}"
            );
        }
        if let Some(pending) = app.session.snapshot.context.pending_human.as_ref() {
            authoritative = false;
            let result = room
                .submit(Request::HumanAnswer {
                    request_id: EventId::new(),
                    contest_id: pending.contest_id,
                    expected_state_version: pending.state_version,
                    text: None,
                })
                .await;
            assert!(
                matches!(result, RequestResult::Accepted { .. }),
                "{result:?}"
            );
        }
        let busy = app
            .session
            .snapshot
            .events
            .iter()
            .filter_map(|e| {
                if let EnvelopePayload::WorkState(w) = &e.content {
                    Some((w.work_id, w.status.clone()))
                } else {
                    None
                }
            })
            .collect::<BTreeMap<_, _>>()
            .values()
            .any(|s| matches!(s, WorkStatus::Queued | WorkStatus::Running));
        let reply_seen=app.now_what.pending_reply.is_none_or(|(_,trigger)|app.session.snapshot.events.iter().any(|e|matches!(&e.content,EnvelopePayload::WorkState(w) if w.trigger_event_id==trigger)));
        let terminal_seen = app
            .session
            .latest_lifecycle()
            .is_none_or(|l| l.status.is_terminal());
        if terminal_seen
            && !app.session.active_contest()
            && !busy
            && reply_seen
            && app.replies_in_progress() == 0
            && app
                .session
                .snapshot
                .participants
                .iter()
                .all(|p| p.queue_depth == 0)
        {
            if authoritative {
                return;
            }
            // The final decision still checks an authoritative full snapshot
            // inside the original total limit, including every readiness guard.
            refresh(app, room).await;
            authoritative = true;
            continue;
        }
        match feed.recv().await {
            Ok(item) => { app.session.reduce(item, FeedOrigin::Live, Duration::ZERO, &mut queue); }
            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                refresh(app, room).await;
                authoritative = true;
                continue;
            }
            Err(error) => panic!("menu follow-up feed closed: {error}"),
        }
        loop {
            match feed.try_recv() {
                Ok(item) => { app.session.reduce(item, FeedOrigin::Live, Duration::ZERO, &mut queue); }
                Err(tokio::sync::broadcast::error::TryRecvError::Lagged(_)) => refresh(app, room).await,
                Err(tokio::sync::broadcast::error::TryRecvError::Empty | tokio::sync::broadcast::error::TryRecvError::Closed) => break,
            }
        }
        authoritative = false;
    }
    }).await.unwrap_or_else(|error| panic!("menu follow-up exceeded its total completion limit: {error}; lifecycle={:?}; pick={}; pending_human={}; replies={}; events={}",app.session.latest_lifecycle(),app.session.pick.is_some(),app.session.snapshot.context.pending_human.is_some(),app.replies_in_progress(),app.session.snapshot.events.len()));
}

async fn save(app: &mut App, room: &RoomHandle, root: &std::path::Path) {
    let (id, mut job) = app.prepare_now_what().unwrap_or_else(|| {
        panic!(
            "terminal result schedules save; pending={:?}, lifecycle={:?}",
            app.now_what.pending_reply,
            app.session.latest_lifecycle()
        )
    });
    job.cwd = root.into();
    if job.explicit.is_none() {
        job.explicit = Some(root.join("marketplace-plan.md"));
    }
    let saved = squad_tui::save::save_once(room, job).await;
    assert!(saved.is_ok(), "{saved:?}");
    app.finish_now_what_save(id, saved);
    assert!(app.now_what.menu.is_some());
    if let Some(dir) = std::env::var_os("SQUAD_M2_CAPTURE_DIR") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let label = app.now_what.result.as_ref().unwrap();
        let name = format!(
            "fixture-{}-{}.txt",
            label.kind.as_str(),
            label.action.map_or("end", |a| a.suffix())
        );
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let text = (0..24)
            .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(dir.join(name), text + "\n").unwrap();
    }
}
fn draw_review(app: &mut App) {
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 36)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
}
async fn accept_menu_request(app: &mut App, room: &RoomHandle, request: Request) {
    let quoted_approval = matches!(request, Request::FollowupApprove { .. });
    let mut result = room.submit(request).await;
    if let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = &result
    {
        // A changed frozen bound needs one new explained review; a matching
        // quote approval is covered by the dedicated one-confirmation replay.
        assert!(plan.confirmation_required);
        assert!(
            plan.estimate.estimated_usd.is_finite()
                && plan.estimate.reserved_usd >= plan.estimate.estimated_usd
        );
        let contest_id = plan.contest_id;
        let plan_id = plan.plan_id;
        let reason = plan.settings["approvalReviewReason"]
            .as_str()
            .map(str::to_owned);
        let confirm = if quoted_approval {
            assert!(
                reason.is_some(),
                "a repeated review must explain the changed quote: kind={:?} calls={} max={:.6}",
                plan.kind,
                plan.estimate.model_calls,
                plan.estimate.reserved_usd
            );
            let enter_runs = squad_tui::widgets::preflight::PreflightView {
                plan: PendingPreflight::Contest(plan.clone()),
                pending: false,
            }
            .enter_runs(app.confirmation_limit_usd);
            app.acknowledge(result);
            draw_review(app);
            app.handle(
                Event::Key(KeyEvent::new(
                    if enter_runs {
                        KeyCode::Enter
                    } else {
                        KeyCode::Char('y')
                    },
                    KeyModifiers::NONE,
                )),
                Duration::ZERO,
            );
            let Some(Request::ContestConfirm {
                contest_id: actual,
                plan_id: actual_plan,
                request_id,
            }) = app.pending.take()
            else {
                panic!("a drawn changed-bound review must accept explicit approval")
            };
            assert_eq!(actual, contest_id);
            assert_eq!(actual_plan, plan_id);
            Request::ContestConfirm {
                request_id,
                contest_id: actual,
                plan_id: actual_plan,
            }
        } else {
            app.acknowledge(result);
            Request::ContestConfirm {
                request_id: EventId::new(),
                contest_id,
                plan_id,
            }
        };
        result = room.submit(confirm).await;
    }
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    app.acknowledge(result);
}
async fn checked_menu_quote(
    app: &mut App,
    room: &RoomHandle,
) -> Option<(
    DebateEstimate,
    Option<FollowupQuoteAuthority>,
    SavedFollowup,
)> {
    if !matches!(app.pending, Some(Request::FollowupQuote { .. })) {
        return None;
    }
    let quote_request = app.pending.take().unwrap();
    let Request::FollowupQuote { request_id, source } = &quote_request else {
        unreachable!()
    };
    let expected = *request_id;
    let source = source.clone();
    let before = room.page_events(None, 500).await.unwrap().len();
    let result = room.submit(quote_request).await;
    let RequestResult::Internal(InternalResult::FollowupQuote { estimate, approval }) = &result
    else {
        panic!("expected actual cost quote: {result:?}");
    };
    match (&source.mode, approval) {
        (FollowupMode::Patch, None) => {
            assert!(app.now_what.quote_pending);
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(
                app.pending.is_none(),
                "Patch cannot dispatch before its read-only price is acknowledged"
            );
        }
        (FollowupMode::Patch, Some(_)) => {
            panic!("ordinary Patch must not manufacture contest quote authority")
        }
        (_, Some(authority)) => assert_eq!(
            authority.quote_request_id, expected,
            "authoritative receipt must belong to this exact quote request"
        ),
        (_, None) => {
            panic!("non-Patch stage is missing its authoritative quote receipt: {result:?}")
        }
    }
    let estimate = estimate.clone();
    let authority = approval.clone();
    assert_eq!(
        room.page_events(None, 500).await.unwrap().len(),
        before,
        "quote commits no events"
    );
    app.acknowledge(result);
    assert!(
        app.pending.is_none(),
        "receiving a quote never approves provider work"
    );
    draw_review(app);
    Some((estimate, authority, source))
}
async fn select(app: &mut App, room: &RoomHandle, letter: char) -> EventId {
    key(app, letter);
    let (quote, authority, quoted_source) = match checked_menu_quote(app, room).await {
        Some((estimate, authority, source)) => (Some(estimate), authority, Some(source)),
        None => (None, None, None),
    };
    if app.now_what.confirmation == Some(Action::Patch) {
        assert!(
            quoted_source
                .as_ref()
                .is_some_and(|source| source.mode == FollowupMode::Patch),
            "Patch confirmation requires its actual numeric quote, never the sample-price fallback"
        );
    }
    if app.now_what.confirmation.is_some() {
        // A Patch holds its funded whole-plan allowance, so its reservation can
        // exceed the contest confirmation limit; then the menu asks for Y, not Enter.
        let needs_y = app.now_what.menu.as_ref().is_some_and(|menu| {
            menu.title
                .iter()
                .any(|line| line.starts_with("Approval needs Y"))
        });
        if !needs_y
            && quoted_source
                .as_ref()
                .is_some_and(|source| source.mode == FollowupMode::Patch)
        {
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
                Duration::ZERO,
            );
        } else {
            key(app, 'y');
        }
    }
    let request = app.pending.take().unwrap_or_else(|| panic!("menu action {letter} queues request; menu={:?}; notice={:?}; confirmation={:?}; reading={}", app.now_what.menu.as_ref().map(|menu| (&menu.title, menu.selected, &menu.unavailable)),app.notice,app.now_what.confirmation,app.now_what.reading));
    let authoritative = authority.is_some();
    let request_id = if let Some(authority) = authority {
        let Request::FollowupApprove {
            request_id,
            quote_request_id,
            fingerprint,
            ..
        } = &request
        else {
            panic!("a quoted action must approve its exact authoritative plan")
        };
        assert_eq!(*quote_request_id, authority.quote_request_id);
        assert_eq!(*fingerprint, authority.fingerprint);
        *request_id
    } else {
        let Request::FollowupStart { request_id, source } = &request else {
            panic!("an ordinary Patch quote or unquoted sample cannot manufacture authority")
        };
        if let Some(quoted_source) = &quoted_source {
            assert_eq!(quoted_source.mode, FollowupMode::Patch);
            assert_eq!(
                source, quoted_source,
                "explicit Enter must start the exact saved Patch source whose price was displayed"
            );
        }
        *request_id
    };
    accept_menu_request(app, room, request).await;
    if let Some(quote) = quote.filter(|_| authoritative) {
        let admitted = room
            .page_events(None, 500)
            .await
            .unwrap()
            .into_iter()
            .rev()
            .filter(|event| event.base.correlation_id == request_id)
            .find_map(|e| match e.content {
                EnvelopePayload::ContestPreflight(p) => Some(p.estimate),
                EnvelopePayload::TournamentPreflight(p) => Some(p.base.estimate),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            (quote.reserved_usd * 100.0).ceil(),
            (admitted.reserved_usd * 100.0).ceil(),
            "{letter}: quote and this request's actual admission agree to the cent"
        );
        assert_eq!(quote.estimated_usd, admitted.estimated_usd);
    }
    request_id
}
#[tokio::test]
async fn offline_debate_rematch_collects_fresh_answers_from_the_same_models() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let room = open(root.path(), &server).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    send(
        &mut app,
        &room,
        "@all $debate Design an offline marketplace @judge",
    )
    .await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    let before = server.chat_bodies().len();
    select(&mut app, &room, 'r').await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    assert!(server.chat_bodies().len() > before);
    assert!(app.now_what.result.as_ref().unwrap().champion.is_some());
    let result = app.now_what.result.as_ref().unwrap();
    let mut latest = std::collections::BTreeMap::new();
    for event in &app.session.snapshot.events {
        if let EnvelopePayload::DebateTurn(turn) = &event.content
            && turn.debate_id.to_string() == result.id.to_string()
            && matches!(turn.outcome, DebateTurnOutcome::Completed { .. })
        {
            latest.insert(turn.speaker.clone(), event.base.id);
        }
    }
    let (source, content) = app.followup_preview(result, Action::Forge).unwrap();
    assert_eq!(latest.len(), result.members.len());
    assert!(
        latest.len() >= 2,
        "Forge receives the competing debaters, not only the winner"
    );
    assert_eq!(
        source.final_entries,
        latest.into_values().collect::<Vec<_>>()
    );
    assert_eq!(content.final_entries.len(), result.members.len());
    let before_forge = server.chat_bodies().len();
    select(&mut app, &room, 'f').await;
    settle(&mut app, &room).await;
    let bodies = server.chat_bodies();
    assert!(bodies.len() > before_forge);
    let setup = app
        .session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|event| {
            if let EnvelopePayload::ForgeSetup(setup) = &event.content {
                Some(setup)
            } else {
                None
            }
        })
        .expect("Forge stores its complete authorized brief");
    assert_eq!(
        setup.settings["brief"],
        content.material(FollowupMode::Forge, false)
    );
    let request = bodies[before_forge]["messages"]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|message| {
            message["content"]
                .as_str()
                .and_then(|text| text.split_once("Authorized input: ").map(|(_, json)| json))
        })
        .expect("provider receives Forge's authorized data");
    let authorized = serde_json::Deserializer::from_str(request)
        .into_iter::<serde_json::Value>()
        .next()
        .unwrap()
        .unwrap();
    let brief = authorized["brief"].as_str().unwrap();
    assert!(brief.contains("Design an offline marketplace"));
    assert_eq!(
        brief.matches("CURRENT_TURN_").count(),
        content.final_entries.len()
    );
    for i in 0..content.final_entries.len() {
        // The fixture's turn markers contain member identities. Forge's existing
        // blind projection removes those names while retaining every final turn.
        assert!(
            brief.contains(&format!(
                "Entry {}:\nCURRENT_TURN_fixture/[redacted]",
                i + 1
            )),
            "{brief}"
        );
    }
    assert!(!brief.contains("member0") && !brief.contains("member1"));
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn failed_offline_contest_has_recovery_menu_and_no_impossible_save_option() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("auth-401", 0, 0)
        .await
        .unwrap();
    let room = open(root.path(), &server).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    send(
        &mut app,
        &room,
        "@all $tournament Design an offline marketplace",
    )
    .await;
    settle(&mut app, &room).await;
    assert!(app.prepare_now_what().is_none());
    let menu = app.now_what.menu.as_ref().expect("failure menu");
    assert!(menu.options.iter().any(|o| o.action == Action::Rematch));
    assert!(menu.options.iter().any(|o| o.action == Action::Models));
    assert!(!menu.options.iter().any(|o| o.action == Action::Save));
    if let Some(dir) = std::env::var_os("SQUAD_M2_CAPTURE_DIR") {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let text = (0..24)
            .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("normal prompt; result kept"));
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("fixture-failed-end.txt"), text + "\n").unwrap();
    }
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(!app.quit);
    assert_eq!(app.guided.screen, Some(squad_tui::guided::Screen::Start));
    assert!(app.now_what.menu.is_none());
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn full_and_short_plan_chains_write_prd_from_saved_context_after_resume() {
    for full in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
        let room = open(root.path(), &server).await;
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.configure_guidance(&root.path().join("data"), Some(false));
        send(
            &mut app,
            &room,
            "@all EARLIER_PRIVATE_TURN excluded from the plan chain",
        )
        .await;
        settle(&mut app, &room).await;
        send(
            &mut app,
            &room,
            "@all $tournament ORIGINAL_CHAIN_QUESTION design a bounded marketplace",
        )
        .await;
        settle(&mut app, &room).await;
        save(&mut app, &room, root.path()).await;
        assert!(
            app.now_what
                .menu
                .as_ref()
                .unwrap()
                .options
                .iter()
                .any(|o| o.action == Action::Prd)
        );
        if full {
            for step in ['b', 'n'] {
                select(&mut app, &room, step).await;
                settle(&mut app, &room).await;
                save(&mut app, &room, root.path()).await;
                assert!(
                    app.now_what
                        .menu
                        .as_ref()
                        .unwrap()
                        .options
                        .iter()
                        .any(|o| o.action == Action::Prd)
                );
            }
            let before = app.now_what.result.as_ref().unwrap().chain.clone().unwrap();
            assert!(
                before.findings.len() >= 2,
                "typed attack/Nancy findings retained: {:?}",
                before.findings
            );
            let mut resumed =
                App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
            refresh(&mut resumed, &room).await;
            resumed.configure_guidance(&root.path().join("data"), Some(false));
            resumed.rebuild_now_what();
            assert_eq!(
                resumed
                    .now_what
                    .result
                    .as_ref()
                    .unwrap()
                    .chain
                    .as_ref()
                    .unwrap()
                    .id,
                before.id
            );
            app = resumed;
            select(&mut app, &room, 'p').await;
            settle(&mut app, &room).await;
            save(&mut app, &room, root.path()).await;
            let chain = app
                .now_what
                .result
                .as_ref()
                .unwrap()
                .chain
                .as_ref()
                .unwrap();
            assert!(chain.plan.contains("PATCHED_CHAIN_PLAN"), "{}", chain.plan);
            assert!(
                chain
                    .findings
                    .iter()
                    .any(|f| f.handling.starts_with("accepted:"))
            );
            assert_eq!(
                app.now_what.menu.as_ref().unwrap().options
                    [app.now_what.menu.as_ref().unwrap().selected]
                    .action,
                Action::Prd,
                "Nancy already ran; retain open findings and advance to the PRD"
            );
            assert!(
                app.now_what
                    .menu
                    .as_ref()
                    .unwrap()
                    .options
                    .iter()
                    .any(|row| row.action == Action::Prd),
                "Nancy already ran; retain open findings and offer the PRD"
            );
        }
        if full {
            let (_, content) = app
                .followup_preview(app.now_what.result.as_ref().unwrap(), Action::Prd)
                .unwrap();
            assert!(
                !content.findings.is_empty(),
                "canonical ledger missing: {:?}",
                app.now_what.result.as_ref().unwrap().chain
            );
        }
        let before = server.chat_bodies().len();
        select(&mut app, &room, 'w').await;
        settle(&mut app, &room).await;
        save(&mut app, &room, root.path()).await;
        let result = app.now_what.result.as_ref().unwrap();
        assert_eq!(result.kind, ContestKind::BassAckwardsPrd);
        assert_eq!(result.action, Some(Action::Prd));
        assert!(
            result
                .saved
                .as_ref()
                .unwrap()
                .path
                .to_string_lossy()
                .contains("-prd.md")
        );
        let menu = app.now_what.menu.as_ref().unwrap();
        assert!(menu.title[0].starts_with("Models:"));
        assert!(menu.title[1].contains("PRD saved:"));
        assert!(
            menu.options
                .iter()
                .any(|o| o.key == 'w' && o.label == "Revise the PRD")
        );
        assert!(menu.options.iter().any(|o| o.action == Action::BlowUp));
        assert!(menu.options.iter().any(|o| o.action == Action::Nancy));
        let requests = server.chat_bodies();
        let bodies = requests[before..]
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(bodies.contains("ORIGINAL_CHAIN_QUESTION"));
        assert!(
            !bodies.contains("EARLIER_PRIVATE_TURN"),
            "private chat leaked"
        );
        if full {
            for marker in [
                "PATCHED_CHAIN_PLAN",
                "Finding ledger",
                "accepted:",
                "fixed:",
                "Saved evidence",
            ] {
                assert!(bodies.contains(marker), "missing {marker}");
            }
        }
        key(&mut app, 'q');
        assert!(!app.quit);
        assert!(app.now_what.menu.is_none());
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn cancelled_rematch_keeps_original_final_entries_for_forge() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let room = open(root.path(), &server).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    send(
        &mut app,
        &room,
        "@all $tournament Keep the accepted plans after a cancelled rematch @judge",
    )
    .await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    let retained = squad_tui::room_adapter::history(&room).await.unwrap();
    let forge_source = |app: &App| {
        let result = app.now_what.result.as_ref().unwrap();
        let source = squad_tui::followup_sources::source(
            result,
            Action::Forge,
            &app.session.snapshot.context,
        )
        .unwrap();
        let content = resolve_saved_followup(&source, |id| {
            retained
                .iter()
                .find(|e| e.base.id == id)
                .map(|e| e.content.clone())
        })
        .unwrap();
        (source, content)
    };
    let (original_source, original) = forge_source(&app);
    assert_eq!(original.final_entries.len(), 4);
    let before = server.chat_bodies().len();
    key(&mut app, 'r');
    let quote_request = app
        .pending
        .take()
        .expect("rematch opens a readonly authoritative quote");
    let Request::FollowupQuote {
        source: legacy_source,
        ..
    } = &quote_request
    else {
        panic!("rematch must quote before approval")
    };
    let legacy_source = legacy_source.clone();
    let quote_result = room.submit(quote_request).await;
    assert!(
        matches!(
            &quote_result,
            RequestResult::Internal(InternalResult::FollowupQuote {
                approval: Some(_),
                ..
            })
        ),
        "{quote_result:?}"
    );
    app.acknowledge(quote_result);
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(
        app.pending.is_none(),
        "Esc cancels the quote without approving a stage"
    );
    let (after_quote_source, after_quote_cancel) = forge_source(&app);
    assert_eq!(
        after_quote_source.final_entries,
        original_source.final_entries
    );
    assert_eq!(after_quote_cancel.final_entries, original.final_entries);
    assert_eq!(
        server.chat_bodies().len(),
        before,
        "quote cancellation starts no provider work"
    );
    // Keep the original backend cancellation contract as a separate control:
    // a legacy unapproved start still exposes its frozen Pending plan.
    let result = room
        .submit(Request::FollowupStart {
            request_id: EventId::new(),
            source: legacy_source,
        })
        .await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = &result
    else {
        panic!("frozen rematch ceiling must be reviewed: {result:?}")
    };
    let cancel = Request::ContestCancel {
        request_id: EventId::new(),
        contest_id: plan.contest_id,
        plan_id: plan.plan_id,
    };
    app.acknowledge(result);
    let result = room.submit(cancel).await;
    assert!(matches!(result, RequestResult::Accepted { .. }));
    app.acknowledge(result);
    settle(&mut app, &room).await;
    let _ = app.prepare_now_what();
    let (after_source, after) = forge_source(&app);
    assert_eq!(after_source.final_entries, original_source.final_entries);
    assert_eq!(after.final_entries, original.final_entries);
    assert_eq!(
        server.chat_bodies().len(),
        before,
        "cancel starts no provider work"
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn unavailable_free_tournament_judge_is_replaced_in_the_same_round_slot() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("judge-429", 0, 0)
        .await
        .unwrap();
    let room = open_with_limit(root.path(), &server, 4, 0.).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.configure_guidance(&root.path().join("data"), Some(false));
    send(&mut app, &room, "@all $tournament Design a bounded queue").await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    assert!(app.session.snapshot.events.iter().any(|e|matches!(&e.content,EnvelopePayload::SystemNotice(n) if n.code.as_str()=="MODEL_FAILOVER")));
    let rankings = app
        .session
        .snapshot
        .events
        .iter()
        .filter_map(|e| {
            if let EnvelopePayload::TournamentRanking(r) = &e.content {
                Some(r)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert!(!rankings.is_empty());
    assert!(
        rankings.iter().all(|r| r.replay == 0),
        "judge replacement must not replay entrant answers"
    );
    assert_eq!(
        app.now_what.result.as_ref().unwrap().status,
        squad_tui::session::LifecycleStatus::Complete
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn failed_nancy_retry_recovers_the_committed_admission_without_pending_ui_state() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("nancy-all-format", 0, 0)
        .await
        .unwrap();
    let room = open(root.path(), &server).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    send(
        &mut app,
        &room,
        "@all $tournament Synthetic original question",
    )
    .await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    let admitted = squad_tui::followup_sources::source(
        app.now_what.result.as_ref().unwrap(),
        Action::Nancy,
        &app.session.snapshot.context,
    )
    .unwrap();
    let material = resolve_saved_followup(&admitted, |id| {
        app.session
            .snapshot
            .events
            .iter()
            .find(|e| e.base.id == id)
            .map(|e| e.content.clone())
    })
    .unwrap()
    .material(admitted.mode, admitted.summary);
    let response = room
        .submit(Request::FollowupStart {
            request_id: EventId::new(),
            source: admitted.clone(),
        })
        .await;
    assert!(
        matches!(response, RequestResult::Accepted { .. }),
        "{response:?}"
    );
    settle(&mut app, &room).await;
    // A completely new UI has no pending request or inherited chain intent.
    let mut resumed = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    refresh(&mut resumed, &room).await;
    assert!(resumed.now_what.pending_request.is_none());
    let _job = resumed
        .prepare_now_what()
        .expect("failed Nancy schedules a partial save");
    let result = resumed.now_what.result.as_ref().unwrap();
    assert_eq!(result.status, squad_tui::session::LifecycleStatus::Failed);
    assert_eq!(result.repeat, Some(admitted.clone()));
    let (retry, content) = resumed.followup_preview(result, Action::Rematch).unwrap();
    assert_eq!(content.material(retry.mode, retry.summary), material);
    assert_eq!(retry.plan, admitted.plan);
    let quote = room
        .submit(Request::FollowupQuote {
            request_id: EventId::new(),
            source: retry,
        })
        .await;
    assert!(
        matches!(
            quote,
            RequestResult::Internal(InternalResult::FollowupQuote { .. })
        ),
        "{quote:?}"
    );
    room.shutdown().await.unwrap();
}
