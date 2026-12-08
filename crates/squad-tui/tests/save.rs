use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::{parser::RecordSummary, *};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    save::{self, SaveJob},
    session::{RoomError, RoomFeed, RoomFuture, RoomPort, RoomSnapshot},
};
use std::{path::PathBuf, time::Duration};

const FORGE_EXPORT: &str = "# FORGE\n\nFusion by @alpha beat the best draft.\n\nThe winning artifact body.\nSecond line.\n\n## Borda\n\n| @alpha | 9 |\n\n## Provenance\n\nDraft A by @hidden-provider\n";

struct Stub(String);
impl RoomPort for Stub {
    fn submit(&self, _: Request) -> RoomFuture<'_, RequestResult> {
        unimplemented!()
    }
    fn subscribe(&self, _: Option<Cursor>) -> Result<RoomFeed, RoomError> {
        unimplemented!()
    }
    fn page_events(
        &self,
        _: Option<Cursor>,
        _: usize,
    ) -> RoomFuture<'_, Result<Vec<CommittedEnvelope>, RoomError>> {
        unimplemented!()
    }
    fn state(&self) -> RoomFuture<'_, RoomSnapshot> {
        unimplemented!()
    }
    fn export(
        &self,
        _: ExportScope,
        _: Option<ContestId>,
    ) -> RoomFuture<'_, Result<String, RoomError>> {
        let text = self.0.clone();
        Box::pin(async move { Ok(text) })
    }
    fn shutdown(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        unimplemented!()
    }
}
fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap())
}
fn record(seq: i64, author: Actor, text: &str, contest: Option<ContestId>) -> RecordSummary {
    RecordSummary {
        event_id: EventId::new(),
        message_id: Some(MessageId::new()),
        seq: Cursor::new(seq).unwrap(),
        kind: Text::new("message.final").unwrap(),
        author,
        recipients: vec![],
        content: text.into(),
        in_reply_to_message_id: None,
        contest_id: contest,
        case_id: None,
        plan_event_id: None,
        grid_event_id: None,
        cell_ids: vec![],
        state_version: None,
        superseded: false,
        eligible: true,
    }
}
fn finished_forge(app: &mut App) -> ContestId {
    let id = ContestId::new();
    app.session.contests.entry(id).or_default().state =
        Some(ContestState::Generic(GenericContestState {
            contest_id: id,
            kind: ContestKind::Forge,
            state_version: 3,
            status: Text::new("COMPLETE").unwrap(),
            step_id: None,
            artifact_event_ids: vec![],
            terminal_reason: None,
        }));
    app.session.snapshot.context.records = vec![
        record(1, Actor::Me, "Write a launch plan for Squad!", Some(id)),
        record(
            2,
            Actor::Member(Nick::new("alpha").unwrap()),
            "a draft",
            None,
        ),
    ];
    id
}
fn job(app: &App, path: Option<&str>, cwd: PathBuf) -> SaveJob {
    save::plan(
        &app.session,
        None,
        path.map(str::to_owned),
        EventId::new(),
        cwd,
    )
    .unwrap()
}
fn saved(result: RequestResult) -> String {
    match result {
        RequestResult::Internal(InternalResult::Text { text }) => text,
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn forge_winner_is_saved_alone_with_default_name_and_0600() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app();
    finished_forge(&mut app);
    let job = job(&app, None, dir.path().into());
    let text = saved(save::save_file(&Stub(FORGE_EXPORT.into()), job).await);
    let path = dir.path().join("write-a-launch-plan-1.md");
    let body = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        text,
        format!(
            "Saved Forge result ({} lines) → {}",
            body.lines().count(),
            squad_tui::startup::tidy_path(&path)
        )
    );
    let (main, appendix) = body.split_once("## Run details").unwrap();
    assert!(main.starts_with("# Forge:"));
    assert!(main.contains("# Forge: `\"Write a launch plan for Squad!\"`"));
    assert!(main.contains(
        "## Full result\n\n````markdown\nThe winning artifact body.\nSecond line.\n````"
    ));
    assert!(main.contains("Fusion by @alpha beat the best draft."));
    assert!(!main.contains("hidden-provider") && appendix.contains("hidden-provider"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    }
}

#[tokio::test]
async fn saving_twice_never_overwrites() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app();
    finished_forge(&mut app);
    let room = Stub(FORGE_EXPORT.into());
    for expected in [
        "Saved write-a-launch-plan-1.md",
        "Saved write-a-launch-plan-2.md",
        "Saved write-a-launch-plan-3.md",
    ] {
        let text = saved(save::save_file(&room, job(&app, None, dir.path().into())).await);
        let path = dir.path().join(expected.strip_prefix("Saved ").unwrap());
        assert_eq!(
            text,
            format!(
                "Saved Forge result ({} lines) → {}",
                std::fs::read_to_string(&path).unwrap().lines().count(),
                squad_tui::startup::tidy_path(&path)
            )
        );
    }
}

