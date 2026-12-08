#![allow(dead_code)]
#[path = "support/fake_openrouter.rs"]
mod fake;
use squad_agents::{agents::member::MemberExecutor, context::*, openrouter::*};
use squad_protocol::*;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

// A scoped subscriber does not isolate the process-wide tracing callsite cache.
// Keep this audit in its own binary so other tests cannot first register its
// production callsites on threads with no subscriber and cache Interest::never.
include!("support/agents_fixture.rs");

#[path = "support/attempt_tracing_audit.rs"]
mod attempt_tracing_audit;
