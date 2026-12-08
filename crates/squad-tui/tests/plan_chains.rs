#[path = "support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    now_what::{Action, ResultPlan, followup_request},
    plan_chain::{self, ChainFinding},
    save::SavedResult,
    session::LifecycleStatus,
};
fn app() -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session.snapshot.context.roster = vec![
        "member0".parse().unwrap(),
        "member1".parse().unwrap(),
        "member2".parse().unwrap(),
    ];
    app
}
fn resolve_cost_quote(a: &mut App) -> FollowupQuoteAuthority {
    assert!(a.now_what.quote_pending);
    let Some(Request::FollowupQuote { request_id, .. }) = a.pending.take() else {
        panic!("expected authoritative quote")
    };
    let authority = FollowupQuoteAuthority {
        tournament: None,
        quote_request_id: request_id,
        fingerprint: "ab".repeat(32),
        disclosure: None,
    };
    a.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
        approval: Some(authority.clone()),
        estimate: DebateEstimate {
            estimated_usd: 0.,
            reserved_usd: 0.,
            remaining_usd: 0.,
            model_calls: 1,
        },
    }));
    assert!(a.pending.is_none(), "pricing must never admit a follow-up");
    authority
}

fn result(path: &std::path::Path) -> ResultPlan {
    let text = "ORIGINAL_CHAIN_PLAN";
    std::fs::write(path, text).unwrap();
    let mut r = ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind: ContestKind::Tournament,
        question: "ORIGINAL_CHAIN_QUESTION".into(),
        rematch_prompt: "original".into(),
        rematch_command: None,
        plan: Some(text.into()),
        action: None,
        champion: Some("member0".into()),
        members: vec!["member0".into(), "member1".into(), "member2".into()],
        saved: Some(SavedResult {
            path: path.into(),
            markdown: text.into(),
            acknowledgement: "saved".into(),
        }),
        root: Some(path.into()),
        findings: None,
        status: LifecycleStatus::Complete,
        error: None,
        can_save: true,
    };
    plan_chain::record(&mut r, None, None);
    r
}
fn key(a: &mut App, c: char) {
    a.now_what_event(&Event::Key(KeyEvent::new(
        KeyCode::Char(c),
        KeyModifiers::NONE,
    )));
}
fn rendered(a: &App, height: u16) -> String {
    let area = Rect::new(0, 0, 80, height);
    let mut b = Buffer::empty(area);
    a.now_what.menu.as_ref().unwrap().render(
        area,
        &mut b,
        &squad_tui::theme::Theme::new(squad_tui::fx::ColorTier::NoColor),
        false,
    );
    (0..height)
        .map(|y| (0..80).map(|x| b[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn write_prd_is_present_for_every_mode_and_terminal_state() {
    let dir = tempfile::tempdir().unwrap();
    let r = result(&dir.path().join("plan.md"));
    let kinds = [
        ContestKind::Tournament,
        ContestKind::Debate,
        ContestKind::BlowItUp,
        ContestKind::NegativeNancy,
        ContestKind::Forge,
        ContestKind::Grill,
        ContestKind::BassAckwardsPrd,
        ContestKind::Tune,
        ContestKind::Census,
        ContestKind::Crosscheck,
        ContestKind::Survey,
        ContestKind::Probe,
        ContestKind::Forecast,
        ContestKind::Decide,
        ContestKind::Negotiate,
        ContestKind::Readback,
        ContestKind::Debugging,
        ContestKind::Trace,
        ContestKind::Rank,
    ];
    for kind in kinds {
        for status in [
            LifecycleStatus::Complete,
            LifecycleStatus::CompleteWithOpenItems,
            LifecycleStatus::Unjudged,
            LifecycleStatus::Failed,
            LifecycleStatus::Stopped,
            LifecycleStatus::Cancelled,
        ] {
            let mut a = app();
            let mut r = r.clone();
            r.kind = kind;
            r.status = status;
            a.now_what.result = Some(r);
            a.rebuild_now_what();
            let m = a.now_what.menu.as_ref().unwrap();
            let option = m
                .options
                .iter()
                .find(|o| o.action == Action::Prd)
                .expect("PRD in every state");
            assert_eq!(option.key, 'w');
            assert!(option.label.contains("PRD"));
            a.now_what
                .menu
                .as_mut()
                .unwrap()
                .key(crossterm::event::KeyEvent::new(
                    crossterm::event::KeyCode::Tab,
                    crossterm::event::KeyModifiers::NONE,
                ));
            let text = rendered(&a, 24);
            assert!(
                text.contains("Keep going")
                    && text.contains("Finish")
                    && text.contains("[w]")
                    && text.contains("[q]"),
                "{kind:?}/{status:?}: {text}"
            );
        }
    }
}
#[test]
fn patch_preserves_ledger_and_recommends_nancy_while_findings_remain() {
    let dir = tempfile::tempdir().unwrap();
    let mut r = result(&dir.path().join("plan.md"));
    let chain = r.chain.as_mut().unwrap();
    chain.findings = vec![
        ChainFinding {
            id: "F1".into(),
            source: dir.path().join("plan.md"),
            detail: "SURVIVING_AUTH_RISK".into(),
            fixed: false,
            handling: "Unresolved".into(),
        },
        ChainFinding {
            id: "F2".into(),
            source: dir.path().join("plan.md"),
            detail: "CAPACITY_RISK".into(),
            fixed: false,
            handling: "Unresolved".into(),
        },
    ];
    r.action = Some(Action::Patch);
    let text = "PATCHED_CHAIN_PLAN\n[F1] fixed: authentication added\n[F2] accepted: capacity gate required";
    let path = dir.path().join("patched.md");
    std::fs::write(&path, text).unwrap();
    r.saved = Some(SavedResult {
        path,
        markdown: text.into(),
        acknowledgement: "saved".into(),
    });
    r.plan = Some(text.into());
    plan_chain::record(&mut r, None, None);
    let chain = r.chain.as_ref().unwrap();
    assert_eq!((chain.fixed(), chain.surviving()), (1, 1));
    assert!(chain.findings[1].handling.starts_with("accepted:"));
    let mut a = app();
    saved_followups::attach(&mut a, &mut r);
    let request = followup_request(&r, Action::Prd, &a.session.snapshot.context).unwrap();
    assert!(matches!(
        request,
        Request::FollowupStart {
            source: SavedFollowup {
                prd_staged: false,
                prd_free_roster: false,
                mode: FollowupMode::Prd,
                ..
            },
            ..
        }
    ));
    let end_result = r.chain.as_ref().unwrap().material();
    for marker in [
        "PATCHED_CHAIN_PLAN",
        "SURVIVING_AUTH_RISK",
        "authentication added",
        "capacity gate required",
        "ORIGINAL_CHAIN_QUESTION",
    ] {
        assert!(end_result.contains(marker), "{marker}: {end_result}");
    }
    a.now_what.result = Some(r);
    a.rebuild_now_what();
    let m = a.now_what.menu.as_ref().unwrap();
    assert_eq!(m.options[m.selected].action, Action::Nancy);
    let nancy = m
        .options
        .iter()
        .position(|row| row.action == Action::Nancy)
        .unwrap();
    assert!(!m.unavailable.contains_key(&nancy));
    key(&mut a, 'w');
    assert!(
        matches!(&a.pending,Some(Request::FollowupQuote {source,..}) if source.mode==FollowupMode::Prd)
    );
    resolve_cost_quote(&mut a);
    assert!(
        a.now_what
            .menu
            .as_ref()
            .unwrap()
            .title
            .join(" ")
            .contains("1 surviving finding, 1 fixed")
    );
    assert!(
        a.pending.is_none(),
        "a resolved price must not start provider work"
    );
}
#[test]
fn manifest_restores_chain_pending_action_and_distinct_new_plans() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = app();
    a.configure_guidance(dir.path(), None);
    a.now_what.result = Some(result(&dir.path().join("one.md")));
    a.persist_plan_chains().unwrap();
    let first = a
        .now_what
        .result
        .as_ref()
        .unwrap()
        .chain
        .as_ref()
        .unwrap()
        .id;
    let mut resumed = app();
    resumed.configure_guidance(dir.path(), None);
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
        first
    );
    assert_eq!(resumed.now_what.chains.len(), 1);
    resumed.now_what.lineage = Some((resumed.now_what.result.clone().unwrap(), Action::Nancy));
    let pending = (MessageId::new(), EventId::new());
    resumed.now_what.pending_reply = Some(pending);
    resumed.persist_plan_chains().unwrap();
    let mut active = app();
    active.configure_guidance(dir.path(), None);
    assert_eq!(active.now_what.pending_reply, Some(pending));
    assert_eq!(active.now_what.lineage.as_ref().unwrap().1, Action::Nancy);
    assert!(active.begin_plan_chain());
    assert!(active.now_what.result.is_none());
    assert!(active.now_what.lineage.is_none());
    active.now_what.result = Some(result(&dir.path().join("two.md")));
    active.persist_plan_chains().unwrap();
    assert_ne!(
        active
            .now_what
            .result
            .as_ref()
            .unwrap()
            .chain
            .as_ref()
            .unwrap()
            .id,
        first
    );
    assert_eq!(active.now_what.chains.len(), 2);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(dir.path().join("plan-chains.json"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
}
#[test]
fn changed_file_and_manifest_write_failure_never_queue_a_followup() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("plan.md");
    let mut a = app();
    a.configure_guidance(dir.path(), None);
    let mut r = result(&path);
    saved_followups::attach(&mut a, &mut r);
    a.now_what.result = Some(r);
    a.rebuild_now_what();
    std::fs::write(&path, "CHANGED_FILE").unwrap();
    key(&mut a, 'w');
    assert!(
        a.now_what.confirmation.is_none(),
        "changed files must fail before pricing or confirmation"
    );
    assert!(a.pending.is_none());
    assert!(
        a.now_what
            .result
            .as_ref()
            .unwrap()
            .error
            .as_ref()
            .unwrap()
            .contains("changed")
    );
    assert!(rendered(&a, 24).contains("[q]"));
    // A confirmation key queued before the refusal still cannot start work.
    key(&mut a, 'y');
    assert!(a.pending.is_none());
    assert!(a.now_what.confirmation.is_none());
    std::fs::write(&path, "ORIGINAL_CHAIN_PLAN").unwrap();
    a.rebuild_now_what();
    let blocked = dir.path().join("blocked");
    std::fs::write(&blocked, "not a directory").unwrap();
    a.now_what.chain_path = Some(blocked.join("plan-chains.json"));
    key(&mut a, 'w');
    resolve_cost_quote(&mut a);
    key(&mut a, 'y');
    assert!(a.pending.is_none());
    assert!(a.now_what.lineage.is_none());
    assert!(
        a.now_what
            .result
            .as_ref()
            .unwrap()
            .error
            .as_ref()
            .unwrap()
            .contains("Chain not saved")
    );
}
#[test]
fn nine_choices_and_group_labels_fit_and_scroll_without_losing_exit() {
    use squad_tui::widgets::menu::{Menu, OptionRow};
    let mut a = app();
    let options = (0..9)
        .map(|i| OptionRow {
            key: if i == 8 { 'q' } else { char::from(b'a' + i) },
            label: format!("Choice {i}"),
            compact_label: None,
            description: "A useful step with a deliberately long description which must compact"
                .into(),
            price: Some("free".into()),
            action: if i == 8 {
                Action::Leave
            } else {
                Action::BlowUp
            },
        })
        .collect();
    let mut m = Menu::new(
        vec![
            "Result saved".into(),
            "Saved so far: plan, 9 findings, patched plan".into(),
            "Now what?".into(),
        ],
        options,
        8,
    );
    m.groups = vec![(0, "Keep going".into()), (7, "Finish".into())];
    m.hint = "Enter choose · Esc leave\n$ / @ / F1 / palette: normal prompt; result kept".into();
    a.now_what.menu = Some(m);
    let text = rendered(&a, 24);
    for marker in [
        "Keep going",
        "Finish",
        "1. [a]",
        "9. [q]",
        "Esc leave",
        "result kept",
    ] {
        assert!(text.contains(marker), "{marker}: {text}");
    }
    a.now_what.menu.as_mut().unwrap().selected = 8;
    let text = rendered(&a, 14);
    assert!(
        text.contains("> 9. [q]") && text.contains("Esc leave"),
        "{text}"
    );
}

#[test]
fn saved_prd_with_open_findings_recommends_read_and_groups_revision_under_keep_going() {
    let dir = tempfile::tempdir().unwrap();
    let mut r = result(&dir.path().join("prd.md"));
    r.action = Some(Action::Prd);
    r.kind = ContestKind::BassAckwardsPrd;
    r.findings = Some("accepted risk remains".into());
    plan_chain::record(&mut r, None, None);
    let mut a = app();
    a.now_what.result = Some(r);
    a.rebuild_now_what();
    let m = a.now_what.menu.as_ref().unwrap();
    assert_eq!(m.options[m.selected].action, Action::Read);
    assert!(m.compact().contains("[w]Revise PRD"));
    assert!(!m.compact().contains("[w]rite PRD"));
    let revise = m
        .options
        .iter()
        .position(|o| o.key == 'w' && o.label == "Revise the PRD")
        .unwrap();
    let finish = m
        .groups
        .iter()
        .find(|(_, label)| label == "Finish")
        .unwrap()
        .0;
    assert!(revise < finish);
    assert_eq!(m.options[finish].action, Action::Leave);
}

#[test]
fn unadmitted_intent_returns_to_choices_without_automatically_repeating_paid_work() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = app();
    a.configure_guidance(dir.path(), None);
    let mut r = result(&dir.path().join("plan.md"));
    saved_followups::attach(&mut a, &mut r);
    let request = followup_request(&r, Action::Prd, &a.session.snapshot.context).unwrap();
    a.now_what.result = Some(r.clone());
    a.now_what.lineage = Some((r, Action::Prd));
    a.now_what.pending_request = Some(request);
    a.persist_plan_chains().unwrap();
    let mut resumed = app();
    resumed.configure_guidance(dir.path(), None);
    resumed.restore_plan_chain_intent();
    assert!(resumed.pending.is_none());
    assert!(resumed.now_what.lineage.is_none());
    assert!(resumed.now_what.pending_request.is_none());
    assert!(
        resumed
            .now_what
            .result
            .as_ref()
            .unwrap()
            .error
            .as_ref()
            .unwrap()
            .contains("not started")
    );
    resumed.rebuild_now_what();
    resumed
        .now_what
        .menu
        .as_mut()
        .unwrap()
        .key(crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Tab,
            crossterm::event::KeyModifiers::NONE,
        ));
    assert!(rendered(&resumed, 24).contains("[w]"));
    assert!(rendered(&resumed, 24).contains("[q]"));
}
#[test]
fn failed_save_resumes_the_same_job_without_losing_path_or_request_identity() {
    use squad_tui::save::{SaveJob, SaveSource};
    let dir = tempfile::tempdir().unwrap();
    let mut a = app();
    a.configure_guidance(dir.path(), None);
    let mut r = result(&dir.path().join("plan.md"));
    r.saved = None;
    r.error = Some("disk temporarily full".into());
    let id = r.id;
    let request_id = EventId::new();
    let path = dir.path().join("custom-patched.md");
    a.now_what.result = Some(r);
    a.now_what.retry_save = Some((
        id,
        SaveJob {
            request_id,
            source: SaveSource::Text("NEW_PATCH_BYTES".into()),
            mode: "message".into(),
            kind: None,
            prompt: "ORIGINAL_CHAIN_QUESTION".into(),
            explicit: Some(path.clone()),
            cwd: dir.path().into(),
            meta: Default::default(),
        },
    ));
    a.persist_plan_chains().unwrap();
    let mut resumed = app();
    resumed.configure_guidance(dir.path(), None);
    let (actual, job) = resumed
        .prepare_now_what()
        .expect("exact local save resumes");
    assert_eq!(actual, id);
    assert_eq!(job.request_id, request_id);
    assert_eq!(job.explicit, Some(path));
    assert!(matches!(job.source,SaveSource::Text(text) if text=="NEW_PATCH_BYTES"));
    assert!(resumed.pending.is_none());
}

#[test]
fn resumed_result_does_not_cover_newer_ordinary_work_but_retains_patch_reply_identity() {
    for same_reply in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut a = app();
        a.configure_guidance(dir.path(), None);
        let mut r = result(&dir.path().join("plan.md"));
        saved_followups::attach(&mut a, &mut r);
        let mut newest = a
            .session
            .snapshot
            .events
            .iter()
            .find_map(|e| {
                if let EnvelopePayload::UserMessage(m) = &e.content {
                    Some(m.clone())
                } else {
                    None
                }
            })
            .unwrap();
        newest.contest_id = None;
        newest.input.message_id = MessageId::new();
        newest.body = "AUDIT_RECOVERED".into();
        if same_reply {
            r.id = newest.input.message_id.to_string().parse().unwrap();
            r.action = Some(Action::Patch);
        }
        a.now_what.result = Some(r);
        a.persist_plan_chains().unwrap();
        let mut resumed = app();
        // The real adapter loads preferences before the room snapshot arrives.
        resumed.configure_guidance(dir.path(), None);
        resumed
            .session
            .snapshot
            .events
            .push(saved_followups::committed(EnvelopePayload::UserMessage(
                newest,
            )));
        resumed.restore_plan_chain_intent();
        resumed.restore_now_what();
        assert_eq!(resumed.now_what.menu.is_some(), same_reply);
        assert!(
            resumed.now_what.result.as_ref().unwrap().saved.is_some(),
            "historical results remain available explicitly"
        );
        assert_eq!(
            resumed.now_what.chains.len(),
            1,
            "old plan remains archived"
        );
    }
}

