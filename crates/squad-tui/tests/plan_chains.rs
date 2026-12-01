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
fn result(path: &std::path::Path) -> ResultPlan {
    let text = "ORIGINAL_CHAIN_PLAN";
    std::fs::write(path, text).unwrap();
    let mut r = ResultPlan {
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
fn patch_preserves_ledger_and_recommends_prd_with_current_plan() {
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
    let request = followup_request(&r, Action::Prd, &a.session.snapshot.context).unwrap();
    let Request::FreshMessage {
        parsed: ParsedInput::BassAckwardsPrd { end_result, .. },
        ..
    } = request
    else {
        panic!("fresh PRD")
    };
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
    assert_eq!(m.options[m.selected].action, Action::Prd);
    key(&mut a, 'w');
    assert!(
        a.now_what
            .menu
            .as_ref()
            .unwrap()
            .title
            .join(" ")
            .contains("Using: patched plan, 1 surviving findings, 1 fixed")
    );
    assert!(a.pending.is_none());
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
    a.now_what.result = Some(result(&path));
    a.rebuild_now_what();
    std::fs::write(&path, "CHANGED_FILE").unwrap();
    key(&mut a, 'w');
    key(&mut a, 'y');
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
    std::fs::write(&path, "ORIGINAL_CHAIN_PLAN").unwrap();
    let blocked = dir.path().join("blocked");
    std::fs::write(&blocked, "not a directory").unwrap();
    a.now_what.chain_path = Some(blocked.join("plan-chains.json"));
    key(&mut a, 'w');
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
fn saved_prd_recommends_an_attack_and_groups_revision_under_keep_going() {
    let dir = tempfile::tempdir().unwrap();
    let mut r = result(&dir.path().join("prd.md"));
    r.action = Some(Action::Prd);
    r.kind = ContestKind::BassAckwardsPrd;
    r.findings = Some("accepted risk remains".into());
    let mut a = app();
    a.now_what.result = Some(r);
    a.rebuild_now_what();
    let m = a.now_what.menu.as_ref().unwrap();
    assert_eq!(m.options[m.selected].action, Action::BlowUp);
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
