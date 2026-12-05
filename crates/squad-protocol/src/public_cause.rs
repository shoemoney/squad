//! Source-owned public facts, separate from untrusted diagnostic text.
//!
//! Construct these where the cause is known. Never promote provider bodies,
//! model answers or validator-rejected values into `Source`. Legacy records
//! without this field remain diagnostics and require conservative presentation.
use crate::ErrorCode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(
    into = "serde_json::Value",
    tag = "class",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PublicCause {
    /// A fixed phrase authored in the product, never reflected diagnostic text.
    Source {
        text: String,
    },
    /// HTTP status and stable code, without an upstream body.
    Provider {
        code: ErrorCode,
        status: Option<u16>,
    },
    Timeout {
        phase: TimeoutPhase,
        seconds: u64,
    },
    Cooldown {
        seconds: u64,
    },
    LocalIo {
        operation: IoOperation,
        kind: IoFailure,
    },
    InvalidOutput {
        format: OutputFormat,
        cut_off: bool,
    },
    Code {
        code: ErrorCode,
    },
    Configuration {
        error: crate::config::ConfigError,
    },
    ModelChecks {
        failures: Vec<ModelCheckCause>,
    },
}
// Public arguments may themselves look like credentials. Mask at serialization
// as well as presentation, so a saved public cause is safe to share on its own.
impl From<PublicCause> for serde_json::Value {
    fn from(cause: PublicCause) -> Self {
        use serde_json::json;
        let mut value = match cause {
            PublicCause::Source { text } => json!({"class":"source","text":text}),
            PublicCause::Provider { code, status } => {
                json!({"class":"provider","code":code,"status":status})
            }
            PublicCause::Timeout { phase, seconds } => {
                json!({"class":"timeout","phase":phase,"seconds":seconds})
            }
            PublicCause::Cooldown { seconds } => json!({"class":"cooldown","seconds":seconds}),
            PublicCause::LocalIo { operation, kind } => {
                json!({"class":"localIo","operation":operation,"kind":kind})
            }
            PublicCause::InvalidOutput { format, cut_off } => {
                json!({"class":"invalidOutput","format":format,"cutOff":cut_off})
            }
            PublicCause::Code { code } => json!({"class":"code","code":code}),
            PublicCause::Configuration { error } => json!({"class":"configuration","error":error}),
            PublicCause::ModelChecks { failures } => {
                json!({"class":"modelChecks","failures":failures})
            }
        };
        fn mask(value: &mut serde_json::Value) {
            match value {
                serde_json::Value::String(text) => *text = crate::public_failure::redact_text(text),
                serde_json::Value::Array(items) => items.iter_mut().for_each(mask),
                serde_json::Value::Object(fields) => fields.values_mut().for_each(mask),
                _ => {}
            }
        }
        mask(&mut value);
        value
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum TimeoutPhase {
    FirstOutput,
    ProviderActivity,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum IoOperation {
    ReadSavedData,
    WriteResult,
    WritePrd,
    OpenDataFolder,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum IoFailure {
    Missing,
    Permission,
    Exists,
    NoSpace,
    InvalidData,
    Busy,
    Other,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum OutputFormat {
    Census,
    Crosscheck,
    Survey,
    Probe,
    Forge,
    Forecast,
    Decide,
    Negotiate,
    BlowItUp,
    Readback,
    Debugging,
    Trace,
    Rank,
    Tune,
    Prd,
    Patch,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ModelCheckCause {
    pub nick: String,
    pub kind: ModelCheckFailure,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum ModelCheckFailure {
    Busy,
    NoAccess,
    NeedsCredits,
    NotFound,
    PriceUnavailable,
    NoProviderWithinPrice,
    TimedOut,
    NotChecked,
    CheckBlocked,
    Connection,
    Overloaded,
    Unavailable,
    Rejected,
    BadResponse,
    Other,
}
impl ModelCheckFailure {
    pub fn sentence(self) -> &'static str {
        match self {
            Self::Busy => "The provider is rate limiting this model.",
            Self::NoAccess => "The account or key cannot access this model.",
            Self::NeedsCredits => "The model check requires account credits.",
            Self::NotFound => "The selected model is missing or retired.",
            Self::PriceUnavailable => "The model's current price could not be confirmed.",
            Self::NoProviderWithinPrice => "No provider is available within the selected price.",
            Self::TimedOut => "The model check timed out without a complete answer.",
            Self::NotChecked => "This model was not checked; paid checks need separate approval.",
            Self::CheckBlocked => "Local budget or saved-data checks blocked this model check.",
            Self::Connection => "The connection failed during the model check.",
            Self::Overloaded => "The provider is overloaded for this model.",
            Self::Unavailable => "The provider is temporarily unavailable for this model.",
            Self::Rejected => "The provider rejected this model check.",
            Self::BadResponse => "The model returned an unreadable answer.",
            Self::Other => "The model check failed without a recognized public cause.",
        }
    }
}
impl PublicCause {
    /// The local transport observed that no request was sent. A diagnostic
    /// string which merely quotes these words is not this typed proof.
    pub fn proves_request_not_sent(&self) -> bool {
        matches!(self, Self::Source { text } if text == crate::public_failure::NOT_SENT)
    }
    pub fn source(text: &'static str) -> Self {
        Self::Source { text: text.into() }
    }
    pub fn sentence(&self) -> String {
        match self {
            Self::Source { text } => crate::public_failure::redact_text(text),
            Self::ModelChecks { failures } => {
                let mut text =
                    "The selected model checks did not all complete successfully.".to_owned();
                for failure in failures {
                    text.push_str(&format!(
                        "\n{}: {}",
                        crate::public_failure::redact_text(&failure.nick),
                        failure.kind.sentence()
                    ));
                }
                text
            }
            Self::Configuration { error } => crate::public_failure::redact_text(&error.to_string()),
            Self::Provider { code, status } => {
                crate::public_failure::cause(*code, *status, "").into()
            }
            Self::Code { code } => crate::public_failure::cause(*code, None, "").into(),
            Self::Timeout { phase, seconds } => format!(
                "The provider {} for {seconds} seconds.",
                match phase {
                    TimeoutPhase::FirstOutput => "produced no output",
                    TimeoutPhase::ProviderActivity => "sent no activity",
                }
            ),
            Self::Cooldown { seconds } => format!(
                "The provider asked for {seconds} seconds of waiting; that exceeds this call's remaining time."
            ),
            Self::InvalidOutput {
                format,
                cut_off: true,
            } => format!("The {format} answer was cut off before it could be used."),
            Self::InvalidOutput {
                format,
                cut_off: false,
            } => format!("The {format} answer did not match the required format."),
            Self::LocalIo { operation, kind } => {
                format!("{}: {}.", operation.sentence(), kind.sentence())
            }
        }
    }
}
impl std::fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Census => "census",
            Self::Crosscheck => "crosscheck",
            Self::Survey => "survey",
            Self::Probe => "probe",
            Self::Forge => "forge",
            Self::Forecast => "forecast",
            Self::Decide => "decide",
            Self::Negotiate => "negotiation",
            Self::BlowItUp => "challenge review",
            Self::Readback => "readback",
            Self::Debugging => "debugging",
            Self::Trace => "trace",
            Self::Rank => "ranking",
            Self::Tune => "tuning",
            Self::Prd => "build specification",
            Self::Patch => "revised plan",
        })
    }
}
impl IoOperation {
    fn sentence(self) -> &'static str {
        match self {
            Self::ReadSavedData => "Saved data could not be read",
            Self::WriteResult => "The result could not be saved",
            Self::WritePrd => "The generated PRD could not be saved",
            Self::OpenDataFolder => "The data folder could not be opened",
        }
    }
}
impl IoFailure {
    pub fn from_io(error: &std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::NotFound => Self::Missing,
            std::io::ErrorKind::PermissionDenied => Self::Permission,
            std::io::ErrorKind::AlreadyExists => Self::Exists,
            std::io::ErrorKind::WouldBlock => Self::Busy,
            std::io::ErrorKind::InvalidData => Self::InvalidData,
            _ if error.raw_os_error() == Some(28) => Self::NoSpace,
            _ => Self::Other,
        }
    }
    fn sentence(self) -> &'static str {
        match self {
            Self::Missing => "the file or its folder does not exist",
            Self::Permission => "file permissions prevented access",
            Self::Exists => "a file already exists at the destination",
            Self::NoSpace => "the destination has no free space",
            Self::InvalidData => "the saved data does not match its expected format",
            Self::Busy => "another operation holds the saved data",
            Self::Other => "the file operation did not complete",
        }
    }
}
