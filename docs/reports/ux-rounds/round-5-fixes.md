# Round-5 fixes for the v0.7.0 train

Branch: `ux/r5-findings`, based on `integration/v0.6.0`. Reviewed source candidate:
`a71341157e03e607f5e414b2144ac48af3bfea3a`. All four reports were fetched and read
from `origin/docs/ux-round-5-{find,recover,look,journey}` before implementation,
including their outside-scope notes and the relevant evidence/action logs.

All fifteen indexed findings reproduced. The additional twelve-member Crosscheck
storage failure did **not** reproduce on this base; see the triage below. This is
an implementation/verification report, not a new independent UX score.

## Method and evidence

Reproductions and after checks used the real `squad` binary, the offline fixture,
a private `tmux -L` server, cleared application environments, temporary HOME/data,
and `--env-file /dev/null`. No provider calls or real credential files were used.
Disk tests mounted an owned 32 MiB tmpfs inside a private mount/network namespace;
network tests changed only that namespace's loopback. Signals targeted owned app
processes. Cargo used eight build jobs and one Cargo process at a time, after
checking available memory on dev3. No shared filesystem was filled.

Evidence is under [round-5-fixes-evidence](round-5-fixes-evidence/). Each pane
capture has a `.txt` and `.ansi` version. The linked visible comparisons below
are **80×24 terminal-cell captures**, not reconstructed screens or physical-key
certification. [The capture manifest](round-5-fixes-evidence/capture-manifest.json)
distinguishes panes from complete stdout/document excerpts; the action log also
records geometry for after captures. CLI `-80` files are actual 80×24 terminal
runs, including the doctor endpoint checks. Full stdout is retained separately.

The [driver](round-5-fixes-evidence/drive.py), [after checks](round-5-fixes-evidence/after.py),
[network check](round-5-fixes-evidence/network.py), [submission ENOSPC check](round-5-fixes-evidence/disk.py)
[background-write ENOSPC check](round-5-fixes-evidence/background-disk.py)
and [persistent launcher check](round-5-fixes-evidence/launcher-barrier.py)
retain the commands. Run disk/network drivers only in the private namespaces
described in their comments. Drivers retain their owned temporary directories
for inspection; normal launcher cleanup remains unchanged.

## Findings 1–15

