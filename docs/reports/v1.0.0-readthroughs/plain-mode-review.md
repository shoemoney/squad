# Independent plain-mode review

Reviewed head: **ec97a30ee7b5810f05336d318c50bc5c7b9d265d**, fetched from `origin/feat/v1.0.x-plain-interactive-r2` on 2026-12-04. Compared `origin/main...origin/feat/v1.0.x-plain-interactive-r2 -- crates scripts docs`; fetched main is `8db7fb8bb0ab9893f0c53d8f3e39776157a474d3`.

Read the original feature report, its repair report, and [the current description and 35-scenario ledger](docs/reports/plain-mode-r2.md:1) first. This is an independent **source review**, not an execution report. No build, cargo command, test, application binary, provider request, push, or repository edit was performed. The only authored file is this report. Historical green logs are the author's evidence, not independently rerun results.

**Result: 30/35 fully implemented; 29/35 fully demonstrated by the inspected tests. Six findings: 6 certain, 0 likely, 0 possible. Verdict: not ready.** “Partial” does not enter either numerator. The implementation count includes reachable recovery and price conditions, not just the fixture's happy path. The test count asks whether keys, resulting text/deliverable, and exit status establish the complete named journey. A test can genuinely drive a fixture journey while missing another condition; the notes distinguish these cases.

## The 35 scenarios

Common execution path: [mode/task/participants/material](crates/squad-cli/src/plain.rs:1642) → [shared parser and Request construction](crates/squad-cli/src/plain.rs:1282) → [native routing](crates/squad-core/src/router/mod.rs:794) → [approval](crates/squad-cli/src/plain.rs:1886)/[progress and human pauses](crates/squad-cli/src/plain.rs:2147) → [shared save controller and plain reader](crates/squad-cli/src/plain.rs:1429). Native mode dispatch includes [new-mode preparation](crates/squad-core/src/router/mod.rs:1803); the plain frontend does not independently implement the modes' algorithms. All PTY rows below use the real binary; [finish](crates/squad-cli/tests/plain_interactive.rs:166) asserts the stated exit status and rejects terminal controls. Tests were read, not run.

