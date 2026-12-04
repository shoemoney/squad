# Third help-truth review follow-up

Base: `0b48db51bb1c30d0d68e17042c47543333d03ebf`. Review: `d518cde12`, read in full. This report does not certify exhaustive semantic coverage.

## Copy repairs

- Sample #137: WizardKey now explicitly says that Ctrl+C exits directly **while key help is open**, including nonempty text. Outside help, nonempty key input still opens Continue setup/Quit choices. A new CLI PTY journey compares both paths, retains masked text on Continue, and checks terminal restoration. It uses an isolated home and a loopback fixture; it does not validate a real key or contact a provider.
- Compact result help says expansion is available only when **More actions is shown**. Short result menu footers suppress Tab more. The expansion contract checks that an actual action label becomes visible, rather than observing `full_list`.
- Confirmation-ceiling wording is staged under [PENDING_ADMISSION_CEILING_POLICY](pending-admission-ceiling.md). The canonical pending sentence uses maximum possible cost and forbids Enter above the threshold. It is deliberately absent from live help until admission behavior lands.

## Exact edit required in another owner's file

`crates/squad-tui/src/app.rs:191`, `add_recovery_help`: change the presentation condition from `menu.folded_primary.is_some()` to `menu.folded_primary.is_some() && menu.options.len() > 4` before emitting `Tab expands or folds More actions.` The three-option corrupt-chain recovery has no additional actions. No dispatch change is needed. The original ownership instruction excludes app.rs, so this edit is **not** in the commit. The regression `chain_help_does_not_claim_expansion_without_new_visible_actions` is explicitly ignored pending that owner edit. Running it explicitly produces a real failure at the false expansion notice. Remove the ignore after the owner repair.

The full-suite `blind_c::reader_controls_precede_menu_only_actions` also exposes a second presentation edit in the same owner file: at `app.rs:179`, enter the `now_what.menu` notice block only while `!self.now_what.reading`. Reader help already explains the actions as available **after returning to result options**; appending `All offered keys work directly` there contradicts that condition. Keep the existing failing test; no dispatch change or assertion weakening is appropriate.

The guided-chain footer already says `Enter Choose highlighted`. Its width guard still expected `Enter Use selected`; the expectation is updated to the current, accurate label. The guard still requires every decision and cancellation control to appear. The preflight help-copy test also expected the old unconditional `Recovery review: Enter approves`; it now requires both the over-limit warning and the explicit current-behavior disclosure. No confirmation dispatch assertion is changed.

## Guard scope and remaining gaps

The declaration census includes every runtime topic: 75 summaries, 180 tips, 272 structured key rows, and 117 command examples: **644 declarations across 75 topics**. Any declaration change fails the census comparison. That is review detection, not semantic proof.

`support/help_semantics.rs` asserts advertised effects using the real App handler. There is no fallback from an exact assertion to generic `observe` inequality. It covers menu destinations, choices, action requests, draft retention, copy payload, viewport movement, help routing, theme preview/rollback and related contracts. **247 of 272 structured key rows** now run an effect-specific App contract. The remaining **25 rows** are outside App and named in the gap ledger. FreeQuota Esc is included as an explicit non-destructive stay contract. All App-origin structured rows have an exact assertion; this is not a claim of exhaustive state combinations for every compound description. Existing any-change probes remain as additional dead-key checks; they are not counted as semantic approval.

Outstanding prose and command examples are only covered by their existing targeted tests and the declaration census. There is **no exhaustive clause-to-effect mapping** for them yet. In particular, accepting all 644 records as semantic approvals would be false. This part of the requested work remains unfinished.

The structured ledger now contains only actual external boundaries; the eight missing App fixtures from the initial iteration were added (report routing, Patch help, grid and trace effects). Pre-App terminal loops need CLI PTY journeys; being outside App is not a reason to approve them without execution. Stored reference pages have no live origin and need their caller's path. OS clipboard delivery, host session switching completion and external service completion cannot be established by an App unit test: assert the exact emitted payload here and exercise the relevant offline host adapter separately. FreeQuota Esc is an intentional no-op; its contract asserts no exit and no paid request rather than requiring an unrelated mutation.

