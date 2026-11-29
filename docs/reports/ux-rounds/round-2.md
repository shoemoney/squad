# Squad UX review — round 2 of 7

Score: 6/10

Squad has moved substantially beyond round 1's 4: onboarding now teaches a valid first action, help opens reliably, the key strip survives errors, exports preserve paths, and all eighteen modes can finish through the real TUI. It still falls short of the lazygit/helix bar. Several recovery instructions lead to unavailable actions, stopped-result saving selects unrelated content, search paste changes the composer, and context help often describes the wrong surface. Completion exists in the data and rendering, but long reports scroll its heading and next action out of sight. These are repeatable usability failures, not judgments of synthetic model prose. A 9 would require trustworthy, discoverable recovery at each of these points; 6 credits the functional breadth and repairs without treating the existence of help as sufficient.

## Scope, method and artifacts

- Fresh review of `1230c0b52cecda373c2e364f48a3eff92d557e3a`, Cargo version 0.3.0, on dev3, 2026-11-29. Read round 1 from `origin/ux/round-1-review` before testing.
- Built the actual CLI and mock provider using `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 scripts/offline-room.sh --scenario happy --tmux 120x36`; build passed in 30.64 seconds. Drove the real binary through tmux, not a seeded widget or RoomHandle-only test. No full test suite was needed for a report-only change.
- Completed **all eighteen modes at 120×36 and again at 80×24**, with the documented fixture commands. Read the session SQLite database in read-only mode while driving; observed COMPLETED for Debate and COMPLETE for each other mode. The wide room had eighteen inactive contests and **zero work rows with errors** after the full sweep. Compact completion was individually checked before launcher cleanup.
- Ran every fixture scenario: happy, slow, auth-401, rate-429, server-500, malformed, partial-stream, catalog-down, accounting-timeout, one-member-offline, human-steps. Failure runs began at 80×24 and surviving TUIs were also inspected at 120×36. Catalog-down exits before a TUI exists; retained its shell output separately.
- In human-steps, completed question-first Debate and Grill after actual participant picks, Readback with `/answer` and `/continue`, Debug with `/answer O1 resolver returned no address`, and PRD with `PRD_HUMAN_REVIEW=1` and its continuation prompts. Census continuation was exercised in both happy sweeps.
- Walked F1–F12, focus/message actions, search with matches and none, `/export`, collision retry, `/save`, missing-parent save failure, `/set`, `/stop`, `/clear`, `squad -r`, invalid resume ID, doctor with/without fixture configuration, missing-key PTY launch, preflight approve/cancel, and 60×15 → 120×36 resize. F2–F4/F10/F11 are unassigned; they are not advertised as working panels.
- Opened F1 on reached mode start/finish, pick, human, panel, search, export, settings, error, cancellation, stop and resumed states. Tried it below minimum size too: the size-recovery screen remains, with explicit resize/exit instructions. CLI errors are shell diagnostics, not interactive help states. This is not a claim to have reached every possible protocol error or every transient startup frame.
- Used only the isolated fixture and synthetic prices/key. No real key, `.env` read, or paid request. CLI missing-key checks used explicit `/dev/null` or a nonexistent temporary config filename; never executed the printed key setup recipe.
- Opened lazygit in this repository and helix on `docs/offline-fixture.md`; compared simultaneous 80×24 PTYs and opened all three in side-by-side xterms on `DISPLAY=:1`. Captured their help, command completion and Esc behavior. k9s comparison is limited to `k9s help` and its official command documentation; no cluster was available.
- **Recording:** `/tmp/squad-ux-round2/first-run-80x24.cast` (615,212 bytes, asciicast v2). Actual first-run journey: onboarding, F1, mode reference, ordinary chat, settings, export success/collision, model panel, then all eighteen modes and quit. Replay: `asciinema play /tmp/squad-ux-round2/first-run-80x24.cast`. It is a local artifact, not uploaded or committed.
- Text captures and temporary driving scripts: `/tmp/squad-ux-round2/`. Captures below are excerpts with irrelevant screen columns/rows omitted; wording is retained. The report contains the essential evidence because `/tmp` is not durable storage.
- Corrected harness mistakes before relying on results: a restored export draft initially concatenated with a new command; bracketed paste was initially used to populate help/search filters. Help ignores paste, while search routes it into the composer (finding 4). Retested filters with literal key events. Neither the concatenated command nor an ignored help-filter paste is counted as a parser defect. Some immediate post-commit frames lagged database completion; conclusions use settled frames as well as authoritative state.
- Only this report is changed/committed. The task's single-file restriction takes precedence over the usual wiki-update rule. Build artifacts are cleaned with `cargo clean` at completion.

## Round 1: all twelve findings rechecked

