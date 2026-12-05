## [1.0.0] - 2026-12-05

Changes since v0.9.0-beta.1.

- **Changed:** Use exact reviewed ceilings for paid room work, including model checks, and preserve the approved plan across retries and restarts. Each provider send is accounted for separately. Unconfirmed charges remain visible until reconciled or conservatively estimated.
- **Changed:** Saved sessions upgrade to schema 28 with a recovery copy before migration. Keep that copy if you need to reopen the session with an older build.

- **Fixed:** Keep one recommended repair and route financial keys to the visible review. The terminal app checks the price class of the models the repair will call. Core can still replace a failed paid judge with a free one in a retained PRD repair. Ordinary Patch and Ask repairs require the printed key.

- **Fixed:** Spending reviews require the complete current quote and a fresh press of the printed approval key: `y` or Shift+`Y`, or the guided `3`/`t`/Shift+`T` choice. Held repeats, unprinted numeric aliases and modified Enter cannot approve. Back is the default when Enter would start work above the confirmation limit. Enter remains available when a repair only opens a priced review or runs within the limit. Covering a quote or resizing requires it to be drawn again. Setup scan consent also rejects modified and repeated approval shortcuts.
- **Fixed:** Preserve spaces after wrapped content containing only zero-width characters in Markdown readers, including hanging-indented lists.

- Human prices preserve ceiling/remaining comparisons with fractional-micro estimates; amounts below one microdollar use a six-decimal bound instead of zero.
- Budget details reuse their header prices and give complete resize instructions.

- **Fixed:** Increase price precision only when needed to preserve affordability, reached-limit comparisons and displayed stage or ledger totals.

- **Fixed:** Round model-picker workload sample prices to nearest and keep their stated token assumptions visible.

- **Fixed:** Name session-limit scope in room accounting and F1; distinguish a blocked step from spent funds, hide raw refusal identifiers, and keep complete ledger amounts visible.

- **Fixed:** Describe an unaffordable step without falsely claiming the limit is spent, and explain each session’s local-day ledger scope.

- **Fixed:** Preserve nonzero sub-cent quotes in followup and PRD recovery, explain session scope, and identify the recommended repair.

- **Fixed:** Use setup’s model-check vocabulary for judge replacement, mark its recommended choice, and describe Enter’s selected action.

- **Fixed:** Subtract active holds from displayed session funds in Core and CLI refusals; preserve unknown accounting instead of inventing available funds.

- **Fixed:** Keep exact tiny thresholds and huge whole-dollar figures intact when rounding human prices.

- **Fixed:** Format human prices consistently: cents normally, conservative ceilings and remaining funds, and readable nonzero sub-cent amounts; keep machine numbers exact.

- **Fixed:** Keep replaced reply seats labelled after reopening or resync, including replacement chains and failed successors, while preserving queued work.

- **Fixed:** Retain other queued work counts on a replaced reply seat.

- **Fixed:** Preserve Patch recovery choices and show superseded reply seats as replaced after automatic failover, without retaining an obsolete failure modal.

- **Fixed:** Keep hidden-model counts and the selected-free summary visible at 80 columns while retaining the recommended Save cue.

- **Fixed:** Label each guided stage price as an upper bound and explain that planned bounds are not charges.

- **Changed:** Explain session-limit scope in F1 while preserving sub-cent prices.

- **Fixed:** Keep changed-plan warnings factual and derive their approval keys from the current confirmation limit instead of repeating Core key advice.

- **Fixed:** Make paid F1 describe the exact live plan and keep retired reviews from blocking help examples.

- **Fixed:** Let completed sessions return to guided work, palette commands and session switching when only retired preflight metadata remains; live price reviews still block navigation.

- **Changed:** Use session-limit wording in paid warnings and capped quote explanations while retaining stored warnings and quote authority.

- **Fixed:** Retire stale paid preflight panels and keys when their exact plans finish, while preserving fresh changed-plan and judge-only repair quotes.

- **Changed:** Name the Session limit and its separate session ledger/local-day reset in paid preflight and guided review; distinguish remaining session funds from the confirmation limit.

- **Fixed:** Keep selected models, prices and controls visible in small setup windows, retain full details through F1, and redraw modal screens immediately on resize without changing drafts.

- **Changed:** Mark setup’s low-readiness and retry defaults as recommended while retaining their keys and Back choices.

- **Changed:** Name the spending guard Session limit in setup and refusals, explaining the local-day reset and separate session ledgers.

- **Changed:** Explain Squad and the $0 first free-model contest on the key screen, state the key requirement and lack of an offline demo, and retain visible save timing and exits.

- **Changed:** Clarified setup model-check vocabulary and ready/proven limits in F1 help, while retaining original technical check evidence.

- **Changed:** Clarified preflight confirmation help and marked the displayed Run or Back default as recommended.
- **Fixed:** Give rename and deletion their own help, bind failure details to the current event, and offer a Debate picker requiring exactly two explicitly selected members. Failed-reply receipts distinguish known charges, unknown charges and saved partial output.

