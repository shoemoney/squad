# Batch 19 — independent reader C

Reviewed frozen head `97b1a2184f59c3f4ae465ca673e078fb6024e694` against main `8db7fb8bb0ab9893f0c53d8f3e39776157a474d3`, using `origin/main...origin/wip/batch-19-frozen`.

Scope: all 15 changed files under `crates/squad-tui/src/**` and `crates/squad-store/src/**` (375 additions, 28 removals), plus TUI consumers of the retained failed/queued work and nonterminal contest state. Core/protocol callers were read where necessary to establish transactions, cancellation, quote authority, and resume behavior. No build, cargo command, test execution, provider call, code edit, or push. The tests below are proposed, not executed. “Certain” means established by source tracing, not runtime verification.

**Findings: 5 certain, 1 likely, 0 possible.** C1 reproduces the defect described in the brief; C2–C6 are additional findings. No material partial-transaction defect found in the changed store paths.

## Findings

### C1 — Enter/q cancels quota-retained work instead of leaving it resumable (certain, release blocker; known defect reproduced)

- **Location:** [free_quota.rs:60](/home/shoemoney/squad-review/repo/crates/squad-tui/src/free_quota.rs:60), [app.rs:1533](/home/shoemoney/squad-review/repo/crates/squad-tui/src/app.rs:1533), [session.rs:3647](/home/shoemoney/squad-review/repo/crates/squad-tui/src/session.rs:3647), [app.rs:1954](/home/shoemoney/squad-review/repo/crates/squad-tui/src/app.rs:1954).
- **Screen/key:** quota pause with a retained nonterminal contest and queued replacement; Enter, q, Ctrl+C.
- **Actual:** `contest_running()` treats the nonterminal contest as active; `reply_running()` also counts queued WorkState identities through `work_started`. The scheduler withholds quota-blocked free work, but neither predicate knows that. Enter/q calls `interrupt()`, which queues Stop. This cancels the saved queue rather than merely closing the app. The new quota footer itself calls this “cancel active work”; it agrees with the destructive dispatch but incorrectly describes blocked work as active. Help leads with “Default: exit now; wait and resume” and relegates cancellation to a tip.
- **Expected:** distinguish executing work from quota-retained work. Preselect and label “Save and exit; resume later” for a quota pause. Make abandonment an explicit separate choice. A real concurrent provider call needs an accurately labelled decision, not an inference from a nonterminal phase name.
- **Smallest test:** reduce the actual three-event failure/replacement/quota commit into an App with a Rank contest in Explaining and its replacement Queued. Press Enter (and separately q/Ctrl+C); assert no Stop request and no terminalization of the queued replacement, with exit or the draft-discard guard selected. The existing idle fixture, which only pushes a failed event into `snapshot.events`, misses both running predicates.

### C2 — Help hides a live discard confirmation, but y still destroys the draft (certain, release blocker)

- **Location:** [ui.rs:57](/home/shoemoney/squad-review/repo/crates/squad-tui/src/ui.rs:57), [app.rs:1984](/home/shoemoney/squad-review/repo/crates/squad-tui/src/app.rs:1984), [app.rs:2006](/home/shoemoney/squad-review/repo/crates/squad-tui/src/app.rs:2006).
- **Screen/key:** idle quota screen with an unsaved draft; F1, Ctrl+C, then y.
- **Actual:** F1 opens quota help. Global Ctrl+C runs `interrupt()` before help dispatch. With no active work it calls `request_quit()`, setting `quit_confirmation` while leaving the existing help in place. Rendering paints the confirmation first and help last. At 120×40 the help rectangle entirely covers the centered confirmation. The next y is handled by the hidden confirmation, because the retained help was opened from FreeQuota rather than QuitConfirm; it sets `quit=true`. The visible help reader neither labels y nor says that a discard choice is active. Enter/Esc instead dismiss that hidden confirmation without closing the visible help, so even the advertised close behavior temporarily diverges.
- **Expected:** show the discard choice as the owning top layer, or keep help as input owner until it closes and then show the choice. Only a visible labelled discard choice may accept y. Preserve the return to quota/help.
- **Smallest test:** use the idle quota fixture, insert a draft, press F1 then Ctrl+C, draw at 120×40, and assert the discard choices are visible whenever y can quit. Press y while the help reader is still the visible owner and assert the draft is not discarded. This shared layering issue is also possible outside quota; the new quota render branch reproduces it.