| # / scenario | Implemented | Really tested | Walk and evidence / qualification |
|---|---|---|---|
| 1. No key, Enter leaves setup | Yes | Yes | `setup_plain` accepts the empty hidden-key default as leaving, before validation. [Test](crates/squad-cli/tests/plain_interactive.rs:1630) presses Enter, requires exit 0, no credentials and no fixture ping/probe/chat calls. |
| 2. First run with fixture key | Yes | Yes | Destination preparation → hidden key → scan consent → roster → explicit save → room. [Test](crates/squad-cli/tests/plain_interactive.rs:404) reaches a saved Forge result, exit 0, no key echo, and mode 0600 settings. |
| 3. Free setup | Yes | Yes | Shared Picker defaults, proven rows, eligibility, zero paid scan budget, shared judge resolver. [Test](crates/squad-cli/tests/plain_interactive.rs:1656) computes a separate shared-picker reference, compares displayed default IDs and judge, then quits without saving. The first-run test covers actually saving. |
| 4. Paid setup | Yes | Yes | ScanPlan quotes a bound; paid presets and manual rows retain their identity/class over Enter/Back/rescan. [Room-opening retention](crates/squad-cli/tests/plain_interactive.rs:1844), [three bands](crates/squad-cli/tests/plain_interactive.rs:2091), and [rescan/class-switch test](crates/squad-cli/tests/plain_interactive.rs:2229) drive these routes. [Paid-check handoff](crates/squad-cli/tests/plain_interactive.rs:1540) counts actual fixture calls. |
| 5. Enter-only Tournament → Blow it up → Patch → Negative Nancy → PRD | Partial | Partial | Shared lineage and saves are wired, and the fixture chain is driven. F2 prevents accepting a quoted follow-up above $2 even by explicitly choosing Run. [Chain test](crates/squad-cli/tests/plain_interactive.rs:249) counts five `Saved file:` notices and finds `PRD` in some Markdown; it does not assert five distinct stage files and their contents. [Resume test](crates/squad-cli/tests/plain_interactive.rs:737) asserts suffixes, also not contents. |
| 6. Forge | Yes | Yes | Native Forge preflight/confirm and shared save; [grouped PTY](crates/squad-cli/tests/plain_interactive.rs:315), [content assertion](crates/squad-cli/tests/plain_interactive.rs:220): winning fusion text. |
| 7. Tune | Yes | Yes | Adds `PROMPT` and source material, native Tune admission; same grouped PTY requires winning prompt and held-out case in saved Markdown. |
| 8. Forecast | Yes | Yes | Native Forecast admission; same PTY requires pooled 55 and public production-release text in the saved result. |
| 9. Decide | Yes | Yes | Native Decide admission; same PTY requires Build and cost-estimate caveat in saved content. |
| 10. Negotiate | Yes | Yes | Native Negotiate admission; same PTY requires priorities/playbook and the inferred cash-pressure caveat. |
| 11. Readback, human continuation | Yes | Yes | `human` exposes unresolved default and explicit answer route; native version-bound human commit resumes work. [PTY](crates/squad-cli/tests/plain_interactive.rs:540) accepts default continuation and asserts three open items in saved content. |
| 12. Debug, explicit human answer | Yes | Yes | Native answer parser validates O1; explicit answer becomes HumanAnswer and resumes. Same PTY types O1 and requires isolated result content. [Invalid-answer test](crates/squad-cli/tests/plain_interactive.rs:1014) proves repeated outcomes, then valid correction. |
| 13. Trace | Yes | Yes | Source-material branch → native Trace → save. Grouped PTY requires source sentence and Source findings. |
| 14. Rank | Yes | Yes | Semicolon material becomes separate lines, native Rank → save. Grouped PTY requires pairwise support and uncertainty caveat. |
| 15. Debate, answer-pair selection | Yes | Yes | Native question-first collection → read preliminary answers → combinations of two → ContestPick → Debate admission. Human PTY asserts member0 answer appears before selection and member0/member1 in delivered result. **Initial collection has the unquoted spending problem F1.** |
| 16. Grill, lead selection | Yes | Yes | Same collection path, one eligible lead selected; native Grill preflight then revised plan. Grouped PTY actually presses the default selection and asserts revised-plan content. It does not assert a nondefault lead or preliminary-answer ordering for Grill specifically. F1 also applies. |
| 17. Census, human continuation | Yes | Yes | WaitingForPlan → saved-plan default → native CensusContinue. Human PTY requires pass 2 and the saved backup-process plan text. |
| 18. Crosscheck | Yes | Yes | Source-material branch → native Crosscheck admission → save. Grouped PTY requires missing handling and a concrete control. |
| 19. Survey | Yes | Yes | Native Survey admission → save; grouped PTY requires regression and shared-blind-spot content. |
| 20. Probe | Yes | Yes | Native Probe admission → saved decision tree; grouped PTY requires No checks performed and Read the light. |
| 21. Budget refusal | Yes | Yes | Engine reservations enforce the cap; recovery does not default to RaiseLimit. [One-cent/micro test](crates/squad-cli/tests/plain_interactive.rs:2001) presses Enter at refusal, checks no provider chat calls, and exit 0 after quitting. [Zero-budget startup](crates/squad-cli/tests/plain_interactive.rs:1289) verifies verbal recovery. |
| 22. Failed member and recovery | Partial | Partial | Shared controller retains native results and exposes recovery. Some advertised repairs are dead ends (F3). [Test](crates/squad-cli/tests/plain_interactive.rs:501) checks `member0 failed` and an again/Retry/Rematch label, then Back and Quit. It neither retries nor proves a repaired run or preserved healthy saved content. |
| 23. Ctrl+C mid-run, then resume | Yes | Yes | Signal listener precedes termios changes; outer run shuts down the room; reopening recovers durable work. [Slow Survey PTY](crates/squad-cli/tests/plain_interactive.rs:1750) requires 130, then finishes the same Survey on resume with saved content and exit 0. |
| 24. List and resume sessions | Yes | Yes | Start → list → selected existing ID → restored config/history/controller. [Direct session-picker PTY](crates/squad-cli/tests/plain_interactive.rs:2325) checks empty list, existing room identity/store/history, no new room and no provider work on resume. |
| 25. Long result: More, section skip, Done | Yes | Partial | `document` slices at most ten rendered body lines; renderer wraps at 100 Unicode scalar values. [PTY](crates/squad-cli/tests/plain_interactive.rs:1109) drives More/section/Back/Done, but uses byte-size bounds and ≤120 characters, not ten ×100; it does not verify the destination section's text or same-page content after Back. [Renderer unit test](crates/squad-cli/src/plain_document.rs:126) proves 100-character lines and table labels for its sample only. |
| 26. Cancel at prompt families | Yes | Yes | Key/roster/save, task/participants/material, quote/draft, reader/section/result and human routes were traced. [Initial interrupts](crates/squad-cli/tests/plain_interactive.rs:457), [setup interrupts](crates/squad-cli/tests/plain_interactive.rs:602), [reader/result/human interrupts](crates/squad-cli/tests/plain_interactive.rs:635), [retained request](crates/squad-cli/tests/plain_interactive.rs:787), [material Back](crates/squad-cli/tests/plain_interactive.rs:1257) and [human Back](crates/squad-cli/tests/plain_interactive.rs:1910) drive navigation and exits. Ctrl+D is a separate missing case, F5. |
| 27. Invalid-input matrix | Yes | Yes | Menu parser repeats options; invalid roster changes are atomic; rejected keys clear their hidden default; invalid human answers repeat outcomes. [Menu matrix](crates/squad-cli/tests/plain_interactive.rs:2162), invalid Debug test, [invalid key](crates/squad-cli/tests/plain_interactive.rs:2297), and [unavailable roster](crates/squad-cli/tests/plain_interactive.rs:2043) drive these cases. This is not an exhaustive Unicode/control-key matrix. |
| 28. Plain pipes, with/without --plain | Yes | Yes | Dispatch rejects interactive startup before config or session allocation whenever either stream is redirected. [Pipe suite](crates/squad-cli/tests/plain_pipes_r2.rs:126) checks actual EOF pipes, output/status pairs, JSON envelopes, session operations and fixture replies; its final test checks exact TERM=dumb pairs with/without keys. |
| 29. Full-screen guided-chain parity | Partial | Partial | Core decisions/lineage shared and layout limitations disclosed at startup, but F2 blocks explicit high-price continuation and F3 drops editing. Existing fixture chain and participant tests prove a useful subset, not these reachable parity failures. A separate full-screen chain test does not compare these plain paths. |
| 30. Full-screen setup parity (documented scope) | Yes | Yes | Native picker data, eligibility, defaults, price classes and automatic judge resolver are shared. Free reference comparison plus paid persistence/rescan tests establish this scoped claim. Full overlay navigation and manual judge controls are outside this scoped claim; see parity inventory below. |
| 31. Full-screen Debug parity | Partial | Partial | Human defaults, valid O1, invalid corrections, pause and stop work are implemented and tested. Native editing repairs are not transferred to plain input (F3), and expert room commands are rewritten (F4). Tests assert the human subset; none drives those repairs. |
| 32. Ordinary chat | Partial | Partial | Addressed/broadcast replies work and [PTY](crates/squad-cli/tests/plain_interactive.rs:1167) proves both and exit 0. Advertised expert/native room commands become broadcast text (F4); no command test catches this. Send also lacks a numerical price (F1). |
| 33. Very long input and recovery | Yes | Yes | Bounded noncanonical reader rejects overflow and preserves navigation; regular UTF-8 file input is bounded. [PTY](crates/squad-cli/tests/plain_interactive.rs:1059) sends 2048 and 65538 bytes at 12 columns ×4 rows, then imports a multiline file, inspects retained literal content and rejects BEL. No macOS result is inferred. |
| 34. Pasted task plus blank line | Yes | Yes | Every question flushes terminal input and bypasses buffered stdin; progress drains other input. [Paste matrix](crates/squad-cli/tests/plain_interactive.rs:940) uses actual multiline writes and checks no completion/save; [progress typeahead](crates/squad-cli/tests/plain_interactive.rs:978) proves one saved result only after repeated queued choices. These are outcome assertions, not direct no-provider-call assertions. |
| 35. Direct PRD on human-steps fixture | Yes | Yes | Native direct PRD path without forcing optional human review. [PTY](crates/squad-cli/tests/plain_interactive.rs:1795) rejects unexpected human prompts, requires saved PRD deployment/HTTP/restart-test content and exit 0. |

