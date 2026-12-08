# Small-terminal source review

Reviewed `origin/wip/batch-19-frozen`, commit `97b1a2184f59c3f4ae465ca673e078fb6024e694`, in `/home/shoemoney/squad-review2/repo`. Reading only: no build, cargo, tests, application execution, provider calls, repository edits, or pushes. Proposed tests below were **not run**. “Certain” means the control flow or geometry establishes the defect; it does not mean a runtime reproduction was performed.

Six findings: **6 certain, 0 likely, 0 possible**. No reachable terminal-size arithmetic panic established. Paid-disclosure failures come first.

## Minimum and allocation

[layout.rs:4](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/layout.rs:4) sets the room minimum to **80×24**. Either dimension below its minimum returns `TooSmall` before allocating interactive regions ([layout.rs:67](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/layout.rs:67)). Thus 60×20, 80×15, and 40×24 all get the same room fallback, rather than compressed normal screens.

[screens.rs:79](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/screens.rs:79) says: “Terminal too small: needs 80×24, has W×H. Resize to continue, or Ctrl+C to quit.” It wraps and centers this sentence and adds a highlighted Ctrl+C action below when there is room. During work or a preflight, the action changes to Cancel work / Cancel preview. At height ≤1, the unwrapped line starts `Resize · Ctrl+C exit` (or the current cancel action); sufficiently narrow terminals necessarily clip that too. Unsaved-draft quit confirmation has separate copy and a safe keep-editing default. The normal multirow fallback does **not** display the supplied spend string; only the one-row variant uses it.

At 80×24 or just above, the normal UI appears immediately. Widths 80–99 use a one-row member summary; width ≥100 uses a 20-column participant rail plus a divider. The editor takes 2 through floor(height/3) rows (minimum cap 4); it can therefore take 8 rows at 80×24/80×25. Status, accounting, member summary, notices and outcome rows further reduce the transcript. There is no second guard for a confirmation squeezed into that reduced transcript.

Setup/model selection are drawn directly by CLI wizard callers, so the room minimum does not protect them ([CLI wizard.rs:1012](/home/shoemoney/squad-review2/repo/crates/squad-cli/src/wizard.rs:1012), [CLI wizard.rs:1529](/home/shoemoney/squad-review2/repo/crates/squad-cli/src/wizard.rs:1529)). Quota pause also renders before the guard ([ui.rs:55](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/ui.rs:55)). Help has its own 60×16 threshold ([help.rs:880](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/widgets/help.rs:880)).

## Findings

### 1. An invisible confirmation still accepts paid approval — certain

**Where:** [ui.rs:90](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/ui.rs:90), [app.rs:2667](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/app.rs:2667), [guided_chain_review.rs:123](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/guided_chain_review.rs:123).

**Size/screen:** Resize an ordinary paid preflight to **60×20, 80×15, or 40×24**. Also applies to the whole-guided-path paid confirmation.

**Seen/behavior:** Only the resize screen is painted. Input dispatch has no corresponding minimum-size restriction: `Y` still queues preflight approval. In recovery review, Enter can also approve. The guided-chain handler accepts Enter on its retained selected row; its initial selection is the paid-continuation row. The user can authorize work while neither its price nor the selected action is visible. This is not selection being changed by resize; it is an existing selection remaining actionable after its presentation disappears.

**Should happen:** Keep state, but suspend paid approval until the price and chosen action can be presented. Continue to accept help, cancellation, quit and resize.

**Smallest test:** Draw a paid preflight, send `Resize(60,20)`, draw, send Y; assert no approval request. Repeat with guided-chain default selection and Enter. No provider needed.

### 2. A supported-size preflight clips the cost while preserving Run — certain

**Where:** [ui.rs:1034](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/ui.rs:1034), [preflight.rs:544](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/widgets/preflight.rs:544), [preflight.rs:615](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/widgets/preflight.rs:615).

**Size/screen:** **80×25**, ordinary paid contest confirmation; retained multiline draft using eight input rows; twelve valid, distinct 32-character participant nicks. No notice or outcome rows are needed for this fixture.

**Seen/behavior:** Transcript height is `25−3−8−1 = 13`. The dialog is capped to that height, leaving 11 inner rows, then reserves two rows for approval reason and controls. Only nine table rows remain. The value column is `80−2−11 = 67` cells. Two 32-character names joined by ` vs ` need 68 cells, so the twelve participants occupy twelve rows before Mode and Cost. **No price is visible**, yet the bottom Y/Run controls remain active. There is no scrolling for this table. Long drafts, notices and outcomes can make less extreme rosters fail too.

