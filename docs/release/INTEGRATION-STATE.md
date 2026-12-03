# Integration state — 2026-12-03

## Active stable checkpoint — 16:35 UTC

- Work locally on `release-1.0.0`; frozen beta ref stays at `a8dfd631` (published prerelease).
- **Push hold:** remote stable is `2ba7d618`, CI https://github.com/shoemoney/squad/actions/runs/47141883961 is still running. Do not push another commit until it finishes. Future pushes happen only at chosen batch boundaries, then hold the tested ref through completion. Faster CI has no three-green receipt, so its exception does not apply.
- Second stable gate at `018808f97`: formatting/strict Clippy passed; 3,810 tests passed, one failed, 17 ignored (16 existing plus one new manual performance benchmark). Sole failure was the reserved-money help wording; production repair `51fe10bf4` passes all 104 focused help tests. A new combined full gate is required; do not describe this gate as green.
- Plain-output lane `f356c6b7f` integrated as `016b41210`: 226 focused tests pass. Preserve authored export literals/markup, generated-details separation, safe JSON argument errors, and zero-cost accounting for catalog-priced free calls. No push.
- Consolidated docs `8ba177fc8` integrated locally, with 11 README images/path/size checks, six recording hashes and primary relative links passing. Retain the three-round closeout limitations; see `docs/reports/v1.0.0-updatedocs-integration.md`.
- TUI E2E `61f02660f` integrated locally: 53 Rust tests plus both editor PTY sizes pass. Exact binding mapping leaves left-click GAP. Historical coverage is corrected to 372 PASS / 303 GAP / two XFAIL; full release coverage remains incomplete. Full exact gate follows these three local lanes.
- Newly required `fix/v1.0.0-demo-release-binary` awaits its final gate. Installer acceptance is owner-owned: wait for the owner to merge it to main, then bring main's installer change into stable; do not merge that feature branch directly.
- The older CI statuses below are historical checkpoints; cancelled runs are not successful stable verification.

## Current candidate and build slot

- Frozen beta branch `integration/v0.9.0-rc1`, pushed beta head `a8dfd63161d32c83c863bd0e2d572dc7130d5efc`.
- Exact local gate: **3,734 passed, zero failed, 16 existing ignores**, formatting and strict workspace all-target Clippy passed. Setup, real doctor, Homebrew and ShellCheck 0.12 all exit zero. Matching beta dist plan selects one prerelease; no publication command ran.
- Exact-head CI: https://github.com/shoemoney/squad/actions/runs/47113574690 . **All seven jobs are green.** Linux Nextest: 3,732 passed / zero failed / 16 existing skips; macOS: 3,730 / zero / 14, plus green documentation tests. Full beta SHA sent to the owner immediately. Owner tagged `v0.9.0-beta.1` on a8dfd631; Release run https://github.com/shoemoney/squad/actions/runs/47128787698 is building. Do not move the beta ref for later features.
- Stable preparation uses separate branch `release-1.0.0` from the same verified beta source; the beta ref is unchanged. First stable batch `e020f3401` is verified and pushed: 3,769 passed / zero failed / 16 existing ignores, fmt/strict Clippy and all four script checks green. CI https://github.com/shoemoney/squad/actions/runs/47136804749 is running; perf integration follows.
- Dev3 Cargo target `/data/cache/targets/rc09`, eight build jobs, one build at a time under `/data/cache/targets/squad-dev3-cargo.lock`. The integrator holds the slot only during each serialized validation; Chain H has finished and cleaned its own target.
- Logs/receipts: `/data/cache/targets/rc09/integration-logs/beta-cut-*`. CI watch session `97859`; watch log `beta-cut-ci-watch.log`.
- Detailed later-lane static findings: `/data/cache/targets/rc09/integration-logs/v1-static-review-handoffs.md`.

## Integrated

All 31 earlier requested source lanes are ancestors, including Chain G and late writer/Forge fixes. The complete round-ten report/evidence and all twelve finding repairs are included. Original eight code-review items are fixed. Ernie is the default free judge, with existing entrant fallbacks; no new catalog proof flags were granted.

The required final demo commits are individually reconciled: `a244882b5` → `f2aaea586`, `b5bd09750` → `c17c46cac`, `f93ebb61a` → `b53b70f01`. Only missing prerequisite demo scripts/docs and the small F7 history fix were ported. Original evidence is unchanged. Parent repair `50f98d5ee` aligns the script with the `d` reader-details control. Affected Rust tests 53/0, Python contracts 10/0, shell checks, actual offline checkpoint rehearsal and independent dependency-free resume pass. The latter exits zero and leaves no owned provider.

## Beta cut — exact scope

These exact inputs are merged into the pushed beta:

1. `origin/ci/v0.9.0-release-dry-run` (`21a29c890` inspected): release workflow, notes, runbook.
2. `origin/review/v1.0.0-security` (`1a23606f9` inspected): provider/MCP reflected-key fixes and contained privacy/storage fixes.

