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
}