#[tokio::test]
async fn explicit_path_is_relative_to_cwd_and_refuses_existing_files() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("out")).unwrap();
    let mut app = app();
    finished_forge(&mut app);
    let room = Stub(FORGE_EXPORT.into());
    let first =
        saved(save::save_file(&room, job(&app, Some("out/plan.md"), dir.path().into())).await);
    let plan = dir.path().join("out/plan.md");
    assert_eq!(
        first,
        format!(
            "Saved Forge result ({} lines) → {}",
            std::fs::read_to_string(&plan).unwrap().lines().count(),
            squad_tui::startup::tidy_path(&plan)
        )
    );
    let second = save::save_file(&room, job(&app, Some("out/plan.md"), dir.path().into())).await;
    let RequestResult::Rejected { error, .. } = second else {
        panic!("existing explicit path must be refused");
    };
    assert!(
        error
            .text
            .as_str()
            .contains("A file already exists at the save destination."),
        "{}",
        error.text
    );
    assert!(
        std::fs::read_to_string(dir.path().join("out/plan.md"))
            .unwrap()
            .contains("The winning artifact body.\nSecond line.\n")
    );
    let missing = save::save_file(&room, job(&app, Some("nope/x.md"), dir.path().into())).await;
    assert!(matches!(missing, RequestResult::Rejected { .. }));
}

#[tokio::test]
async fn no_contest_falls_back_to_last_assistant_message_or_the_focused_one() {
    fn authored_reply(path: &std::path::Path) -> String {
        let document = std::fs::read_to_string(path).unwrap();
        assert!(document.lines().nth(1).unwrap().starts_with("Models:"));
        let (_, source) = document.split_once("````markdown\n").unwrap();
        source.split_once("````").unwrap().0.to_owned()
    }
    let dir = tempfile::tempdir().unwrap();
    let mut app = app();
    let first = record(
        2,
        Actor::Member(Nick::new("alpha").unwrap()),
        "older reply",
        None,
    );
    let focus = first.event_id;
    app.session.snapshot.context.records = vec![
        record(1, Actor::Me, "hello there", None),
        first,
        record(
            3,
            Actor::Member(Nick::new("beta").unwrap()),
            "the newest reply",
            None,
        ),
    ];
    let room = Stub(String::new());
    let latest = job(&app, None, dir.path().into());
    saved(save::save_file(&room, latest).await);
    assert_eq!(
        authored_reply(&dir.path().join("the-newest-reply-1.md")),
        "the newest reply\n"
    );
    let focused = save::plan(
        &app.session,
        Some(focus),
        None,
        EventId::new(),
        dir.path().into(),
    )
    .unwrap();
    saved(save::save_file(&room, focused).await);
    assert_eq!(
        authored_reply(&dir.path().join("older-reply-1.md")),
        "older reply\n"
    );
    app.session.snapshot.context.records.clear();
    assert_eq!(
        save::plan(&app.session, None, None, EventId::new(), dir.path().into()).unwrap_err(),
        "Nothing to save; ask a question or finish a contest first.\nTry: @all <question>"
    );
}