#[test]
fn scripted_prd_freshness_uses_its_first_state_not_later_workflow_progress() {
    for started_after_input in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut a = app();
        a.configure_guidance(dir.path(), None);
        let mut r = result(&dir.path().join("plan.md"));
        r.kind = ContestKind::BassAckwardsPrd;
        saved_followups::attach(&mut a, &mut r);
        let mut newest = a
            .session
            .snapshot
            .events
            .iter()
            .find_map(|e| {
                if let EnvelopePayload::UserMessage(m) = &e.content {
                    Some(m.clone())
                } else {
                    None
                }
            })
            .unwrap();
        newest.contest_id = None;
        newest.input.message_id = MessageId::new();
        newest.body = "NEW_ORDINARY_WORK".into();
        let state = EnvelopePayload::BassAckwardsPrdState(BassAckwardsPrdState {
            contest_id: r.id,
            state_version: 1,
            state: BassAckwardsPrdStatus::Preflight,
            step_id: None,
            round: 0,
            artifact_event_ids: vec![],
            terminal_reason: None,
        });
        let first = saved_followups::committed(state.clone());
        let progress = saved_followups::committed(state);
        let input = saved_followups::committed(EnvelopePayload::UserMessage(newest));
        a.now_what.result = Some(r);
        a.persist_plan_chains().unwrap();
        let mut resumed = app();
        resumed.configure_guidance(dir.path(), None);
        resumed.session.snapshot.events = if started_after_input {
            vec![input, first, progress]
        } else {
            vec![first, input, progress]
        };
        resumed.restore_plan_chain_intent();
        resumed.restore_now_what();
        assert_eq!(resumed.now_what.menu.is_some(), started_after_input);
        assert_eq!(resumed.now_what.chains.len(), 1);
    }
}

