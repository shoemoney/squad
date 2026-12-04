# Batch 19 B — independent core review

Reviewed `origin/main...origin/wip/batch-19-frozen`, restricted to the changed functions under `crates/squad-core/src/**` and their callers, persistence contracts, and state readers.

Base: `8db7fb8bb0ab9893f0c53d8f3e39776157a474d3`.
Head: `97b1a2184f59c3f4ae465ca673e078fb6024e694`.

**Findings: 6 certain, 0 likely, 0 possible.** These are conclusions from source tracing; no build, cargo command, test, application run, or model-provider call was performed. The suggested tests below were not executed. No repository files were edited.

## Certain defects

### B1 — Paid continuation leaves frozen executor model identities pointing at the free variant

**Location:** [router/free_quota.rs:270](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/free_quota.rs:270), [router/failover.rs:402](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/failover.rs:402). **Sureness: certain. Priority: high.**

**Exact inputs/state:** A real Forge rank/draft/fuse/judge invocation has a last history projection containing `model.id = "fixture/model:free"`. It exhausts the daily free quota, creating a queued replacement. The catalog contains both this free model and `fixture/model` with valid positive prices, and every roster seat has a valid paid counterpart. The user requests and accepts a current paid quote within the daily limit.

**What happens:** Approval stores `quota.paid` and changes reservation metadata. Claiming substitutes the paid binding. However, quota replacement explicitly removes `failedModels`; [ScopedReaders:208](/home/shoemoney/squad-review/repo/crates/squad-store/src/readers.rs:208) overlays replacement model metadata only when that field exists. The retained history therefore still supplies the free model. [Forge execution:55](/home/shoemoney/squad-review/repo/crates/squad-core/src/runtime/forge.rs:55) decodes that model and passes it with the paid grant to `Registry::work_request`; [registry.rs:64](/home/shoemoney/squad-review/repo/crates/squad-agents/src/registry.rs:64) rejects the unequal identities before a provider call. Readback and the non-executor Tune calls have the same model-from-history contract. This can fail or discard the retained stage instead of continuing it. Newly allocated stages also use the frozen original bindings before claim applies the paid mapping.

**What should happen:** An explicitly approved binding substitution must supply matching executor model metadata and capabilities while retaining the admitted prompt/material. Capability substitution must not depend on the unrelated list of failed models.

**Smallest catching test:** Extend the paid-switch fixture with a real Forge frozen history bundle. After approval and claim, read `HistoryReader::for_work`, decode its `model`, and call `Registry::work_request` with the claimed grant. Assert the model ID is the paid binding and request construction succeeds. No HTTP server or provider is necessary. The added paid-switch test currently ends at `accounting::start_priced`, before this failure.

### B2 — Quota exhaustion during a Blow It Up ruling cannot commit its pause

**Location:** [router/failover.rs:210](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/failover.rs:210), [router/failover.rs:329](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/failover.rs:329). **Sureness: certain. Priority: high.**

**Exact inputs/state:** A valid active Blow It Up contest is `Ruling`; its running work is `BlowItUpRule`, target `Judge`, with a current lease/fence. The judge returns HTTP 429 with `limit_source = "openrouter_free_tier_daily"` and a future `quota_reset_ms`. The saved setup, plan, pool, and challenge ballots are valid.

**What happens:** The quota branch constructs its sole candidate with `nick = work.target.to_string()`, which is `"judge"`. The unconditional special handling for `BlowItUpRule` writes `blow_it_up.fallback = {member: "judge", ...}` and immediately calls `stage_input`. [stage_input:539](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/blow_it_up.rs:539) calls `fallback_participant`, which deserializes `member` as `MemberNick`. `judge` is a reserved nick, so deserialization fails. This happens before `terminal`, insertion of the replacement, and publication of the quota notice. The writer transaction rolls back: the daily-quota barrier and resumable replacement are never committed, leaving subsequent generic failure/recovery handling to dispose of the ruling.

**What should happen:** A quota pause retains the same judge and its original ruling material. It must not enter the participant-fallback path or manufacture a participant identity. If this was already a participant fallback, retain that actual participant identity.

