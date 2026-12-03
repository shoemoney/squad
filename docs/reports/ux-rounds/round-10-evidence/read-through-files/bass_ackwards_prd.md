# Status page

A PRD for “Status page” with 2 milestones and 3 definition-of-done
items. Checks have findings; review the checks below.

## Overview

A hosted public page with alerts.

## Requirements

- Public page is reachable
- Outage alerts reach operators
- History persists after restart

## Definition of done

- Done item 1 — Public page is reachable (verified by: HTTP request; support: 4 members)
- Done item 2 — Outage alerts reach operators (verified by: Simulated outage; support: 4 members)
- Done item 3 — History persists after restart (verified by: Restart test; support: 4 members)

## Dependency order

**Critical path:** Task 1 → Task 2
**Can run in parallel:** level 1: Task 1 · level 2: Task 2

## Milestones

### Milestone 1 — Foundation

**Goal:** Serve status
**Serves:** Done item 1

#### Phase 1 of milestone 1 — Build

- [ ] Task 1 — Deploy the public status page (owner: Developer; needs: Host available; after: ; done: Done item 1; risk: Host outage)

### Milestone 2 — Alerts

**Goal:** Notify operators
**Serves:** Done item 2

#### Phase 1 of milestone 2 — Notify

- [ ] Task 2 — Deliver outage alerts (owner: Operator; needs: Page available; after: Task 1; done: Done item 2; risk: Delivery failure)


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

- **Members:** member0, member1, member2, perplexity
- **Cost:** $0.0004
- **Date:** 2026-12-03
- **Session:** not recorded

- **Contest ID:** `01a23a79-0bed-779b-9137-ec602c6ff4ba`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a23a79-0bed-779b-9137-ec602c6ff4ba`.