### C3 — c approves a quote that can be below the viewport, with no way to read it (certain, release blocker)

- **Location:** [free_quota.rs:69](/home/shoemoney/squad-review/repo/crates/squad-tui/src/free_quota.rs:69), [free_quota.rs:87](/home/shoemoney/squad-review/repo/crates/squad-tui/src/free_quota.rs:87), [ui.rs:55](/home/shoemoney/squad-review/repo/crates/squad-tui/src/ui.rs:55).
- **Screen/key:** quota quote screen after a resize, especially 80×10; c, PageDown/Down/End.
- **Actual:** the entire screen is one wrapped Paragraph. The quote comes after a long reset explanation and all the choices. There is no minimum-size fallback, scroll position, or quote-visibility check. PageDown/Down/End are consumed without action. `latest_quote()` still enables c and `handle()` submits its ID regardless of what fit on screen. The normal 80×24 size guard is inside `render_with_waits`, which this branch bypasses. Thus “Approve the exact displayed paid quote” can approve an amount and mapping that were never displayed at the current size. Long quote/refusal text can also be truncated at supported sizes.
- **Expected:** ensure the complete quote and amount are readable before approval; use a scrollable quote reader or a too-small screen that disables financial approval. Keep an always-visible safe exit. Never retain a live c approval behind clipped text.
- **Smallest test:** add a valid displayed-quote event to the existing quota fixture, draw at 80×10, and press c. Assert either the full amount/mapping is visible and readable through labelled navigation, or no approval request is queued. Add a long mapping/refusal at 80×24 to exercise supported-size overflow. No real provider is necessary.

### C4 — Exiting during read-only paid review schedules Stop after the quote acknowledgement (certain)

- **Location:** [free_quota.rs:64](/home/shoemoney/squad-review/repo/crates/squad-tui/src/free_quota.rs:64), [app.rs:537](/home/shoemoney/squad-review/repo/crates/squad-tui/src/app.rs:537), [app.rs:1942](/home/shoemoney/squad-review/repo/crates/squad-tui/src/app.rs:1942), [app.rs:980](/home/shoemoney/squad-review/repo/crates/squad-tui/src/app.rs:980).
- **Screen/key:** quota screen after p, before the quote request is acknowledged; Enter/q/Ctrl+C.
- **Actual:** p queues `FreeQuotaPaid { quote_id: None }` and sets `awaiting_ack`. The special exemption for a read-only quote only recognizes `now_what.quote_pending`; quota review never sets that flag. `awaiting_ack` alone makes both the footer and `interrupt()` classify this as active work. Exit sets `interrupt_pending`, and acknowledgement unconditionally queues Stop unless it was a preflight cancellation. This can destroy the retained queue immediately after a quote-only operation, even if C1's queued-work predicates are fixed. A rejection also reaches this acknowledgement tail.
- **Expected:** track quota quote review as read-only and defer a safe exit until its response, without cancelling the retained contest. The screen should label “reviewing quote” rather than “active work”. Approval in flight must be distinguished from quote review in flight.
- **Smallest test:** idle quota fixture → p → q → acknowledge an Accepted quote response. Assert no Stop is queued and that quit/draft confirmation is reached safely. Repeat with a Rejected response. Then add retained queued work to prove it survives; the first small case isolates the `awaiting_ack` defect from C1.

### C5 — A historical quota failure keeps the terminal result and recovery navigation inaccessible (likely product defect)

