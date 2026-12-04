# Guided-flow release reconciliation

Branch: `fix/v1.0.0-r10b-flow-r2`.
Base: reconciled lane `003b990a1`; release trunk merged at `c1d41a628`.
The locally updated CI-only release trunk `8db7fb8bb` was also merged without
conflicts in `e0446565c`; its four routing tests pass.

Code under final qualification: `7c4256afd` (waiting-state fix `c5c899859`,
guided recommendations `2fef87beb`, cancellation-copy correction `d9dff155d`).

## Preserved lane behavior

- Cancelling a preflight restores the editor text, caret, selection and attachments.
- Guided participant cancellation restores the exact original field, including an empty
  field meaning everyone and numeric participant entries, without a result-menu detour.
- Guided F1 explains the upcoming participant and cost choices before admission.
- Free model selection is acknowledged within existing picker rows.
- Advertised guided/setup controls have focused executable tests.
- The integrator's reconciliation excludes the old lane's broad fixture batching.

## Merge review

The only textual conflict was `docs/e2e/tui-source-lock.json`. Regenerated it
with `python3 scripts/e2e/tui_inventory.py --write` against the combined code.
The merged Rust retains both the lane's saved editor state and trunk's current
cost disclosure, expert-offer preservation, compact Start footer, native key
routing, PRD review and session retirement fixes. The whole-path PTY review
waits for complete choice rows before asserting the original contract.

Read all eleven imported snapshot diffs, including style information. Six expert
snapshots add the compact menu footer. Five setup-key snapshots cover 0x0,
12x3, 40x8, 80x24 and 120x40. They match trunk exactly; no snapshot was
accepted to hide a lane failure.

The product-rule pass adds 42 deliberately reviewed snapshot changes
across the guided screens, sizes and themes: recommended defaults, accurate
participant input and the compact Start recommendation suffix. The imported
compact exit/stop footer remains intact. All 41 guided-menu tests then pass with
snapshot updating disabled. Existing assertions and the compact wording contract
are unchanged.

## Waiting-state repair

The failing strict registry contract constructs generic protocol phases without
`pending_human` or the typed Census state. Help previously inferred human waiting
only from an executable typed continuation. Generic `WAITING_FOR_PLAN` therefore
fell through to “Now running”; the Session lifecycle made the same mistake.

Added the regression before implementation and observed Census `Running` instead
of `HumanWaiting`. Also reproduced the unchanged strict registry failure.
`pause::is_human_wait` now recognizes committed waiting phases independently of
whether review data exists. Lifecycle, report headers, F1 and the outcome footer
share that distinction. Missing review data offers an explicitly recommended
Enter cancellation (`/stop`), without inventing an answer or accepting a plan.

Checked waiting states:

| State | Behavior |
| --- | --- |
| Census `WAITING_FOR_PLAN`, typed | Accept current plan; replacement-plan and cancel commands remain available. |
| Census generic `WAITING_FOR_PLAN` | Human waiting; missing-review cancellation default. |
| Readback `AWAITING_HUMAN`, typed and generic | Human waiting; typed pending review continues with unanswered readings OPEN; absent review cancels. |
| Debug `AWAITING_HUMAN`, typed and generic | Human waiting; typed pending review continues with an unknown result; absent review cancels. |
| Bass Ackwards PRD `AWAITING_HUMAN`, typed and generic | Human waiting; typed pending review accepts the review and advances/saves; absent review cancels. |
| Generic `WAITING_FOR_HUMAN` / `HUMAN_REVIEW` aliases | Same human-wait classification and safe missing-review cancellation. |
| Debate / Grill `AWAITING_PICK` | Live selection and restored selection hydrate pick controls from committed state; eligible-name defaults and cancel remain, including the specific insufficient-participant explanation. Existing restored-pick and authoritative-eligibility tests were checked. |
| All 19 modes with a committed human prompt | Card and F1 share the same recommended continuation and its explanation. |
| Canonical terminal state with stale active/review snapshot | Result wins in lifecycle, cards and F1; Enter cannot submit a stale answer; starting a new mode remains possible. |

The exhaustive lifecycle registry test is byte-for-byte unchanged. Collecting
participants without a selection prompt remains running; preflight confirmation
retains its explicit approval/cancel contract.

Human review cards now show the committed Readback choices and Debug outcome
labels, with the same default and skip consequence as F1. No budgets, price class,
model selection, provider fixture material or deadlines were changed.

## Product-rule review

