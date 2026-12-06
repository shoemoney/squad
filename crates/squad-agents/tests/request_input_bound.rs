use serde_json::{Value, json};
use squad_agents::{
    context::{estimate, estimate_request},
    openrouter::{ChatMessage, ChatRequest, ExecutionPolicy},
};
use squad_protocol::ReasoningEffort;

fn request(format: Value) -> ChatRequest {
    ChatRequest {
        model: "fixture/model".into(),
        messages: vec![ChatMessage {
            role: "user".into(),
            name: None,
            content: format.to_string(),
        }],
        visible_ceiling: 100,
        published_output_limit: 4096,
        supports_reasoning: false,
        supports_structured_output: true,
        reasoning_effort: ReasoningEffort::Low,
        reasoning_explicit: false,
        response_format: Some(format),
        policy: ExecutionPolicy::OrdinaryReply,
    }
}
#[test]
fn input_bound_counts_sanitized_emission_and_provider_omissions() {
    let format = json!({"type":"json_schema","json_schema":{"name":"x","strict":true,"schema":{"type":"object","additionalProperties":false,"properties":{"x":{"enum":["a","b"],"description":"é界","maxLength":9000}}}}});
    let mut r = request(format);
    let emitted = r.body().unwrap()["response_format"].to_string().len() as u64;
    assert_eq!(estimate_request(&r), estimate(&r.messages) + emitted + 20);
    for model in ["anthropic/fixture", "perplexity/fixture"] {
        r.model = model.into();
        assert_eq!(estimate_request(&r), estimate(&r.messages));
    }
    r.model = "fixture/model".into();
    r.supports_structured_output = false;
    assert_eq!(estimate_request(&r), estimate(&r.messages));
    r.supports_structured_output = true;
    r.response_format = Some(
        json!({"type":"json_schema","json_schema":{"schema":{"type":"object","additionalProperties":{"type":"string"}}}}),
    );
    assert_eq!(estimate_request(&r), estimate(&r.messages));
}

#[test]
fn preview_wire_allowance_covers_nested_sanitizer_growth() {
    for leaf in [
        json!({"const":0}),
        json!({"enum":[false]}),
        json!({"enum":["x"]}),
        json!({"enum":[]}),
        json!({"const":null}),
        json!({"const":{}}),
        json!({"enum":[{}]}),
        Value::Null,
    ] {
        let mut schema = leaf;
        for _ in 0..30 {
            schema = json!({"type":"object","additionalProperties":false,"properties":{"nested":schema,"other":{"const":false}}});
            let r = request(
                json!({"type":"json_schema","json_schema":{"name":"a".repeat(128),"strict":true,"schema":schema}}),
            );
            let wire = r.body().unwrap()["response_format"].to_string().len() as u64 + 20;
            let raw = r.response_format.as_ref().unwrap()["json_schema"]["schema"]
                .to_string()
                .len() as u64;
            assert!(wire <= squad_agents::context::schema_wire_bound(raw));
        }
    }
}

#[test]
fn oversize_schema_wrapper_fails_closed_instead_of_exceeding_preview() {
    let r = request(
        json!({"type":"json_schema","json_schema":{"name":"x".repeat(10000),"strict":true,"schema":{"const":0}}}),
    );
    assert_eq!(estimate_request(&r), u64::MAX);
}