**Should happen:** Reserve visible estimate/reserve/remaining fields before optional roster/context details; provide scrolling for the rest or use the full terminal for confirmation. Never permit approval with the cost outside the viewport.

**Smallest test:** One 80×25 buffer render with the above pending plan and draft; assert the full monetary values and approval controls are simultaneously visible. This also catches the equivalent near-minimum layout regression.

### 3. Quota pause can approve a clipped quote and has no way to read the rest — certain

**Where:** [free_quota.rs:69](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/free_quota.rs:69), [free_quota.rs:101](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/free_quota.rs:101). Quote composition: [core/router/free_quota.rs:308](/home/shoemoney/squad-review2/repo/crates/squad-core/src/router/free_quota.rs:308).

**Size/screen:** **80×15**, **60×20**, **40×24** quota pause with a paid quote containing a substantial model mapping; more decisively **60×10** during resize.

**Seen/behavior:** A single wrapped Paragraph contains the long reset explanation, choices, approval hint, then the quote. There is no scroll offset or reserved quote region. At the requested small sizes a sufficiently long real quote loses its paid-member mapping and final terms; at 60×10 the introductory material alone pushes the amount out of view. `c` approves the latest quote ID regardless of clipping. The phrase “exact displayed paid quote” therefore does not guarantee the quote was displayed. Quota bypasses the room fallback entirely. Do not infer that the numeric amount is necessarily hidden in every ordinary 80×15 quote: it leads the quote and may fit in the last visible row.

**Should happen:** Put the amount and paid mapping before optional explanation, make the quote scrollable, and disallow approval while mandatory disclosure cannot be shown.

**Smallest test:** Retained quota plus quote at 60×10: render and press c, assert no approval with the amount absent. A second 80×15 render with twelve long mapped model IDs should expose the full mapping through scrolling.

### 4. Model-picker scrolling can hide the selected model and overwrite its key footer — certain

**Where:** [wizard.rs:1222](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/wizard.rs:1222), [wizard.rs:1272](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/wizard.rs:1272), [wizard.rs:1317](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/wizard.rs:1317).

**Size/screen:** Setup/model picker at **80×15**; also **60×20/40×24** whenever selected-model details and warnings exhaust the body. A sufficiently long model explanation can reproduce it even at 200×60.

**Seen/behavior:** When bottom details leave ≤1 row, `list_height` is forced to one. Scrolling first brings the selected model into view, then decrements `top` to include its preceding group heading. That one visible row becomes the heading; **the selected model disappears**. Space still ticks it. Independently, the details rectangle uses its entire measured height instead of the body remainder. Once details exceed the body, they paint into footer/border space and lose their tail at the terminal edge. That tail can include the ticked paid-reply total and Back/help controls.

**Should happen:** Preserve the selected model before its heading; cap details to their allocated rectangle and let them scroll. Footer rows must remain protected.

**Smallest test:** Normal picker (at least three ready models), select the first model in a group, give its explanation enough wrapped lines to leave one list row at 80×15. Assert the selected model marker and the footer Back key remain visible. One render catches both defects.

### 5. Some modal owners swallow resize without scheduling a redraw — certain

**Where:** [guided_chain_review.rs:127](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/guided_chain_review.rs:127), [app.rs:2129](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/app.rs:2129), [session_picker.rs:106](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/session_picker.rs:106), [event_loop.rs:359](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/event_loop.rs:359).

**Size/screen:** Idle whole-guided-path paid review, or Sessions browse/rename/delete; resize **120×36 → 80×15**, **60×20**, **40×24**, or **200×60**.

**Seen/behavior:** Guided-chain event handling returns true for any non-key before viewport update/dirty handling. Sessions updates viewport size but dispatches to a key-only handler and returns before the ordinary resize dirty flag. After a settled idle frame, neither path requests another draw. The screen can remain stale until a key or unrelated event makes it dirty. A later redraw uses the actual frame size, so this is delayed presentation, not permanent wrong geometry. Guided-chain input can then approve before any resized confirmation has been drawn (finding 1).

**Should happen:** Handle resize/update geometry/mark dirty before modal input dispatch.

**Smallest test:** Start with `dirty=false` and either modal open, send Resize, assert `dirty=true`; guided-chain should also update viewport size. Include a Sessions rename draft and assert its bytes/cursor are unchanged.

### 6. Narrow setup clips the key-acquisition URL — certain

**Where:** [wizard.rs:203](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/wizard.rs:203), especially the unwrapped render at line 216.

