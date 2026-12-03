use ratatui::{buffer::Buffer, layout::Rect};
use squad_core::ping::{
    PingReport, PingResult,
    readiness::{Check, Readiness, VERSION},
};
use squad_protocol::roster::PickerCandidate;
use squad_tui::wizard::Picker;

fn picker_with_current_failure(detail: &str) -> Picker {
    let mut candidates = Vec::new();
    let mut models = Vec::new();
    for index in 0..4 {
        let nick = if index == 3 {
            "dropped".to_owned()
        } else {
            format!("free{index}")
        };
        let id = format!("fixture/{nick}");
        candidates.push(PickerCandidate {
            id: id.clone(),
            nick: nick.clone(),
            free: index < 3,
            note: None,
            order: index,
            hidden: false,
        });
        models.push(PingResult {
            nick,
            model: id,
            free: index < 3,
            price_known: index < 3,
            ok: index < 3,
            detail: if index == 3 {
                detail.into()
            } else {
                "Answered".into()
            },
            response: None,
            latency_ms: 1,
            cached_age_seconds: None,
            readiness: Some(Check {
                status: Readiness::Ready,
                reason: "Earlier ballot passed".into(),
                catalog_version: VERSION.into(),
                checked_at: 1,
            }),
        });
    }
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        true,
    );
    picker.apply_proven(
        [
            "fixture/dropped".to_owned(),
            "fixture/free0".to_owned(),
            "fixture/free1".to_owned(),
            "fixture/free2".to_owned(),
        ]
        .into(),
    );
    picker.selected = picker
        .results
        .iter()
        .position(|result| result.nick == "dropped")
        .unwrap();
    picker
}
fn frame(picker: &Picker) -> String {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 120, 32));
    picker.render(buffer.area, &mut buffer);
    (0..buffer.area.height)
        .map(|y| {
            (0..buffer.area.width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn current_not_found_overrides_historical_proof_and_stale_ready_status() {
    let mut picker = picker_with_current_failure("not found; dropped unavailable binding");
    let before = picker.results[picker.selected].clone();
    let screen = frame(&picker);
    let row = screen
        .lines()
        .find(|line| line.contains("dropped") && !line.contains("OpenRouter ID"))
        .unwrap();
    assert!(row.contains("not found"), "{screen}");
    assert!(
        !row.contains("✓ proven") && !row.contains("✓ ready"),
        "{screen}"
    );
    assert!(
        screen.contains("OpenRouter has no model by this name"),
        "{screen}"
    );
    assert!(
        !screen.contains("Earlier ballot passed"),
        "stale success must not replace the current failure: {screen}"
    );
    assert!(
        screen.contains("3 proven") && !screen.contains("4 proven"),
        "{screen}"
    );
    assert_eq!(picker.ready_count(), 3);
    assert!(!picker.checked[picker.selected]);
    picker.toggle_expert();
    picker.toggle();
    assert!(
        !picker.checked[picker.selected],
        "a dropped model cannot become selectable in expert mode"
    );
    let after = &picker.results[picker.selected];
    assert_eq!(
        (
            after.ok,
            after.price_known,
            after.readiness.as_ref().unwrap().checked_at
        ),
        (before.ok, before.price_known, 1)
    );
}

#[test]
fn paid_model_not_called_in_free_scan_is_not_presented_as_currently_proven() {
    let mut picker = picker_with_current_failure("paid scan not approved");
    let screen = frame(&picker);
    let row = screen
        .lines()
        .find(|line| line.contains("dropped") && !line.contains("OpenRouter ID"))
        .unwrap();
    assert!(row.contains("not checked"), "{screen}");
    assert!(
        !row.contains("✓ proven") && !row.contains("✓ ready"),
        "{screen}"
    );
    assert!(screen.contains("Paid, not checked yet"), "{screen}");
    assert!(!screen.contains("Earlier ballot passed"), "{screen}");
    assert!(
        screen.contains("3 proven") && !screen.contains("4 proven"),
        "{screen}"
    );
    assert_eq!(picker.ready_count(), 3);
    picker.toggle();
    assert!(!picker.checked[picker.selected]);
    assert!(!picker.results[picker.selected].ok);
    assert!(!picker.results[picker.selected].price_known);
}

#[test]
fn cached_ping_and_earlier_ballot_are_not_labelled_as_current_proof() {
    let mut picker = picker_with_current_failure("cached earlier response");
    let selected = picker.selected;
    picker.results[selected].ok = true;
    picker.results[selected].price_known = true;
    picker.results[selected].cached_age_seconds = Some(3600);
    let screen = frame(&picker);
    let row = screen
        .lines()
        .find(|line| line.contains("dropped") && !line.contains("OpenRouter ID"))
        .unwrap();
    assert!(
        !row.contains("✓ proven"),
        "an hour-old response did not answer this scan: {screen}"
    );
    assert!(
        screen.contains("3 proven") && !screen.contains("4 proven"),
        "{screen}"
    );
    assert!(
        screen.contains("3600") && screen.contains("cached"),
        "the actual earlier check age must be explicit: {screen}"
    );
    assert_eq!(picker.results[selected].cached_age_seconds, Some(3600));
    assert_eq!(
        picker.results[selected]
            .readiness
            .as_ref()
            .unwrap()
            .checked_at,
        1
    );
}
