# Help truth repair

Base: 4e592970ee8aea42595ec2a1d06e3c2e40cc6aa5. Audit: origin/review/v1.0.0-readthroughs, fetched before edits.
Both owner branches were fetched and their dispatch, disclosure and recovery changes read before edits. No dispatch is changed here. Copy describes this base; merge the owners' behavior before replacing the transitional confirmation description.

## Group 1 — money, destruction and exit

Text fixed: 6 FALSE audit rows (two Confirm claims; Confirm Ctrl+C footer; Pick Esc claim, including repeated placeholder; two ModelScan setup notice claims). Startup recovery Esc DEAD claim removed. Shared setup and Sessions topics now qualify destination Enter/Esc, judge/exhausted Enter, low-ready arrows, and rename q. These resolve 5 more FALSE rows and 4 DEAD rows by naming the actual substate. The remaining model-picker f and key-saving FALSE rows are corrected alongside those paragraphs.

## behaviour to change

- app.rs:2686: Enter must approve only within the confirmation limit, including recovery review; above/no limit must return to editing. Owner branches implement the replacement contract; integrate their tests and dispatch before changing transitional Confirm text.
- app.rs:2028: draft discard is y-only rather than a labelled selectable list. Add recommended Keep editing and explicit discard choice; Enter follows safe choice. r2 owner adds that list.
- startup.rs:432: catalog discovery needs a real F1/? reader and CatalogWait context. Footer will omit dead help until dispatch owner adds the route.
- guided_chain_review.rs:137: roster-change acknowledgement swallows F1 and Esc/q. Keep waiting recommended, Ctrl+C cancel; allow contextual help without approving work.
- app.rs:267/session_picker.rs:117: route rename/delete to distinct topics (r2 owner has SessionRename/SessionDelete); preserve q as rename text.
- wizard/setup_destination.rs:309: give destination choices/path dedicated contexts; do not inherit credential/export actions.
- wizard.rs:1410,1486 and wizard/unavailable.rs:110: give judge/exhausted/quota menus dedicated contexts, not member-picker actions.
- app.rs:303: recovery decisions must override retained transcript focus for contextual help.

## Reserved-file copy handoffs

- guided_chain_review.rs:239–240, while changing: `Waiting for roster acknowledgement · Ctrl+C cancel`; omit Esc/q and F1 until handled.
- widgets/preflight.rs:347: after owner integration use the owner’s limit-aware Run/Back recommendation and explicit y approval; never claim all Enter presses approve.
- widgets/help.rs:408: remove unconditional `Enter / y approves the displayed plan and cost`; use the same limit-aware notice as dispatch after integration.
- help/mod.rs:130: `open its page with Alt+o` (plain o edits the credential).
- help/mod.rs:786: composer slash reference is fixed through bindings.rs: Filter description now distinguishes help-reader filtering from composer slash commands.
- session_picker.rs: browser footer add `PgUp/PgDn page`; rename add `Left/Right/Home/End move · Delete next character`; delete add `Left/Right/Tab choose`.

## Group 2 — remaining FALSE and DEAD

Corrected 24 /save command rows plus Reports prose: latest finished/picked contest takes priority over focus and Space selection. Palette no longer advertises a swallowed Ctrl+P. Admission waiting permits editing the next draft. Error F6 is explicitly outside recovery choices. KeyCheck footer and highlighted action now say wait/back rather than offering a dead validation or browser action. Catalog discovery omits dead ? pending dispatch handoff. Room footers now name the input owner, omit swallowed search/focus controls and omit transcript End and commands tails while an overlay owns input. This covers Participants, Debug, Actions, Confirm, ExportPath, Search and StatusDetails.

Outside owned files: help/mod.rs composer / and stored plain-o text remain exact handoffs above. help/setup.rs:209 must say `Wait for the provider retry time before pressing Enter again. Esc opens Quit setup choices; Keep editing is recommended. Retrying immediately may hit the same limit.` This file was not included in the assigned content/bindings/footer surfaces.

## Group 3 — conditions

Mode Escape descriptions now name overlay priority and the two-second window. Transcript actions name focused eligible reply states; completion describes first/subsequent Tab and Enter submission. Approval hints name ready quotes, selected Run, confirmation limit and acknowledgement. Interrupt hints name stop/plan-cancel/draft-confirm precedence. Setup wait screens use local cancellation wording. Small-screen help states its own 60×16 rendering minimum. Result details Escape returns through the result. Stopped/failed cards no longer promise Retry is selected. Model save says “if valid”.

