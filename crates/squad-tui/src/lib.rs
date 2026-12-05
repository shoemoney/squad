//! Squad terminal UI built on Ratatui.
pub mod actions;
pub mod app;
pub mod clipboard;
pub mod composed;
pub mod event_loop;
pub mod failure_groups;
mod failure_view;
pub mod fx;
pub mod input_events;
pub mod layout;
pub mod markdown;
pub mod quotes;
pub mod save;
pub mod screens;
pub mod search;
pub mod selection;
pub mod session;
pub mod startup;
pub mod terminal;
pub mod text;
pub mod theme;
pub mod transcript;
pub mod ui;
mod ui_fx;
pub mod validation;
pub mod widgets;

pub mod room_adapter;
pub use room_adapter::run;

pub mod typeahead;

pub mod help;

pub mod palette;

pub mod session_picker;
pub mod wizard;

pub mod now_what;

pub mod guided;
pub mod recovery;

pub mod plan_chain;

pub mod followup_sources;

pub mod followup_recovery;

mod followup_prices;
pub mod readiness_admission;

pub mod review_state;

pub mod accessibility;
pub mod plain;

pub mod pause;

pub mod free_quota;
mod stage_failure_progress;

pub mod guided_chain_review;

pub(crate) mod paid_disclosure;
mod tournament_scrollback;

pub mod upgrade_notice;