## Findings

### F1 — Paid work can start without a numerical price being shown (certain; high)

Locations: [plain startup](crates/squad-cli/src/plain.rs:706), [chat send approval](crates/squad-cli/src/plain.rs:1563), [question-first route](crates/squad-core/src/router/mod.rs:823), [collection work creation](crates/squad-core/src/router/picks.rs:114). Scenarios 15, 16, 32; also startup with an existing paid configuration and an expired/absent ping cache.

* Chat's recommended Enter choice is “Send within my daily limit.” It shows no estimated/reserved amount or remaining numerical budget. Ordinary messages are queued directly by the native router; setting `debate_confirm_usd=0` does not create an ordinary-chat preflight.
* Fresh Debate and Grill queue paid preliminary replies immediately after Participants. Their later debate/grill quote does not retroactively approve that collection. There is no price approval before the first collection calls.
* Starting or reopening a configured paid room prints “Opening models,” then calls `RoomHandle::open`. [Room startup](crates/squad-core/src/room.rs:438) invokes [ping checks](crates/squad-core/src/ping.rs:480); an uncached paid reachability ping reserves and dispatches before any price is displayed. The handoff test covers a freshly cached approved setup scan, not this case. Paid readiness is separately suppressed unless approved; that does not suppress the reachability ping.

