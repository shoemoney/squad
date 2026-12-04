# Plain mode r2 acceptance

The interactive plain lane targets the first release after 1.0. This branch is
`feat/v1.0.x-plain-interactive-r2`; the original lane and release branch are not
updated. The independent review on `origin/docs/plain-mode-review` recorded 24
passes and 11 failures at `fb8c4763`. Its ranked F1–F11 findings are separate
from the eleven failed journey rows.

## Method

Validation runs on Linux dev2. The real debug `squad` binary is driven one line
at a time in an 80×24 controlling PTY with TERM=dumb and isolated HOME, working
and data directories. The long-input case also uses 4×12. No NO_COLOR setting
is needed for plain journeys. Setup uses owned writable fixture destinations;
other launches use `--env-file /dev/null`. The six-member offline fixture serves
synthetic models and prices over loopback; setup also exercises the shared
builtin picker catalog. Headless journeys use actual pipes, EOF and both human
and JSON output. The full crate suite separately builds and tests the optimized
binary. No real provider or credential file is used.

The plain suite contains 47 tests: 44 binary journey tests and three shared
fixture unit checks. Three pipe tests cover the four independent dumb-terminal
pairs plus capable-terminal behavior, session operations and fixture sends.
Grouped mode journeys inspect delivered file content as well as notifications.

Rows 29–31 verify common decisions, defaults and information, with the plain
frontend's different flow and unsupported controls explicitly disclosed. They
do not certify identical full-screen interaction or assistive-technology use.

## Before and after

The after column records executed offline checks. Test names below
are test-name filters in `crates/squad-cli/tests/plain_interactive.rs` unless a
pipe or terminal suite is named. Grouped mode journeys inspect saved content.