**Smallest catching test:** Use a minimal valid native Blow It Up `Ruling` fixture and submit the typed quota failure through `executor::failed`. Assert success, one queued replacement using the same binding, a durable quota barrier, and no newly invented participant fallback. The broad added quota test explicitly skips `BlowItUpRule`.

### B3 — Question-first selection settles the replaced quota failure and loses the resumed answer

**Location:** [router/failover.rs:340](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/failover.rs:340), [router/failover.rs:362](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/failover.rs:362). **Sureness: certain. Priority: high.**

**Exact inputs/state:** A question-first debate is `COLLECTING_ANSWERS` with Alice and Bob. `contest_answers` points to their initial ordinary reply work IDs. Alice receives the daily quota failure and gets a replacement; Bob completes successfully before the reset. Alice's replacement remains queued.

**What happens:** Failover terminalizes Alice's initial work and updates several work-owning records, but never updates `contest_answers.work_id`. Bob's result calls [picks::refresh:149](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/picks.rs:149). [settle_answers:16](/home/shoemoney/squad-review/repo/crates/squad-store/src/contest_picks.rs:16) follows the old work ID, permanently settles Alice's answer as failed, and leaves no pending answers. The selection becomes `FAILED` with only Bob's answer, although Alice has retained queued work. After reset, Alice's successful result cannot repair the selection: refresh only looks for active collecting selections, and the answer row is no longer pending. With more participants, the picker can instead open early and omit the resumed participant.

**What should happen:** Atomically move the pending collection answer to the replacement work ID. Keep the selection collecting until the replacement resolves; use its completed event when constructing the picker.

**Smallest catching test:** Create a two-member collection, quota-replace Alice, complete Bob, and call `picks::refresh`. Assert the selection remains collecting and Alice's answer row references the replacement. Then complete the replacement and assert `AWAITING_PICK` contains both answers. This needs only store/router fixtures.

### B4 — Queued Crosscheck work expires while the new quota barrier prevents it from starting

**Location:** [router/failover.rs:429](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/failover.rs:429), together with [router/crosscheck.rs:650](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/crosscheck.rs:650) and [orchestrator/watchdog.rs:31](/home/shoemoney/squad-review/repo/crates/squad-core/src/orchestrator/watchdog.rs:31). **Sureness: certain. Priority: high.**

**Exact inputs/state:** A Crosscheck fanout allocates Alice and Bob at time T. Bob has not yet claimed his free-model assignment and is `queued`, attempt 0, with the allocation-time deadline T+180 seconds. Alice starts and receives a quota failure whose reset is T+12 hours. Keep the room open until T+181 seconds. All eligible replacement members are free.

**What happens:** Alice's replacement is kept without a deadline, but the pause does not suspend Bob's deadline. The scheduler refuses Bob's free binding until reset. The watchdog nevertheless selects his queued work as expired and attempts ordinary timeout failover. The new `quota_announced` filter removes all free alternatives; it then terminalizes Bob's assignment as a timeout despite no provider call ever having started. When Alice later completes, Crosscheck can commit a partial barrier with Bob skipped. Closing and reopening after Bob's deadline also leaves him ineligible and subject to the same settlement.

**What should happen:** A quota-blocked queued assignment must remain resumable. Suspend/rebase the relevant deadline or make expiry logic distinguish waiting for account reset from an actual execution timeout. Preserve timeout enforcement for genuinely running calls.

**Smallest catching test:** Allocate two Crosscheck assignments, leave one queued, quota-fail the other, and call `watchdog::sweep` with an injected time after the queued assignment's deadline but before reset. Assert the unstarted assignment stays queued. At a time after reset, assert it can be claimed with a fresh execution allowance.

### B5 — Successfully resumed ordinary questions are permanently reported as failed

**Location:** [router/questions.rs:212](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/questions.rs:212), [router/questions.rs:286](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/questions.rs:286), newly reached through [router/failover.rs:210](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/failover.rs:210). **Sureness: certain. Priority: medium.**

**Exact inputs/state:** An accepted ordinary question run addresses Alice only. Its original work fails on daily quota; its replacement retains the same trigger ID. After reset the replacement completes successfully. The original row is `failed` with `replacedBy`; the replacement is `completed`; there is no queued/running work.