What should happen: before each of these paid dispatches, show the relevant numerical amount/bound and budget, then obtain fresh approval. Keep the native budget gate. This is a **missing price disclosure**, not evidence of bypassing the daily cap; native reservations still apply.

Smallest tests: real-binary PTY with paid fixture and recorded requests, one each for Chat, fresh Debate/Grill collection, and uncached startup. Assert zero generation requests until a numbered price-bearing approval is answered; Enter below the cap may then dispatch. Existing chat/selection tests currently accept these paths without checking the missing price.

### F2 — Explicit numbered Run cannot approve follow-ups above $2 (certain; high)

Locations: [plain controller initialization](crates/squad-cli/src/plain.rs:1276), [select_result](crates/squad-cli/src/plain.rs:1854), [native Enter guard](crates/squad-tui/src/now_what.rs:1816), [default threshold](crates/squad-protocol/src/constants.rs:165). Scenarios 5 and 29; prompt “Next step,” including a quoted “Run this step.”

`App::new` retains the native $2 confirmation threshold; plain initialization does not copy the configured threshold as the full-screen adapter does. More importantly, **every** selected plain result option, including an explicit Run number, is translated into `KeyCode::Enter`. When a quoted follow-up's estimate exceeds that threshold, `now_what_event` handles Enter by selecting Back before examining the selected row. The user returns to the result instead of running the chosen action. Re-entering the numbered Run choice cannot escape the loop. Full-screen users can explicitly press the row's `y` key; plain menus do not translate their explicit selection to that action key.

What should happen: preserve the distinction between accepting the default and explicitly selecting Run; honor the user's configured confirmation policy, retain the safe default above its threshold, and permit explicit approval after the full quote. Do not remove the guard globally.

Smallest test: finish a fixture Tournament, obtain a follow-up quote estimated at $2.01 with daily budget $200, choose the displayed Run number, and require that exact follow-up to start and save. Also assert Enter alone stays safe when the user's confirmation threshold requires explicit approval. Current low-price fixture chain coverage misses this.

### F3 — Advertised edit and judge repairs change invisible TUI state (certain; high)

