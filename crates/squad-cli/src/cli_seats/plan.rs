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
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_cli_plan_is_zero_and_free() {
        let pin = super::super::Pin {
            bin: "/synthetic/cli".into(),
            sha256: "synthetic".into(),
            version: "synthetic".into(),
            runtime_sha256: None,
            interp: None,
            interp_sha256: None,
        };
        let plan = cli_plan(
            CliCall {
                kind: CliKind::Codex,
                seat: "member:fake".into(),
                bin: pin.bin.clone(),
                pin,
                model: None,
                budget: std::time::Duration::from_secs(60),
            },
            Some(Arc::new("pack".into())),
            16000,
        );
        assert_eq!(plan.max_micros, 0);
        assert!(plan.free);
        assert_eq!(plan.max_price, (0., 0., 0.));
        assert!(plan.reasoning.is_none() && plan.images.is_none());
        assert_eq!(plan.prefix.as_deref().unwrap(), "pack");
        assert!(plan.cli.is_some());
    }
}
