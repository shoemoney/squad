# Blind terminal review C: fixes and lane handoff

Starting commit: `27ff83336009aaf4f51fd0df78f2e5a6be8eebb5`. After fetching refs,
`origin/release-1.0.0` still pointed at that commit. Branch:
`fix/v1.0.0-tui-blind-c`. The compact Start footer mentioned in the task was not
on this starting trunk; its file, `guided.rs`, belongs to the integration lane.

Read the review using `git show origin/review/v1.0.0-tui-blind-c:docs/reports/tui-blind-c/review.md`.
Inspected all captures cited by F1–F11, including the terminal's Unicode probe.
The review's synthetic provider answers are not evidence about real billing or
model quality. No real key or user credential file was read. Tests used isolated
synthetic fixtures, and no real provider was used.

The complete file lists from the required three-dot diffs are in
[lane-ownership.json](lane-ownership.json). Files on those lists were left
untouched, including `CHANGELOG.md` and the generated inventory files. This
restriction prevents completing several findings in this lane. Exact follow-up
changes are below; these findings must not be marked resolved by merging this
branch alone.

## Findings, in requested priority order

### F2 — wrong help and stale details: confirmed; needs integration/live-modes lanes

The source reproduces the routing mistake: `App::help_context()` returns
`GuidedMenus` before checking `session_picker` or `search_open`, and
`help::surface_context()` does not recover those overlays. F7 can open retained
saved material instead of binding to the newly advertised failure. The observed
behavior remains on this branch. No fix commit for this finding.

Required changes in lane-owned `app.rs` and `help/mod.rs`: select help using the
same overlay ordering as rendering; Sessions, rename, deletion and search must
win over the underlying guided task. Name rename and deletion explicitly and
show only their available keys. Do not append underlying result-menu actions to
these help topics. Preserve editor contents, selection and search position on
F1/Esc. Bind each advertised details action to its error's `related_event_id` or
`work_id`, and resolve that identity before any generic saved-material fallback.
Clear that binding when its notice is dismissed.

Required tests: F1 from each overlay above Start and above a mode, and two
successive failures with unrelated saved material present; F7 must show the
latest advertised event, including its work identity. Test 80×24 and 120×36.
Captures checked: 75/76, 82/83, 129/130, 115/116. This lane did not rerun the
provider-error PTY journey; confirmation there is from the captures and source.

### F3 — repair choices and accounting: confirmed; partially addressed

The parser's exact `DebatersRequired` diagnostic tells a person using bare
`$debate` with a three-member team to add members. Commit `b5e4136` changes it to
name exactly two existing members, adding a second only when the room has fewer
than two. `parser::parser_tests::debate_repair_fits_one_two_and_three_selected_members`
checks the bare command with one/two/three configured members and verifies that
two named speakers work. It failed on the old diagnostic. The full protocol
crate suite passes. Files: parser `errors.rs`, `parser_tests.rs`,
`validation_strings.json`, `examples.json`, and the `all_examples` snapshot;
only the diagnostic text changes in the snapshot/corpus. The remaining
interactive repair and accounting work needs live-modes and
integration files. The ordinary-failure recipe is still in
`session.rs::provider_recovery_hint` and `help/mod.rs`; work-scoped errors are
explicitly excluded by `recovery::decision`.

Required coordinated change: a failed ordinary reply must open an explicit
failure choice surface keyed to that work ID. Offer Retry, Change key, Choose
another model and Leave. Select Change key for a confirmed 401 and Retry for a
retryable 500; write “recommended” beside that selection. Esc chooses Leave.
Disable retry when the work is not eligible. Reuse the existing retry request
and ordinary cost admission; never dispatch from opening the menu. For a debate
count refusal, offer a participant picker requiring exactly two existing
members, adding a second only when there is only one available.

The CLI adapter/store projection must supply the attempt's known charges,
unresolved receipts/holds and durable input/partial-output state. Display
“charged: unknown” when the ledger cannot establish an amount, and say explicitly
which input/output was saved. Do not derive the failed attempt's bill by
subtracting room totals or assume that 401/500 means $0. A provider status alone
cannot establish that. Changes to `adapter.rs`, provider error production and
the top-level app dispatch belong to live-modes/integration.

Required remaining tests: zero-charge receipt, nonzero failed receipt,
unresolved receipt, retained partial reply and absent partial reply; 401 and 500
choice dispatch and Esc; the next attempt still passes through the limit guard.
Captures checked: 99, 101, 115, 119. No live invoice claim is made.

### F6 — sole-session deletion: confirmed; needs integration lifecycle change

`session_picker.rs` refuses deleting the open row and offers no New destination.
The dead end remains. A Start menu in the same room would not create a session
and would not repair this problem. No fix commit for this finding.