| # | Reproduction and change | Regression that would catch the finding | Before → after at 80×24 |
|---|---|---|---|
| 1 | **Reproduced.** Commands ended without the promised scopes. It now lists the accepted scopes from the parser's inventory and explains room, latest-mode and exact-ID exports. | TUI `finding_1_commands_list_every_accepted_export_scope`; existing help-token/coverage checks also include the reference. | [Before](round-5-fixes-evidence/before-commands-bottom.txt) → [complete scopes](round-5-fixes-evidence/after-commands-scopes.txt) |
| 2 | **Reproduced.** An awaiting pick said work was progressing. Help now says “Waiting for you,” reads the required count from selection state, and teaches names-only + Enter and `/stop`. | TUI `finding_2_pick_help_requires_human_action_for_both_modes` checks Debate and Grill. | [Before](round-5-fixes-evidence/before-pick-help.txt) → [after](round-5-fixes-evidence/after-pick-help.txt) |
| 3 | **Reproduced.** `/help Open context help [topic]` mixed syntax and description. It is now `/help [topic] · Open context help`, shared with typeahead. | TUI `finding_3_help_syntax_separates_description`; typeahead's command-description regression. | [Before](round-5-fixes-evidence/before-commands.txt) → [after](round-5-fixes-evidence/after-commands.txt) |
| 4 | **Reproduced on an owned full tmpfs.** SQLite errors now retain a plain cause, repair advice and store path without exposing SQL/bound data. A separate writer diagnostic reaches the UI even when a background error event cannot be committed. The main notice keeps the cause/repair visible; F1 retains the full path. Rejected drafts stay editable. Failed transactions roll back; freeing space permits submission and reopening. An interrupted background result also recovers after repair and accepts another question. | Store `full_store_reports_cause_rolls_back_and_can_reopen`, `readonly_and_permission_errors_explain_the_repair_without_sql`, `failed_background_write_publishes_diagnostic_outside_the_failed_transaction`; TUI `finding_4_storage_rejection_keeps_draft_and_repair_in_help`, `background_storage_failure_reaches_screen_without_a_committed_error_event`. | [Before](round-5-fixes-evidence/before-disk--full.txt) → [cause/repair](round-5-fixes-evidence/after-disk--full.txt), [full path in help](round-5-fixes-evidence/after-disk--help.txt), [retry](round-5-fixes-evidence/after-disk--freed.txt), [reopen](round-5-fixes-evidence/after-disk--restart.txt). Also [failed background commit](round-5-fixes-evidence/after-background-disk-full.txt) → [recovered result](round-5-fixes-evidence/after-background-disk-reopened.txt) and [next question](round-5-fixes-evidence/after-background-disk-next.txt). |
| 5 | **Reproduced.** F8 opens model details rather than the promised room accounting explanation. Advice now points to the supported `/help participants` budget terms, retaining the distinction between holds, unknown costs and final bills. | TUI `finding_5_accounting_routes_to_actual_budget_help`. | [Before](round-5-fixes-evidence/before-accounting.txt) → [after](round-5-fixes-evidence/after-accounting.txt), [actual budget reference](round-5-fixes-evidence/after-budget-help.txt) |
| 6 | **Reproduced with private loopback down for twelve seconds.** Outstanding work now shows elapsed time including queue time, first-token/idle limits, reply and contest-call bounds, and `/stop` on its first line. Values come from transport constants; they are limits, not an ETA. Both committed work states and ordinary thinking/streaming presence are covered, including restoration from a busy snapshot. Only active start times are retained. | TUI `finding_6_provider_wait_has_elapsed_bounds_and_stop_then_retires`, `ordinary_presence_without_work_state_still_has_a_wait_horizon`. | [Before](round-5-fixes-evidence/before-network--down.txt) → [after](round-5-fixes-evidence/after-network--down.txt), [restored](round-5-fixes-evidence/after-network--restored.txt). The [held ordinary reply](round-5-fixes-evidence/after-first-token-barrier.txt) exercises the presence path. |
| 7 | **Reproduced.** The palette had Help/help duplicates and called Diagnostics Debug. Help now has one entry with F1 / ? aliases; F12 and its help topic use Diagnostics, and the F8 topic matches Model details. | TUI `finding_7_palette_has_one_help_destination_and_diagnostics`; inventory checks recognize grouped aliases. | [Before](round-5-fixes-evidence/before-palette.txt) → [after](round-5-fixes-evidence/after-palette.txt) |
| 8 | **Reproduced.** Models, Diagnostics and Help taught different closing routes. Wording now leads with Esc / q, followed by each toggle. Help accepts q in the reader; q and ? remain literal search characters while filtering. No existing overlay styles/layouts were changed for this finding. | TUI `finding_8_help_closes_with_q_except_inside_filter`, existing modal ownership tests, updated label snapshots. | [Models before](round-5-fixes-evidence/before-models.txt) → [after](round-5-fixes-evidence/after-models.txt); [Diagnostics before](round-5-fixes-evidence/before-diagnostics.txt) → [after](round-5-fixes-evidence/after-diagnostics.txt); [Help before](round-5-fixes-evidence/before-commands.txt) → [after](round-5-fixes-evidence/after-help-close.txt) |
| 9 | **Reproduced.** The installer installed published v0.5.0 in a fresh HOME while the checkout said v0.6.0 was out. README now describes a development candidate separately from the installer's latest published stable contract. Messages name that resolved release and point to installed-version help and matching tag documentation. Pinning examples use an existing published tag. Both original and changed installers were run in owned temporary directories, with checksum verification and `squad --version` confirming v0.5.0; full [before](round-5-fixes-evidence/before-install-actual.txt) and [after](round-5-fixes-evidence/after-install-actual.txt) stdout is retained. No release/tag was published. | CLI `latest_installer_and_readme_explain_published_version_independently_of_candidate` resolves a deliberately different mocked published version. | [Before installer](round-5-fixes-evidence/before-install-80.txt) → [after installer](round-5-fixes-evidence/after-install-80.txt); [old README excerpt](round-5-fixes-evidence/before-readme.txt), updated [README](../../../README.md). |
| 10 | **Reproduced.** Searching session offered a mouse-only no-op as “runs.” Mouse gestures stay in help and are absent from runnable palette entries. All unavailable entries use an unavailable label. Session search now finds a keyboard action. | TUI `finding_10_palette_never_offers_a_mouse_gesture_as_runnable`; updated round-4 mouse/palette contract test. | [Before](round-5-fixes-evidence/before-mouse-action.txt) → [after keyboard action](round-5-fixes-evidence/after-session-palette.txt) |
| 11 | **Reproduced.** There was no room session list/switch route. `/sessions`, completion and Ctrl+P → Sessions now open a picker with IDs, dates, counts, prompt previews, selected-entry detail and paging. Enter switches; Esc/q returns; F1 explains; Ctrl+C exits. Active work and pending plans block switching with instructions. The old room stays alive until its destination opens. Draft/editor/quote state stays with each room in memory; transcripts are not cached per inactive room. Failed opens preserve the current room. Successful opens advance recency; the exit hint names the final room. | TUI `finding_11_picker_has_forward_back_help_and_keeps_draft`; CLI `session_navigation_uses_real_index_and_failed_destination_keeps_current_room_usable`; added `sessions_reference_teaches_open_switch_and_back`, `session_picker_empty_and_listing_failure_keep_a_way_back`, `session_navigation_without_a_host_is_unavailable_and_keeps_draft` extend the three required invariant suites. | [Before](round-5-fixes-evidence/before-sessions.txt) → [picker](round-5-fixes-evidence/after-sessions-list.txt), [locked target](round-5-fixes-evidence/after-session-locked.txt), [first room](round-5-fixes-evidence/after-switched-first.txt), [returned draft](round-5-fixes-evidence/after-switch-restored-draft.txt), [correct exit hint](round-5-fixes-evidence/after-session-exit.txt) |
| 12 | **Reproduced exactly as `help --help`.** CLI normalization now treats that flag as help, including when global options precede it, without requiring setup. Other `help <topic>` routing remains intact. | CLI `help_help_flag_is_successful_without_configuration`. | [Before, exit 2](round-5-fixes-evidence/before-cli-help-80.txt) → [after, exit 0](round-5-fixes-evidence/after-cli-help-80.txt) |
| 13 | **Reproduced as a missing fixture capability:** the named scenario was rejected. `stream-barrier` now flushes `FIRST_TOKEN`, holds the rest/finish/usage/DONE, reports the flushed barrier count, and releases through a loopback control endpoint. Launcher/docs explain the release route; `--state-dir` preserves an owned state directory and resumes it on the next launch, while the ordinary launcher keeps its disposable cleanup. The normal idle deadline still applies. A real SIGKILL after the visible word was followed by resume, another held stream and successful explicit release. | CLI fixture `stream_barrier_holds_finish_until_explicit_release` checks visible content, no completion while held, and completion after release. Scenario inventory and launcher geometry/isolation checks were updated; `persistent_fixture_state_survives_exit_resumes_and_refuses_unrelated_directories` verifies preservation, resume and refusal to overwrite unrelated data. | [Before rejection](round-5-fixes-evidence/before-barrier-unavailable-80.txt), [old scenarios](round-5-fixes-evidence/before-fixture-list-80.txt) → [held token](round-5-fixes-evidence/after-first-token-barrier.txt), [killed](round-5-fixes-evidence/after-first-token-killed.txt), [resumed](round-5-fixes-evidence/after-first-token-resumed.txt), [released](round-5-fixes-evidence/after-first-token-released.txt). The launcher itself also [holds](round-5-fixes-evidence/after-launcher-first-token.txt), [resumes retained state](round-5-fixes-evidence/after-launcher-resumed.txt) and [completes after release](round-5-fixes-evidence/after-launcher-released.txt), with exactly one completed work row. |
| 14 | **Reproduced:** PRD panicked, Tune errored and the short Readback example could not validate its invented extra passages. PRD now reads the inline schema when the wire format is omitted; Tune tracks the supplied prompt rather than requiring PROMPT. Readback keeps only actual spec passages. Seven-member coverage also exposed/fixed omitted member contracts, a numeric model-ID assumption in Forecast, and Trace dispatch/source-text handling. | Eighteen separate CLI `help_example_*` tests read each actual mode's help command, feed it through a real seven-member room, continue human/pick stages and assert terminal success with zero failed work. This includes PRD/Tune/Readback/Forecast/Trace/Census, not copied fixture recipes. | [PRD before](round-5-fixes-evidence/before-prd.txt) → [after](round-5-fixes-evidence/after-prd-help-example.txt); [Tune before](round-5-fixes-evidence/before-tune.txt) → [after](round-5-fixes-evidence/after-tune-help-example.txt); [Readback before](round-5-fixes-evidence/before-readback.txt) → [after](round-5-fixes-evidence/after-readback-help-example.txt). The base fixture panic log is retained separately in the validation record. |
| 15 | **Reproduced:** doctor reached the fixture but key validity returned HTTP 404. `/api/v1/key` now returns synthetic metadata for happy and HTTP 401 for auth-401. The real `doctor --online` route reports PASS offline. This makes no claim about real key validation/billing. | CLI fixture `doctor_checks_fixture_key_validity_and_rejected_keys`, plus real CLI before/after checks. | [Before, 404/exit 1](round-5-fixes-evidence/before-doctor-80.txt) → [after, PASS/exit 0](round-5-fixes-evidence/after-doctor-80.txt) |