- **Fixed:** Prioritize Sessions and transcript search help over underlying guided tasks, and open current error details before saved follow-up material.

- **Fixed:** When a debate fails, unused funding returns immediately and its plan stays available for settling requests already sent.

- **Fixed:** Native judge and Tune candidate requests validate the pinned model’s capabilities without adding a response format to their provider requests.

- **Fixed:** Paid quota continuation keeps a contest within its accepted quote across later calls. A tournament that needs more money pauses with a new quote or a choice to keep its saved answers.

- **Fixed:** Legacy and targeted paid-continuation requests both require the selected contest’s own current held work; an unrelated account pause cannot quote or convert unheld free work.

- **Fixed:** Context-sized PRD summaries and stages subtract the same prompt and separately emitted schema allowance used by request admission, then freeze smaller stage limits that fit the selected models.

- **Fixed:** Stopping an interrupted Census makes each already accepted hunt readable once without resending the unknown request or advancing the blocked pass.

- **Fixed:** Recognize both daily free-request resources, including the real high-balance allowance, in HTTP headers, provider messages and saved pauses; unrelated prefixed and per-minute resources stay ordinary throttles.

- **Fixed:** Release only unused future-call reservations when a started result becomes unknown; keep the original possible charge counted without reserving an automatic resend.

- **Fixed:** Keep rejected provider output out of public usage, snapshots and replay; retain private per-attempt proof with at most 4,096 UTF-8 bytes of raw text plus status, cost facts and full-text digests.

- **Fixed:** Publish matching held-work release facts for manual reopening and explicit paid approval, retaining original reset evidence and distinguishing eligibility from a provider start.

- **Fixed:** Targeted paid continuation requires the selected job to remain held, includes saved future Survey and other native bindings, and clearly prices all held seats in the whole contest.

- **Changed:** New Forecast revision prompts describe the admitted task without once-only execution wording; previously saved prompt sources remain frozen.

- **Fixed:** Treat only exact daily-allowance identifiers as an account-wide pause; similarly named per-minute resources remain ordinary rate limits, including saved legacy errors.

- **Fixed:** Keep normally finished nonempty tournament replies as answers without wording-based reminders, forfeits or extra provider calls; only structured output facts decide unusable answers.

- **Fixed:** Bind a held-job paid quote and its one-use approval to the selected saved contest and work, price its frozen stages without unrelated room models, and refuse unsupported standalone paid conversion explicitly.

- **Fixed:** Publish original-receipt quota hold and reset facts, backfill saved holds once, and expose reset maintenance without claiming a provider start; fallback checks never promise a provider reset.

- **Added:** Cancel an individually selected held reply, case or debate using its current saved marker; release only that job’s unused reservations and retain started unknown charges.

- **Fixed:** Never automatically resend an interrupted provider stream without a saved terminal result; retain its possible charge and labelled recovery, and keep definitive responses, unsent proofs and committed repairs distinct.

- **Fixed:** Recognize daily allowance identity supplied only in HTTP headers, preserve its validated reset and handle non-object error bodies safely without confusing ordinary throttles with daily limits.

- **Fixed:** Recommended tournament Stop retains Retry and Continue recovery choices on reopen without starting new calls or erasing saved answers and charges.

- **Fixed:** Tournament recovery uses the schema-28 live-seat rule for guarded metadata and deterministic reply selection, and releases the current seat's unused hold when carrying a forfeit.

- **Fixed:** Saved free work re-arms once after its originally validated allowance reset, atomically across hard kills; fallback checks remain bounded and do not invent provider resets.

- **Fixed:** Approved paid continuations publish one Running event after their durable provider start even after free-quota episode metadata is removed.

- **Fixed:** Requests blocked by an earlier unknown result report their own identity and unsent state while retaining the earlier cause for review.

- **Changed:** Interrupted requests with a durable provider start and no committed local result remain result-unknown and are never resubmitted automatically. Saved answers and unresolved charges are retained; recovery offers an explicit Stop before a fresh reviewed request. Unstarted claims still resume, and committed rejected-output repairs keep their admitted repair path.

### Compatibility and scripting