Locations: [result-action fallback](crates/squad-cli/src/plain.rs:1532), [recovery adapter](crates/squad-cli/src/plain.rs:2455), [native EditPlan](crates/squad-tui/src/now_what.rs:1991), [native ChangeJudge](crates/squad-tui/src/now_what.rs:2149), [native recovery Edit](crates/squad-tui/src/recovery.rs:306). Scenarios 22, 29, 31.

“Edit the plan or question” puts a retained request into `app.input`, closes the native menu, and prints “Edit the request below.” Plain never reads that editor state: it proceeds to its separate Choose a mode/Task flow. The advertised retained editing surface does not appear. RecoveryAction::Edit has the same problem: the adapter prints the notice and returns only `app.pending`, losing the editor handoff.

“Change the judge” sets `app.picker_requested` and `app.quit`, but the result-action fallback does not inspect those flags or set `input.models`; no picker opens. By contrast, Models and CheckKey have explicit plain handling. The judge option is exposed for failed PRDs, promises keeping the roster, and silently returns to the same result choices. A generic startup statement that overlays require the full UI does not explain why this listed action does nothing when selected.

What should happen: adapt these native outcomes into an actual plain retained-request editor and judge-only setup path, or mark the options unavailable and give a concrete quit/resume route at selection. Do not print instructions for an invisible editor. Preserve the distinct judge-only semantics if implementing that action.

Smallest tests: (1) cause a failed result, select Edit, require a Request prompt containing the original complete request, edit and successfully retry; (2) force a PRD judge failure, select Change the judge, require a new-judge prompt and unchanged members; (3) select Edit from a pre-start refusal and prove the retained brief appears. The member-failure test only sees recovery labels and leaves.

### F4 — Expert/native room commands are sent to models as chat (certain; medium)

Locations: [chat normalization](crates/squad-cli/src/plain.rs:1547), [slash recognition](crates/squad-protocol/src/parser/parser.rs:54). Scenarios 31–32; “Room message” after Just chat or Preferences → Expert room input.

Every message not beginning with `@` is prefixed with `@all `. Thus `/models`, `/help`, `/stop`, and other native slash commands lose their leading-command position. The shared parser recognizes a slash command only at the beginning of the trimmed input. After the recommended Send choice, `/models` can become paid broadcast model text instead of a local inspection command. This contradicts the repair report's ordinary-native-command claim and the offered expert room input.

What should happen: retain native command syntax before adding default chat recipients, or explicitly refuse unsupported commands with a working alternative before send approval.

Smallest test: enter `/models` in Expert room input, require native model information and zero provider requests, then send an unaddressed ordinary sentence and verify the intended broadcast. Existing chat coverage only sends `@all` and `@member0`.

### F5 — Ctrl+D no longer ends input at a question (certain; medium)

Locations: [noncanonical terminal mode](crates/squad-cli/src/plain.rs:540), [byte reader](crates/squad-cli/src/plain.rs:496), [zero-read handling](crates/squad-cli/src/plain.rs:171). Applies to every interactive question; complements scenarios 26–28.

ICANON is disabled, so the kernel no longer interprets VEOF/Ctrl+D as end of input. The reader recognizes newline, Backspace and Ctrl+U, but appends byte 0x04 as ordinary text. Ctrl+D on an empty question therefore leaves the process waiting for newline; in a partial answer it becomes an invisible byte in the answer. The later `count == 0` branch does not fix this. Ctrl+C and the word quit remain available.

What should happen: explicitly handle the terminal's EOF control in this custom line discipline with a stated cancellation policy, including a partial line; print a clear saved-work/exit message and never treat unfinished input as spending approval.

Smallest test: at Key, Task and Approve work, send Ctrl+D with no newline; also send a partial line then Ctrl+D. Require bounded clean cancellation, restored termios, the documented exit code and zero newly approved provider work. Pipe tests close stdin before dispatch and never exercise this interactive reader. Actual PTY hangup is different: a zero read quits; a read error produces the generic I/O failure mapped to exit 5.

### F6 — Text and roster questions do not meet the requested numbered-choice contract (certain; medium)