## Outside-part notes and remaining limits

- **Find: PRD panic, Tune failure, missing Perplexity Census contribution.** All reproduced in the base fixture. Fixed in the fixture under finding 14. [Census before](round-5-fixes-evidence/before-census-outside.txt) shows the failed Perplexity contribution; [after](round-5-fixes-evidence/after-census-help-example.txt) and the seven-member help-example test complete with no failed work. Product degraded-contribution reporting was already truthful and was left intact.
- **Find: short Readback example vs the longer fixture recipe.** Reproduced and fixed by respecting the actual spec passages; covered by the shipped-example test and after capture.
- **Recover: no additional outside finding.** Its missing deterministic post-token fixture was addressed as finding 13. The after evidence establishes a visible content delta before SIGKILL, rather than only a pre-token thinking state. A visible/flushed token is not a claim that every token was individually committed.
- **Look: twelve-member Crosscheck “Storage operation failed.”** The exact prompt and twelve-member happy fixture completed on this base: [base result](round-5-fixes-evidence/before-crosscheck-twelve.txt), [changed result](round-5-fixes-evidence/after-crosscheck-twelve.txt). Therefore no Crosscheck product code was changed. A separate seven-member attempt and the shipped help example also completed. The original failure is not explained by these successful attempts; if it recurs, the new storage diagnostic retains the underlying cause instead of hiding it.
- **Journey: dark fallback contrast on a white terminal.** Reserved presentation/theme work; left to its assigned branch. No theme/color, banner, failure-card or existing overlay appearance work was duplicated.
- **Unqualified reviewer paths:** native special-key injection discrepancies, macOS/Windows, physical keyboard parity, a blind-user task study, real provider quality/accounting and sustained release performance were not reclassified as product bugs. The new key tests and pane captures establish application routing and terminal cells only.
- All reserved files/topics remain untouched: `event_loop.rs`, `fx/palette.rs`, `composed.rs`; startup/wizard/model picker/catalog; MCP and cost estimates; tournament internals; the `room_adapter.rs` terminal-hangup reader loop. Changes in `room_adapter.rs` are navigation/diagnostic adapters; its existing reader loop was left byte-for-byte intact.
- Drafts retained across session switches are in memory for this app lifetime. This change does not promise unsent-draft persistence after intentional exit or power loss. Provider wait limits are per transport call/attempt, with queue time explicitly included in elapsed display, rather than an invented whole-contest ETA. No new independent 9/10 score is asserted.

