#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]
//! Squad core: bus, router, contest engine, prompts, export and the room handle.
// Vendored font rendering is screen code outside this audit.
pub mod admission;
#[allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]
pub mod banner;
pub mod bus;
pub mod constraints;
pub mod contest_failure;
pub mod export;
pub mod orchestrator;
pub mod ping;
pub mod retirement;
pub use retirement::prove_retired;
pub mod prompts;
pub mod room;
pub mod router;
pub mod runtime;
pub mod state;

pub use room::{RoomError, RoomHandle, export_offline};
pub use state::{DailySpend, RoomState, RoomVars};

mod resolution;
mod startup_consent;

/// Active provider cooldowns for the room waiting notice.
pub use squad_agents::openrouter::waiting_notices;

mod retirement_admission;