Location: [Input::text](crates/squad-cli/src/plain.rs:212), versus [Input::menu](crates/squad-cli/src/plain.rs:294). Scenarios 1–4, 11–17, 25–27, 31–35 depending on the prompt.

Menus show numbered rows, a marked recommendation/default, Back and Quit. Text prompts deliberately bypass that structure. They announce a recommended text default/consequence and word navigation, but are not numbered choice lists. Roster and Participants additionally display model numbers without a numbered recommended aggregate/default or numbered navigation. This follows the branch's narrower text-versus-choice design, but fails this review brief's explicit **every question** criterion.

Complete inventory of the bypassing prompt callsites:

| Prompt | File/line | What is missing |
|---|---|---|
| Settings file (initial destination, key-save recovery, roster-save recovery) | [801](crates/squad-cli/src/plain.rs:801), [852](crates/squad-cli/src/plain.rs:852), [1217](crates/squad-cli/src/plain.rs:1217) | Numbered default/path-entry/navigation choices. |
| Key | [887](crates/squad-cli/src/plain.rs:887) | Numbered enter-key/reuse/leave choices; safe empty/rejected-key default itself is stated. |
| Models (default shown) | [1121](crates/squad-cli/src/plain.rs:1121) | Models are numbered, but recommended aggregate selection, price/expert/retry commands, Back and Quit are not numbered options. |
| Answer (submission rejection and ordinary human-answer flow) | [1384](crates/squad-cli/src/plain.rs:1384), [2006](crates/squad-cli/src/plain.rs:2006) | Numbered input/default/navigation choices. Rejection fallback also says only “Enter uses the consequence stated” instead of restating a concrete consequence at that callsite. |
| Room message (normal/expert chat and human-pause room input) | [1547](crates/squad-cli/src/plain.rs:1547), [1972](crates/squad-cli/src/plain.rs:1972) | Numbered choices. The human-pause empty Room message default has no specific stated consequence; it merely returns to the pause. |
| Request (retained draft edit) | [1616](crates/squad-cli/src/plain.rs:1616) | Numbered keep/edit/navigation choices. |
| Task | [1746](crates/squad-cli/src/plain.rs:1746) | Numbered example/custom/navigation choices. |
| Participants | [1785](crates/squad-cli/src/plain.rs:1785) | Aggregate default and navigation are not numbered choices; member rows alone are numbered. |
| Material | [1824](crates/squad-cli/src/plain.rs:1824) | Numbered example/custom/navigation choices. |
| Plan (Enter keeps the saved plan) | [2092](crates/squad-cli/src/plain.rs:2092) | Numbered saved/new-plan/navigation choices. |

What should happen: offer a numbered decision step (recommended retained/default value, enter custom text, Back, Quit), then an explicitly described text-entry step where needed. Preserve literal numeric human answers; do not reinterpret them as navigation. State exactly what an empty answer does. A deliberate exemption for text entry would require changing the acceptance requirement, not claiming current compliance.

Smallest test: a real PTY prompt-family inventory requiring one numbered recommended default and listed navigation at every decision step; include empty Room message from a human pause. Existing tests assert recommended labels at menus and deliberately assert the separate Text prompt behavior, so they cannot catch this requirement mismatch.

## Navigation consistency

The supported universal word exits are `quit`/`exit`; `back` returns/cancels according to the prompt. Ctrl+C exits 130. There is **no** universal `0` or `q` exit alias: menus reject these, while text prompts retain them as literal answers. Help correctly directs users to `quit`, not `q` or `0`. Do not document either as a universal alias without resolving literal text answers.

Numbered Back/Quit positions change with the number of options (`N+1`, `N+2`); result menus use 98/99. They are printed each time, so users need not guess, but numbers are not universal navigation commands. Human Back deliberately repeats the paused choices; quote Back cancels; reader-section Back reopens the same page. These special destinations are named by `menu`. F3 describes genuinely misleading reachable actions; F6 lists unnumbered prompts. Oversized input retries inside `line` with a verbal limit warning and the prompt label; users can request help again for the option list.

## Money conclusions