#[test]
fn admitted_script_intent_keeps_lineage_when_later_ordinary_input_is_queued() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = app();
    a.configure_guidance(dir.path(), None);
    let mut r = result(&dir.path().join("plan.md"));
    saved_followups::attach(&mut a, &mut r);
    let request = followup_request(&r, Action::Prd, &a.session.snapshot.context).unwrap();
    let Request::FollowupStart { request_id, .. } = request.clone() else {
        panic!("reference")
    };
    a.now_what.result = Some(r.clone());
    a.now_what.lineage = Some((r, Action::Prd));
    a.now_what.pending_request = Some(request);
    let mut admitted = saved_followups::committed(EnvelopePayload::BassAckwardsPrdState(
        BassAckwardsPrdState {
            contest_id: ContestId::new(),
            state_version: 1,
            state: BassAckwardsPrdStatus::Preflight,
            step_id: None,
            round: 0,
            artifact_event_ids: vec![],
            terminal_reason: None,
        },
    ));
    admitted.base.correlation_id = request_id;
    let mut input = a
        .session
        .snapshot
        .events
        .iter()
        .find_map(|e| {
            if let EnvelopePayload::UserMessage(m) = &e.content {
                Some(m.clone())
            } else {
                None
            }
        })
        .unwrap();
    input.input.message_id = MessageId::new();
    input.contest_id = None;
    input.body = "LATER_ORDINARY_INPUT".into();
    a.session.snapshot.events.extend([
        admitted,
        saved_followups::committed(EnvelopePayload::UserMessage(input)),
    ]);
    a.persist_plan_chains().unwrap();
    let events = a.session.snapshot.events.clone();
    let mut resumed = app();
    resumed.configure_guidance(dir.path(), None);
    resumed.session.snapshot.events = events;
    resumed.restore_plan_chain_intent();
    assert!(resumed.now_what.lineage.is_some());
    assert!(resumed.now_what.pending_request.is_some());
    assert!(
        resumed.pending.is_none(),
        "admitted work is never queued again"
    );
}

