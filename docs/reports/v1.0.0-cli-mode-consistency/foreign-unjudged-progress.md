# Protected adapter correction needed

Exploratory reproduction on `29a44c699`: `send '@member0 @member1 $debate D7 compare designs' --yes --json` finishes four successful, billed turns, no work errors, `judgeRequested=false`, and `COMPLETE_UNJUDGED`, yet exits 1 with PROVIDER_ERROR. Evidence: `unjudged-debate-red.json.gz`. This is separate from the judged-mode inventory case.

Exact change for the protected `crates/squad-cli/src/adapter.rs` owner: at lines 469–476, do not classify every CompleteUnjudged as failed. Iterate `(debate_id,status)` rather than only statuses; for CompleteUnjudged, inspect the latest matching DebateState and return failure only if `judge_requested` is true (default to true if history is unavailable). Keep Failed, Stopped, Cancelled, Rejected and Expired failures, and keep the independent failed-work/error checks. This makes deliberately unjudged completion succeed while retaining failure when a requested verdict was not produced. Do not simply remove CompleteUnjudged from the failure list.

No protected adapter edit was made. The configuration consumer inventory retains its original judged-mode success assertions and all exact option values; its zero-price fixture isolates those consumer observations from frozen monetary share exhaustion.

unverified
