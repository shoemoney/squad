# Plain mode r2 acceptance

The interactive plain lane targets the first release after 1.0. This branch is
`feat/v1.0.x-plain-interactive-r2`; the original lane and release branch are not
updated. The independent review on `origin/docs/plain-mode-review` recorded 24
passes and 11 failures at `fb8c4763`. Its ranked F1–F11 findings are separate
from the eleven failed journey rows.

## Independent follow-up review

The source review of `ec97a30ee` on `origin/review/v1.0.0-readthroughs`
found six real defects. Its implementation count was 30 of 35; its test-evidence
count was 29 of 35. Historical green runs below did not establish the missing
conditions. The six repairs are implemented, but this revision is **unverified**. The
coordinator's forty-minute window ended without sixty seconds free of release-lane
lock holders/waiters. No current-source final gate or repeat is claimed.
Intermediate repair runs are not relabelled as final acceptance evidence.

| Finding | Repair and required executable evidence | Current result |
|---|---|---|
| F1: undisclosed paid sends | Numerical bound and remaining budget before configured-room pings, fresh Debate/Grill collection and chat; no generation requests before a numbered approval | UNVERIFIED: final gate deferred |
| F2: explicit Run above the confirmation threshold | Preserve safe Enter behavior while accepting explicit numbered approval of the displayed follow-up quote | UNVERIFIED: final gate deferred |
| F3: invisible edit and judge repairs | Present retained requests in the plain editor; make unavailable judge repair explicit with a working full-interface route | UNVERIFIED: final gate deferred |
| F4: slash commands become chat | Preserve native command syntax and prove local inspection makes zero provider requests | UNVERIFIED: final gate deferred |
| F5: Ctrl+D becomes an invisible byte | Cancel cleanly with both empty and partial input; preserve committed work and restore terminal attributes | UNVERIFIED: final gate deferred |
| F6: text decisions lack numbered options | Numbered recommended default, custom entry, Back and Quit before literal text entry; retain numeric answers | UNVERIFIED: final gate deferred |

The six findings identify real defects, with two narrower qualifications to the
review's suggested reproductions. A judge-only PRD failure normally leaves an
`Unjudged` usable PRD with healthy member trees; it correctly does not advertise
Change the judge as a terminal-failure repair. The positive journey now checks
that state, the saved deployment content and the missing-judge disclosure. A
separate fixture produces a terminal `Failed` PRD, exposes Change the judge,
and reproduces the actual invisible-handoff defect on the old binary.

The reviewer also overstates pre-start editing for the initial local-draft
refusal path: the old binary already retained that draft and exposed its editor.
The first positive retry's refusal came from a paid fixture judge under a zero
daily limit, rather than lost editing state. The corrected fixture makes both
the edited member and judge free; that positive old-binary qualification passed on replay. Native recovery editor handoffs are now adapted as well. The
failed-result Edit regression separately reproduced the real retained-editor
defect before the fix.

The review describes missing price disclosure rather than a demonstrated bypass
of the engine's daily limit; those are distinct guarantees. The earlier scoped
parity labels did not justify advertising repairs the adapter could not display.

## Current validation checkpoint

**Outcome: unverified; no code branch push.** Source and test changes are committed
locally through `bd8670ca2`. The final private build folder is removed after
fingerprinting; logs and the exact missing-command inventory are archived in
[`plain-mode-r2-review-validation/summary.json`](plain-mode-r2-review-validation/summary.json).
The forty-minute permitted-slot window expired with release owners still holding
or waiting for the lock. No subsequent Cargo command started. Missing checks are
current-source formatting, workspace all-target Clippy, the corrected startup
PTY, ten runs of the 67-check acceptance suite, and a fresh complete crate gate
in bounded pieces. These are missing, not passing.


The last completed repaired snapshot passed **62 PTY-side checks and three pipe
checks once**, before the final test-driver and session-scope changes. The current
expected acceptance count is 64 PTY-side checks plus three pipe checks: the two
additional tests cover configured confirmation thresholds below and above the
native two-dollar default. Numeric human-note tests now inspect committed events,
and the Enter-only chain records sent input to reject hidden custom-entry choices.
These final driver versions have not yet been run.