#[test]
fn corrupt_chain_menu_preserves_file_and_restores_followups() {
    for broken in ["{\"version\":", "[]"] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("plan-chains.json");
        std::fs::write(&path, broken).unwrap();
        let mut a = app();
        let mut r = result(&dir.path().join("plan.md"));
        saved_followups::attach(&mut a, &mut r);
        a.now_what.result = Some(r);
        a.configure_plan_chains(dir.path());
        let menu = a.now_what.menu.as_ref().unwrap();
        assert_eq!(menu.selected, 0);
        assert_eq!(
            menu.options[0].label,
            "Start a fresh chain from this result"
        );
        assert_eq!(menu.options[1].label, "Open the file's folder path");
        assert_eq!(menu.options[menu.exit].label, "Leave");
        let screen = rendered(&a, 24);
        insta::assert_snapshot!("corrupt_chain_80x24", screen);
        key(&mut a, 'o');
        assert!(
            a.notice
                .as_ref()
                .unwrap()
                .contains(&dir.path().display().to_string())
        );
        assert!(a.now_what.chain_error.is_some());
        assert!(
            a.now_what
                .menu
                .as_ref()
                .unwrap()
                .title
                .iter()
                .any(|line| line.contains(&dir.path().display().to_string())),
            "folder path must be visible inside the menu overlay"
        );
        key(&mut a, 'f');
        assert!(a.now_what.chain_error.is_none());
        let bad = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("plan-chains.json.bad-")
            })
            .unwrap();
        assert_eq!(std::fs::read_to_string(bad).unwrap(), broken);
        assert!(
            serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(path).unwrap())
                .is_ok()
        );
        assert!(a.persist_plan_chains().is_ok());
        key(&mut a, 'n');
        assert_eq!(a.now_what.confirmation, Some(Action::Nancy));
        let quote = resolve_cost_quote(&mut a);
        key(&mut a, 'y');
        let Some(Request::FollowupApprove {
            quote_request_id,
            fingerprint,
            ..
        }) = &a.pending
        else {
            panic!("fresh chain must explicitly approve the quoted follow-up")
        };
        assert_eq!(*quote_request_id, quote.quote_request_id);
        assert_eq!(*fingerprint, quote.fingerprint);
    }
}

