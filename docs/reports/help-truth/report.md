# Help truth repair

Base: 4e592970ee8aea42595ec2a1d06e3c2e40cc6aa5. Audit: origin/review/v1.0.0-readthroughs, fetched before edits.
Both owner branches were fetched and their dispatch, disclosure and recovery changes read before edits. No dispatch is changed here. Copy describes this base; merge the owners' behavior before replacing the transitional confirmation description.

## Group 1 — money, destruction and exit

Text fixed: 6 FALSE audit rows (two Confirm claims; Confirm Ctrl+C footer; Pick Esc claim, including repeated placeholder; two ModelScan setup notice claims). Startup recovery Esc DEAD claim removed. Shared setup and Sessions topics now qualify destination Enter/Esc, judge/exhausted Enter, low-ready arrows, and rename q. These resolve 5 more FALSE rows and 4 DEAD rows by naming the actual substate. The remaining model-picker f and key-saving FALSE rows are corrected alongside those paragraphs.

## Behaviour to change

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
- help/mod.rs:786: composer `/` means `Start a slash command`; only the help reader filters topics.
- session_picker.rs: browser footer add `PgUp/PgDn page`; rename add `Left/Right/Home/End move · Delete next character`; delete add `Left/Right/Tab choose`.

## Group 2 — remaining FALSE and DEAD

Corrected 24 /save command rows plus Reports prose: latest finished/picked contest takes priority over focus and Space selection. Palette no longer advertises a swallowed Ctrl+P. Admission waiting permits editing the next draft. Error F6 is explicitly outside recovery choices. KeyCheck footer and highlighted action now say wait/back rather than offering a dead validation or browser action. Catalog discovery omits dead ? pending dispatch handoff. Room footers now name the input owner, omit swallowed search/focus controls and omit transcript End and commands tails while an overlay owns input. This covers Participants, Debug, Actions, Confirm, ExportPath, Search and StatusDetails.

Outside owned files: help/mod.rs composer / and stored plain-o text remain exact handoffs above. help/setup.rs:209 must say `Wait for the provider retry time before pressing Enter again. Esc opens Quit setup choices; Keep editing is recommended. Retrying immediately may hit the same limit.` This file was not included in the assigned content/bindings/footer surfaces.
