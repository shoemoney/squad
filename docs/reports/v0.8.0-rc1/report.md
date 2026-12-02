# v0.8.0 release candidate

The final required chain-A head `13fedbfb` is merged at `8e2fe626`. Fetch confirms the final chain-B, polish-F, event-loop, README and attack-engine refs are included. Parent authorized final validation. The corrected exact Cargo gate on `aea48401` passes 2,897 distinct tests (2,899 raw summaries), zero failures and 16 ignored. Setup, setup-doctor, tap and shellcheck each pass. Hosted branch CI and native evidence remain in progress. No release tag, Squad main push or force push was performed.

## Integration and conflicts

| Branch | Merge | Conflicts and resolution | Focused check |
|---|---|---|---|
| `integration/v0.8.0-merged` | `f6bf3892` | None | TUI result tests passed; all TUI targets compiled |
| `fix/v0.8.0-round6` | `d2931c12` | CHANGELOG retains both entries; now_what keeps cause-specific recovery and limits room-card controls; session combines the newer scoped execution implementation with the presence-only fallback and terminal-clock suppression | now_what 32, round6_status 4, terminal_states 28 passed |
| `fix/v0.8.0-attack-engine` | `e4e45aad` | None | Four offline attack-chain tests passed |
| `fix/v0.8.0-attack-engine` refresh (`f18806a8`) | `b99d6bdd` | Fixture inventory named the same five scenarios in a different order; keep every name and exact count 35. Owning mode recovery runs before the watchdog, preserving admitted retries | 11 attack workflows, 1 all-work-kind watchdog, 13 recovery and 4 attack-chain tests passed |
| `fix/v0.8.0-attack-engine` final report (`058593bf`) | `c24bfa97` | None; documentation only, Rust tree remains byte-for-byte identical to the verified source | Existing full Cargo and CI gates remain applicable |
| `tools/review-kit` | `8cf8f934` | None | Shellcheck passed; docs/scripts only |
| `docs/reference-tuis` | `3c79dc2c` | None | Docs only; unchanged compiled tree |


| Additional branch | Pinned branch head | Merge | Conflict resolution | Focused checks |
|---|---|---|---|---|
| review-engine | `26db6a98` | `71120df2` | CHANGELOG keeps corrected lead first and moves all incoming bullets below it | 15 passed |
| review-MCP | `61ebe5dd` | `5c9dfe09` | CHANGELOG retains both bullet blocks | 19 passed |
| review-TUI | `81d2edea` | `0dfa377d` | CHANGELOG upgrade note follows the corrected lead | 48 passed |
| proven-models | `112a801e` | `9ae9e6a2` | CHANGELOG retains all entries; lib keeps both modules; readiness overlay renders before final buffer sanitization | 32 passed |
| render-path | `419ac982` | `e8ad6381` | CHANGELOG retains all entries; Markdown retains sanitization and borrowed-painter equality tests | 3 passed |
| event-loop | `a19c5636` | `f536350c` | CHANGELOG retains entries; startup/CLI keep live handoff with buffered backend; colliding raw logs are both preserved under distinct names | Focused TUI and CLI checks passed; totals below |
| polish-D | `56bc8c06` | `2a81bafc` | No conflicts; regenerated affected snapshots with no differences | 265 passed |
| README flare | `6b8118d1` | `c67b39db` | Keep reviewed layout; reapply all 13 newer semantic edits across the moved-section conflict | Static release-claim checks passed |
| polish-E, early push | `1f85c55e` | `2573b204` | CHANGELOG retains both polish entries | 118 passed |
| polish-F current push | `3feaa55d` | `d0b6c021` | Reader/startup use human locator; canonical paths remain intact; plain and styled report display share width-aware locator | 180/0/0 across 11 focused targets |
| polish-E evidence/locator update | `8a5713a5` | `32456424` | Keep full canonical-path checks and every width/prefix/suffix check at the display helper | 135/0/0 across 9 focused suites |
| chain-B | `78441820` | `a8928f63` | No Git conflicts; focused testing found a path-presentation collision with polish-E, corrected below | 140 passed after correction |
| chain-A, early push | `5f285989` | `2b6ab966` | CHANGELOG retains both chain entries | 80 passed |
| chain-B final update | `ea8ac0c0` | `f81b94ab` | No conflicts; tournament snapshots matched; F6 leaves selection for explicit navigation | 135/0/0 across 8 focused suites |
| chain-A quote/failover/recovery | `8ce583bc` | `49d6e2a3` | CHANGELOG retains all chain entries; exact fixture inventory includes both additions (41 total) | Core/store/TUI (122, 0, 0); final quote/picker focus (89, 0, 0) |
| chain-B hint update | `fb0536a3` | `22c485d8` | No conflicts; resume reminder survives menu rebuilds | 118 passed |

