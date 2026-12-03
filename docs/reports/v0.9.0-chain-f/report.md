# v0.9.0 chain F — paid recovery and Enter-only PRD admission

Branch: `fix/v0.9.0-chain-f`. All provider interactions in verification use local synthetic fixtures. No retained run prompt or generated plan is copied into the repository.

## Causes and changes

1. The extractive-summary option summarized only the plan. PRD still included the complete finding ledger, including verbose evidence. The summary had no per-context budget, and its drop-member recovery did not address an undersized judge. The new explicitly selected summary bounds the question, plan and ledger together against the smallest participating member or judge. Retained ledger rows preserve valid JSON, finding identity, status and handling; omitted evidence is disclosed as partial input coverage in the final PRD. Small-context PRDs generate separate bounded stages with smaller document/output limits; admission and execution use the same limits. Larger-context members already in the same room and free/paid class are also checked as replacements without reducing the PRD below three members.

2. Paid single-seat failover compared a replacement's full catalog context cost with a reservation based on the bounded stage input. Eligibility and first-attempt dispatch now both use the frozen input bound. The original attempt ceiling, actual prior charges, remaining reservation and daily cap still apply. Peer ballots remain attached to their fixed voter, so model replacement cannot impersonate another entrant; the separate quorum judge remains replaceable. Nancy retains completed critiques when changing rewrite authors, and exhausted output errors say what remains saved without claiming work is continuing.

3. Resume changed the data directory but retained the launch environment's roster. Recovery reset paid scanning to free and rebuilt selections from catalog defaults. Resume now restores the saved roster, preserves its scan class and working selections, and offers an explicit free-only choice. A credential-free, atomically saved active roster is separate from provisional scan snapshots, so cancelling a scan cannot change the roster on the next resume. Fresh setup records the confirmed selection before handing its scan session to startup, so the restore path cannot replace deliberately chosen free seats with all scanned candidates.

4. The original chaos chain used a free, million-context roster. Its priced variant uses 128K contexts, a larger legal Nancy revision and ledger, and the same injected failures. It checks Enter-only recovery, paid accounting, automatic replacements, saved non-partial PRD, disclosed summary coverage, reader and return to room.

The new paid fixture also reproduced a second confirmation after accepting a computed shorter tournament. That confirmation defaulted to Cancel. A guided selection of the checked shorter plan now carries its confirmation into admission; context, reservation and daily-limit checks still run.

## Verification

Focused checks pass: 16 Nancy workflows; five recovery tests covering a 192-configuration menu sweep, large paid ledger, 64K judge and same-class room replacement; the paid-resume regression including cancelled scans and paid judge preservation; 15 context-recovery and 45 result-menu tests; both free and paid Enter-only chaos PTYs; and the UTF-8/whole-material summary bound test. The pinned workspace gate and final focused repair results are recorded below. Baseline regressions reproduced the disabled PRD summary/Back default and paid resume replacing one saved member with seven launch defaults. The corrected Nancy fixture separately verifies the before/after paid replacement path, completed-critique retention and bounded all-author exhaustion.


## Pinned workspace gate receipt

Launched from clean source `ab7c4297` after merging integration `da4339c2`, using the shared dev3 lock, `CARGO_BUILD_JOBS=6`, dedicated `/data/cache/targets/chain-f`, and the requested four presentation variables unset. Formatting and workspace Clippy with warnings denied passed. The full no-fail-fast test sweep completed: **3,096 passed / 15 failed / 16 ignored**, across nine failed targets. Exact per-target totals and output are in `validation/gate-ab7c4297.json` and `validation/gate-ab7c4297.log.gz`.

Both free and paid Enter-only chaos tests passed in that sweep. Failures exposed the omitted new scenario in the exact fixture-name assertion, a fresh-setup/provisional-roster restore boundary, fixed peer-voter and Tune executor eligibility, and legacy exhaustion/replay fixtures or counters that paid model failover now reaches. Repairs retain semantic, per-work retry, context, reservation and spending assertions. Scoped repairs were made after the failed harnesses while the remaining sweep continued; this receipt is not a final-repair-head gate.

Per integrator coordination, no second full gate or unrelated integration refresh will run in this worker. Already-queued focused checks verify the repairs; the parent owns the final merged-union gate and CI.


## Final repair verification and handoff

At code head `15e70aa7`, formatting and workspace Clippy with warnings denied pass. The four queued repair batches pass **125 tests / zero failures**: 15 wizard/list/paid-scan checks, 46 Survey/Tournament tests, 13 Tune workflows plus three shared failover invariants, and 48 paid Census/context-fit/Crosscheck/Grill tests. Existing peer/quorum and Tune workflow assertions remain intact. Census/Crosscheck/Grill remain priced fixtures with exact bounded replacement counts. Maximum-entry replay coverage still asserts 28 entries, four replays, and all frozen input/cost-share bounds.

Tune's comparison executor is fixed by the admitted experiment and cannot be replaced by a different model; shared coverage checks the unchanged assignment and absence of replacement work for each failure class. Peer ballots similarly keep their original voter. Failure fixtures for replaceable judges now attach to their logical stage or replay, so a valid alternate cannot accidentally bypass an exhaustion test.

Receipts: `validation/repairs-result.json` and the four repair log archives. No real provider calls, force pushes, main pushes or tags. The dedicated **158 GiB** `/data/cache/targets/chain-f` cache is removed after verification. No additional full sweep or unrelated integration refresh was run after the parent assigned final merged-union gate/CI ownership. This branch is ready for that integration; a green final merged-union gate is not claimed.