#[test]
fn newest_terminal_contest_keeps_failed_subject_over_older_success() {
    let mut app = app();
    let ids: Vec<ContestId> = (1..=4)
        .map(|n| format!("00000000-0000-7000-8000-{n:012}").parse().unwrap())
        .collect();
    for (id, status) in ids
        .iter()
        .zip(["COMPLETE", "COMPLETE", "FAILED", "RUNNING"])
    {
        app.session.contests.entry(*id).or_default().state =
            Some(ContestState::Generic(GenericContestState {
                contest_id: *id,
                kind: ContestKind::Forge,
                state_version: 3,
                status: Text::new(status).unwrap(),
                step_id: None,
                artifact_event_ids: vec![],
                terminal_reason: None,
            }));
    }
    let error =
        save::plan(&app.session, None, None, EventId::new(), PathBuf::from(".")).unwrap_err();
    assert!(error.contains("No partial forge") && error.contains("/export forge"));
}

// Render committed fixtures through the core exporter, so these tests exercise
// its actual headings rather than invented report shapes.
fn export_event(n: u32, kind: &str, payload: serde_json::Value) -> CommittedEnvelope {
    serde_json::from_value(serde_json::json!({
        "version": 1, "id": format!("01900000-0000-7000-8000-{n:012x}"),
        "roomId": "main", "correlationId": EventId::new(), "sender": "system",
        "recipients": ["me"], "createdAt": "2026-11-28T00:00:00Z",
        "seq": n.to_string(), "acceptedAt": "2026-11-28T00:00:00Z",
        "commitIndex": 0, "commitSize": 1, "kind": kind, "payload": payload
    }))
    .unwrap()
}

#[test]
fn slug_omits_routing_and_caps_length() {
    assert_eq!(save::slug("  Hello, World -- ok?! "), "hello-world-ok");
    assert_eq!(save::slug(&"x".repeat(100)).len(), 20);
    assert_eq!(
        save::slug("@all $tournament Write a full plan for an idle-compute marketplace"),
        "write-a-full-plan-fo"
    );
}

#[test]
fn slash_save_runs_through_submit_without_reaching_the_room() {
    let mut app = app();
    finished_forge(&mut app);
    for c in "/save".chars() {
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)),
            Duration::ZERO,
        );
    }
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(app.pending.is_none());
    assert!(app.pending_save.is_some());
    assert_eq!(app.input.text(), "");
}

#[test]
fn numbering_continues_past_gaps() {
    let dir = tempfile::tempdir().unwrap();
    for n in [1, 3] {
        std::fs::write(dir.path().join(format!("idea-{n}.md")), "x").unwrap();
    }
    std::fs::write(dir.path().join("idea-x.md"), "x").unwrap();
    let path = save::write_numbered(dir.path(), "idea", "body\n").unwrap();
    assert_eq!(path.file_name().unwrap(), "idea-4.md");
    let fresh = tempfile::tempdir().unwrap();
    let path = save::write_numbered(fresh.path(), "idea", "body\n").unwrap();
    assert_eq!(path.file_name().unwrap(), "idea-1.md");
}

#[tokio::test]
async fn rank_uses_own_setup_after_unrelated_failed_prompt() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app();
    let id = finished_forge(&mut app);
    let view = app.session.contests.get_mut(&id).unwrap();
    if let Some(ContestState::Generic(state)) = &mut view.state {
        state.kind = ContestKind::Rank;
    }
    app.session.snapshot.events.push(export_event(
        1,
        "rank.setup",
        serde_json::json!({
            "contestId":id, "kind":"rank", "scriptVersion":"v1", "participants":[],
            "sourceEventIds":[], "settings":{"criterion":"impact"}
        }),
    ));
    app.session.snapshot.context.records = vec![record(99, Actor::Me, "@a UX_ERROR", None)];
    let result = saved(
        save::save_file(
            &Stub("# RANK\nCriterion: impact\n".into()),
            job(&app, None, dir.path().into()),
        )
        .await,
    );
    let impact = dir.path().join("impact-1.md");
    assert_eq!(
        result,
        format!(
            "Saved Rank result ({} lines) → {}",
            std::fs::read_to_string(&impact).unwrap().lines().count(),
            squad_tui::startup::tidy_path(&impact)
        )
    );
    assert!(dir.path().join("impact-1.md").exists());
}