Read-only reviews found no new blocker. Both inputs merged without textual conflicts, preserving current guards and CI coverage. The beta CHANGELOG date is 2026-12-03. Preserve current install.sh ShellCheck 0.12 pipefail repairs, demo CI tests, private help origins, current F7 notice/continuation examples and MCP cleanup. Apply all three rusqlite manifest updates with the lockfile.

Focused checks, the exact full gate and scripts passed; obtain green Linux/macOS CI on that exact pushed head. Send the green beta hash immediately to the owner, who merges main and tags `v0.9.0-beta.1`. Never push main, force-push or tag here. The owner now treats Run13's paid/free chains as product-side beta acceptance; CI is the cut blocker. No new UX score is claimed.

ShellCheck 0.12 is the latest official release checked; its verified archive is under the target's tools directory. The old macOS SC2337 failure is already fixed without suppression. Actionlint 1.7.12 and cargo-dist 0.34.0 archives were checksum-verified for incoming release checks.

## Then 1.0.0 — pending inputs

Use the verified beta commit as the base. Gate after roughly three merges and CI after all required inputs. Each new worker lane is ready when its final commit/report says its gate passed.

- Merged provider-fit `43abae8c3` with security-preserving conflict repairs; `d33c15c7` plus module-name repair `8e6ade670`, 127 focused tests pass, formatting green.
- Code review `d3506f40f` merged as `973c6628f`, retaining both appended test sets and replacement structured-output capability. Initial focused core gate 102 passed / one failed: stricter replay validation rejected the old speculative saved-source fixture. Fixture now seeds actual complete commits without weakening any pricing/history/material assertions; focused rerun passed all 196 tests.
- CLI surface `932cbe244` merging third: safe JSON argument diagnostics omit arbitrary values, retaining known suggestions and command-specific help. All 52 focused CLI/help/doctor/config/release tests pass. Generated help/manual/completions preserve actual verbose semantics, with reviewed snapshot and roff whitespace repairs. Build metadata revision watches are narrowed to this checkout; cache probe follows.
- Performance `0f0111c80` integrated as `127e5d949` plus tracing compatibility `ee9016c20`: 126 focused tests pass, one new manual benchmark is intentionally ignored. direct envelope range decoding retains all complete-group/start/missing-prefix-tail guards; keep both corruption and query-count tests. Test tracing uses patched rusqlite 0.41.
- Newcomer `3ae1d118e` integrated as `07d5c40e8`, 202 focused tests passed including all 54 PTYs: Run this step copy, keeping all twenty Rust PTY and eleven Python driver predicates aligned while preserving their other assertions and deadlines.
- The rest of `docs/v0.9.0-demo-walkthrough` is content-reconciled against `f93ebb61a`, with every script/asset present and current enhancements retained. Corrected the remaining tournament prose to d then End; see `docs/reports/v1.0.0-demo-reconciliation.md`.
- `docs/v1.0.0-updatedocs` only when its last commit says the docs pass is final (owner estimates two to three hours from 12:03 UTC).
- `fix/v0.9.0-r10b-flow`
- `fix/v0.9.0-r10b-plain`
- `fix/v0.9.0-chain-h`: integrated `95cf1ccbc` as `8a067c383` plus fixture phase repair `2ba7d6187`. Repaired sequence 192 passed, with 102 earlier unchanged core passes; all 56 PTYs and the byte-identical original all-429 workflow pass. Keep complete failure commits before subsequent explicit retry.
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

Wiki worktree: `/data/cache/targets/rc09/wiki-checkpoint`, branch `docs/squad-v090-beta-integration`; latest published checkpoint `9d8815b`. Do not touch canonical `/data/wiki` index (it has unrelated conflicts). Archive immutable gzip receipts, update pages/index/log, run the worktree's wiki-lint and push. Remove the clean wiki worktree properly, then delete the entire rc09 target only after the complete release integration work is finished. Preserve the owner's existing filming artifacts outside that target.

Two Nancy live retry triggers remain unexercised. No native display/accessibility certification or fresh design score is implied by offline/CI gates.

## Later-lane review findings to preserve

These are static findings, not merged stable fixes. Recheck worker final heads/receipts before admission.

