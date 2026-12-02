# Crash-safe Job Queue

Save jobs. Fence writes. Bound retries.

## Overview

Save jobs. Fence writes. Bound retries.

## Requirements

- Accepted jobs survive a crash

- Stale leases cannot commit

- Poison jobs stop after five retries

## Definition of done

- D1 — Accepted jobs survive a crash
   (verified by: crash worker; support: 3)
- D2 — Stale leases cannot commit
   (verified by: stale write; support: 3)
- D3 — Poison jobs stop after five retries
   (verified by: retry five; support: 3)

## Dependency order

**Critical path:** M1.P1.L1 → M2.P1.L1
**Can run in parallel:** level 1: M1.P1.L1 · level 2: M2.P1.L1

## Milestones

### M1 — Durable enqueue

**Goal:** Recover accepted jobs
**Serves:** D1

#### Phase M1.P1 — Build

- [ ] M1.P1.L1 — Persist jobs before acknowledging enqueue (owner: Developer; needs: Host available; after: ; done: D1; risk: Database failover is not yet tested)

### M2 — Worker recovery

**Goal:** Reject stale commits and bound retries
**Serves:** D2, D3

#### Phase M2.P1 — Notify

- [ ] M2.P1.L1 — Fence writes and quarantine poison jobs (owner: Operator; needs: Durable job table available; after: M1.P1.L1; done: D2, D3; risk: Poison jobs can exhaust storage)

## Risks addressed

- **Stale worker can commit twice:** Stale worker can commit twice. Raised by not recorded. fixed: Fence writes with a lease token.
- **Poison jobs exhaust capacity:** Retries can fill the job table. Raised by not recorded. fixed: Stop after five retries; quarantine.

## Risks still open

- **One database can fail:** One database stops every worker. Raised by not recorded. accepted: Test failover before release.

Checks passed: 4/4.

## How this was produced

- **Members:** claude, gemini, openai
- **Cost:** $0.0000
- **Date:** 2026-12-02
- **Session:** not recorded

## Appendix: evidence and provenance

<details>
<summary>Evidence and provenance</summary>

- **Contest ID:** `01a23659-dcd4-7658-9abb-ef3c97e09875`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a23659-dcd4-7658-9abb-ef3c97e09875`.

### Appendix from the PRD

#### Checks

- Every line maps to DoD: true
- Every DoD item served: true
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD:

#### Provenance

- Durable enqueue: gemini — From member tree
- Worker recovery: gemini — From member tree

</details>