**Size/screen:** **40×24**, key entry; also **60×20** for the introductory sentence.

**Seen/behavior:** The bordered body is 38 columns at 40×24. `Get one here: https://openrouter.ai/keys` needs 40, so the final `ys` is silently cut off. The intro is also horizontally clipped, rather than wrapped. The key field and bottom hints remain available at these sizes, including Alt+o, but the displayed URL is wrong for someone entering it manually.

**Should happen:** Wrap the introduction and URL, measuring the resulting heading height before positioning the key field.

**Smallest test:** Render empty key setup into 40×24; assert the complete URL can be read across its rows and the key field/footer remain visible.

## Screen-by-screen coverage

“Fallback” below means the explicit 80×24 resize screen described above; underlying controls are not necessarily suspended (finding 1). These are source-derived outcomes, not screenshots.

| Main surface and layout read | 60×20 | 80×15 | 40×24 | 200×60 |
|---|---|---|---|---|
| Start menu: `guided.rs:670`, `widgets/menu.rs:332` | Fallback | Fallback | Fallback | Full guided menu; wrapped selected explanation and bottom hints. Compact resumed Start uses one line. |
| Setup/key: `wizard.rs:91,175,279`; CLI callers | Actual wizard; intro clips, footer wraps | Actual wizard; status/storage explanation gets little height | Actual wizard; URL/intro clip (6) | Full setup; footer reserved, key field capped at 60 columns. |
| Model picker: `wizard.rs:1008,1219,1264,1317` | Actual picker; fixed columns and wrapped details compete | Actual picker; one-row/overflow defects (4) | Actual picker; 38-cell body cuts fixed row columns; details carry identity if they fit | List usually spacious; arbitrary long details still overflow (4). |
| Guided input/participants: `guided.rs:735` | Fallback | Fallback | Fallback | Wrapped instructions/roster and separate composer; no ordinary clipping established. |
| Paid preflight / whole-path review: `preflight.rs:531,580`, `guided_chain_review.rs:220` | Fallback, approval remains active (1) | Same | Same | Preflight capped at 100 columns; chain at 104×25. Ordinary bounded fields fit; long optional preflight context can still clip without scrolling. |
| Transcript while models answer: `ui.rs:343,539,642`, `widgets/transcript.rs:552` | Fallback; background work continues | Same | Same | 20-column rail, divider, 179-column transcript before optional drawer; wrapping and source anchors used. No overlap established for ordinary content. |
| Failure/recovery lists: `recovery.rs:523`, `startup.rs:813`, `wizard.rs:1547` | In-room fallback; startup failures use actual wizard | Same; startup explanations can clip | Same; startup copy wraps more | In-room actions allocated separately from scrollable cause; shared menu scrolls selected option. Startup failure prose remains non-scrollable if unusually long. |
| Quota pause: `free_quota.rs:83` | Actual quota screen; long quote clipped (3) | Same, particularly short | Same, particularly narrow | Actual full-screen Paragraph; normal quote fits, arbitrarily long mapping/notice can still clip. |
| Sessions, rename, delete: `session_picker.rs:320` | Fallback | Fallback | Fallback | Dialog 196×58, inner 194×56; browse shows up to 44 entries and follows selection; rename windows around cursor; bounded name/files disclosure plus delete choices normally fit. Resize redraw defect (5). |
| Transcript search: `ui.rs:212,283`, `search.rs:158`, `app.rs:1441` | Fallback | Fallback | Fallback | Search status compacted into reserved notice area; full navigation hints may be shortened for a long query, but room help/exit footer remains. Hits use source-grapheme anchors. |
| Help: `widgets/help.rs:880,1105` | Real help modal 60×18, wrapped content scrolls; long bottom hint strip clips | Help falls back to resize screen | Help falls back to resize screen | Modal 100×58; scrolling reader and topic index have independent reserved rows; selected topic kept visible. |
| Saved-document reader: `ui.rs:1214` | Fallback | Fallback | Fallback | Centered 94-column document, 57 body rows, path above and progress/keys below. No ordinary clipping established. |

The three requested small sizes are intentional unsupported room sizes, not three independent normal-screen bugs. No extra findings are counted merely because a full normal screen is absent there. At 200×60, capped help/document/confirmation widths are intentional and do not overlap other regions in the paths read.

## Resize and retained state

Ordinary resize reaches [app.rs:2123](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/app.rs:2123), records size and closes the command palette if it no longer fits; [app.rs:2175](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/app.rs:2175) settles effects, marks dirty and returns. The loop calls `Terminal::draw` ([event_loop.rs:370](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/event_loop.rs:370)); the UI clears/repaints the current area. Normal resize therefore recomputes the full scene, with the modal exceptions in finding 5. Quota explicitly marks events dirty; readiness admission does too.

