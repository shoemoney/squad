# Paid review release comparison and quota completion regression

Merged origin/release-1.0.0 at9b88fdf87 as34cd1b43f. The only merge conflict
was CHANGELOG.md; both sets of entries were retained. The user explicitly
reassigned inventory regeneration to this branch for this round.

## Quota-reset Decide completion

The supplied80x24/120x36 captures and results.json identify old4b6730e4:
Complete remains cost.confirmation and Core auto-confirmed overlays SCORES.
They contain no committed event journal. quota_completed_preflight.rs uses a
typed reconstruction of that observed free8-call Decide plan and Build8/Buy5
report, including the same-contest committed quota error, natural one-second
reset turnover, and resumed Reporting/Completed work/Decide Complete commits.
The original committed quota error remains unchanged.

Both cases fail on9b88's raw-first selector and pass on the merged branch's
existing live selector (86486ab22). The ready decision menu is tested first;
its labelled q Back action then reveals the complete report and score table
without an obsolete approval. The fixture includes a real typed completed
DecideReport, not only the interim matrix. Saved-report metadata is scripted;
this proves controller replay, not Core/provider resumption or file creation.
Logs: /tmp/paid-r5-quota-red.log and /tmp/paid-r5-quota-green.log.

Other first-item reads in paid drawing were checked: app847/850/862 reads only
the freshly assigned acknowledgement singleton; preflight33/152/279 uses a
leader/default label within the selected plan; help565 supplies a human-answer
example; ui242 chooses the first freshly derived notice, and ui609 supplies a
roster example. None independently chooses a pending paid review. The full
raw-preflight classification remains in ../tui-paid-approval-r4/raw-preflight-readers.md.

## Clean release comparison

All seven original failing tests were run on this box in a tracked-clean,
detached9b88 checkout at /tmp/squad-paid-clean-9b88fdf87. The new quota test
was copied there only after those comparisons. Slot b, nice15/jobs6/debug0
and no CI compile/load<=28 guards apply. No key, real .env or provider call.

- Inventory2/2, help92/92 and palette22/22 pass on clean trunk. The five original
  failures in those targets also fail on this branch with an isolated target:
  they are branch-caused, including inherited branch changes, not baseline.
- offline_each_menu_option_chains_saves_and_uses_fresh_provider_context fails
  alone on clean trunk in94.34s, at its existing45s completion wait.
- realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts
  fails alone on clean trunk in76.29s at the same completion wait.
- Loads around those runs were2.6–2.8. The settle() completion helper and Core/Agents production sources are byte-
  identical between clean trunk and this merged branch. The fixture file also
  contains earlier reviewed real-draw/explicit-Y admission adaptations.
  These are reproduced baseline helper failures on this box; high-load causation
  is not established. Branch-alone reruns also fail: all-menu93.89s (pre-load3.07), large77.36s (pre-load2.63). Same completion wait; no helper/deadline edits.

An initial branch comparison incorrectly reused clean-checkout artifacts from
one shared target and was discarded. All credited branch results use the distinct
/data/cache/targets/blind-c-paid-r5-branch target; clean results use blind-c-paid-r5.
This avoids reusing binaries whose compiled CARGO_MANIFEST_DIR names the other
checkout. It does not invalidate the earlier clean-checkout comparisons.

## Gate repairs

Help repair: the three failures are branch-caused by its inline session_edits
module (SessionRename/Delete), not the paid footer text. audit.py now discovers
inline modules as well as files. Only the two reviewed surface contracts were
added (716→718); the generated audit adds those two rows and totals only.
The test fixture accepts a grouped key label only when every component parses;
negative cases reject unknown/empty components. The canonical single-binding
parser and help text stay unchanged. All93 help tests pass, including the
synthetic unreviewed-state rejection and new grouped-key negatives.
Evidence: /tmp/paid-r5-trunk-comparison.log, /tmp/paid-r5-branch-before.log,
/tmp/paid-r5-help-green.log. No help-owner text handoff is needed.

