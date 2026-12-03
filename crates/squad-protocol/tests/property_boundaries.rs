use proptest::prelude::*;
use squad_protocol::validation;

proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_valid_json_meaning_is_preserved(value in squad_test_support::property::json()) {
        let raw = serde_json::to_string(&value).unwrap();
        prop_assert_eq!(validation::strip_code_fence(&raw), &raw);
        let result = validation::json_object(&raw);
        if value.is_object() {
            prop_assert_eq!(result.unwrap(), value.clone());
            prop_assert_eq!(validation::json_object(&format!("```json\n{raw}\n```\n")).unwrap(), value);
        } else {
            prop_assert!(result.is_err());
        }
    }
    #[test]
    fn property_fixture_json_mutations(bytes in squad_test_support::property::mutated(include_bytes!("../src/parser/examples.json"))) {
        let raw = String::from_utf8_lossy(&bytes);
        if let Err(error) = validation::json_object(&raw) {
            prop_assert!(!error.message.is_empty());
        }
        let stripped = validation::strip_code_fence(&raw);
        prop_assert!(raw.contains(stripped));
    }
}

#[test]
fn property_json_repair_size_scaled_runtime() {
    squad_test_support::property::assert_linear(
        |size| {
            let source = format!("prefix {{\"text\":\"{}\"}} suffix", "x".repeat(size));
            std::hint::black_box(validation::json_object(&source).unwrap());
        },
        8192,
    );
}

proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_saved_reply_mutations(bytes in squad_test_support::property::mutated(include_bytes!("fixtures/live_grill_answer_opus_over_budget.json"))) {
        let raw = String::from_utf8_lossy(&bytes);
        if let Ok(value) = validation::json_object(&raw) {
            if let Err(error) = validation::decode::<squad_protocol::grill::GrillAnswer>(&value) {
                prop_assert!(!error.message.is_empty());
            }
        }
    }
    #[test]
    fn property_public_command_parser_mutations(bytes in squad_test_support::property::mutated(include_bytes!("../src/parser/examples.json"))) {
        let raw = String::from_utf8_lossy(&bytes);
        let context = squad_protocol::parser::ParseContext::default();
        let meta = squad_protocol::parser::SubmissionMeta::default();
        match squad_protocol::parser::parse(&raw, &meta, &context) {
            Ok(parsed) => prop_assert_eq!(parsed.raw(), raw.as_ref()),
            Err(error) => {
                prop_assert!(error.span.start <= error.span.end && error.span.end <= raw.len());
                prop_assert!(raw.is_char_boundary(error.span.start) && raw.is_char_boundary(error.span.end));
            }
        }
    }
}