Every passing merge was pushed. [Pinned merge parents](merged-refs.json) record what was included; later remote updates do not change those records. The [historical log](integration-history.md) retains intermediate decisions. No golden snapshot was hand-merged.

The initial optional decision skipped polish-D and event-loop when neither had a published completed green gate. Later explicit steering included polish-D, polish-E, the README layout and two chain branches as they landed. Event-loop met its 2026-12-02 09:29 UTC cutoff: its worker reported a green full gate at 08:40 UTC. Its final report at `12247da0` records the exact gate, 2,817 distinct passes/0 failures/14 ignored on macOS and disk reclamation; that documentation-only refresh is merged. The report conflict retains both integration artifact names and final results. All required chain workers are complete and their final refs are included; v0.9 help-everywhere is excluded. See [remaining merge conditions](remaining-merge-window.json).

## Requested release fixes and proof

| Item | Result and proof |
|---|---|
| 5: cause repair, Retry and Save | Deterministic missing-judge/context failures select Models; rejected keys select Check key. Retry is unavailable with its reason and its key cannot start another unchanged attempt. Save recovery requires a failed save. Findings recommend Patch. `now_what` regressions cover both guided and expert forms; `plan_chains` covers attack/patch defaults and save recovery. Final native captures pending. |
| 6: rows above nine | The shared grouped, icon and plain renderers leave the numeric column blank and align letter keys. `tenth_and_later_menu_rows_use_aligned_letter_keys_only` passed. |
| 7: provider work versus accounting | Active execution, including presence-only work, suppresses accounting-only wait guidance. `accounting_wait_is_only_offered_after_provider_execution_ends` and terminal clock tests passed. |
| 8: version | All seven workspace packages inherit 0.8.0 and all seven lockfile package entries are 0.8.0. Internal dependencies use 0.8.0; external versions are preserved. Retained binary prints `squad 0.8.0`. [Version proof](version-proof.json); final candidate manifest pending. |
| 9: release docs | CHANGELOG has one 0.8.0 section dated 2026-12-02, corrected lead first. README contains the release section, roadmap row, 0.8.0 pins, nineteen modes and Ctrl+G. Draft claims were checked: three start choices; five direct MCP review tools alongside legacy tools; configurable default-three rounds only for Nancy/Grill among those tools. New readiness/upgrade details survive the layout merge. [Static checks](validation/readme-merge-checks.json). Fresh guided/doctor images pending. |

The draft's leave quotation was corrected to the actual Back to the room label. A clean patch recommends Nancy; clean Nancy recommends PRD. The release-facing README and changelog contain no em dashes.

## Integration corrections

