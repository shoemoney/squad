# Durable replacement and human price repairs

## 1. Durable replacement labels

Both durable_ordinary_replacement_restore_{80x24,120x36} fail first at the
completed successor's real reopen: Core supplies Idle/None Presence and the
predecessor loses its replacement label. The tests seed actual committed
failover groups and their matching SQL replacedBy links, then use RoomHandle
shutdown/reopen, real startup recovery, public state/history, the adapter and
Session.restore. Live and restored A→B and A→B→C checkpoints cover Completed,
Running and Failed successors. Current live failure recovery stays exact;
historical banners stay dismissed, failed history stays saved, and unrelated
q2 work remains visible at both sizes.

The readonly member projection selects the last started durable work and follows
its exact atomic failover group, independently of ephemeral Presence. Newer
actual work supersedes the old label; future queued jobs do not. No schema,
adapter, Session reducer or accounting change is needed: production restore
loads the complete event history through room_adapter::history.

A further fail-first check catches stale Running history after real startup
recovery requeues the successor. Thinking now requires its authoritative
Presence work ID as well as live work ownership. The successor remains ready
with q1 after reopen. Both new tests and the existing replacement9, ordinary
failure4 and participants5 pass20 tests. Fmt passes. Logs:
/tmp/paid-r8-lineage-red.log, /tmp/paid-r8-lineage-requeued-red.log and
/tmp/paid-r8-lineage-green.log.

Merged the integrator's18be8d6d0/be8d5e1a6 fixture adaptations, unchanged, in
45b897cdc. Their runtime rerun and remaining formatter/golden/wording work are
pending; this is a checkpoint, not a final head.

unverified
