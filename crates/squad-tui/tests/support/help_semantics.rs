//! Effect assertions. Unimplemented contracts return false and remain in the gap ledger.
use super::*;

pub(super) fn prove(context: HelpContext, key: KeyEvent) -> bool {
    use HelpContext::*;
    let Some(mut a) = topic_origin(context, key) else {
        return false;
    };
    let code = key.code;
    if context == PatchRunning && code == KeyCode::F(1) {
        patch_help_effect();
        return true;
    }
    if context == TraceClaim && code == KeyCode::F(9) {
        trace_claim_effect();
        return true;
    }
    if context == Grid && code == KeyCode::F(5) {
        let contest = ContestId::new();
        let cell = CellId::new();
        a.session
            .contests
            .entry(contest)
            .or_default()
            .crosscheck
            .grid = Some(CrosscheckGrid {
            contest_id: contest,
            plan_id: PlanId::new(),
            plan_version: 1,
            grid_version: 1,
            items: vec![],
            cells: vec![CrosscheckCell {
                cell_id: cell,
                key: "single:detail".into(),
                items: vec![Text::new("Unique coverage detail").unwrap()],
                originators: vec![],
                reviewer: None,
            }],
            omitted: vec![],
        });
        let lines = |a: &App| format!("{:?}", a.session.contests[&contest].crosscheck.lines());
        let before = lines(&a);
        assert!(before.contains("Assignment hole: no eligible reviewer."));
        a.handle(Event::Key(key), Duration::ZERO);
        assert!(!lines(&a).contains("Assignment hole: no eligible reviewer."));
        a.handle(Event::Key(key), Duration::ZERO);
        assert_eq!(lines(&a), before);
        return true;
    }
    if matches!(
        context,
        Case | CensusReport | CrosscheckReport | SurveyReport | ProbeReport
    ) && code == KeyCode::F(1)
    {
        let content = report_payload(context);
        let mut event = a.session.snapshot.events.last().unwrap().clone();
        event.base.id = EventId::new();
        event.content = content;
        a.msg_focus = Some(event.base.id);
        a.session.snapshot.events.push(event);
    }
    if context == ModelCheck {
        a.transient = Some("Model ping check\nSynthetic check".into());
    }
    if context == HumanStep {
        a.session.snapshot.context.pending_human = Some(parser::PendingHuman {
            contest_id: ContestId::new(),
            kind: ContestKind::Tune,
            state_version: 1,
            step_id: StepId::new(),
            prompt: "Answer".into(),
            items: vec![],
            choices: vec![],
            outcome_labels: vec![],
            answers: Default::default(),
        });
    }
    if context == Pick {
        a.session.pick = Some(squad_tui::session::PickView {
            request: ContestPickRequested {
                contest_id: ContestId::new(),
                kind: ContestKind::Debate,
                question_message_id: MessageId::new(),
                eligible: vec!["alpha".parse().unwrap(), "beta".parse().unwrap()],
                required_picks: 2,
                banner: String::new(),
            },
        });
    }
    if context == Actions && code == KeyCode::Enter {
        let focused = a.msg_focus.unwrap();
        let draft = a.input.text().to_owned();
        a.handle(Event::Key(key), Duration::ZERO);
        assert_eq!(a.quotes.ids, vec![focused]);
        assert!(a.focus_input && !a.action_menu && a.pending.is_none());
        assert_eq!(a.input.text(), draft);
        return true;
    }
    if context == Retry && matches!(code, KeyCode::Up | KeyCode::Down) {
        let records = &a.session.snapshot.context.records;
        let before = records
            .iter()
            .position(|r| Some(r.event_id) == a.msg_focus)
            .unwrap();
        let next = if code == KeyCode::Up {
            before - 1
        } else {
            before + 1
        };
        let target = records[next].event_id;
        a.handle(Event::Key(key), Duration::ZERO);
        assert_eq!(a.msg_focus, Some(target));
        return true;
    }
    if matches!(context, Detail | Verdict) && code == KeyCode::F(7) {
        a.session = nancy_footer_fixture::session(negative_nancy::NegativeNancyStatus::Complete);
        let before = a.composed.verdict_expanded;
        a.handle(Event::Key(key), Duration::ZERO);
        assert_eq!(a.composed.verdict_expanded, !before);
        return true;
    }
    if matches!(context, Transcript | Retry | Error) && code == KeyCode::F(6) {
        let before = a.focus_input;
        a.handle(Event::Key(key), Duration::ZERO);
        assert_eq!(a.focus_input, !before);
        return true;
    }

    if matches!(context, Transcript | Retry | Actions) {
        let status = match code {
            KeyCode::Char('t') => WorkStatus::Failed,
            KeyCode::Char('x') => WorkStatus::Running,
            _ => WorkStatus::Completed,
        };
        if matches!(code, KeyCode::Char('t' | 'r' | 'x' | ' ' | 'y')) {
            let (mut a, mid, work, nick) = focused_reply(Some(status));
            a.guided.screen = None;
            a.action_menu = context == Actions;
            let event = a.msg_focus;
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Char('t') => assert!(
                    matches!(a.pending,Some(Request::Retry { work_id, .. }) if work_id == work)
                ),
                KeyCode::Char('r') => assert!(
                    matches!(a.pending,Some(Request::Regen { message_id:Some(id), .. }) if id == mid)
                ),
                KeyCode::Char('x') => assert!(
                    matches!(a.pending,Some(Request::Stop { target:Some(n), .. }) if n == nick)
                ),
                KeyCode::Char(' ') => {
                    assert_eq!(a.msg_selected, event.into_iter().collect::<Vec<_>>())
                }
                KeyCode::Char('y') => assert_eq!(a.pending_copy.as_ref().unwrap().text, "hello"),
                _ => unreachable!(),
            }
            return true;
        }
    }
    // Do not certify a wrong origin, an eligibility notice, or a private flag as
    // the advertised action. These need richer fixtures (recorded in the ledger).
    if matches!(
        context,
        Grid | Detail | Verdict | TraceClaim | Retry | Transcript | Actions
    ) {
        return false;
    }
    if code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL {
        let draft = a.input.text().to_owned();
        let plan = !a.session.snapshot.preflights.is_empty();
        let work = context == PatchRunning;
        a.handle(Event::Key(key), Duration::ZERO);
        if plan {
            assert!(matches!(
                a.pending,
                Some(Request::ContestCancel { .. } | Request::DebateCancel { .. })
            ));
            assert!(!a.quit);
        } else if work {
            assert!(matches!(a.pending, Some(Request::Stop { .. })));
            assert!(!a.quit);
        } else if context == AdmissionWaiting {
            assert!(a.pending.is_none() && !a.quit);
            a.acknowledge(RequestResult::PendingConfirmation {
                request_id: EventId::new(),
                preflight: super::plan(),
                cursor: Cursor::new(100).unwrap(),
            });
            assert!(matches!(a.pending, Some(Request::ContestCancel { .. })));
            let mut quote = topic_origin(context, key).unwrap();
            quote.now_what.quote_pending = true;
            quote.handle(Event::Key(key), Duration::ZERO);
            assert!(quote.quit_confirmation && !quote.quit && quote.pending.is_none());
        } else if !draft.is_empty() {
            assert!(a.quit_confirmation && !a.quit);
        } else {
            assert!(a.quit);
        }
        assert_eq!(a.input.text(), draft);
        return true;
    }
    if code == KeyCode::F(1) || code == KeyCode::Char('?') {
        if matches!(context, TooSmall | PatchRunning | Reports) {
            return false;
        }
        a.handle(Event::Key(key), Duration::ZERO);
        assert_eq!(
            a.help.as_ref().map(|h| h.display_context()),
            Some(match context {
                GuidedMaterial => Forge,
                GuidedMenus => GuidedStart,
                Commands => Composer,
                _ => context,
            })
        );
        assert!(a.pending.is_none() && !a.quit);
        return true;
    }
    let mode = format!("${}", help::topic(context).id);
    let guided = help::mode_input_context(&mode) == context
        || matches!(
            context,
            GuidedMenus
                | GuidedStart
                | GuidedBuild
                | GuidedBreak
                | GuidedMaterial
                | GuidedParticipants
                | GuidedOffer
        );
    if context == GuidedMenus && code == KeyCode::Tab {
        let labels: Vec<_> = a
            .now_what
            .menu
            .as_ref()
            .unwrap()
            .options
            .iter()
            .map(|o| o.label.clone())
            .collect();
        let paint = |a: &mut App| {
            use ratatui::{Terminal, backend::TestBackend};
            let mut terminal = Terminal::new(TestBackend::new(160, 60)).unwrap();
            terminal
                .draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
                .unwrap();
            terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
        };
        let before = paint(&mut a);
        a.handle(Event::Key(key), Duration::ZERO);
        let after = paint(&mut a);
        assert!(
            labels
                .iter()
                .any(|label| !before.contains(label.as_str()) && after.contains(label.as_str())),
            "expansion must reveal an actual action"
        );
        return true;
    }
    if guided && code != KeyCode::Tab && !matches!(code, KeyCode::PageUp | KeyCode::PageDown) {
        use squad_tui::guided::{Door, Screen};
        let before = a.guided.selected;
        let enabled = a.guided.enabled;
        let draft = a.input.text().to_owned();
        a.handle(Event::Key(key), Duration::ZERO);
        match code {
            KeyCode::Up => assert!(a.guided.selected > before), // wraps from first choice
            KeyCode::Down => assert_eq!(a.guided.selected, before + 1),
            KeyCode::Char('g') => assert_eq!(a.guided.enabled, !enabled),
            KeyCode::Char('q') => assert!(a.quit_confirmation && !a.quit),
            KeyCode::Enter => match context {
                GuidedMenus | GuidedStart => {
                    assert_eq!(a.guided.screen, Some(Screen::Modes(Door::Build)))
                }
                GuidedBuild | GuidedBreak => {
                    assert!(matches!(a.guided.screen, Some(Screen::Input(..))))
                }
                GuidedMaterial => {
                    assert!(matches!(a.guided.screen, Some(Screen::Participants(..))))
                }
                GuidedParticipants => {
                    assert!(matches!(a.pending, Some(Request::UserMessage { .. })))
                }
                GuidedOffer => {
                    assert!(a.guided.screen.is_none());
                    assert!(!a.guided.enabled);
                }
                _ => return false,
            },
            KeyCode::Esc => {
                match context {
                    GuidedMenus | GuidedStart | GuidedOffer => assert!(a.guided.screen.is_none()),
                    GuidedBuild | GuidedBreak => assert_eq!(a.guided.screen, Some(Screen::Start)),
                    GuidedParticipants => {
                        assert!(matches!(a.guided.screen, Some(Screen::Input(..))))
                    }
                    _ => assert!(matches!(a.guided.screen, Some(Screen::Modes(..)))),
                }
                if context != GuidedParticipants {
                    assert_eq!(a.input.text(), draft);
                }
                assert!(a.pending.is_none());
            }
            _ => return false,
        }
        return true;
    }
    if matches!(code, KeyCode::PageUp | KeyCode::PageDown)
        && !matches!(context, Palette | ResultReader | StatusDetails)
    {
        observe(&mut a);
        if code == KeyCode::PageDown {
            press(&mut a, KeyCode::PageUp, KeyModifiers::NONE);
            observe(&mut a);
        }
        let before = a.composed.top;
        a.handle(Event::Key(key), Duration::ZERO);
        observe(&mut a);
        if code == KeyCode::PageUp {
            assert!(a.composed.top < before);
        } else {
            assert!(a.composed.top > before);
        }
        return true;
    }
    match context {
        ResultMenu | FollowupConfirm => {
            a.now_what.menu.as_mut().unwrap().full_list = true;
            let count = a.now_what.menu.as_ref().unwrap().options.len();
            let selected = a.now_what.menu.as_ref().unwrap().selected;
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Up => assert_eq!(
                    a.now_what.menu.as_ref().unwrap().selected,
                    (selected + count - 1) % count
                ),
                KeyCode::Down => {
                    assert_eq!(
                        a.now_what.menu.as_ref().unwrap().selected,
                        (selected + 1) % count
                    )
                }
                KeyCode::Enter | KeyCode::Char('y') if context == FollowupConfirm => {
                    assert!(
                        matches!(a.pending,Some(Request::FollowupStart { ref source, .. }) if source.mode == FollowupMode::Prd)
                    );
                }
                KeyCode::Enter => assert!(
                    matches!(a.pending, Some(Request::FollowupQuote { ref source, .. }) if source.mode == FollowupMode::NegativeNancy)
                ),
                KeyCode::Esc | KeyCode::Char('q') => {
                    assert!(a.pending.is_none());
                    if context == FollowupConfirm {
                        assert!(a.now_what.confirmation.is_none());
                        assert!(a.now_what.menu.is_some());
                    } else {
                        assert!(a.now_what.menu.is_none());
                    }
                }
                _ => return false,
            }
        }
        FreeQuota => {
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Char('p') => assert!(matches!(
                    a.pending,
                    Some(Request::FreeQuotaPaid { quote_id: None, .. })
                )),
                KeyCode::Char('c') => assert!(matches!(
                    a.pending,
                    Some(Request::FreeQuotaPaid {
                        quote_id: Some(_),
                        ..
                    })
                )),
                KeyCode::Esc => assert!(!a.quit && a.pending.is_none()),
                KeyCode::Enter | KeyCode::Char('q') => assert!(a.quit && a.pending.is_none()),
                _ => return false,
            }
        }
        Reports if code == KeyCode::Char('f') => {
            a.handle(Event::Key(key), Duration::ZERO);
            assert!(a.search_open);
        }
        PatchRunning => {
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Enter => {
                    assert!(a.input.text().is_empty());
                    assert_eq!(a.help.as_ref().unwrap().display_context(), Forecast);
                }
                KeyCode::Esc => assert!(matches!(a.pending, Some(Request::Stop { .. }))),
                _ => return false,
            }
        }
        Error if code == KeyCode::Esc => {
            a.handle(Event::Key(key), Duration::ZERO);
            assert!(a.session.last_error.is_none());
            assert!(a.pending.is_none());
        }
        ThemePicker => {
            let previous = a.theme.name().to_owned();
            let selected = a.theme_picker.as_ref().unwrap().menu.selected;
            let count = a.theme_picker.as_ref().unwrap().menu.options.len();
            // Preview away from the original before testing rollback.
            if matches!(code, KeyCode::Esc | KeyCode::Char('q')) {
                press(&mut a, KeyCode::Down, KeyModifiers::NONE);
            }
            let wanted = match code {
                KeyCode::Up => (selected + count - 1) % count,
                KeyCode::Down => (selected + 1) % count,
                _ => selected,
            };
            let name = a.theme_picker.as_ref().unwrap().menu.options[wanted]
                .action
                .clone();
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Up | KeyCode::Down => {
                    assert_eq!(a.theme_picker.as_ref().unwrap().menu.selected, wanted);
                    assert_eq!(a.theme.name(), name);
                }
                KeyCode::Enter => {
                    assert!(a.theme_picker.is_none());
                    assert_eq!(a.theme.name(), name);
                }
                KeyCode::Esc | KeyCode::Char('q') => {
                    assert!(a.theme_picker.is_none());
                    assert_eq!(a.theme.name(), previous);
                }
                _ => return false,
            }
        }
        ExportPath => {
            let path = a.export_path.as_ref().unwrap().text().to_owned();
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Enter => assert_eq!(
                    a.pending_export.as_ref().unwrap().path,
                    std::path::PathBuf::from(path)
                ),
                KeyCode::Esc => {
                    assert!(a.export_path.is_none());
                    assert!(a.pending_export.is_none());
                }
                _ => return false,
            }
        }
        Palette => {
            let p = a.palette.as_ref().unwrap();
            let selected = p.selected;
            let query = p.query.clone();
            a.handle(Event::Key(key), Duration::ZERO);
            if code == KeyCode::Esc {
                assert!(a.palette.is_none());
            } else {
                let p = a.palette.as_ref().unwrap();
                match code {
                    KeyCode::Up => assert_eq!(p.selected, selected - 1),
                    KeyCode::Down => assert_eq!(p.selected, selected + 1),
                    KeyCode::PageUp => assert_eq!(p.selected, selected - 10),
                    KeyCode::PageDown => assert_eq!(p.selected, selected + 10),
                    KeyCode::Backspace => assert_eq!(p.query, &query[..query.len() - 1]),
                    KeyCode::Enter => {
                        assert!(p.query.is_empty());
                        assert!(a.pending.is_none());
                    }
                    _ => return false,
                }
            }
        }
        ResultReader => {
            let before = a.now_what.read_scroll;
            let page = a.now_what.reader_height;
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Up => assert_eq!(a.now_what.read_scroll, before - 1),
                KeyCode::Down => assert_eq!(a.now_what.read_scroll, before + 1),
                KeyCode::PageUp => assert_eq!(a.now_what.read_scroll, before - page),
                KeyCode::PageDown => assert_eq!(a.now_what.read_scroll, before + page),
                KeyCode::Home | KeyCode::Char('g') => assert_eq!(a.now_what.read_scroll, 0),
                KeyCode::End | KeyCode::Char('G') => assert!(a.now_what.read_scroll > before),
                KeyCode::Char('d') => {
                    assert!(a.now_what.reading_details);
                }
                KeyCode::Esc => {
                    assert!(!a.now_what.reading);
                    assert!(a.now_what.menu.is_some());
                }
                _ => return false,
            }
        }
        StatusDetails => {
            let before = a.status_scroll;
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Up => assert_eq!(a.status_scroll, before - 1),
                KeyCode::Down => assert_eq!(a.status_scroll, before + 1),
                KeyCode::PageUp => assert_eq!(a.status_scroll, before - 10),
                KeyCode::PageDown => assert_eq!(a.status_scroll, before + 10),
                KeyCode::Esc => assert!(a.transient.is_none()),
                _ => return false,
            }
        }
        QuitConfirm => {
            let draft = a.input.text().to_owned();
            a.handle(Event::Key(key), Duration::ZERO);
            assert!(!a.quit_confirmation);
            assert_eq!(a.quit, code == KeyCode::Char('y'));
            assert_eq!(a.input.text(), draft);
            assert!(a.pending.is_none());
        }
        Confirm => {
            a.handle(Event::Key(key), Duration::ZERO);
            if code == KeyCode::Char('y') {
                assert!(matches!(a.pending, Some(Request::ContestConfirm { .. })));
            } else {
                assert!(matches!(a.pending, Some(Request::ContestCancel { .. })));
            }
            assert!(!a.quit);
        }
        Search => {
            let before = a.search.current.unwrap();
            let count = a.search.matches.len();
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Up => assert_eq!(a.search.current.unwrap(), (before + count - 1) % count),
                KeyCode::Down | KeyCode::Enter => {
                    assert_eq!(a.search.current.unwrap(), (before + 1) % count)
                }
                KeyCode::Esc => {
                    assert!(!a.search_open);
                    assert!(a.search.query.is_empty());
                }
                KeyCode::Char('f') => assert!(!a.search_open),
                _ => return false,
            }
        }
        Typeahead => {
            let before = a.completion.selected;
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Up => assert_eq!(a.completion.selected, before - 1),
                KeyCode::Down => assert_eq!(a.completion.selected, before + 1),
                KeyCode::Enter => {
                    assert!(a.input.text().starts_with("/models"));
                    assert!(!a.completion_open);
                    assert!(a.pending.is_none());
                }
                KeyCode::Esc => assert!(!a.completion_open),
                KeyCode::Tab => {
                    assert!(a.completion_open);
                    assert_eq!(a.completion.selected, 0);
                }
                _ => return false,
            }
        }
        Composer => {
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Char('u') => assert!(a.input.text().is_empty()),
                KeyCode::F(6) => assert!(!a.focus_input),
                KeyCode::Tab => assert!(a.completion_open),
                KeyCode::Enter => {
                    assert_eq!(a.help.as_ref().map(|h| h.display_context()), Some(Forecast))
                }
                _ => return false,
            }
        }
        Debug if code == KeyCode::F(12) => {
            a.handle(Event::Key(key), Duration::ZERO);
            assert!(!a.debug_open);
        }
        Participants => {
            let before = a.composed.participants.focused;
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Up => assert_eq!(a.composed.participants.focused, before - 1),
                KeyCode::Down => assert_eq!(a.composed.participants.focused, before + 1),
                KeyCode::F(8) => assert!(!a.participant_details),
                _ => return false,
            }
        }
        ReadinessGate => {
            let before = a.readiness_admission.selected;
            a.handle(Event::Key(key), Duration::ZERO);
            match code {
                KeyCode::Up => assert_eq!(a.readiness_admission.selected, before - 1),
                KeyCode::Down => assert_eq!(a.readiness_admission.selected, before + 1),
                KeyCode::Enter | KeyCode::Esc => {
                    assert!(a.readiness_admission.pending.is_none());
                    assert!(a.pending.is_none());
                }
                _ => return false,
            }
        }
        _ => return false,
    }
    true
}