| # | Round-1 finding | Status | Runtime evidence / remaining gap |
|---|---|---|---|
| 1 | Completed contests look unfinished | partly fixed | All 18 reach terminal success; shared Complete/Save headings replace live phases and Survey's empty awaiting-ruling cards are gone. Long terminal reports hide those headings at the live bottom; Census still says to stop its already-completed claim. Findings 5 and 9. |
| 2 | Esc on model panel stops underlying contest | fixed | F8 → Esc closes details during slow Forecast without stopping it. First subsequent Esc arms stop; second stops. Preflight N produces a clean Cancelled card. |
| 3 | No usable context-help entry point | partly fixed | F1, transcript `?`, `/help rank`, filter, paging and topic navigation work at both sizes. Composer-mode context, transient panels and expanded-detail precedence remain wrong; human guidance is skeletal. Findings 6–8. |
| 4 | Old errors impersonate current state | partly fixed | 401 banner disappears on `/clear`; cap banner does not resurrect after resume with cap raised to 200, and a new reply succeeds. However old failed-contest recovery persists below that successful reply: `Next: Inspect failed work...`. This is stale recovery state, not a resurrected 401. Finding 9. |
| 5 | Recovery clipped into one footer row | fixed | Cap rejection wraps at 80 columns and preserves the stable Help/Quit strip; F1 retains full notice details. Unknown command spelling suggestions work. Generic recovery advice can still be wrong, separately recorded below. |
| 6 | First run invites invalid unaddressed chat / missing-key wall | fixed | Start here teaches `@all <question>`, live `@member0`, `$` modes and F1; placeholder includes `@all`. Missing-key PTY prints key URL, selected config path, protected shell recipe and doctor command, then returns to shell. |
| 7 | Failed/stopped/cancelled have no recovery affordance | partly fixed | Explicit terminal headings and rerun advice now exist, including malformed Rank and cancelled Debate. Rerun names the wrong history key; failed-reply recovery may have no selectable reply; stopped `/save` selects older content. Findings 1–3. |
| 8 | Export failure discards destination editor | fixed | Repeated `/export room` keeps `squad-export.md` editable, explains collision, offers `squad-export-2.md`; Tab accepts it. Missing-parent `/save` names the folder and offers `/save out.md`. |
| 9 | Pick examples name nonexistent roster members | fixed | Actual human-steps prompts show `Select: @member0 @member1` for Debate and `Select: @member0` for Grill, list eligible live names and distinguish picks from ordinary messages. Both selections advance. |
| 10 | Incomplete settings inventory / weak receipt | fixed | Bare `/set` shows all eight current/range/default/purpose rows. `/set ROUNDS 2` displays `ROUNDS: 1 → 2 · applies to the next contest` F1 may choose the wrong topic while the table is open, but the table/receipt repair is real. |
| 11 | Search / F-key state undiscoverable | partly fixed | Permanent INPUT/TRANSCRIPT, Ctrl+F/F6/F1/Ctrl+C strip; no-match recovery copy; unavailable F5/F7/F9 explain what to run. Detail remains sticky and can hijack help; search paste and empty-match query visibility need work. |
| 12 | Save filename comes from unrelated failed prompt | fixed | After `@missing UX_ERROR`, completed documented Rank and saved `prioritize-by-user-i-1.md`, with `Saved Rank result → <absolute path>`; file begins with the Rank report. Tune likewise saves from its own prompt. A separate Debate follow-up title still uses an older chat topic (finding 11). |

## New findings, ranked by user impact

Severity: P0 = stuck with no demonstrated route forward, P1 = confused / advertised path fails, P2 = polish. No unrecoverable P0 demonstrated: commands, dismissal or quit remain available. These P1s nevertheless violate the requested no-walls standard.

### 1. P1 — Retry advice points at replies that do not exist

**Where:** auth-401, rate-429, server-500 and member0 in one-member-offline; send `@all Why test software?`. Requests fail before an assistant delta. At 120×36 the whole short transcript contains only the user message (or successful siblings), not a failed reply for that member. Press F6 and `t`.

```text
PROVIDER_ERROR (HTTP 401): Synthetic fixture failure
Next: Read the error; select failed reply work and press t to retry.

[after F6, t]
Focus a member reply to retry it
Next: Read the error; select failed reply work and press t to retry.
```

**Why:** The sole advertised recovery action has no target. A partial-stream failure does create visible incomplete/failed cards, but repeated transcript Down/`t` attempts still reported `Focus a member reply to retry it`. Visible failed text alone does not guarantee a selectable context record. Malformed Rank also receives generic reply-retry advice although it needs a new contest.

**Fix:** Materialize a selectable failed-work card before the first delta, including member, cause and available action. Generate recovery from the failed request/work kind; use a rerun/edit action for terminal contests. State how to select it (F6 then arrows).

**Likely files:** `crates/squad-tui/src/session.rs`, `transcript.rs`, `app.rs`, `help/mod.rs`, `help/content/errors.rs`, `widgets/contest_status.rs`.

