# Phase 3 review fixes

Branch `feat/cli-seats-p3`. Evidence for this fix round is outside the repository
at `/data/cache/cli-seats/evidence-p3-r2/`. The previous attempted-pair records
remain historical evidence; the ten new complete-pipeline pairs supersede their
incomplete-run comparison.

| Finding | Implementation and verification |
| --- | --- |
| P1 | The late complete-prompt check consults remembered provider overflow. `phase3_late_check_remembers_provider_overflow_below_token_limit` uses a real fake-provider Overflow and a complete ruling prompt with findings below the configured limit. |
| P2 | A paid transition counts after hold reservation and actual dispatch. `phase3_fallback_count_requires_hold_and_dispatch` covers refused holds, skipped calls and one actually dispatched paid fallback. |
| P3 | Re-approving a stage replaces its saved estimate. `phase3_run_estimates_accumulate_approved_stages_only` approves combine twice and checks the record stays identical. |
| P4 | Callers construct each approved paid chain once; `run_chain` walks that chain. Member, combine and attack/ruling policy tests exercise real dispatch. CLI step labels remain distinct from the paid own-model step. |
| P5 | Keep the later-stage counterfactual and expose `stages.laterCounterfactualTypicalUsd` in the MCP estimate only when seats are configured. It describes the estimate required by the plan without changing no-seat responses. |
| P6 | `Turn::finish` explicitly saves after success/error/cancellation cleanup. No record destructor performs file I/O. Record-write locks recover poisoned guards. `phase3_cancelled_cli_turn_is_explicitly_recorded` waits for the saved cancellation. |
| P7 | `requiredFlagContract` and `planLoginRequired` name approved requirements, rather than claiming a refused call checked them. Dispatch, outcome and framing describe the actual call separately. Metadata contains no prompts, secrets or machine paths. |
| P8 | Stage baselines use actual OpenRouter cache warmth, not a shared configured member model. `phase3_routed_member_does_not_warm_openrouter_leader_baseline` distinguishes cold and warm prices with a nonempty pack. |
| P9 | Restore exact catalog-error text and explicit 0644 run-file mode. `phase3_unrouted_run_json_keeps_original_mode`; all eight fixtures in `goldens.json` are byte-identical to origin/main. |
| P10 | `phase3_later_attack_respects_off_and_overflow_and_unlisted_models` runs real fake-CLI attacks to Overflow, then sends `SeatCommand::UseOpenRouter` through the engine and verifies the peer's remembered overflow on the next Blow quote. No direct choice/overflow-state mutations. |
| P11 | Guarded Muse proofs, with Contributor mode off, establish the 60,000 combined estimated-token cap. See `muse-cap-admission.json`. Before writers start, expected combine size is checked and a priced leader route, fewer writers and Cancel are offered. `phase3_leader_capacity_choice_precedes_writer_dispatch`, `phase3_fewer_writers_reprices_without_starting_any_writer`, and `phase3_doctor_warns_when_ready_leader_cap_cannot_fit_default_combine` cover the flow. Overrides only lower the cap. |

The cap uses Squad's estimator, not Muse's native count. The largest input proof
reported 100,955 native input tokens and 15,809 output tokens, with a complete
13,040-word answer and valid completion/nonce markers. Its input estimates at
82,208 Squad tokens; the chosen combined cap leaves substantial margin.

Turn records retain Muse-reported input/output/cache-read usage. Unreported
cache writes remain null. `phase3_muse_usage_retains_reported_tokens_without_inventing_cache_writes`
covers this distinction. `muse_reported_usage_survives_rejected_nonce_framing` also preserves reported usage when framing is rejected. Earlier first-arm framing refusals lack usage in their receipts; those fields remain null.

Linux workspace validation currently passes 905 tests, zero failures, seven
existing skips. Strict workspace/all-target Clippy and fmt pass. Native macOS
and hosted CI have not been rerun. No PR has been opened.

The benchmark harness can retry one failed writer through the normal engine
command, retaining successful PRDs and prior costs. Its explicit partial-folder
loader is separate from the product open action, which still requires two PRDs.
`partial_repair_restores_one_writer_and_costs_without_inventing_a_prd` and
`measurement_save_preserves_code_metadata_for_real_engine_restore` cover those
measurement repairs. A resumed code run verifies that the source and saved pack
are byte-identical before restoring missing legacy metadata. The coordinator
starts its washout from the repaired arm's final actual call, not its first
failed attempt. Ruling retries use the normal Blow flow and rerun the attacks.

At the minimum two-writer roster the capacity menu offers Back to change the CLI cap, rather than an ineffective fewer-writers action. `phase3_upfront_capacity_cancel_and_minimum_roster_have_working_exits` checks both that boundary and Cancel.

## Complete-pipeline measurement (P12–P14)

P12: Ten matched pairs completed, four idea, three feature and three code review.
Each arm ran two writers, combine, attacks and ruling. Every second-arm start
was over one hour after the first arm’s last pack call/end; pair JSON records
both starts, matched task/pack hashes, stage costs and every call. Total paid
spend including judges was $9.814586; 74 Muse turns include eight capacity
proofs. All-Muse routing was used, not a mixed leader arm. The two-writer scope
is explicit and does not establish the default five-writer result.

P13: Twenty retained anonymous judge calls compared writers and effective final
Ultimates in both swapped label orders. Mean A/B scores were 7.85/7.55 for both
sets; orders agreed on three of ten pairs. Eighteen arms saved v2. Two Muse arms
retained v1 after rejected rewrites and failed the required idea-master section
check. Feature’s 11-section check passed 18/18 primary documents. Word counts,
missing sections, repairs and every failure are retained; no quality-equivalence
claim is made.

P14: The benchmark README, root README and CHANGELOG are rebuilt from raw
records. `r2-pair-1.json` through `r2-pair-10.json` contain sanitized receipts;
raw PRDs, logs and judging bodies remain exclusively outside git. Cache nulls
mean unreported, not zero. The final evidence/diff secret scan found zero hits;
eight golden fixtures remain byte-identical and all Rust source hashes match
the tested code at `f6ad42011`.

Twelve earlier judgments with an extra intermediate combine in the writer bundle
were superseded, preserved and billed. The corrected selector requires exactly
the two roster writers; all affected both-order judgments were rerun.
