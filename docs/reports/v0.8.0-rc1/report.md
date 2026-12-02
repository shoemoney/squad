# v0.8.0 release candidate

Release application source is `0d52c7dfdaa498e599e29ab705d91474dbfed729` on `integration/v0.8.0-rc1`. Final chain-C `b6b2dba2`, chain-D `17ef93ae` and optional polish-G `31c237d7` are included. The superseded final CI exposed two polish-G integration failures, now corrected with 469 passing focused tests. Replacement CI is green on all seven jobs. All 16 final scenario screens and 179 guided captures are verified on the same application binary. No Squad main push, force push or tag is part of this assignment.

## Release checks

| Check | Source | Observed result |
|---|---|---|
| Exact local Cargo gate | `9b8015b5` before optional G | fmt, strict workspace/all-target Clippy and Cargo tests pass: 2,914 distinct / 0 failed / 16 ignored; 2,916 raw passes include two supervised child summaries |
| Setup, real setup-doctor, Homebrew tap, shellcheck | `9b8015b5` | All four exit 0 |
| Optional G focused verification | `fba392fe` | Workspace/all-target strict Clippy and 23 affected targets pass: 539 / 0 / 1 manual benchmark ignored |
| Superseded final branch CI | `fba392fe` | macOS 2,915 passed / 2 failed / 14 skipped; Linux cancelled for the correction |
| Semantic Markdown correction | corrected post-G source | 469 / 0 / 0 across 60 suites; strict workspace/all-target Clippy passes |
| Corrected branch CI | `0d52c7df` | [Run 46900894006](https://github.com/shoemoney/squad/actions/runs/46900894006): all seven jobs green; Linux 2,920 / 0 / 16 skipped, macOS 2,918 / 0 / 14 skipped; documentation tests and all five support jobs passed |
| Native scenarios and guided captures | `0d52c7df`, exact CI-matching binary hash | All 16 scenarios/recordings pass and all final screens visually inspected; 179 guided captures REACHED; offline doctor PASS |

[Complete final CI proof](validation/ci-release-proof.json), [Linux serial log](validation/ci-release-linux.log), [macOS serial log](validation/ci-release-macos.log), [local gate counts](validation/full-gate.json), [raw gate log](validation/full-gate.log), [G focused results](validation/polish-g-focus.json). The exact local command unsets NO_COLOR, COLORTERM, SQUAD_THEME and COLORFGBG, then runs `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` in that order. Final CI supplies the complete proof after optional G, as requested. Its Nextest command is `cargo nextest run --workspace --locked --profile ci`, with RUST_TEST_THREADS=1, NEXTEST_TEST_THREADS=1, CARGO_BUILD_JOBS=4, empty OPENROUTER_API_KEY and Linux timeout multiplier 10. No local post-G full Cargo result is claimed.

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
| event-loop | `a19c5636` | `f536350c` | CHANGELOG retains entries; startup/CLI keep live handoff with buffered backend; colliding raw logs are both preserved under distinct names | Focused TUI and CLI checks passed; details in historical log |
| polish-D | `56bc8c06` | `2a81bafc` | No conflicts; regenerated affected snapshots with no differences | 265 passed |
| README flare | `6b8118d1` | `c67b39db` | Keep reviewed layout; reapply all 13 newer semantic edits across the moved-section conflict | Static release-claim checks passed |
| polish-E, early push | `1f85c55e` | `2573b204` | CHANGELOG retains both polish entries | 118 passed |
| polish-F earlier push | `3feaa55d` | `d0b6c021` | Reader/startup use human locator; canonical paths remain intact; plain and styled report display share width-aware locator | 180/0/0 across 11 focused targets |
| polish-E evidence/locator update | `8a5713a5` | `32456424` | Keep full canonical-path checks and every width/prefix/suffix check at the display helper | 135/0/0 across 9 focused suites |
| chain-B | `78441820` | `a8928f63` | No Git conflicts; focused testing found a path-presentation collision with polish-E, corrected below | 140 passed after correction |
| chain-A, early push | `5f285989` | `2b6ab966` | CHANGELOG retains both chain entries | 80 passed |
| chain-B final update | `ea8ac0c0` | `f81b94ab` | No conflicts; tournament snapshots matched; F6 leaves selection for explicit navigation | 135/0/0 across 8 focused suites |
| chain-A quote/failover/recovery | `8ce583bc` | `49d6e2a3` | CHANGELOG retains all chain entries; exact fixture inventory includes both additions (41 total) | Core/store/TUI (122, 0, 0); final quote/picker focus (89, 0, 0) |
| chain-B hint update | `fb0536a3` | `22c485d8` | No conflicts; resume reminder survives menu rebuilds | 118 passed |

Every passing merge was pushed. [Pinned merge parents](merged-refs.json) record what was included; later remote updates do not change those records. The [historical log](integration-history.md) retains intermediate decisions. No golden snapshot was hand-merged.

The initial optional decision skipped polish-D and event-loop when neither had a published completed green gate. Later explicit steering included polish-D, polish-E, the README layout and two chain branches as they landed. Event-loop met its 2026-12-02 09:29 UTC cutoff: its worker reported a green full gate at 08:40 UTC. Its final report at `12247da0` records the exact gate, 2,817 distinct passes/0 failures/14 ignored on macOS and disk reclamation; that documentation-only refresh is merged. The report conflict retains both integration artifact names and final results. All required chain workers are complete and their final refs are included; v0.9 help-everywhere is excluded. See [remaining merge conditions](remaining-merge-window.json).

| Final branch update | Included head | Conflict resolution |
|---|---|---|
| `fix/v0.8.0-chain-a` | `13fedbfb` | CHANGELOG: preserve all bullets below lead; MCP context fixture: keep separate context/reasoning cases and child-bound ephemeral HTTP port; Offline inventory: retain all 42 scenarios including judge-429; Quote reply: retain scoped loading-menu updates; ignore late canceled replies; Plan-chain harness: explicitly resolve read-only quote; verify request before resolution and no provider work after it |
| `fix/v0.8.0-polish-f` | `21763480` | PTY: retain full free/billed/explicit opt-in assertions; ui.rs: use incoming width-aware scoped completion hints, retaining End back-to-live and exit; help/palette: retain read-only quote assertions; Nancy: exact core-export path retained, human display locator required; polish-D: preserve same-geometry recolour test and clone exact picker state; PRD interim: assert exact stored path and readable human locator; Four verdict snapshots: regenerate from parent baseline and inspect all differences |
| `fix/v0.8.0-chain-c` | `b6b2dba2` | No Git conflicts |
| `fix/v0.8.0-chain-d` | `17ef93ae` | CHANGELOG: retain all chain-C and chain-D bullets below lead |
| `fix/v0.8.0-polish-g` | `31c237d7` | No Git conflicts |

Final polish-F snapshot conflicts were regenerated from the parent baseline and inspected. Its shared footer retains End back to live, scoped export and exit; canonical stored/export paths remain exact while display locators hide cache roots. Explicit Open folder recovery keeps its full requested directory. Two G Nancy snapshots were regenerated after viewing the diff: rendered headings and bullets replace raw Markdown while findings, evidence and controls remain. No snapshot was hand-merged. [Complete merge/conflict ledger](merged-refs.json), [verified final ancestry](final-ancestry.json).

## Requested items 5 to 9

| Item | Result and proof |
|---|---|
| 5: repair defaults and unavailable Retry | Missing judge/context select model repair; rejected keys select Check key. Unchanged Retry is unavailable with its cause and cannot dispatch work. Save recovery requires an actual failed save. Blow it up with findings selects Patch. Covered in now_what, plan_chains and release scenario audit. |
| 6: menus above nine | All shared renderers leave the numeric column blank above nine, align the letter key and never print `-.`. `tenth_and_later_menu_rows_use_aligned_letter_keys_only` passed. |
| 7: provider versus accounting | `accounting_wait_is_only_offered_after_provider_execution_ends` passed, including presence-only provider work; terminal clocks stop. |
| 8: version | All seven workspace packages and lockfile package entries are 0.8.0; internal dependencies match. Candidate prints `squad 0.8.0`; its doctor capture also shows Overall PASS. [Version proof](version-proof.json). |
| 9: release docs | One CHANGELOG 0.8.0 section dated 2026-12-02, lead first; README release overview/roadmap, 0.8.0 install pins, nineteen modes and Ctrl+G. Three start choices, five direct review MCP tools alongside legacy tools, and configurable default-three rounds only for Nancy/Grill among the direct tools are checked. Member fail-over, honest cost preview, readable PRD, live theme preview and included help changes are described. No em dashes or authorship attribution in release prose. |

## Release acceptance and integration fixes

The Enter-only offline PTY test proceeds from the first guided menu to an actual finished `-prd.md`, reads its Markdown requirements, opens it in the reader and returns to the room. It rejects partial/rematch filenames. Every paid pre-quote menu option is checked for numeric catalog-maximum prices; actual material quotes retain likely/maximum amounts. The format-failure fixture requires three executed replacements, including Patch, Nancy revision and PRD finalization, and a saved PRD. The unchanged 44-case onramp target passed. [Acceptance tests](release-acceptance.json); [25-target union focus: 538/0/1](validation/release-union-focus.json).

- Grill recovery preserves timeout cause before generic lease cleanup; the original regression forces that ordering without removing retry, late-response or accounting checks.
- Continue cannot admit while an asynchronous quote is pending. Scoped quote replies cannot reopen cancelled menus. File validation precedes read-only pricing and admission, including stale confirmations.
- Canonical artifact paths survive storage/export. Width-aware UI locators preserve fitting filenames; reader/expanded transcripts render Markdown while retaining severity.
- macOS CI exposed MCP lexical/canonical root alias handling. Both paths are validated; a portable allowed-root symlink regression and credential-directory alias refusal remain. The ANSI fixture controls only physical dimensions and retains exact real writer bytes and one flush per frame.
- TUI PRD failures share the protocol cause formatter. The exact offline fixture inventory includes 44 cases. Earlier failed raw diagnostics remain in validation; they are not passing release evidence.
- CI container setup installs Python for its shell-command parser test. The idle dev2 runner's dead nested Docker daemon was repaired after verifying absent daemons; subsequent Debian/Fedora setup passed. No active Rust runner, host Docker or model service was restarted.

## Post-polish CI correction

The first final macOS job reported 2,915 passes, two failures and 14 skipped. The unchanged debugging differential test exposed a real regression: Markdown conversion retained semantic heading colours but discarded the eliminated-row colour. Report parsing now carries source row styles onto Markdown events before wrapping, retaining colour in prose, inline code and table cells without leaking it onto live hypotheses. Plain Markdown takes the same path without allocating semantic styles. The new 24/80-column regression checks both eliminated and live rows; the original composed differential test remains unchanged.

The diagnostics snapshot diff was inspected at both sizes: complete-row overlay clearing removes only the six leftover roster fragments beside the modal. Diagnostics counters, text and close keys remain. Both snapshots were regenerated, and the existing test additionally requires no roster fragments. No assertion was weakened. The superseded run was cancelled as requested; its [macOS log](validation/ci-release-macos-first.log) and [run state](validation/ci-release-first-run.json) are retained. [Final focused correction proof](validation/polish-g-debug-fix.json) records the affected suites and all snapshot targets before fresh CI.

## Offline scenarios and guided evidence

The complete CI result is green. The driver runs each scenario at 80x24 and 140x42 in a private loopback-only namespace with disposable configuration and synthetic credentials. Binary hashes/source commits must match CI. Large-result validation requires the actual saved report to exceed 74 KiB with zero forfeits, while retaining production entry-size limits. Each final screen is checked for cause, labelled/preselected repair, exit, Save gating and numbering; the auth disabled-Retry detail and attack-to-Patch intermediate default are checked separately.

[All 16 scenario results](validation/scenarios-summary.json), [screen audit](scenarios/audit.json), and [visual inspection](scenarios/visual-inspection.json) pass. Every final PNG was inspected, plus disabled Retry and attack-to-Patch details at both sizes. Both large tournaments saved **75,853 bytes**, with nine accepted 32,700-byte entries and zero forfeits. The final PRD ends in `-prd.md` and preselects Read, even with a finding still open. Material-specific paid preview and approval are captured separately; no generic numeric catalog maximum appears in pre-quote menus.

| Scenario | Size | Headline / cause shown | Preselected | Exit shown |
|---|---|---|---|---|
| [large-74k](scenarios/large-74k-80x24/018-final.png) | 80x24 | PRD saved: design-a-synthetic-b-1-prd.md | Read the PRD | q/Esc back to room; Ctrl+C exit |
| [auth-401](scenarios/auth-401-80x24/008-final.png) | 80x24 | The key was rejected. Check and correct it before retrying. | Check the OpenRouter key | q/Esc back to room; Ctrl+C exit |
| [rate-429](scenarios/rate-429-80x24/006-final.png) | 80x24 | Rate limited (429) | Retry | q/Esc back to room; Ctrl+C exit |
| [timeout-504](scenarios/timeout-504-80x24/006-final.png) | 80x24 | The model timed out (504) | Retry | q/Esc back to room; Ctrl+C exit |
| [context-refused](scenarios/context-refused-80x24/006-final.png) | 80x24 | Request cannot start as configured | Choose different models | Esc cancel; Ctrl+C exit |
| [save-failed](scenarios/save-failed-80x24/006-final.png) | 80x24 | 🏆 Congratulations! Perplexity is your champion.; Permission denied saving | Save what exists | q/Esc back to room; Ctrl+C exit |
| [disconnect-resume](scenarios/disconnect-resume-80x24/007-final.png) | 80x24 | The connection dropped | Retry | q/Esc back to room; Ctrl+C exit |
| [cancelled-contest](scenarios/cancelled-contest-80x24/008-final.png) | 80x24 | tournament · Stopped | Retry | q/Esc back to room; Ctrl+C exit |
| [large-74k](scenarios/large-74k-140x42/018-final.png) | 140x42 | PRD saved: design-a-synthetic-b-1-prd.md | Read the PRD | q/Esc back to room; Ctrl+C exit |
| [auth-401](scenarios/auth-401-140x42/008-final.png) | 140x42 | The key was rejected. Check and correct it before retrying. | Check the OpenRouter key | q/Esc back to room; Ctrl+C exit |
| [rate-429](scenarios/rate-429-140x42/006-final.png) | 140x42 | Rate limited (429) | Retry | q/Esc back to room; Ctrl+C exit |
| [timeout-504](scenarios/timeout-504-140x42/006-final.png) | 140x42 | The model timed out (504) | Retry | q/Esc back to room; Ctrl+C exit |
| [context-refused](scenarios/context-refused-140x42/006-final.png) | 140x42 | Request cannot start as configured | Choose different models | Esc cancel; Ctrl+C exit |
| [save-failed](scenarios/save-failed-140x42/006-final.png) | 140x42 | 🏆 Congratulations! Member1 is your champion.; Permission denied saving | Save what exists | q/Esc back to room; Ctrl+C exit |
| [disconnect-resume](scenarios/disconnect-resume-140x42/007-final.png) | 140x42 | The connection dropped | Retry | q/Esc back to room; Ctrl+C exit |
| [cancelled-contest](scenarios/cancelled-contest-140x42/008-final.png) | 140x42 | tournament · Stopped | Retry | q/Esc back to room; Ctrl+C exit |


The first matrix reached all 16 final screens, but its checker confused the last emitted terminal byte with the end of recording. Quiet final screens can be captured more than one second later. The recorder now writes its actual native pipe EOF time in a separate clock sidecar; no terminal output is invented or edited. Validation requires matching clock origins, monotonic cast/events, every frame and exact recording-lifetime bounds. Negative checks reject after-EOF captures, wrong clock origins and missing PNGs. [Clock regression proof](validation/recording-clock-regression.json). The initial pass is retained under `scenarios-initial-clock-check/` and `validation/scenarios-initial-clock-check/`; its shell-read error followed editing the active launcher. The corrected pass records explicit driver/recorder hashes. Its matrix launcher later ended with SIGTERM (exit 143) during the eleventh case; the signal origin is undetermined. Its owned partial tmux session was closed, and the remaining six cases completed individually in separate process sessions. Every final journey and recording check exits zero; the partial recording remains outside the final evidence folders. These are capture-harness changes after CI; Rust source remains byte-for-byte identical to its green head.

The [guided index](guided/index.md) contains **179 REACHED captures**: both sizes, dark/light/mono, paid approval and cancellation, failure, refusal and save recovery. [Guided proof](validation/guided-proof.json) checks exact source/binary hash, every image/text/ANSI file and cleanup. The run took 330.3 seconds excluding the separate build. An initial pass opened the reader correctly but waited for the obsolete `v/Esc` footer; the helper now requires the actual selected Enter/q return and Esc menu controls. Initial screenshots and failure log remain under `guided-initial-reader-binding/`. Selected start/key/picker/reader, theme and recovery PNGs were inspected. All capture applications used isolated homes and loopback-only network namespaces; synthetic credentials were checked for leakage. The private tmux session is gone, xterm was reaped, and the fixture exited on the requested SIGTERM.

The README now links five current guided/key/picker PNGs and the current index; the old two-model picker image was removed. Its picker caption states the observed seven selected ready models. The [offline doctor PNG](doctor/doctor-pass.png), also copied to `docs/media/doctor-pass.png`, shows version 0.8.0, a synthetic credential placeholder, private writable data and Overall PASS. The caption explicitly says check lines were selected and no online key validation is claimed. `docs/demo.md` records source provenance without relabelling historical GIFs.

## Still open

- Hovering unavailable Retry repeats the word `Unavailable` in the detail line. The key-rejection cause, disabled action and recommended repair remain clear.
- One compact expert tournament frame shows the Patch unavailable hint while Blow it up is selected. Opening `? more` shows the correct labelled list and selected-action description; the subsequent attack succeeds. The original frame is retained in guided evidence. No post-green product change was made for these two copy observations.
- The event-loop worker's 10k-card 33 ms resize goal remains unmet; this union does not claim the benchmark passed. Manual benchmark ignores remain. Live-provider, native macOS visual and screen-reader certification are outside these offline checks.

## Scope and cleanup

The optional polish-D round-two head `9190913f` is excluded because its worker did not report a green full sweep; integrated green `56bc8c06` remains. v0.9 help-everywhere is excluded.

Earlier cleanup reclaimed 274.7 GiB and another 168.7 GiB with helper binaries retained outside Cargo output. Final Cargo clean exited zero, removing **16,269 files / 173.1 GiB**; the dedicated target is absent. [Cleanup and retained executable hashes](validation/final-clean.json). Final binaries remain under `/data/review-kit/bin/` with the CI-matching hashes. No models or unrelated services were stopped. No real provider calls or real keys were used.

[Earlier checkpoint history](checkpoint-history.md) retains superseded validation and diagnostic decisions; [initial integration history](integration-history.md) retains earlier reports. Current release claims are only those in this report and its linked final proof artifacts.

## README flare follow-up validation

The queued flare request is already integrated at merge `c67b39db`, with incoming `6b8118d1` verified as an ancestor. Its opening, two-column navigation, Architecture after installation, six-boundary overview, emoji headings and folds remain. All later README facts remain, including proven/ready models, the one-way schema upgrade, confined MCP paths and secret blocks, TLS guidance and corrupt plan-chain recovery. This follow-up changes only 17 README lines to replace inherited en dashes with ASCII hyphens. No GIF or image path changed.

[Exact README verification](readme-verification/navigation-paths.json): all **26 Where to go targets** resolve to GitHub-rendered headings outside closed folds; all **196 relative link/image references** exist. There are no em or en dashes. All **15 Mermaid blocks** were extracted and successfully rendered with `npx -y @mermaid-js/mermaid-cli@11 -q -p pp.json`, using installed `/usr/bin/google-chrome`, headless new and `--no-sandbox`. [Per-diagram exit results](readme-verification/mermaid-results.json), sources, logs and SVG renders are retained in that folder. Extracted sources exactly match the final README. No check was skipped and the application Rust tree still matches green CI `0d52c7df`.

verified