## Validation and final handoff

Focused verification covers every numbered finding, the real fixture's 18 shipped
examples with seven members, store rollback/reopen, ordinary presence feedback,
and the three required invariant suites. The full TUI preflight also passed.
Reviewed snapshots changed only the intentional action/close labels and palette
availability/alias inventory. See [validation records](round-5-fixes-evidence/validation.txt).

An initial complete gate on `df58ff1` failed: **2,294 passed, 35 failed,
11 ignored** (Cargo target totals, excluding the nested WAL child summary).
Formatting and Clippy passed. Most failures were workflow deadlines; a session
allocation cleanup assertion also failed and passed sequentially. Two PRD cases
still timed out sequentially while dev3 had load averages around 49–61 on 32
CPUs, with many orphan app processes from another checkout. Their cause is not
proved by the load observation alone. The recheck batch was stopped after those
three cases; no test deadlines or product code were changed in response. See the
[initial gate record](round-5-fixes-evidence/gate-attempt-1.txt).

The final head is committed before running this uninterrupted gate, with
`CARGO_BUILD_JOBS=8` and `RUST_TEST_THREADS=1` to limit test contention.
Final validation uses a separate clone of the pushed head on dev2, which had
20 GiB available memory, load around 5 and no Cargo/rustc processes before
starting. The repository pins Rust 1.99.1 on both machines:

```bash
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Its **exit code, exact pass/ignore/failure totals and gated commit** are reported
in the final handoff with the complete gate log. They are not inferred from the
focused runs above. No implementation or tracked evidence is changed after that
final gate. The handoff also records push and worktree `cargo clean` completion.

[Files touched](round-5-fixes-evidence/files-touched.txt) lists source, tests,
documentation and evidence paths. User-visible behavior is documented in README
and the detailed Unreleased changelog. The wiki was updated, linted and pushed
separately, without touching another worker's untracked wiki page.
