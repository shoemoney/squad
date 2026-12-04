#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]
//! Squad SQLite store: schema, migrations and the transactional commit API.
pub mod accounting;
pub mod models;
pub mod schema;

pub mod open;
pub use open::open;
pub mod free_quota;
pub mod leases;

pub mod cases;
pub mod clear;
pub mod commit;
pub mod contests;
pub mod error;
pub mod events;
pub mod export;
pub mod history;
pub mod judge_repairs;
mod prompt_provenance;
pub mod readers;
pub mod room_lock;
pub mod round_scores;
pub mod storage;
pub mod work;
pub mod writer;
pub use error::{Result, StoreError};
pub use writer::Store;
pub mod contest_steps;

pub mod census;
pub mod crosscheck;
pub mod grill;
pub mod probe;
pub mod survey;
pub mod tournaments;

pub mod forge;

pub mod forecast;

pub mod decide;

pub mod negotiate;

pub mod blow_it_up;
pub mod negative_nancy;

pub mod readback;

pub mod debugging;

pub mod trace;

pub mod rank;

pub mod tune;

pub mod bass_ackwards_prd;

pub mod model_ping;

pub mod session_lifecycle;

pub mod document;

// Opt-in test instrumentation; absent from production default builds.
#[cfg(feature = "crash-tests")]
mod test_crash;
#[cfg(feature = "crash-tests")]
pub use test_crash::checkpoint as crash_checkpoint;
mod migration_recovery;
