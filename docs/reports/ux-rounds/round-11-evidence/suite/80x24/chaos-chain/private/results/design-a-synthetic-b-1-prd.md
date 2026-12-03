# Status page

A PRD for “Status page” with 2 milestones and 3 definition-of-done
items. Checks have findings; review the PRD structure checks below.
member1 could not complete a reply; that reply did not contribute to the
result.

## Overview

A hosted public page with alerts.

## Requirements

- Public page is reachable
- Outage alerts reach operators
- History persists after restart

## Definition of done

- Done item 1 — Public page is reachable (verified by: HTTP request; support: 5 members)
- Done item 2 — Outage alerts reach operators (verified by: Simulated outage; support: 5 members)
- Done item 3 — History persists after restart (verified by: Restart test; support: 5 members)

## Dependency order

**Critical path:** Task 1 → Task 2

**Can run in parallel:**
- Level 1: Task 1
- Level 2: Task 2

## Milestones

### Milestone 1 — Foundation

**Goal:** Serve status
**Serves:** Done item 1

#### Phase 1 of milestone 1 — Build

- [ ] Task 1 — Deploy the public status page (owner: Developer; needs: Host available; after: No prerequisites; done: Done item 1; risk: Host outage)

### Milestone 2 — Alerts

**Goal:** Notify operators
**Serves:** Done item 2

#### Phase 1 of milestone 2 — Notify

- [ ] Task 2 — Deliver outage alerts (owner: Operator; needs: Page available; after: Task 1; done: Done item 2; risk: Delivery failure)

## Risks addressed

- **Unauthenticated arbitrary requests:** Any outsider submits requests. Raised by member0, member1, member3, perplexity. fixed: requests now require authorization.
- **Unauthenticated requests expose records:** The supplied plan does not bound demand or prove its release checks under load. Raised by member1, member2, member3, perplexity. The full revision now requires an explicit release check.

## Risks still open

- **Capacity can still fail under bursts:** The supplied plan does not bound demand or prove its release checks under load. Raised by member1, member2, member3, perplexity. Raised after revision; not yet handled.


## Validation checks

#### Checks

- Every line maps to DoD: true
- Every DoD item served: false
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: Done item 3

#### Provenance

- Foundation: member1 — From member tree
- Alerts: member1 — From member tree

## Run details

### How this was produced

- **Members:** member0, member1, member2, member3, perplexity
- **Cost:** $0.00
- **Date:** 2026-12-03
- **Session:** 01a23d77-25f0-7520-a1c7-7db2d6c95395

- **Contest ID:** `01a23d77-85ea-70a7-86db-5f1d96f3b6c5`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a23d77-85ea-70a7-86db-5f1d96f3b6c5`.