| # | Independent journey | Before | After | Automated proof |
|---|---|---|---|---|
| 1 | No key, Enter leaves setup | PASS | PASS: Enter exits 0; no key echo or work | `r2_no_key_enter_leaves_setup_without_provider_work` |
| 2 | First run with fixture key | PASS | PASS: private setup and mode choice | `first_run_hides_key_and_saves_free_roster` |
| 3 | Free setup | FAIL | PASS: shared free defaults/judge; unique IDs | `r2_free_setup_defaults_and_judge_match_shared_picker` |
| 4 | Paid setup | FAIL | PASS: prices, eligibility and retained bands | `r2_paid_setup_retains_the_selected_roster_when_opening_room; r2_price_choice_and_roster_survive_back_and_rescan; r2_enter_preserves_each_explicit_paid_price_class` |
| 5 | Enter-only Tournament → Blow it up → Patch → Negative Nancy → PRD | PASS | PASS: five saved stages and PRD | `guided_chain_enter_only_and_resume` |
| 6 | Forge | PASS | PASS: winning fusion saved | `twelve_modes_have_saved_results_without_escape_sequences` |
| 7 | Tune | PASS | PASS: held-out result and winning prompt | `twelve_modes_have_saved_results_without_escape_sequences` |
| 8 | Forecast | PASS | PASS: pooled 55% saved | `twelve_modes_have_saved_results_without_escape_sequences` |
| 9 | Decide | PASS | PASS: winner and caveats saved | `twelve_modes_have_saved_results_without_escape_sequences` |
| 10 | Negotiate | PASS | PASS: hypothetical playbook saved | `twelve_modes_have_saved_results_without_escape_sequences` |
| 11 | Readback, human continuation | PASS | PASS: three unresolved questions retained | `human_pause_and_two_answer_selection_are_line_oriented` |
| 12 | Debug, explicit human answer | PASS | PASS: explicit O1 reaches isolated result | `human_pause_and_two_answer_selection_are_line_oriented` |
| 13 | Trace | PASS | PASS: source/claim ledger saved | `twelve_modes_have_saved_results_without_escape_sequences` |
| 14 | Rank | PASS | PASS: semicolon items and ranking saved | `twelve_modes_have_saved_results_without_escape_sequences` |
| 15 | Debate, answer-pair selection | PASS | PASS: answers precede pair selection; result saved | `human_pause_and_two_answer_selection_are_line_oriented` |
| 16 | Grill, lead selection | PASS | PASS: lead selection and revised plan | `twelve_modes_have_saved_results_without_escape_sequences` |
| 17 | Census, human continuation | PASS | PASS: saved plan through pass 2 | `human_pause_and_two_answer_selection_are_line_oriented` |
| 18 | Crosscheck | PASS | PASS: source and coverage report | `twelve_modes_have_saved_results_without_escape_sequences` |
| 19 | Survey | PASS | PASS: Survey content saved | `twelve_modes_have_saved_results_without_escape_sequences` |
| 20 | Probe | PASS | PASS: decision tree; no checks performed | `twelve_modes_have_saved_results_without_escape_sequences` |
| 21 | Budget refusal | PASS | PASS: one-cent/micro refusal; zero-limit startup | `r2_enter_at_budget_refusal_never_dispatches_or_raises_the_limit; startup_budget_refusal_uses_words_instead_of_json` |
| 22 | Failed member and recovery | PASS | PASS: healthy recovery; reduced participation disclosed | `member_failure_keeps_results_and_offers_recovery` |
| 23 | Ctrl+C mid-run, then resume | PASS | PASS: exit 130; same Survey finishes on resume | `r2_slow_survey_interrupt_resumes_to_complete_content` |
| 24 | List and resume sessions | PASS | PASS: empty/existing list; Enter retains room/history | `r2_session_list_enter_resumes_the_same_room_and_history` |
| 25 | Long result: more, section skip, done | FAIL | PASS: bounded pages, sections, Back and Done | `large_result_pages_are_speakable_and_bounded_before_navigation; tables_are_labelled_and_long_paragraphs_are_bounded (CLI lib)` |
| 26 | Cancel at prompt families | FAIL | PASS: retained drafts/participants; explicit Back routes | `r2_back_returns_one_step_and_human_defaults_name_the_consequence; paid_roster_numbers_and_setup_back_steps_are_unambiguous; material_back_returns_to_the_retained_task` |
| 27 | Invalid-input matrix | FAIL | PASS: invalid menus, answers and keys recover | `r2_invalid_menu_matrix_keeps_choices_defaults_and_exit; invalid_debug_answers_repeat_the_same_question; r2_invalid_key_has_a_safe_named_default_and_enter_leaves` |
| 28 | Plain pipes, with and without --plain | PASS | PASS: exact dumb-terminal pairs and pipe contracts | `plain_pipes_r2 (all three tests)` |
| 29 | Full-screen guided-chain parity | FAIL | SCOPED PASS: shared chain/choices; full UI route disclosed | `guided_chain_enter_only_and_resume; selected_participants_reach_the_engine_without_unselected_models; guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves (terminal PTY)` |
| 30 | Full-screen setup parity | FAIL | SCOPED PASS: shared setup data/defaults; full UI route disclosed | `r2_free_setup_defaults_and_judge_match_shared_picker; r2_paid_setup_retains_the_selected_roster_when_opening_room; fresh_key_only_launch_opens_setup_and_enter_saves_demonstrated_free_roster (terminal PTY)` |
| 31 | Full-screen Debug parity | FAIL | SCOPED PASS: human meanings/controls; full UI route disclosed | `r2_back_returns_one_step_and_human_defaults_name_the_consequence; invalid_debug_answers_repeat_the_same_question; stop_during_progress_keeps_the_plain_session_open` |
| 32 | Ordinary chat | FAIL | PASS: addressed and broadcast replies | `just_chat_sends_addressed_messages_and_prints_replies` |
| 33 | Very long input and recovery | FAIL | PASS: 2048/65538 bytes; recovery; no BEL on Linux | `long_lines_and_file_tasks_do_not_lock_navigation_or_ring_a_bell` |
| 34 | Pasted task plus blank line | FAIL | PASS: paste/typeahead cannot approve later work | `pasted_task_lines_cannot_approve_a_future_quote; typeahead_during_progress_cannot_start_the_next_paid_step` |
| 35 | Direct PRD on human-steps fixture | PASS | PASS: unforced human-steps PRD saved | `r2_direct_prd_human_steps_needs_no_forced_intervention` |

