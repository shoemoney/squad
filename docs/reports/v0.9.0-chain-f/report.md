# v0.9.0 chain F — paid recovery and Enter-only PRD admission

Branch: `fix/v0.9.0-chain-f`. All provider interactions in verification use local synthetic fixtures. No retained run prompt or generated plan is copied into the repository.

## Causes and changes

1. The extractive-summary option summarized only the plan. PRD still included the complete finding ledger, including verbose evidence. The summary had no per-context budget, and its drop-member recovery did not address an undersized judge. The new explicitly selected summary bounds the question, plan and ledger together against the smallest participating member or judge. Retained ledger rows preserve valid JSON, finding identity, status and handling; omitted evidence is disclosed as partial input coverage in the final PRD. Small-context PRDs generate separate bounded stages with smaller document/output limits; admission and execution use the same limits. Larger-context members already in the same room and free/paid class are also checked as replacements without reducing the PRD below three members.

2. Paid single-seat failover compared a replacement's full catalog context cost with a reservation based on the bounded stage input. Eligibility and first-attempt dispatch now both use the frozen input bound. The original attempt ceiling, actual prior charges, remaining reservation and daily cap still apply. Nancy retains completed critiques when changing rewrite authors, and exhausted output errors say what remains saved without claiming work is continuing.

3. Resume changed the data directory but retained the launch environment's roster. Recovery reset paid scanning to free and rebuilt selections from catalog defaults. Resume now restores the saved roster, preserves its scan class and working selections, and offers an explicit free-only choice. A credential-free, atomically saved active roster is separate from provisional scan snapshots, so cancelling a scan cannot change the roster on the next resume.

4. The original chaos chain used a free, million-context roster. Its priced variant uses 128K contexts, a larger legal Nancy revision and ledger, and the same injected failures. It checks Enter-only recovery, paid accounting, automatic replacements, saved non-partial PRD, disclosed summary coverage, reader and return to room.

The new paid fixture also reproduced a second confirmation after accepting a computed shorter tournament. That confirmation defaulted to Cancel. A guided selection of the checked shorter plan now carries its confirmation into admission; context, reservation and daily-limit checks still run.

## Verification

Focused checks pass: 16 Nancy workflows; five recovery tests covering a 192-configuration menu sweep, large paid ledger, 64K judge and same-class room replacement; the paid-resume regression including cancelled scans and paid judge preservation; 15 context-recovery and 45 result-menu tests; both free and paid Enter-only chaos PTYs; and the UTF-8/whole-material summary bound test. The final workspace gate is pending. Baseline regressions reproduced the disabled PRD summary/Back default and paid resume replacing one saved member with seven launch defaults. The corrected Nancy fixture separately verifies the before/after paid replacement path, completed-critique retention and bounded all-author exhaustion.