No source evidence found that plain Enter bypasses the native daily limit or defaults to raising it. [Reservation admission](crates/squad-store/src/accounting.rs:232) still gates positive reservations. The cent/micro refusal regression checks actual lack of fixture generation. Setup's free checks set daily budget to zero; paid checks reuse the frozen ScanPlan consent and native accounting. Roster manual selection uses shared eligibility and rolls back invalid changes. Retained paid classes are recomputed against refreshed prices and changed model identities are disclosed.

The material failures are **missing numerical prices before dispatch (F1)** and **loss of an explicit approval route (F2)**. The ordinary Contest/Debate approval prints estimated/reserved/remaining dollars before its recommended Run. The `money` formatter uses cents for amounts ≥$0.01 and up to six decimal places below that, with a less-than label below a microdollar. These are rounded display estimates, not an exact billing or machine-readable amount contract.

## Non-interactive and difficult-input behavior

| Condition | Traced behavior / exit | Strength of evidence |
|---|---|---|
| Pipe on stdin, stdout, or both; no terminal | [Early dispatch](crates/squad-cli/src/main.rs:150) never starts interactive plain unless both are terminals. Bare --plain/TERM=dumb prints alternatives and exits 0 without a room; capable-terminal bare invocation without --plain exits 2. Explicit headless commands keep their own statuses. `setup` without the required terminals exits 2. | Pipe suite drives both streams piped, EOF, with/without flags/key/NO_COLOR. One-stream-only combinations follow the same conjunction but have no dedicated new test. |
| Pipe ends halfway through a would-be wizard answer | It never enters that wizard; early guidance/status above, no approval. Headless `send -` has its existing bounded whole-input parser. | New pipe tests close input immediately, not mid-UTF-8 or mid-message; no interactive approval script is supported. |
| Interactive EOF / disconnect | Ctrl+D is not handled (F5). A genuine zero read sets quitting; a read error maps to NOT_READY/exit 5 with “Cannot read or write the plain terminal.” No special hangup explanation. A partially read line on genuine zero read is returned as text, not explicitly discarded. | Static only. No Ctrl+D, hangup or mid-question EOF PTY test in the plain suites. |
| NO_COLOR | Plain output always goes through `say`, sanitizing terminal escape/control sequences, independently of NO_COLOR. NO_COLOR alone does not select plain/fullscreen differently. | Pipe NO_COLOR pairs; plain PTY finish rejects control bytes in ordinary journeys. Existing full-screen NO_COLOR tests are separate evidence. |
| Very narrow width | No terminal-size queries, rectangle math or viewport indexing. Physical terminal wraps appended lines; 100-character reader lines can wrap many times at 12 columns. No width-caused panic identified. | Real resize/long-input test at 12×4. It proves navigation and no bell, not usability of an entire long result at that width. |
| Non-English, CJK, wide characters, combining characters | Reader slices/chunks by Unicode characters, not arbitrary UTF-8 byte boundaries, so no corresponding string-slice panic identified. `say` preserves ordinary Unicode while stripping controls/bidi controls. Reader's 100 is scalar count, not terminal-cell width; CJK may occupy 200 cells. Backspace deletes one scalar, not an entire grapheme. | No dedicated non-English/wide/grapheme PTY case in new plain suites. Not an assistive-technology certification. |
| Long answers/results | Input stores at most 65,536 bytes and drains overflow to newline; files are regular UTF-8 and ≤1 MiB. Result rendering builds the document in memory, then emits ten lines/page. It does not stream an unlimited answer with constant memory, and there is no general result-size cap introduced here. | Long line/file PTY; large result PTY; renderer unit test. The shared parser separately rejects complete requests over 32,768 bytes with a recoverable error; the larger line/file limits are transport bounds, not accepted model-prompt sizes. |

No width/Unicode panic or pipe-driven approval hang was identified. Those statements are source conclusions with the coverage limits above, not results of execution on this ARM board.

## Parity and disclosure at the point of use