fn record(seq: i64, author: Actor, message_id: MessageId) -> parser::RecordSummary {
    parser::RecordSummary {
        event_id: EventId::new(),
        message_id: Some(message_id),
        seq: Cursor::new(seq).unwrap(),
        kind: Text::new("message.final").unwrap(),
        author,
        recipients: vec![],
        content: "hello".into(),
        in_reply_to_message_id: None,
        contest_id: None,
        case_id: None,
        plan_event_id: None,
        grid_event_id: None,
        cell_ids: vec![],
        state_version: None,
        superseded: false,
        eligible: true,
    }
}
/// A room-focused app whose single focused message is a member reply.
fn focused_reply(status: Option<WorkStatus>) -> (App, MessageId, WorkId, MemberNick) {
    let mut app = app();
    let nick = MemberNick::new("grok").unwrap();
    let (mid, work) = (MessageId::new(), WorkId::new());
    let rec = record(1, Actor::Member(nick.clone()), mid);
    app.msg_focus = Some(rec.event_id);
    app.session.snapshot.context.records.push(rec);
    app.session
        .transcript
        .complete(mid, Actor::Member(nick.clone()), 0, "hello".into());
    let card = app.session.transcript.cards.get_mut(&mid).unwrap();
    card.work_id = Some(work);
    card.terminal = status.clone();
    if let Some(status) = status {
        let base = EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::System,
            recipients: vec![Recipient::Me],
            created_at: "2026-12-04T00:00:00Z".parse().unwrap(),
        };
        app.session.reduce(
            FeedItem::Committed(CommittedEnvelope {
                commit: CommitFields {
                    seq: Cursor::new(2).unwrap(),
                    accepted_at: base.created_at,
                    commit_index: 0,
                    commit_size: 1,
                },
                base,
                content: EnvelopePayload::WorkState(WorkStateEvent {
                    work_id: work,
                    trigger_event_id: EventId::new(),
                    target: Target::Member(nick.clone()),
                    context_id: ContextId("main".into()),
                    attempt: 0,
                    status,
                    error: None,
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                }),
            }),
            squad_tui::fx::FeedOrigin::Replay,
            Duration::ZERO,
            &mut squad_tui::fx::FxQueue::new(),
        );
    }
    app.focus_input = false;
    (app, mid, work, nick)
}