- **Changed:** Opening a beta session upgrades its database from schema 26 to 27. Back up the complete data directory while Squad is closed; restore that backup to return to the beta.
- **Changed:** When `SQUAD_JUDGE_MODEL` is unset, use `baidu/ernie-5.5-flash-preview:free` as judge. Explicit model settings are retained.
- **Changed:** Pin the implicit Claude, Fable, OpenAI and Grok defaults to `anthropic/claude-opus-5.5`, `anthropic/claude-fable-5.2`, `openai/gpt-6.2-sol` and `x-ai/grok-4.7`.
- **Changed:** Paid setup starts with Mid-price. Choose Cheap, Mid-price, Premium or individual models explicitly; presets require enough proven members.
- **Added:** Record the newest Squad version that writes a data directory and warn older updated builds about newer data. This advisory record does not reverse schema upgrades.
- **Added:** Use `SSL_CERT_FILE` with a PEM CA bundle to trust a private MCP OAuth issuer. Invalid, empty or unreadable bundles require correction before server startup.
- **Changed:** `squad catalog prove` requires `--free`, `--cheap` or explicit model IDs. Invalid selections and negative or nonfinite `--max-usd` values exit with usage code 2.
- **Changed:** With `--json`, help and version output use versioned JSON records; read their `text` field.
- **Changed:** Identify Squad with application and repository headers on OpenRouter requests, including public catalog requests. Catalog requests send no key or prompt, and the hints host receives no app headers.

### CLI contracts

- **Fixed:** Daily free-request quota pauses use documented exit 7, preserve JSON error/reset/resume information, and respect quiet text output.
- **Fixed:** Theme storage failures return exit 4 with the destination and writable-configuration recovery; invalid names, sources, and name collisions retain exit 2.
- **Fixed:** JSON commands suppress writer-version and default-roster upgrade prose on stderr.

- **Fixed:** Theme and prompt-pack errors offer labelled recovery choices with one recommendation; detailed choices are preserved without an unrelated generic fix.

- **Fixed:** Structured provider refusals forfeit only their tournament seat, distinguish a model declining from provider filtering, and retain the original response for review.
- **Fixed:** Remove prose refusal inference for 1.0: valid paid answers such as “Sorry.” remain answers unless a structured provider or local bounded-reminder outcome says otherwise; heuristic refusal detection is a 1.1 candidate.
- **Documentation:** Describe Retry failed seats, Continue with existing answers and Stop, including purchases and saved-answer behavior; visibly recommend the safest Stop choice in recovery and confirmation menus.

- **Fixed:** Visible answers retain an explicit provider refusal flag in their usage receipt, independently of content filtering and the finish reason.

- **Fixed:** Room runtime errors retain a rejected submission’s original code and explanation.

- **Fixed:** New-mode execution retains typed submission refusals for work-local reporting.

- **Fixed:** Native tournament feedback preserves storage failures instead of mislabeling them as unusable work.

- **Fixed:** Router rejections identify actual SQL and store outages separately from domain internal errors.

- **Fixed:** Rejected results and Thinking updates fail only their assigned work, preserve recovery choices, and let the next queued job run.

- **Fixed:** Submission acknowledgements distinguish store outages, stale work, and domain refusals without losing their original diagnostics.

- **Fixed:** Executor submission refusals retain their original cause and recovery choices in a dedicated capability error.

- **Tests:** Positively unsent worker cancellations require a known zero-cost accounting record while still proving the executor was never polled.
- **Fixed:** Recovery plan caps include settled conservative estimates for earlier lost-receipt attempts, preserving the fresh quote and the existing late-correction accounting rules.

- **Fixed:** Tournament recovery upper-bound prices show all six decimal places from integer microdollars, so small or large caps are never rounded below their admitted amount.

- **Fixed:** Failed paid tournament recovery requires a separate one-use approval above the configured forecast threshold, with Stop selected and fresh price and daily-cap checks before work starts.
- **Fixed:** Tournament cutoffs, empty or filtered answers, and exhausted non-answer reminders forfeit only their seat while retaining actual provider usage.
- **Fixed:** Unclaimed ordinary replies stop blocking tournaments after two minutes, pause their dispatch clock during free-account quota waits, and offer safe dismissal or editing the original question.
- **Fixed:** Terminal work releases its unused generation reservation while retaining the possible charge for a request already sent.

- **Fixed:** Native sends use the billing day assigned at Start for daily limits and settlement.

- **Added:** Tournament and direct-review admission can preview the whole-run maximum and confirm the exact quote once by receipt.

- **Fixed:** Paid retries and regenerations ask for a fresh quote when the earlier price choice cannot be established.
- **Fixed:** Provider timeouts keep their explanation and possible charge without triggering an automatic resend when the result is unknown.
- **Fixed:** Ordinary replies held by a contest stay queued without funding until release.
- **Fixed:** Input remains available for export even when every selected member's queue is full.
- **Fixed:** Lease recovery preserves unsent attempts and carries confirmed-failure timing forward without releasing unresolved charges.

- **Fixed:** Admission includes published prompt cache-write premiums in request quotes.
- **Fixed:** An overbilled contest returns unused and provably unsent holds immediately while keeping possible charges from requests already sent.
- **Fixed:** Reopened native work keeps its original spending run across retries.
- **Fixed:** A contest with exhausted approval requires a fresh explicit receipt before paid work can resume.
- **Fixed:** Cancelling or failing work after sealed zero-charge rejections returns its logical reply attempt without erasing the send history, including when a prepared successor is abandoned after cancellation.

- **Added:** Set `SQUAD_CONFIRM_USD` to change the ordinary confirmation threshold. The default is $2.00, and `squad doctor` shows the effective value.

