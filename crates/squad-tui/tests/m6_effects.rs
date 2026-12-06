use ratatui::{Terminal, backend::TestBackend};
use squad_tui::{
    app::App,
    event_loop,
    fx::TerminalCaps,
    session::FakeRoom,
};
use std::{sync::Arc, time::Duration};
use tokio::sync::mpsc;

#[tokio::test(start_paused = true)]
async fn fx_off_and_no_color_idle_rooms_disarm_every_animation_timer() {
    for (name, value) in [("SQUAD_FX", "off"), ("NO_COLOR", "1")] {
        let caps = TerminalCaps::resolve(
            |key| (key == name).then(|| value.into()),
            false,
            (80, 24).into(),
        )
        .unwrap();
        let mut app = App::new(caps);
        app.composed.started = true;
        let (tx, mut rx) = mpsc::channel(1);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(5)).await;
            drop(tx);
        });
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        squad_test_support::timeout(
            Duration::from_secs(15),
            "m6_effects event loop exits after fixture input closes",
            event_loop::run(&mut app, Arc::new(FakeRoom::new()), &mut terminal, &mut rx),
        )
        .await
        .expect("event loop completion")
        .unwrap();
        assert_eq!(app.draws, 1, "idle frames for {name}");
    }
}