Required change: represent session navigation as Existing(id) or New in the
lane-owned App destination field. Add a labelled “Start a new session” choice to
the refusal, with Back selected safely. Extend `SessionNavigation` and the
room-adapter switch loop to allocate/open New using the current roster and budget
configuration, preserving the old room/draft until opening succeeds. On failure,
return to the old picker with the reason. After switching, the old row can use
the existing safe deletion confirmation. No provider work is needed to create
the room. Test one saved row → delete refusal → new session → return to picker
→ delete old row; Back and failed creation retain the original draft.
Captures checked: 129, 133, 134, 138. This lifecycle journey was not rerun here.

### F1 — limit scope: confirmed; docs corrected, app rename needs lanes

`spend_daily` is keyed by day inside each session's `squad.db`.
`accounting::daily` reads that one connection; CLI navigation opens a separate
session directory/database. There is no shared account/day reservation ledger
or atomic cross-session admission. Summing stores before dispatch would race
other sessions and would introduce a new enforcement path. The safe choice is
to call it a session limit. The day is the machine's **local** calendar day
(`chrono::Local`), not UTC.

Commit `50cddf7`: README and pricing docs now say “Session limit”, explain the local-day reset,
keep `SQUAD_DAILY_MAX_USD` as the compatibility setting name, and explicitly deny
an account-wide daily ceiling. App screens still use “daily”; this remains an
open product defect. No reservation/admission code was changed.

Required changes in integration/live-modes `wizard.rs`, CLI `wizard.rs`,
`app.rs`, `ui.rs`, core `router/mod.rs` and shared recovery/admission messages:
replace the user-facing name with “session limit”; at the number's setup control
state “Applies to this session only; resets each local calendar day. New sessions
have separate ledgers.” Retain the environment variable and internal error-code
identifiers for compatibility. Sweep help/README-adjacent setup docs for the same
scope. Keep every above-limit Enter refusal assertion and reservation check.
The CLI regression `sessions::tests::picker_preserves_microdollars_and_separate_session_ledgers`
confirms separate balances in two stores. Remaining tests for the app rename:
both limit setup sizes state scope; Enter on the refusal cannot dispatch above
the limit.
Captures checked: 35, 87, 121, 132, 125–128.

### F7 — sub-cent amounts: headers/Sessions fixed; refusals need live-modes

Confirmed at the start: `widgets/budget.rs::money` truncated all amounts to cents.
The snapshot label in `session.rs` gave the limit only two decimals. The Sessions
list used four decimals (`CLI sessions.rs::Navigation::list`), so individual
microdollars disappeared there too. USD is the unit throughout; precision must preserve a
nonzero ledger amount. The core refusal's leading sentence also rounds to cents
although later diagnostics have six decimals.

Commit `fbe5e82`: the budget widget now prints six decimals for positive sub-cent amounts and
retains ordinary cents for larger amounts. The snapshot label uses that same
formatter, including its limit. Files: TUI `widgets/budget.rs` and `session.rs`.
`blind_c::budget_header_never_turns_recorded_microdollars_into_zero` uses 1, 100,
1200 and 9999 microdollars, checks spent and limit separately, and renders at
widths 80 and 120. It failed before the fix and passes afterward. The CLI
Sessions row in `50cddf7` formats the integer ledger amount directly to six USD
decimals. Its regression `sessions::tests::picker_preserves_microdollars_and_separate_session_ledgers`
creates two real SQLite stores, records one microdollar in one store and checks
that its row says `$0.000001` while the fresh store says `$0.000000`. It failed
before this fix and passed afterward. File: `crates/squad-cli/src/sessions.rs`.
Remaining coordinated work: use microdollar-aware USD
formatting for core refusal's leading amount/limit/remaining values. Those changes need the
live-modes-owned `router/mod.rs`; no guard arithmetic should change. Captures
checked: 102, 128, 121, 126. No real-provider estimate accuracy was tested.

### F4 — completion points “below”: confirmed; needs saved-documents lane

The copied completion summary comes from the result/export content, while the
compact menu prioritizes PRD generation over the hidden Read action for Debate.
PRD already has a direct Read action, but its checks are in the reader, not below
the menu. No fix commit for this finding.

In saved-documents-owned `now_what.rs`/export result summaries, replace the menu
wording with “Choose Read the result to review the result and supporting
evidence” and PRD wording with “Choose Read the PRD to review structure checks”.
Keep “below” only in an actual document where that content follows. Put Read in
the compact menu before generation and select it by default for finished
results. Enter then reads; paid actions still require deliberate selection and
normal approval. Update the lane's completion snapshots at both sizes and test
that default Enter emits no provider request. Captures: 60, 104, 109, 110, 65.

### F5 — reader help: confirmed and fixed

