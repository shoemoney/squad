# Crash-safe Job Queue

Durable jobs, fenced leases and bounded retries. Failover remains an open release risk.

## Overview

Durable jobs, fenced leases and bounded retries. Failover remains an open release risk.

## Requirements

- Acknowledged jobs survive a worker crash
- Stale lease tokens cannot commit results
- Poison jobs stop after five retries

## Definition of done

- D1 — Acknowledged jobs survive a worker crash (verified by: Kill worker after durable enqueue; support: 3)
- D2 — Stale lease tokens cannot commit results (verified by: Expire lease then attempt stale write; support: 3)
- D3 — Poison jobs stop after five retries (verified by: Crash the handler five times; verify quarantine; support: 3)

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

- **Stale worker can commit twice:** Durable claims and replay; stale workers still need fencing. Raised by not recorded. fixed: Fence writes with a monotonically increasing lease token.
- **Poison jobs exhaust capacity:** Log survives process failure, but a lost disk loses all jobs. Raised by not recorded. fixed: Cap retries at five and enforce a bounded dead-letter queue.

## Risks still open

- **Single database is a failure domain:** Snapshot gaps and delete-on-claim lose accepted jobs. Raised by not recorded. accepted: Document the recovery-point objective and test failover.
- **Failover can replay acknowledged work:** No failover drill proves the recovery-point objective. Raised by claude, gemini, openai. Fencing, retry caps and a release failover test are explicit.
- **Side effects need idempotency:** A crashed handler can be retried after its external write. Raised by claude, gemini, openai. Fencing, retry caps and a release failover test are explicit.

Checks passed: 4/4.

## How this was produced

- **Members:** claude, gemini, openai
- **Cost:** $0.0000
- **Date:** 2026-12-02
- **Session:** not recorded

## Appendix: evidence and provenance

<details>
<summary>Evidence and provenance</summary>

- **Contest ID:** `01a235ee-bb0e-7012-a8cf-263bbb8cc6a9`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a235ee-bb0e-7012-a8cf-263bbb8cc6a9`.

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
