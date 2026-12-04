#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]
//! Frontend command implementation. Runtime ownership stays with squad-core.
pub mod args;
pub mod async_runtime;
pub mod buslog;
pub mod catalog;
pub mod diagnostics;
pub mod explain;
pub mod export;
pub mod lifecycle;
pub mod mcp;
pub mod models;
pub mod output;
pub mod presentation;
pub mod room_api;
pub mod send;

pub mod adapter;

pub mod retirement_backend;
pub mod saved_retirement;
pub mod sessions;

pub mod onboarding;

// Screen code is maintained by the wizard worker.
#[allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]
pub mod wizard;

pub mod material;
pub mod plan;

pub mod writer_version;
