# Status page

A PRD for “Status page” with 2 milestones and 3 definition-of-done
items. Checks have findings; review the PRD structure checks below.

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

- [ ] Task 1

  > Deploy the public status page

  Owner:

  > Developer

  Needs:

  > Host available

  Risk:

  > Host outage

  (after: No prerequisites; serves: Done item 1)

### Milestone 2 — Alerts

**Goal:** Notify operators
**Serves:** Done item 2

#### Phase 1 of milestone 2 — Notify

- [ ] Task 2

  > Deliver outage alerts

  Owner:

  > Operator

  Needs:

  > Page available

  Risk:

  > Delivery failure

  (after: Task 1; serves: Done item 2)

## Open questions

None recorded.

## Risks addressed

- **Unauthenticated arbitrary requests:** Any outsider submits requests. Raised by member0, member1, member2. fixed: requests now require authorization.
- **Unauthenticated requests expose records:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, member3, member4. The full revision now requires an explicit release check.

## Risks still open

- **Capacity can still fail under bursts:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, member3, member4. Raised after revision; not yet handled.


## Validation checks

#### Single-source done items

None.

#### Checks

- Every line maps to DoD: true
- Every DoD item served: false
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: Done item 3

#### Provenance

- Foundation: member3 — From member tree
- Alerts: member3 — From member tree

#### Accepted review evidence

##### Review 1 by member2

Review perspective: attack

Supplied quotation:

````markdown
Deploy the public status page
````

Comment:

````markdown
Clarify verification
````

##### Review 2 by member2

The supplied quotation did not match the reviewed document; it is not anchored evidence.

Review perspective: attack

Supplied quotation:

````markdown
This quote does not exist anywhere
````

Comment:

````markdown
Dropped
````

##### Review 3 by member0

Review perspective: gaps

Supplied quotation:

````markdown
Deploy the public status page
````

Comment:

````markdown
Clarify verification
````

##### Review 4 by member0

The supplied quotation did not match the reviewed document; it is not anchored evidence.

Review perspective: gaps

Supplied quotation:

````markdown
This quote does not exist anywhere
````

Comment:

````markdown
Dropped
````

##### Review 5 by member4

Review perspective: gaps

Supplied quotation:

````markdown
Deploy the public status page
````

Comment:

````markdown
Clarify verification
````

##### Review 6 by member4

The supplied quotation did not match the reviewed document; it is not anchored evidence.

Review perspective: gaps

Supplied quotation:

````markdown
This quote does not exist anywhere
````

Comment:

````markdown
Dropped
````

##### Review 7 by member3

Review perspective: attack

Supplied quotation:

````markdown
Deploy the public status page
````

Comment:

````markdown
Clarify verification
````

##### Review 8 by member3

The supplied quotation did not match the reviewed document; it is not anchored evidence.

Review perspective: attack

Supplied quotation:

````markdown
This quote does not exist anywhere
````

Comment:

````markdown
Dropped
````

##### Review 9 by member1

Review perspective: readback

Supplied quotation:

````markdown
Deploy the public status page
````

Comment:

````markdown
Clarify verification
````

Build readback:

````markdown
Build the status page and alerts.
````

##### Review 10 by member1

The supplied quotation did not match the reviewed document; it is not anchored evidence.

Review perspective: readback

Supplied quotation:

````markdown
This quote does not exist anywhere
````

Comment:

````markdown
Dropped
````

Build readback:

````markdown
Build the status page and alerts.
````

#### Accepted final requirements evidence

##### Review 1 by member1

Proposed requirement:

````markdown
Add operations guide
````

Rationale:

````markdown
Make operations repeatable
````

Proposed owner:

````markdown
Operator
````

Risk:

````markdown
Missing documentation
````

##### Review 2 by member0

Proposed requirement:

````markdown
Add operations guide
````

Rationale:

````markdown
Make operations repeatable
````

Proposed owner:

````markdown
Operator
````

Risk:

````markdown
Missing documentation
````

##### Review 3 by member3

Proposed requirement:

````markdown
Add operations guide
````

Rationale:

````markdown
Make operations repeatable
````

Proposed owner:

````markdown
Operator
````

Risk:

````markdown
Missing documentation
````

##### Review 4 by member2

Proposed requirement:

````markdown
Add operations guide
````

Rationale:

````markdown
Make operations repeatable
````

Proposed owner:

````markdown
Operator
````

Risk:

````markdown
Missing documentation
````

##### Review 5 by member4

Proposed requirement:

````markdown
Add operations guide
````

Rationale:

````markdown
Make operations repeatable
````

Proposed owner:

````markdown
Operator
````

Risk:

````markdown
Missing documentation
````

## Run details

### How this was produced

- **Members:** member0, member1, member2, member3, member4
- **Cost:** $0.0022
- **Date:** 2026-12-04

Reference: `/export bass_ackwards_prd 01a23e7b-0520-76ed-902e-96c76b47e39b` (in the original room)