- **Location:** [free_quota.rs:28](/home/shoemoney/squad-review/repo/crates/squad-tui/src/free_quota.rs:28), [app.rs:2059](/home/shoemoney/squad-review/repo/crates/squad-tui/src/app.rs:2059), [ui.rs:55](/home/shoemoney/squad-review/repo/crates/squad-tui/src/ui.rs:55).
- **Screen/key:** quota screen after Stop has settled, or with a terminal failed contest whose quota failure remains in history; Esc, Ctrl+P→Sessions, Ctrl+F, result/recovery keys.
- **Actual (certain):** `reset()` scans historical failure events, without checking whether any current work remains resumable. A terminal cancellation does not remove that event. Until reset or matching paid approval, the quota screen therefore continues to replace the entire room, and its handler consumes all navigation keys. Esc explicitly does nothing. The terminal result/Now what/recovery menu, Sessions picker, and transcript search cannot be reached; reopening the same session repeats the historical scan. p is still offered even though the quote backend requires an active contest and queued work. The cancellation notice's promise to keep the room open “for the result and recovery choices” cannot be fulfilled through this screen.
- **Expected:** keep the account barrier in the scheduler while allowing a labelled return to the saved result/room and Sessions. For terminal work, offer current recovery choices and mark paid continuation unavailable rather than presenting a resume decision for an already stopped contest.
- **Why likely:** the navigation suppression is explicit; its being intended policy is possible. Nevertheless it prevents reading already retained work and contradicts the normal post-cancellation guidance. This finding does not claim that ordinary help is impossible to close or that the process cannot quit.
- **Smallest test:** reduce a quota failure followed by terminal cancellation for its contest. Prepare its terminal result menu, press Esc or a labelled “Back to room”, and assert the result and Sessions can be reached without a provider request and without waiting for the quota reset. Assert the store still blocks free dispatch.

### C6 — Help already open when quota arrives can advertise an ignored Enter action (certain)

- **Location:** [app.rs:2060](/home/shoemoney/squad-review/repo/crates/squad-tui/src/app.rs:2060), [widgets/help.rs:510](/home/shoemoney/squad-review/repo/crates/squad-tui/src/widgets/help.rs:510), [widgets/help.rs:919](/home/shoemoney/squad-review/repo/crates/squad-tui/src/widgets/help.rs:919).
- **Screen/key:** a help reader opened before the quota failure, browsing an unrelated mode topic with a `$...` example; Enter.
- **Actual:** an existing help reader is preserved across the quota transition. Its `examples_enabled` can remain true: the ordinary `sync_prompt()` call is below the quota early return; `refresh()` may return immediately for an unrelated browsed topic and never updates that flag anyway. The reader still paints “Enter insert example”. In the quota branch Enter goes straight to `help.key()`, which only handles Enter for an index/filter, so reader Enter does nothing. Fresh help opened from quota is correctly read-only; that does not fix an already-open reader.
- **Expected:** synchronize help's action availability when quota takes input ownership and remove the insert advertisement. Keeping Enter inert during quota is safe; its label must match.
- **Smallest test:** during an ordinary reply, open help and browse an unrelated mode topic containing a `$` example (so it is not refreshed as the current task). Deliver the quota failure, call expire, draw, and assert the footer does not advertise example insertion. Enter must not spend or change the paused decision.

## Key-by-screen table

Keys below mean unmodified Press events unless a chord is named. In the quota branch repeat/release, paste, mouse, and unlisted/modifier keys are consumed without action; global Ctrl+C and help handling run before it. The shortcut list on the quota screen functions as its footer.

### Screens while the quota predicate is true