### 2. P1 — Every terminal rerun hint names the wrong history key

**Where:** malformed Rank, stopped Forecast, cancelled Debate. Follow the new instruction from the empty composer.

```text
Run it again: press Up to recall and edit the command; submitting starts a new contest.
> @all your question…  ·  F1 help
```

Plain Up leaves the empty composer unchanged. Alt+Up restores the previous multiline Rank command (capture `malformed-alt-up.txt`). The editor actually maps history to Alt+Up/Alt+Down in `input_events.rs`; ordinary Up moves within the draft.

**Why:** This is the primary new escape from a failed contest, and following it does nothing. A new user cannot infer the modifier.

**Fix:** Advertise Alt+Up consistently, or implement Up-as-history at an empty draft. Generate terminal instructions from the editor's real binding inventory; include history in help.

**Likely files:** `widgets/contest_status.rs`, `input_events.rs`, `help/bindings.rs`, `help/content/room.rs` under `crates/squad-tui/src/`.

### 3. P1 — Saving a stopped run exports an unrelated earlier reply

**Where:** In slow, complete ordinary chat, start Forecast, `/stop`, then follow the footer's `/save` advice.

```text
FORECAST
  Stopped
  The contest ended before all work finished.
Saved message → /tmp/tmp.MORNNsOj31/home/source-fixture-membe-1.md
Next: Review partial results with /save or start a new contest.
```

Opening that saved file yields exactly `SOURCE_fixture/member4`, from the preceding ordinary chat. It contains no Forecast partial report. `save::plan` excludes stopped/failed/cancelled contests and falls back to an earlier successful contest or assistant message.

**Why:** An apparently successful preservation action saves the wrong subject. This is worse than a clear unavailable-action message.

**Fix:** Make the offered action explicitly export the stopped contest by ID when supported. Otherwise say partial saving is unavailable and offer `/export` with the appropriate scope/ID or a transcript export. Include source/mode in the confirmation before writing when a fallback would change the subject.

**Likely files:** `save.rs`, `help/mod.rs`, `actions.rs`, `app.rs`, `widgets/contest_status.rs`.

### 4. P1 — Pasting a search query edits the composer instead

**Where:** Empty draft → Ctrl+F → bracketed paste `DNS` → Esc. Retested with literal key events separately; ordinary typed queries do search.

```text
[search open after paste]
No matches · edit the search or Esc · Enter Next · Up Prev · Esc Close
> DNS

[after Esc]
─ Input · To squad · quotes 0 ──────────────────────────────────────────────────
> DNS
```

**Why:** The query was never entered into search; it became a message draft. Pasting into a focused search field is a routine mature-TUI interaction. Help-filter paste is silently ignored instead, another inconsistent editor contract. The initial review harness exposed this, and source inspection confirms Event::Paste bypasses `search_key`.

**Fix:** Route paste to the topmost text editor: export path, help filter, search query, then composer. Preserve the prior draft unchanged. Keep paste literal rather than treating it as key presses.

**Likely files:** `app.rs`, `widgets/help.rs`, `input_events.rs`.

### 5. P1 — Completion and next actions disappear above long reports

**Where:** Live bottom after Tournament, Grill, Census, Survey, Probe, Forge, Forecast, Decide, Negotiate, Blow It Up, Readback, Debug, PRD and Rank, especially 80×24. Completion headers exist when paging up; this is not the round-1 missing-state reducer bug.

```text
[bottom of completed Census, 120×36]
Discovery curve
Pass 1 · plan 1: new 1, cumulative 1, singletons 0
Pass 2 · plan 1: new 0, cumulative 1, singletons 0

Send singletons to $grill. Stop census first to release its active-contest claim.

─ Input · To squad · quotes 0 ──────────────────────────────────────────────────
> @all your question…  ·  F1 help
```

The database says Census is inactive/COMPLETE. Completed Survey's bottom consists of ordinary member source answers, not its Complete/Save header. At compact width Rank ends in split-pair diagnostics; its terminal action is above the viewport.

**Why:** A user following the live screen loses the completion signal and next action exactly when the report arrives. Census's final instruction contradicts the released claim. UUIDs and low-level provenance dominate several final screens.

**Fix:** Pin a compact latest-contest outcome and supported next action outside the scrolling body, or append a terminal action row after the entire report. Remove active-only instructions after terminal state. Collapse internal IDs/provenance behind details.

**Likely files:** `composed.rs`, `ui.rs`, `widgets/contest_status.rs`, `widgets/census.rs`, `widgets/survey.rs`, `crates/squad-core/src/export/census.rs`.

### 6. P1 — Help follows global flags instead of the visible task

**Where:** F1 during most running/completed modes while composer-focused; `/set` table; message action menu after F7 has expanded any verdict. Real captures:

```text
[/set table is visible; F1]
Scores and details
F7 expands verdict reasons, probe matrices, decision scoring and survey details.

[message action menu is visible; F1]
Scores and details
Actions · Enter Quote (1 selected) · Esc Close
```

Without expanded detail, the settings table gets Room composer rather than Settings. Ordinary running-mode composer help also stays Room composer. F6 can reveal mode help, but that focus prerequisite is not taught. Pressing F1 during an armed stop also clears the confirmation before context selection and opens Room composer.

**Why:** The information exists but users must know how to reach it. A sticky F7 boolean outranks the action menu in `help_context`; transient settings content has no topic ownership. Help should explain the visible surface first and the active job second.

**Fix:** Give each overlay explicit context ownership; resolve topmost visible surface before detail flags. Include active mode/phase in composer help or a prominent contextual link. Preserve/describe stop state when help is invoked.

**Likely files:** `app.rs` (`help_context`, key dispatch), `widgets/help.rs`, `help/content/room.rs`, `help/content/panels.rs`.

### 7. P1 — Human-step help omits the answer syntax it exists to teach

**Where:** Readback, Debug and PRD human review. The underlying cards have useful specific prompts; F1 replaces them with generic advice.

```text
Human review
The contest is waiting for your observation or decision. Answer in the
composer or use /continue when appropriate.
Keys
F1: Help
Commands
/help: Open contextual help
```

Debug's obscured card had `/answer O1 <what you saw>`; Readback had indexed choices and `/answer 3: your own reading`. The help supplies neither, nor explains when `/continue` leaves unresolved entries versus advancing a plan.

**Why:** A user opening help at a pause loses the only concrete instruction. “When appropriate” asks the user to already know the mode contract.

**Fix:** Project the actual pending-human prompt, choices, valid `/answer` example and `/continue` consequences into help. Show `/stop` and exit locally. Retain the precise mode name and step label.

**Likely files:** `help/content/room.rs`, `widgets/help.rs`, `widgets/human_step.rs`, `app.rs`, `session.rs`.

### 8. P1 — Multiline examples never teach how to enter a newline

**Where:** `/help rank`, Trace, Crosscheck, Decide, Negotiate, Debug and Tune examples contain a standalone `--` and multiple lines. At 80×24:

```text
@all $rank impact for effort
--
feature A
feature B
feature C: Start (use your configured roster)
```

Composer help advertises Enter as submit but does not explain Ctrl+J, Alt+Enter or terminal-dependent Shift+Enter. Tested Ctrl+J inserts a newline; source also maps Alt+Enter and Kitty Shift+Enter. F1 filter `Ctrl+J` finds no topic.

**Why:** Users can read a valid example but cannot type it using advertised keys. Pressing Enter after line one submits an incomplete command. External fixture documentation is currently necessary for this basic interaction.

**Fix:** Put `Ctrl+J newline · Enter send` in composer help and every multiline example; make the fallback independent of terminal extensions. Offer “insert example” from the mode reference without submitting it.

**Likely files:** `help/content/room.rs`, `help/content/modes.rs`, `help/bindings.rs`, `widgets/input.rs`, `typeahead.rs`.

### 9. P1 — Error explanations remain generic, and recovery outlives its relevance

**Where:** provider errors, cap-refusal resume, accounting-timeout, catalog-down.

```text
[catalog-down, returned to shell]
resume with: squad -r 01a22750-ab9d-7556-864d-33b13124a653
MODEL_RESOLUTION_FAILED catalog: OpenRouter HTTP 503: Synthetic fixture failure

[raised cap, resumed, new ordinary reply completes]
member0 · complete
  SOURCE_fixture/member0
Next: Inspect failed work; select a failed reply and press t to retry.

[accounting-timeout]
~$0.00 ... pending $5.73 ... 6 unknown
```

401, 429 and 500 get the same generic retry paragraph, not credential/rate/server-specific guidance. Catalog failure has a shell exit but no repair/retry/doctor explanation. Accounting stays responsive with six completed answers, but its unknown cost and reservation have no contextual explanation; F1 is Room composer. The cap banner itself correctly clears, yet the last failed contest still owns the footer after an unrelated successful reply.

**Why:** The user must distinguish failures and billing uncertainty without help, then sees stale recovery after progressing. No reservation leak is claimed: unknown-cost retention may be correct accounting policy.

**Fix:** Use typed diagnostic recovery: 401 configuration/doctor, 429 wait/retry timing, 5xx transient retry/change model, catalog retry/cache/doctor. Explain unknown cost and pending reserve in meter help. Scope persistent recovery to the focused failed object, with a dismiss/return-to-current action.

**Likely files:** `help/mod.rs`, `help/content/errors.rs`, `app.rs`, `ui.rs`, `widgets/budget.rs`, CLI startup/model resolution diagnostics under `crates/squad-cli/src/`.

### 10. P2 — Help filtering searches topics, not the commands/keys inside them

