# Modes A review

## Shared defects handed off

These files belong to the other workers and were not edited. Capture references below are relative to [the final evidence directory](modes-a-evidence/final/); each `screens.txt` labels the original numbered capture. These defects keep the overall UX review **unverified**, independently of the Rust gate.

| ID | Screen and capture | Cause | Suggested fix |
|---|---|---|---|
| S1 | Forecast, Decide, Negotiate, Forge and Debate result menus; e.g. `forecast-happy-80x24/screens.txt`, `result-menu` | `crates/squad-tui/src/now_what.rs::rebuild_now_what` gives unrelated modes the Tournament → Blow it up → Patch → Nancy → PRD chain and Blow it up default. “0 findings remain” also appears for modes that do not collect findings. | Pick the next useful action by mode. Prefer Read for forecasts, decisions and rehearsal playbooks; label the breadcrumb and result facts for the actual mode. Tournament's attack default and PRD's Read default make sense. |
| S2 | Debate participant pick; `debate-happy-80x24/screens.txt`, `pick-default`, `dismiss-empty-pick` | The shared pending-pick/composer path displays `Select: @member0 @member1` and two markers, but Enter submits an empty choice. Recovery invokes `guided.rs::return_to_guided_admission`, restores the original material and leaves the pending pick underneath. | Give the displayed pair a real selection and submit it on Enter, or explicitly require typing two names. Keep recovery on the pick surface. This review records Enter failing, clears the restored draft and pastes the two displayed eligible names to finish. |
| S3 | Every result reader appendix; e.g. `tournament-happy-80x24/screens.txt`, `read-page` | The shared Markdown reader in `now_what` / `markdown` renders `<details>`, `<summary>`, full contest identifiers and export commands as document text. The saved document's provenance disclosure is not collapsed. | Hide the generated appendix by default or support its disclosure wrapper; expose audit provenance through an explicit details action. |
| S4 | Recovery menus at 80 columns; `tournament-cancel-80x24/screens.txt`, `result-menu`, `resume-session` | Shared `widgets/menu.rs` clips the error instruction to `Try /…` and Retry's cost to `priced when you …`. Other notices use the same clipping path. | Wrap descriptions/instructions and keep the full repair command accessible without truncating its word. |
| S5 | Decide saved document/reader still has `o1`, `o2`, `c1`, `c2`; `decide-happy-80x24/documents/build-or-buy-a-statu-1.md` and `screens.txt`, `read-page` | Shared `squad-core/src/export/result.rs::decide` parses the audit export, so the saved document retains audit identifiers even though the mode's terminal report now uses names. | Build the shareable Decide document from the typed human report API (`export::decide::report_text`) and retain identifiers only in the audit appendix. Preserve lookup by identity even when display names match. |
| S6 | Bare-CR pasted text displays `�` and hides the `--` separator from parsing; `../before/negotiate-happy-80x24.txt`, `material` | The original tmux paste adapter converted LF to CR. Shared `text.rs::normalize_newlines` only normalizes CRLF and retains bare CR, so the parser sees one block and the editor renders replacement glyphs. | Normalize standalone CR in the shared editor. The kit now pastes with `paste-buffer -p -r` to preserve LF. Decide and Negotiate were rerun with actual multiline options/counterpart; their final titles are correct. This handoff concerns CR input, not ordinary LF paste. |
| S7 | Forge settled transcript; `forge-happy-80x24/screens.txt`, `saved` | Shared `widgets/contest_status.rs::terminal_lines` converts `fusion_won` into the fragment “fusion won”. | Use a complete mode-specific explanation; Forge's report already supplies one. |
| S8 | Every `documents/squad-export.md` opens with an HTML metadata comment before its title | Shared `squad-core/src/export/result.rs::export_note` / CLI export path prepends the comment. | Put the title first, then an ordinary explanation that this is the complete audit export. Raw audit JSON belongs in that export, rather than the shareable result. |
| S9 | Help telemetry differs from the visible page; e.g. `decide-happy-80x24/state.jsonl` versus `screens.txt`, `input-help` | `review_state.rs::snapshot` logs `context`, rather than the routed/display topic. It says guided-menus while the page correctly says Decide mode. | Log displayed topic and origin separately. This is a review-tool limitation; the actual input help works. |
| S10 | Running screens show `▶ Wait`; Enter opens “Request cannot start as configured / Enter a message or command.” All 14 supplemental captures in `../wait-enter/<mode>-cancel-<size>/screens.txt`, `wait-default` | Shared `session.rs` prints a selection marker for Wait, while shared composer key handling submits an empty command on Enter. | Bind Enter to keep waiting when that is the selected action and the composer is empty; show that key. Preserve normal typed-message submission. Ctrl+C still cancels from the resulting error surface and the room stays open. |
| S11 | Negotiate guided input, `negotiate-happy-80x24/screens.txt`, `mode-input` / `material` | Shared `guided.rs::input_hint` says “Your goal -- the counterpart's position”, which suggests an inline separator; the parser recognizes `--` on its own line. The mode's F1 example correctly uses separate lines. | Say “Your goal, then a line --, then the counterpart's position”, alongside the existing Ctrl+J newline control. |