fn trace_claim_effect() {
    use squad_protocol::trace::*;
    use squad_tui::widgets::trace::View;
    let c = ContestId::new();
    let state = TraceState {
        contest_id: c,
        state_version: 1,
        state: TraceStatus::Verifying,
        step_id: None,
        round: 0,
        artifact_event_ids: vec![],
        terminal_reason: None,
    };
    let body = serde_json::json!({"claims":[{"claimId":"C1","text":"Claim","status":"supported","quotes":[{"memberLabel":"Reader 1","localId":"L1","counter":false,"quote":{"sourceId":"S1","quote":"Records retained for thirty days."},"status":"verified","span":{"start":0,"end":32}}],"independentSources":1,"contributingMembers":1,"verdicts":{}}]});
    let a = ContestArtifact {
        contest_id: c,
        step_id: StepId::new(),
        artifact_kind: "trace.ledger".parse().unwrap(),
        work_id: None,
        source_refs: vec![],
        data: serde_json::json!({}),
        kind: Some(ContestKind::Trace),
        round: Some(0),
        actor: Some(Actor::System),
        audience: Some(ArtifactAudience::Human),
        body: Some(body),
    };
    let mut v = View::default();
    v.apply(EventId::new(), &EnvelopePayload::TraceState(state));
    let id = EventId::new();
    v.apply(id, &EnvelopePayload::ContestArtifact(a.clone()));
    v.apply(id, &EnvelopePayload::ContestArtifact(a));
    assert_eq!(v.artifacts.len(), 1);
    v.select_claim("[C1]");
    assert!(v.inspect().iter().any(|s| s.contains("S1 bytes 0..32")));
    v.select_claim("[C2]");
    assert!(v.inspect().is_empty());
    let mut app = squad_tui::app::App::new(
        squad_tui::fx::TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(100, 30))
            .unwrap(),
    );
    app.session.contests.entry(c).or_default().trace = v;
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::F(9), KeyModifiers::NONE)),
        std::time::Duration::ZERO,
    );
    let view = &app.session.contests[&c].trace;
    assert_eq!(view.selected_claim.as_deref(), Some("C1"));
    assert!(
        view.inspect()
            .iter()
            .any(|line| line.contains("S1 bytes 0..32"))
    );
    assert!(!app.select_trace_claim("[C2]"));
    assert!(app.pending.is_none());
}
fn report_payload(context: HelpContext) -> EnvelopePayload {
    match context {
        HelpContext::Case => EnvelopePayload::CaseOpened(CaseOpened {
            case_id: CaseId::new(),
            judge_invocation_id: EventId::new(),
            work_id: None,
            judge_model: Text::new("fixture").unwrap(),
            material: CaseMaterial::Standalone {
                messages: vec![],
                question: Text::new("Fixture question").unwrap(),
            },
            debate_id: None,
            contest_id: None,
        }),
        HelpContext::CensusReport => EnvelopePayload::CensusReport(CensusReport {
            contest_id: ContestId::new(),
            pass: 1,
            plan_version: 1,
            gaps: vec![],
            additions: vec![],
            missing: vec![],
            input_gap_ids: vec![],
            f1: 0,
            f2: 0,
            formula_branch: Text::new("fixture").unwrap(),
            unseen: 0.,
            estimate_low: None,
            estimate_high: None,
            discovery: vec![],
        }),
        HelpContext::CrosscheckReport => EnvelopePayload::CrosscheckReport(CrosscheckReport {
            contest_id: ContestId::new(),
            plan_id: PlanId::new(),
            plan_version: 1,
            grid_version: 1,
            ledger: vec![],
            omitted: vec![],
            residual_risks: vec![],
            failed_inventories: vec![],
            failed_reviewers: vec![],
            failed_auditors: vec![],
            audits_complete: true,
            audit_clean: true,
            bounded_stop: false,
        }),
        HelpContext::SurveyReport => EnvelopePayload::SurveyReport(SurveyReport {
            contest_id: ContestId::new(),
            step_id: StepId::new(),
            completed: CompletedGeneration {
                generation: GenerationIdentity {
                    message_id: MessageId::new(),
                    work_id: WorkId::new(),
                    trigger_event_id: EventId::new(),
                    attempt: 1,
                },
                model: Text::new("fixture").unwrap(),
                finish_reason: FinishReason::Stop,
                usage: None,
            },
            map: vec![],
            report: SurveyReportText {
                consensus: vec![],
                contested: vec![],
                lone_insights: vec![],
                lone_dissents: vec![],
                rejected_outliers: vec![],
                limitations: "Fixture report".into(),
            },
            completeness: None,
        }),
        HelpContext::ProbeReport => EnvelopePayload::ProbeReport(ProbeOutput {
            contest_id: ContestId::new(),
            step_id: StepId::new(),
            completed: CompletedGeneration {
                generation: GenerationIdentity {
                    message_id: MessageId::new(),
                    work_id: WorkId::new(),
                    trigger_event_id: EventId::new(),
                    attempt: 1,
                },
                model: Text::new("fixture").unwrap(),
                finish_reason: FinishReason::Stop,
                usage: None,
            },
            data: ProbeReport {
                decision_tree: ProbeTree {
                    root: Text::new("fixture").unwrap(),
                    nodes: Default::default(),
                },
                prediction_matrix: Default::default(),
                discarded_checks: vec![],
                inseparable_groups: vec![],
                limitations: vec![],
            },
        }),
        _ => unreachable!(),
    }
}

