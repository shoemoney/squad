use squad_agents::{catalog::retirement, resolver::normalize_catalog};

#[test]
fn retirement_choices_never_swap_or_change_price_class_implicitly() {
    let inventory = normalize_catalog(serde_json::json!({"data":[
        {"id":"openrouter/free","context_length":200000,"pricing":{"prompt":"0","completion":"0"}},
        {"id":"test/paid","context_length":100000,"pricing":{"prompt":"1","completion":"2"}}
    ]}))
    .unwrap();
    assert!(retirement::decide("openrouter/free", &inventory, None, false).is_err());
    assert_eq!(
        retirement::decide("openrouter/free", &inventory, None, true).unwrap(),
        "openrouter/free"
    );
    assert!(retirement::decide("recursive/flint-v1.0:free", &inventory, None, true).is_err());
    assert_eq!(
        retirement::decide("openrouter/free", &inventory, Some("test/paid"), false).unwrap(),
        "test/paid"
    );
    assert!(retirement::decide("openrouter/free", &inventory, Some("not/listed"), false).is_err());
    assert!(
        retirement::choose("openrouter/free", &inventory, false)
            .unwrap_err()
            .contains("MODEL_RETIRED")
    );
}