- Setup now prints a usable shell-quoted absolute binary path when `CARGO_TARGET_DIR` is overridden. The real-doctor check parses and executes the displayed command with `--version`.
- Native review of the earlier union found generic HTTP 429 headlines. The summary now names rate limiting and retry-after recovery; restored-transport coverage includes HTTP 429 and typed RATE_LIMITED.
- Serial CI exposed a Grill lease-recovery race: the generic scan could clear an expired started attempt before the owning driver recorded timeout. Recovery now preserves the cause first. The existing regression forces that ordering in the deadline-update transaction and retains its exact retry, timeout, late-answer, terminal and accounting checks. The 16 Grill workflows, five store recovery tests and corrected Cargo gate passed.
- Chain-B correctly requires full saved paths to survive report compaction; polish-E had shortened those strings. `compact_report` now preserves them and `compact_report_for_width` shortens only the transcript presentation. The original exact-path assertion remains, with added width and filename checks.
- The first large fixture produced a small forfeiture report despite a successful driver exit. The corrected harness preserves the production 32 KiB encoded entry allowance, uses bounded plans/valid critiques, requires zero forfeits and verifies a saved report of at least 74 KiB before follow-ups. It does not claim a single 74 KiB tournament entry fits. Early chain-A also repairs oversized answers once and records exhausted answers as rejected entries.

## Validation status

The corrected **pre-polish** exact full gate passed on `2ad6324d`: formatting, workspace/all-target Clippy with warnings denied, then Cargo test **2,842 raw passes, 0 failures, 15 ignored**, representing **2,840 distinct tests** plus two supervised child summaries (WAL lifecycle and event-loop shell). Setup, setup-doctor, tap and shellcheck each exited 0. [Pre-polish gate totals](validation/pre-final-2ad6324d/full-gate.json) and [raw log](validation/pre-final-2ad6324d/full-gate.log).

The final-union exact Cargo gate on `aea48401` passed formatting, strict all-target workspace Clippy and 2,897 distinct tests / zero failures / 16 ignored (2,899 raw passes, including two child summaries). Setup, real setup-doctor, Homebrew and shellcheck passed. [Final totals](validation/full-gate.json), [raw log](validation/full-gate.log). Serial Nextest will run in the explicitly dispatched branch CI on both platforms; the Linux job uses one test thread, four build jobs, empty provider key and timeout multiplier ten, matching the requested command environment. Native captures follow green CI. The exact commands are in [run-gates.sh](validation/run-gates.sh). Earlier Nextest passed 2,809/0/15 before later merges and the 429 correction; it is historical evidence only. One final-union attempt was interrupted at 249 passes (signal 143). Another found the Grill assertion failure and was stopped after 1,078 passes; its second summary failure is the interrupted in-flight test. These logs are retained, not claimed as passing gates. The final command must complete with exit 0.

The first full gate's old fixture inventory and `-.` golden failures were corrected without dropping an assertion: exact inventory 35 explicitly includes the five new scenarios, and twelve guided snapshots changed only the broken numeric column. Their failing log remains [archived](validation/full-gate-initial.log).

## Native evidence still to run

Run all seven failure journeys plus large-74k at 80x24 and 140x42, audit cause/selection/exit/provenance, and visually inspect every final PNG. The large journey also visits Blow it up, Patch, Nancy and PRD. Then regenerate guided evidence at both sizes in dark/light/mono, including compact expert strips and the labelled lists behind `? more`. Refresh the offline doctor/version screenshot and README links.

All capture apps/providers run inside private loopback-only namespaces, clean environments and disposable homes. No real provider calls or real credential files are used. Raw synchronized PNG/text/ANSI/casts and actual source/binary hashes will be recorded under this directory.

## Cleanup and remaining scope

While waiting for chain workers, binaries were retained outside Cargo output and `cargo clean` removed **19,090 files / 274.7 GiB**, exit 0. [Cleanup receipt](validation/pre-chain-clean.log) and [retained-binary hashes](validation/pre-chain-retained-binaries.json). Subsequent focused checks rebuilt only their required targets. The final source will be built and captured afresh, then cleaned again.

Open: complete Linux/macOS CI, final captures and cleanup. Live provider tests and broad native terminal/screen-reader certification are outside this offline RC assignment. No release publication was performed.