fn patch_help_effect() {
    use squad_protocol::*;
    let mut a = app();
    let source = SavedFollowup {
        mode: FollowupMode::Patch,
        question: EventId::new(),
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: vec!["alpha".parse().unwrap()],
        leader: Some("alpha".parse().unwrap()),
        summary: false,
        prd_staged: false,
        prd_free_roster: false,
    };
    let trigger = help_event(
        EnvelopePayload::UserMessage(UserMessage {
            input: UserMessageInput {
                message_id: MessageId::new(),
                text: Text::new(format!(
                    "{SAVED_FOLLOWUP_PREFIX}{}",
                    serde_json::to_string(&source).unwrap()
                ))
                .unwrap(),
                quote: None,
                reply_to: None,
                tournament_entry_tokens: None,
            },
            body: "Patch the saved plan".into(),
            resolved_quotes: vec![],
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
        1,
    );
    let work = WorkStateEvent {
        work_id: WorkId::new(),
        trigger_event_id: trigger.base.id,
        target: Target::Member("alpha".parse().unwrap()),
        context_id: ContextId("member:alpha".into()),
        attempt: 1,
        status: WorkStatus::Running,
        error: None,
        debate_id: None,
        case_id: None,
        contest_id: None,
    };
    let mut snapshot = a.session.snapshot.clone();
    snapshot.events = vec![
        trigger,
        help_event(EnvelopePayload::WorkState(work.clone()), 2),
    ];
    a.session.restore(snapshot.clone());
    a.session.last_error = Some("An earlier stage failed".into());
    assert_eq!(a.help_context(), HelpContext::PatchRunning);
    press(&mut a, KeyCode::F(1), KeyModifiers::NONE);
    assert_eq!(
        a.help.as_ref().unwrap().display_context(),
        HelpContext::PatchRunning
    );
    let topic = help::topic(HelpContext::PatchRunning);
    assert!(topic.summary.contains("seconds to a few minutes"));
    assert!(topic.summary.contains("finding ledger"));
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    let mut done = work;
    done.status = WorkStatus::Completed;
    snapshot
        .events
        .push(help_event(EnvelopePayload::WorkState(done), 3));
    a.session.restore(snapshot);
    assert_ne!(a.help_context(), HelpContext::PatchRunning);
}

fn help_event(
    content: squad_protocol::EnvelopePayload,
    seq: i64,
) -> squad_protocol::CommittedEnvelope {
    use squad_protocol::*;
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::System,
            recipients: vec![Recipient::Me],
            created_at: "2026-11-29T00:00:00Z".parse().unwrap(),
        },
        content,
        commit: CommitFields {
            seq: Cursor::new(seq).unwrap(),
            accepted_at: "2026-11-29T00:00:00Z".parse().unwrap(),
            commit_index: 0,
            commit_size: 1,
        },
    }
}
