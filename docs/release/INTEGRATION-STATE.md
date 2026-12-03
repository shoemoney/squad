# Integration state — 2026-12-03

## Active stable checkpoint — 17:01 UTC

- **1.0 is not ready.** Use `release-1.0.0`; frozen beta ref remains `a8dfd631` (published prerelease). Do not push main or tag.
- Remote stable is still `2ba7d618`; CI https://github.com/shoemoney/squad/actions/runs/47141883961 **completed red**: Linux 3,806/1/17, macOS 3,804/1/15. Both failed only the reserved-money help wording already fixed locally (`51fe10bf4`, retained through the demo help merge); all five setup/shell jobs passed. The run was allowed to finish. Push the next chosen batch only after its gate is green, then keep that exact ref fixed until CI completes. No new stable push has occurred.
- Local batch `700cf9f9c` contains plain output, consolidated docs and TUI E2E infrastructure. Its exact gate finished **3,855 passed / five failed / 17 ignored**; formatting and strict Clippy passed. Setup, real doctor, Homebrew and ShellCheck 0.12 all exit zero. The five failures are two README omissions (space-form selected resume and stable/tag explanation) and three export tests retaining full-provenance assertions on newly human-only stdout. Repairs retain complete assertions via files/JSON and independently check human output; all six focused checks pass (the five failures plus a neighboring Debate export case). Do not call this full gate green.
- Plain `f356c6b7f` → `016b41210`: 226 focused tests pass. Preserve authored export literals/markup, generated-details separation, safe JSON argument errors, and zero-cost accounting for catalog-priced free calls.
- Consolidated docs `8ba177fc8` → `9d03faef1`: 11 README images/path/size checks, six recording hashes and primary links pass. Three-round phone-media/install limits remain explicit. Restore the six historical v0.8 hero/chain assets overwritten by that lane; README uses the separate current-beta v0.9 paths.
- TUI infrastructure `61f02660f` → `700cf9f9c`: 53 focused Rust tests and editor PTYs at both sizes pass. Exact binding IDs fix a false left-click PASS: historical classification is **372 PASS / 303 GAP / two XFAIL**, versus the original 373/302/2 receipt. The corrected mapping leaves mouse coverage unproved until an actual mouse assertion lands.
- Released-binary demo `ff0f47362` integrated with marker FIFO/symlink safety, bounded lock waiting, oversized-read limits and startup ownership before fallible metadata writes. Parent 201 Rust tests / 12 Python contracts pass; published Linux beta whole-chain rehearsal passes at both sizes with ten launchers, and current-binary rehearsal passes with five launchers. See `docs/reports/v1.0.0-demo-integration.md`. New exact union gate follows.
- Installer acceptance is owner-owned: wait for its CI and the owner's main merge, then merge main's installer change; do not merge the feature branch directly.
- Faster CI currently has zero qualifying full greens; three actual green runs remain required for its early-push exception. Latest branch run is in progress, not a qualifying receipt.
- Older statuses below are historical; cancelled runs do not establish stable platform verification.

## Owner's expanded 1.0 queue and release bar

The first end-to-end pass and live free-roster run leave 1.0 blocked on product and coverage evidence:

- CLI: 352 of 354 rows proven. **The two Windows-only rows are not applicable**, because Windows is unsupported; update the consolidated table accordingly when integrated.
- MCP/data: 438 PASS, 22 expected failures, eight gaps. Round two must close migration-index E2E-DATA-001 and remaining gaps; explanations must distinguish unsupported behavior from supported product defects.
- TUI: original worker receipt 373/677 PASS and 302 GAP; retain the left-click correction above until new proof replaces it. Rename/delete are still two expected failures.
- Owner's real free-roster evidence: **16 of 19 complete**; Census fails immediately, Negotiate and Probe are not admitted. Several saved-document headline counts contradict their bodies. These are not offline-verified fixes yet.

New pending inputs (require each worker's final full green gate):

- `fix/v1.0.0-live-modes` — **1.0 blocker**: Census, Negotiate and Probe admission; structured input boundaries; headline counts; Survey and Negative Nancy exports.
- `feat/v1.0.0-session-rename-delete` — picker and CLI session management.
- `test/v1.0.0-e2e-tui` — merge the **consolidated branch again** after its owner folds coverage slices and reports the final table. Never merge `-a`, `-b`, `-c` or other slices independently.
- `test/v1.0.0-e2e-mcp-data` round two — migration index and gap closure.

**Final tag bar:** all three coverage tables show **zero GAP and zero unexplained expected failures on the final commit**; all 19 modes complete on real free models; one paid chain passes; final CI is green; clean installs are verified. No silent deferrals. Root continues offline only; fresh live spending is not authorized here. The owner merges/tags after receiving the verified candidate.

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
