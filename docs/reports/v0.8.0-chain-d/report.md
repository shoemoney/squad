# v0.8.0 guided chain D

Branch: `fix/v0.8.0-chain-d`, based on `origin/integration/v0.8.0-rc1`. Source commits: `72aaa01e`, `eee222b7`, `bbfab301`, `5af2317f`, `3e20d834`. Final source head: `3e20d834f270067fcefa3143f75730bb0e060499`; task base: `b61e2ddec410dc8cdc97d1153d0424d70cb2bcc2`. Host: dev3. All answers, ballots, reports and prices in these captures are synthetic offline fixtures. Run 09's private prompt and model plans were not copied into this repository. No real provider calls were made.

| Item | Result | 80×24 evidence |
| --- | --- | --- |
| 1. Chain defaults | One ordered table owns the breadcrumb position and next action. Tournament → Blow it up; attack with open findings → Patch, otherwise Nancy; Patch → Nancy; Nancy → PRD; saved PRD → Read the PRD; reader Enter → room. Completed stages are not preselected again; failure/recovery still selects Retry or the required repair. | [Tournament](captures/enter-02-tournament.png), [attack](captures/enter-03-attack.png), [Patch](captures/enter-04-patch.png), [Nancy](captures/enter-05-nancy.png), [saved PRD](captures/enter-06-prd.png), [reader](captures/enter-07-reader.png), [left](captures/enter-08-left.png) |
| 2. Internal data | Rejected Nancy ballots show “Ultra's critique was off-task and was not counted”; F7 retains the original object. Compact structured replies show their status while streaming and after completion; F7 shows their original bodies. Live widget identifiers and Tune candidate IDs stay out of the compact transcript. Earlier-result export hints point to F7; its exact, executable export command remains in details. Census estimate labels use ordinary words. | [Nancy ballot](captures/08-nancy-rejected-ballot.png), [stream](captures/10-structured-reply-stream.png), [completed reply](captures/11-structured-reply-complete.png), [explicit F7 details](captures/12-structured-reply-details.png), [earlier result](captures/13-earlier-result-compact.png), [exact export in F7](captures/14-earlier-result-details.png) |
| 3. Vector names | The attack report resolves each unchallenged vector against its pooled title, rather than rendering its internal ID as “item”. | [Unchallenged names](captures/09-unchallenged-vector-names.png) |
| 4. Phase notices | Failure notices name the member and committed step. The next step retires the prior failure notice, including after restoring history. Judge fallback has its own notice, names the replacement, explains its unruled findings, wraps instead of clipping, and retires at settlement. | [Tree failure](captures/04-tree-failure.png), [later must-haves](captures/05-must-haves.png), [judge fallback](captures/06-judge-fallback.png) |
| 5. PRD failure | “The models could not agree on shared completion criteria.” The selected Retry and transcript instruction use the result menu, with model-change and leave choices. | [Failed PRD](captures/07-prd-failed.png) |

All linked primary PNGs were opened and visually inspected. PNGs are reproducible rasterizations of the actual 80×24 PTY or Ratatui TestBackend cells; adjacent `.txt` files are the captured cells. `rasterize.py` only draws those recorded cells. It does not synthesize screen content. The Enter-only test types material into the input step; every menu decision uses Enter, including quote confirmation, reading, the guidance-preference offer and return to the room. Ctrl+C is only test teardown after leaving the result.

## Focused verification

| Check | Passed / failed |
| --- | --- |
| Default table: every stage with open and closed findings | 1 / 0 |
| Chain D: rendering, rejected ballot/raw F7 separation, stream/completed reply details, phase settlement/replay, restored-room reset, PRD failure, saved defaults, completed-stage/failure matrix, historical export details | 9 / 0 |
| Now what | 38 / 0 |
| Plan chains | 13 / 0 |
| Terminal states, including every mode and outcome | 30 / 0 |
| help_coverage | 46 / 0 |
| dead_end | 23 / 0 |
| palette_safety | 14 / 0 |
| Nancy view and compact/details locator contract | 3 / 0 |
| Earlier-result/outcome and all-mode F7 capabilities | 19 / 0 |
| Unique completion hints (polish_f) | 4 / 0 |
| Resumed full/short typed chain workflow | 1 / 0 |
| Census TUI | 2 / 0 |
| Census export/workflows | 13 / 0 |
| Vector export | 3 / 0 |
| Enter-only real-binary offline PTY chain | 1 / 0 |
| Every mode's offline fixture transcript after every event: serialized-object markers, UUIDs and camelCase keys | 63 / 0 |

