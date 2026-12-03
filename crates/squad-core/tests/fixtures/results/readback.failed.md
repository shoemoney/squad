# readback

member5 could not complete a reply; that reply did not contribute to the
result. Complete with 3 open items. 3 open questions to settle before
building from this spec.

## Complete record

Complete with 3 open items

- For how long?
- When?
- Who initiates retries?

# READBACK

Result: no readings chosen

## Final spec

The service retains records. The operator deletes backups. The client retries requests.

## Convergence

| Round | Version | Readings | Entries | Resolved | Open | Cut |
| ----- | ------- | -------- | ------- | -------- | ---- | --- |
| 1     | 1       | 5        | 3       | 0        | 3    | 0   |

## Round 1

### Spec version 1

The service retains records. The operator deletes backups. The client retries requests.

### Reader 1 · @member0

Implement retention

- A record is saved → Keep it (source: The service retains records.)
### Reader 2 · @member2

Implement retention

- A record is saved → Keep it (source: The service retains records.)
### Reader 3 · @member1

Implement retention

- A record is saved → Keep it (source: The service retains records.)
### Reader 4 · @member4

Implement retention

- A record is saved → Keep it (source: The service retains records.)
### Reader 5 · @member3

Implement retention

- A record is saved → Keep it (source: The service retains records.)
### 1. For how long?

> The service retains records.

Records expire or persist

- a. Retain for thirty days — @member0
- b. Retain forever — @member2

Chosen meaning: OPEN
### 2. When?

> The operator deletes backups.

Backup lifetime differs

- a. Delete daily — @member0
- b. Delete on request — @member2

Chosen meaning: OPEN
### 3. Who initiates retries?

> The client retries requests.

Duplicate side effects may be automatic or manually initiated

- a. Retry automatically — @member0
- b. Retry only on request — @member2

Chosen meaning: OPEN
Skipped interpretation: @member5


## Run details

> Squad /export · complete transcript and evidence. For the shareable result, run /save.
### Human raw answers

### Call failure details · member5

Code: PROVIDER_ERROR; status: 503