Guided menu and editor advertised controls retain executable coverage. Every
screen in the keyboard journey now displays its recommendation and back/exit
controls; typed participant selections display “use entered models” instead of
claiming Enter will use everyone. Default keys and action indices are unchanged. Cancellation
restores the current brief/participants. Paid-path tests cover Cheap, Mid and
Premium, each above and below the full-path bound: Enter approves only the frozen
current-stage quote, preselects stage-by-stage execution, and preserves the chosen
roster and price class. The four forecast choices include current-stage execution,
spending review, model selection and cancellation; selecting Enter does not raise
the person's cap. Waiting defaults are marked recommended and retain cancellation. Ctrl+C is
accurately described as cancelling active human/selection work; shared review
help distinguishes that from exiting after cancellation settles.

## Generated files

- `python3 scripts/e2e/tui_inventory.py --write`: still **768 rows / zero gaps**;
  updated source hashes and feature source-line locations for the merged handlers
  and this waiting-state repair. No feature rows or mappings were added/removed.
- `python3 docs/help/audit.py`: still **773 source sites / 715 approved contracts**;
  refreshed five PRD router source-line references inherited from trunk.
  `docs/help/state-contracts.json` is unchanged by this repair.

## Validation

Final gates pending. Tests unset `NO_COLOR`, `COLORTERM`, `SQUAD_THEME`, `COLORFGBG`
and use offline fixtures. This dev4 run uses one dedicated target directory,
processor boost off, and no whole-workspace test suite. After the box's hard
reset at approximately 07:33 UTC on 2026-12-04, every Cargo command uses the
shared `~/.cache/squad-dev4-cargo.lock`, `CARGO_BUILD_JOBS=16` and `nice -n 10`.
Only one Cargo build may run on the whole box until its cooler is repaired.
The final crate runner uses four test slots; the project's CI lifecycle group
reserves all slots for PTY, onramp, release and sessions tests. Workspace Clippy
covers all targets; full runtime tests cover the modified lane's
TUI and CLI crates. The integrator owns the combined workspace gate elsewhere.


## Reset recovery checkpoint

The machine hard-reset during qualification at approximately 07:33 UTC on
2026-12-04. Background commands and `/tmp` logs were lost. The worktree and
commits were intact; source `d9dff155d` was pushed before resuming. Earlier
interrupted or lost full-gate attempts are not qualification passes. New logs
are written directly into this report's persistent validation directory.

Post-reset formatting and workspace Clippy (`--all-targets -- -D warnings`):
passed. Full crate tests, doctests and 10x guided PTYs remain pending at this
checkpoint.

## Editor cue regression caught by the full gate

The first guided PTY found that the recommendation copy removed the stable
“Type below” editor readiness cue. The unchanged test failed at its original
30-second deadline in the gate and again alone, with the editor screen captured
in both logs. Restored the cue on its own short line; Enter/Back/Exit remain on
the recommended-action line. Added the cue assertion to every guided input in
the existing keyboard-journey test. Read all six resulting input snapshot diffs:
only the cue/action rows change, consuming one blank row. The strict guided-menu
suite passes all 41 tests with snapshot updating disabled. The isolated PTY now passes in 11.309 seconds on the unchanged deadline. Full
TUI and CLI qualification remains pending; no assertion or deadline was weakened.

## Full TUI checkpoint

Ran all 1,351 TUI tests with `review-state`: 1,348 passed, 14 skipped, three
failed. One failure was the expected recommendation marker in two composed-pick
snapshots. Read both diffs and accepted only that one-line label addition at
80x24 and 140x42; `composed_screens` then passes with updates disabled.

Two workflow cases hit their original 45-second follow-up completion guards
under suite load: `realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts`
and `offline_each_menu_option_chains_saves_and_uses_fresh_provider_context`.
Each must be rerun alone before classifying these as product failures. No
assertion, deadline or fixture material has changed.

The large-tournament workflow also failed alone in 80.151 seconds at the same
45-second follow-up guard. It remains unqualified pending baseline comparison;
this is not being dismissed merely as a suite-load failure.

The every-option workflow also failed alone in 98.729 seconds at its unchanged
45-second follow-up guard. A source-only archive of pinned trunk `c1d41a628`,
excluding every `.env` path, is prepared for control testing. The branch is not
switched; the control uses the same single build target and shared Cargo lock.

A forced clean/rebuild made the pinned-trunk control valid: its executable lacks
the lane-only `is_human_wait` symbol, and both workflow tests use byte-identical
test source. Trunk also fails the same 45-second guards here (99.149 seconds for
every-option and 80.043 seconds for large tournament). The initial cached archive
probe is explicitly invalid and is not counted as baseline evidence. These two
failures are baseline-reproducible on dev4, rather than introduced by this lane.

The remaining validation is moving to quiet dev2. Dev4's owned Cargo target and
source-only baseline are removed before a fresh remote target is created. Code
continues to move through Git; no protected branch is checked out or pushed.
