> 📚 Historical record (2026-12-03); describes the project as it was then. For current guidance see [the living documentation](../../../../demo/walkthrough.md).

# Crash-safe Job Queue

A PRD for “Crash-safe Job Queue” with 2 milestones and 3
definition-of-done items. Checks passed: 4/4.

## Overview

Save jobs. Fence writes. Bound retries.

## Requirements

- Accepted jobs survive a crash

- Stale leases cannot commit

- Poison jobs stop after five retries

## Definition of done

- Done item 1 — Accepted jobs survive a crash
   (verified by: crash worker; support: 3 members)
- Done item 2 — Stale leases cannot commit
   (verified by: stale write; support: 3 members)
- Done item 3 — Poison jobs stop after five retries
   (verified by: retry five; support: 3 members)

## Dependency order

**Critical path:** Task 1 → Task 2
**Can run in parallel:** level 1: Task 1 · level 2: Task 2

## Milestones

### Milestone 1 — Durable enqueue

**Goal:** Recover accepted jobs
**Serves:** Done item 1

#### Phase 1 of milestone 1 — Build

- [ ] Task 1 — Persist jobs before acknowledging enqueue (owner: Developer; needs: Host available; after: ; done: Done item 1; risk: Database failover is not yet tested)

### Milestone 2 — Worker recovery

**Goal:** Reject stale commits and bound retries
**Serves:** Done item 2, Done item 3

#### Phase 1 of milestone 2 — Notify

- [ ] Task 2 — Fence writes and quarantine poison jobs (owner: Operator; needs: Durable job table available; after: Task 1; done: Done item 2, Done item 3; risk: Poison jobs can exhaust storage)

## Risks addressed

- **Stale worker can commit twice**. Raised by claude, gemini. fixed: Fence writes with a lease token.
- **Poison jobs exhaust capacity:** Retries can fill the job table. Raised by claude, openai. fixed: Stop after five retries; quarantine.

## Risks still open

- **One database can fail:** One database stops every worker. Raised by gemini, openai. accepted: Test failover before release.
- **Failover may replay accepted work:** No drill proves that failover is safe. Raised by claude, gemini, openai. Fencing and retry caps are explicit.
- **Side effects need idempotency:** A retry may repeat an external write. Raised by claude, gemini, openai. Fencing and retry caps are explicit.


## Validation checks

#### Checks

- Every line maps to DoD: true
- Every DoD item served: true
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD:

#### Provenance

- Durable enqueue: openai — From member tree
- Worker recovery: openai — From member tree

## Run details

### How this was produced

- **Members:** claude, gemini, openai
- **Cost:** $0.00
- **Date:** 2026-12-03
- **Session:** not recorded

- **Contest ID:** `01a23a2d-61c5-71a5-9fdf-27194804e124`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a23a2d-61c5-71a5-9fdf-27194804e124`.
