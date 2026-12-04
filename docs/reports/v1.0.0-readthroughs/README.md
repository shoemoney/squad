# Independent read-throughs, 2026-12-04

Reading-only reviews by separate reviewers who did not write the code. Nothing was built or run; every
finding is a reading of the source and needs a failing test before it is called fixed.

| File | Scope |
|---|---|
| `batch19-A.md` | Batch 19 (`wip/batch-19-frozen`, 97b1a2184): provider requests, prices, routing |
| `batch19-B.md` | Batch 19: quota pause, resume, ledger (squad-core) |
| `batch19-C.md` | Batch 19: terminal app keys and screens while work is paused or queued |
| `batch19-D.md` | Batch 19: CLI changes and the end-to-end inventory |
| `catalog-check.md` | `fix/v1.0.0-catalog-refresh` (d7fd59235) against the provider's live public list |
| `release-docs-check.md` | Changelog "Unreleased" and the 1.0 notes draft against the code |
| `free-pass-mitigations.md` | The 35 open rows of the free-model defect ledger: what the product can catch or label |

Second wave, same day:

| File | Scope |
|---|---|
| `spend-limit-map.md` | Every path that can send a paid request, traced to its admission check |
| `small-terminals.md` | Layout and resize behaviour outside the two tested terminal sizes |
| `store-robustness.md` | Crash, full disk, two copies, deletion, upgrade and paths in the store |
| `saved-docs-and-flow.md` | `fix/v1.0.0-saved-documents` and `fix/v1.0.0-integration-r10b-reconcile` |
| `install-paths.md` | Installer and uninstaller, situation by situation |
| `flake-hunt-audit.md` | `test/v1.0.0-flake-hunt`: summary and handoff list (the per-test table is kept by the coordinator) |

Third wave: checks of the fixes themselves, and four more areas.

| File | Scope |
|---|---|
| `fix-check-prices.md` | `fix/v1.0.0-price-ceiling-all-requests` (a5abb6a21) against findings A1, A2 and the reset edge |
| `fix-check-quota-core.md` | `fix/v1.0.0-quota-resume-core` against B1 to B6 |
| `fix-check-spend.md` | `fix/v1.0.0-spend-admission` against S1, S3, S5, S7 and the zero-settlement finding |
| `fix-check-tui.md` | `fix/v1.0.0-tui-blind-c-f6` and `fix/v1.0.0-tui-blind-c-words` against F1, F6 to F9 and the Enter rule |
| `plain-mode-review.md` | Post-1.0 plain mode (`feat/v1.0.x-plain-interactive-r2`, ec97a30ee), all 35 scenarios |
| `cli-contract-audit.md` | `fix/v1.0.0-cli-contract-reconcile`: which side was changed for each of the 100 verifier rows |
| `free-chain-budget.md` | Request and time budget of the guided chain on free models |
| `upgrade-path.md` | Upgrade from the beta: migration, recovery copy, the way back |

Fourth wave: `fix-check-spend-2.md` (second read of spend admission, 6411ce4b2), `fix-check-installer.md` (259521c64), `fix-check-verifier.md` (the development-build rule, 68a3cb306), `help-truth.md` (1,120 in-app help claims against key dispatch on 4e592970e).