Palette repair: the two added inventory entries are Help: Rename session and
Help: Delete session, one per existing new HelpContext. Neither is a paid-copy
wording change. The reviewed golden changes only its count1 of177→1 of179;
no listed row was altered. All22 palette tests pass with snapshot updates OFF.
Evidence: /tmp/paid-r5-palette-green.log. The clean release has the177-entry
inventory; this branch intentionally adds those two help topics.

Inventory repair: generated docs/e2e/features-tui.md and tui-source-lock.json
with python3 scripts/e2e/tui_inventory.py --write, then its --check and both
Rust e2e_inventory tests pass.785 rows/11 existing gaps. No hand-merging or
CLI-surface regeneration. This is its own commit, authorized by the latest
instruction superseding the earlier integration-only deferral.
Evidence: /tmp/paid-r5-inventory-green.log.

## Final gate and seven-test attribution

Crate fmt and all-target Clippy(-D warnings) pass. All185 distinct Cargo targets
were exercised: unit tests, all183 integration targets, and doc tests.
Final count:1538 passed,2 failed,14 existing ignored. The workflow target was
split into two isolated named cases plus the other15 with those two excluded;
all17 cases ran exactly once in the full-run receipt. Nested subprocess output
is counted once per command/target. No helper, deadline or multiplier changed.
The longest locked command was131.14s; every command used private slot b with
its own CI-compile/load check. Quiet runs started below load4.

| Original failing test | Clean9b88 | Branch after repairs | Attribution / checkpoint |
|---|---|---|---|
| e2e_inventory::every_interactive_source_change_requires_an_inventory_review | PASS | PASS | Branch-caused stale lock; regenerated028d79cd2. |
| help_coverage::checked_in_audit_covers_the_runtime_help_inventory | PASS | PASS | Branch inline topic discovery; d2fff1362. |
| help_coverage::a_new_app_dialog_without_a_help_topic_fails_source_discovery | PASS | PASS | Same discovery repair; still rejects synthetic unreviewed states. |
| help_coverage::help_coverage_every_context_renders_and_keys_resolve | PASS | PASS | Strict grouped-key fixture; d2fff1362, formatted46b7cca4f. |
| palette::palette_draws_only_its_own_rectangle_and_snapshot | PASS | PASS | Intended Rename/Delete help topics; count-only golden1320a197d. |
| now_what_workflows::offline_each_menu_option_chains_saves_and_uses_fresh_provider_context | FAIL94.34s | FAIL93.89s | Baseline reproduction on this box; existing45s completion wait. |
| now_what_workflows::realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts | FAIL76.29s | FAIL77.36s | Same baseline reproduction; helper fix remains with its other owner. |

The settle() helper SHA256 is identical in both checkouts:
bb47019ec46793b06dbc50e3f972efeb69f46b95a4bf352b00fda2c9e4de777b.
Core/Agents production source trees are also identical. Earlier reviewed fixture
adaptations draw the complete quote and use explicit Y; the whole fixture file
is therefore not claimed identical. Both failing clean cases got past admission
assertions before the existing completion wait failed. Their low-load failures
do not establish a load cause; no product or deadline workaround was applied.

validation.json records every command, target count, time and the seven exact
attributions. baseline-evidence.txt preserves actual clean harness outcomes and
the final quota regression's red/green result. Binary byte checks confirm each
credited target contains its own checkout's compiled manifest path only.
The earlier r4 blanket inherited/integration label is superseded by this clean
comparison: five failures were branch-caused and are now fixed.

Both task-owned targets (/data/cache/targets/blind-c-paid-r5 and
blind-c-paid-r5-branch) and /tmp/squad-paid-clean-9b88fdf87 were deleted after
all check processes exited; all three absences verified. No Cargo ran afterward.

Wiki note updated; wiki-lint reports418 pages,0 errors and1 existing unrelated
to-do-link warning.

unverified