**Where:** Help `/` filter. Typing `retry` and `copy` correctly finds Transcript (and recovery for retry); typing `/set` finds Settings. But Ctrl+J finds nothing, and the implementation searches only topic ID/title/summary, excluding keys/commands/tips and generated references.

```text
All topics · / filter: Ctrl+J
No topics match. Backspace edits the filter.
```

**Why:** This is a useful topic browser but weaker than an action palette. Users cannot reliably discover an advertised command by its spelling if it only occurs in topic content. Up/Down also move topic selection and scroll content simultaneously, making detail reading shift the topic cursor.

**Fix:** Index the full rendered reference, bindings and aliases. Separate topic navigation from content scrolling, show match count and position, and allow supported actions to execute or insert a draft from results. Accept literal paste into the filter.

**Likely files:** `widgets/help.rs`, `help/mod.rs`, `help/bindings.rs`, `typeahead.rs`.

### 11. P2 — Debate follow-up title can still come from an earlier chat

**Where:** Compact first-run room: ordinary `@all Why test software?`, then explicit `@member0 @member1 $debate Compare designs @judge`, complete Debate.

```text
Follow-up to accepted verdict
Debate · Why test software?
Ask a follow-up with @judge
[Follow up] · quotes this verdict to @judge only
```

The submitted debate was Compare designs. This is distinct from the repaired saved filename in round-1 finding 12.

**Why:** The result/follow-up looks attached to the wrong question and undermines confidence about what the judge evaluated. No claim that the engine received the wrong material.

**Fix:** Derive the accepted-case title from its owning contest setup, never the room's earlier prompt. Verify chat → debate → follow-up and resume with two different topics.

**Likely files:** `session.rs`, `composed.rs`, `widgets/case.rs`, `widgets/debate.rs`.

## All eighteen modes

Ratings evaluate what a new user can infer from the application, not engine correctness. Every row completed at **both** sizes. Start includes discovery/examples; progress includes actual live cards; finish/next reflect the live-bottom screen, not a header obtainable only by scrolling. Help is partial throughout because generic composer context and omitted editor keys apply broadly; explicit mode topics do contain purpose/start/export commands. No mode is marked bad merely because fixture prose is synthetic.

| Mode | Start clarity | Progress clarity | Finish clarity | Next step | Help accuracy | Runtime observation |
|---|---|---|---|---|---|---|
| Debate | good | good | good | good | partial | Real picks, rounds, verdict, winner and judge follow-up; stale follow-up topic after prior chat. |
| Tournament | good | good | partial | partial | partial | Bracket/champion present; match details push terminal action above compact viewport. |
| Grill | good | good | partial | partial | partial | Live roster pick and questions/answers clear; final Q&A appendix displaces Complete/Save. |
| Census | good | partial | partial | partial | partial | Pass/plan and discovery curve visible; `/continue` advances; final text still says stop an inactive census. |
| Crosscheck | partial | partial | partial | partial | partial | Needs multiline source; F5 grid works, report full of case/claim IDs and terminal heading scrolls away. |
| Survey | good | good | partial | partial | partial | No stale awaiting-ruling placeholder; source replies finish below claim map and its terminal action. |
| Probe | good | partial | partial | partial | partial | Matrix/tree and F7 available; dropped checks/UUID diagnostics dominate tail. |
| Forge | good | partial | partial | partial | partial | Deliverable and provenance preserved; Borda/steal appendices dominate compact finish. |
| Forecast | good | good | partial | partial | partial | Framing and pooled 55% result; revisions/cruxes can hide completed state at 80 columns. |
| Decide | partial | good | partial | partial | partial | Options/rubric/scores visible; multiline help lacks newline keys; sensitivity tail displaces next action. |
| Negotiate | partial | good | partial | partial | partial | Private-role rehearsal and playbook; terminal next action above lengthy tables/transcript. |
| Blow It Up | good | partial | partial | partial | partial | Surviving attacks, mitigation, rebuttal retained; report tail lacks terminal action. |
| Readback | good | good | partial | partial | partial | Actual choices, answer and continue work; final unresolved OPEN entries need a clearer completed-with-open-items recap. |
| Debug | partial | good | partial | partial | partial | RUN THE TEST and `/answer O1` clear on card; help loses syntax; report/patch tail hides terminal action. |
| Trace | partial | partial | partial | partial | partial | Multiline source; F9 claim selection works; source ledger is useful but final action scrolls away. |
| Rank | partial | good | partial | partial | partial | Items/`--` multiline entry untaught; order and judgments good; diagnostics at bottom, wrong rerun key on failure. |
| Tune | partial | good | good | good | partial | Generations and held-out gain, winner/diff, Complete and `/save` fit; multiline input keys omitted. |
| Bass Ackwards PRD | good | partial | partial | partial | partial | Backward trees/review/must-haves, successful auto-save path; intermediate labels and long checks/provenance need clearer recap. |