#[tokio::test]
async fn resume_settled_patch_reopens_same_menu_default_and_reminds_user() {
    use squad_tui::session::{FakeRoom, RoomPort};
    for outcome in [WorkStatus::Failed, WorkStatus::Completed] {
        for partial in [false, true] {
            if outcome == WorkStatus::Completed && !partial {
                continue;
            }
            let dir = tempfile::tempdir().unwrap();
            let mut live = app();
            live.configure_guidance(dir.path(), None);
            let mut prior = result(&dir.path().join("plan.md"));
            prior.findings = Some("Queue drops work".into());
            prior.chain.as_mut().unwrap().findings.push(ChainFinding {
                id: "F1".into(),
                source: dir.path().join("plan.md"),
                detail: "Queue drops work".into(),
                fixed: false,
                handling: "Needs a durable retry".into(),
            });
            saved_followups::attach(&mut live, &mut prior);
            let source_events = live.session.snapshot.events.clone();
            let room = FakeRoom::default();
            let message = MessageId::new();
            let trigger = room.commit(
                Actor::Me,
                EnvelopePayload::UserMessage(UserMessage {
                    input: UserMessageInput {
                        message_id: message,
                        text: Text::new("@member0 patch the plan").unwrap(),
                        quote: None,
                        reply_to: None,
                        tournament_entry_tokens: None,
                    },
                    body: "patch the plan".into(),
                    resolved_quotes: vec![],
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                }),
            );
            let work = WorkId::new();
            if outcome == WorkStatus::Completed {
                let replaced = WorkId::new();
                room.commit(
                    Actor::System,
                    EnvelopePayload::WorkState(WorkStateEvent {
                        work_id: replaced,
                        trigger_event_id: trigger,
                        target: Target::Member("member1".parse().unwrap()),
                        context_id: ContextId("main".into()),
                        attempt: 2,
                        status: WorkStatus::Failed,
                        error: None,
                        debate_id: None,
                        case_id: None,
                        contest_id: None,
                    }),
                );
                room.commit(
                    Actor::System,
                    EnvelopePayload::SystemNotice(SystemNotice {
                        code: Text::new("MODEL_FAILOVER").unwrap(),
                        text: Text::new("Member0 is patching instead.").unwrap(),
                        work_id: Some(replaced),
                        debate_id: None,
                        case_id: None,
                        contest_id: None,
                    }),
                );
            }
            if partial {
                room.commit(
                    Actor::Member("member0".parse().unwrap()),
                    EnvelopePayload::MessageFinal(Completion {
                        completed: CompletedGeneration {
                            generation: GenerationIdentity {
                                message_id: MessageId::new(),
                                work_id: work,
                                trigger_event_id: trigger,
                                attempt: 1,
                            },
                            model: "fixture/model".parse().unwrap(),
                            finish_reason: FinishReason::Stop,
                            usage: None,
                        },
                        in_reply_to_message_id: message,
                        content: "A bounded durable queue".into(),
                    }),
                );
            }
            room.commit(
                Actor::System,
                EnvelopePayload::WorkState(WorkStateEvent {
                    work_id: work,
                    trigger_event_id: trigger,
                    target: Target::Member("member0".parse().unwrap()),
                    context_id: ContextId("main".into()),
                    attempt: 1,
                    status: outcome.clone(),
                    error: None,
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                }),
            );
            live.now_what.result = Some(prior.clone());
            live.now_what.lineage = Some((prior, Action::Patch));
            live.now_what.pending_reply = Some((message, trigger));
            live.persist_plan_chains().unwrap();
            let mut snapshot = room.state().await;
            snapshot.context.roster = live.session.snapshot.context.roster.clone();
            snapshot.events.splice(0..0, source_events);
            for (i, e) in snapshot.events.iter_mut().enumerate() {
                e.commit.seq = Cursor::new(i as i64 + 1).unwrap();
            }
            let mut resumed = app();
            resumed.configure_guidance(dir.path(), None);
            resumed.session.restore(snapshot.clone());
            resumed.restore_plan_chain_intent();
            resumed.restore_now_what();
            live.session.restore(snapshot);
            let live_job = live.prepare_now_what();
            let expected = live.now_what.menu.as_ref().unwrap();
            let restored = resumed
                .now_what
                .menu
                .as_ref()
                .expect("settled patch menu restored");
            assert_eq!(
                restored.options[restored.selected].action,
                expected.options[expected.selected].action
            );
            assert_eq!(
                resumed.now_what.result.as_ref().unwrap().status,
                if outcome == WorkStatus::Failed {
                    LifecycleStatus::Failed
                } else {
                    LifecycleStatus::Complete
                }
            );
            let text = rendered(&resumed, 24);
            assert!(
                text.contains("Resumed: Patch")
                    && text.contains("Now what?")
                    && text.contains("[q]"),
                "{text}"
            );
            if let Ok(folder) = std::env::var("SQUAD_CHAIN_B_CAPTURES") {
                std::fs::write(
                    format!(
                        "{folder}/resume-patch-{}-{partial}.txt",
                        if outcome == WorkStatus::Failed {
                            "failed"
                        } else {
                            "complete"
                        }
                    ),
                    &text,
                )
                .unwrap();
            }
            if partial {
                assert!(live_job.is_some());
                assert!(
                    resumed.prepare_now_what().is_some(),
                    "save job must reach event loop after restore"
                );
            } else {
                let mut again = app();
                again.configure_guidance(dir.path(), None);
                assert_eq!(
                    again.now_what.result.as_ref().unwrap().action,
                    Some(Action::Patch)
                );
                let menu = resumed.now_what.menu.as_ref().unwrap();
                assert!(
                    !menu.unavailable.contains_key(&menu.selected),
                    "restored Retry must be usable: {:?}",
                    menu.unavailable
                );
                key(&mut resumed, 'r');
                assert!(
                    resumed.pending.is_some() || resumed.now_what.confirmation.is_some(),
                    "Retry must reach admission"
                );
                assert!(
                    resumed.now_what.lineage.is_some() || resumed.now_what.confirmation.is_some()
                );
                let mut again = app();
                again.configure_guidance(dir.path(), None);
                assert_eq!(
                    again.now_what.result.as_ref().unwrap().action,
                    Some(Action::Patch)
                );
                assert_eq!(
                    again.now_what.result.as_ref().unwrap().status,
                    LifecycleStatus::Failed
                );
            }
        }
    }
}

