> 📚 Historical record (2026-11-30); describes the project as it was then. For current guidance see [the living documentation](../../README.md).

# Barrier replay CI race

Investigated main `84f98c0` on Linux dev3, with `CARGO_BUILD_JOBS=12`.
The failure is a test race: the champion is visible in SQLite before the
same router operation commits its final budget refresh. Observing the champion
row does not mean that operation has finished.

## Captured failure

With the original assertions and 600 ms delay intact, diagnostic probes selected
all events with `seq > total` immediately before shutdown, after shutdown, after
open, and after the 600 ms delay. The first numbered failure in the 24-copy
contention batch was iteration 521 (`125 != 124`). The identical row was
already present at the **before shutdown** probe:

```text
seq: 125
id: 01a22b4f-d44d-7265-bb63-919455febec4
kind: budget.state
room: main
epoch: 1
sender: system
recipients: ["me"]
correlation_id: 01a22b4f-d39e-7629-8bf3-572bb0154744
causation_id:   01a22b4f-d39e-7629-8bf3-572bb0154744
created_at:  2026-11-30T07:16:21.709030001+00:00
accepted_at: 2026-11-30T07:16:21.708924977+00:00
commit_start_seq: 125; commit_index: 0; commit_size: 1
payload: {"day":"2026-11-30","estimatedUsd":0.0,"limitUsd":20.0,
          "reservedUsd":0.0,"spentUsd":0.000315,"unknownCalls":0,
          "unresolvedAttempts":0}
```

Boundary probes (elapsed since the baseline count/artifact reads):

```text
before shutdown:  +2.060179 ms; 2026-11-30T07:16:21.716749134Z
shutdown returned: +44.228198 ms; 2026-11-30T07:16:21.758917915Z
open returned:     +99.474924 ms; 2026-11-30T07:16:21.814163730Z
after 600 ms:      +717.897756 ms; 2026-11-30T07:16:22.432586982Z
```

The row was created about 7.7 ms before the before-shutdown probe. It had
committed between the original event count and that probe. This excludes both
a duplicate from replay and a marker emitted on every reopen for this failure.
The origin is the first router operation's post-engine budget refresh in
`router/mod.rs`, after terminal engine work releases unused reservations.

## Synchronization

The tournament helper subscribes before submission and waits for the committed
champion feed item. The bus publishes only after `Router::process` returns,
including the final budget refresh. This also synchronizes the accounting test
that shares the helper.

The replay test shuts down before taking its baseline. Shutdown joins workers,
finishes accounting and drains/closes the SQLite writer. After reopening and
awaiting readiness/recovery, it shuts down again before checking the exact total
of **all** events, kinds, artifact count and duplicate projections. No event
kind is newly exempted. A temporary product mutation emitted the latest persisted budget event again
during `RoomHandle` startup (only when a prior budget row existed). The fixed
test failed its exact total assertion with `126 != 125`, exit 101. The mutation
was removed, and all four tests in this file passed with the fix.

The other sleep was the 20 ms polling interval in the champion database
predicate wait. Replacing that wait with feed publication removes the now-unused
polling helper and its sleep too. No fixed-duration waits remain in this file.

No evidence links this race to the earlier offline-fixture timeouts under memory
pressure. Contention makes this inter-transaction observation race easier to
hit, but the captured failure contains completed work and a legitimate budget
refresh, rather than a provider or fixture timeout.

## Baseline repetitions

All repetitions ran the single test executable with its original assertions,
plus diagnostic row queries. Parallel copies used separate temporary stores.
The following batches completed before replacing that executable:

| Batch | Runs | Failures | First numbered failure |
| --- | ---: | ---: | ---: |
| Serial | 300 | 0 | — |
| Eight parallel copies, overlapping 32 stress-ng CPU workers | 300 | 0 | — |
| 24 parallel copies | 1,200 | 4 | 521 |
| 16 parallel copies pinned to CPU 0–3 | 1,000 | 76 | 99 |

The batches overlapped; iteration numbers are batch-local, not a claimed global
wall-clock failure order. Every extra row captured across the 80 failures was
`budget.state`; the first-row evidence above is from the 24-copy batch.

After the fix and removal of the replay mutation, all four tests in this file
passed. The single replay test then passed 300/300 serial repetitions and
1,000/1,000 repetitions with sixteen copies pinned to CPU 0–3, with zero failures.