| Visible screen/state | Key(s) | Dispatch/result | Advertisement and assessment |
|---|---|---|---|
| Quota, no quote, idle by both running predicates | Enter | `interrupt` → quit, or draft-discard guard | Matches “wait and resume later (exit now)”; does not approve paid work. |
| Same | q / Ctrl+C | Same safe exit guard | Matches idle quit text. |
| Quota, retained Queued/nonterminal contest | Enter / q / Ctrl+C | Stop request; or deferred Stop if awaiting ack | Footer says cancel active; help's leading exit default is misleading for blocked work. C1. |
| Quota with actual running siblings | Enter / q / Ctrl+C | Cancels execution and remains in room | Explicitly labelled cancellation; it does not quit immediately. Historical pause remains afterward: C5. |
| Quota, any quote state | Esc | No change to draft, quote, session, or screen | Matches “Stay here”; it is not Back to room. |
| Quota without a quote | p | Quote-only request, no approval; sets awaiting ack | “Review paid switching”; backend can refuse unsupported roster/no active contest. |
| Same | c | No operation | Not painted on screen; help qualifies it “when available”. Correct. |
| Quota with a quote | p | Requests a newer quote; no approval | Label matches; existing quote remains until a newer notice arrives. |
| Same | c | Sends latest historical quote ID | Backend checks exact quote, material, epoch, usage, cap. No Enter approval. Visibility failure: C3. |
| Quote review pending (p awaiting ack) | Enter / q / Ctrl+C | Marks deferred interrupt; acknowledgement queues Stop | Read-only request appears active. C4. |
| Any quota request awaiting ack | p / c | `queue` ignores another request while awaiting ack | Screen leaves choices enabled; offers no explicit pending indicator beyond switching Enter to “cancel active work”. Included in C4. |
| Quote rejected, including cap refusal | Enter / q / Esc / p / c | Same quota dispatch; rejection is shown; c resubmits same quote if present | Error is appended after quote; clipping risk C3. No Enter cap override. |
| Quota, including terminal failed/cancelled state | Ctrl+P, Ctrl+F, F6/F7, arrows, Tab, PageUp/Down, Home/End, `$`, `@`, `/sessions`, r, d, Delete | Consumed; palette, Sessions, search, rename/delete, room actions never run | No live navigation advertised on quota itself. Room/help documentation describes routes that require leaving this surface; terminal work has no such return route: C5. |
| Quota with any underlying picker/editor/menu | Same keys, Enter/q, p/c | Quota owns input; hidden picker/editor is unchanged except global interrupt can clear overlays | Quota paints over Sessions, rename/delete, search, palette, themes, export, participant/debug/detail panels, preflight, guided/human menus and Now what. Their old footers are not visible. No hidden rename/delete is triggered. |
| Quota, any ordinary state | F1 / ? | Shared help reader opens; quote/work remain | Advertised. Esc/q/F1 closes reader back to quota. |
| Fresh quota help, reader | Enter | No action, unless index/filter is open | Reader footer does not promise an example; topic explicitly says close help first. |
| Fresh quota help, reader | Esc / q / ? / F1 | Close help | Matches help title; returns to same quote/pause. |
| Quota help, reader | p / c / r / d / Delete / Ctrl+P / Ctrl+F | Help consumes; no quota choice, rename, delete, palette, or transcript search | Correct: help says close it before choosing. |
| Quota help | /, Tab, Up/Down, PageUp/Down, Backspace, g | Search/index, selection, scrolling, reader history, global reference | Matches reader footer. Global reference calls room-only keys a reference and says to finish/close the view first; they do not become executable quota actions. |
| Quota help, filtering | Text incl q/p/c; Backspace; Enter | Edits filter; Enter opens selected topic (or clears empty-result filter) | Matches filter footer. q is search text, not close. |
| Same | Esc / F1 | Close help | Matches title. `?` is filter text. |
| Quota help | Bracketed paste | Ignored by quota help branch; ordinary character search still works | No paste action advertised on this screen; ordinary help's paste support is bypassed. |
| Help already open before quota | Enter | Can be ignored despite “insert example” footer | C6; newly opened read-only help is not sufficient. |
| Any help over quota | Ctrl+C | Global interrupt/quit guard runs before help | Correctly distinct from q; with an idle draft it creates a hidden live confirmation: C2. |
| Visible discard confirmation over quota | Enter / Esc / n / q / p / c / other non-help key | Cancels confirmation; retains draft and returns to quota | Enter/Esc/n advertised. Other keys harmlessly dismiss; y is the only discard key. |
| Same | y / Y | Discards draft and quits | Labelled choice, provided dialog is visible. C2 covers the hidden variant. |
| Same | F1 / ? | Opens QuitConfirm help | Advertised; close returns to same choice. |
| QuitConfirm help | Enter, p/c, y | Reader/index behavior; no discard while this help owns input | Safe. Esc/q/F1 closes to confirmation, possibly restoring the previous help reader. |
| Quota at small/overflowing dimensions | c; scrolling keys | Approval stays enabled; scrolling ignored | Exact displayed quote promise fails; C3. |

