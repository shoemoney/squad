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
async fn resolve_cost_quote(app: &mut App, room: &RoomHandle) -> Option<FollowupQuoteAuthority> {
    checked_menu_quote(app, room)
        .await
        .and_then(|(_, authority, _)| authority)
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
async fn offline_each_menu_option_chains_saves_and_uses_fresh_provider_context() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let room = open(root.path(), &server).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    send(
        &mut app,
        &room,
        "@all EARLIER_PRIVATE_TURN never include this in a follow-up",
    )
    .await;
    settle(&mut app, &room).await;
    send(
        &mut app,
        &room,
        "@all $tournament Design a useful offline marketplace",
    )
    .await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    let initial = app.now_what.result.clone().unwrap();
    assert!(initial.champion.is_some());
    let before = server.chat_bodies().len();
    select(&mut app, &room, 'b').await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    assert!(
        app.now_what
            .result
            .as_ref()
            .unwrap()
            .saved
            .as_ref()
            .unwrap()
            .path
            .ends_with("marketplace-plan-blown-up.md")
    );
    assert!(
        app.now_what
            .menu
            .as_ref()
            .unwrap()
            .options
            .iter()
            .any(|o| o.action == Action::Patch)
    );
    let attacked = app.now_what.result.clone().unwrap();
    select(&mut app, &room, 'p').await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    assert!(
        app.now_what
            .result
            .as_ref()
            .unwrap()
            .saved
            .as_ref()
            .unwrap()
            .path
            .ends_with("marketplace-plan-patched.md")
    );
    let mut grilled = None;
    for (letter, suffix) in [
        ('g', "grilled"),
        ('f', "forged"),
        ('w', "prd"),
        ('a', "chat"),
        ('r', "rematch"),
        ('n', "nancy"),
    ] {
        app.now_what.result = Some(initial.clone());
        app.rebuild_now_what();
        let request_id = select(&mut app, &room, letter).await;
        settle(&mut app, &room).await;
        save(&mut app, &room, root.path()).await;
        let result = app.now_what.result.as_ref().unwrap();
        if letter == 'n' {
            let Some(ContestState::NegativeNancy(state)) = &app.session.contests[&result.id].state
            else {
                panic!("Nancy state");
            };
            assert_eq!(
                result.plan.as_deref(),
                Some(state.finished.as_ref().unwrap().revised_plan.as_str())
            );
        }
        assert!(
            result
                .saved
                .as_ref()
                .unwrap()
                .path
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .ends_with(suffix),
            "{letter}: expected {suffix}; kind={:?}, action={:?}, path={:?}",
            result.kind,
            result.action,
            result.saved.as_ref().map(|saved| &saved.path)
        );
        if letter == 'g' {
            assert_eq!(
                result.id.to_string(),
                request_id.to_string(),
                "Grill retains its admission identity for resume"
            );
            grilled = Some(result.clone());
        }
        if letter == 'w' {
            let request_id = select(&mut app, &room, 'g').await;
            settle(&mut app, &room).await;
            save(&mut app, &room, root.path()).await;
            let grilled_prd = app.now_what.result.as_ref().unwrap();
            assert_eq!(grilled_prd.action, Some(Action::Grill));
            assert_eq!(grilled_prd.id.to_string(), request_id.to_string());
        }
    }
    // Keep the original filename checks intact. This extra PRD follows the
    // one-per-action pass, where collision numbering is expected.
    app.now_what.result = grilled;
    app.rebuild_now_what();
    select(&mut app, &room, 'w').await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    assert_eq!(
        app.now_what.result.as_ref().unwrap().action,
        Some(Action::Prd)
    );
    for request in &server.chat_bodies()[before..] {
        assert!(
            !request["messages"]
                .to_string()
                .contains("EARLIER_PRIVATE_TURN"),
            "old context leaked: {request}"
        );
    }
    let bodies = server.chat_bodies();
    assert!(bodies[before..].iter().any(|r| {
        let text = r["messages"].to_string();
        text.contains("Original question")
            && text.contains("Current best version")
            && text.contains("offline marketplace")
    }));
    app.now_what.result = Some(attacked);
    app.rebuild_now_what();
    key(&mut app, 'q');
    assert!(!app.quit);
    assert_eq!(app.guided.screen, Some(squad_tui::guided::Screen::Offer));
    key(&mut app, 'n');
    assert_eq!(app.guided.screen, Some(squad_tui::guided::Screen::Start));
    assert!(app.now_what.menu.is_none());
    room.shutdown().await.unwrap();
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
async fn dead_end_event_loop_automatically_opens_the_saved_contest_menu() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let room = open(root.path(), &server).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    send(
        &mut app,
        &room,
        "@all $tournament Design an offline marketplace",
    )
    .await;
    settle(&mut app, &room).await;
    let id = app.session.latest_lifecycle().unwrap().id;
    let mut job =
        squad_tui::save::plan(&app.session, None, None, EventId::new(), root.path().into())
            .unwrap();
    job.explicit = Some(root.path().join("already-saved-under-a-custom-name.md"));
    let saved = squad_tui::save::save_artifact(&room, job).await.unwrap();
    app.now_what.saved.insert(id, saved.clone());
    let (tx, mut rx) = tokio::sync::mpsc::channel(2);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let _ = tx
            .send(Ok(Event::Key(KeyEvent::new(
                KeyCode::Down,
                KeyModifiers::NONE,
            ))))
            .await;
    });
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    squad_tui::event_loop::run_with_clipboard(
        &mut app,
        std::sync::Arc::new(room),
        &mut terminal,
        &mut rx,
        &mut Vec::new(),
    )
    .await
    .unwrap();
    assert!(app.quit, "the closed input channel exits after navigation");
    assert!(app.guided.screen.is_none());
    assert!(
        app.now_what.menu.is_some(),
        "the real event loop must open the menu"
    );
    let menu = app.now_what.menu.as_ref().unwrap();
    let navigated = menu.options[menu.selected].action;
    app.rebuild_now_what();
    let default_menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(
        default_menu.options[default_menu.selected].action,
        Action::BlowUp
    );
    assert_eq!(
        navigated,
        Action::Read,
        "Down must navigate the automatically opened result menu"
    );
    assert_eq!(
        app.now_what
            .result
            .as_ref()
            .unwrap()
            .saved
            .as_ref()
            .unwrap()
            .path,
        saved.path
    );
    assert_eq!(
        std::fs::read_dir(root.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
            .count(),
        1
    );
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
async fn realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("large-plans", 0, 0)
        .await
        .unwrap();
    let room = open_sized(root.path(), &server, 5).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    send(
        &mut app,
        &room,
        "@all EARLIER_PRIVATE_TURN must stay private",
    )
    .await;
    settle(&mut app, &room).await;
    send(
        &mut app,
        &room,
        "@all $tournament LARGE_ORIGINAL_QUESTION build a resilient marketplace @judge",
    )
    .await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    let original = app.now_what.result.clone().unwrap();
    assert!(
        original.saved.as_ref().unwrap().markdown.len() > 32_768,
        "{}",
        original.saved.as_ref().unwrap().markdown
    );
    let refs = original
        .chain
        .as_ref()
        .unwrap()
        .references
        .as_ref()
        .unwrap();
    assert_eq!(refs.final_entries.len(), 5);
    let retained = squad_tui::room_adapter::history(&room).await.unwrap();
    let entries: Vec<_> = refs
        .final_entries
        .iter()
        .map(|id| {
            let e = retained.iter().find(|e| e.base.id == *id).unwrap();
            let plan = stored_plan(&e.content).unwrap();
            assert_eq!(plan.split_whitespace().count(), 5000);
            plan
        })
        .collect();
    let champion = original.plan.as_ref().unwrap();
    assert!(entries.contains(champion));
    for letter in ['b', 'n', 'g', 'f', 'w', 'a', 'r'] {
        app.now_what.result = Some(original.clone());
        app.rebuild_now_what();
        let menu = app.now_what.menu.as_ref().unwrap();
        assert_eq!(
            menu.options.iter().map(|o| o.key).collect::<Vec<_>>(),
            ['v', 'b', 'n', 'p', 'g', 'f', 'r', 'a', 'w', 'q']
        );
        for (i, option) in menu.options.iter().enumerate() {
            if option.key == 'p' {
                assert!(
                    menu.unavailable
                        .get(&i)
                        .is_some_and(|s| s.contains("findings"))
                );
            } else {
                assert!(
                    !menu.unavailable.contains_key(&i),
                    "{}: {:?}",
                    option.key,
                    menu.unavailable.get(&i)
                );
            }
        }
        key(&mut app, letter);
        let authority = resolve_cost_quote(&mut app, &room).await;
        if app.now_what.confirmation.is_some() {
            key(&mut app, 'y');
        }
        let request = app.pending.take().expect("large action remains runnable");
        assert!(
            serde_json::to_vec(&request).unwrap().len() < 4096,
            "wire must contain references, not report text"
        );
        let source = if let Some(authority) = authority {
            let Request::FollowupApprove {
                source,
                quote_request_id,
                fingerprint,
                ..
            } = &request
            else {
                panic!("quoted large action must retain its exact receipt")
            };
            assert_eq!(*quote_request_id, authority.quote_request_id);
            assert_eq!(*fingerprint, authority.fingerprint);
            source
        } else {
            let Request::FollowupStart { source, .. } = &request else {
                panic!("unquoted large action remains an ordinary start")
            };
            source
        };
        let content = resolve_saved_followup(source, |id| {
            retained
                .iter()
                .find(|e| e.base.id == id)
                .map(|e| e.content.clone())
        })
        .unwrap();
        if letter == 'r' {
            assert_eq!(
                content.question,
                "LARGE_ORIGINAL_QUESTION build a resilient marketplace"
            );
        } else {
            assert_eq!(&content.plan, champion);
            let material = content.material(source.mode, source.summary);
            assert!(!material.contains("EARLIER_PRIVATE_TURN"));
            for entry in &entries {
                let marker = entry.split_whitespace().next().unwrap();
                assert_eq!(
                    material.contains(marker),
                    letter == 'f' || entry == champion,
                    "{letter}: {marker}"
                );
            }
        }
        let before = server.chat_bodies().len();
        accept_menu_request(&mut app, &room, request).await;
        settle(&mut app, &room).await;
        let bodies = server.chat_bodies();
        assert!(bodies.len() > before, "{letter}: follow-up must start");
        let first = bodies[before]["messages"].to_string();
        assert!(
            first.contains("LARGE_ORIGINAL_QUESTION"),
            "{letter}: original question"
        );
        assert!(!first.contains("EARLIER_PRIVATE_TURN"));
        if letter != 'r' {
            assert!(
                first.contains(champion.split_whitespace().next().unwrap()),
                "{letter}: champion plan reached provider"
            );
        }
        if letter == 'b' {
            save(&mut app, &room, root.path()).await;
            select(&mut app, &room, 'p').await;
            settle(&mut app, &room).await;
            save(&mut app, &room, root.path()).await;
            assert!(
                app.now_what
                    .result
                    .as_ref()
                    .unwrap()
                    .plan
                    .as_ref()
                    .unwrap()
                    .contains("PATCHED_CHAIN_PLAN")
            );
        }
    }
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn standalone_native_prd_can_be_revised_and_admitted_intent_survives_resume() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let room = open(root.path(), &server).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.configure_guidance(&root.path().join("data"), Some(true));
    send(
        &mut app,
        &room,
        "@member0 @member1 @member2 $bass_ackwards_prd STANDALONE_PRD_GOAL a bounded marketplace\n--\nSTARTING_POINT_MARKER",
    )
    .await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    assert!(app.session.snapshot.events.iter().any(|e| matches!(&e.content,EnvelopePayload::BassAckwardsPrdSetup(s) if s.settings["endResult"].as_str().is_some_and(|s|s.contains("STANDALONE_PRD_GOAL")))));
    let rematch_before = server.chat_bodies().len();
    let (repeat, _) = app
        .followup_preview(app.now_what.result.as_ref().unwrap(), Action::Rematch)
        .unwrap();
    assert_eq!(
        repeat.participants.len(),
        3,
        "rematch keeps the explicitly selected cohort"
    );
    select(&mut app, &room, 'r').await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    let bodies = server.chat_bodies();
    assert!(bodies.len() > rematch_before);
    assert!(
        bodies[rematch_before..]
            .iter()
            .all(|b| b["model"] != "fixture/member3")
    );
    assert!(
        bodies[rematch_before..]
            .iter()
            .any(|b| b["messages"].to_string().contains("STARTING_POINT_MARKER"))
    );
    let setups = app
        .session
        .snapshot
        .events
        .iter()
        .filter_map(|e| {
            if let EnvelopePayload::BassAckwardsPrdSetup(s) = &e.content {
                Some(s)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(setups.len(), 2);
    for setup in setups {
        assert!(
            !setup.settings["endResult"]
                .as_str()
                .unwrap()
                .contains("STARTING_POINT_MARKER")
        );
        assert!(
            setup.settings["today"]
                .as_str()
                .unwrap()
                .contains("STARTING_POINT_MARKER")
        );
    }

    let (source, content) = app
        .followup_preview(app.now_what.result.as_ref().unwrap(), Action::Prd)
        .unwrap();
    assert!(content.question.contains("STANDALONE_PRD_GOAL"));
    assert!(content.question.contains("STARTING_POINT_MARKER"));
    let (_, forged) = app
        .followup_preview(app.now_what.result.as_ref().unwrap(), Action::Forge)
        .unwrap();
    assert_eq!(
        forged.final_entries.len(),
        1,
        "standalone saved plan is the final entry"
    );
    assert!(!content.plan.is_empty());
    assert_eq!(source.mode, FollowupMode::Prd);
    // Persist the exact reference intent, then recreate the UI before completion.
    key(&mut app, 'w');
    let _ = resolve_cost_quote(&mut app, &room).await;
    key(&mut app, 'y');
    let request = app.pending.take().unwrap();
    let accepted = room.submit(request).await;
    assert!(
        matches!(accepted, RequestResult::Accepted { .. }),
        "{accepted:?}"
    );
    app.acknowledge(accepted);
    refresh(&mut app, &room).await;
    let mut resumed = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    resumed.configure_guidance(&root.path().join("data"), Some(true));
    refresh(&mut resumed, &room).await;
    resumed.restore_plan_chain_intent();
    assert!(
        resumed.pending.is_none(),
        "resume must not queue a second request"
    );
    assert!(
        resumed.now_what.lineage.is_some(),
        "scripted admission preserves the current chain"
    );
    settle(&mut resumed, &room).await;
    save(&mut resumed, &room, root.path()).await;
    assert!(
        resumed
            .session
            .snapshot
            .events
            .iter()
            .rev()
            .find_map(
                |e| if let EnvelopePayload::BassAckwardsPrdSetup(s) = &e.content {
                    Some(s)
                } else {
                    None
                }
            )
            .unwrap()
            .settings["today"]
            .as_str()
            .unwrap()
            .contains("STARTING_POINT_MARKER")
    );
    assert!(
        resumed
            .followup_preview(resumed.now_what.result.as_ref().unwrap(), Action::Prd)
            .is_ok()
    );
    room.shutdown().await.unwrap();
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
async fn standalone_scripted_results_can_rematch_and_write_prd_from_canonical_setup() {
    for (kind, command, marker) in [
        (
            ContestKind::Forge,
            "@all $forge STANDALONE_FORGE_GOAL build an offline marketplace -- NATIVE_CONSTRAINT no cloud",
            "STANDALONE_FORGE_GOAL",
        ),
        (
            ContestKind::Forecast,
            "@all $forecast STANDALONE_FORECAST_GOAL Will the project launch by 2027-12-31?",
            "STANDALONE_FORECAST_GOAL",
        ),
        (
            ContestKind::Decide,
            "@all $decide STANDALONE_DECIDE_GOAL Choose a database",
            "STANDALONE_DECIDE_GOAL",
        ),
        (
            ContestKind::Rank,
            "@all $rank STANDALONE_RANK_GOAL prioritize user impact\n--\nRepair data loss\nImprove search\nRefresh icons",
            "STANDALONE_RANK_GOAL",
        ),
        (
            ContestKind::Readback,
            "@all $readback STANDALONE_READBACK_GOAL The service stores records and returns an error on failure.",
            "STANDALONE_READBACK_GOAL",
        ),
        (
            ContestKind::Negotiate,
            "@all $negotiate STANDALONE_NEGOTIATE_GOAL Reliable delivery -- Supplier needs cash",
            "STANDALONE_NEGOTIATE_GOAL",
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
        let room = open(root.path(), &server).await;
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        send(
            &mut app,
            &room,
            "@all EARLIER_PRIVATE_NATIVE_TURN do not copy this conversation",
        )
        .await;
        settle(&mut app, &room).await;
        send(&mut app, &room, command).await;
        settle(&mut app, &room).await;
        save(&mut app, &room, root.path()).await;
        let result = app.now_what.result.as_ref().unwrap();
        assert_eq!(result.kind, kind);
        let (source, original) = app.followup_preview(result, Action::Prd).unwrap();
        let question = app
            .session
            .snapshot
            .events
            .iter()
            .find(|e| e.base.id == source.question)
            .unwrap();
        assert!(
            stored_script_setup(&question.content).is_some(),
            "{kind:?}: use the canonical script admission"
        );
        assert!(
            original.question.contains(marker),
            "{kind:?}: original goal"
        );
        assert!(
            !original.plan.is_empty(),
            "{kind:?}: include the actual saved result"
        );
        if kind == ContestKind::Forge {
            assert!(original.question.contains("NATIVE_CONSTRAINT no cloud"));
        }
        if kind == ContestKind::Rank {
            for item in ["Repair data loss", "Improve search", "Refresh icons"] {
                assert!(original.question.contains(item));
            }
        }
        // Native scripts need no ordinary UserMessage; their rematch restores
        // owned task fields from setup, with the original cohort and no paste.
        select(&mut app, &room, 'r').await;
        settle(&mut app, &room).await;
        save(&mut app, &room, root.path()).await;
        let (source, after) = app
            .followup_preview(app.now_what.result.as_ref().unwrap(), Action::Prd)
            .unwrap();
        assert_eq!(
            after.question, original.question,
            "{kind:?}: retain original fields across rematch"
        );
        assert_eq!(source.participants.len(), 4);
        let before = server.chat_bodies().len();
        select(&mut app, &room, 'w').await;
        settle(&mut app, &room).await;
        save(&mut app, &room, root.path()).await;
        let bodies = server.chat_bodies();
        assert!(bodies.len() > before);
        let request = bodies[before]["messages"].to_string();
        assert!(
            request.contains(marker),
            "{kind:?}: goal reaches PRD provider"
        );
        assert!(!request.contains("EARLIER_PRIVATE_NATIVE_TURN"));
        assert!(
            app.now_what
                .menu
                .as_ref()
                .unwrap()
                .options
                .iter()
                .any(|o| o.action == Action::Prd)
        );
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn rate_limited_champion_fails_over_and_guided_chain_saves_prd() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("patch-champion-429", 0, 0)
        .await
        .unwrap();
    let room = open_with_limit(root.path(), &server, 4, 0.).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session_id = Some("00000000-0000-4000-8000-000000000009".into());
    app.configure_guidance(&root.path().join("data"), Some(false));
    send(&mut app, &room, "@all $tournament Design a bounded queue").await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    for letter in ['b', 'p', 'n', 'w'] {
        select(&mut app, &room, letter).await;
        settle(&mut app, &room).await;
        save(&mut app, &room, root.path()).await;
        if letter == 'p' {
            assert!(
                app.session
                    .contest_call_details()
                    .contains("patching instead")
            );
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(app.transient.as_ref().unwrap().contains("patching instead"));
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
                Duration::ZERO,
            );
        }
    }
    assert!(app.session.snapshot.events.iter().any(|e| matches!(&e.content, EnvelopePayload::SystemNotice(n) if n.code.as_str()=="MODEL_FAILOVER" && n.text.as_str().contains("patching instead"))));
    let result = app.now_what.result.as_ref().unwrap();
    assert_eq!(result.kind, ContestKind::BassAckwardsPrd);
    assert!(result.saved.as_ref().unwrap().path.is_file());
    let saved = std::fs::read_to_string(&result.saved.as_ref().unwrap().path).unwrap();
    assert!(
        !saved.contains("00000000-0000-4000-8000-000000000009")
            && !saved
                .lines()
                .any(|line| line.starts_with("Reference: `squad -r ")),
        "an unmanaged PRD must not publish a resume command for a display-only session ID"
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn every_patch_member_rate_limited_returns_to_failure_menu() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("patch-all-429", 0, 0)
        .await
        .unwrap();
    let room = open_with_limit(root.path(), &server, 4, 0.).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.configure_guidance(&root.path().join("data"), Some(false));
    send(&mut app, &room, "@all $tournament Design a bounded queue").await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    select(&mut app, &room, 'b').await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    select(&mut app, &room, 'p').await;
    settle(&mut app, &room).await;
    assert!(
        app.prepare_now_what().is_none(),
        "a failed patch has no plan to save"
    );
    let menu = app.now_what.menu.as_ref().expect("failure options");
    assert!(menu.options.iter().any(|o| o.action == Action::Models));
    assert!(
        menu.options
            .iter()
            .any(|o| o.action == Action::Back || o.action == Action::Leave)
    );
    assert_eq!(app.session.snapshot.events.iter().filter(|e| matches!(&e.content, EnvelopePayload::SystemNotice(n) if n.code.as_str()=="MODEL_FAILOVER")).count(), 3);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn saved_budget_refusal_offers_a_computed_roster_raise_and_back() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let room = open(root.path(), &server).await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.configure_guidance(&root.path().join("data"), Some(false));
    send(&mut app, &room, "@all $tournament Design a bounded queue").await;
    settle(&mut app, &room).await;
    save(&mut app, &room, root.path()).await;
    let (source, _) = app
        .followup_preview(app.now_what.result.as_ref().unwrap(), Action::BlowUp)
        .unwrap();
    async fn quote(room: &RoomHandle, source: SavedFollowup) -> DebateEstimate {
        let result = room
            .submit(Request::FollowupQuote {
                request_id: EventId::new(),
                source,
            })
            .await;
        let RequestResult::Internal(InternalResult::FollowupQuote {
            estimate,
            approval: Some(_),
        }) = result
        else {
            panic!("{result:?}");
        };
        estimate
    }
    // An expensive fourth entrant makes the full roster's likely cost exceed
    // the complete three-member maximum. This is a genuine refusal under the
    // remaining-balance cap policy, while roster reduction fully fits.
    let store = squad_store::Store::open(root.path().join("data/squad.db")).unwrap();
    let expensive = format!("fixture/{}", source.participants.last().unwrap());
    store
        .call(move |db| {
            let raw: String = db.query_row(
                "SELECT pricing_json FROM catalog WHERE slug=?",
                [&expensive],
                |row| row.get(0),
            )?;
            let mut prices: serde_json::Value = serde_json::from_str(&raw)?;
            for key in ["prompt", "completion", "internal_reasoning", "request"] {
                if let Some(value) = prices.get(key).cloned() {
                    let amount = value
                        .as_str()
                        .and_then(|value| value.parse::<f64>().ok())
                        .or_else(|| value.as_f64())
                        .unwrap();
                    prices[key] = (amount * 1000.).to_string().into();
                }
            }
            db.execute(
                "UPDATE catalog SET pricing_json=? WHERE slug=?",
                [prices.to_string(), expensive],
            )?;
            Ok(())
        })
        .unwrap();
    let original = quote(&room, source.clone()).await;
    let mut two = source.clone();
    two.participants.truncate(3);
    two.leader = two.participants.first().cloned();
    let reduced = quote(&room, two).await;
    assert!(reduced.reserved_usd < original.reserved_usd);
    assert!(
        original.estimated_usd > reduced.reserved_usd,
        "fixture must refuse the full likely cost while fully covering the reduced roster"
    );
    let remaining = (original.estimated_usd + reduced.reserved_usd) / 2.;
    let day = room.state().await.daily_spend.day;
    let spend_day = day.clone();
    store
        .call(move |db| {
            db.execute(
                "UPDATE spend_daily SET spent_micros=? WHERE day=?",
                (((200. - remaining) * 1e6).ceil() as i64, &spend_day),
            )?;
            Ok(())
        })
        .unwrap();
    let result = room
        .submit(Request::FollowupStart {
            request_id: EventId::new(),
            source: source.clone(),
        })
        .await;
    let RequestResult::Rejected { error, .. } = &result else {
        panic!("{result:?}");
    };
    assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
    assert!(error.text.as_str().starts_with("This step may cost up to"));
    assert!(!error.text.as_str().contains("Daily max"));
    let recovery = error.recovery.as_ref().unwrap();
    assert_eq!(recovery.options.len(), 3);
    assert!(!recovery.options[0].selected);
    assert!(recovery.options[2].selected);
    assert_eq!(
        recovery
            .options
            .iter()
            .filter(|option| option.selected)
            .count(),
        1
    );
    assert_eq!(recovery.options[0].action, RecoveryAction::Submit);
    let fitted: SavedFollowup =
        serde_json::from_str(recovery.options[0].draft.as_ref().unwrap()).unwrap();
    let fitted_quote = quote(&room, fitted).await;
    assert!(fitted_quote.reserved_usd <= fitted_quote.remaining_usd);
    assert_eq!(recovery.options[1].action, RecoveryAction::RaiseLimit);
    assert_eq!(recovery.options[2].action, RecoveryAction::Cancel);
    let limit: i64 = recovery.options[1].draft.as_ref().unwrap().parse().unwrap();
    let raise = Request::RaiseDailyLimit {
        request_id: EventId::new(),
        limit_micros: limit,
    };
    assert!(matches!(
        room.submit(raise.clone()).await,
        RequestResult::Accepted { .. }
    ));
    assert!(
        matches!(room.submit(raise).await, RequestResult::Accepted { .. }),
        "a duplicate approval returns its original receipt"
    );
    assert_eq!(room.state().await.daily_spend.limit_usd, limit as f64 / 1e6);
    // Approval belongs to the room's writer connection; this separate writer
    // still honors its lower configured cap rather than a persisted higher one.
    assert_eq!(
        store
            .call(move |db| squad_store::accounting::effective_daily_max(db, &day, 200_000_000))
            .unwrap(),
        200_000_000
    );
    assert_eq!(
        store
            .call(move |db| squad_store::accounting::effective_daily_max(
                db,
                "2099-01-01",
                200_000_000
            ))
            .unwrap(),
        200_000_000
    );
    let result = room
        .submit(Request::FollowupStart {
            request_id: EventId::new(),
            source,
        })
        .await;
    assert!(
        matches!(
            result,
            RequestResult::Accepted { .. } | RequestResult::PendingConfirmation { .. }
        ),
        "{result:?}"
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
