//! Dollar-free call plans and separate OpenRouter counterfactuals.
use super::{CliCall, CliKind};
use crate::{
    engine::Kind,
    money::{CallPlan, Micros},
};
use std::sync::Arc;
pub fn cli_plan(call: CliCall, prefix: Option<Arc<String>>, max_tokens: u64) -> CallPlan {
    CallPlan {
        model: format!("cli:{}", call.kind.bin_name()),
        cli: Some(Arc::new(call)),
        max_tokens,
        max_micros: 0,
        free: true,
        reasoning: None,
        max_price: (0., 0., 0.),
        image_price: 0.,
        prefix,
        images: None,
    }
}
#[derive(Clone, Debug)]
pub struct CliLine {
    pub seat: String,
    pub who: String,
    pub kind: CliKind,
    pub model: String,
    pub version: String,
}
#[derive(Clone, Debug, Default)]
pub struct Savings {
    pub openrouter_worst: Micros,
    pub openrouter_typical: Micros,
    pub baseline_worst: Option<Micros>,
    pub baseline_typical: Option<Micros>,
    pub pct: Option<u8>,
}
#[derive(Clone, Debug)]
pub struct SeatQuote {
    pub kind: Kind,
    pub cli: Vec<CliLine>,
    pub savings: Savings,
}
