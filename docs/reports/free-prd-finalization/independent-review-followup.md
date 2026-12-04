# PRD independent-review follow-up

Review: section 2 of `fix-check-small-lanes.md` at `d518cde12`. All work here is offline; no new real provider request or paid work. The retained live total remains 83/130 free requests, $0. The historical c1 rejected bodies were deleted; their cause remains unproven.

## False rejection: reproduced before fixing

The two review counterexamples failed before the fix: optional K3 wrongly demanded an edge (`/tmp/prd-valid-keys-red.log`), and “Do not start before K3” wrongly demanded K19 in K3.dependsOn (`/tmp/prd-negated-before-red.log`). The explicit-key extension now recognizes only closed affirmative declarations and abstains on optional, negated, conditional, alternative and incidental prose. Canonical keys are exact; natural-language aliases require explicit task/key/section or quoted notation. Existing producer, positional and graph validation remains. Existing milestone/phase references check presence without inventing child edges.

Four new captured-document variant tests cover optional/negated/incidental keys, natural-language aliases, correct negated-wait direction, and the opposite affirmative “Complete before K3” direction. They assert the whole dependency finding list is empty for valid variants and retain dependency/acyclic checks. These are labelled mutations of retained captures, not the unavailable historical failed outputs.

## Bounded recovery and visibility

Automatic recovery remains at most four generation attempts per failed seat: original plus one alternate binding, each with one format repair. HTTP retries consume the separate durable 100-provider-request / 60-minute chain block. Exhausted menus state these limits and recorded work-attempt counts without counting replayed receipts twice. “Keep what exists … stop” is selected/recommended; `r` explicitly tries again, `h` opens a paid quote, and `q`/Esc stops. Keeping and stopping are one action; Enter cannot start another generation or upgrade price class. Restoring a saved human review remains a separate $0 action.

Rejected Merge/Finalize bodies and exact rules remain bounded private session evidence. Newly covered gaps: transport errors now immediately disclose the private path or archive failure, quality exhaustion names a failed save, F7 includes these retry details, and an older archive no longer hides the latest save failure. Bodies never enter notices, error events, report files or partial documents; only cause/rules/path or save error do. Private files remain externally readable at the displayed path. Unix private-directory/permission failure is tested explicitly.

Free and paid guided chains now disclose the backend 100-request / 60-minute ceiling before starting. Free native Tournament admission uses the existing whole-chain review hook too: Continue remains deliberate and uses the chosen price class; paid work still requires its quote. Stopped-block renewal alone never dispatches work.

## Scope and owner hook

No disagreement with the two false-rejection findings. The review correctly says it did not certify the entire inherited merge-base diff; this follow-up does not claim that certification. Universal platform retention is also not claimed: README.md:293–295 and dist-workspace.toml:13 list published macOS arm64/Linux x64 targets; README.md:301 marks Windows unverified. Non-Unix archive saves continue to report unsupported explicitly.

The original ownership rule forbids CLI edits. Headless pre-start disclosure still needs its owner to print the same `chain_limits::REQUEST_LIMIT` and `ELAPSED_SECONDS` ceiling in `crates/squad-cli/src/send.rs:220`, immediately before `room.submit_commit_only(request)` / `room.submit(request)`, for supported chain modes. `output.rs:192` can repeat this in a preflight, but the post-admission send output is too late for auto-admitted free work. No CLI behavior is claimed fixed here.

## Verification

Focused core results: `quality_regressions` 13 passed, `router::prd_partial_recovery` 3 passed, `quality_submit_tests` 2 passed, `prd_rejections` 4 passed, and `bass_ackwards_prd_workflows` 55 passed. TUI `chain_limit_recovery`, `guided_chain_forecast` and `now_what`: 9 + 8 + 90 passed. `owned_waits_view` 6 passed, including literal 80x24/120x36 F7 cause/path and archive-failure rendering. Total: 190 focused passing tests.

Red logs: `/tmp/prd-valid-keys-red.log`, `/tmp/prd-negated-before-red.log`, `/tmp/prd-review-tie-red.log`, `/tmp/prd-review-recovery-red.log`, `/tmp/prd-review-f7-red.log`, `/tmp/prd-disclosure-red.log`, `/tmp/prd-quality-archive-red.log`, `/tmp/prd-latest-archive-failure-red.log`. Green logs use `/tmp/prd-small-lanes-*.log`, `/tmp/prd-review-final-tui-green.log` and `/tmp/prd-review-f7-final-green.log`. Cargo commands use the shared flock, 16 jobs and nice 10; no workspace test suite. Fixed-width snapshots retain their intentional padding; source diff whitespace checks pass.

The short-notice F7 regression exposed another display gap: only clipped primary notices entered F7. The render helper now keeps full retry details even when the primary fits on screen. Its original failing assertion is retained in `/tmp/prd-review-f7-red.log`; intermediate failure `/tmp/prd-review-f7-green.log` is not counted as a pass.

All-target clippy passed for squad-agents, squad-core and squad-tui; formatting passed for those three crates. The final eight-line F7 render correction also passed an additional TUI all-target clippy/fmt check. Credential-prefix scan of 1,387 report/log files found zero matches before the final logs; a final scan follows. No live API key was accessed.

Red and green check logs are retained in `independent-review-checks/` beside this report; these contain synthetic test failures and test names, never historical provider reply bodies.

Final credential-prefix scan: 1414 files, 0 matches. `independent-review-checks/verification.json` records totals.
