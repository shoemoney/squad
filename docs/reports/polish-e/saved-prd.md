# Status page

A hosted public page with alerts.

## Overview

A hosted public page with alerts.

## Requirements

- Public status page remains reachable
- Outage alerts reach the operator
- Recovery is verified before release

## Definition of done

- D1 — Public status page remains reachable (verified by: Inspection; support: 2)
- D2 — Outage alerts reach the operator (verified by: Inspection; support: 2)
- D3 — Recovery is verified before release (verified by: Inspection; support: 2)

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

- **Lost alerts:** Alerts can be lost Raised by alpha. Persist alerts before sending.

## Risks still open

- **Host outage:** One host can fail Raised by beta. Accepted: test recovery before launch.

Checks have findings; see Appendix → Checks.

## How this was produced

- **Members:** not recorded
- **Cost:** not recorded
- **Date:** not recorded
- **Session:** not recorded

## Appendix: evidence and provenance

<details>
<summary>Evidence and provenance</summary>

- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd`.

### Appendix from the PRD

#### Checks

- Every line maps to DoD: true
- Every DoD item served: false
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: D3

</details>
