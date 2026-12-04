# Saved documents and guided flow: independent read-only review

Reviewed fetched heads, without building, Cargo, tests, provider requests, repository edits, or pushes.

- Base `origin/main`: `8db7fb8bb0ab9893f0c53d8f3e39776157a474d3`
- Change 1 `fix/v1.0.0-saved-documents`: `ccff83c082bbd7982528ddbd335ff55ea9a8f7e0`
- Change 2 `fix/v1.0.0-integration-r10b-reconcile`: `003b990a1e46945f7b79a5bf1b5c544bad3503a4`
- Also fetched `wip/batch-19-frozen`: `97b1a2184f59c3f4ae465ca673e078fb6024e694`

Line numbers below refer to the relevant reviewed head, not the checkout of main. Tests described below are proposals; none were executed.

## Change 1: four findings, all certain

### 1. Cost counts accounting snapshots as separate charges (P1; certain)

**Location:** `crates/squad-core/src/export/result.rs:104–116`, particularly line 110 in `metadata`.

**Exact state/input:** A non-peer contest has one successful provider attempt `(work_id=W, attempt=1)` costing $0.10. Its events contain a terminal accounting `UsageRecord` for W/1 with `cost_usd=0.10`, followed by the accepted output's `UsageRecord` for the same W/1, also $0.10. Other attempts can be held constant. Save the contest through the terminal or `squad export <scope> <id> --output result.md`.

**What happens:** This attempt contributes $0.20 to the printed Cost. Delayed reconciliation can add still more snapshots of the same attempt. The map keyed by `(work_id, attempt)` already exists, but its sum replaces the running total only for peer tournaments.

**Evidence/call chain:** `squad-agents/src/agents/mod.rs:422–429` submits terminal accounting before returning output. `squad-core/src/router/executor.rs:51–58` emits that record. Output acceptance emits another merged receipt at `squad-core/src/router/mod.rs:1261–1262`. `stored_usage` explicitly publishes a merged snapshot of the same attempt. The new `document_metadata` embeds this sum; `result::render` prefers it over caller metadata. The former TUI metadata code had the same summation weakness; this change makes it authoritative for the new headless document path too.

**Should happen:** Sum one latest authoritative cost per attempt, including failed attempts; qualify unresolved costs rather than treating snapshots as additional spending.

**Smallest catching test:** Pass two system-sent usage records with the same W/1 and $0.10 to `metadata` for a non-peer contest. Assert `cost_usd == Some(0.10)`. Add a later corrected $0.08 receipt and assert $0.08.

### 2. Actual judge attribution is read from the wrong actor (P2; certain)

**Location:** `crates/squad-core/src/export/result.rs:97–102` in `metadata`; fallback roster at line 132.

**Exact state/input:** A completed Forecast, Census, or other non-Debate, non-peer contest contains real `UsageRecord` events with `sender=System`, `target=Judge`, and `model="vendor/actual-judge"`. Member records likewise have `sender=System` and `target=Member(alpha)`. Save the result; reopen it after changing the configured judge.

**What happens:** `judge` remains `None`, so the generated provenance omits the judge that actually ran. Member usage never populates `members`, so it falls back to preflight/setup participants even when only a subset reached execution. The new authoritative export metadata preserves that loss across later saves. Debate alone has a separate verdict-heading fallback; peers have a special override.

**Evidence/call chain:** Both accounting publication (`router/executor.rs:54–58`) and accepted-output publication (`router/mod.rs:1262`) use `Actor::System`. Execution identity lives in `usage.target` and `usage.model`, not the envelope sender. `compose` prints a Judge row only when `meta.judge` exists. This actor mistake was inherited from the former TUI extraction, but is now shared with headless saves and overrides supplied live metadata.

**Should happen:** Attribute usage via `usage.target`; retain the recorded model binding, and distinguish planned participants from actual contributors where they differ.

**Smallest catching test:** Give `metadata` a system-sent Judge usage record and a system-sent alpha usage record, with beta also in preflight but no beta attempt. Assert the actual judge model is retained and planned versus executed participation is distinguishable. Render and assert the Judge row survives.

