# Integration state — 2026-12-03

## Current candidate and build slot

- Branch: `integration/v0.9.0-rc1`; pushed checkpoint `50f98d5ee`; local merges `4e4bd211f` (release) and `8d28a3703` (security).
- The exact gate on `50f98d5ee` passed 3,724/0/16 with all four script checks. Its CI 47103405422 was cancelled as superseded by the two required beta inputs. Focused security checks pass 185/0; release actionlint, ShellCheck 0.12, ten demo Python contracts and release-note extraction/refusals pass. The first beta sweep was interrupted after six observed fixture collisions: its short synthetic key `fixture` also occurred in model IDs. Only the nine credential values in three CLI test files are changed; every assertion/matrix remains. All three affected targets pass 46/0, including release-binary checks. The completed security union sweep passed 3,733 tests with one private-help footer failure and 16 existing ignores. The footer now names Enter open topic in the available width, with private input guards unchanged. All 119 dead-end/help-coverage focused checks pass; the exact gate restarts. No complete aggregate is claimed for that interrupted attempt. Do not start a second build.
- Host dev3; `CARGO_TARGET_DIR=/data/cache/targets/rc09`, eight build jobs. Serialize Cargo through `/data/cache/targets/squad-dev3-cargo.lock`.
- Gate logs/receipts: `/data/cache/targets/rc09/integration-logs/demo-final-*`; new focused logs `beta-security-focused.log` and `beta-fixture-repair-focused.log`.
- Previous `b3b4f5105`: exact gate 3,724 passed, zero failed, 16 existing ignores; fmt, strict Clippy, setup, doctor, Homebrew and ShellCheck all passed. CI 47097580579 was cancelled as superseded by the required demo delta.

## Integrated

All 31 earlier requested source lanes are ancestors, including Chain G and late writer/Forge fixes. The complete round-ten report/evidence and all twelve finding repairs are included. Original eight code-review items are fixed. Ernie is the default free judge, with existing entrant fallbacks; no new catalog proof flags were granted.

The required final demo commits are individually reconciled: `a244882b5` → `f2aaea586`, `b5bd09750` → `c17c46cac`, `f93ebb61a` → `b53b70f01`. Only missing prerequisite demo scripts/docs and the small F7 history fix were ported. Original evidence is unchanged. Parent repair `50f98d5ee` aligns the script with the `d` reader-details control. Affected Rust tests 53/0, Python contracts 10/0, shell checks, actual offline checkpoint rehearsal and independent dependency-free resume pass. The latter exits zero and leaves no owned provider.

## Beta cut — exact scope

The running gate finished green; these exact inputs are now merged locally:

1. `origin/ci/v0.9.0-release-dry-run` (`21a29c890` inspected): release workflow, notes, runbook.
2. `origin/review/v1.0.0-security` (`1a23606f9` inspected): provider/MCP reflected-key fixes and contained privacy/storage fixes.

Read-only reviews found no new blocker. Both inputs merged without textual conflicts, preserving current guards and CI coverage. The beta CHANGELOG date is 2026-12-03. Preserve current install.sh ShellCheck 0.12 pipefail repairs, demo CI tests, private help origins, current F7 notice/continuation examples and MCP cleanup. Apply all three rusqlite manifest updates with the lockfile.

Run focused checks, exact full gate and scripts, push, then obtain green Linux/macOS CI on that exact head. Send the green beta hash immediately to the owner, who merges main and tags `v0.9.0-beta.1`. Never push main, force-push or tag here. The owner now treats Run13's paid/free chains as product-side beta acceptance; CI is the cut blocker. No new UX score is claimed.

ShellCheck 0.12 is the latest official release checked; its verified archive is under the target's tools directory. The old macOS SC2337 failure is already fixed without suppression. Actionlint 1.7.12 and cargo-dist 0.34.0 archives were checksum-verified for incoming release checks.

## Then 1.0.0 — pending inputs

Use the verified beta commit as the base. Gate after roughly three merges and CI after all required inputs. Each new worker lane is ready when its final commit/report says its gate passed.

- `fix/v1.0.0-openrouter-fit`
- `review/v1.0.0-code`
- `feat/v1.0.0-cli-surface`
- `perf/v1.0.0`
- `test/v1.0.0-newcomer`
- The rest of `docs/v0.9.0-demo-walkthrough`
- `docs/v1.0.0-updatedocs` only when its last commit says the docs pass is final (owner estimates two to three hours from 12:03 UTC).
- `fix/v0.9.0-r10b-flow`
- `fix/v0.9.0-r10b-plain`
- `fix/v0.9.0-chain-h`
- `test/v1.0.0-e2e-inventory-cli`
- `test/v1.0.0-e2e-tui`
- `test/v1.0.0-e2e-mcp-data`
- `test/v1.0.0-flake-hunt`
- `test/v1.0.0-property-tests`
- `ci/v1.0.0-faster`: merge early after its worker reports three green runs.

Do **not** merge `docs/v1.0.0-readme` or `docs/v0.9.0-recordings` separately; both are folded into updatedocs. Leave `feat/v1.0.x-linux-arm64` for after 1.0.0.

Apply small, certain open security/code findings; list the rest. Security-review candidates for the 1.0 pass: remove provider-key inheritance from clipboard/browser children; replace plaintext generated MCP bearer output with private-file instructions; refuse symlink/nonregular room-lock leaves. Full SQLite sidecar hardening, ordinary-message key submission masking/rejection and aggregate stream budgets are broader and remain explicitly open unless another lane fixes them. The logging report overstates direct FIFO test coverage; fix the test or wording. Nine dependency advisories remain unsuppressed in that report.

After all inputs: bump the seven root version strings and seven application lock entries to `1.0.0`; verify all seven crate manifests inherit the workspace version. Keep the independent no-panics audit tool version. Update current docs/snapshots/README and add a dated 1.0.0 CHANGELOG section, preserving historical versions/evidence. Follow `docs/release/RELEASING.md` for notes and dist planning. Full gate, exact-head Linux/macOS CI, then send the green stable hash to the owner. No live provider calls/spend.

## Receipts and cleanup

Wiki worktree: `/data/cache/targets/rc09/wiki-checkpoint`, branch `docs/squad-v090-beta-integration`; latest published checkpoint `dfa8d10`. Do not touch canonical `/data/wiki` index (it has unrelated conflicts). Archive immutable gzip receipts, update pages/index/log, run the worktree's wiki-lint and push. Remove the clean wiki worktree properly, then delete the entire rc09 target only after the complete release integration work is finished. Preserve the owner's existing filming artifacts outside that target.

Two Nancy live retry triggers remain unexercised. No native display/accessibility certification or fresh design score is implied by offline/CI gates.