#[tokio::test]
async fn patch_result_waits_for_complete_failover_commit() {
    use squad_tui::session::{FakeRoom, RoomPort};
    let dir = tempfile::tempdir().unwrap();
    let mut live = app();
    let prior = result(&dir.path().join("plan.md"));
    let message = MessageId::new();
    let trigger = EventId::new();
    let failed = WorkId::new();
    let replacement = WorkId::new();
    let room = FakeRoom::default();
    let state = |work_id, status| {
        EnvelopePayload::WorkState(WorkStateEvent {
            work_id,
            trigger_event_id: trigger,
            target: Target::Member("member0".parse().unwrap()),
            context_id: ContextId("main".into()),
            attempt: 1,
            status,
            error: None,
            debate_id: None,
            case_id: None,
            contest_id: None,
        })
    };
    room.commit(Actor::System, state(failed, WorkStatus::Failed));
    room.commit(Actor::System, state(replacement, WorkStatus::Queued));
    room.commit(
        Actor::System,
        EnvelopePayload::SystemNotice(SystemNotice {
            code: Text::new("MODEL_FAILOVER").unwrap(),
            text: Text::new("Member0 is patching instead.").unwrap(),
            work_id: Some(failed),
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
    );
    let mut snapshot = room.state().await;
    for (index, event) in snapshot.events.iter_mut().enumerate() {
        event.commit.commit_index = index as u32;
        event.commit.commit_size = 3;
    }
    live.now_what.result = Some(prior.clone());
    live.now_what.lineage = Some((prior, Action::Patch));
    live.now_what.pending_reply = Some((message, trigger));
    // The broadcaster may yield after any envelope, including the terminal
    // failure that precedes its replacement in this single durable transaction.
    let remainder = snapshot.events.split_off(1);
    live.session.restore(snapshot);
    assert!(live.prepare_now_what().is_none());
    assert_eq!(
        live.now_what.pending_reply,
        Some((message, trigger)),
        "partial commit must not consume the pending Patch"
    );
    live.session.snapshot.events.extend(remainder);
    assert!(live.prepare_now_what().is_none());
    assert_eq!(
        live.now_what.pending_reply,
        Some((message, trigger)),
        "queued replacement still owns the Patch"
    );
    room.commit(Actor::System, state(replacement, WorkStatus::Completed));
    let completed = room.state().await.events.pop().unwrap();
    live.session.snapshot.events.push(completed);
    assert!(live.prepare_now_what().is_none());
    assert!(live.now_what.pending_reply.is_none());
    assert_eq!(
        live.now_what.result.as_ref().unwrap().status,
        LifecycleStatus::Complete
    );
}

#[test]
fn saved_location_resumes_from_directory_b_with_directory_a_and_missing_file_recovery() {
    const ROOT_ENV: &str = "SQUAD_SAVED_LOCATION_TEST_ROOT";
    const MISSING_ENV: &str = "SQUAD_SAVED_LOCATION_TEST_MISSING";
    if let Some(root) = std::env::var_os(ROOT_ENV) {
        let root = std::path::PathBuf::from(root);
        assert_eq!(
            std::env::current_dir().unwrap().canonicalize().unwrap(),
            root.join("B").canonicalize().unwrap()
        );
        let mut resumed = app();
        resumed.configure_guidance(&root.join("data"), None);
        resumed.rebuild_now_what();
        let saved = resumed
            .now_what
            .result
            .as_ref()
            .unwrap()
            .saved
            .as_ref()
            .unwrap();
        assert_eq!(saved.path, root.join("A/plan-1.md"));
        assert!(
            saved
                .location()
                .contains(&squad_tui::startup::tidy_path(&root.join("A/plan-1.md")))
        );
        let screen = rendered(&resumed, 24);
        assert!(screen.contains("plan-1.md"), "{screen}");
        let joined = screen.split_whitespace().collect::<String>();
        assert!(
            joined.contains(&squad_tui::startup::tidy_path(&root.join("A/plan-1.md"))),
            "{screen}"
        );
        if std::env::var_os(MISSING_ENV).is_some() {
            assert!(
                saved
                    .location()
                    .contains("file missing; use /save to save a fresh copy here")
            );
        } else {
            assert!(!saved.location().contains("file missing"));
        }
        return;
    }
    let root = tempfile::tempdir().unwrap();
    for directory in ["A", "B", "data"] {
        std::fs::create_dir(root.path().join(directory)).unwrap();
    }
    let path = squad_tui::save::write_numbered(
        &root.path().join("A"),
        "plan",
        "# Plan\n\nAccepted answer.\n",
    )
    .unwrap();
    let mut original = app();
    original.configure_guidance(&root.path().join("data"), None);
    original.now_what.result = Some(result(&path));
    original.persist_plan_chains().unwrap();
    for missing in [false, true] {
        if missing {
            std::fs::remove_file(&path).unwrap();
        }
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child.args(["--exact", "saved_location_resumes_from_directory_b_with_directory_a_and_missing_file_recovery"])
            .current_dir(root.path().join("B")).env(ROOT_ENV, root.path());
        if missing {
            child.env(MISSING_ENV, "1");
        } else {
            child.env_remove(MISSING_ENV);
        }
        let output = child.output().unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
