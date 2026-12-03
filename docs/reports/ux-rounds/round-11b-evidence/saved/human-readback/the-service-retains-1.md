# Readback: The service retains records. The operator deletes backups. The client retries requests.

Complete with 3 open items. 3 open questions to settle before building
from this spec.

## Full result

**Complete with 3 open items**

- For how long?
- When?
- Who initiates retries?

### Final spec

The service retains records. The operator deletes backups. The client retries requests.

### Convergence

| Round | Version | Readings | Entries | Resolved | Open | Cut |
| ----- | ------- | -------- | ------- | -------- | ---- | --- |
| 1     | 1       | 4        | 3       | 0        | 3    | 0   |

## Supporting evidence

### 1. For how long?

> The service retains records.

Records expire or persist

- a. Retain for thirty days — @member2
- b. Retain forever — @member0

Chosen meaning: OPEN

### 2. When?

> The operator deletes backups.

Backup lifetime differs

- a. Delete daily — @member2
- b. Delete on request — @member0

Chosen meaning: OPEN

### 3. Who initiates retries?

> The client retries requests.

Duplicate side effects may be automatic or manually initiated

- a. Retry automatically — @member2
- b. Retry only on request — @member0

Chosen meaning: OPEN

## Run details

### How this was produced

- **Members:** member0, member1, member2, perplexity
- **Cost:** $0.0005
- **Date:** 2026-12-03
- **Session:** 01a23d93-da21-701d-b16f-18495bc64f1f

- **Contest ID:** `01a23d93-e63e-7794-a25e-8b479397f7fd`
- **Complete transcript and evidence:** in the original room, run `/export readback 01a23d93-e63e-7794-a25e-8b479397f7fd`.
