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

fn cached_paid_preset_fixture(count: usize) -> Picker {
    let mut picker = picker_with_current_failure("not found; dropped unavailable binding");
    picker.free_only = false;
    let mut retained_proof = std::collections::BTreeSet::new();
    for (index, result) in picker
        .results
        .iter_mut()
        .filter(|result| result.ok)
        .enumerate()
    {
        result.free = false;
        result.cached_age_seconds = Some(((index + 1) * 3600) as u64);
        if index < count {
            retained_proof.insert(result.model.clone());
        }
        picker
            .reply_prices
            .insert(result.nick.clone(), 0.001 + index as f64 * 0.001);
    }
    for candidate in &mut picker.candidates {
        candidate.free = false;
    }
    picker.apply_proven(retained_proof);
    picker
}
#[test]
fn cached_paid_preset_messages_and_help_disclose_actual_earlier_check_ages() {
    let mut picker = cached_paid_preset_fixture(3);
    assert_eq!(picker.count(), 3, "working cached rosters remain available");
    for explicit in [
        None,
        Some(squad_tui::wizard::PaidPriceClass::Cheap),
        Some(squad_tui::wizard::PaidPriceClass::Mid),
        Some(squad_tui::wizard::PaidPriceClass::Premium),
    ] {
        if let Some(class) = explicit {
            picker.apply_paid_price_class(class);
        }
        assert_eq!(picker.count(), 3);
        let help = picker.help();
        for (owner, text) in [
            ("preset", picker.message.as_str()),
            ("help", help.notice.as_deref().unwrap()),
        ] {
            assert!(
                text.contains("Earlier") && text.contains("cached"),
                "{owner} claims proof without its earlier-check qualification: {text}"
            );
            for age in ["3600", "10800"] {
                assert!(
                    text.contains(age),
                    "{owner} must use the actual cached ages: {text}"
                );
            }
        }
        let screen = frame(&picker);
        assert!(
            screen.contains("Earlier") && screen.contains("cached"),
            "the real picker must show the qualification before saving: {screen}"
        );
    }
}
#[test]
fn undersized_cached_paid_preset_reports_earlier_evidence_without_substituting_models() {
    let mut picker = cached_paid_preset_fixture(2);
    picker.apply_paid_price_class(squad_tui::wizard::PaidPriceClass::Cheap);
    assert_eq!(
        picker.count(),
        0,
        "explicit three-model preset contract remains unchanged"
    );
    assert!(picker.message.contains("No other class was substituted"));
    assert!(
        picker.message.contains("Earlier") && picker.message.contains("cached"),
        "{}",
        picker.message
    );
    assert!(picker.message.contains("3600") && picker.message.contains("7200"));
}

#[test]
fn unavailable_prices_explain_that_no_model_check_was_sent_without_a_false_credit_refusal() {
    let result = PingResult {
        nick: "unpriced".into(),
        model: "fixture/unpriced".into(),
        free: false,
        price_known: false,
        ok: false,
        detail: "price unavailable; no current price is known, so no model checks were sent".into(),
        response: None,
        latency_ms: 0,
        cached_age_seconds: None,
        readiness: None,
    };
    let picker = Picker::new(
        vec![PickerCandidate {
            id: result.model.clone(),
            nick: result.nick.clone(),
            free: false,
            note: None,
            order: 0,
            hidden: false,
        }],
        PingReport {
            models: vec![result],
            notice: None,
        },
        false,
    );
    let screen = frame(&picker);
    assert!(screen.contains("could not confirm the price"), "{screen}");
    assert!(screen.contains("price unavailable"), "{screen}");
    assert!(screen.contains("did not send a model check"), "{screen}");
    assert!(
        !screen.contains("not found") && !screen.contains("needs credits"),
        "{screen}"
    );
    assert!(
        !screen.contains("checked answered") && !screen.contains("Paid models were not tried"),
        "{screen}"
    );
    let help = picker.help().notice.unwrap();
    assert!(help.contains("No current price is known"), "{help}");
}