## Red evidence

Source guards for the missing WizardKey condition and the missing chain option-count condition failed before the copy repairs. The first Rust guard run finished after local copy repairs, including a provisional app.rs presentation condition, and passed; it is not reported as a Rust red run. That provisional owner-file edit was removed to honor the ownership restriction. The later explicit ignored-chain regression failed against the unchanged owner file. The new semantic layer first failed on a copy fixture expectation (record text is `hello`, not rendered card text `reply`); the fixture now keeps both projections identical, and the assertion requires the actual selected record payload.

## Validation

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed (rechecked after the copy assertions changed).
- `cargo test -p squad-tui --test help_truth_guard -- --nocapture`: **34 passed, 1 explicitly ignored**; **247 effect contracts**, 25 external structured rows. The ignored chain regression fails when explicitly selected, as expected against the untouched owner file.
- `cargo test -p squad-cli --test pty help_truth_key_entry_interrupt_with_and_without_open_help -- --nocapture`: passed; both paths run, exit 130 after Ctrl+C, terminal restored.
- `cargo test -p squad-tui --no-fail-fast`: completed all 165 test/doc-test targets: **1,386 passed, 4 failed, 14 ignored**. No timeout multiplier was set. Guided-chain and preflight failures were obsolete help-text assertions; both pass their focused reruns after correction. The composed-screen failure was an obsolete footer snapshot after the test had already dismissed the result; only two footer lines were updated. Its clean verification result is recorded below.
- Remaining active default-suite failure: `blind_c::reader_controls_precede_menu_only_actions`, `tests/blind_c.rs:69`, from the owner-file notice injection described above. It remains enabled; no assertion was weakened or ignored.
- Existing TUI inventory/source-lock files were regenerated only locally for the full suite and restored before commit. They are not shipped in this change; the integrator must regenerate them, per the task instruction.

This is **unverified as a complete help-truth repair**: the two owner-file notice edits and exhaustive prose/command effect contracts remain outstanding. The passing census is not substituted for those contracts.

## External structured rows (not App approvals)

The new PTY journey covers the key-entry and open-key-help interrupt paths, but does not certify all destination/validation/catalog/repair variants of these shared topics. These rows still require their own CLI journeys; they are not declared impossible to test.

| Topic | Key | Advertised effect | Boundary / next proof |
| --- | --- | --- | --- |
| Startup | Ctrl+C | Cancel work or pending plan; otherwise quit (draft: confirm) | Stored/startup reference: no live App origin; exercise the caller and reader. |
| Startup | F1 | Help | Stored/startup reference: no live App origin; exercise the caller and reader. |
| ModelScan | F1 | Help | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| ModelScan | Ctrl+C | Setup: cancel to key entry; opening room: quit | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| KeyCheck | F1 | Help | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| KeyCheck | Ctrl+C | Cancel this check or lookup; follow the displayed return or exit | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| CatalogWait | F1 | Help | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| CatalogWait | Ctrl+C | Cancel this check or lookup; follow the displayed return or exit | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| CreditsLink | Enter | Back to recovery options | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| CreditsLink | Esc | Back to recovery options | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| CreditsLink | q | Back to recovery options | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| CreditsLink | F1 | Help | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| CreditsLink | Ctrl+C | Exit | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| WizardKey | Ctrl+C | Key entry: quit choices (empty or help open: exit); destination: exit | New PTY covers nonempty key-entry and open-help interruption; destination and other entry states remain to exercise. |
| WizardKey | F1 | Help | New PTY covers nonempty key-entry and open-help interruption; destination and other entry states remain to exercise. |
| ModelPicker | Ctrl+C | Member picker: quit choices (Continue recommended); no-usable recovery: quit directly | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| ModelPicker | F1 | Help | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| ScanConsent | f | Scan free models | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| ScanConsent | a | Approve paid checks | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| ScanConsent | Esc | Back to key | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| ScanConsent | q | Back to key | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| ScanConsent | ? | Help | Private asynchronous CLI terminal owner; add/extend isolated PTY journey for each stated branch. |
| RoomLocked | Ctrl+C | Cancel work or pending plan; otherwise quit (draft: confirm) | Stored/startup reference: no live App origin; exercise the caller and reader. |
| MissingKey | Ctrl+C | Cancel work or pending plan; otherwise quit (draft: confirm) | Stored/startup reference: no live App origin; exercise the caller and reader. |
| MissingKey | F1 | Help | Stored/startup reference: no live App origin; exercise the caller and reader. |

