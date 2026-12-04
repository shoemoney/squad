# Plain mode r2 acceptance

The interactive plain lane targets the first release after 1.0. This branch is
`feat/v1.0.x-plain-interactive-r2`; the original lane and release branch are not
updated. The independent review on `origin/docs/plain-mode-review` recorded 24
passes and 11 failures at `fb8c4763`. Its ranked F1–F11 findings are separate
from the eleven failed journey rows.

## Before and after

The after column is filled only from executed offline checks. Test names below
are unique prefixes in `crates/squad-cli/tests/plain_interactive.rs` unless a
pipe or terminal suite is named. Grouped mode journeys inspect saved content.

| # | Independent journey | Before | After | Automated proof |
|---|---|---|---|---|
| 1 | No key, Enter leaves setup | PASS | Pending execution | `r2_no_key_enter` |
| 2 | First run with fixture key | PASS | Pending execution | `first_run_hides_key` |
| 3 | Free setup | FAIL | Pending execution | `r2_free_setup_defaults` |
| 4 | Paid setup | FAIL | Pending execution | `r2_paid_setup_retains` |
| 5 | Enter-only Tournament → Blow it up → Patch → Negative Nancy → PRD | PASS | Pending execution | `guided_chain_enter_only` |
| 6 | Forge | PASS | Pending execution | `twelve_modes (Forge)` |
| 7 | Tune | PASS | Pending execution | `twelve_modes (Tune)` |
| 8 | Forecast | PASS | Pending execution | `twelve_modes (Forecast)` |
| 9 | Decide | PASS | Pending execution | `twelve_modes (Decide)` |
| 10 | Negotiate | PASS | Pending execution | `twelve_modes (Negotiate)` |
| 11 | Readback, human continuation | PASS | Pending execution | `human_pause (Readback)` |
| 12 | Debug, explicit human answer | PASS | Pending execution | `human_pause (Debug)` |
| 13 | Trace | PASS | Pending execution | `twelve_modes (Trace)` |
| 14 | Rank | PASS | Pending execution | `twelve_modes (Rank)` |
| 15 | Debate, answer-pair selection | PASS | Pending execution | `human_pause (Debate)` |
| 16 | Grill, lead selection | PASS | Pending execution | `twelve_modes (Grill)` |
| 17 | Census, human continuation | PASS | Pending execution | `human_pause (Census)` |
| 18 | Crosscheck | PASS | Pending execution | `twelve_modes (Crosscheck)` |
| 19 | Survey | PASS | Pending execution | `twelve_modes (Survey)` |
| 20 | Probe | PASS | Pending execution | `twelve_modes (Probe)` |
| 21 | Budget refusal | PASS | Pending execution | `r2_enter_at_budget_refusal; help_budget_refusal; startup_budget_refusal` |
| 22 | Failed member and recovery | PASS | Pending execution | `member_failure_keeps_results` |
| 23 | Ctrl+C mid-run, then resume | PASS | Pending execution | `r2_slow_survey_interrupt` |
| 24 | List and resume sessions | PASS | Pending execution | `startup_failure; guided_chain resume; pipes` |
| 25 | Long result: more, section skip, done | FAIL | Pending execution | `large_result_pages; document unit test` |
| 26 | Cancel at prompt families | FAIL | Pending execution | `r2_back_returns_one_step; setup_back; material_back` |
| 27 | Invalid-input matrix | FAIL | Pending execution | `r2_invalid_menu_matrix; invalid_debug_answers; text_answers; long_lines` |
| 28 | Plain pipes, with and without --plain | PASS | Pending execution | `plain_pipes_r2 (all pipe journeys)` |
| 29 | Full-screen guided-chain parity | FAIL | Pending execution | `guided_chain; selected_participants; just_chat; terminal guided PTYs` |
| 30 | Full-screen setup parity | FAIL | Pending execution | `r2_free_setup_defaults; r2_paid_setup_retains; terminal setup PTYs` |
| 31 | Full-screen Debug parity | FAIL | Pending execution | `r2_back_returns_one_step; invalid_debug_answers; stop_during_progress` |
| 32 | Ordinary chat | FAIL | Pending execution | `just_chat_sends_addressed` |
| 33 | Very long input and recovery | FAIL | Pending execution | `long_lines_and_file_tasks (4×12)` |
| 34 | Pasted task plus blank line | FAIL | Pending execution | `pasted_task_lines; typeahead_during_progress` |
| 35 | Direct PRD on human-steps fixture | PASS | Pending execution | `r2_direct_prd_human_steps` |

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

Pending. Commands clear NO_COLOR, COLORTERM, SQUAD_THEME and COLORFGBG except
where an existing scenario explicitly tests those settings. Builds are serial
with CARGO_BUILD_JOBS=4 and one owned target directory.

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
failed 37 installer-unit cases, one stock-machine case and one published-version-message case before their intended
assertions. Production `install.sh` remains byte-for-byte equal to the release
trunk. The three test fixtures now redirect only that loader glob to their own
temporary library directory, leaving the detection logic intact. A new explicit
filesystem-loader rejection case passes, and the seeded missing-tool stock test
still fails as required. No existing assertion or timeout was removed.