**What happens:** The question reader selects both work rows without excluding replacements. It counts `failed=1`, `completed=1`; because any failed row wins before the completion check, the returned run status is `failed`, even though the member's status and reply show a completed answer. While paused it also continues reporting the run as `running`. The successful run never becomes `complete` in this reader because the historical failure remains stored.

**What should happen:** Derive current run/member status from the current logical work rows, following or excluding `replacedBy`. Retain all attempts for billing/history. A fully successful resumed run must become complete; a blocked run should expose its quota wait instead of implying active execution.

**Smallest catching test:** Insert one `room_questions` row and the failed-original/completed-replacement pair sharing its trigger, then call the ordinary-question reader. Assert `status="complete"`, one completed logical member, and the retained reply. A second snapshot with a queued quota-blocked replacement should expose a wait state.

### B6 — The offered paid quote cannot read real debate or Grill call bounds

**Location:** [router/free_quota.rs:214](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/free_quota.rs:214). **Sureness: certain. Priority: medium.**

**Exact inputs/state:** A confirmed debate or Grill run has retained queued work after a daily quota failure. Every roster seat has a valid non-free counterpart in the catalog, and the account has ample limit headroom. Press the labelled paid-review action, sending `FreeQuotaPaid { quote_id: None }`.

**What happens:** The code accepts only `settings.reservedAttempts`, top-level `reservedAttempts`, or `settings.reservedCalls`. A real [DebatePreflight:18](/home/shoemoney/squad-review/repo/crates/squad-protocol/src/debate.rs:18) stores rounds and judging/opening flags, deriving its bound through `reserved_calls()`; it has no such settings. A real [Grill plan:295](/home/shoemoney/squad-review/repo/crates/squad-core/src/router/grill.rs:295) serializes `GrillPreflight { setup, answer_words, plan_words }` plus shares/input bounds, also without those keys. Both return “Paid continuation is unavailable for this roster” even though the roster is valid and the missing information is the mode's call-bound representation. Repeating the labelled review cannot produce a quote. Tournament is not affected by this particular defect: its writer stores `base.settings.reservedCalls`.

**What should happen:** Derive the correct conservative call bound from each supported saved plan type, consistently with `work::insert`/accounting. If a mode intentionally cannot switch, expose that limitation accurately and do not advertise a working paid-switch action for it.

**Smallest catching test:** Parameterize a quote-only test over actual serialized admitted Debate and Grill plans with valid free-to-paid catalogs and a quota-blocked queued row. Assert each produces a paid quote with the respective native bound, rather than testing only the synthetic `settings.reservedAttempts` plan used by the new paid-switch fixtures.

## Questions / less certain concerns

None included. The six items above have specific source-level failing paths; speculative provider behavior and intentional conservative quote invalidation are excluded.

## Trace coverage and limits

- Traced the changed production functions: tournament `redact`; ping `reason` and its reachability/ballot-check callers; Crosscheck `barrier`; debate `transition`; executor `failed`, `start_with_budget`, and `freeze_attempt_price`; failover `try_next`; all new free-quota quote/digest/row-canonicalization functions; router dispatch and `request_id`; runtime `launch_mode` through member/case workers and shutdown.
- Read all changed tests in `failover_tests`, `observability_tests`, `runtime/decide`, and ping, including fixture changes. Several quota tests use synthetic mode rows and stop at metadata preservation, eligibility, claim, or accounting; those do not exercise B1–B4's native completion paths.
- Followed persistence and state consumers through `work::insert/template/record/check_fence/finish`, leases and startup recovery, scoped history/work readers, contest assignments and collection answers, question review/status, debate/tournament/jury engines, Crosscheck readiness and barriers, shared watchdog, native mode input projections, worker accounting/abandonment, plan splitting/reservation transfer, paid binding substitution, stop, and clear.
- Examined one-use quote identity, stopped/deleted contest rejection, epoch checks, catalog/roster/history digest binding, and the paid pool's same-day/cross-midnight transfer. No additional concrete defect in those checks was established. New mutations run synchronously inside the existing sole-writer transaction; no newly introduced network await under those transactions was found.
- This is a read-only review of the frozen diff, not a claim that tests passed or that unaffected code is defect-free. The integrator's already-known paused-contest quit issue is not counted again.

verified