Earlier gate observation G1: `squad-cli --test onramp`, `review_cancelled_paid_scan_releases_inflight_holds`, failed at `crates/squad-cli/tests/onramp.rs:832`: no `fixture/member0` ping was observed within the unchanged five-second deadline. The identical compiled test passed alone in 0.25 s; no timeout multiplier or source was changed. The failure is in the shared startup test, outside the mode journeys. Its root cause is not established. Investigate diagnosis startup under parallel load and preserve the cancellation/budget-release assertions. The final full gate passed this onramp test as well; the earlier timeout remains recorded as an unconfirmed timing issue. See the retained gate and recheck logs below.


Gate handoff G2: `squad-tui --test palette`, `palette_draws_only_its_own_rectangle_and_snapshot`, failed at `crates/squad-tui/tests/palette.rs:821`. The only snapshot difference is the shared palette inventory count: expected `1 of 174`, actual `1 of 175`. Palette/controller/snapshot files were not edited by this branch. Audit the extra inventory entry and reconcile the shared snapshot with the intended command set; the existing snapshot was not accepted or weakened. The unchanged isolated recheck also failed with that same count difference.


## Scope and evidence

Seven modes × two terminal sizes × four cases = 56 primary journeys, plus 14 supplemental Enter-on-Wait cancellation probes. Each starts in the guided menu. Enter accepts preselected choices; Debate's broken empty-Enter pick is captured before using the displayed eligible pair. Material is synthetic. No application database is seeded or edited.

Each final journey includes guided input help, participants, work, result/recovery menu, F1 result help, the mode's reference topic through help search, all reader pages to the bottom where a result exists, `/save`, `/export`, idle quit, and a fresh-process `-r` resume. Resume waits for new telemetry and preserves the same session. Early cancellation has no final result. In six modes Read is absent and `/save` honestly refuses; Negotiate retains a labelled partial preparation document that Read and `/save` can open. `/export` retains every stopped run.

The rate case targets only `fixture/member0` with HTTP 429 through the applicable retry budget. The format case targets that same member: Tournament and Debate have free-prose members, so they receive malformed SSE JSON; the other five receive valid SSE with invalid structured content, exercising repair and skip paths. The cancel case delays the first provider phase, sends Ctrl+C after `contest.running`, and verifies inactive stopped state plus the room's recovery menu before quitting and resuming. This does not claim cancellation coverage of every later engine phase.

Every numbered input/observed transition is in `screens.txt`. `pty-frames.txt.gz` adds a full text replay for every changed PTY output event, including frames between polling samples; `segment-*.cast.gz` retains the original segmented recordings. This is terminal-text review, not pixel or physical-latency certification. `events.jsonl` records keys/captures; `state.jsonl` records structural states. `summary.json` includes provider statuses, saved-file titles/sizes, fresh resume state, terminal contest state and grouped work outcomes. `documents/` retains the actual written Markdown. No credential environment, provider export log or session database is committed.

The clean app environment uses a private HOME, `--env-file /dev/null`, and the kit's synthetic loopback provider. All app/provider processes run in a private network namespace with only loopback enabled. Three independent journeys run concurrently; builds remain serial with `CARGO_BUILD_JOBS=8` and the assigned target directory. The candidate is built with `squad-tui/review-state`.

