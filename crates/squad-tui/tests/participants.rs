use squad_protocol::PresenceStatus;
use squad_tui::widgets::participants::ParticipantView;

#[test]
fn protocol_models_keep_personas_distinct_exclude_judge_and_presence_is_idempotent() {
    use squad_protocol::{Actor, Model, Presence, Text};
    let model = Model {
        nick: Actor::Judge,
        requested_slug: Text::new("provider/model").unwrap(),
        resolved_slug: Text::new("provider/model-v4.7").unwrap(),
        roster_order: None,
        context_length: 1000,
        pricing: Default::default(),
        resolved_at: "2026-11-24T00:00:00Z".parse().unwrap(),
    };
    assert!(ParticipantView::from_model(&model, "4.7").is_none());
    let mut first = model.clone();
    first.nick = Actor::Member("persona_a".parse().unwrap());
    first.roster_order = Some(0);
    let mut second = first.clone();
    second.nick = Actor::Member("persona_b".parse().unwrap());
    second.roster_order = Some(1);
    let mut a = ParticipantView::from_model(&first, "4.7").unwrap();
    let b = ParticipantView::from_model(&second, "4.7").unwrap();
    assert_eq!(a.model, b.model);
    assert_ne!(a.nick, b.nick);
    let presence = Presence {
        nick: "persona_a".parse().unwrap(),
        status: PresenceStatus::Streaming,
        work_id: None,
        queue_depth: 4,
        error_code: None,
        observed_at: model.resolved_at,
    };
    a.apply_presence(&presence);
    a.apply_presence(&presence);
    assert_eq!(a.queue_depth, 4);
    assert_eq!(a.wins, 0);
    assert_eq!(a.trophies, 0);
}