Event-loop integration checks passed: TUI raw summaries (87, 0, 7) (one supervised child pass is included), and CLI library/MCP/PTY (128, 0, 0). Initial PTY failure was a setup assumption: F6 initialized the newest reply, then Up selected the user row. A temporary navigation trace proved both later Down keys were delivered. The test now requires a completed member row, clamps forward from retained search focus, and verifies that exact row before quoting; original two-Down and exact regeneration assertions remain. Diagnostic code was removed from production. Initial logs/trace are retained.

The event-loop branch's last heavy 10,000-card benchmark missed its 33 ms inclusive-resize target. It has not been remeasured on this combined render-path/event-loop tree; no merged-tree resize-budget success is claimed.

The Chain-A picker/PTY focus exposed an asynchronous quote race: Continue was offered while pricing was pending, so an advertised key could require another press. The loading action is now explicitly unavailable and does not say Continue until its quote arrives; the ready row displays the same maximum cost, and failed quotes open repair choices. The existing expert confirmation test retains approval/price assertions, adds premature-key and ready-key checks, and a new rejection test checks cause/model-repair/exit choices. Both previously failing guided PTY chains now pass. The initial two-failure log is retained with exit101.

The polish-E integration also exposed plan-chain tests that predated asynchronous read-only pricing. Their harness now completes pricing without admitting a follow-up, retaining original request assertions. File validation now precedes pricing; modified files queue no request, and even a stale confirmation key cannot start work. The simulated successful save writes a real temporary file before acknowledgement. The initial failing logs are retained; no timeout or failure invariant was removed.

Polish-F focused integration preserves the canonical path contract while the actual reader and both report renderers hide cache roots. Context refusal still asserts context1024, native numeric counts, three choices and no provider calls; a separate new test covers reasoning-output refusal. The theme regression compares identical preview geometry and additionally requires re-wrap plus Escape restoration. Reader checks preserve full fitting filenames and proper ellipsis for truly over-wide ones without cache paths. The HTTP fixture now reads its child-bound ephemeral port, keeping its original combined 10-second startup/initialize deadline and protocol checks. Initial test/compile diagnostics remain archived. [Per-target focused results](validation/polish-f-integrated-focus.json) distinguish the corrected final MCP run from its failed startup attempt.

unverified

Final chain-A merge conflicts preserve the cause/recovery menu, scoped quote replies, separate MCP refusal fixtures, all 42 offline scenarios and schema 26. The late-canceled quote regression passes. Pricing assertions now check the pending quote before resolution and no provider work afterward. A narrow picker preserves Retry; free scan consent states its action explicitly. The inspected one-row footer legitimately exposes one extra model, and its test checks both the exact hidden count and visible boundary. PTY consent checks require the new free/billed/no-paid-without-opt-in wording while retaining no-probe and renewed-consent assertions. Corrected focused results: 44 onramp, 32 PTY, 13 plan-chain, all zero failures. Initial diagnostic logs remain available.

The first final-union Cargo sweep on `3b1ae859` completed 2,895 raw passes, four failures and 16 ignored. One real regression was found: the completed-room footer hid End: back to live after F7 paused scrolling. The single footer now retains that control with save/export/details/dismiss/quit. Exact canonical path checks remain on the report generators while actual cards require the complete fitting filename without temporary roots. The picker test now requires Retry alongside its existing one-row/Help/exit controls at every supported width. Four verdict snapshots were regenerated after inspecting their diff: they remove duplicate completion hints and retain result scores, causes and the expanded End/quit controls. The corrected six-target batch passes 66/0/0; the initial failed sweep and intermediate correction diagnostics are retained.

The first dispatched CI run (`46866335163`, source `09481a05`) found a container-only test prerequisite: Debian lacked Python for the setup test's shell-command parser. CI's Debian/Fedora preparation now installs Python explicitly. The parser and executable `--version` assertion remain intact; no runtime requirement or test is removed. The failing job log is retained and a fresh branch CI run verifies the workflow correction. Rust sources still exactly match the passing `aea48401` gate.