#[test]
fn contest_slug_uses_first_owned_message_and_never_unrelated_fallback() {
    let mut app = app();
    let id = finished_forge(&mut app);
    app.session
        .snapshot
        .context
        .records
        .push(record(4, Actor::Me, "later followup", Some(id)));
    assert_eq!(
        job(&app, None, PathBuf::from(".")).prompt,
        "Write a launch plan for Squad!"
    );
    app.session.snapshot.context.records = vec![record(99, Actor::Me, "UX_ERROR", None)];
    assert_eq!(job(&app, None, PathBuf::from(".")).prompt, "forge");
}

#[tokio::test]
async fn missing_save_folder_explains_path_and_restores_draft() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app();
    finished_forge(&mut app);
    let draft = "/save nope/out.md";
    for c in draft.chars() {
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)),
            Duration::ZERO,
        );
    }
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let mut pending = app.pending_save.take().unwrap();
    pending.cwd = dir.path().into();
    let result = save::save_file(&Stub(FORGE_EXPORT.into()), pending).await;
    let RequestResult::Rejected { error, .. } = &result else {
        panic!("expected rejection");
    };
    assert!(
        error
            .text
            .as_str()
            .starts_with("The save destination's folder does not exist.")
    );
    assert!(error.text.as_str().contains("/save out.md"));
    assert!(error.text.as_str().contains("1. Recommended"));
    assert!(error.text.as_str().contains("no new provider charge"));
    assert!(matches!(
        error.public_cause(),
        Some(squad_protocol::PublicCause::LocalIo { .. })
    ));
    app.acknowledge(result);
    assert_eq!(app.input.text(), draft);
}

#[cfg(unix)]
#[tokio::test]
async fn permission_denied_names_destination() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let mut app = app();
    finished_forge(&mut app);
    let path = dir.path().join("out.md");
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o500)).unwrap();
    let result = save::save_file(
        &Stub(FORGE_EXPORT.into()),
        job(&app, Some(path.to_str().unwrap()), dir.path().into()),
    )
    .await;
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let RequestResult::Rejected { error, .. } = result else {
        panic!("expected rejection");
    };
    assert!(
        error
            .text
            .as_str()
            .starts_with("File permissions prevented saving the result.")
    );
    assert!(error.text.as_str().contains("/save out.md"));
    assert!(error.text.as_str().contains("no new provider charge"));
}

#[test]
fn structured_contests_use_frozen_topic_for_slugs() {
    for (kind, wire, key) in [
        (ContestKind::Forge, "forge", "brief"),
        (ContestKind::Forecast, "forecast", "question"),
        (ContestKind::Decide, "decide", "decision"),
        (ContestKind::Negotiate, "negotiate", "ourSide"),
        (ContestKind::BlowItUp, "blow_it_up", "target"),
        (ContestKind::Readback, "readback", "spec"),
        (ContestKind::Debugging, "debug", "brief"),
        (ContestKind::Trace, "trace", "question"),
        (ContestKind::Rank, "rank", "criterion"),
        (ContestKind::Tune, "tune", "prompt"),
        (
            ContestKind::BassAckwardsPrd,
            "bass_ackwards_prd",
            "endResult",
        ),
    ] {
        let mut app = app();
        let id = finished_forge(&mut app);
        if let Some(ContestState::Generic(state)) =
            &mut app.session.contests.get_mut(&id).unwrap().state
        {
            state.kind = kind;
        }
        app.session.snapshot.context.records =
            vec![record(99, Actor::Me, "unrelated failed message", None)];
        app.session.snapshot.events.push(export_event(1, &format!("{wire}.setup"), serde_json::json!({
            "contestId":id, "kind":wire, "scriptVersion":"v1", "participants":[], "sourceEventIds":[], "settings":{key:"Frozen contest topic"}
        })));
        assert_eq!(
            job(&app, None, PathBuf::from(".")).prompt,
            "Frozen contest topic",
            "{wire}"
        );
    }
}

fn draft(app: &mut App, text: &str) {
    use squad_tui::widgets::input::EditorAction;
    app.input.apply(EditorAction::SelectAll).unwrap();
    app.input.apply(EditorAction::Insert(text.into())).unwrap();
    app.submit();
}
fn rejection(request_id: EventId, code: ErrorCode) -> RequestResult {
    RequestResult::Rejected {
        request_id,
        error: serde_json::from_value(serde_json::json!({
            "code": code, "text": "blocked", "retryable": false
        }))
        .unwrap(),
    }
}
fn send(app: &mut App) {
    app.session.snapshot.context.roster = vec![Nick::new("alice").unwrap()];
    draft(app, "@alice hello");
    assert!(app.pending.take().is_some());
}
fn local_success() -> RequestResult {
    RequestResult::Internal(InternalResult::Text {
        text: "Saved".into(),
    })
}