- **Fixed:** Native provider sends use the confirmation already granted for their logical quote while continuing to enforce the current spending limits.

- **Added:** Exact ordinary Question reviews carry the full reply and retry quote, recover after reopening and move the same hold to the provider call.

- **Fixed:** A provider charge above its request bound immediately reduces the contest’s unused approval. When it uses all remaining funds, the contest stops paid sends and offers a fresh quote.

- **Fixed:** Native recovery preserves unsent attempts and valid approvals, counts late earlier receipts, and carries bounded cooldown credit and fallback pacing across sends.

- **Fixed:** An above-quote provider receipt reduces capacity for every later send, including scopes funded or prepared earlier.

- **Fixed:** A definite native failure can retry within its attempt and spending limits while its possible charge stays reserved for reconciliation.

- **Fixed:** Complete HTTP 429 rejections can release their holds when the provider omits a message and supplies no billing evidence.

- **Fixed:** Saved-data upgrade 28 can resume or replay existing schema objects without overwriting corrected charges.

- **Fixed:** Regeneration supersedes a completed reply while retaining its original price choice and quote, without misclassifying it as failed-work replacement.

- **Fixed:** Native rate-limit retries retain one logical reply attempt while each physical send has its own settled rejection and returned hold before the next admission.

- **Fixed:** Queued requests apply the live limit when the writer admits their actual send.
- **Fixed:** Incomplete provider errors cannot invent zero-cost receipts; valid top-level receipts remain usable despite opaque diagnostics.

- **Fixed:** Counting an unresolved charge at its reserved maximum keeps that cost counted and never authorizes an automatic retry.

- **Fixed:** A receipt for another generation cannot clear an unresolved call or restore spending room.
- **Fixed:** Replacing a job first requires cancelling its unsent prepared calls, keeping their holds recoverable.
- **Fixed:** Every provider POST has its own admission and durable attempt history; a saved rejection is settled before a quoted retry can send.
- **Fixed:** Startup distinguishes both published daily free allowance identifiers from similarly named upstream limits on real HTTP errors.

- **Fixed:** Pending paid calls can be safely abandoned or recovered after a crash; receipt settlement releases their holds once, including after session deletion.
- **Fixed:** Lazy provider requests recheck the current day, limit, prices and session at the actual send; a late refusal releases unsent money and offers a fresh quote.
- **Fixed:** Replacement work preserves immutable original price choices and quotes across approval and reopening.
- **Fixed:** Inner transport retries retain the earlier rejection before sending under a new attempt number; startup rate-limit labels distinguish both published daily identifiers from look-alike names.
- **Fixed:** Retired billing evidence is created by the saved-data migration; deleting an older unopened store now requires an explicit upgrade first.

- **Fixed:** Executor-owned provider attempts send once; parameter repair and rate-limit retries require fresh financial admission instead of reusing a paid permit.

- **Fixed:** The shared admission boundary retains whole-run spending ceilings across stages and reopening, binds one-use approval to the current request and prices, and prevents copied permits from starting another call.

- **Fixed:** Regenerating a reply preserves its original price-class choice and accepted quote, so a free reply cannot silently become paid after a catalog refresh.

- **Fixed:** Probe estimates stay distinct from receipts, unavailable receipts cannot strand holds, and late billing notices and balances reach live clients in order.

- **Fixed:** Receipt corrections explain lower and below-limit charges once; missing-counter corrections replace stale usage costs so replay cannot restore an old charge.

- **Fixed:** Debate quotes identify future replies and judge prompt sizes as planning estimates; larger rendered requests stop for a fresh quote without enlarging accepted spending.

- **Fixed:** Extreme legacy estimates keep consuming capped budgets with saturating arithmetic; corrections cannot add a receipt to an already-charged amount with an unknown baseline.

- **Fixed:** Reopening a room cannot run paid startup or alias probes against its saved free choice; skipped checks explain how to approve a scan or choose free models.

- **Fixed:** Retry and automatic replacement preserve the original price-class choice and accepted quote; missing paid consent cannot become paid consent after a catalog refresh.

- **Fixed:** Unrecoverable work receipts settle at their reserved estimate after five minutes, including known IDs and crashed leases; live requests remain protected and late receipts still correct the charge.

- **Fixed:** Authoritative provider costs settle charges even when token counters are missing; absent counts remain unknown, and corrections still trigger limit warnings.

- **Fixed:** Startup-probe holds missed by a quick reopen are revisited by periodic receipt recovery after their existing grace period.

- **Documentation:** Clarify schema-28 recovery compatibility, replacement markers, session deletion and retained billing/recovery copies.

- **Fixed:** Daily free-quota errors retain their canonical allowance type in billing diagnostics even when no reset time is supplied.

- **Fixed:** Schema-28 backfill leaves non-finite or unsafe historical float estimates without settled authority, preserving the original ledger instead of saturating an integer.