## Merge resolution

Release trunk `c1d41a628` was merged at `1c9814c05`. Four conflicted files:

- `CHANGELOG.md`: retained the trunk release entries, then added a separate
  unreleased section for the first release after 1.0.
- `crates/squad-cli/tests/pty.rs`: retained both sets of test additions,
  including the trunk session lifecycle checks and lane startup/model checks.
  Workspace Clippy exposed duplicate test names after combining the additions;
  the two lane frame-probe copies were given distinct names. No assertion or
  deadline was removed.
- `docs/e2e/features-tui.md`: retained the trunk's expanded coverage mappings.
- `docs/e2e/tui-source-lock.json`: retained trunk baseline, then regenerated
  from the final source tree; no stale evidence is relabelled as a fresh run.

The trunk's bare `--plain` behavior prints headless alternatives before loading
configuration or allocating sessions. That remains the pipe behavior. Interactive
plain mode requires both stdin and stdout to be terminals. Explicit `send`,
`run plan`, `sessions`, `modes` and MCP remain headless.

The shared release ref advanced during validation to `8db7fb8bb`, a single
CI-only commit changing workflow routing, its Python regression test and CI
reports. It was merged without conflicts after the runtime gates. All tested
application and journey source fingerprints remain identical; the new routing
regression passes all four checks. No application behavior or test deadline
changed in this refresh.

## Fixes and constraints

The inherited lane already contains post-review repairs: ordinary chat, recoverable
Debug answer validation, shared setup picker defaults and prices, bounded
noncanonical input, Markdown-to-labelled-record rendering, fresh-input barriers,
participant choices and preliminary answer text, retained Back drafts, verbal
startup refusals, stable result action IDs and explicit human default consequences.
R2 merges those with the release engine, adds a spoken recommended-default
contract and explains the frontend's limits at startup. A failing PTY assertion
also exposed section selection Back leaving the reader. Review found Material
Back skipping Participants and dropping its subset, and manual roster input
bypassing the shared row-eligibility rules and ignoring invalid tokens. These
are covered by additional failing-first journeys before repair.

Plain mode shares decisions and the engine; it does not claim identical screen
flow. It uses a separate quote before a stage and a separate bounded reader.
Full-screen multiline editing, mouse controls, live layout and model-repair
overlays require the full terminal app. Startup states that route, and automation
uses headless commands or MCP. Ctrl+C leaves with a resume command; stop keeps
the room open. These differences are deliberate and are not presented as parity.

No real assistive-technology, macOS terminal-overflow or provider/billing
qualification is established by Linux fixture journeys. Fixture prices are
synthetic. No real provider or credential file is used.

A dedicated `wizard-one-unavailable` offline fixture rejects one free model
with HTTP 404 while its peers and judge remain healthy. Its binary journey
failed against the original manual-selection path (the failed model reached
Save), then exercises the shared eligibility repair. Busy rows are intentionally
selectable under the shared picker rules; they are not mislabelled unavailable.
New artifact assertions use the fixture's consolidated attack finding, rather
than mistaking the earlier raw vector text for the final saved result.

Further failing-first checks found that Back/Retry reset the price choice to
Free and discarded a paid band, generic Back wording obscured quote cancellation
and pauses, invalid human answers omitted the valid outcomes on repetition, and
invalid keys remained hidden Enter defaults. R2 now retains price choices and
recomputes the same paid band against current prices; manual rosters restore by
model identity only while eligible. Explicit class switches route through fresh
scan consent. Defaults name hidden-key reuse or leaving without saving; rejected
keys are cleared. Human corrections repeat the question and outcomes. Back labels
state cancellation, pause and document destinations without promising to undo work.

## Verification ledger

Validated implementation: `919385628701ff753b2b57bd8b9e02064975c9ca`.
The final validation commit adds test coverage and this evidence bundle.