The initial full crate command was **interrupted at the coordinator's request**
to yield dev2 to the 1.0 owners. Its output is partial, not a completed full gate.
It includes 83 passing terminal PTYs and one distinct legacy plain-startup PTY
failure (the nested deadline helper prints that failure twice). The old driver
waited for `Key:`; its correction requires the numbered key decision and Help
repetition without changing the thirty-second deadline. That correction is
unverified. No final repeat run is claimed.

Every subsequent Cargo command takes its own nonblocking shared lock, only after
other lock holders/waiters have been absent for sixty seconds. A command is
bounded below five minutes and followed by release and another quiet interval.
The full crate rerun is split by test binary/name filters. If release-owner
priority prevents a permitted repeat-gate slot for forty minutes, the report
must name the missing pieces rather than mark them passing. No source branch
push is made while the required final gate is missing.

The final price wording also names the existing session/local-day budget scope.
A standalone real-binary startup probe failed first because the earlier bound
did not say which session it covered. This wording change does not alter native
accounting. Its executable rerun is unverified along with the other final checks.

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

The previous acceptance suite contained 47 tests: 44 binary journeys and three
shared fixture checks. This revision adds dedicated price, repair and input
regressions and strengthens saved-content assertions. The final validation
ledger records the executed count. Three pipe tests cover the four independent
dumb-terminal pairs plus capable-terminal behavior, session operations and
fixture sends. Grouped journeys inspect delivered contents and notifications.

Rows 29–31 verify common decisions, defaults and information, with the plain
frontend's different flow and unsupported controls explicitly disclosed. They
do not certify identical full-screen interaction or assistive-technology use.

## Before and after

The after column is reopened for this revision. Earlier runtime results are
retained in the historical validation ledger; the current candidate has not
completed its final gates. The final gate must replace every PENDING entry with
observed evidence. Test names below
are test-name filters in `crates/squad-cli/tests/plain_interactive.rs` unless a
pipe or terminal suite is named. Grouped mode journeys inspect saved content.