| Full-screen capability | Plain status | Disclosure where encountered |
|---|---|---|
| Shared mode algorithms, durable saves, stage lineage, human semantics | Available through shared engine/controller. | Stage/result/human text names what happens. Happy-path coverage is substantial. |
| Full multiline editor, mouse, live layout/scrolling | Replaced by line/file input and a separate bounded reader. | Startup explains the UI limitation; Task explains line breaks/files; reader offers More/sections/Done. Deliberate scope, not a dead end. |
| Full preferences overlays | Only guided/expert input preference is offered. | Startup broadly discloses full-screen limitations; the Preferences menu itself exposes only its supported choices. No exact feature-by-feature overlay parity claim. |
| Full model-repair and manual judge controls | Plain re-runs setup/shared automatic judge selection for Models; it is not the full native picker overlay and can alter the roster. | Startup says model-repair overlays require the terminal interface. The listed Change the judge action still promises a judge-only repair and is inert: **not adequately disclosed**, F3. |
| Edit failed plan/request and admission-recovery draft | Native editor state is populated but not shown in plain. | Prints an unusable “edit below” instruction instead of explaining a missing capability, F3. |
| Explicit high-price follow-up approval | No usable plain equivalent of native y above the controller threshold. | Menu advertises Run; no limitation message explains the return to result, F2. |
| Native slash commands in expert room input | Rewritten into ordinary broadcast text. | Expert input is offered without warning; requires F4 fix. |
| Arbitrary history navigation/search, palette, layout/status inspection | No corresponding top-level plain controls. Existing content can be exported and sessions resumed in a capable terminal. | Startup gives a general full-screen route, not a complete history/search inventory. Supported plain menus do not advertise these controls. Normal room commands also need F4 fixed before being considered a reliable alternative. |

A useful full-screen handoff must account for environment selection: on TERM=dumb or with SQUAD_PLAIN=1, omitting `--plain` alone still selects plain. The report/docs say “capable terminal”; users with SQUAD_PLAIN set must also clear it, as the acceptance report notes. This is not a working substitute for implementing or explicitly disabling the misleading actions in F3.

## Output a tool can parse

The stable automation surface is the documented **headless JSON-lines schemaVersion 1 and exit categories**, not the interactive transcript. [Scripting contract](docs/accessibility-and-scripting.md:32) explicitly says to treat human prose as display text. The pipe suite checks JSON records, output pairs and exit codes. No provider prose is mixed into headless JSON stdout by this frontend dispatch.

Plain documentation promises stable follow-up action numbers, but does not publish a versioned mapping or stable prefixes for `Saved file:`, `Reply from`, `Stage`, `Choice`, or `Document sections`. Implementation computes numbers as `101 + Action as usize` from an implicitly numbered enum; Patch is currently 106 and a chain test locks that particular value. Ordinary menus and Back/Quit numbers depend on option count. These are not sufficient to promise a general parseable interactive protocol. Tools should use headless commands/MCP and saved documents. If stable interactive IDs are intended as an API, assign explicit discriminants and document the complete mapping/version, then assert it independently of displayed labels.

Exit 0 in an interactive session means the user left normally; it does not mean all requested work succeeded. Budget/provider errors can be shown and followed by normal Quit/0. Ctrl+C is 130; fatal errors leave through the CLI error-category mapping. This fits interactive-session semantics, but consumers must not treat normal Quit as a successful model job. Pipe command statuses have the separately documented operation semantics.

The inherited pipe guidance still says “Plain mode has no interactive menus yet” ([PLAIN_HELP](crates/squad-cli/src/onboarding.rs:171)); it should describe redirected-stream behavior when the feature ships. This is already acknowledged in the branch's report and does not change the no-prompt pipe implementation.

## Acceptance decision

The branch has credible real-binary fixture coverage and reuses the right native decision and storage paths. It does not yet satisfy the price-before-approval requirement or all its advertised recovery actions. Fix F1–F6 and strengthen the specifically weak scenario assertions before an after-1.0 ship decision. No claim is made that a source review replaces the deferred screen-reader, braille, macOS or real-provider qualification.

All 35 scenarios walked through source and their cited tests. **Not ready.**
