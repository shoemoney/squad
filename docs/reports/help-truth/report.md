# Help truth repair

**Current disposition:** [second independent review follow-up](second-recheck.md). The [previous complete recheck](recheck.md) is retained as history. The sections below preserve the earlier pass and its then-reserved file handoffs; their counts and file-ownership statements are historical. The recheck includes the subsequent copy-only edits in those files.

Base: `4e592970ee8aea42595ec2a1d06e3c2e40cc6aa5`. Audit fetched from `origin/review/v1.0.0-readthroughs` before edits. Recovery owner branch was read at `56e175ab3`; confirmation/wording owner branch at `17783159b`. Their dispatch, price-disclosure and recovery changes were inspected before changing copy. No dispatch, confirmation, session, recovery, help registry or help widget code is changed here.

## Audit disposition

[The ledger](ledger.md) records each non-TRUE row, retaining the reader's original source locations.

| Verdict | Corrected in text | Reserved copy or route handoff |
|---|---:|---:|
| FALSE | 42 | 1 |
| DEAD | 32 | 2 |
| CONDITIONAL | 107 | 11 |
| MISSING | 6 | 0 |

These counts describe text repairs, not a claim that the app's behavior meets every product rule. Dedicated contexts and several dispatch repairs require the reserved-file owners. Those dependencies remain open below.

## Priority decisions and owned changes

1. Money, destruction and exit: document ordinary Enter-to-edit and the current recovery-Enter exception truthfully. Name /stop rather than single Esc during participant selection. Setup scan cancellation returns to key entry. Startup recovery Esc stays; q exits. Destination Enter accepts a path rather than saving an export. Rename q is text. Reused setup topics qualify their actual menu state. No dispatch was changed to make a sentence pass.
2. Other FALSE/DEAD: /save prefers the latest finished or picked contest, then focused content; Space selections do not select the saved result. Palette omits swallowed Ctrl+P. KeyCheck shows wait/back controls rather than Enter validation or Alt+o. Catalog discovery omits dead help until its owner adds a reader. Input-owner footers omit swallowed search, focus, End and command-palette hints, including the completed-result footer override.
3. Conditions: Escape descriptions name overlay priority and the two-second stop window. Transcript actions name reply eligibility and focus; completion describes first/subsequent Tab and conditional Enter acceptance. Approval describes quote readiness, highlighted Run, confirmation limit and acknowledgement. Interrupt footers show the actual idle, draft, pending-plan or running outcome. Longer menus use a second hint line so qualifiers do not hide working controls at 80 columns.
4. Missing: Sessions advertises PgUp/PgDn, rename cursor/Delete and deletion choice aliases; theme advertises q restore; palette advertises Backspace. All six missing rows are covered in contextual text. Reserved session footer edits are specified below.
5. Topics and words: all 75 current topics end with Esc/F1 returning to the same screen; existing 19-mode mappings remain intact. F8 help is titled Model details. Financial prose distinguishes the confirmation limit from the daily spending limit. Repair hints describe selected options instead of unconditional Enter actions. The composer slash reference is corrected through its shared binding description without editing help/mod.rs.

## behaviour to change

Original locations below refer to the audited base.

- `app.rs:2686`: Enter must approve only within the confirmation limit, including recovery review; above/no limit must return to editing. Both owner branches contain this replacement contract. Integrate their dispatch/tests before replacing transitional Confirm text and its guard.
- `app.rs:2028`: replace y-only discard with a selectable labelled list, recommended Keep editing and an explicit discard choice. The r2 owner adds this list.
- `startup.rs:432`: catalog discovery needs F1/? handling and an OpeningCatalog reader. The footer now omits dead help only during discovery and advertises F1 once the model-check reader is available.
- `guided_chain_review.rs:137`: roster-change acknowledgement swallows F1 and Esc/q. Keep waiting should be recommended; provide contextual help and labelled cancellation without approving work.
- `wizard/setup_destination.rs:309`: route destination choices and its path editor to dedicated contexts rather than credential/export topics.
- `wizard.rs:1410,1486` and `wizard/unavailable.rs:110`: route judge, exhausted-model and no-usable menus to dedicated contexts rather than member-picker actions.
- `app.rs:267` / `session_picker.rs:117`: route rename/delete to SessionRename/SessionDelete. Use the r2 owner's existing topics rather than recreating them; preserve q as rename text.
- `app.rs:303`: recovery decisions must override retained transcript focus for contextual help.
- `help/mod.rs:892` / `plan_chain.rs:377`: chain recovery needs a dedicated context rather than ResultMenu.
- `app.rs:256–277`: generic informational/credential status needs its own context rather than Settings.
- `widgets/help.rs:883–899`: below 60×16 show a visible help exit; static help cannot explain the limit while its body is hidden.

