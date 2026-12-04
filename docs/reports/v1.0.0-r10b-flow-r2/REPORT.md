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

The repair and all requested guided repetitions pass. Overall qualification is
**unverified**: four tests remain failing on the validation hosts, as detailed
below. The integrator owns the exact combined workspace gate elsewhere; no
whole-workspace runtime suite was run here.

Production source: `7c4256afd`; immutable dev2 export: `af3d68618`, with its two
required tracked configuration examples restored from that same commit without
inspecting or displaying their contents. Later branch commits change only
validation tooling, receipts and documentation. Logs are in `validation/`.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed on final production source. |
| Workspace Clippy, all targets, `-D warnings` | Passed on final production source. |
| Original exhaustive registry test | Passed; byte-for-byte preserved from lane `003b990a1` and original `428b3b579`. |
| New waiting-state agreement regression | Passed in the full TUI run. |
| Strict guided-menu suite | 41 passed; snapshot updating disabled. |
| Full TUI, `review-state`, dev2 | 1,351 run: 1,349 passed, two failed, 14 skipped; 289.041s. |
| Full CLI, dev2 | 782 run: 778 passed, four failed, two skipped; 1,121.541s. Two failures recovered in focused follow-up, leaving two installer/setup failures. |
| Focused CLI template follow-up | Three passed, one setup failure; 34.749s. Both missing-template failures recovered. |
| Doctests, both changed crates | Command passed; neither crate defines doctest cases. |
| Guided PTY journeys | **17 journeys × 10 = 170 passes**. |
| Split-draw contract | **10 passes**; 180 guided checks overall. |
| Nine additional serial stress iterations | All nine passed, 18/18 each; 1,738.247s. The first run of each check is in the full CLI gate. |
| Inventory and help audit | 768 rows / zero gaps; 773 sites / 715 approved contracts. |
| CI-only trunk routing test | Four passed. |

Tests unset `NO_COLOR`, `COLORTERM`, `SQUAD_THEME`, `COLORFGBG`, `INSTA_UPDATE`
and `INSTA_FORCE_PASS`. No assertion, deadline, timeout multiplier or provider
fixture material was weakened. Nextest retries remain zero. Generated snapshot
runs are not counted as gates. `guided-stress-checkpoints.json` records every
case and duration; its verifier checks the same 18 unique names in every round.

### Four remaining failures

- `now_what_workflows::realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts`
  fails its unchanged 45-second follow-up guard. It failed alone on dev4
  (80.151s total), on forced-rebuilt pinned trunk `c1d41a628` (80.043s), and in
  dev2's full TUI run (76.812s).
- `now_what_workflows::offline_each_menu_option_chains_saves_and_uses_fresh_provider_context`
  fails the same guard: alone on dev4 (98.729s), pinned trunk (99.149s), and
  dev2's full TUI run (96.636s). Both workflow test sources are byte-identical
  to pinned trunk, SHA-256
  `1a8d777805816451e79796e0a8d507c2797ff61181c7605b4cd9265574335a2b`.
- `m6_setup::shipped_example_is_exactly_foundations_and_setup_preserves_private_credentials`
  fails again in its serial focused follow-up (1.033s). The underlying installer
  diagnostic passes negative-platform checks but fails three successful latest
  installs on this host.
- `ux_r5_install::latest_installer_and_readme_explain_published_version_independently_of_candidate`
  fails again alone (0.036s), reporting a musl host. System `ldd` reports Ubuntu
  glibc 2.43, but a co-installed `/lib/ld-musl-x86_64.so.1` exists. Unchanged
  `install.sh` treats any such loader as musl before consulting `ldd`.

Seven relevant installer/setup files, including both Rust tests, are
byte-identical to pinned trunk; blob identities and host facts are recorded in
`installer-host-control.json`. No system loader or installer behavior was
changed. These failures are reported, not hidden by assertion changes.

### Regression and snapshot evidence

The generic Census regression was observed before implementation, together
with the unchanged strict registry failure. Recommendation coverage was also
added red first. The full gate then caught removal of the “Type below” readiness
cue: it failed at 30 seconds under suite load and again alone. Restoring the cue
fixed the isolated PTY in 11.309 seconds. Read all six resulting input diffs
before accepting only the cue/action rows, consuming one blank row.

The first dev4 full TUI run had 1,348 passes and three failures. One was the
expected recommendation suffix in two composed-pick snapshots. Read both diffs,
accepted that one-line change only, and reran the composed screen strictly; it
passes, including in the later full TUI run. The other failures are the two
workflow guards above.

The initial pinned-trunk archive probe reused lane artifacts and is explicitly
invalid. A package clean and forced baseline rebuild removed the lane-only
`is_human_wait` symbol, making the later control valid. No result from the
invalid probe is counted.

## Machine recovery and cleanup

Dev4 hard-reset at approximately 07:33 UTC on 2026-12-04. Background commands
and temporary logs were lost; the worktree and commits were intact. Interrupted
runs are not passes. Every subsequent dev4 Cargo command used the shared
`~/.cache/squad-dev4-cargo.lock`, 16 jobs and nice priority 10, with boost off.
Its owned 32 GB target and baseline source were removed before dev2 validation.

Dev2 used one dedicated target, two build jobs, nice priority 10 and boost off.
Normal debug linking caused memory/I/O pressure, so two interrupted compiles
were discarded before tests. A fresh target omitted debug information with
`CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_PROFILE_TEST_DEBUG=0`; debug assertions,
optimization and deadlines remained unchanged. Release tests built the normal
optimized binary. Compilation was paused before runtime tests while two other
fleet builds occupied the host, then resumed when they finished.

An overbroad source export initially omitted the two committed configuration
examples. The compile failure ran no tests; two runtime free-roster failures
were recovered after restoring the examples from the exact exported commit.
Real dotenv files remained excluded; template contents were never displayed or
inspected. The corrected export tool retains only the two required examples.

All final logs were copied before cleanup. Dev2's owned validation source,
logs and 16 GB target were removed, with zero active owned builds. Dev4's target
and baseline source remain absent. Boost remains off on both hosts; shared
Cargo locks and shared caches were left intact. No machine was rebooted by this
lane. Source and checkpoints were pushed normally to the permitted branch;
no protected branch was pushed, no force-push was used and no tag was created.
