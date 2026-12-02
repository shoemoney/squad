# Status page

## Overview
A hosted public page with alerts.

## Requirements
- Public page is reachable
- Outage alerts reach operators
- History persists after restart

## Definition of done
- D1 — Public page is reachable (verified by: HTTP request; support: 6)
- D2 — Outage alerts reach operators (verified by: Simulated outage; support: 6)
- D3 — History persists after restart (verified by: Restart test; support: 6)

## Dependency order
**Critical path:** M1.P1.L1 → M2.P1.L1
**Can run in parallel:** level 1: M1.P1.L1 · level 2: M2.P1.L1

## Milestones

### M1 — Foundation
**Goal:** Serve status
**Serves:** D1

#### Phase M1.P1 — Build
- [ ] M1.P1.L1 — Deploy the public status page (owner: Developer; needs: Host available; after: ; done: D1; risk: Host outage)

### M2 — Alerts
**Goal:** Notify operators
**Serves:** D2

#### Phase M2.P1 — Notify
- [ ] M2.P1.L1 — Deliver outage alerts (owner: Operator; needs: Page available; after: M1.P1.L1; done: D2; risk: Delivery failure)

## Open questions

## Risks addressed
- **Unauthenticated arbitrary requests:** Any outsider submits requests. Raised by member0, member1, member2, member3, member4, member5. fixed: requests now require authorization.
- **Unauthenticated requests expose records:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, member3, member4, member5. The full revision now requires an explicit release check.

## Risks still open
- **Capacity can still fail under bursts:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, member3, member4, member5. Raised after revision; not yet handled.

Checks have findings; see Appendix → Checks.

## Appendix

### Single-source done items

### Checks
- Every line maps to DoD: true
- Every DoD item served: false
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: D3

### Provenance

- Foundation: member3 — From member tree
- Alerts: member3 — From member tree

### Changes after review


### Last must-haves