### When paid approval or elapsed reset releases the quota surface

A matching `FREE_QUOTA_PAID_APPROVED` notice excludes that contest's quota errors from the UI predicate. An unrelated contest's quota error still keeps the pause up. Otherwise time passing beyond the maximum reset releases it. No special resume key exists: the scheduler's eligible/claim paths resume the retained queued work. Existing underlying overlays then reappear; quota code did not mutate their edits. Help may still be open and can be closed normally.

| Screen while queued/resuming/failed, with no current quota surface | Key(s) | Dispatch/result | Footer/help assessment |
|---|---|---|---|
| Running room/composer | Enter | Completion acceptance, labelled human continuation, or submit; empty Enter does not submit during execution | No new quota-paid approval path. Existing draft validation/preflight applies. |
| Running room | Esc | Dismisses top ordinary overlay/notice first; otherwise arms contest stop, second Esc within 2 seconds stops; ordinary reply can stop directly | Stop arm explicitly labels Enter “keep running”. Quota's Esc no-op has ended. |
| Running room | Ctrl+C | Interrupt active work; remain for recovery | Room footer switches quit to stop using active predicates. |
| Composer / transcript | q | Composer text; transcript q goes through quit/interrupt | Mode-dependent focus labels are essential; it is not universally Quit. |
| Room | F1; ? outside text entry | Help; no submission | Shared help; closing returns. |
| Room/search | Ctrl+F | Opens/closes transcript search | Matches search help. |
| Search | Enter / Down; Shift+Enter / Up | Next/previous match | Matches help; no work or money. |
| Search | Esc; q/p/c/r/d; Delete | Close search; text entry for letters; unsupported Delete ignored | Search owns text, so letters are not quota or session actions. |
| Transcript focused / reply actions | Enter; t/r/s; Esc/q | Opens/activates labelled focused action; retry/regenerate/stop guards; closes panels | Failed ordinary replies use current work identity and supersession guards. Quota keys no longer mean paid approval. |
| Preflight/cost review | Enter / y / n / q / Esc | Enter confirms only for `recovery_review`; otherwise cancels. y confirms; n/q/Esc cancel/retain draft | Default preflight is conservative. Repaired review is explicitly labelled as selected approval. Backend still enforces daily cap. No quota change adds above-limit Enter authorization. |
| Recovery menu for refusal/failed request | Up/Down; Enter; option letters | Select labelled option; Enter invokes selected available option; disabled choices do nothing | Renders options/default and explicit unavailable reason. Shared menu can expand with Tab. |
| Same | Esc / q / F1 | Cancel/return with draft; help | Matches footer and help. Quota overrides this entire menu if its predicate remains true (C5). |
| Now what / failed or cancelled result menu | Enter; arrows/j/k/Tab; labelled letters | Choose selected option; navigate/expand; direct option | Labelled prices and unavailable reasons. Above-limit follow-up Enter goes Back rather than approve. |
| Same | q / Esc; F1; `$`/`@`/`/` | Back to room; help; switch to prompt | Matches menu hint; result retained. Quota keys p/c are ordinary menu choices here, as displayed. |
| Retained result reader | Enter / q; Esc / v; details toggle | Leave result; return to same options; toggle details (Esc in details goes to result first) | Reader help describes result exit and scrolling; no quota approval. |
| Command palette (Ctrl+P) | Enter; Esc; letters incl q/p/c/r/d | Execute/insert selected labelled action; close/restore help; filter text | Sessions is an explicit local action. Palette refuses spending replay and insert while awaiting ack. |
| Sessions picker, browsing | Up/Down/PageUp/PageDown; Enter | Select; current entry closes; another switches if no pending/active work; damaged entry refuses; empty list opens Start | Footer says Enter switch; refusal explains active work must finish/stop. Merely browsing does not cancel work. |
| Same | Esc / q; r; d / Delete; F1 | Close; rename editor; delete choice (current session refuses); help | Advertised; Delete alias in help. |
| Sessions rename | Enter; Esc; q/p/c/r/d; Delete; cursor/edit keys, Ctrl+U | Save nonempty trimmed name; cancel; type literal letters; delete next character; edit | Rename body advertises save/cancel/clear. The outer Sessions border still advertises “q close / r rename / d delete / Enter switch” although rename owns text; contextual body gives the real controls. This is pre-existing picker chrome, not a new quota dispatch path. |
| Sessions delete choice | Arrows/Tab; Enter; Esc/q | Select Keep/delete conversation/delete with files; Enter applies labelled choice, default Keep; Esc/q keeps | Safe default, explicit destructive options. Outer browse footer is also present; delete body describes its overrides. |
| Any Sessions substate | Ctrl+C; F1 | Global interrupt before picker; help | Outer footer says “exit”; if actual work is active, global guard cancels first. Existing global guard applies; no quota-specific deletion bypass. |
| Existing theme picker | Enter; Esc/q; arrows/Tab; F1 | Save selected theme; restore previous theme; preview; help | Kept behind quota while paused, reappears afterward. No paid work. |
| Readiness choice | Enter/s/r; Esc/q/c; arrows; F1 | Selected labelled Swap/Run anyway/Cancel; cancel; select; help | No quota-paid request is intercepted here: readiness participant extraction returns none for FreeQuotaPaid. |
| Existing participant/debug/status/export panels | Enter; Esc/q; advertised toggle/scroll/editor keys; F1 | Panel-specific read/write-file behavior; return/close; help | Quota hides these panels and prevents their hidden actions. Export Enter writes a labelled destination; no provider spend. |
| Small terminal after quota ends | Ctrl+C; F1; resize | Normal small-screen controls, help, restore normal layout | Normal size guard returns. Its absence in quota is C3. |

