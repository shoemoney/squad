use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EmptyArgs {}

/// Legacy run tools return different objects as a run changes phase. Direct
/// reviews return an exact preview or a completed report.
pub fn output_schema(direct: bool) -> serde_json::Map<String, serde_json::Value> {
    let value = if direct {
        serde_json::json!({
            "type":"object",
            "required":["summary","status","report_path","findings","cost"],
            "properties":{
                "summary":{"type":"string","minLength":1},
                "status":{"type":"string","enum":["COMPLETE","PARTIAL","FAILED","STOPPED"]},
                "report_path":{"type":"string","minLength":1},
                "findings":{"type":"array","items":{"type":"object"}},
                "cost":{"type":"object","required":["calls","costUsd","unknownCalls"],"properties":{
                    "calls":{"type":"integer","minimum":0},
                    "costUsd":{"type":"number","minimum":0},
                    "unknownCalls":{"type":"integer","minimum":0}
                }}
            }
        })
    } else {
        serde_json::json!({"type":"object","description":"Phase-dependent roster, run, result or history object. Tool errors use isError and are outside this success schema."})
    };
    let value = if direct {
        // Some SDK versions validate structured tool errors too.
        serde_json::json!({"type":"object","anyOf":[value, {
            "type":"object",
            "required":["status","runId","receiptId","maximumMicros","expiresAt"],
            "properties":{
                "status":{"const":"pending_confirmation"},
                "runId":{"type":"string"},
                "receiptId":{"type":"string"},
                "maximumMicros":{"type":"integer","minimum":0},
                "expiresAt":{"type":"string"}
            }
        }, {
            "type":"object","required":["code","message"],"properties":{
                "code":{"type":"string"},"message":{"type":"string"}
            }
        }]})
    } else {
        value
    };
    value.as_object().expect("output schema object").clone()
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StartArgs {
    /// Optional smaller entry ceiling (256–8192 tokens), repriced before confirmation.
    #[schemars(range(min = 256, max = 8192))]
    pub entry_tokens: Option<u32>,
    /// Jury: judge (default) or peers (all original entrants vote every round).
    pub jury: Option<String>,
    /// The brief each entrant should answer.
    pub prompt: String,
    /// Member nicknames. Omit this field to use the full roster.
    pub participants: Option<Vec<String>>,
    /// Optional UUID used to retry the same start operation.
    pub request_id: Option<String>,
    /// Request a tournament preview. This flag never approves paid work.
    #[serde(default)]
    pub confirm: bool,
    /// Hard USD ceiling for every bounded contest stage. The daily cap also applies.
    #[schemars(range(min = 0))]
    pub max_usd: Option<f64>,
}

// Keep ordinary questions independent of future tournament-only options.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AskArgs {
    /// The brief each entrant should answer.
    pub prompt: String,
    /// Member nicknames. Omit this field to use the full roster.
    pub participants: Option<Vec<String>>,
    /// Optional UUID used to retry the same start operation.
    pub request_id: Option<String>,
    /// Retained for compatibility. Every new question returns an exact preview before generation.
    #[serde(default)]
    pub confirm: bool,
    /// Hard USD ceiling for this question, including retries. The daily limit also applies.
    #[schemars(range(min = 0))]
    pub max_usd: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfirmArgs {
    pub run_id: String,
    /// Receipt from the exact question or contest preview. Required to approve.
    pub quote_receipt: Option<String>,
    /// Approve the returned quote with true, or decline with false.
    pub confirm: bool,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunArgs {
    pub run_id: String,
}

/// Review material with the same contest engine, reports and daily cap as the terminal.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModeArgs {
    /// Supply exactly one of subject or path. Text is treated as material, never a command or filename.
    pub subject: Option<String>,
    /// UTF-8 file within the server working directory or --allow-path roots. Accepts a previous report_path.
    pub path: Option<String>,
    /// Optional review priorities, such as authentication, rollback or end-to-end tests.
    pub focus: Option<String>,
    /// Distinct roster nicknames (minimum 3; Grill minimum 2). First member authors revisions or leads Grill. Omitted: roster, restricted to verified free members if max_usd is absent.
    #[serde(alias = "entrants")]
    pub members: Option<Vec<String>>,
    /// Hard USD ceiling for the complete bounded run including retries. Required to use any paid or unknown-price model. Daily cap also applies.
    #[schemars(range(min = 0))]
    pub max_usd: Option<f64>,
    /// Negative Nancy attack rounds per half or Grill rounds: default 3, 1 to 5. Omit for other modes; tournament rounds follow entrant count.
    #[schemars(range(min = 1, max = 5))]
    pub rounds: Option<u8>,
}

/// Grill keeps its native 1–10 round range; Nancy remains limited to 1–5.
#[derive(Clone, Debug, Deserialize)]
#[serde(transparent)]
pub struct GrillArgs(pub ModeArgs);

impl JsonSchema for GrillArgs {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "GrillArgs".into()
    }

    fn json_schema(generator: &mut rmcp::schemars::SchemaGenerator) -> rmcp::schemars::Schema {
        let mut schema =
            serde_json::to_value(ModeArgs::json_schema(generator)).expect("argument schema");
        schema["properties"]["rounds"]["maximum"] = serde_json::json!(10);
        schema["properties"]["rounds"]["description"] = serde_json::json!(
            "Cross-examination rounds: default 3, from 1 to 10, matching the terminal Grill mode."
        );
        serde_json::from_value(schema).expect("Grill argument schema")
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    proptest! {
        #![proptest_config(squad_test_support::property::config())]
        #[test]
        fn property_tool_argument_decoding(value in squad_test_support::property::json(), bytes in prop::collection::vec(any::<u8>(), 0..1024)) {
            macro_rules! decode {
                ($($ty:ty),*) => { $(
                    if let Err(error) = serde_json::from_value::<$ty>(value.clone()) { prop_assert!(!error.to_string().is_empty()); }
                    if let Err(error) = serde_json::from_slice::<$ty>(&bytes) { prop_assert!(!error.to_string().is_empty()); }
                )* };
            }
            decode!(EmptyArgs, StartArgs, AskArgs, ConfirmArgs, RunArgs, ModeArgs, GrillArgs);
        }
        #[test]
        fn property_mode_arguments_round_trip(subject in ".{0,256}", focus in proptest::option::of(".{0,96}"), rounds in proptest::option::of(any::<u8>())) {
            let value = ModeArgs { subject: Some(subject), path: None, focus, members: None, max_usd: Some(0.0), rounds };
            let encoded = serde_json::to_value(&value).unwrap();
            let decoded: ModeArgs = serde_json::from_value(encoded.clone()).unwrap();
            prop_assert_eq!(serde_json::to_value(decoded).unwrap(), encoded);
        }
    }
}

/// Optional streaming fallback for histories too large to project in memory.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListArgs {
    /// Start or continue raw committed-history delivery. Omit for ordinary run summaries.
    #[schemars(range(min = 0))]
    pub history_seq: Option<i64>,
}

/// Fetch an immutable snapshot returned by RESPONSE_TRUNCATED, without generation.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadResultArgs {
    /// Opaque result_id returned by this server; never a filesystem path.
    pub result_id: String,
    /// UTF-8 byte offset from next_offset; default 0. Reads at most 4096 bytes.
    #[serde(default)]
    pub offset: u64,
}