- **Fixed:** Debate first and repair calls draw their own approved quote shares, and new quotes include rendered member prompts and framed UTF-8 history; unchanged paid plans no longer fail an averaged-share or full-context check.

- **Fixed:** Debate round pricing refusals retain their true code and fresh-quote choices; they cannot advance a round as an unscored result.

- **Fixed:** Session deletion scrubs user tables whose names resemble SQLite's internal prefix.

- **Fixed:** Saved-data upgrade notices remain pending across restarts until explicitly acknowledged, with missing recovery copies reported.

- **Fixed:** Session deletion retains receipt replay and conflicting-cost evidence alongside existing billing totals and holds.
- **Fixed:** Session deletion also retains whole-run billing ceilings and one-use approval/start facts for late charges.

- **Fixed:** Existing exports are kept under numbered names unless replacement is explicitly chosen; terminal collisions offer keep both, replace and cancel.
- **Fixed:** Interrupted deletions block room work and offer working restore, finish and later recovery commands.
- **Fixed:** Committed deletions durably retain file-removal intent and resume ledger archiving and file cleanup on startup.
- **Fixed:** Deletion disclosure counts orphan recovery scratch files and includes them in removal commands.
- **Fixed:** Newer saved formats are checked without SQLite before writability probes, chmod, locks, WAL setup or legacy conversion.


- **Fixed:** Refuse newer saved sessions before updating interactive selection metadata.
- **Fixed:** Report completed upgrades with the recovery path and numbered rollback instructions.
- **Fixed:** Session deletion counts retained recovery copies and shows how to remove them; copies are retained indefinitely until explicit removal.

- **Fixed:** Preserve exact closed-beta database bytes in verified recovery copies, announce completed upgrades with their recovery path, and offer labelled retry/cancel choices when storage cannot upgrade.

- **Fixed:** Keep a private, WAL-complete recovery copy before upgrading an existing session schema; a failed copy leaves the original session unchanged, and deletion explains when recovery copies are retained.

- **Fixed:** Legacy quota receipts match native saved errors regardless of JSON key order, preserving the original daily-reset barrier across replay.

- **Fixed:** Admission counts separately emitted response schemas as well as completed messages; previews reserve a bounded sanitized schema allowance and oversized requests stop before transport.

- **Fixed:** Conservative billing estimates and corrections above the daily limit reach headless and MCP callers, including quiet output and tool errors.

- **Fixed:** Fresh paid work and saved per-model debate quotes retain their actual selected price class without authorizing unknown paid upgrades.

- **Fixed:** Price-filtered probe 404s explain that no provider fits the selected cap, retain that cap, and show working startup retry/back choices instead of declaring the model retired.

- **Fixed:** Finalized billing estimates remain inside plan caps and fallback allowances until real receipts correct them, using one integer settled-cost ledger.
- **Changed:** Saved-data schema 28 preserves existing rows, backfills settled amounts, and fences older writers after a private recovery copy.
- **Fixed:** Replaced tournament entrants release their seat while a second live reply remains forbidden; SQL NULL or malformed scheduling metadata stays live in the index; a present replacedBy key, including JSON null, counts as replaced.

- **Fixed:** Quota resets use the original durable receipt across replay and backward clock changes; legacy implausible resets stay ignored and produce explicit retry/resume/cancel advice.

- **Fixed:** Missing or legacy price-class evidence permits only models that are free now; paid execution requires a recorded paid choice or a fresh explicit approval.

- **Fixed:** Unsent transport failures release holds at zero; lost request IDs finalize after five minutes as visible conservative estimates, with live budget updates and automatic correction by late receipts.

- **Fixed:** Completed Patch prompts and every repair/reminder retry must fit context and reserve their full appended messages; oversized input is refused instead of under-reserved.

- **Fixed:** Native fixed plans admit their completed first and repair prompts before sending; unchanged or cheaper saved steps no longer fail an unrelated full-context price check.

- **Fixed:** Later stages of older free plans retain their historical free choice across catalog refreshes instead of silently acquiring a paid class.

- **Fixed:** Older queued work resumes without new price-class metadata; recoverable historical free choices remain protected and unknown choices use ordinary budget admission.

- **Fixed:** Startup explains when an alias has no enforceable probe price and offers refresh, concrete-model selection and cancellation instead of reporting provider silence.

- **Fixed:** Ignore daily quota reset times more than 25 hours after receipt, retain believable reset times, and show when a provider reset time was ignored.

- **Fixed:** Queued and saved-plan work retain the selected free/paid class; a free-to-paid change stops for review unless an exact paid continuation was explicitly approved.

- **Fixed:** Saved fixed-plan steps stop for a fresh quote when current call prices exceed their approved share, before starting a provider request.

- **Fixed:** Reopening honors a lower configured daily cap; explicit increases remain active only for the current session and local day.