| # | Independent journey | Original review | ec97 review: implemented / demonstrated | Current revision | Automated proof |
|---|---|---|---|---|---|
| 1 | No key, Enter leaves setup | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `r2_no_key_enter_leaves_setup_without_provider_work` |
| 2 | First run with fixture key | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `first_run_hides_key_and_saves_free_roster` |
| 3 | Free setup | FAIL | Yes / Yes | UNVERIFIED: final gate deferred | `r2_free_setup_defaults_and_judge_match_shared_picker` |
| 4 | Paid setup | FAIL | Yes / Yes | UNVERIFIED: final gate deferred | `r2_paid_setup_retains_the_selected_roster_when_opening_room; r2_price_choice_and_roster_survive_back_and_rescan; r2_enter_preserves_each_explicit_paid_price_class` |
| 5 | Enter-only Tournament → Blow it up → Patch → Negative Nancy → PRD | PASS | Partial / Partial | UNVERIFIED: final gate deferred | `guided_chain_enter_only_and_resume; resume_after_attack_continues_patch_nancy_and_prd; review_f2_explicit_run_can_approve_above_two_dollars_but_enter_cannot; review_f2_lower_configured_threshold_keeps_enter_safe; review_f2_higher_configured_threshold_allows_enter_within_policy` |
| 6 | Forge | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `twelve_modes_have_saved_results_without_escape_sequences` |
| 7 | Tune | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `twelve_modes_have_saved_results_without_escape_sequences` |
| 8 | Forecast | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `twelve_modes_have_saved_results_without_escape_sequences` |
| 9 | Decide | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `twelve_modes_have_saved_results_without_escape_sequences` |
| 10 | Negotiate | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `twelve_modes_have_saved_results_without_escape_sequences` |
| 11 | Readback, human continuation | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `human_pause_and_two_answer_selection_are_line_oriented` |
| 12 | Debug, explicit human answer | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `human_pause_and_two_answer_selection_are_line_oriented` |
| 13 | Trace | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `twelve_modes_have_saved_results_without_escape_sequences` |
| 14 | Rank | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `twelve_modes_have_saved_results_without_escape_sequences` |
| 15 | Debate, answer-pair selection | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `human_pause_and_two_answer_selection_are_line_oriented; review_f1_debate_collection_requires_price_bearing_approval` |
| 16 | Grill, lead selection | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `twelve_modes_have_saved_results_without_escape_sequences; review_f1_grill_collection_requires_price_bearing_approval` |
| 17 | Census, human continuation | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `human_pause_and_two_answer_selection_are_line_oriented` |
| 18 | Crosscheck | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `twelve_modes_have_saved_results_without_escape_sequences` |
| 19 | Survey | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `twelve_modes_have_saved_results_without_escape_sequences` |
| 20 | Probe | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `twelve_modes_have_saved_results_without_escape_sequences` |
| 21 | Budget refusal | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `r2_enter_at_budget_refusal_never_dispatches_or_raises_the_limit; startup_budget_refusal_uses_words_instead_of_json` |
| 22 | Failed member and recovery | PASS | Partial / Partial | UNVERIFIED: final gate deferred | `member_failure_keeps_results_and_offers_recovery; review_failed_result_edit_retains_the_complete_request_and_retries; review_prestart_edit_retains_the_rejected_request_and_can_retry; review_judge_repair_names_its_limitation_and_a_real_resume_route; review_failed_prd_judge_keeps_healthy_trees_without_a_false_repair_offer` |
| 23 | Ctrl+C mid-run, then resume | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `r2_slow_survey_interrupt_resumes_to_complete_content` |
| 24 | List and resume sessions | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `r2_session_list_enter_resumes_the_same_room_and_history` |
| 25 | Long result: more, section skip, done | FAIL | Yes / Partial | UNVERIFIED: final gate deferred | `large_result_pages_are_speakable_and_bounded_before_navigation; tables_are_labelled_and_long_paragraphs_are_bounded (CLI lib)` |
| 26 | Cancel at prompt families | FAIL | Yes / Yes | UNVERIFIED: final gate deferred | `r2_back_returns_one_step_and_human_defaults_name_the_consequence; review_ctrl_d_cancels_empty_and_partial_questions_without_approval; paid_roster_numbers_and_setup_back_steps_are_unambiguous; material_back_returns_to_the_retained_task` |
| 27 | Invalid-input matrix | FAIL | Yes / Yes | UNVERIFIED: final gate deferred | `r2_invalid_menu_matrix_keeps_choices_defaults_and_exit; invalid_debug_answers_repeat_the_same_question; review_text_decisions_have_numbered_defaults_and_literal_entry; human_text_prompts_accept_numbers_defaults_and_literal_command_words; r2_invalid_key_has_a_safe_named_default_and_enter_leaves` |
| 28 | Plain pipes, with and without --plain | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `plain_pipes_r2 (all three tests)` |
| 29 | Full-screen guided-chain parity | FAIL | Partial / Partial | UNVERIFIED: final gate deferred | `guided_chain_enter_only_and_resume; review_f2_explicit_run_can_approve_above_two_dollars_but_enter_cannot; review_failed_result_edit_retains_the_complete_request_and_retries; selected_participants_reach_the_engine_without_unselected_models; guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves (terminal PTY)` |
| 30 | Full-screen setup parity | FAIL | Yes / Yes | UNVERIFIED: final gate deferred | `r2_free_setup_defaults_and_judge_match_shared_picker; r2_paid_setup_retains_the_selected_roster_when_opening_room; fresh_key_only_launch_opens_setup_and_enter_saves_demonstrated_free_roster (terminal PTY)` |
| 31 | Full-screen Debug parity | FAIL | Partial / Partial | UNVERIFIED: final gate deferred | `r2_back_returns_one_step_and_human_defaults_name_the_consequence; invalid_debug_answers_repeat_the_same_question; review_prestart_edit_retains_the_rejected_request_and_can_retry; review_native_room_commands_are_local_before_unaddressed_chat; stop_during_progress_keeps_the_plain_session_open; review_f1_paused_room_chat_has_a_fresh_bound_before_dispatch` |
| 32 | Ordinary chat | FAIL | Partial / Partial | UNVERIFIED: final gate deferred | `just_chat_sends_addressed_messages_and_prints_replies; review_native_room_commands_are_local_before_unaddressed_chat; review_f1_chat_requires_price_bearing_approval; review_f1_paused_room_chat_has_a_fresh_bound_before_dispatch` |
| 33 | Very long input and recovery | FAIL | Yes / Yes | UNVERIFIED: final gate deferred | `long_lines_and_file_tasks_do_not_lock_navigation_or_ring_a_bell` |
| 34 | Pasted task plus blank line | FAIL | Yes / Yes | UNVERIFIED: final gate deferred | `pasted_task_lines_cannot_approve_a_future_quote; typeahead_during_progress_cannot_start_the_next_paid_step` |
| 35 | Direct PRD on human-steps fixture | PASS | Yes / Yes | UNVERIFIED: final gate deferred | `r2_direct_prd_human_steps_needs_no_forced_intervention` |