## Reserved-file text handoffs

- `guided_chain_review.rs:239–240`, while changing: `Waiting for roster acknowledgement · Ctrl+C cancel`; omit Esc/q and F1 until dispatch handles them.
- `widgets/preflight.rs:347`: retain the owner's limit-aware Run/Back recommendation and explicit y approval after integrating its repair.
- `widgets/help.rs:408`: replace unconditional `Enter / y approves the displayed plan and cost` with the same limit-aware notice as dispatch after integration.
- `help/mod.rs:130`: `open its page with Alt+o` (plain o edits the credential). This is the remaining FALSE text row.
- `help/mod.rs:169`: `Cancelled reply: with composer focus at the top line and suggestions closed, Up recalls submitted input.`
- `app.rs:942`: `Enter chooses highlighted Run or Back (Run requires a ready quote inside the confirmation limit).`
- `session_picker.rs:331`: add `PgUp/PgDn page`; Enter: `Switch if session is healthy and work, acknowledgement and plans are idle`.
- `session_picker.rs:335`: add `Left/Right/Home/End move · Delete next character`.
- `session_picker.rs:339`: add `Left/Right/Tab choose`.
- `session_picker.rs:331,335,339` and `recovery.rs:650`: `Ctrl+C cancels work or plan; otherwise quits (draft: confirm)`.
- `widgets/help.rs:765`: `q closes outside the filter; Esc or F1 always closes`.

## Concrete topic handoffs

Register/select these topics in the reserved routing files. Each ends `Esc or F1 closes help and returns to the same screen.` The recommendation must match the actual highlighted choice. Their absence is not counted as repaired routing.

| State / requested topic | Summary and controls to use |
|---|---|
| Opening catalog / OpeningCatalog | `Reading model information. Keep waiting is recommended; Ctrl+C quits opening. No model reply is generated by this lookup.` F1/? needs a reader before being advertised. |
| Whole-path roster acknowledgement / GuidedRosterWaiting | `Waiting for the roster change. Keep waiting is recommended. Ctrl+C cancels; no further approval is accepted while acknowledgement is pending.` |
| Destination choice / SetupDestination | `Choose where to keep the key. Session only is initially recommended. Enter chooses the highlighted row; s uses memory, p opens a destination path, Esc/q exits without changing the original file.` |
| Destination path / SetupDestinationPath | `Edit the settings destination. Enter accepts the path and returns to setup without saving the key. Esc returns to destination choices. Tab does not choose a filename.` |
| PRD judge / JudgePicker | `Choose one judge using the labelled letter or highlighted row and Enter. Read its cost and readiness before choosing. Esc/q returns without replacing the judge. Space does not tick members.` |
| Exhausted models / ModelRecoveryExhausted | `Return is recommended initially. Enter chooses Return or Rescan; Esc/q returns without changing the saved room. No roster is saved here.` |
| No usable models / NoUsableModels | `Save key and try later is recommended initially. Enter chooses the highlighted row; p opens paid scan consent. Esc/q exits without saving. No model work starts merely by opening help.` |
| Session rename / SessionRename | Use r2 topic. `Enter saves; Esc cancels; q is name text. Left/Right/Home/End moves the cursor; Delete removes the next character.` |
| Session delete / SessionDelete | Use r2 topic. `Keep is recommended. Arrows or Tab changes the highlighted choice; Enter chooses it, Esc cancels. Read whether the choice removes only conversation or also session files.` |
| Chain failure / ChainRecovery | `Your completed results remain saved. Choose the displayed recovery action; Enter selects the highlighted recommendation. Esc/q returns to the session. Opening help never repeats provider work.` |
| Error choices / RecoveryChoice | `Read the error and labelled choices. Enter chooses the highlighted recommendation; unavailable actions explain the repair. Esc/q returns without retrying. Ctrl+C cancels work/plan first; otherwise quits (draft: confirm).` |
| Generic status / Information | `Read the displayed information. Esc/q closes this panel. F1 returns to this information, with any draft preserved.` Do not offer /set unless this is actually the settings panel. |


## Guard coverage and limits

`help_truth_guard` walks all current topics, resolves key rows, requires the final return hint, tests non-execution of money/destruction keys inside every read-only reader and verifies Esc/F1 return. An independent audited capability table rejects risky key rows on unsupported contexts, such as y on a non-confirmation screen or q in the palette.

