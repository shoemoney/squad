# Ceiling/default-row admission follow-up

Base `7efc7e849`. No admission wiring or replacement comparison is added while the final shared signature is withheld. `paid_disclosure::within_limit` remains unchanged. Recovery still carries only receipt id/fingerprint/disclosure; durable price-class and receipt transport stay with the billing owner.

New red test `quoted_followup_visibility::ceiling_above_threshold_defaults_back_even_when_likely_cost_is_small` draws the real saved-follow-up quote at 80×24 and 120×36: likely $0.69, ceiling $6.19, remaining $150, confirmation threshold $2. It checks all three drawn amounts, selected Back, recommended Back, Enter sending no approval, and a separate drawn explicit Y still approving the exact quote. Violations accumulate so both dimensions are exercised. The fixture adds parameters for authoritative ceiling/remaining; all pre-existing callers keep their original values and assertions. This test must remain red until shared admission supplies the decision.

README's confirmation row, follow-up help and the contradictory changelog forecast-policy paragraph now say work that can cost more than the threshold requires approval. The ceiling includes retries/repairs. Documentation states the required contract; the changelog explicitly records the implementation hold.

## Exact numeric default flips already identified

These fixtures put the forecast below the threshold and the complete ceiling above it. Reconcile the entire case, retaining explicit-key, price-class, money and exact-plan assertions:

- `guided_confirmation_limit::guided_inside_limit_80x24` and `guided_inside_limit_120x36`: $2.3498 expected / $3.5246 ceiling / $3 threshold; Keep → Back and Enter confirms → cancels.
- `guided_footer::guided_footer_80x24` and `guided_footer_120x36`: the `(3., true)` branch and all four highlight positions; same quote, selected/default and Enter assertions change. Other threshold branches stay Back.
- `guided_visibility::guided_complete_prices_and_controls_share_supported_frames`: same quote/$3 threshold; `> 3/t` → Back. Both full-price goldens change. Its hidden/resize cases still refuse unseen approval; retain them.
- `owned_limit_scope::guided_session_scope_80x24` and `guided_session_scope_120x36`: same $3 fixture; both guided scope goldens change selected row, approval wording and footer, not amounts or scope.
- `way_out_owned::explicit_paid_choice_keeps_its_recommendation_after_navigation`: $3 threshold, $3.5246 ceiling; prior paid class does not bypass the threshold. Retain the prior-class assertion but expect Back rather than Keep.

- `guided_chain_forecast::cheap_mid_and_premium_keep_the_chosen_paid_roster_stage_by_stage_above_or_below_full_path_bound`: all Cheap/Mid/Premium × full-path-funds branches use the same $2.3498/$3.5246/$3 contract. Its selected `> 3/t`, stage-by-stage recommendation and Enter-forward assumptions change; roster/class/bound invariance assertions must stay.

## Cross-crate reconciliation and conservative discovery

`review-consumers.tsv` lists every statically discovered test in the two terminal/CLI test directories reaching a review/default helper, including helper callers transitively. It deliberately includes nonflipping cases; this is a reconciliation checklist rather than a false claim that every candidate flips. Final store-derived decisions can add price-class/receipt-related changes beyond the numerical list above. Do not blanket-update those expectations before the final function lands.

Integrator-owned `squad-cli/tests/stage_admission.rs`: recheck `d_shaped_nancy_quote_continue_is_the_only_stage_approval` (reported $0.69/$6.19/$2 case); `every_stage_second_review_is_forward_only_with_correlated_prior_approval`; `guided_paid_tournament_review_already_approves_its_exact_plan_once` ($4.68/$10.38 with default $2, already unsafe independently of this widening); `every_followup_mode_distinguishes_authoritative_quote_approval_from_sample_prices`; `captured_c_unchanged_capped_prd_quote_uses_one_explicit_approval`; `capped_quote_disclosure_is_visible_before_the_human_approval`. Those tests and terminal-session/PTY workflows belong to the integrator; no edits are made here. The candidate index also identifies the TUI `now_what_workflows`, `plan_chains`, guided forecast, help and preflight consumers to reconcile after final admission.

The exact exhaustive set of changed expectations cannot be certified before the store-backed function and its final caller recipes land. The numerical cases above are confirmed from their fixtures; the broader index records the remaining inspection scope rather than silently excluding it.

Checks and red evidence follow.

Red reproduced: selected/recommended Run and Enter emitted approval at both 80×24 and 120×36. The separate explicit Y checks pass. Evidence: `/tmp/ceiling-default-red.log`.


## Validation

Full `cargo test -p squad-tui --no-fail-fast`: 189 targets, 1,619 passed / 2 failed / 13 ignored. The only failures are the deliberately red recovery-admission row 6 and this new ceiling/default regression. The 21 pre-existing quoted-followup tests and all 20 help-truth guards pass. The previous randomized Unicode failure did not recur in this run; it is not claimed fixed. No workflow deadline or test assertion was weakened, no default-row expectation or golden was updated, and no integrator-owned CLI/session test was edited.

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, TUI inventory check (823 rows / 49 gaps), and help audit (780 sites / 722 contracts) pass. The source lock was regenerated by the project tool for the one changed help source. `paid_disclosure.rs` is byte-identical to the starting head. No TUI admission call, local replacement comparison or new recovery financial metadata exists. No real provider, credential/.env, server or setting changes. The task build folder is removed after these completed checks.

The numerical/default behavior remains deliberately unverified until the final shared interface is supplied and wired.

unverified