`app.rs::add_recovery_help` prepends the result menu's action inventory to the
reader notice. The help renderer now leads with reader movement, details,
position/end and return controls. The inventory follows local reader help under
“After returning to result options”, explicitly saying those actions require
returning to the menu. Its old claim that all menu keys work directly in the
reader is removed from that view. No action or price approval behavior changes.

Commit: `fbe5e82`. File: `crates/squad-tui/src/widgets/help.rs`. Regression:
`blind_c::reader_controls_precede_menu_only_actions` drives F1 through App and
checks ordering and retained menu documentation at 80×24 and 120×36. The test
failed on the starting implementation and passed after the fix. Captures: 62/63.

### F10 — footers, names and search: confirmed and fixed in available surfaces

Rename and deletion now have their own frame titles/footers. Deletion's safe
default reads “Keep (recommended)”. F8/palette now says “Models: identity and
usage”; `/models` remains the distinct team-selection command. The plural
“Models” prefix preserves discovery by that existing palette query. Help search ranks
exact titles first and title prefixes ahead of body mentions, so `session`
selects Sessions. Exact “Sessions” and “Read the result” already selected the
correct topics on the starting implementation; the review's prefix case was
the reproduced failure, not an exact-title failure.

The full CLI PTY suite caught a regression in the first prefix-ranking change:
`trace` selected “Trace sources” rather than the exact `trace` topic ID.
`widgets/help.rs` now ranks exact IDs ahead of title prefixes, and the same
search regression additionally asserts that `trace` selects `HelpContext::Trace`.
The existing `wizard_paid_scan_needs_consent_and_explicit_free_fallback` PTY
assertion and its 30-second deadline are unchanged. Its failure was diagnosed as
a ranking bug, not treated as a reason to extend the timeout.

Commits: `fbe5e82`, with the exact-ID correction in `50cddf7`. Files:
`session_picker.rs`, `help/bindings.rs`, `widgets/help.rs`, `tests/blind_c.rs`. Regressions:
`session_editor_and_confirmation_have_their_own_footer` (both sizes),
`palette_names_model_details_honestly`, `exact_topic_title_beats_command_mentions`.
All failed before their fixes (the search prefix assertion failed; its exact
title assertions already passed). Recommended labels for other default choices
need their owners' guided/result/setup menu files; do not label an arbitrary
current arrow selection as a recommendation. Captures: 87/88/90, 77/136, 70.

### F9 — setup vocabulary: confirmed; needs live-modes/integration lanes

The strings remain in lane-owned core `ping.rs` and CLI `wizard.rs`. No fix
commit. Replace “Strict ballot JSON and labels passed” with “Passed a short
ranking check; returned a usable vote for each entry”. Replace “full catalog
proof incomplete (contest-chain evidence only)” with “Passed the recorded plan
contest; the full model check has not finished”. Keep the original evidence,
labels and machine statuses in technical details opened with the advertised
details key; make F1 describe the practical limits. Test free and paid model
pickers at both sizes, including the details key and unchanged price/save keys.
Captures checked: 37, 38, 96. The exact strings were confirmed in source; no
model scan was rerun.

### F8 — no-key trial: confirmed; docs corrected, key screen needs integration

There is no installed-app `demo`/`offline` entry. `scripts/demo/prepare-session.sh`
and `prepare.py` drive developer fixtures via Python/tmux and a review-kit
driver; the review itself required fixture catalog workarounds. These are not a
packaged no-key trial for a person with just the binary and README. No new demo
was built. README in `50cddf7` now says there is no offline demo in the installed app yet,
states the $0 free-model first-contest cost, and lists a no-key demo on the
roadmap.

Required addition in lane-owned TUI `wizard.rs` key screen, two wrapped lines:
“Squad compares model answers, has models review them, and saves the result.”
“Your first contest with free models costs $0. An OpenRouter key is required.”
Keep key-save timing/path and recovery keys visible at both sizes. Captures:
01, 140, 39. No copyable no-key launch command is advertised because none is
provided by the installed binary.

### F11 — border glyphs and notices: glyph source confirmed; fallback fixed

Setup's frame and help both use `Theme::overlay`, which selected heavy box
drawing (`┏ ┓ ┗ ┛ ━ ┃`). Sessions uses ordinary lines (`┌ ┐ └ ┘ ─ │`), matching
the review terminal's successful plain-line probe. The shared overlay now uses
ordinary lines while preserving accent/bold styles and padding. This also makes
other users of the shared overlay consistent.

Commit: `fbe5e82`. Files: `theme.rs`, the startup/help/setup/palette snapshots,
the original-theme style contract, and frame-normalization assertions in
`guided_chain_forecast.rs` and `palette.rs`.
Regression: `shared_setup_and_help_frame_uses_supported_plain_lines` checks the
shared setup frame and actual help renderer at both sizes in dark/light/mono. It failed before and
passed after. Only intended border glyphs are accepted in affected snapshots;
theme style contracts keep their original colors/styles. The guided-chain
word-wrapping assertion still checks its complete original sentence, with plain
frame chrome excluded alongside heavy chrome. This Mac run did not reproduce
the physical xterm 407/DejaVu rendering, so that visual compatibility remains
unverified beyond the exact fallback glyph selection and the supplied captures.

