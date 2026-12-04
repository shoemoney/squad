# PRD quality repair

The saved input already contained the original request, the patched plan, then a large finding ledger, but the acceptance prompt did not require complete original scope and consensus retained only two late review criteria. Every tree task had to serve that frozen subset and the merge allowed no invented work, so the restore/upgrade slice became the whole PRD while 20 other criteria moved to a single-source appendix.

## Writer input and prompt changes

The writer still receives one context-budgeted `endResult`: original question,
current best patched plan, then fixed/surviving/accepted findings and their
handling. The tournament champion is not separately duplicated; the patched
version is the current baseline. Later steps additionally receive frozen DoD,
labelled planning trees or the prior document plus their authorized review edits.
No source is duplicated into new prompt fields.

In the captured run, the source string was 56,755 characters. The DoD prompt asked
only for 3–8 observable finished-state tests, with no explicit original-scope
instruction. Freeze grouped all 24 candidates into 22 groups; two had multiple
contributors and twenty were single-source. Tree input then included `done`
before `endResult` in the serialized object and required every node to serve a
frozen DoD ID. Merge likewise received `done`, `endResult`, source IDs/labels and
trees; it required every task to serve frozen DoD and forbade invented work.
Thus the broad source was available but the explicit planning contract narrowed
its usable acceptance surface to two criteria.

The done, tree and merge contracts now explicitly require the complete original
request on the patched baseline and integrate findings as requirements, risks or
open questions. The done prompt asks for core-capability tests; the merge prompt
asks for concise Creates/Consumes declarations and explicit producer edges.
Merge and authorized revision also ask writers to reconcile risk claims and answered questions against final tasks. These are the only prompt-asset changes. Existing word, token, context, attempt
and deadline limits remain in place.

## Checks and repair

- Requested acceptance criteria with only one contributor can remain in the main
  requirements, with their true support count, within the existing twelve-item cap.
- Named terms in explicit must/should/include/support/let-users clauses are checked
  against main requirements and task deliverables independently of consensus.
  Preconditions, risk prose, overview, questions and single-source appendix do not
  count. This is a lexical check, not semantic proof; synonymous prose can need repair.
- Producer phrases in task deliverables (explicit Creates declarations or legacy
  Create/Build/Implement/Add prose) are matched to declared consumer preconditions.
  Every match requires a direct predecessor edge. Existing DAG/longest-path levels
  then place consumers later; adding an edge which creates a cycle still fails.
  Matching is normalized phrase matching, not inference of undeclared interfaces.
- Merge documents and expanded sparse updates pass these checks before acceptance.
  Invalid results use the existing mode repair, with deduplicated producer edges
  and bounded diagnostics fitting its existing allowance (eight messages of at
  most 200 UTF-8 bytes). No calls beyond reserved repair attempts are added.
- Final report checks use the same original-request coverage. Exhausted repair can
  retain source-backed fallback work, but reports `saved_with_findings`, missing
  terms and no false 4/4 claim.

## Offline evidence

The fixture was extracted read-only from the supplied session database. The two
captured-output regression tests fail when the previous consensus-only coverage
and listed-edge-only dependency behavior is restored; both pass with the fix.
This red run is a behavior-restoration mutation check, not a paid replay.

The loopback HTTP replay first emits the captured narrow document and confirms
one diagnostic repair. Its repaired answer is scripted synthetic content from
`repaired-task-tracker.json`, not an observed new paid-model answer. A second
replay exhausts repair and proves remaining gaps are disclosed.

Replayed synthetic title: **Local-First Task Tracker v1**.
Main sections: Overview; Requirements; Definition of done; Dependency order;
Milestones (Offline task workflow, Portable backups and recovery); Open questions;
Risks addressed; Risks still open; Appendix. The appendix includes historical review evidence, Checks,
Original request, dependency and review checks, PRD stage accounting, Provenance, Changes
after review, and Last must-haves.

A separate offline admission test uses three requests: the captured tracker,
a tiny offline counter and the existing large captured status-page request.
All admit through existing checked summary/staging choices with a 131,072-token
paid member, without a provider attempt. Existing paid-small-context tests are
included in the workspace gate.

## Cost finding and territory handoff

The supplied PRD has 22 attempt rows, no unresolved receipts, and **98,107 ledger
microdollars ($0.098107) for this stage**. Whole-session spend is $0.293141.
The saved Run details' $0.1570 is reproduced by summing 81 usage update events
(37 with amounts): $0.1569746688. It is neither the stage ledger cost nor chain
spend; repeated updates for the same attempt are counted. Latest-event float
sums also differ from canonical per-attempt microdollar rounding.

