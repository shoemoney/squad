use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    transcript::{CardState, ReplyCard},
};

fn app() -> App {
    let caps = TerminalCaps::resolve(
        |k| (k == "SQUAD_FX").then(|| "off".into()),
        false,
        (80, 24).into(),
    )
    .unwrap();
    App::new(caps)
}
fn mid(n: usize) -> MessageId {
    format!("01900000-0000-7000-8000-{n:012x}").parse().unwrap()
}
fn card(n: usize, author: &str, text: &str, terminal: Option<WorkStatus>) -> ReplyCard {
    ReplyCard {
        id: mid(n),
        work_id: None,
        terminal,
        author: Actor::Member(Nick::new(author).unwrap()),
        attempt: 1,
        text: text.into(),
        pending_text: String::new(),
        next_chunk: 0,
        complete: true,
    }
}

#[test]
fn card_state_distinguishes_streaming_incomplete_and_superseded() {
    let mut app = app();
    let t = &mut app.session.transcript;
    t.cards.insert(
        mid(1),
        card(1, "claude", "done", Some(WorkStatus::Completed)),
    );
    t.cards
        .insert(mid(2), card(2, "grok", "part", Some(WorkStatus::Failed)));
    t.cards.insert(
        mid(3),
        card(3, "gemini", "part", Some(WorkStatus::Cancelled)),
    );
    let mut live = card(4, "openai", "str", None);
    live.complete = false;
    t.cards.insert(mid(4), live);
    t.supersede(mid(1), mid(5));
    assert_eq!(t.state_of(mid(1)), Some(CardState::Superseded));
    assert_eq!(t.state_of(mid(2)), Some(CardState::Incomplete(false)));
    assert_eq!(t.state_of(mid(3)), Some(CardState::Incomplete(true)));
    assert_eq!(t.state_of(mid(4)), Some(CardState::Streaming));
    assert_eq!(t.state_of(mid(9)), None);
    t.clear();
    assert!(t.superseded.is_empty() && t.cards.is_empty());
}