Source commit recorded by the final runner: `8c639dc3d19402e09662dbad2742032a6e21a6dc`. Binary SHA-256: `8721b4cc62ada9a4e768ba7c052ddfb6c15be4fa257561b0a7611f6e3cb48228`; provider SHA-256: `50208ef21dfd2cf64fa77453dce14d7310940d15c7212277043be2e6d0d6d491`.

Negotiate override: source `64298494` (full pin in the manifests). Decide's final compatibility override: source `8e4ff4b66f687daca84764f0745ff708fea53e87`, binary SHA-256 `048ca72e751701888cbb603703e5038f4c0f23b5fd06dfa97632e4739f0a7761`. Both primary and supplemental manifests record these overrides. Decide and Negotiate use corrected LF input; the Negotiate pin includes N2, and the final Decide pin preserves legacy presentation contracts.

## tournament

Readable entrant prose replaces test sentinels in the review adapter (F1). No mode-engine defect found in these paths.

Handed off: S10; S3, S4, S8, S9.

| Journey | 80×24 | 120×36 | Contract result |
|---|---|---|---|
| happy | [PASS: COMPLETE](modes-a-evidence/final/tournament-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/tournament-happy-120x36/screens.txt) | PASS execution; FAIL shared UX |
| rate | [PASS: COMPLETE](modes-a-evidence/final/tournament-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/tournament-rate-120x36/screens.txt) | PASS execution; FAIL shared UX |
| format | [PASS: COMPLETE](modes-a-evidence/final/tournament-format-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/tournament-format-120x36/screens.txt) | PASS execution; FAIL shared UX |
| cancel | [PASS: STOPPED](modes-a-evidence/final/tournament-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-a-evidence/final/tournament-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX |

PASS execution means the expected terminal state, file behavior and fresh resume were reached. It does not waive the shared presentation defects.

## forge

Readable fixture prose (F1). No mode-engine defect found in these paths.

Handed off: S10; S1, S3, S4, S8, S9; S7.

| Journey | 80×24 | 120×36 | Contract result |
|---|---|---|---|
| happy | [PASS: COMPLETE](modes-a-evidence/final/forge-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/forge-happy-120x36/screens.txt) | PASS execution; FAIL shared UX |
| rate | [PASS: COMPLETE](modes-a-evidence/final/forge-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/forge-rate-120x36/screens.txt) | PASS execution; FAIL shared UX |
| format | [PASS: COMPLETE](modes-a-evidence/final/forge-format-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/forge-format-120x36/screens.txt) | PASS execution; FAIL shared UX |
| cancel | [PASS: STOPPED](modes-a-evidence/final/forge-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-a-evidence/final/forge-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX |

PASS execution means the expected terminal state, file behavior and fresh resume were reached. It does not waive the shared presentation defects.

## debate

Readable opening/turn/score prose (F1); the driver follows the displayed eligible pair after a member fails. No mode-engine defect found in these paths.

Handed off: S10; S1, S3, S4, S8, S9; S2.

| Journey | 80×24 | 120×36 | Contract result |
|---|---|---|---|
| happy | [PASS: COMPLETED](modes-a-evidence/final/debate-happy-80x24/screens.txt) | [PASS: COMPLETED](modes-a-evidence/final/debate-happy-120x36/screens.txt) | PASS execution; FAIL shared UX |
| rate | [PASS: COMPLETED](modes-a-evidence/final/debate-rate-80x24/screens.txt) | [PASS: COMPLETED](modes-a-evidence/final/debate-rate-120x36/screens.txt) | PASS execution; FAIL shared UX |
| format | [PASS: COMPLETED](modes-a-evidence/final/debate-format-80x24/screens.txt) | [PASS: COMPLETED](modes-a-evidence/final/debate-format-120x36/screens.txt) | PASS execution; FAIL shared UX |
| cancel | [PASS: STOPPED](modes-a-evidence/final/debate-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-a-evidence/final/debate-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX |

PASS execution means the expected terminal state, file behavior and fresh resume were reached. It does not waive the shared presentation defects.

## decide

D1: terminal reports resolve option and criterion names throughout rankings, score cells, sensitivity rows and dissents. Internal identities still drive arithmetic, including duplicate display names. Existing uppercase section markers and a single title are preserved for legacy views; retained evidence without a label map keeps its recorded identifier. The audit export remains unchanged. Readable fixture prose (F1).

Handed off: S10; S1, S3, S4, S8, S9; S5, S6.

| Journey | 80×24 | 120×36 | Contract result |
|---|---|---|---|
| happy | [PASS: COMPLETE](modes-a-evidence/final/decide-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/decide-happy-120x36/screens.txt) | PASS execution; FAIL shared UX |
| rate | [PASS: COMPLETE](modes-a-evidence/final/decide-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/decide-rate-120x36/screens.txt) | PASS execution; FAIL shared UX |
| format | [PASS: COMPLETE](modes-a-evidence/final/decide-format-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/decide-format-120x36/screens.txt) | PASS execution; FAIL shared UX |
| cancel | [PASS: STOPPED](modes-a-evidence/final/decide-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-a-evidence/final/decide-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX |

PASS execution means the expected terminal state, file behavior and fresh resume were reached. It does not waive the shared presentation defects.

## forecast

Readable fixture prose (F1). No mode-engine defect found in these paths.

Handed off: S10; S1, S3, S4, S8, S9.

| Journey | 80×24 | 120×36 | Contract result |
|---|---|---|---|
| happy | [PASS: COMPLETE](modes-a-evidence/final/forecast-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/forecast-happy-120x36/screens.txt) | PASS execution; FAIL shared UX |
| rate | [PASS: COMPLETE](modes-a-evidence/final/forecast-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/forecast-rate-120x36/screens.txt) | PASS execution; FAIL shared UX |
| format | [PASS: COMPLETE](modes-a-evidence/final/forecast-format-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/forecast-format-120x36/screens.txt) | PASS execution; FAIL shared UX |
| cancel | [PASS: STOPPED](modes-a-evidence/final/forecast-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-a-evidence/final/forecast-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX |

PASS execution means the expected terminal state, file behavior and fresh resume were reached. It does not waive the shared presentation defects.

## bass_ackwards_prd

Readable fixture prose (F1). Existing offline contracts reach the complete PRD; no missing completion fixture or engine defect found in these paths.

Handed off: S10; S3, S4, S8, S9.

| Journey | 80×24 | 120×36 | Contract result |
|---|---|---|---|
| happy | [PASS: COMPLETE](modes-a-evidence/final/bass_ackwards_prd-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/bass_ackwards_prd-happy-120x36/screens.txt) | PASS execution; FAIL shared UX |
| rate | [PASS: COMPLETE](modes-a-evidence/final/bass_ackwards_prd-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/bass_ackwards_prd-rate-120x36/screens.txt) | PASS execution; FAIL shared UX |
| format | [PASS: COMPLETE](modes-a-evidence/final/bass_ackwards_prd-format-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/bass_ackwards_prd-format-120x36/screens.txt) | PASS execution; FAIL shared UX |
| cancel | [PASS: STOPPED](modes-a-evidence/final/bass_ackwards_prd-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-a-evidence/final/bass_ackwards_prd-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX |

PASS execution means the expected terminal state, file behavior and fresh resume were reached. It does not waive the shared presentation defects.

## negotiate

N1: human report sections and rehearsal exchanges render as document prose rather than JSON fences; full audit artifacts remain intact. The table outcome label says “no deal”. N2: stopped tables without an outcome say “unfinished”, and the displayed counts include those tables rather than leaving them pending. Readable strategy, reservation and dialogue fixture prose replaces test sentinels (F1).

Handed off: S10, S11; S1, S3, S4, S8, S9; S6.

| Journey | 80×24 | 120×36 | Contract result |
|---|---|---|---|
| happy | [PASS: COMPLETE](modes-a-evidence/final/negotiate-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/negotiate-happy-120x36/screens.txt) | PASS execution; FAIL shared UX |
| rate | [PASS: COMPLETE](modes-a-evidence/final/negotiate-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/negotiate-rate-120x36/screens.txt) | PASS execution; FAIL shared UX |
| format | [PASS: COMPLETE](modes-a-evidence/final/negotiate-format-80x24/screens.txt) | [PASS: COMPLETE](modes-a-evidence/final/negotiate-format-120x36/screens.txt) | PASS execution; FAIL shared UX |
| cancel | [PASS: STOPPED](modes-a-evidence/final/negotiate-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-a-evidence/final/negotiate-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX |

PASS execution means the expected terminal state, file behavior and fresh resume were reached. It does not waive the shared presentation defects.

Evidence validation: 56/56 primary and 14/14 supplemental journeys completed, with fresh resumed state and inactive terminal contests. The primary matrix contains 42 complete results and 14 stopped runs, 44 readable full/partial results and 144 written documents. The supplemental probes retain 16 written documents. There are 3,639 primary and 676 supplemental numbered captures, plus 5,426 and 936 changed-screen PTY frames respectively. Both frame scans found zero raw JSON, fixture sentinels or raw Markdown headings/fences. Literal reader disclosure HTML and IDs remain S3. See [validation.txt](modes-a-evidence/validation.txt).

## Fix tests and gate

- D1: `terminal_report_names_options_and_criteria_in_every_comparison` checks human comparisons, duplicate-name arithmetic and missing legacy labels; existing raw-export assertions remain intact. The existing TUI tests `leftover_decide_report_has_one_title` and `decide_report_does_not_repeat_the_matrix_and_winner` retain their original assertions.
- N1: `human_report_renders_maps_packages_and_exchanges_as_document_prose` checks retained evidence and no JSON fences/internal outcome token; `partial_stopped_export_keeps_committed_transcripts` still checks literal audit JSON.
- N2: `stopped_tables_are_unfinished_with_matching_counts` checks that stopped role draws have no pending tables, matching unfinished counts and the no-rehearsal caveat.
- F1: three Python tests check readable plain prose, preservation of structured keys/references/scalars and unchanged unrelated quotations. The fixture CLI's exact scenario-list assertion was updated with the already-existing scenarios; it was not weakened.
- Focused export tests: all 6 passed after the final correction. The two unchanged TUI compatibility suites passed all 55 tests. Decide/Negotiate workflow tests: 20 passed. Review-kit utility tests: 10 passed. Prose fixture tests: 3 passed.

Full gate result: **FAIL (exit 101)**. Format and Clippy passed. Across 397 completed test targets, 3039 tests passed, 1 failed and 16 remained ignored by their existing definitions. Failed tests: `palette_draws_only_its_own_rectangle_and_snapshot`. An earlier run was interrupted after N2 was found. The next complete run caught two Decide legacy-presentation regressions as well as the shared G1/G2 failures. The mode renderer was corrected, and the existing compatibility assertions were retained unchanged; the final gate was run again after that correction. Earlier logs are retained separately.

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The assigned `CARGO_TARGET_DIR=/data/cache/targets/modes-a` and `CARGO_BUILD_JOBS=8` are set around that exact command. The assigned target directory was removed after the completed gate and review. [Gate metadata](modes-a-evidence/validation/gate-final.json) and the [complete compressed log](modes-a-evidence/validation/gate-final.log.gz) retain the result; earlier and isolated recheck logs are in the same directory.

## Reproduce

Build the CLI and provider once with the review-state feature, then run the mode driver inside the kit's loopback-only namespace. Use absolute paths for `--binary`, `--provider` and a new `--output` directory:

```sh
sudo -n unshare --net -- bash -c '
  ip link set lo up
  exec setpriv --reuid="$1" --regid="$2" --init-groups python3 scripts/review-kit/v2/modes_a.py --binary "$3" --provider "$4" --output "$5" --workers 3
' modes-a "$(id -u)" "$(id -g)" /path/to/squad /path/to/mock_openrouter /new/run/directory
python3 scripts/review-kit/v2/pack_modes_a.py /new/run/directory /new/evidence/directory
```

`pack_modes_a.py` requires the system `pyte` module. The original healthy captures in `modes-a-evidence/before/` show the defects before these fixes; their premature resume samples are excluded from resume proof, and their CR-converted multiline samples are excluded from explicit-options/counterpart proof. The table counts the 56 primary journeys. The 14 supplemental Wait probes independently verify the shared empty-Enter defect. Decide and Negotiate journeys were rerun after preserving LF; Negotiate also includes N2. Manifest overrides identify those runs. The earlier Negotiate stop documents are retained in `modes-a-evidence/before-negotiate-stop/`.

unverified
