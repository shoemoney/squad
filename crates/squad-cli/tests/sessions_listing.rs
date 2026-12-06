use squad_cli::sessions::{Summary, render};

fn summary(id: &str, short_id: &str) -> Summary {
    Summary {
        id: id.into(),
        short_id: short_id.into(),
        last_opened: String::new(),
        opened_millis: 0,
        messages: 2,
        first_prompt: "Plan the launch".into(),
        name: "Plan the launch".into(),
        mode: String::new(),
        cost_micros: 0,
        damaged: false,
        store_path: "saved/squad.db".into(),
        diagnostic: None,
    }
}

#[test]
fn human_listing_shows_the_id_that_squad_r_accepts() {
    let rows = [summary("0190a1b2-c3d4-7000-8000-000000000001", "0190a1b2")];
    let text = render(&rows);
    let line = text.lines().next().unwrap();
    assert!(line.starts_with("0190a1b2  "), "{line}");
    assert!(line.contains("Plan the launch"), "{line}");
    assert!(text.contains("squad -r <id>"), "{text}");
    assert!(text.contains("squad sessions --json"), "{text}");
}
