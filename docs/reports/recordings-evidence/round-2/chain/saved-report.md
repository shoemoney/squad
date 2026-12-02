<!-- Squad /save · shareable result. For the complete transcript and evidence, run /export bass_ackwards_prd in the original room for its latest contest; see the appendix for this exact contest. -->
# Bass ackwards prd: Original question: Design a job queue that survives a crash  Current best version: ## Crash-safe job queue Use…

## Result

A PRD for “Crash-safe Job Queue” with 2 milestones and 3 definition-of-done items. Checks passed: 4/4.

## Full result

### Crash-safe Job Queue

Checks passed: 4/4.

**End result:** Original question:
Design a job queue that survives a crash

Current best version:

### Crash-safe job queue

Use durable Postgres jobs, fenced leases, idempotency keys and bounded retries.
Test failover before production; one database remains a shared risk.

Finding ledger (fixed, surviving and deliberately accepted):

Saved evidence 1:
{"detail":{"blastRadius":"Accepted jobs","challengeRejection":null,"exploit":"Durable claims and replay; stale workers still need fencing.","findingId":"f1","likelihood":"likely","mitigation":"Fence writes with a monotonically increasing lease token.","rebuttalStatus":"survived","residual":"Requires a crash-injection test.","severity":"high","sourceVectorIds":["6339e9fb","6e6c7029"],"title":"Stale worker can commit twice"},"handling":"fixed: Fence writes with a monotonically increasing lease token.","id":"F1","source":"01a235aa","status":"fixed"}

Saved evidence 2:
{"detail":{"blastRadius":"Accepted jobs","challengeRejection":null,"exploit":"Log survives process failure, but a lost disk loses all jobs.","findingId":"f2","likelihood":"likely","mitigation":"Cap retries at five and enforce a bounded dead-letter queue.","rebuttalStatus":"survived","residual":"Requires a crash-injection test.","severity":"high","sourceVectorIds":["1e361890","28c90230"],"title":"Poison jobs exhaust capacity"},"handling":"fixed: Cap retries at five and enforce a bounded dead-letter queue.","id":"F2","source":"01a235aa","status":"fixed"}

Saved evidence 3:
{"detail":{"blastRadius":"Accepted jobs","challengeRejection":null,"exploit":"Snapshot gaps and delete-on-claim lose accepted jobs.","findingId":"f3","likelihood":"likely","mitigation":"Document the recovery-point objective and test failover.","rebuttalStatus":"survived","residual":"Requires a crash-injection test.","severity":"high","sourceVectorIds":["22fcece6","559d8787"],"title":"Single database is a failure domain"},"handling":"accepted: Document the recovery-point objective and test failover.","id":"F3","source":"01a235aa","status":"accepted"}

Saved evidence 4:
{"detail":{"alreadyRaised":17,"memberCount":3,"occurrences":[{"afterRevision":false,"evidence":"No failover drill proves the recovery-point objective.","member":"claude","round":1},{"afterRevision":false,"evidence":"No failover drill proves the recovery-point objective.","member":"openai","round":1},{"afterRevision":false,"evidence":"No failover drill proves the recovery-point objective.","member":"gemini","round":1},{"afterRevision":false,"evidence":"No failover drill proves the recovery-point objective.","member":"claude","round":2},{"afterRevision":false,"evidence":"No failover drill proves the recovery-point objective.","member":"gemini","round":2},{"afterRevision":false,"evidence":"No failover drill proves the recovery-point objective.","member":"openai","round":2},{"afterRevision":false,"evidence":"No failover drill proves the recovery-point objective.","member":"claude","round":3},{"afterRevision":false,"evidence":"No failover drill proves the recovery-point objective.","member":"gemini","round":3},{"afterRevision":false,"evidence":"No failover drill proves the recovery-point objective.","member":"openai","round":3},{"afterRevision":true,"evidence":"No failover drill proves the recovery-point objective.","member":"openai","round":1},{"afterRevision":true,"evidence":"No failover drill proves the recovery-point objective.","member":"gemini","round":1},{"afterRevision":true,"evidence":"No failover drill proves the recovery-point objective.","member":"claude","round":1},{"afterRevision":true,"evidence":"No failover drill proves the recovery-point objective.","member":"openai","round":2},{"afterRevision":true,"evidence":"No failover drill proves the recovery-point objective.","member":"gemini","round":2},{"afterRevision":true,"evidence":"No failover drill proves the recovery-point objective.","member":"claude","round":2},{"afterRevision":true,"evidence":"No failover drill proves the recovery-point objective.","member":"openai","round":3},{"afterRevision":true,"evidence":"No failover drill proves the recovery-point objective.","member":"gemini","round":3},{"afterRevision":true,"evidence":"No failover drill proves the recovery-point objective.","member":"claude","round":3}],"reasonId":"R1","severity":"high","status":"survived","title":"Failover can replay acknowledged work"},"handling":"Fencing, retry caps and a release failover test are explicit.","id":"F4","source":"01a235aa","status":"surviving"}