Completed-state evidence includes COMPLETE for each non-Debate mode and COMPLETED for Debate, `active=0` in the wide room. PRD checks may say `Every DoD item served: false`; that is report content/limitations, not evidence the workflow failed. Census's WAITING_FOR_PLAN and Readback/Debug/PRD human waits were advanced through actual user commands, not database writes.

## Failure and slow/human scenario table

“Exit visible” means shown in the current screen, not merely a known key. All interactive states retain Ctrl+C in the permanent strip. “Partial” means advice is present but insufficient or points at an unavailable target.

| Scenario | What the user sees | Next action visible? | Exit visible? | Actual result / help |
|---|---|---|---|---|
| happy | Answers and mode reports; Complete/Save headings | yes, sometimes above viewport | yes | All 18 finish at both sizes. |
| slow | `think`, then progressive reply; Forecast FRAME/framing | partial | yes | Completes; stopping shows Stopped; F1 in input is generic. |
| auth-401 | `PROVIDER_ERROR (HTTP 401)`; no failed reply card before any delta | partial, unusable retry target | yes | `t` says focus a member reply; help repeats generic retry, omits credential repair. |
| rate-429 | `PROVIDER_ERROR (HTTP 429)` after attempts; no assistant card | partial | yes | No useful wait/retry guidance; same generic recovery. |
| server-500 | `PROVIDER_ERROR (HTTP 500)`; no assistant card | partial | yes | No server-specific recovery; same missing-card issue. |
| malformed | Rank Failed; too few valid comparisons; skipped members; Invalid rank response | partial | yes | Terminal FAILED verified; rerun says Up, footer suggests reply retry. |
| partial-stream | `incomplete · failed`, `partial`, PROVIDER_NETWORK_ERROR, output-stopped explanation | partial, retry target not reachable | yes | Actual failed cards are visible; repeated transcript navigation/`t` still says focus a member reply. |
| catalog-down | MODEL_RESOLUTION_FAILED catalog HTTP 503, a resume command, then shell | partial | yes, returned to shell | No interactive F1 state; no Fix/doctor/cache/retry guidance. |
| accounting-timeout | Six complete replies; `~$0.00`, pending $5.73, `6 unknown`, member cost n/a | no specific accounting action | yes | Room responsive; no assertion that retained reserve is wrong; help does not explain it. |
| one-member-offline | Five complete replies, member0 remains idle, HTTP 503 footer | partial | yes | Error text does not identify missing member on the main screen; no failed member0 card. |
| human-steps | Eligible picks, indexed Readback choices, Debug test, PRD review | yes on cards; partial in help | yes | Picks, `/answer`, `/continue` all advance to success; PRD human-review setting explicitly enabled. |

Additional recovery checks: malformed Rank FAILED, preflight Debate Cancelled, slow Forecast Stopped, cap admission Failed, missing-key shell exit, invalid resume ID with copyable session commands, empty `/save` guidance, bad `/set`, typo command, missing-parent save and export collision. `/clear` teaches that spend is retained. Cap-raised resume removes the obsolete cap banner but leaves the old failed-contest next-action line after new chat success.

## Help-accuracy audit

### Advertised actions that fail or mislead

| Advertisement | Actual behavior | Assessment |
|---|---|---|
| `press Up to recall` on failed/stopped/cancelled cards | Up moves within draft; Alt+Up recalls | Wrong key; finding 2. |
| `select failed reply work and press t` after pre-stream 401/429/500 | No failed reply to select | Missing action target; finding 1. |
| Same reply-retry advice on terminal malformed Rank / prior failed admission | It is a contest failure, not necessarily retryable reply work | Wrong recovery class; findings 1/9. |
| `Review partial results with /save` after stopped Forecast | Saves earlier ordinary reply | Wrong saved source; finding 3. |
| Census final `Stop census first to release its active-contest claim` | Contest already inactive/COMPLETE | Stale active-state instruction; finding 5. |
| Global `?: help` presented inside overlay while normal composer is underneath | After closing help, `?` types in composer | Scoped in actual behavior, insufficiently qualified in global list. Permanent INPUT strip correctly says F1. |
| `/help` on visible settings/actions or active mode | May select Composer or sticky Scores and details | Entry point works; topic inaccurate, finding 6. |
| Human review says answer in composer / continue “when appropriate” | Correct broad concept; omits actual syntax/choice semantics | Incomplete help, finding 7. |

No invented command was discovered in the tested references. `/help rank` and `/help settings` work; `/help export` filters toward export help. Mode references show real scope names. F1/Esc, topic Enter, `/` filtering, Up/Down and PgUp/PgDn work. Their dual scroll/select behavior is awkward, not an inert key. `?` remains literal in composer and filter; transcript `?` opens help as intended. Ctrl+C exits with help open. q is explicitly advertised for transcript, not composer/help.

### Working controls missing from the in-app references inspected

