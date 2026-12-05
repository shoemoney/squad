#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]
//! Squad wire types: envelopes, work, errors, config and the command parser.

pub mod billing;
pub mod config;
pub use config::{Nick, ReasoningEffort, SquadConfig};
/// Compatibility path; shared values live in [`constants`].
pub use constants as limits;

pub mod errors;
pub mod free_quota;
pub mod human;
pub mod human_money;
pub mod identities;
pub mod parser;
pub mod public_cause;
pub mod public_failure;
pub use errors::ErrorCode;
pub use public_cause::*;
pub mod contest;
pub mod crosscheck;
pub use crosscheck::*;
pub mod requests;

pub mod capabilities;
pub mod constants;
pub mod cursor;
pub mod debate;
pub mod envelopes;
pub mod probe;
#[cfg(feature = "mode-survey")]
pub mod survey;
pub mod validation;
pub mod verdict;
pub mod work;
pub use capabilities::*;
pub use contest::*;
pub use cursor::*;
pub use debate::*;
pub use envelopes::*;
pub use identities::*;
pub use parser::{
    ExportScope, ParseContext, ParsedInput, RecordSummary, SubmissionMeta, VariableName,
    VariableUpdate, parse,
};
pub use probe::*;
pub use requests::*;
#[cfg(feature = "mode-survey")]
pub use survey::*;
pub use work::*;
pub type MemberNick = Nick;
pub type DateTime = chrono::DateTime<chrono::Utc>;

pub mod tournament;
pub use tournament::*;
pub mod census;
pub use census::*;
pub mod grill;
pub use grill::*;

pub mod forge;
pub use forge::{ForgeCaseMaterial, ForgeState, ForgeStatus, ForgeTransition};

pub mod forecast;
pub use forecast::{ForecastCaseMaterial, ForecastState, ForecastStatus, ForecastTransition};

pub mod decide;
pub use decide::{DecideCaseMaterial, DecideState, DecideStatus, DecideTransition};

pub mod negotiate;
pub use negotiate::{NegotiateCaseMaterial, NegotiateState, NegotiateStatus, NegotiateTransition};

pub mod blow_it_up;
pub mod negative_nancy;
pub use blow_it_up::{BlowItUpCaseMaterial, BlowItUpState, BlowItUpStatus, BlowItUpTransition};
pub use negative_nancy::{NegativeNancyState, NegativeNancyStatus, NegativeNancyTransition};

pub mod readback;
pub use readback::{ReadbackCaseMaterial, ReadbackState, ReadbackStatus, ReadbackTransition};

pub mod debugging;
pub use debugging::{DebuggingCaseMaterial, DebuggingState, DebuggingStatus, DebuggingTransition};

pub mod trace;
pub use trace::{TraceCaseMaterial, TraceState, TraceStatus, TraceTransition};

pub mod rank;
pub use rank::{RankCaseMaterial, RankState, RankStatus, RankTransition};

pub mod tune;
pub use tune::{TuneCaseMaterial, TuneState, TuneStatus, TuneTransition};

pub mod bass_ackwards_prd;
pub use bass_ackwards_prd::{
    BassAckwardsPrdCaseMaterial, BassAckwardsPrdState, BassAckwardsPrdStatus,
    BassAckwardsPrdTransition,
};

pub mod roster;

pub mod followup;
pub use followup::*;

pub mod evidence;