Saved evidence 5:
{"detail":{"alreadyRaised":17,"memberCount":3,"occurrences":[{"afterRevision":false,"evidence":"A crashed handler can be retried after its external write.","member":"claude","round":1},{"afterRevision":false,"evidence":"A crashed handler can be retried after its external write.","member":"openai","round":1},{"afterRevision":false,"evidence":"A crashed handler can be retried after its external write.","member":"gemini","round":1},{"afterRevision":false,"evidence":"A crashed handler can be retried after its external write.","member":"claude","round":2},{"afterRevision":false,"evidence":"A crashed handler can be retried after its external write.","member":"gemini","round":2},{"afterRevision":false,"evidence":"A crashed handler can be retried after its external write.","member":"openai","round":2},{"afterRevision":false,"evidence":"A crashed handler can be retried after its external write.","member":"claude","round":3},{"afterRevision":false,"evidence":"A crashed handler can be retried after its external write.","member":"gemini","round":3},{"afterRevision":false,"evidence":"A crashed handler can be retried after its external write.","member":"openai","round":3},{"afterRevision":true,"evidence":"A crashed handler can be retried after its external write.","member":"openai","round":1},{"afterRevision":true,"evidence":"A crashed handler can be retried after its external write.","member":"gemini","round":1},{"afterRevision":true,"evidence":"A crashed handler can be retried after its external write.","member":"claude","round":1},{"afterRevision":true,"evidence":"A crashed handler can be retried after its external write.","member":"openai","round":2},{"afterRevision":true,"evidence":"A crashed handler can be retried after its external write.","member":"gemini","round":2},{"afterRevision":true,"evidence":"A crashed handler can be retried after its external write.","member":"claude","round":2},{"afterRevision":true,"evidence":"A crashed handler can be retried after its external write.","member":"openai","round":3},{"afterRevision":true,"evidence":"A crashed handler can be retried after its external write.","member":"gemini","round":3},{"afterRevision":true,"evidence":"A crashed handler can be retried after its external write.","member":"claude","round":3}],"reasonId":"R2","severity":"high","status":"survived","title":"Side effects need idempotency"},"handling":"Fencing, retry caps and a release failover test are explicit.","id":"F5","source":"01a235aa","status":"surviving"}
Preserve fixed changes and accepted-risk rationales. Retain unresolved risks as open requirements with verification steps.

**Starting point:** Not stated.

### Overview

Durable jobs, fenced leases and bounded retries. Failover remains an open release risk.

### Definition of done

- D1 — Acknowledged jobs survive a worker crash (verified by: Kill worker after durable enqueue; support: 3)
- D2 — Stale lease tokens cannot commit results (verified by: Expire lease then attempt stale write; support: 3)
- D3 — Poison jobs stop after five retries (verified by: Crash the handler five times; verify quarantine; support: 3)

### Dependency order

**Critical path:** M1.P1.L1 → M2.P1.L1
**Can run in parallel:** level 1: M1.P1.L1 · level 2: M2.P1.L1

### Milestones

#### M1 — Durable enqueue

**Goal:** Recover accepted jobs
**Serves:** D1

##### Phase M1.P1 — Build

- [ ] M1.P1.L1 — Persist jobs before acknowledging enqueue (owner: Developer; needs: Host available; after: ; done: D1; risk: Database failover is not yet tested)

#### M2 — Worker recovery

**Goal:** Reject stale commits and bound retries
**Serves:** D2, D3

##### Phase M2.P1 — Notify

- [ ] M2.P1.L1 — Fence writes and quarantine poison jobs (owner: Operator; needs: Durable job table available; after: M1.P1.L1; done: D2, D3; risk: Poison jobs can exhaust storage)

## How this was produced

- **Members:** claude, gemini, openai
- **Cost:** $0.0000
- **Date:** 2026-12-02
- **Session:** not recorded

## Appendix: evidence and provenance

- **Contest ID:** `01a235aa-aefc-718e-b514-3084849c10e7`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a235aa-aefc-718e-b514-3084849c10e7`.

### Appendix from the PRD

#### Checks

- Every line maps to DoD: true
- Every DoD item served: true
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD:

#### Provenance

- Durable enqueue: openai — From member tree
- Worker recovery: openai — From member tree
