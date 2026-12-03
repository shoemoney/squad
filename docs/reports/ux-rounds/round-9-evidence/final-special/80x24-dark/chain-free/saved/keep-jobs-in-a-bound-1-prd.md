# Status page

## Overview

A hosted public page with alerts.

## Requirements

- Public page is reachable
- Outage alerts reach operators
- History persists after restart

## Definition of done

- D1 — Public page is reachable (verified by: HTTP request; support: 5)
- D2 — Outage alerts reach operators (verified by: Simulated outage; support: 5)
- D3 — History persists after restart (verified by: Restart test; support: 5)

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

## Risks addressed

- **Unauthenticated arbitrary requests:** Any outsider submits requests. Raised by member0, member1, member2, member3, perplexity. fixed: requests now require authorization.
- **Unauthenticated requests expose records:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, member3, perplexity. The full revision now requires an explicit release check.

## Risks still open

- **Capacity can still fail under bursts:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, member3, perplexity. Raised after revision; not yet handled.

Checks have findings; see Appendix → Checks.

## How this was produced

- **Members:** member0, member1, member2, member3, perplexity
- **Cost:** $0.0005
- **Date:** 2026-12-03
- **Session:** not recorded

## Appendix: evidence and provenance

<details>
<summary>Evidence and provenance</summary>

- **Contest ID:** `01a23939-7d75-7196-9e5c-ddd159e134a3`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a23939-7d75-7196-9e5c-ddd159e134a3`.

### Appendix from the PRD

#### Checks

- Every line maps to DoD: true
- Every DoD item served: false
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: D3

#### Provenance

- Foundation: perplexity — From member tree
- Alerts: perplexity — From member tree

</details>