Source audit of `input_events.rs`, `app.rs` and the complete help registry complements runtime checks; this table is the discovered set, not a claim about every terminal-specific sequence.

| Working key | Purpose | Verification / documentation gap |
|---|---|---|
| Ctrl+J | Insert newline | Runtime; absent composer/multiline-mode help and filter index. |
| Alt+Enter | Insert newline | Source-backed; terminal-sensitive raw sequence not separately certified this round. Missing help. |
| Shift+Enter with Kitty enhancement | Insert newline | Source-backed conditional; tmux/xterm capability not certified. Missing fallback explanation. |
| Alt+Up / Alt+Down | Previous/next sent input | Runtime; absent main references; terminal cards wrongly say Up. |
| Ctrl+A | Select entire draft | Runtime; absent composer help. |
| Shift+arrows / Shift+Home/End | Select draft text | Source-backed editor behavior; omitted composer help. |
| Left/Right, Home/End, Backspace/Delete | Standard draft cursor/edit operations | Editor/source audit; not enumerated in composer help. Ordinary editing works, but the End/live-follow distinction needs scoping. |
| Shift+Tab | Previous completion | Runtime BTab reaches suggestions; absent Suggestions help. |
| Down / Shift+Enter in search | Next / previous match | Runtime; local hints list Enter and Up only, though these alternatives work. |
| Mouse wheel | Scroll roster or transcript by pointer region | Source-backed; not listed in the inspected help. No physical-wheel usability claim. |

Transcript `Space`, `t`, `r`, `x`, Ctrl+Y and q are documented in help/global references; F6/arrows/Enter reaches message selection/actions and quote insertion. Copy initiation was reached, but actual host clipboard receipt was not verified. Retry was attempted after a partial stream and before any stream; neither produced a reachable retry target in these runs. End's live-follow action is documented; plain editor End also has cursor semantics, which should be explicitly scoped rather than called universally global.

### Context coverage in reached states

| State | F1 result | Accuracy / missing content |
|---|---|---|
| Empty room | Room composer | good start concept; editor history/newline missing |
| Recipient / `$` / slash suggestions | Suggestions | works; syntax modifiers omitted |
| Running/finished mode, input focus | Room composer, or sticky Detail after F7 | generic; mode help requires transcript focus or explicit topic |
| Mode, transcript focus | Mode/report/grid/source topic depending focus | useful, but global detail flag can win |
| Participant details | Participant details | purpose and arrows correct; Esc works |
| Debug panel | Debug panel | toggle works; counters still not explained |
| F5/F7/F9 unavailable | Notice explains prerequisite; help may be generic/Error | better than silent no-op |
| F5/F7/F9 with real report | Actual expansion/claim navigation works | report-specific discovery still weak |
| Search match / none | Transcript search | typed query navigation correct; paste misrouted; no-match line omits query itself |
| Export / collision | Export destination | correct path editor retained; action/exit shown |
| `/set` table / receipt | Composer or Scores and details | wrong visible-surface ownership |
| Participant pick | Participant selection | live roster guidance on card; help terse |
| Human step | Human review | right general topic, missing actual question and syntax |
| Preflight | Plan confirmation | y/n and cancel work at 80×24 |
| Armed Esc stop | Room composer after F1 cancels arm | no explanation of stop confirmation |
| Provider/parser failure | Errors and recovery (unless higher-priority surface) | full notice available, recovery too generic |
| Stopped/cancelled/failed | Composer or mode depending focus | visible card now exists; wrong rerun key persists |
| Resume | Composer with resumed-session header | history restored, no old cap banner; earlier failed recovery can persist |
| Below minimum | Terminal-too-small recovery screen | required size, resize preservation and Ctrl+C shown; no help overlay visible |

## Direct comparison with mature TUIs

Observed lazygit 0.66.3 and installed helix in simultaneous 80×24 sessions, with side-by-side xterms on the desktop. No reference files edited, staging action executed, or repository mutation performed.

| Convention | lazygit, directly observed | helix, directly observed | Squad gap |
|---|---|---|---|
| Help entry / context | `?` opens local keybindings headed Local | Space opens a which-key menu with actual next keys | Squad F1 opens, but can choose a global detail flag over visible settings/actions or ignore current mode. |
| Find an action | Type `stash`: two matching actions, explanation panel, Enter executes selected action | `:open` filters commands, shows description and aliases | Squad filters topics; no action execution or example insertion; full command/key bodies not indexed. |
| Footer | `Execute: <enter> | Close/Cancel: <esc>` follows the visible menu | NOR status plus command prompt/completions or pending-prefix label | Squad's permanent strip is a real improvement, but lacks newline/history and can leave irrelevant recovery active. |
| Progressive disclosure | Local/global key list, filter, selected-action explanation | Prefix keys reveal only relevant next bindings | Squad appends a long global-key block to every topic, consuming scarce 80×24 space. |
| Esc | Filter/menu dismissed to repo without running selected command | Space menu / colon prompt dismissed to normal mode | Squad panel dismissal now behaves safely. Two-Esc contest stopping is discoverable in its notice; F1 discards the armed state without explaining it. |
| Safe editable state | Filtering stays in the visible control | Colon completion describes command before execution | Search paste changes a hidden/underlying message draft; help paste ignored. |
| Outcome confidence | Active pane/action remain legible while navigating | Explicit mode/command state visible | Squad live-bottom reports often lose the job outcome and Save action above the viewport. |