The final ancestry audit found a later polish-F push `21763480` after the first freeze. The explicit instruction includes a newer polish-F head, so it is integrated before final evidence. A separate polish-D round-two refresh `9190913f` reports an unverified full sweep; the previously included green polish-D head `56bc8c06` remains the pin under the optional green-gate rule. Its two onramp issues already have independently passing integration fixes. No claim is made that every current moving remote ref is included. CI run `46867256100` is superseded for the new polish-F source. Its native setup/Fedora/shellcheck checks passed; the Debian initialization failure was repaired by verifying absent nested daemons, removing their stale PID markers and restarting the idle dev2 runner with SIGINT. Nested Docker API 1.57 and runner online status were verified. No active Rust job or host Docker service was changed by that repair.

Final polish-F `21763480` conflicts retain explicit consent and quote-only tests, use its width-aware scoped completion hints, and preserve exact canonical paths in core export/stored artifacts while requiring human locators in UI. The same-geometry theme check also clones the actual picker state. Four verdict snapshot conflicts were regenerated from the parent baseline and inspected; duplicate in-card hints disappear, scoped exports and End/exit remain. A real integration regression was repaired: the explicit Open folder path recovery action keeps the complete requested directory; routine locators stay compact. The two new scan-label assertions require the full free action. Focused results are in [the per-target manifest](validation/polish-f-final-head-results.json), with original failed diagnostics retained.

Run-09 steering supersedes the final-freeze assumption: free reaches a saved PRD, paid and Enter-only chains still need chain-C and chain-D. The `b61e2dde` gate and its subsequent CI are checkpoint evidence and will finish without cancellation for new commits. After the parent confirms both new workers complete, merge them with focused checks, then run the release full gate and CI. Native scenario/guided captures wait for that final tree. No checkpoint is claimed as release verification.

The `b61e2dde` checkpoint sweep completed 2,899 raw passes, one stale PRD display-contract failure and 16 ignored. Formatting and strict workspace Clippy passed. The corrected focused PRD test passes and strict target Clippy passes: both stored body/data retain the exact `/private/exports/prd-test.md` path, while the UI displays the complete filename without that root. Original section/empty-state assertions remain. No production source changed after the sweep. Setup checks and full serial CI follow; the next complete Cargo sweep is the chain-C/D release gate. This failed checkpoint is retained and is not labeled a passing full gate.

Checkpoint support checks after final polish-F all pass: setup, real setup-doctor, tap and shellcheck each exit zero. The nested Docker runner still answers API 1.57 before CI dispatch. The checkpoint CI will finish without cancellation for chain-C/D commits, per run-09 steering.

The parent confirms chain-C `b6b2dba2` and chain-D `17ef93ae` complete and authorizes the release union. Checkpoint CI `46874872732` is given a bounded near-completion window through about 12:36 UTC while Git conflicts are resolved without local builds; if still not near completion it is superseded. The union must prove an Enter-only offline PTY journey to a saved `-prd.md`, no generic catalog-maximum menu prices, and Patch format-failure replacement. The PRD-view assertion both workers reported is already corrected in integration `f01c8e2b`. Before this merge window, retained helper binaries allowed cleaning 17,564 files / 168.7 GiB from the dedicated local target, exit zero; that target is absent.

Chain-C `b6b2dba2` merged at `f8ad7146` without conflicts. Chain-D `17ef93ae` has one CHANGELOG conflict resolved by keeping all four bullets beneath the release lead. Integration strengthens the Enter-only PTY journey to open the saved file, require a finished `-prd.md` name without partial/rematch suffixes, and require readable Markdown requirements. The paid result-menu regression checks every pre-quote price field has no numeric dollar amount; the existing actual quote/admission assertions remain. The unsupported-criteria disclosure uses a plain semicolon. Compilation/focused checks are held until the old CI finishes or reaches its supersession deadline.