#[test]
fn cap_refusal_survives_successful_save() {
    let mut a = app();
    finished_forge(&mut a);
    send(&mut a);
    a.acknowledge(rejection(EventId::new(), ErrorCode::DAILY_MAX_REACHED));
    draft(&mut a, "/save");
    assert!(a.pending_save.take().is_some());
    a.acknowledge(local_success());
    assert_eq!(
        a.session.error_payload.as_ref().unwrap().code,
        ErrorCode::DAILY_MAX_REACHED
    );
}

#[test]
fn local_file_failures_survive_unrelated_send_and_retire_on_same_kind_success() {
    for export in [false, true] {
        let mut a = app();
        finished_forge(&mut a);
        send(&mut a);
        a.acknowledge(RequestResult::Accepted {
            request_id: EventId::new(),
            event_ids: vec![],
            cursor: None,
        });
        if export {
            draft(&mut a, "/export room");
            a.handle(
                Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(a.pending_export.take().is_some());
        } else {
            draft(&mut a, "/save");
            assert!(a.pending_save.take().is_some());
        }
        a.acknowledge(rejection(EventId::new(), ErrorCode::INVALID_COMMAND));
        a.export_path = None;
        send(&mut a);
        a.acknowledge(RequestResult::Accepted {
            request_id: EventId::new(),
            event_ids: vec![],
            cursor: None,
        });
        assert!(a.session.error_payload.is_some(), "export={export}");
        if export {
            draft(&mut a, "/export room");
            a.handle(
                Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
                Duration::ZERO,
            );
        } else {
            draft(&mut a, "/save");
        }
        a.acknowledge(local_success());
        assert!(a.session.error_payload.is_none());
    }
}

#[tokio::test]
async fn stopped_contest_save_keeps_subject_and_labels_partial() {
    let mut a = app();
    let id = finished_forge(&mut a);
    if let Some(ContestState::Generic(s)) = &mut a.session.contests.get_mut(&id).unwrap().state {
        s.status = Text::new("STOPPED").unwrap();
    }
    let work = WorkId::new();
    a.session.contests.get_mut(&id).unwrap().work.insert(
        work,
        squad_tui::widgets::contest_status::WorkCard {
            work_id: work,
            target: "alpha".into(),
            attempt: 1,
            status: WorkStatus::Completed,
            error: None,
        },
    );
    let dir = tempfile::tempdir().unwrap();
    let j = job(&a, None, dir.path().into());
    assert!(matches!(j.source, save::SaveSource::Partial { id: subject, .. } if subject == id));
    let ack = saved(save::save_file(&Stub("A partial draft".into()), j).await);
    assert!(
        ack.starts_with("Saved partial Forge result (")
            && ack.contains("write-a-launch-plan-partial-1.md")
    );
    let file = dir.path().join("write-a-launch-plan-partial-1.md");
    let body = std::fs::read_to_string(file).unwrap();
    assert!(
        body.contains("# Partial result — Forge: `\"Write a launch plan for Squad!\"`")
            && body.contains(
                "> **Partial result** Accepted work is retained; no final result is claimed."
            )
            && body.contains("A partial draft")
    );
    let result = save::save_file(&Stub(String::new()), job(&a, None, dir.path().into())).await;
    let RequestResult::Rejected { error, .. } = result else {
        panic!()
    };
    assert!(error.text.as_str().contains("/export forge"));
}

#[tokio::test]
async fn stopped_pick_saves_only_its_collected_answers_or_reports_none() {
    for collected in [false, true] {
        let mut a = app();
        finished_forge(&mut a);
        let id: ContestId = "ffffffff-ffff-7fff-8fff-ffffffffffff".parse().unwrap();
        let question = record(50, Actor::Me, "Which migration is safer?", None);
        let message = question.message_id.unwrap();
        a.session.snapshot.context.records.push(question);
        a.session.contests.entry(id).or_default().state =
            Some(ContestState::Selection(ContestSelectionState {
                contest_id: id,
                kind: ContestKind::Debate,
                state: ContestSelectionStatus::Stopped,
                state_version: 2,
                question_message_id: message,
                addressed: vec![],
                required_picks: 2,
                answers: if collected {
                    vec![ContestAnswer {
                        nick: Nick::new("alpha").unwrap(),
                        message_id: MessageId::new(),
                        text: "This contest answer only".into(),
                    }]
                } else {
                    vec![]
                },
            }));
        let dir = tempfile::tempdir().unwrap();
        let planned = save::plan(&a.session, None, None, EventId::new(), dir.path().into());
        if collected {
            let job = planned.unwrap();
            assert!(matches!(job.source, save::SaveSource::PartialText(_)));
            assert_eq!(job.prompt, "Which migration is safer?");
            let ack = saved(save::save_file(&Stub(FORGE_EXPORT.into()), job).await);
            assert!(
                ack.starts_with("Saved partial Debate result (")
                    && ack.contains("which-migration-is-s")
            );
            let path = std::fs::read_dir(dir.path())
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            assert!(
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .contains("partial")
            );
            let body = std::fs::read_to_string(path).unwrap();
            assert!(
                body.contains(
                    "> **Partial result** Accepted work is retained; no final result is claimed."
                ) && body.contains("# Partial result — Debate: `\"Which migration is safer?\"`")
                    && body.contains("This contest answer only")
                    && !body.contains("winning artifact")
            );
        } else {
            let error = planned.unwrap_err();
            assert!(error.contains("No partial debate") && error.contains("/export debate"));
        }
    }
}

#[tokio::test]
async fn completed_pick_saves_answers_without_partial_label() {
    let mut a = app();
    let id = ContestId::new();
    let mut question = record(50, Actor::Me, "Which migration is safer?", None);
    question.contest_id = Some(id);
    let message = question.message_id.unwrap();
    a.session.snapshot.context.records.push(question);
    a.session.contests.entry(id).or_default().state =
        Some(ContestState::Selection(ContestSelectionState {
            contest_id: id,
            kind: ContestKind::Debate,
            state: ContestSelectionStatus::AwaitingPick,
            state_version: 2,
            question_message_id: message,
            addressed: vec![],
            required_picks: 2,
            answers: vec![ContestAnswer {
                nick: Nick::new("alpha").unwrap(),
                message_id: MessageId::new(),
                text: "Collected answer".into(),
            }],
        }));
    let base = EnvelopeBase {
        version: 1,
        id: EventId::new(),
        room_id: MainRoom::Main,
        correlation_id: EventId::new(),
        causation_id: None,
        sender: Actor::Me,
        recipients: vec![Recipient::Me],
        created_at: std::time::SystemTime::now().into(),
    };
    a.session.snapshot.events.push(CommittedEnvelope {
        commit: CommitFields {
            seq: Cursor::new(51).unwrap(),
            accepted_at: base.created_at,
            commit_index: 0,
            commit_size: 1,
        },
        base,
        content: EnvelopePayload::ContestPicked(ContestPicked {
            contest_id: id,
            kind: ContestKind::Debate,
            nicks: vec![],
            source_message_ids: vec![],
        }),
    });
    let dir = tempfile::tempdir().unwrap();
    let job = save::plan(&a.session, None, None, EventId::new(), dir.path().into()).unwrap();
    assert!(matches!(job.source, save::SaveSource::Text(_)));
    let ack = saved(save::save_file(&Stub(String::new()), job).await);
    assert!(!ack.to_lowercase().contains("partial"));
    let path = std::fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert!(!path.to_string_lossy().contains("partial"));
    assert!(
        std::fs::read_to_string(path)
            .unwrap()
            .contains("Collected answer")
    );
}

#[tokio::test]
async fn guided_autosave_reuses_a_manual_save_by_exact_contest_provenance() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app();
    finished_forge(&mut app);
    let room = Stub(format!(
        "{FORGE_EXPORT}\n### Managed session provenance\n\n```json\n\"01900000-0000-7000-8000-000000000099\"\n```\n"
    ));
    let saved = save::save_artifact(&room, job(&app, None, dir.path().into()))
        .await
        .unwrap();
    let again = save::save_once(&room, job(&app, None, dir.path().into()))
        .await
        .unwrap();
    assert_eq!(saved.path, again.path);
    assert_eq!(saved.markdown, again.markdown);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn saved_location_survives_resume_in_another_directory_and_reports_missing_files() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    let path = save::write_numbered(a.path(), "plan", "# Plan\n\nComplete plan.\n").unwrap();
    assert!(path.is_absolute());
    let saved = save::SavedResult {
        path: path.clone(),
        markdown: "Complete plan.".into(),
        acknowledgement: String::new(),
    };
    let encoded = serde_json::to_vec(&saved).unwrap();
    // Resume uses directory B without changing process-global cwd in parallel tests.
    let resumed: save::SavedResult = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(b.path().join(&resumed.path), path);
    // The product writes a home-relative path as `~/...`; compare the same form, so the test does not
    // depend on whether the temp directory happens to live under $HOME.
    assert!(
        resumed
            .location()
            .contains(&squad_tui::startup::tidy_path(a.path()))
    );
    std::fs::remove_file(&path).unwrap();
    assert!(
        resumed
            .location()
            .contains("file missing; use /save to save a fresh copy here")
    );
}