Real offline App dispatch probes cover swallowed footer keys on 11 modal owners, composer/transcript focus, ordinary/recovery Enter/y/n/q/Ctrl+C, acknowledgement-blocked approval, discard Enter/Esc/n/y and idle quit with/without drafts. Additional exit matrices cover idle/draft/running Ctrl+C on composer, transcript, participants, diagnostics, actions, settings, status, search, export, sessions and help. Existing help_coverage tests exercise canonical action dispatch and all 19 guided mode routes.

This is not a semantic parser for all prose or a complete every-screen high-risk guard. Setup, quota quotes, whole-chain review, every result variant and reserved recovery/session substates still require their owners' coordinated fixtures. Command admission and all Escape priority combinations are not exhaustively proven. The recovery-Enter test deliberately preserves the known base exception so integrating the behavior repair requires a copy/test review too.

## Validation and integration

Builds use only `$HOME/squad-build-internal/help-truth`, at nice priority 19, after checking for other cargo/rustc processes. No real provider calls or real credential/settings reads were initiated. Tests use the repository's offline fixtures.

Inventory regeneration is local validation only: 787 TUI rows, 13 mapping gaps (the two new key rows need integrator journey mappings). Generated inventory/source-lock files are excluded from commits and restored after checks. The integrator must regenerate after combining this branch with the owners' routes.

Final validation:

- `cargo fmt --all --check`: pass.
- `cargo clippy --workspace --all-targets -- -D warnings`: pass. Cargo emits its existing redundant-homepage manifest advisory.
- `cargo test -p squad-tui --no-fail-fast`: all targets ran; 1,360 passed, 13 ignored, and two text_surfaces tests failed because they compared a draft-dependent footer to an empty-draft reference.
- That test now compares every footer cell to the same trusted draft, preserving its full hostile-content protection. No production code changed after the full run. `cargo test -p squad-tui --test help_truth_guard --test text_surfaces` then passed all 12 tests, including the two added interrupt matrices. The current set therefore has 1,364 distinct passing tests and 13 existing ignored tests across the full run and focused recheck.
- The eight help guard tests pass. Canonical key dispatch, mode topic routes, ordinary/recovery approval, quote readiness hints, layout at 80 columns and hostile input retain their checks; wording assertions follow the repaired copy rather than old false claims.
- Reviewed all 100 changed snapshots and their 58 distinct changed rows. Changes are control text, state-dependent footers, reader return tips and resulting row placement; result content is retained.
- TUI inventory generation/checks passed locally with regenerated files. Generated inventory/source locks were restored and are absent from commits. The integrator must regenerate the combined result and map the two new key rows.
- The task-owned internal target directory was deleted; its absence was verified.

The reserved behavior/routing work and semantic guard gaps above remain unverified. This branch does not claim that every original help claim or every decision point is now correct in the combined product.


## Keys-and-colour follow-up (findings 2 and 3)

Read the full dispatch map and ranked findings from the fetched keys-and-colour report (audited source d3577a5e). The working branch remains based on 4e592970e, so its actual App dispatcher was checked too.

Running room footers now query the same EscapeAction precedence as dispatch: `Esc: stop this reply`, `Esc twice: stop the contest (2s)`, then `Esc: stop the contest` while armed. Notices, suggestions, history and quotes disclose their higher-priority action and that work continues. Rendering passes current elapsed time so an expired stop window is not advertised as an armed stop. Completed-result footer hints cannot override a newer running reply's cancellation warning. Panels say close and plans say cancel rather than generic Back. No dispatch behavior was changed or requested for these two findings.

The guard adds search/export/model-details/diagnostics/transient/help-filter coverage to the existing modal probes. It checks actual rendered paused footers for absence of `End: back to live`, then probes End to confirm that the transcript remains paused. Ctrl+F is correctly treated as a working close-search key in Search, rather than classified as inert. F6 and other blocked owners retain live-dispatch probes. New Escape probes verify immediate reply Stop, contest arm/second Stop, and notice dismissal before cancellation.

Follow-up validation: 10 help guard tests, 10 chain_b tests and 32 terminal_states tests pass (52 total). `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` also pass. The 52 tests were rerun after the completed-result footer precedence fix and pass. The internal task build directory was deleted and its absence verified. No snapshots or generated inventory/source locks changed in this follow-up. Existing wider integration handoffs remain unchanged.

Verification applies to these two footer findings and the named checks, not the wider reserved routing/behavior work.

verified


## Independent sample follow-up

The authoritative current recheck is [recheck.md](recheck.md): all 195 requested FALSE/DEAD/conditional rows were revisited, 40 changed, and two routing handoffs remain. Earlier handoffs and verification statements above describe their historical scope, not completion of those remaining routes.

unverified