Long notices/repeated Esc actions still require lane-owned `ui.rs`: construct a
single action suffix per overlay, reserve its full width first, then fit the
notice at word boundaries (ellipsis after a complete word). Do not append
generic F7/Esc actions already owned by transcript search. Tests must check the
entire surviving exit hint and no duplicate Esc at both sizes. Captures: 140,
112, 29, 127, 115.

## Changelog handoff

`CHANGELOG.md` is reserved by live-modes, free-pass and saved-documents. Add this
under Unreleased when reconciling those lanes:

- Fixed reader help to lead with reading controls, session editor/confirmation
  footers, model-details naming, help title-prefix search, and overlay border
  compatibility. Fixed Debate speaker-count advice and sub-cent amount display.
  Documented the per-session spending scope and lack of a packaged no-key demo.

## Additional observations

Explicitly naming three debate candidates invokes the
existing question-first answer-and-select workflow; this is distinct from the
review's bare `$debate` refusal, and the new protocol test preserves that path.
The Sessions cost reader also currently returns zero on a failed cost query;
damaged-session handling should eventually expose unknown accounting rather
than implying a verified zero. That broader error-state change is not part of
the display-precision fix.

## Validation and remaining work

All tests run with `NO_COLOR`, `COLORTERM`,
`SQUAD_THEME` and `COLORFGBG` unset, and
`CARGO_TARGET_DIR=$HOME/squad-build-internal/tui-blind-c`. Initial internal-disk
availability was 130 GiB. No pre-existing server was stopped and no machine
setting changed.

Before-fix evidence: [reader/help/footers/search/borders](before-help.log),
[sub-cent header](before-header-money.log), [Debate advice](before-debate.log),
[session-row precision](before-sessions-money.log), and
[exact-ID search regression](before-exact-id-search.log). These are failing
state/renderer/ledger tests, not reconstructed terminal screenshots.

Completed commands (counts are also in [validation.json](validation.json)):

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo test -p squad-protocol --no-fail-fast`: 1190 passed, zero failures.
- `cargo test -p squad-cli --no-fail-fast`: 781 passed, one existing ignored,
  zero failures. The setup-help PTY regression passes under its original deadline.
- `cargo test -p squad-tui --no-fail-fast`: 1345 passed, 13 existing ignored,
  one failure: `e2e_inventory::every_interactive_source_change_requires_an_inventory_review`.
  The generated files it requires are reserved by the other lanes. No test or
  deadline was relaxed to accommodate that failure.

No whole-workspace test suite was run. Builds and full crate test runs were
sequential. The CLI suite's optimized-binary builds were serialized by its
existing release-test lock and used the same internal target directory.
The build folder was deleted after the checks, its absence verified, and
`df -h ~` again showed 130 GiB available on the internal disk.

Reviewed and accepted snapshot changes: the protocol `all_examples` snapshot
changes only the Debate diagnostic; startup checklist, help F1, and setup-key
snapshots at 80×24/120×40 change only border glyphs; the palette snapshot changes
only those glyphs and its F8 label. The 12 original-theme contracts change only
the six border glyphs, preserving all style/color data. No `.snap.new` files
remain. The new layout regressions additionally run at 80×24 and 120×36.

The final reserved-file audit found zero overlaps for all changed product and
test files. `CHANGELOG.md` and the generated inventory remain untouched, as the
lane rule requires; their exact pending changes are supplied above and in the
patch. Commits pushed to the requested branch:

- `b5e4136`: Debate count advice and regression/corpus.
- `fbe5e82`: reader help, local session footers, recommended Keep, F8 naming,
  sub-cent headers and plain overlay borders.
- `50cddf7`: exact help-ID precedence, exact session-row microdollars,
  session-limit documentation and offline-demo disclosure/roadmap.

The inventory generator (`scripts/e2e/tui_inventory.py --write`, with its output
constants redirected by a Python wrapper) is run with its output paths in temporary
files, leaving the reserved inventory untouched. Its proposed change is
[inventory-refresh.patch](inventory-refresh.patch), for the integrator to
regenerate against the final union. No new help context is registered by this
branch; help-coverage source files remain untouched. The proposal keeps 768
feature rows and zero gaps. It changes only the F8 description, 65 source-line
references, and seven hashes: CLI `sessions.rs`; TUI `help/bindings.rs`,
`session.rs`, `session_picker.rs`, `theme.rs`, `widgets/budget.rs` and
`widgets/help.rs`. `git apply --check` passes for the proposal on this branch.

Overall release readiness is blocked on the named lane changes above.

blocked