- **Fixed:** Interrupted calls without billing receipts stay unresolved and reserved; known-unsent calls release their hold only with explicit zero-cost evidence.

- **Fixed:** Patch admission includes server-issued finding IDs and final retry instructions in its prompt bound before sending.

- **Fixed:** Sync the containing directory before acknowledging settings, roster, writer-version, menu-preference and recovery-manifest replacements.

- **Fixed:** Interrupted deletion receipts keep sessions discoverable and report labelled finish, restore (recommended), and decide-later recovery choices.

- **Fixed:** Slash-command exports use the same private atomic writer as CLI exports, with mode 0600 and refusal of symbolic links.

- **Fixed:** Session deletion retains billing attempt identities, provider receipts, model billing details and unresolved holds alongside totals, and explains what is kept.

- **Fixed:** Publish private saved documents and exports atomically; interrupted writes preserve existing files, never expose a partial new document, and leave replaced scratch paths untouched.

### CLI contracts
- **Fixed:** Keep damaged-session JSON output clean on stderr and include the session, store path, and labelled recovery choices in its `diagnostic` field.
- **Fixed:** Refuse every existing session-deletion receipt, including pending receipts from interrupted attempts, and preserve it and session data. New receipts are reserved exclusively before scrubbing, including concurrent collisions.

### Judging evidence

- **Fixed:** Pause tournament non-answer reminders on daily free quota refusals instead of settling the seat with a fallback answer; retain completed entries for resume.

- **Fixed:** Recognize daily free-quota markers regardless of letter case and preserve the exact HTTP reset time even without a remaining-count header.

- **Fixed:** Preserve history-store outages during member context preparation and retries without inventing a failed seat or fallback result; release a known-unsent attempt at zero cost while retaining prior provider charges.

- **Fixed:** Keep Blow it up rulings resumable on quota exhaustion without inventing a participant judge or replacing retained fallback material.

- **Fixed:** Keep question-first debates collecting while a quota-paused answer resumes, and include the resumed answer in the participant picker.
- **Fixed:** Retain the correct preceding-round feedback across tournament recovery jumps without mixing contests.

- **Fixed:** Bound queued tournament dispatch, preserve watchdog retry deadlines and suspend queued clocks atomically during free-quota pauses.
- **Fixed:** Offer bounded retries, saved-answer continuation and a default Stop after tournament failure; preserve original answers and charges instead of rerunning successful seats.
- **Fixed:** Record an over-limit tournament answer as a forfeited seat with its original charge, while the other entrants keep streaming.

- **Fixed:** Keep substantive numbers and software versions intact when hiding tournament model identities, including resumed runs with older identity maps.
- **Fixed:** Align Blow it up ruling instructions with all three supplied schema statuses and distinguish unchallenged findings from whole-report judge fallback.

### Model catalog

- **Fixed:** Disclose retired saved bindings before startup checks and require an explicit run-local choice for retired proof selections. Cached and newly probed alias targets pass the same retirement check before health checks or execution.
- **Fixed:** Compare catalog drift against acknowledged retirements and hint-only metadata, reject stale captures, and keep historical missing hints from blocking proposals.

- **Fixed:** Refresh release model metadata, hide five vanished IDs and the unserved free router, and audit prices, capabilities, expiry and provider availability in the daily catalog workflow.

### PRD quality

- **Fixed:** Keep the same physical judge eligible when a retained PRD merge resumes after account allowance exhaustion.

- **Fixed:** Bound PRD quality repair by the remaining attempt allowance and reject contrary scope promoted from a single source.
- **Fixed:** Keep guided PRDs anchored to the complete original request and patched plan; repair missing named capabilities and declared producer dependencies, and disclose remaining coverage gaps.
- **Fixed:** Reconcile PRD review remedies, risk state, questions and prose prerequisites with final tasks through bounded repair; preserve historical evidence and keep planned decisions open.
- **Fixed:** Label PRD stage spend from reconciled attempt microdollars and disclose unresolved receipts.

### First run and setup

- **Fixed:** Show the exact key-save destination and visibly refuse early input while the room is still opening.

- **Fixed:** Find spending help by searching for cost or budget, and see how to configure custom models.
- **Fixed:** Check a shared member and judge model once during setup instead of paying for duplicate checks.
- **Fixed:** Complete guided model setup on a first launch even when your key is already supplied by the environment.
- **Fixed:** Approve paid model checks against the same model list that setup actually scans.
- **Fixed:** Choose a usable settings destination or a session-only setup before any provider check.
- **Added:** Save a validated key for later only by completing setup or choosing the explicit save action when quota blocks setup.
- **Fixed:** See current model failures and dated proof in the picker instead of a stale cached success.
- **Fixed:** Use the ready-model action without ending up with an empty selection.

### Money and limits

- **Fixed:** Show exact micro-dollar amounts in spending refusals when the cost, remaining budget or limit is below one cent.