Remaining exact copy handoffs (reserved or outside assigned content/footer scope):

- help/mod.rs:169: `Cancelled reply: with composer focus at the top line and suggestions closed, Up recalls submitted input.`
- app.rs:942: `Enter chooses highlighted Run or Back (Run requires a ready quote inside the confirmation limit).`
- help/details.rs:109 and help/states.rs:567: `Ctrl+C cancels work/plan first; otherwise quits (draft: confirm).`
- session_picker.rs:331,335,339: `Ctrl+C quit (work/plan: cancel; draft: confirm)`; browser Enter: `Switch if session is healthy and work/acknowledgement/plans are idle`.
- recovery.rs:650: `Ctrl+C quit (work/plan: cancel; draft: confirm)`.
- widgets/help.rs:765: `q closes outside the filter; Esc or F1 always closes`.
- help/states.rs:372: `Read the recommended choice. y explicitly approves a ready plan; Enter follows the screen's limit-aware default.`
- help/setup.rs:85: `Esc keeps editing; Enter chooses the highlighted row (Keep editing initially); q quits setup.`
- help/setup.rs:33,37,41,45,49: `Enter chooses the highlighted destination option; s always keeps the key in memory for this session (recommended initially). p chooses a settings destination. Esc or q exits without changing the original file.`
- help/setup.rs:25,29: `Enter chooses the highlighted option (Save key and try later initially); p opens paid consent; Esc or q exits without saving.`
- plan_chain.rs:532: save retry must name `Save in the result menu, when offered`; a literal s in the composer is text.

## Group 4 — missing controls

Sessions summary now advertises page movement, rename cursor/Delete semantics and deletion choice aliases. Theme advertises q restore. Palette advertises Backspace. These are all six MISSING table rows (including two separate rename rows). Session footer edits remain the reserved-file handoff above.

## Group 5 — topics, terminology, stale instructions

All 75 existing topics and all 19 mode mappings remain intact. Static topics now end with Esc/F1 back to the same screen. F8 help is titled Model details to match the panel. Financial prose uses daily spending limit, separately naming the confirmation limit. Member nicknames and provider model IDs retain their different meanings. Shared Sessions and setup topics explicitly distinguish substates until the routing owners supply their dedicated contexts.

Routing work cannot be implemented within this branch's ownership: new contexts and F1 selection require help/mod.rs, app.rs or CLI dispatch. The behaviour list above identifies each missing route, including catalog wait, roster acknowledgement, destination, judge/exhausted/no-usable setup, session edits and recovery focus. Dedicated contexts that already exist on r2 should be merged, not recreated here. No reachable dedicated topic is claimed for these states. Chain recovery needs a dedicated context replacing ResultMenu; generic informational/credential status needs a context replacing Settings. Below 60×16 the help renderer requires an owner change to show a visible exit.

The previously listed help/setup.rs, details.rs and states.rs copy handoffs were subsequently fixed here as hint builders. They are no longer outstanding. help/mod.rs, widgets/help.rs, recovery and session picker remain untouched. The composer slash reference is corrected through its shared binding description, without editing help/mod.rs.

## Guard coverage and limits

`help_truth_guard` walks every registry topic, resolves its key rows, requires a final return hint, and verifies Esc/F1 and non-execution of money/destruction keys inside every read-only topic. Dispatch probes compare room footer claims against 11 modal owners plus composer/transcript focus. Plan cases test Enter/y/n/q/Ctrl+C with ordinary and recovery origins; discard cases test Enter/Esc/n/y and idle Ctrl+C with/without a draft. These are real offline App dispatch calls, not provider calls or snapshots of the implementation. Existing help_coverage additionally exercises all canonical action bindings and 19 guided mode routes.

This is not a complete semantic parser for prose. It does not prove every command's admission conditions or all high-risk keys in setup, quota quotes, guided whole-chain review, every result-menu variant, or reserved session/recovery substates. Those remain integration dependencies on the owners' dispatch tests. It cannot satisfy the requested every-screen high-risk fallback without their coordinated state fixtures. The explicit tests preserve the base's known recovery-Enter exception so merging the behavior repair requires a simultaneous copy/test review.

Row ledger totals: FALSE 42 corrected in text, 1 reserved copy handoff; DEAD 32 removed/qualified, 2 reserved handoffs; CONDITIONAL 107 qualified, 11 reserved copy/route handoffs; MISSING 6 advertised. Registry/routing handoffs are separately enumerated above and are not counted as implemented.