Core now provides `router::bass_ackwards_prd::stage_accounting` and labels its
report's amount **Provider-reported cost for this PRD stage at save**, including
unresolved receipt count and excluding earlier stages. The replay checks that
this number equals the reconciled attempt ledger.

**Outstanding outside assigned territory:** `crates/squad-tui/src/save.rs` builds
`ResultMeta.cost_usd` by summing usage events; `export/result.rs` renders its generic
Cost label. Their owners need to use canonical per-attempt accounting and label
it “This PRD stage”. Those saved-document/TUI files were deliberately not edited.
The separate saved-file Run details defect therefore remains unresolved here.

## Validation

Implementation milestones: `2d34ab859bdd8f6136ef3a4c37ebda3390e45c1d` and `de349d204029f7660f6a92eaccb355a873b5c944`.
Latest base merged before the final gate: `5a142ea13`, via merge `38e1f7359`.
Earlier validation used `c293a7ff8`, via merge `dbc91fe7d`.
The initial gate was stopped only because this base update arrived while it ran;
its partial results are excluded from final gate counts.

Targeted results before the default-thread gate: five quality unit tests, five captured workflow
replays (including three existing tests), and the three-request context admission
test passed. The mutation restoring previous check behavior failed both captured
regressions as expected. Core Clippy passed before the full gate.

Default-thread workspace gate: formatting and Clippy passed; 4,018 tests passed,
5 timed out, and 15 were ignored across 430 top-level Cargo targets. The timeouts are
three Tune tests and two menu-chain tests; see `full-gate-default.json` and the
complete compressed log. They retain their original 15s/45s limits. Isolated
checks on the exact merged base are recorded separately below.

Isolated base proof at `c293a7ff8`: all three Tune cases pass individually; both
menu-chain cases fail individually at their unchanged 45s limit. Running only the
Tune file on that base also fails seven cases at 15s, including all three from
the workspace run. See `base-isolated.json`, `base-tune-default.json` and their
complete logs. Tune production/test files and those menu-chain tests are unchanged
by this branch.

A subsequent calibration fix recognizes that structured acceptance criteria do
not need to repeat the literal output-format word “test”. The exhausted replay
now retains captured narrow criteria and a captured tree and requires its actual
coverage-finding line to name the missing offline capability.

Calibration commit: `2a508b34a`. Six quality unit tests and five captured workflow
tests pass, including the stronger exhausted-repair scope check.

Final workspace gate on `38e1f7359` / base `5a142ea13`, with six harness test
threads, six Cargo build jobs and unchanged deadlines: formatting and Clippy pass;
**4,046 passed, 8 failed, 15 ignored**, across 430 top-level Cargo targets. All
PRD/core tests pass. The failures are three CLI cases and five menu-chain cases:

- `every_followup_mode_distinguishes_authoritative_quote_approval_from_sample_prices`
- `every_onramp_state_keeps_warnings_and_controls_at_80_columns`
- `every_patch_member_rate_limited_returns_to_failure_menu`
- `fresh_key_only_launch_opens_setup_and_enter_saves_demonstrated_free_roster`
- `full_and_short_plan_chains_write_prd_from_saved_context_after_resume`
- `offline_each_menu_option_chains_saves_and_uses_fresh_provider_context`
- `rate_limited_champion_fails_over_and_guided_chain_saves_prd`
- `realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts`

The setup PTY launches a child test; counts exclude its nested result so it is not
counted twice. See `full-gate-final.json` and its complete log.

Isolated reproduction on untouched base `5a142ea13`, one exact case at a time,
with six build jobs, six test threads and the original deadlines: **7 failed, 1 passed**.
The onramp wording assertion, Patch approval assertion and all five menu-chain
cases reproduce. The latest menu-chain failures are `Internal(FollowupQuote ...)`
assertion mismatches; the earlier `c293a7ff8` failures were 45s waits. The key-setup
PTY case passes alone on both base and this branch; its workspace-batch failure
does not reproduce in isolation. See `latest-base-isolated.json` for every exact command,
result and complete log. None of these setup/approval/menu-chain test files or
their production implementation were edited by this branch.

That earlier gate remained unverified and is superseded by the follow-up below.
The separate saved-file Run details cost correction remains with its declared
writer/TUI owner.

No real provider calls or pre-existing service stops were made. No authored
changes were made to saved-document writers/exporters, setup/quotes or TUI.
Only this task’s superseded test process was cancelled when its base advanced.
The owned 63 GB `prd-quality` Cargo target and temporary detached base checkout
were removed after all checks completed. Other workers’ resources were untouched.

The branch-isolated key-setup PTY check is recorded in
`branch-isolated-key-pty.json`. All original deadlines and test assertions remain
unchanged. Six harness threads limit batch resource use on this shared Mac; they
do not alter the actors or concurrency exercised inside each test.

