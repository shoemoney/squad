# Readback: The service retains records. The operator deletes backups. The client retries requests.

## Result

Complete with 3 open items. 3 open questions to settle before building from this spec.

## Full result

**Complete with 3 open items**

- For how long?
- When?
- Who initiates retries?

### Final spec

The service retains records. The operator deletes backups. The client retries requests.

### Convergence

| Round | Version | Readings | Entries | Resolved | Open | Cut |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | 4 | 3 | 0 | 3 | 0 |

## How this was produced

- **Members:** member0, member1, member2, perplexity
- **Cost:** $0.0001
- **Date:** 2026-12-02
- **Session:** not recorded

## Appendix: evidence and provenance

<details>
<summary>Evidence and provenance</summary>

- **Contest ID:** `01a238b6-8ab7-7775-8a25-7a1169f6ba1f`
- **Complete transcript and evidence:** in the original room, run `/export readback 01a238b6-8ab7-7775-8a25-7a1169f6ba1f`.

### 1. For how long?

> The service retains records.

Records expire or persist

- a. Retain for thirty days — @perplexity
- b. Retain forever — @member2

Chosen meaning: OPEN

### 2. When?

> The operator deletes backups.

Backup lifetime differs

- a. Delete daily — @perplexity
- b. Delete on request — @member2

Chosen meaning: OPEN

### 3. Who initiates retries?

> The client retries requests.

Duplicate side effects may be automatic or manually initiated

- a. Retry automatically — @perplexity
- b. Retry only on request — @member2

Chosen meaning: OPEN

</details>