## Follow-up repairs and evidence boundaries

Before chat, fresh Debate/Grill preliminary collection, startup model checks or
room chat from a human pause, plain mode displays a numerical upper bound and
the remaining daily budget, then asks for fresh numbered approval. This upper
bound is deliberately the **whole remaining daily cap**, not a model-price or
likely-cost estimate. The prompt says so. Cancel is available; a zero remaining
budget recommends cancellation. Native reservations still refuse work that does
not fit. Every submit/retry path applies this boundary before dispatching these
operations. Dedicated PTYs count provider calls before answering approval.

The follow-up adapter copies the configured confirmation policy and distinguishes
explicit numbered Run from accepting Enter. The expensive-follow-up test checks
the quote's Likely amount, not the larger remaining-budget figure. Its first
baseline used an unknown fixture scenario and was a harness error, not evidence
of the defect. The corrected known fixture reproduces explicit Run returning to
the result without starting the approved attack on the old binary.

Failed-result Edit now enters the retained plain Request flow. The unsupported
judge-only picker remains unavailable: selecting its repair option gives a
concrete full-terminal resume command with the actual session ID, settings file
and data directory, quoted for the shell. Returning to the result preserves the
active members, judge and saved PRD trees; the route starts no provider work.
It does not promise a picker that plain mode cannot display.

Native slash commands retain their syntax instead of becoming broadcast text.
Ctrl+D explicitly cancels empty or unfinished input and restores terminal
attributes. Every text decision now lists a numbered recommendation, custom
entry, Back and Quit before literal entry. Numeric human answers stay literal.
The hidden-key default names leaving or reuse without exposing credentials;
empty paused-room chat explicitly returns to the pause without sending.

The five implementation-partial rows from the independent follow-up review
(5, 22, 29, 31 and 32) remain pending until their new regression and final gates
pass. Reader row 25 was implemented but lacked complete evidence: its stronger
journey checks ten body lines of at most 100 characters, section destination,
identical page content after Back and unchanged saved text. The chain checks five
distinct stage artifacts and their contents, including resume. Failed-member
recovery now retries to a second saved healthy result and retains the first.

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

## Historical verification ledger at ec97a30ee

The following results belong to the previous revision and do not validate the
follow-up repairs. Validated implementation: `919385628701ff753b2b57bd8b9e02064975c9ca`.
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

At the historical revision, every acceptance check ran ten times: the original 49-check suite was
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

## Follow-up failing-first evidence

The old production binary was retained before applying the follow-up repair.
`baseline.log` records genuine failures for chat/startup price disclosure,
failed-result Edit, native commands, Ctrl+D and numbered text decisions. The
corrected collection cases separately reproduced the absent Debate and Grill
price approval; the combined original test stopped at Chat and could not prove
both later cases. `baseline-corrected-review_f2_explicit_run_can_approve_above_two_dollars_but_enter_cannot.log`
records the explicit high-price Run returning to the result without starting the
attack. `baseline-corrected-review_judge_repair_names_its_limitation_and_a_real_resume_route.log`
records a listed judge-repair action returning without its promised route.

Two early failures are not counted as product regressions: the first expensive
follow-up fixture name was unknown, and the first pre-start edit retry used a
paid judge under a zero limit. The latter old-binary run did show the original
draft and editor. The corrected free-judge positive qualification and the
Unjudged-PRD positive case remain subject to the final validation ledger.

## Earlier failing-first evidence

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

The stale headless-help line has been corrected: it now explains that interactive
plain menus require terminal input and output, then lists the headless routes
for redirected streams. Dispatch and pipe non-interactivity remain unchanged.
The earlier native full crate gate exposed the release installer's coinstalled-musl
false positive: dev2's ldd reports glibc 2.43, but a musl development loader
exists under `/lib`, so the unchanged installer rejects the host. This initially
failed 37 installer-unit cases, one stock-machine case and one published-version
message case before their intended assertions. Production `install.sh` remains byte-for-byte equal to the release
trunk. The three test fixtures now redirect only that loader glob to their own
temporary library directory, leaving the detection logic intact. A new explicit
filesystem-loader rejection case passes, and the seeded missing-tool stock test
still fails as required. No existing assertion or timeout was removed.