The fixture reports are synthetic offline responses. No new paid-model PRD is
claimed. Capability coverage is a named-term check of explicit requirement
clauses, not a semantic completeness guarantee; this limitation is also printed
in the PRD report.


## Coordinator follow-up: editorial consistency and replacement gate

The round-four/five live-run report on `origin/test/v1.0.0-first-run-live`
reports full-build PRDs. Scope loss is therefore run-dependent; the first
paragraph diagnoses the supplied cc90c0395 session, not every model chain.
Round five describes stale two-slot last/prev rollback and 5 MB review dispositions
while final tasks use a consumed one-step snapshot and 16 MB. The wick documents
were not available locally; these descriptions are scripted regression cases,
not claimed copies of those documents.

Editable task risks with conflicting declared quantities/designs and questions
whose meaningful terms are answered by final tasks now fail the existing bounded
candidate repair gate. Final checks expose the same findings instead of claiming
4/4. These conservative lexical checks do not prove general semantic consistency;
paraphrases and undeclared relationships can still require human review.

The old displayed risk sections were mechanically generated from immutable
finding-ledger dispositions, so writer edits could never correct them. The core
PRD view now derives current risk sections from non-conflicting final task risks,
and moves imported dispositions into an explicitly historical review-evidence
appendix. The complete ledger/source remains unchanged. Failed editable questions
remain visible with findings if repair is exhausted; they are not silently hidden.
The sparse-edit authorization rules, final additions-only contract, existing
context budgets, repair reservations and deadlines are unchanged.

Merge `03d419b21` brings in first-run tests-only head `2380d62ae` before the new gate.
The previous 4,046/8 result above is superseded by the result recorded below.


Editorial validation receipts: `editorial-validation.json` and four compressed
logs retain the four unit checks, six captured workflows, three-request admission,
and the expected failing replay with the candidate editorial gate disabled.
The gate mutation creates no repair row and the replay fails as expected; the
original source was restored before the replacement workspace gate.


The replacement gate on `5343ca92a` after merging `2380d62ae` completed:
**4,057 passed, 2 failed, 15 ignored**, 430 top-level targets; formatting and
workspace Clippy passed. Every PRD/core test passed. The two failures were the
unchanged 45-second menu-follow-up terminal wait at
`crates/squad-tui/tests/now_what_workflows.rs:197`:

- `offline_each_menu_option_chains_saves_and_uses_fresh_provider_context`
- `realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts`

Both reproduce **alone**, one exact test per Cargo invocation, on untouched
`2380d62ae0ca20a129ecfc1f054eaf928ab8a4ff` with six build jobs, six harness threads
and timeout multiplier 1. They fail at the same line, message and unchanged 45s
wait; total case durations are 173.09s and 144.95s. Complete commands/results and
logs are retained in `base2380-isolated.json` and its two compressed logs.
`full-gate-2380.json` and its compressed log retain the complete replacement gate.
Latest first-run head `e97894622` adds verification documents only; production and
tests are byte-identical to this isolated base. No TUI tests or deadlines were
changed here.

## Round-five-b native architecture and prerequisite prose

The report at `origin/test/v1.0.0-first-run-live` commit `225c05835` describes
another complete-build PRD. Its imported fixed remedies still prescribe browser
IndexedDB/notifications/mirrors and whole-file Web Worker parsing, while final
tasks choose native single-owner SQLite and streaming/staging. A register is
required before affected work but its consumers are allowed to start in parallel.
Questions about platform, verification ownership and disk budget correspond to
planned decision tasks, not established answers.

**Would head `5343ca92a` have repaired that shape? No.** It would have labelled the
imported remedies as historical evidence, but its candidate check would not have
requested browser/native replacement safeguards or enforced that prerequisite
prose. It could also mistake a task to choose an answer for an answered question.
Four newly written unit regressions failed against that behavior before the fix.
The original wick document is unavailable here; the fixture
`reported-native-consistency.json` uses our own wording modelled on the report.

The new guard checks explicit browser/native alternatives absent from final
tasks. A fixed imported remedy or editable risk naming IndexedDB,
BroadcastChannel, memory-mode mirrors or Web Worker parsing must be explicitly
reconciled with declared native SQLite/streaming safeguards in the current
overview or task risks. It does not restore the obsolete design or rewrite the
source ledger. This is a targeted lexical guard, not general proof that arbitrary
architecture descriptions are equivalent or incompatible.

Prerequisite checks now also read explicit task-number before/after prose and
inline Requires/Consumes statements, deduplicate the same edge and require the
producer as a predecessor. Ambiguous “before affected work” gates fail with a
request to name affected consumers. Existing graph levels then put consumers
later. A planned choose/select/measure/define decision does not close its question.