Logs are in [validation](validation/). The historical `before-live-*` logs retain the failing checks that exposed live UUIDs and Census field names; `offline-fixtures.log` is the corrected 63/0 run. Existing tests that required Patch after Nancy/PRD or repeated Patch with open findings now assert the exact requested next action while retaining their provenance, findings, source and follow-up checks. The terminal-state fixture without a saved PRD now asserts Leave, rather than starting another attack. Three Census snapshots were reviewed and updated only for the human estimate labels and resulting wrapping. No test was removed, ignored or relaxed to permit internal data.

## Full gate

The requested combined gate ran once. Formatting and strict workspace/all-target Clippy passed. Cargo reported **2,906 passed / 5 failed / 16 ignored**, across 394 test summaries; command exit **101**. These are raw Cargo-reported counts, including supervised child summaries, not a claim of unique test definitions. [Full log](validation/full-gate.log) · [counts](validation/full-gate-counts.json) · [exit](validation/full-gate.exit).

The combined command began at `bbfab301`, with eight Cargo build jobs, eight test threads, `CARGO_TARGET_DIR=/data/cache/targets/chain-d`, and dev/test debug symbols disabled. Debug assertions stayed enabled. The exact command was:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

| Full-gate failure | Final disposition |
| --- | --- |
| Nancy compact locator expected its internal path to remain in the compact report | Strengthened the contract: expanded evidence retains the complete path; compact report and rendered card contain neither directory nor filename UUIDs. Nancy view: 3/0. |
| Nancy 80×24 snapshot expected the prior locator | Reviewed and updated the 80×24 and 140×42 snapshots for the plain session-folder locator. Other content and assertions remain. Nancy view: 3/0. |
| Resumed chain expected another Patch after Nancy had already run | Assert the exact next step, PRD, while retaining the full typed finding ledger, privacy and saved-source checks. Targeted workflow: 1/0. |
| Completion hint uniqueness found duplicate F7 | Removed the redundant inline F7 from the compact locator. The unchanged uniqueness test passes, polish_f: 4/0. |
| `bass_ackwards_prd_view::view_has_house_dividers_collapsed_trees_last_look_and_saved_path` requires `PRD saved to /private/exports/prd-test.md` | **Still unresolved, unchanged by this branch.** The renderer hides the internal root, while the assertion expects it. The PRD renderer, formatter and test are byte-identical to task base `b61e2ddec410dc8cdc97d1153d0424d70cb2bcc2`. [Comparison proof](validation/unchanged-prd-view.json). No assertion was weakened. |

Final source `3e20d834` passed **201 focused tests / 0 failures / 0 ignored**, formatting and strict workspace/all-target Clippy. This includes the final historical-export hint and restored-room notice corrections, all four owned full-gate failures, the unchanged hint-uniqueness test, the protected help/dead-end/palette suites, and the Enter-only PTY journey. Exact export commands remain available in F7; the prior public export-action checks remain intact. [Correction log](validation/correction-checks.log) · [counts](validation/correction-checks-counts.json) · [exit 0](validation/correction-checks.exit).

The full gate was not repeated. Release verification remains incomplete because the untouched PRD-path assertion still needs resolution in integration.

## Scope and cleanup

Prices/quotes, fail-over, PRD engine fallback, PRD file naming and help-text work remain on their assigned branches. No provider model or live credential was needed. Removed only `/data/cache/targets/chain-d` after checks: **29,285,351,424 bytes (27.3 GiB)**, with zero active owned build/test processes before deletion and no directory remaining afterward. The other worker's cache was untouched. [Cleanup receipt](validation/cleanup.json).

unverified