## Resume after account limit

Pushed base was still `0b48db51b`; the previous round's work was uncommitted. Clean `ui_composed` verification completed: **4 passed**, using the reviewed snapshots without update mode. The queued note naming two exact literals for `help/content/panels.rs` was not present in the available thread messages. The sending environment is no longer linked, so its history could not be read. Those exact replacements are **not applied or claimed complete**; panels.rs remains unchanged.

## Delivered money-copy literals

The queued note was subsequently delivered. Both requested literals in panels.rs are applied exactly: `FREE models cost $0.00.` and the default-limit tip with `$150.00`. Verified against `squad-protocol/src/constants.rs:162` (default 150.0), `config.rs:786` (environment override), `squad-core/src/room.rs:1021` (chrono::Local calendar day), `room.rs:392` (session data directory's squad.db), and `squad-store/src/accounting.rs:123` (day-keyed spend ledger). No difference from supplied wording was necessary. The help declaration census is updated for these two presentation changes.

Money-copy validation: `cargo test -p squad-tui --test help_truth_guard`: 34 passed, 1 existing owner-file regression ignored; rustfmt check and git diff whitespace check passed.

## Fourth independent review (83e83832d)

The WizardKey copy-only check now names its actual CLI PTY sibling in a one-line comment. The ceiling guard remains a pending-copy placeholder: the live ceiling sentence **and its admission behavior test come with the admission batch**, not this lane. The app owner owns the ignored corrupt-chain regression and its eventual activation; no change to that owner file here.

The new money-copy test builds the default-limit sentence using `format!("{:.2}", squad_protocol::DEFAULT_DAILY_MAX_USD)` and checks the free-cost opening with independently formatted zero. A changed default now fails the literal check without accepting a changed census.

Footer audit of 0ebbaa24f snapshot refresh:

| Width | Gained in refresh | Lost in refresh | Retained |
| --- | --- | --- | --- |
| 80 | INPUT indicator; Ctrl+F search, F6 focus, F1 help | Esc dismiss; /save; /export debate | Ctrl+C quit; End: back to live |
| 140 | INPUT indicator; Ctrl+F search, F6 focus, F1 help, Ctrl+P commands | Esc dismiss; /save; /export debate; F7 details; Ctrl+G mode | Ctrl+C quit; End: back to live |

Restored all lost **working** controls: /save and /export debate at both widths, F7 and Ctrl+G at both widths. Expanded-result controls precede optional generic navigation; a focused footer assertion requires every restored control. F7 and Ctrl+G use compact labels so they fit at 80 columns. These two were not present in the old 80-column snapshot, so they are additional restored affordances there.

`Esc dismiss` is deliberately not re-advertised: ui_composed invokes `app.escape` before expanding details; the result is already dismissed and the current Escape action is Wait. Restoring that label would be false. No dispatch behavior changed. F7 remains the working way to close details, and the existing test drives it. Generic hints are retained only when whole controls fit.

Fourth-review validation: help_truth_guard **35 passed, 1 existing app-owner ignore**; ui_composed **4 passed**, then **4 passed without snapshot update mode**; rustfmt and whitespace checks passed. Only the two reviewed footer snapshot lines changed. At 80 columns optional Ctrl+F/F6 hints yield to restored result controls; F1 still fits. At 140 all generic controls fit. The INPUT indicator is omitted in this result-details footer; the composer itself remains visibly labelled Input.

Workspace clippy --all-targets with -D warnings passed for the fourth-review delta.
