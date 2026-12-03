//! Modes are scripts over shared, router-committed contest moves.
pub mod admission;
pub mod cases;
pub mod contests;
mod grill_driver;
pub mod judge;
pub mod machine;
pub mod preflight;
pub mod provenance;
pub mod recovery;
pub mod rounds;
pub mod selection;
pub mod sources;
pub mod stop;
pub mod types;

pub mod driver;

pub mod census;
pub mod crosscheck;
pub mod tournament;

pub mod crosscheck_redaction;
pub mod survey;

pub mod blind;
pub mod grill;
pub mod probe;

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

pub mod human;
pub mod verbatim;

pub mod tune;

pub mod bass_ackwards_prd;

pub mod watchdog;

/// Counts beyond the wire range cannot wrap into a deceptively small budget.
pub(crate) fn bounded_calls(calls: u128, attempts: u128) -> (u32, u32) {
    (
        u32::try_from(calls).unwrap_or(u32::MAX),
        u32::try_from(attempts).unwrap_or(u32::MAX),
    )
}
