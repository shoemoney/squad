use squad_protocol::MessageId;
use squad_tui::widgets::transcript::{TranscriptMessage, TranscriptView};
fn id(n: usize) -> MessageId {
    format!("01900000-0000-7000-8000-{n:012x}").parse().unwrap()
}
fn fixture(width: u16) -> TranscriptView {
    let mut view = TranscriptView::new(width);
    let mut message = TranscriptMessage::new(
        id(1),
        "claude",
        "A **clear answer** with 中文 and emoji 👩‍💻.\n\n```rust\nlet answer = 42;\n```\n\nA streaming tail",
    );
    message.version = "4.7".into();
    message.quotes = vec!["me: How does this work?".into()];
    message.status = "streaming".into();
    message.complete = false;
    view.upsert(message);
    view.upsert(TranscriptMessage::new(
        id(2),
        "gemini",
        "The second reply stays in participant order.",
    ));
    view
}
#[test]
fn prepend_reflow_attempt_replacement_and_presentation_heights() {
    let mut view = fixture(40);
    let anchor = view.anchor_at(0).unwrap();
    let old = view.total_rows();
    let mut message = view.message(id(1)).unwrap().clone();
    message.before_body.push("ROUND 1".into());
    message.presentation.banner_mode = 1;
    message.after_body.push("score 7 to 8".into());
    message.presentation.scorecard_expanded = true;
    view.upsert(message.clone());
    assert!(view.total_rows() > old);
    view.prepend([TranscriptMessage::new(id(3), "me", "Older page")]);
    assert_eq!(view.row_for_anchor(anchor), Some(3));
    view.resize(80);
    assert_eq!(view.row_for_anchor(anchor), Some(3));
    message.attempt += 1;
    message.source = "replacement".into();
    view.upsert(message);
    assert_eq!(view.len(), 3);
    assert_eq!(view.message(id(1)).unwrap().source, "replacement");
}

#[test]
fn cache_noop_and_source_anchor_survive_reflow_and_offscreen_preceding_growth() {
    let mut view = TranscriptView::new(40);
    view.upsert(TranscriptMessage::new(id(1), "claude", "Short prefix"));
    view.upsert(TranscriptMessage::new(
        id(2),
        "me",
        "abcdefghij ".repeat(30),
    ));
    let anchor = view.anchor_at(8).unwrap();
    let stats = view.cache_stats(id(2)).unwrap();
    view.upsert(view.message(id(2)).unwrap().clone());
    assert_eq!(view.cache_stats(id(2)).unwrap(), stats);
    view.upsert(TranscriptMessage::new(
        id(1),
        "claude",
        "growing earlier\n\nparagraph\n\nmore",
    ));
    let resolved = view.row_for_anchor(anchor).unwrap();
    assert_eq!(view.anchor_at(resolved).unwrap(), anchor);
    view.resize(80);
    let after = view
        .anchor_at(view.row_for_anchor(anchor).unwrap())
        .unwrap();
    assert_eq!(after.id, anchor.id);
    assert!(after.source_grapheme <= anchor.source_grapheme);
}