- **Fixed:** Preserve the admitted history snapshot when a reply is replaced, so messages arriving during a quota pause cannot alter its resumed input.
- **Fixed:** Recheck automatic quota limits at provider start, renew held dispatch clocks and publish real resumed starts while keeping paid review available for a held contest after its reset.

- **Fixed:** Stop automatic free-quota retries after three replacements or 25 hours, keeping the saved work resumable through explicit reopening or an approved paid quote.

- **Fixed:** Save and pause daily allowance refusals with missing or unusable reset data, stating a conservative one-hour fallback and the available choices.

- **Fixed:** Verify resumed Crosscheck watchdog deadlines on one forward timeline, including survival before expiry and terminal timeout after the final allowed attempt.

- **Fixed:** Keep ordinary quota replacements runnable in their admitted one-shot invocation without waking unrelated queued replies.

- **Fixed:** Exclude manually retried reply ancestors when reporting resumed question status and current work counts.

- **Fixed:** Keep executor model capabilities aligned after ordinary failover, quota pauses, and approved paid continuation.
- **Fixed:** Prevent manual retry from duplicating a saved replacement reply.
- **Fixed:** Keep Patch authors eligible after an account quota pause.

- **Fixed:** Report resumed questions from current assignments, with explicit quota-paused status and preserved attempt history.
- **Fixed:** Clear historical participation warnings after a resumed stage succeeds while retaining failures from distinct stages.

- **Fixed:** Keep unstarted Crosscheck work resumable through daily quota waits and reopening; start its execution deadline only when the resumed attempt runs.

- **Fixed:** Offer paid continuation quotes for saved Debate and Grill runs using their full native attempt bounds.
- **Fixed:** Carry held model prices through startup, ping and alias checks, reject unpriced aliases before sending, and retain validated free-quota resets in scheduler failure receipts.
- **Fixed:** Anchor direct quota-failure admission to its original acceptance receipt, preserving the pause and replacement after the shared reset-parser upgrade.

- **Fixed:** Apply catalog price ceilings to paid and free model-proof requests before sending them, retaining any stricter approved bound.

- **Fixed:** Preserve quota-paused sessions and paid quotes through contextual help and Esc, with the normal cancel-first and unsaved-draft guards. Wait, Quit and idle Ctrl+C preserve queued native work for resume; reviewing a quote does not count as paid approval.

- **Fixed:** Persist each funded attempt's price ceiling across repeated starts and catalogue refreshes, and convert decimal token rates exactly into provider wire units.
- **Fixed:** Count saved terminal costs once per attempt using reported charges and the ledger's micro-dollar rounding.
- **Fixed:** Constrain contest provider routing to the admission catalogue token prices; retain the price ceiling on retries and refuse unpriced replacement models.
- **Fixed:** Bind paid quota-continuation approval to a one-use quote for the exact saved contest, material, member mapping and amount; require fresh review after any change.
- **Fixed:** Pause saved contests when the account-wide daily free quota is exhausted, show the local reset time and a quoted paid-continuation choice, and use headless exit 7 instead of cycling through free members.

- **Fixed:** State capped follow-up cost once in three lines, preserving the Back default and spending guards.

- **Fixed:** Keep provider-reported charges for failed replies and model checks even when token counts are missing.
- **Fixed:** Stop a supposedly free model proof if a response reports an unexpected or invalid charge.
- **Fixed:** Run an explicitly free Census even when the paid spending cap is exhausted.
- **Fixed:** See the outcome and reported cost of headless planning and model proofs.
- **Added:** Review the paid guided chain before starting and see a likely price and maximum before each stage, including Patch.
- **Fixed:** Keep your selected paid models when accepting stage-by-stage review above the projected whole-chain limit.
- **Fixed:** Keep each stage within its approved remaining budget and output allowance, including reasoning and request fees.
- **Fixed:** Price Patch from its actual rendered prompt and include only runnable eligible replacement authors in its maximum.
- **Fixed:** Approve the exact quoted follow-up and receive a fresh review if its material or price changes.

### The guided chain

- **Fixed:** Mark guided defaults as recommended, keep compact Start controls intact, and describe Enter using the participant selection you entered.

- **Fixed:** Identify Census plan review, Readback readings, Debug test results and PRD review as waiting for you even before their review details arrive. Screen, F1 and Enter defaults agree; missing details default to cancellation.
- **Fixed:** Show committed reading choices and Debug outcome labels on human review cards, with the same recommended continuation and explanation as help.
- **Fixed:** Preserve guided participant text, caret, selection and attachments after preview cancellation, including numeric selections and the empty everyone default; acknowledge free model selection in the existing picker rows.

- **Fixed:** Try eligible untried Patch authors without cycling through authors that already failed on the retained material.
- **Fixed:** Wait for a complete committed replacement before declaring Patch failed.
- **Fixed:** Resume checked follow-up recovery with its admission and cancellation choices intact, clear completed PRD recovery prompts and keep current recovery ahead of older replacement notices.
- **Fixed:** Accept source-backed attack quotations with harmless formatting differences while rejecting invented evidence and changing retry input.
- **Fixed:** Keep completed PRD planning trees through judge repair and restart, with a disclosed local assembly if eligible merge judges are exhausted.
- **Fixed:** Continue exact reviewed recovery after a model change and stop offering retries for superseded refusals.