No resize handler read resets a confirmation's selected index or dismisses it. The normal tiny render does dismiss the command palette, but retains composer, guided material, Sessions edit state, confirmation and saved result. Resize alone to tiny and back does not clear typed input. Editing/approval keys remain live while the fallback is displayed, so input **during** the tiny interval can still change state.

Transcript width changes reflow cached content ([composed.rs:358](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/composed.rs:358)); paused transcript position resolves a retained source-grapheme anchor ([ui.rs:358](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/ui.rs:358), [transcript.rs:523](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/widgets/transcript.rs:523)). Follow mode follows the current tail. Menus retain selected indices and scroll presentation around them, except the picker heading defect. Editor wrapping follows its caret ([input.rs:477](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/widgets/input.rs:477)). Help retains its scroll counter and clamps it for drawing. Saved-document scrolling is a visual-row offset, clamped and written back on render ([ui.rs:1260](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/ui.rs:1260)); a width change need not preserve the same source paragraph, and expansion near the end can reduce that offset. That is weaker than transcript anchoring, but no lost document/input or selection change was established.

## Arithmetic and unusual text

No proven size-triggered panic, hence no invented trigger size. Audited raw width/height subtraction and zero-sensitive loops in the allocation, modal, input, completion, transcript, budget and associated effect paths:

- `layout.rs:77,80,87,91`: protected by 80×24 gate, width ≥100 rail branch, and editor cap. At height 24, body height is at least 13 before the narrow summary deduction.
- `preflight.rs:546`, `guided_chain_review.rs:224`, `palette.rs:14`: subtract dimensions already capped to their containing area. Preflight `inner.bottom()-1` follows a nonzero-inner-height guard.
- `help.rs:886`: `height-2` follows ≥16 threshold; `screens.rs:88` subtracts a row count already capped to height. Width-zero calls do not introduce a project-level division here.
- `input.rs:585`, `completion.rs:325`: subtraction follows explicit width guards. Editor maximum is always ≥4 before subtracting one. Size-derived text windows use UTF-8 boundaries or character/grapheme iteration.
- `budget.rs:180,242,292`, `fx/meter.rs:192`: prefix/bar widths are capped to remaining width; the height subtraction is inside `height>2`; monetary denominators use `max(1)`.
- `widgets/survey.rs:145`: banner height capped to area; its later subtraction follows `y<bottom` and at most one increment. `widgets/debate.rs:627`: fixed-width subtraction follows `fixed+3<=width`, tally division uses `checked_div`.
- `fx/chrome.rs:124`, `fx/verdict.rs:624`, `fx/dispatch.rs:100`: dimension guards before subtraction. `fx/survey.rs:148` divides by width only inside `0..width`, so zero width never executes it. Transcript `height-local` follows the cumulative-height locate operation; painting intersects the buffer and skips empty areas.

Text is predominantly display-cell aware: [text.rs:53](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/text.rs:53) measures extended graphemes with unicode-width 0.2.3 and a Ratatui halfwidth-mark adjustment; editor wrapping expands four-cell tabs, preserves source byte ranges, and replaces an oversized grapheme with an ellipsis. Markdown wrapping ([markdown.rs:1094](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/markdown.rs:1094)) handles long unbroken text by grapheme and available cells. Shared menu clipping is grapheme/cell based ([menu.rs:699](/home/shoemoney/squad-review2/repo/crates/squad-tui/src/widgets/menu.rs:699)).

There are local inconsistencies, rather than evidence of a general Unicode-width failure: wizard `fit` iterates codepoints; Sessions rename takes a character count before the caret and a cell-counted suffix; search's no-match preview counts characters; preflight's no-space fallback chooses a cut using **byte offsets** (`preflight.rs:467`) after its normal character-width pass. That fallback can split a joined emoji cluster or underfill a wide-character row. It is UTF-8 safe and I did not establish a material price error from it; monetary values are ASCII. Member nicks themselves reject unusual Unicode and are limited to 32 ASCII bytes (`squad-protocol/src/config.rs:1013`, `constants.rs:13,191`); unusual prompt, document, model-ID and session-name text still reaches the other renderers. An appropriate focused follow-up would compare a joined emoji at a preflight wrap boundary against the shared grapheme wrapper, without invoking providers.

Every requested main screen's layout path was read. This review verifies source coverage, not runtime behavior.