- Provider-fit `43abae8c3`: preserve current success JSON/SSE/TextRedactor and post-control credential redaction; apply scrubber to its new JSON streaming path. Its report has a failed full gate with baseline rematch handoff, not current-union proof.
- Code review `d3506f40f`: twelve findings fixed, no confirmed residual; retain both complete appended tests in accessibility/failover conflicts. Preserve the separate F11 and readiness cancellations.
- CLI-surface `932cbe244`: full Clap JSON diagnostics echo arbitrary invalid values before redaction loads. Keep safe command/flag suggestions without raw values. Regenerate manual after version bump.
- Perf `0f0111c80`: no new static defect; preserve current safety/event-group validation. Benchmarks are TestBackend/short-wave evidence, not production CPU/memory improvement.
- Newcomer `3ae1d118e`: Run this step wording leaves 20 old CLI PTY predicates and 11 onramp-evidence predicates. Update literals only; retain all state/price/outcome assertions and deadlines.
- Updatedocs `8ba177fc8`: three-round final closeout has explicit unresolved phone-media limits; do not claim whole-presentation verification. Preserve current meaningful What's-new/help/d-reader/human-output/beta-opt-in content. Fix misplaced CHANGELOG Documentation heading, misleading Live chain ledger label, stale install-proof text and disposable source-clone branch.
- CLI/inventory `267c234a6`: no final green receipt found. Record binary/fixture/source/inventory/coverage hashes per run and reject mixed results. Assert mode exits, quiet channels, deferred completion, bus-log modes/bodies. Fix palette source path and missing-token fallback. Coverage assignment is not execution proof.
- TUI E2E `61f02660ff`: reported workspace gate PASS, but custom release coverage remains red (373 PASS/302 GAP/2 XFAIL). Left click is falsely mapped to an editor journey with no mouse input. Use explicit binding IDs and actual click evidence or GAP. Preserve current source guards while regenerating source lock.
- R10b-flow `4e5dfe65f`: no static regression; final-green receipt absent. Check both feed/ack cancellation orderings.
- R10b-plain `a9dcc6b45`: preserve authored UUID/error-code literals in human export; normalize only typed metadata. Free proof accounting must use authoritative normalized zero, not mark missing raw cost unknown. Latest head precedes its contract gate.
- MCP/data E2E `849bdfd37`: require pinned companion test executable/digest/source/test inventory instead of newest mtime. Clean children/handles on failed context entry. Do not promote explicitly partial/GAP HTTP matrix to PASS. Latest exact green proof absent; legacy work-index/diagnostic/session-management gaps stay explicit.
- Properties `cc8c77cd0`: restore existing 256-case parser and 128-case Unicode defaults (shared default32 weakens them), honoring explicit overrides. Keep seeds/oracles. Eighty generic semantic properties only assert text on rejection; do not claim independent malformed-state rejection proof. Final gate/campaign pending.
- Flake hunt `c7feef483`: uses pending before declaration (compile error), removes MCP 10s/5s guards and replaces hard workflow/PTY deadlines with renewable inactivity. Restore original outer deadlines and precise barriers. Midnight totals and batched equal-content SSE/listener fixtures are sound. No post-fix green gate yet.
- CI-faster reviewed `fe93ac751`, later `0fc584696`: no qualifying three-green-run receipt yet. Earlier nominal Mac success masked one failed test. Require exact job/log/execution proofs; establish ShellCheck0.12 on hosted runners.
- Chain H `360dd6be3`: no static defect in 29-file delta; final full gate started 13:14 UTC and remained pending at review. Earlier 121 focused instances are not its final gate. Preserve native refusal retirement, private cancellation input, immutable history and bounded paid Patch identity/class.

Latest future-lane rechecks: faster CI `36a28a22a` still lacks three green runs; baseline proof rejects expected conditional skipped archive jobs and hosted ShellCheck needs 0.12 pinning. Updatedocs stays `8ba177fc8`, final three-round closeout with explicit limitations. CLI E2E `0af4f23a4` now has an archive, but per-run source/binary/fixture/inventory pins and several assertion/provenance fixes remain. MCP/data `42c9da5ed` fixes the HTTP coverage overclaim; companion executable verification and failed-start cleanup remain. These are not beta changes or current-union runtime proof.

## Release runner reservation

Owner cancelled stable preparation CI `47128276822` deliberately to free the macOS release runner; this is not a failed candidate. Both `build-local-artifacts` jobs in Release `47128787698` are now green (checked 14:51 UTC), so the CI hold is lifted. Continue local integration and gates. Re-trigger stable CI after those two jobs finish. Beta ref stays frozen; owner merges it to main after publication.

Contained security follow-ups passed 50 focused checks before the second batch gate: browser/clipboard helpers drop the provider-key environment variable; generated MCP bearer startup names only its private file; Unix lock leaves reject symlinks/nonregular descriptors before mutation. A new synthetic UTF-8 configured-credential boundary test reproduced successful-response reflection; the accessor now reads its valid UTF-8 header bytes. Existing ASCII/cross-chunk/property-name redaction remains. These do not close the broader report findings or dependency advisories.

## Protected CI and current local validation

Remote `release-1.0.0` is held at `2ba7d6187` until CI `47141883961` completes. No per-merge pushes: later local batches may advance without moving that ref. Only a faster-CI lane with three verified full green runs permits an early push; latest faster audit finds none. First batch CI was superseded, not green.

The second exact local gate at `018808f97` passed fmt/strict Clippy and reported 3,810 passes, one failure and 17 ignores (16 prior, one new manual performance benchmark). The only failure is the participants budget help's exact reserved-money wording; the source copy is corrected while retaining the assertion. Run focused help checks, then the next combined full gate after local merges; do not claim this attempt passed. Local post-gate script no longer pushes.

New pending inputs: `fix/v1.0.0-demo-release-binary` (await final source gate; repair startup allocation ownership before a fallible writer-marker write), and the installer acceptance change that the owner will merge to main after CI. Merge main's landed installer delta afterward; do not directly merge the installer feature branch.