| Check | Observed result |
|---|---|
| `cargo fmt --all --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| Full `squad-cli` and `squad-agents` tests | 1,058 passed; 0 failed; 2 existing manual gates ignored |
| Existing terminal PTYs, including startup/mode selection | 84 passed; 0 failed |
| Terminal inventory tests | 2 passed; 768 rows; 0 gaps |
| Ten runs of the 49-check acceptance suite | 490 passed; 0 failed |
| Ten direct session-picker runs | 10 passed; 0 failed |
| Setup shell gate | 46 installer, 8 stock-machine and 15 demo checks passed |
| Seeded missing-tool negative control | Failed as intended |
| CI-only release refresh | Source fingerprints unchanged; 4 routing checks passed |
| Owned build folder | Removed after checks |

Every current acceptance check ran ten times: the original 49-check suite was
run ten consecutive times, then the added direct session-picker journey was run
ten consecutive times. The final combined suite has 50 tests. The one-cent
budget case and the micro-limit case both refuse provider work after Enter;
zero-limit startup also remains bounded. The two ignored tests are the existing
manual release performance measurement and 30-minute streaming RSS soak.

Commands clear NO_COLOR, COLORTERM, SQUAD_THEME and COLORFGBG except explicit
existing per-case overrides. Builds were serial with CARGO_BUILD_JOBS=4. The
single owned target directory, including debug and release artifacts, was
removed after fingerprinting. Source and final-gate binary hashes, per-run logs,
and exact commands are in [the validation bundle](plain-mode-r2-validation/summary.json).
See [commands](plain-mode-r2-validation/commands.txt) and
[repeat results](plain-mode-r2-validation/repeat-summary.json).

The checks establish Linux fixture behavior. Real screen-reader/braille use,
macOS overflow reproduction, and real provider availability/billing remain
unverified. Full-screen editing and model-repair overlays require the full
terminal interface. Leave with `quit`, then use a capable terminal and
`squad -r <session-id>` without `--plain` or SQUAD_PLAIN to resume there.
Pipes use the headless commands or MCP rather than interactive approval input.

## Failing-first evidence

- Recommended default: `r2_start_prompt_names_recommended_default_and_exit`
  failed on the absent recommended label, before the wording change.
- Reader Back: `large_result_pages_are_speakable_and_bounded_before_navigation`
  failed with “Back left the reader” and a Next step menu.
- Material Back: `material_back_returns_to_the_retained_task` failed waiting
  for Participants while the captured prompt was Task.
- Back destinations and price-choice retention: the added `r2_*` assertions
  failed three cases before the final prompt and setup-state repairs.
- Human answer choices: `invalid_debug_answers_repeat_the_same_question` failed
  when a rejected answer did not repeat the DNS outcomes.
- Rejected key: `r2_invalid_key_has_a_safe_named_default_and_enter_leaves` failed
  while Enter still reused the invalid hidden key.
- Invalid roster token: `paid_roster_numbers_and_setup_back_steps_are_unambiguous`
  failed because `2 nonsense` reached Save.
- Unavailable roster row: `r2_roster_rejects_failed_rows_even_when_another_model_works`
  failed against the original manual-selection path with the dedicated 404
  fixture; the unavailable row reached Save. The repaired source was then restored.

## Defects outside plain mode

The inherited headless help still says plain mode has no interactive menus; this
is the trunk's preserved pipe contract and is now stale when read out of context.
The native full crate gate also exposed the release installer's coinstalled-musl
false positive: dev2's ldd reports glibc 2.43, but a musl development loader
exists under `/lib`, so the unchanged installer rejects the host. This initially
failed 37 installer-unit cases, one stock-machine case and one published-version
message case before their intended assertions. Production `install.sh` remains byte-for-byte equal to the release
trunk. The three test fixtures now redirect only that loader glob to their own
temporary library directory, leaving the detection logic intact. A new explicit
filesystem-loader rejection case passes, and the seeded missing-tool stock test
still fails as required. No existing assertion or timeout was removed.