#[tokio::test]
async fn saved_plain_reply_qualifies_model_and_preserves_authored_literals() {
    let dir = tempfile::tempdir().unwrap();
    let original = "# Authored title\r\nMAX_RETRIES M1.P2.L3\r\n01900000-0000-7000-8000-000000000001\r\npress Enter\r\nLiteral control: \x1b[2J\r\n";
    let mut meta = squad_core::export::result::ResultMeta::default();
    meta.provenance
        .models
        .insert("fixture/accepted".into(), Some(false));
    let saved = save::save_artifact(
        &Stub(String::new()),
        SaveJob {
            request_id: EventId::new(),
            source: save::SaveSource::Text(original.into()),
            mode: "message".into(),
            kind: None,
            prompt: "Question".into(),
            explicit: Some(dir.path().join("answer.md")),
            cwd: dir.path().into(),
            meta,
        },
    )
    .await
    .unwrap();
    let document = std::fs::read_to_string(saved.path).unwrap();
    assert!(
        document
            .lines()
            .nth(1)
            .unwrap_or_default()
            .starts_with("Models: fixture/accepted · tier: paid"),
        "{document}"
    );
    assert!(
        document.contains(
            &original
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .replace('\u{1b}', "\\u{1b}")
        ),
        "{document}"
    );
    assert!(
        document.contains("````markdown\n# Authored title"),
        "{document}"
    );
}

