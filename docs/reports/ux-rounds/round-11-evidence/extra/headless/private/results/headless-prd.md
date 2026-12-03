# Status page

A PRD with 2 milestones and 3 acceptance checks.
Checks have findings; review the PRD structure checks below.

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

## Open questions

## Risks addressed
- **Unauthenticated arbitrary requests:** Any outsider submits requests. Raised by member0, member1, member2, member3, perplexity. fixed: requests now require authorization.
- **Unauthenticated requests expose records:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, member3, perplexity. The full revision now requires an explicit release check.

## Risks still open
- **Capacity can still fail under bursts:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, member3, perplexity. Raised after revision; not yet handled.

## Appendix

### Single-source done items

### Checks
- Every line maps to DoD: true
- Every DoD item served: false
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: Done item 3

### Provenance

- Foundation: perplexity — From member tree
- Alerts: perplexity — From member tree

### Changes after review


### Last must-haves