### Results and saved documents

- **Fixed:** Read human command results without protocol records unless you request JSON or diagnostics.
- **Fixed:** Keep exact export filenames, literal links, code fences and Survey prose in saved output.
- **Fixed:** See result totals drawn from accepted evidence and Nancy findings labelled by their recorded stage.
- **Fixed:** See missing Crosscheck remediation stated explicitly instead of a repeated risk presented as a proposed fix.

### Modes

- **Fixed:** Keep confirmed, addition and unresolved Census counts and missing-review phases in the opening; verify free Census at zero and exhausted paid caps.
- **Fixed:** Publish expired Crosscheck assignments as terminal work events, end legacy headless runs at native completion, and identify malformed priority keys in repair feedback.
- **Fixed:** Require four checked working participants when recovering Negotiate or Probe admission; select a fourth ready model when available and explain when none exists.

- **Fixed:** Retry failed Debug, Trace and Census runs from their committed task fields.
- **Fixed:** Complete, edit or cancel PRD human review without leaving acknowledgement stuck.

- **Fixed:** Keep supplied Forecast rules, deadlines and as-of dates fixed across restart and preserve Grill constraints during rebuilds.
- **Fixed:** Use structured separator input normally and get a roster-change choice when Probe or Negotiate needs another participant.
- **Fixed:** Retain Tune proposals and the winning prompt in human output without candidate internals, with clearer damaged-history recovery.
- **Fixed:** Treat cut-off negotiation output as incomplete instead of accepting it as a finished agreement.

### Sessions

- **Fixed:** Keep quit and stop controls visible alongside the compact start choices in resumed sessions.

- **Fixed:** Refuse copied session identities before changing data and reserve deletion safely before clearing conversation records.

- **Added:** Rename sessions and confirm deletion from the session picker or the sessions commands.
- **Fixed:** Keep saved files by default, external exports and recorded daily spending when deleting a session, and refuse deletion of an open session.
- **Fixed:** Prevent stale resumes from reopening deleted sessions and keep the ledger recoverable when cleanup is blocked.
- **Fixed:** Restore the resumed room's saved models and serialize concurrent session selection safely.

### The tool server

- **Fixed:** Close the tool server's room even when graceful cancellation cleanup times out.
- **Fixed:** Keep credentials out of helper process environments and validate the HTTP server's bearer token as visible ASCII.

### Install and platforms

- **Fixed:** Harden installer staging and recovery messages, support stock-machine Bash/PATH combinations, and diagnose demo prerequisites before starting work.

- **Added:** Generate shell completions and a manual page, and inspect build identity and clearer doctor checks.
- **Changed:** Use consistent output-file flags and command-specific suggestions for invalid choices.
- **Fixed:** Install on stock macOS without a separate xz command when tar already supports it, with clearer prerequisite and staging failures.
- **Fixed:** Run the installer without awk and keep your custom installation path in removal instructions.

### Reliability

- **Fixed:** Lead reader help with reading controls, distinguish session edit/confirmation footers, clarify model details and help search, use compatible overlay borders, and preserve sub-cent amounts. Correct Debate speaker advice and explain session spending scope and the absence of a packaged no-key demo.

- **Fixed:** Distinguish parameter-routing 404 responses from retired models; retry once without optional hints while preserving required schemas and explicit reasoning settings.

- **Fixed:** Keep key references unique to their actual context, including panel-close and transcript-quit actions.

- **Fixed:** Respect provider cooldowns and structured-output support, and hide credentials echoed in failed-response metadata.
- **Fixed:** Reject incomplete saved event groups and damaged saved rosters instead of resuming an inconsistent room.
- **Fixed:** Keep Shift+End selection working and handle empty Markdown viewports safely.
- **Changed:** Reuse transcript layouts and decode saved events in batches to reduce repeated work during resize and resume.
- **Fixed:** Reach case cards, reports, streaming replies, copying and contextual help through their advertised controls.
- **Fixed:** Keep prior results when a follow-up is cancelled and explain actual pause, stop and approval actions without losing overlay help.
- **Fixed:** Distinguish selected rows across built-in themes and name the completed mode correctly in navigation.

### Documentation

- Refresh recorded walkthroughs, installation guidance and generated command references; recordings retain their original version labels.
- Document a one-command installed-release verification procedure with explicit failure and evidence reporting.

### Development checks

- **Changed:** Partition CI across both runners per platform with exact inventory and disk-space checks.
- **Fixed:** Reject stale terminal-journey evidence after assertion helpers, mappings or source inputs change.
- **Fixed:** Compare help restoration against completed terminal frames, preserving all structural state checks.