Merge and authorized revision gain one short sentence requesting replacement
safeguards and preserving questions awaiting decisions. Context/output/repair
limits are unchanged. Eight editorial unit checks, six original quality checks,
seven captured/report workflow replays, and all eleven follow-up recovery/context
tests pass, including the three-request paid-131,072-token admission proof and
existing paid small-context tests. No real provider calls were made. The native
loopback fixture first returns the contradictory candidate, then uses exactly one
existing bounded repair to return explicit native mitigation and the register
predecessor; the repaired structure reports 4/4 honestly.


## Round-six aggregate prerequisites and risk state

The round-six report at `5ec820da3` adds a gate saying the core store “and fixes”
passes unit tests while release need not wait for the safety work. Open history
also calls the mandatory lock implemented while acquisition/release remain
stubs and tasks still implement them; import is described as streaming and as
unhandled whole-file loading. The original wick documents remain unavailable;
all new fixtures use our own wording modelled on the report.

Two round-six regressions failed on `4974363df` before the fix. The additional
fixed-ledger regression also exposed that earlier numeric/ring checks validated
editable risk fields but did not request model repair of imported fixed remedies:
relabelled historical evidence alone was not that repair. That gap is now closed.
Fixed imported limits/designs require explicit current replacement safeguards,
including retired snapshot rings and old/new bounds. Different measurement kinds
and distinct export/restore limits are not treated as the same constraint.

Aggregate prerequisites such as “and fixes” now fail until the writer names
included producer results and edges, or narrows the statement to its actual test
scope. The round-six replay supplies a mandatory-lock task and preview/race task;
its repaired unit gate lists **both permanent producer keys** as predecessors,
and release waits for that gate. Source-backed open dispositions and current
risks cannot claim completion while related statements are stubbed/unhandled or
final tasks still implement them. Current risk state must explicitly reconcile
the unfinished work. Existing implementation with only verification remaining
can retain that distinct status when earlier stub claims are explicitly retired;
verification is not falsely reported as completed. Planned decision and
verification tasks do not themselves answer their questions.

The model receives these failures through the same existing bounded repair.
No stage, deadline, word/output limit, context allowance or extra provider call
is added. Merge/authorized revision gain one short collective-prerequisite and
unfinished-state sentence; the question clause now explicitly includes planned
verification. Numeric comparison requires matching subject context; byte bounds
and slot counts, and explicit export versus restore bounds, remain distinct.

### Three-live-PRD reconciliation matrix

| Live report | Behavior at last pushed head `4974363df` | Current implementation, tested with own-word fixtures |
| --- | --- | --- |
| Round five, old two-slot/5 MB fixed remedies versus consumed snapshot/16 MB tasks | Relabelled imported history; would not request source-ledger quantitative/ring repair | **Repairs** both fixed remedies through one bounded merge repair, preserving final limits/design and naming replacement safeguards |
| Round five-b, browser remedies versus native SQLite/streaming and unbound prerequisite register | Native remedy and prerequisite-prose repair already present; planned decisions kept open | **Repairs** through one bounded merge repair; final Store interface has a declared producer and all its consumers have producer edges |
| Round six, “and fixes” outside release ancestry and lock implemented/stubbed conflict | Would not repair either shape; both new regressions fail on that behavior | **Repairs** both through one bounded merge repair; lock/race producers precede the unit gate and release, and current lock risk remains explicitly unimplemented |

“Repairs” in this table is an observed loopback-fixture result, not a claim that
we reran the paid/free saved documents or made real provider calls. The guard is
lexical and declaration-based; it does not establish general semantic consistency.
The import-streaming/unhandled variant, distinct cap contexts, existing-lock
verification-only case, and planned verification questions have separate positive
and negative regression coverage. An exhausted repair still exposes findings
instead of claiming 4/4.

The gate on `4974363df` was superseded when round six arrived. Only its owned
Cargo process group was interrupted; its complete partial log is retained in
`superseded-native-gate.log.gz`, and its partial counts are excluded from gate
results. A new complete workspace gate follows the final implementation.


Final targeted stopping point: **13 editorial tests, 6 original quality
regressions, all 29 PRD workflows and all 11 follow-up context/recovery tests
passed; core Clippy passed**. Three own-word live-report replays each use exactly
one existing bounded repair. This includes planned verification questions and a
native fixture whose Store interface producer and consumer edges are explicit.
Receipts are in `review-final-validation.json` and its five compressed logs.

The remaining generic saved-file Run details cost correction is outside this
lane's writer/TUI territory and stays on the follow-up list. Core's PRD stage
accounting is canonical and precisely labelled. The owner requested a release
trunk merge and one complete standard gate on that merged source; that receipt
is recorded below when complete. No further polish blocks that merge.
