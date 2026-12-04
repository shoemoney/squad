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
