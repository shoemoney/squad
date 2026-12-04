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

Production source: `7c4256afd`; remote immutable export: `af3d68618`
(the intervening commits add only reviewed snapshots and validation receipts).
Logs live in `validation/`; generated snapshot runs are not counted as gates.
Tests unset `NO_COLOR`, `COLORTERM`, `SQUAD_THEME`, `COLORFGBG`, `INSTA_UPDATE`
and `INSTA_FORCE_PASS`. Assertions, deadlines and timeout multipliers remain
unchanged. The full workspace runtime suite is reserved for the integrator.

| Check | Result |
| --- | --- |
| Formatting | Passed on final production source. |
| Workspace Clippy, all targets, warnings denied | Passed on final production source. |
| Original exhaustive registry test | Byte-for-byte preserved from reconciled lane `003b990a1` and original lane `428b3b579`. |
| Strict guided-menu suite | 41 passed; snapshot updates disabled. |
| Isolated restored editor-cue PTY | Passed in 11.309 seconds on the original deadline. |
| Full TUI on dev4 | 1,348 passed / 3 failed / 14 skipped; 1,351 selected. |
| Composed snapshot follow-up | Both diffs reviewed: recommendation suffix only. Strict test passed. |
| Two dev4 workflow failures, each rerun alone | Same unchanged 45-second guards failed (80.151s / 98.729s total). |
| Pinned release control for those workflows | Both fail on `c1d41a628` too (80.043s / 99.149s), with byte-identical test sources. |
| Full TUI on dev2 | 1,349 passed / 2 failed / 14 skipped; 289.041s. Same two workflow guards, 76.812s / 96.636s. |
| Full CLI on dev2 | 782 run: 778 passed / 4 failed / 2 skipped; 1,121.541s. Two missing-template failures recovered in focused follow-up; two installer/setup failures remain. |
| Doctests, both changed crates | Command passed; neither crate defines doctest cases. |
| Ten repetitions of every guided PTY | Pending. |

The Census regression was observed before implementation, together with the
unchanged strict registry failure. Recommendation coverage was also added red
first. The gate later caught a removed “Type below” cue: it failed both under
suite load and alone at the original 30-second deadline. Restoring the cue fixed
that isolated PTY. Read all six affected input snapshots before accepting only
the cue/action rows, consuming one blank row.

The dev4 release control was forced through a clean TUI rebuild after an initial
archive probe reused lane artifacts. That first probe is explicitly invalid and
is not counted. The valid control executable lacks the lane-only `is_human_wait`
symbol. Both workflow test sources have SHA-256
`1a8d777805816451e79796e0a8d507c2797ff61181c7605b4cd9265574335a2b`.
The two failures are therefore baseline-reproducible on dev4.

## Machine recovery and cleanup

Dev4 hard-reset at approximately 07:33 UTC on 2026-12-04. Background commands
and temporary logs were lost; the worktree and commits were intact. Interrupted
runs are not passes. Every subsequent dev4 Cargo command used the shared
`~/.cache/squad-dev4-cargo.lock`, 16 jobs and nice priority 10; boost remained off.
Dev4's owned 32 GB target and baseline source were removed before moving the
remaining validation to dev2. No protected branch was checked out or pushed.

Code moved through Git to a fresh, immutable dev2 source export that excludes
actual dotenv paths without inspecting their contents. One dedicated remote target is
used. Dev2 boost was recorded enabled before validation and disabled for the
run; it remains off under the task’s processor-boost rule. Two dev2 builds were active within the
fleet allowance, but parallel linking caused memory pressure. Only this lane's
processes were stopped; its interrupted compile and queued CLI run count as no
results. Resumed with two build jobs and nice priority 10 under the shared lock.
The nextest CI profile reserves lifecycle test capacity; no test deadline was
changed to compensate for load.

The two-job debug build remained heavily limited by disk I/O while another fleet
build linked on the same host. It was stopped before tests, and that owned
target was deleted. The fresh validation uses `CARGO_PROFILE_DEV_DEBUG=0` and
`CARGO_PROFILE_TEST_DEBUG=0` to omit debug information. Debug assertions,
optimization, fixture content, test code, deadlines and timeout multipliers
remain unchanged. This build-profile difference is explicit; the integrator
runs its normal combined gate elsewhere.

The dev2 strict lifecycle registry and new waiting-state agreement regression
both pass. Its only TUI failures are the two workflows already reproduced on
pinned trunk. The compilation was paused before runtime tests while two other
fleet builds occupied the host, then resumed when both finished.

The CLI compile-time foundations audit includes the repository’s tracked
`.env.example` template. Restored that required template from the exact exported
commit without displaying or inspecting its contents; real dotenv files remain
excluded. The initial compile attempt ran no tests and is not qualification.
The exporter retains the two required tracked examples, `.env.example` and
`.env.example.free`, without inspecting or displaying their contents.

## CLI follow-up and installer host limitation

All 18 guided checks passed within the full CLI gate: 17 PTY journeys and the
split-draw unit check. Nine additional serial repetitions are running.

After restoring the committed free-model example, both free-judge failures pass
(18.925s and 2.297s); the existing unticked-judge test also passes (12.491s).
The setup check still fails alone in that serial four-test follow-up.
The installer dry-run failure says the host is musl, while its system `ldd`
reports Ubuntu glibc 2.43. A co-installed `/lib/ld-musl-x86_64.so.1` exists;
`install.sh` classifies any such loader as musl before consulting `ldd`.
The installer-unit diagnostic passes its negative-platform cases but fails the
three successful latest-install cases. The installer, setup script, installer
unit test and both Rust checks are byte-identical to pinned release trunk.
No system loader, assertion or installer behavior is changed by this lane.
The installer Rust check is queued for a separate isolated rerun.