The table groups keys with identical dispatch rather than enumerating every ignored Unicode character. Unlisted keys on the quota surface are consumed. On text fields they edit text according to that field's translator. No shortcut reaches a hidden Sessions rename/delete operation while quota owns input.

## State-consumer trace and changed-function coverage

All changed functions in the assigned slice were traced, including unchanged functions which consume the new retained state:

- **TUI `free_quota`:** `reset`, `handle`, `render`, `latest_quote`; historical WorkState errors, contest-scoped approval exclusions, latest quote notice, actual time cutoff, key modifiers/press filtering, and render/input ownership. Quote identity is not itself authority; backend revalidates it.
- **App:** `add_recovery_help`, `help_context`, `handle`, `handle_filtered`, and their ordinary alternatives. Followed `interrupt`, `request_quit`, `queue`, `acknowledge`, `expire`, `ui_deadline`, `escape_action`/`escape`, `read_only_surface`/`read_only_allows`, `composer_active`, `text_entry_focused`, paste, submit, search, message actions, and the Sessions/palette dispatch order. New help and quit confirmation layers have return paths, except the hidden-input ownership problem C2; ordinary help itself is closable.
- **Session:** restore/replay and live WorkState reduction; `work_started` insertion for Queued/Running; terminal cleanup; contest lifecycle and `contest_active`; `work_in_flight`/`execution_in_flight`; provider waits; failure summaries and retry/regenerate/stop eligibility; delayed-delta terminal fencing; failed reply cards. Queued quota replacements have no special paused status in these consumers. Replacement correlation recognizes MODEL_FAILOVER, while quota pauses use FREE_QUOTA_EXHAUSTED; backend replacements remain the executable source of truth.
- **Other TUI state readers:** contest WorkCard/outcome/result-action projections; transcript terminal/streaming display; help running/unknown-accounting/patch and surface-context readers; `pause::continuation`; `prepare_now_what` and `prepare_reply_result` (Queued/Running delays terminal result production); follow-up failed-model history/automatic-stop readers; save partial-result gates. These remain hidden while quota owns rendering/input and reappear after release. No separate terminal quota lifecycle was introduced.
- **Help:** FreeQuota topic/binding registration, `surface_context`, `HelpState::prompt_available`, `from_app`, `sync_prompt`, `refresh`, `key`, example and reader/footer rendering. Checked fresh and pre-existing help, reader/index/filter, globals, QuitConfirm help, and return history. Registration/module-export-only changes were checked as wiring, not invented as functions.
- **UI:** `render`, `render_with_waits`, newly extracted `paint_quit_confirmation`, `paint_help`; quota branch bypasses ordinary geometry guard and paints help above discard confirmation.
- **Save:** full `run_meta` and `save_peer::cost`, including its changed unit test (read only). Costs now use actual finite nonnegative receipts, latest per `(work_id, attempt)`, micro-dollar rounding and checked sum. Estimates are intentionally omitted; this does not authorize dispatch or mutate a session. No additional material defect identified in this change.
- **Store:** full `free_quota::{active,blocked,paid_binding}`, `leases::eligible_at` and `claim`, `work::insert`, and `accounting::replacement_budget` including the grant closure. Checked the related template/record/fence/finish readers and callers. `price_ceiling: None` is an initialization at lease/budget-comparison time; provider-start authorization subsequently supplies price ceilings and performs reservation checks. It is not evidence that Enter bypasses a spending limit.

