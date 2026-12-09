# Parked features

Kept for a later step. The full code lives on branch `archive/full-squad-1.0` (commit 3c12493b2), which is never deleted.

## Blow it up
The team attacks a plan; each attack is challenged and the judge rules on it. Prompts: `crates/squad-core/prompts/blow_it_up.attack.md`, `blow_it_up.challenge.md`, `blow_it_up.rule.md`. Code: `crates/squad-core/src/{router,orchestrator,runtime,export}/blow_it_up.rs`, `crates/squad-agents/src/agents/blow_it_up.rs`.

## Negative Nancy
A second attack round followed by a full revision of the plan. Prompts: `crates/squad-core/prompts/negative_nancy.attack.md`, `negative_nancy.revision.md`. Code: `crates/squad-core/src/{router,orchestrator,runtime,export}/negative_nancy.rs`, `crates/squad-agents/src/agents/negative_nancy.rs`.

## What we learned (2026-12-06, blind judge panel, SHOE brief)
- A writer combining the attacked-and-patched plan plus its findings scored 9.34-9.41; combining the raw independent plans scored 9.26-9.30. The attack stages added about +0.1 on top of plan diversity.
- Both stages rewrite the whole plan, so they need a token allowance sized to the plan, low reasoning effort on Anthropic models, and a time limit that scales with the allowance, or they get cut off.
- Two attack rounds made the plan more complicated ("62 failure reasons remain"), not clearly better. A lighter single round aimed at the final PRD may be the better form.

To bring one back: `git checkout archive/full-squad-1.0 -- <paths>` and adapt it to the step-1 code.