### 3. A finished unjudged debate is relabelled as stopped (P2; certain)

**Location:** `crates/squad-core/src/export/mod.rs:258–267`, particularly line 266 in `document_metadata`.

**Exact state/input:** A debate completes its argument rounds and reaches `DebateStatus::CompleteUnjudged` (for example, the judge could not supply a ruling). Save it, including an older stored run in that valid state.

**What happens:** The status serializes as `COMPLETE_UNJUDGED`, then becomes `complete_unjudged`. That is absent from the completion allow-list, so export metadata sets `partial=true`. `result::render` accepts that metadata even if the terminal caller correctly supplied `partial=false`, selects the partial renderer, and prints “PARTIAL — stopped before completion.”

**Should happen:** Preserve the terminal distinction: arguments finished, no judge ruling. Do not claim the user stopped it. Retain the completed arguments with an explicit unjudged qualification.

**Evidence/call chain:** `squad-protocol/src/debate.rs:148–160` defines the serialization. TUI `finished_ok` treats this terminal state as successful completion. `result.rs:2440–2462` replaces that caller classification with the export-owned metadata.

**Smallest catching test:** Export and save a fixture ending in `CompleteUnjudged`, with caller metadata `partial=false`. Assert the document says it is unjudged and lacks the stopped-before-completion label; assert accepted rounds remain present.

### 4. Appendix nesting silently drops Rank cycle warnings (P2; certain)

**Location:** `crates/squad-core/src/export/result.rs:2856–2861` in `compose`; producer at lines 1714–1735 in `rank`.

**Exact state/input:** A completed Rank report has three items A, B, C, with accepted majority comparisons A > B, B > C, C > A. Its exported `CYCLES` section includes `A → B → C → A`, and it has an `All judgments` section. Save the report.

**What happens:** `rank` puts the judgment count and cycle lines before the first heading in its supporting appendix. The new `parse(appendix).secs` conversion retains only headed sections; it discards `Doc.preamble`. The saved result still presents the fitted order and individual judgments but loses the explicit cycle warning. If there are no surviving headed sections, this also writes an empty Supporting evidence section.

**Should happen:** Preserve the appendix preamble when nesting its headings, including the cycle disclosure.

**Smallest catching test:** Render a Rank export with ORDER, one CYCLES arrow line, and All judgments. Assert the saved document still contains the complete cycle and comparison count. No router or provider is needed.

## Change 2: no material finding

The actual seven-file diff contains editor snapshot/recovery, task help, free-picker acknowledgement, and associated tests. It does not directly modify Census transitions. At this fetched head, the existing Census path exposes an Enter continuation through `pause::continuation`, validates it as `/continue`, and routes it to `CensusContinue`; the router checks `WaitingForPlan` and the expected state version before advancing. The duplicate/stale request guard prevents accepting the same version twice. Stop remains advertised. I found no concrete new indefinite wait, double entry, or unchosen paid start caused by this diff.

The participant editor snapshot survives PendingConfirmation and is consumed on cancellation; the additional Participants guard avoids replacing an already-restored empty “everyone” field with the full submitted command. Picker acknowledgement changes do not themselves submit provider work.

## File handling and coverage limits

Numbered TUI saves use `create_new` and retry collisions; explicit TUI saves refuse existing files. Native Nancy/PRD publication writes a same-directory temporary file, syncs it, then renames it, with cleanup on returned errors. Existing TUI direct writes can leave partial files on write failure, and existing CLI explicit-output behavior truncates a destination; those behaviors predate these diffs and are not counted as new findings. Absolute paths improve fresh saves, but do not migrate old relative paths in persisted manifests.

I read the production diff hunks across both changes, the document renderers and metadata paths, relevant callers in accounting/router/runtime/CLI/TUI, persistence/reader paths, and the added regression cases. This is not an exhaustive end-to-end reading of every large changed function and every test function; in particular, some large UI/wizard bodies and test functions were reviewed at their changed hunks and relevant call sites. Therefore the requested exhaustive function-reading status is **unverified**. The four findings above are established by static control/data flow; no runtime validation is claimed.