Reference captures:

```text
[lazygit, filtered help]
s Stash
S View stash options...
Filter ('@' for keybindings): stash
Execute: <enter> | Close/Cancel: <esc>

[helix, command completion]
Open a file from disk into the current view.
Aliases: o, edit, e
:open
```

For k9s, `k9s help` provides named commands/flags and per-command help. Its [official commands reference](https://k9scli.io/topics/commands/) documents context mnemonics via `?`, colon resource commands, slash filtering and Esc leaving view/command/filter mode. This is documentation comparison only; no operational cluster comparison is claimed.

## Top ten fixes to gain at least one point

These should move a strict rerun toward **7/10**, if verified through the same real fixtures. They are prioritized by broken user journeys, not implementation size.

1. Render/select failed work even when a provider fails before the first delta; make retry target real.
2. Correct every rerun hint to Alt+Up, or support plain Up on an empty draft; document history.
3. Bind partial-save actions to the stopped contest and prevent silent fallback to unrelated results.
4. Route paste into the focused search/help/export editor and preserve the composer draft.
5. Keep latest outcome and supported next action visible at the live bottom of long reports; remove terminal Census's stop-claim instruction.
6. Resolve help from the topmost visible surface, then active mode/phase; eliminate sticky F7 masking of settings/actions.
7. Put the actual pending-human prompt, valid answer example and continuation consequences in F1 help.
8. Teach Ctrl+J newline and Enter submit beside every multiline example; expose other editor modifiers in help.
9. Add typed provider/catalog/accounting recovery and retire irrelevant failed-contest footer guidance after users move on.
10. Turn help filtering into full command/key search with insertable examples; fix Debate follow-up titles to use their owning contest.

## Tools and access needed next round / limits

No additional Linux software is required to reproduce this report. The offline fixture, tmux, asciinema, xterm, lazygit, helix, k9s, VHS and ffmpeg are already installed. Keep the fixture: it removed round 1's execution-coverage limitation and enabled two full eighteen-mode sweeps without paid calls.

Concrete remaining needs:

| Need | Setup / install command | What it would verify |
|---|---|---|
| Interactive macOS terminal access with this revision and loopback fixture | On an available Mac: `brew install rust tmux asciinema helix lazygit k9s`; build with `cargo build -p squad-cli --bin squad --example mock_openrouter`; run `scripts/offline-room.sh --scenario happy` | Native terminal key sequences, resize/restore, clipboard receipt and screen behavior outside Linux tmux/xterm. Access is the missing resource; no live model key needed. |
| An agreed physical-terminal compatibility matrix (Terminal.app plus a Kitty-capable terminal) | `brew install --cask kitty` where appropriate; retain normal Terminal.app as baseline | Conditional Shift+Enter/Kitty support and Ctrl+J fallback, real OSC52 clipboard receipt, actual paste semantics. |
| Accessibility session with an actual screen reader and terminal | On Linux test desktop: `sudo apt-get install orca gnome-terminal`; needs an interactive audio/desktop session | Reading order, focus announcements, long report/help navigation. No screen-reader usability claim this round. |
| Optional disposable Kubernetes cluster only if k9s is to become a live fourth comparator | `go install sigs.k8s.io/kind@latest` (requires working Docker), then `kind create cluster --name squad-ux-review` | Real k9s context help/footer/error navigation. Not necessary to fix Squad's demonstrated issues. |

Not verified: real provider/authentication recovery, network jitter beyond fixture scenarios, paid pricing/answer quality, native macOS/Windows terminals, actual system clipboard contents, physical keyboard modifier delivery, screen readers, sustained performance/animation quality, all transient startup-resolution states, and every possible error code. Accounting-timeout was observed as a responsive completed-answer room with unknown costs/reserve, not followed for the fixture's hour-long hung endpoint. Room-lock contention was not newly exercised; resume and invalid-ID recovery were. The report does not substitute source inspection for these missing runtime checks.

## Verification and cleanup

Both real-TUI eighteen-mode sweeps and all eleven scenarios were exercised as described; source inspection was used to explain observations and audit editor modifiers. No product edits or new tests. Review-owned TUI/reference/xterm sessions are closed at handoff; the requested `cargo clean` is run after evidence collection. The cast and text excerpts remain outside the repository in `/tmp/squad-ux-round2/`.
