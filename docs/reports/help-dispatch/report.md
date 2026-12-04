# Help-truth behavior handoff

Rebased `fix/v1.0.0-tui-blind-c-r2` onto the requested `origin/fix/v1.0.0-help-truth` commit `47eaffe59`. The published ancestry is retained after the rebase so the branch can be pushed normally without force. Generated files were selected from the base during conflicts and are regenerated with the project tools for checks, then restored for the integrator.

1. Recovery focus: confirmed in the fallback context. `recovery_help_owns_retained_transcript_focus` failed with `Detail` instead of `Error` before the change. The older lane already corrected the rendered routed context via `surface_context`; `App::help_context` could still identify retained transcript content. A live recovery decision now wins before transcript focus, so both the Help state and displayed topic use Error. The test opens F1, renders at 80x24 and 120x36, closes help, and checks that the recovery decision, input focus and pending-work state were preserved.
2. Chain recovery: confirmed. `chain_recovery_help_names_only_the_current_choices_and_keeps_the_file` failed with `result-menu` before the change. `App::chain_recovery_active` identifies the actual FreshChain/ChainFolder choice menu; an old manifest error alone cannot claim help after leaving it. The registry and routing use `ChainRecovery`, and Help includes the current menu title and choices. The test uses a real corrupt temporary manifest, opens and renders F1 at both sizes, closes it, and checks selection, file contents and no work sent.
3. Price review ownership: already fixed by this lane's fresh-Press gate and preflight priority over transcript Enter. The rebased dispatcher still uses `PreflightView::enter_runs` for ordinary and repaired plans. The drawn-quote focus tests now run in both recovery states, within and above the allowance, and assert the same PlanId is confirmed/cancelled. The help-truth approval guard now additionally checks positive, insufficient and unset allowances for both ordinary and repaired plans, after a real draw. Its old assertion that recovery Enter approves above the limit is intentionally replaced with the stricter shared policy; it was the obsolete claim identified in the handoff. No paid-confirmation function was changed for this handoff.

## Guard reconciliation

All 20 help-truth guards pass after these necessary reconciliations; assertions and observable-dispatch requirements remain in place:

- Restored the help-truth branch's room copy and return tips that an older whole-file rebase conflict resolution had overwritten. Retained only the deliberate new allowance policy and the lane's quota Back/scroll disclosures. This restores the Sessions “From the room” qualification rather than making Ctrl+P work inside Sessions.
- Replaced the obsolete recovery Enter assertion with an allowance matrix. It checks both Confirm and Cancel request outcomes, including ordinary and recovery reviews; no permissive exception remains.
- Added real App fixtures for the existing DebateMembers, SessionRename, SessionDelete topics and the new ChainRecovery topic. They drive the public dispatcher; no new no-op is accepted.
- Quota scroll probes use a long numbered receipt, render it before positioning, and start Up/Home/PageUp from an interior position. A short receipt or identical repeated lines cannot demonstrate visible scrolling. The observable-state rule remains unchanged.
- ReplyKey runs in the CLI's asynchronous host re-entry loop (`adapter_ordinary::run`), outside `App.handle`. It is an explicit host-loop exception, with the exact closed key set Enter/Esc/Alt+o/Backspace/F1. This is not advertised as an App dispatch test. The existing real-loop offline provider PTY repair journey belongs to that host.
- Added the standard non-destructive Help-return tip to the four previously added topics; the guard continues to require it for every topic.

## Text request for the help-truth owner

`HelpContext::ChainRecovery` is registered and usable with a minimal topic scaffold and the live menu choices. Please review/expand its prose in `help/content/guided.rs`: explain that Fresh chain preserves the bad manifest under a `.bad-<timestamp>` name, keeps the current result, and enables later explicit follow-ups; Folder shows a path rather than launching a browser; Leave/Esc returns without changing the bad file. Opening Help performs none of those actions. The selected Fresh chain option is the default; please make its recommended wording explicit when reconciling menu copy. Keep the shared Up/Down/Enter/Esc/interrupt hints and the final Help-return tip. The old Confirm claim must remain removed: recovery review does not bypass the confirmation allowance, and retained transcript focus cannot steal Enter from a shown preflight.

No edits to `interrupt`, `Session::reduce`, the budget view or the paid-confirmation functions were made for this handoff. An exact comparison confirms `interrupt` is unchanged from published head `3caf80cd2`. No keys, .env files or real providers were read or called. Targeted recovery, chain and paid-dispatch tests pass; all 20 help-truth guards pass. Full final checks follow in the completion entry below.

First full check: fmt and workspace all-target Clippy passed. The full TUI run completed 169 targets: 1,429 tests passed, 13 ignored, and two stale assertions failed. The palette snapshot changed only its visible count, 177 to 182 (the four previously added contexts plus ChainRecovery); that single line was reviewed and accepted. The preflight Help test expected old generic “Press y” prose; it now verifies the detailed authorization before the command reference, all exact monetary values and the above/no-allowance cancel rule, retaining the no-request assertion. Palette, ux_r4_help and all 20 help-truth guards then passed together (52 tests). A clean full rerun follows.

## Completion

Implementation and live guard fixtures: `8b96b0d`; reviewed snapshot and authorization assertion: `b75e34b61`. The rebased tree retains published ancestry through merge `0c1dce2e0`, enabling normal pushes with no force; `47eaffe59` is an ancestor of the final head. Findings 1 and 2 are fixed; finding 3's existing dispatch policy is verified for both ordinary and repaired reviews, after real draws, within/above/unset allowances. The two new routing regressions failed before the fixes (`/tmp/help-routing-before.log`) and pass at 80x24 and 120x36.

Clean final checks all passed:

- `cargo fmt --all --check`.
- `cargo clippy --workspace --all-targets -- -D warnings`.
- `cargo test -p squad-tui --no-fail-fast`: 169 targets, 1,431 passed, zero failed, 13 ignored. This includes all 20 help-truth guards and the corrected palette/authorization targets. No assertion or deadline was removed or relaxed; the old bypass expectation became a stricter allowance matrix, and the Help assertion now checks exact costs and cancellation rather than stale generic wording.

Inventory regeneration was local only: 839 general features, 823 TUI rows (49 GAP mappings), and 779 Help sites / 721 contracts. Compared with the checked-in stale TUI table, the regenerated rows add the five new Help contexts and their previously implemented key disclosures, quota Back/scroll, Palette Backspace and theme q; no existing feature identity disappears. Locations and source hashes also move. Generated inventory and source-lock files were restored for the integrator's single combined regeneration. The only accepted snapshot line changes palette count 177 to 182; its footprint and wording stay unchanged.

The internal task build folder was deleted after validation. No real provider calls or credential/.env reads were needed. The text request and the explicit reply-key host-loop coverage exception remain documented above; the new ChainRecovery topic already works with its minimal truthful scaffold and live choices.

verified