## Store atomicity and spending checks

No new half-updated session write path was established:

1. `free_quota::active`, `blocked`, and `paid_binding` are reads. The barrier comes from durable current-epoch `work.error_json`; free catalog pricing controls eligibility. The UI's historical-event projection is different and causes C5, not a torn SQLite transaction.
2. Changed lease `claim` writes the paid binding and then lease/attempt/deadline fields. The interactive router, one-shot recovery router and scoped runtime caller each wrap the whole call in an immediate transaction and commit only afterward. An ownership error rolls the binding update back. A normal NoWork can commit an approved binding remap without a lease, but that is a durable authorized remap, not half an acquired execution. Startup lease recovery handles a committed lease interrupted before provider start.
3. Changed DebateTurn duplicate-slot check excludes `replacedBy` work. The quota failure path marks original terminal, sets its replacement identity, inserts the replacement and copied inputs, updates assignments/case references and emits queued/quota events inside the same `Store::commit` transaction. `work::insert`'s queue row and prompt provenance insert share that outer transaction. A quit between statements does not commit the prefix.
4. Paid quote acceptance reads/revalidates the one-use exact quote and material digest, reserves against the cap, adjusts the contest reservation/plan/work metadata, installs `quota.paid`, marks the quote used and emits approval in one `Store::commit`. [commit.rs:91](/home/shoemoney/squad-review/repo/crates/squad-store/src/commit.rs:91) begins the transaction and its receipt/event commit completes only at the end. A rejection rolls back all these effects. New quote requests only persist a quote and notice; they do not buy work. The UI cancellation bug C4 is a separate subsequent Stop transaction, not a partial acceptance.
5. After an approved mapping, `eligible_at` permits the mapped assignment and `claim` installs the paid binding; at a future reset, unapproved retained free assignments become eligible normally. Provider-start budgeting still owns actual call reservation. I found no Enter path in the quota handler that submits paid approval or raises the user's limit.

The existing quota tests cover idle failed-event fixtures, quote display at generous sizes, fresh help, and the shared draft guard without help already open. They do not establish real nonterminal+queued behavior, quote-review exit acknowledgement, narrow quote visibility, stale help transition, or hidden discard layering. The minimal additions above target those gaps without live model calls.

**Disposition:** the slice is fully source-traced; release should address C1–C4, synchronize C6, and resolve C5's terminal-navigation policy explicitly. Runtime behavior was not exercised, as requested.
