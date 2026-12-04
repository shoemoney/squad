#[path = "../../squad-core/tests/support/m6_room.rs"]
mod support;
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};
use std::{sync::Arc, time::Duration};

#[tokio::test]
async fn background_debate_quote_renewal_restores_live_approval_and_back_controls() {
    let mut f = support::Fixture::with_roster(3).await;
    f.config.budget.debate_confirm_usd = 0.;
    let room = Arc::new(f.open(OpenMode::Interactive).await);
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(old),
        ..
    } = room.submit(f.request("@all $debate Compare designs")).await
    else {
        panic!("expected quote")
    };
    let (tx, mut rx) = tokio::sync::mpsc::channel(2);
    let running = room.clone();
    let db_path = f.config.data_dir.join("squad.db");
    let old_id = old.plan_id;
    let change = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let db = rusqlite::Connection::open(db_path).unwrap();
        let past =
            DateTime::from(std::time::SystemTime::now() - Duration::from_secs(1)).to_rfc3339();
        db.execute("UPDATE contests SET expires_at=?,plan_json=json_set(plan_json,'$.preflight.expiresAt',?)",rusqlite::params![past,past]).unwrap();
        running
            .submit(Request::SetVars {
                request_id: EventId::new(),
                updates: vec![parser::VariableUpdate {
                    name: parser::VariableName::Rounds,
                    value: 2,
                }],
            })
            .await;
        let state = running.state().await;
        let PendingPreflight::Contest(new) = state.pending_preflights[0].clone() else {
            panic!("expected renewed quote")
        };
        assert_ne!(new.plan_id, old_id);
        tokio::time::sleep(Duration::from_millis(150)).await;
        drop(tx);
        new
    });
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (100, 40).into()).unwrap());
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 40)).unwrap();
    tokio::time::timeout(
        Duration::from_secs(15),
        squad_tui::event_loop::run_with_clipboard(
            &mut app,
            room.clone(),
            &mut terminal,
            &mut rx,
            &mut Vec::new(),
        ),
    )
    .await
    .unwrap()
    .unwrap();
    let new = change.await.unwrap();
    assert_eq!(
        app.session.snapshot.preflights.len(),
        1,
        "background expiry lost live approval controls"
    );
    let PendingPreflight::Contest(visible) = &app.session.snapshot.preflights[0] else {
        panic!("expected typed review")
    };
    assert_eq!(visible.plan_id, new.plan_id);
    assert!(
        visible
            .warning
            .as_ref()
            .unwrap()
            .as_str()
            .contains("expired")
    );
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}