#[test]
fn patch_document_discloses_unknown_provenance_without_rewriting_authored_text() {
    let original = "\r\n  MAX_RETRIES M1.P2.L3 press Enter  \r\n";
    let document = squad_tui::plan_chain::patch_document(original, None);
    assert!(
        document
            .lines()
            .nth(1)
            .unwrap_or_default()
            .starts_with("Models: unknown · tier: unknown"),
        "{document}"
    );
    assert!(
        document.contains(
            &original
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .replace('\u{1b}', "\\u{1b}")
        )
    );
    let mut meta = squad_core::export::result::ResultMeta::default();
    meta.provenance
        .models
        .insert("fixture/accepted".into(), Some(false));
    let document = squad_tui::plan_chain::patch_document_with_metadata(original, None, &meta);
    assert!(
        document
            .lines()
            .nth(1)
            .unwrap()
            .starts_with("Models: fixture/accepted · tier: paid")
    );
    assert_eq!(document.matches("Models:").count(), 1);
    assert!(
        document.contains(
            &original
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .replace('\u{1b}', "\\u{1b}")
        )
    );
    let empty = squad_tui::plan_chain::patch_document("[F1] fixed: Retain the risk.", None);
    assert!(empty.contains("[F1] fixed: Retain the risk."));
    assert!(!empty.contains("## Risks addressed"));
    assert!(!empty.contains("Retained risk"));
    assert!(
        !empty.contains("above"),
        "a Patch document has no task-risk section above: {empty}"
    );
}
