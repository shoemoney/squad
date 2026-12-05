# Blind C words lane

## PF-03: policy and footer ready; app dispatch integration required

The before test `enter_confirmation_contract_inside_above_and_without_limit`
failed: at 80x24 with a $1 allowance, Enter queued DebateCancel for a $0.1234
plan. Its standalone executable regression is `pf03-dispatch-contract.rs`; copy it to
`crates/squad-tui/tests/pf03_dispatch_contract.rs` and run that target after
app integration. All six separate size/state cases currently fail, including
above/no allowance with the old recovery default; see `pf03-dispatch-all-before.log`. It covers 80x24 and 120x36, inside/above/no allowance, literal y,
Esc and n. `pf03-before.log` preserves the observed failure.

The allowed widget now exposes `PreflightView::enter_runs(limit)`, tested with
both widths, and labels Run or Back as recommended according to the explicit
selection supplied by the caller. Pending, invalid or missing allowances and
unfunded reservations never qualify. Help names the no-allowance case and says
Enter keeps the selected price class. The renderer deliberately continues to
use its caller's selection until the reserved app dispatch is integrated, so
it does not advertise a Run default that the live app cannot execute.

Required reserved changes (base line numbers):

- `crates/squad-tui/src/app.rs:2704`: replace `let confirm = ...` with:

  ```rust
  let view = crate::widgets::preflight::PreflightView {
      plan: self.session.snapshot.preflights[0].clone(),
      pending: self.awaiting_ack,
  };
  let confirm = bindings::matches(key, Action::Confirm)
      || (key.code == KeyCode::Enter && view.enter_runs(self.confirmation_limit_usd));
  ```

  The old `self.recovery_review` exception must not approve above/no allowance.
  Esc/n/q retain cancellation; Y retains explicit approval subject to core guards.
- `crates/squad-tui/src/ui.rs:1023` is allowed, but its `app.recovery_review`
  argument must be changed in the same integration commit to
  `view.enter_runs(app.confirmation_limit_usd)`. Changing it alone would make the
  visible default disagree with app input. This lane intentionally leaves it
  untouched until dispatch can be changed.
- `crates/squad-tui/src/widgets/help.rs:266`: exact new final sentence:
  `Run (recommended): Enter runs this exact plan inside your allowance. Above it or with no allowance, Back (recommended): Enter / Esc / n / q goes back; Y explicitly approves. Enter never changes the selected price class. The session limit still applies.`
- `crates/squad-tui/src/widgets/help.rs:325`: exact new text:
  `Above your allowance or with none set: Enter goes back; Y explicitly approves this plan.`

Do not call PF-03 fixed until the dispatch contract passes against the app.

## F7: refusal microdollars

`daily_max_text` and direct store admission preserve positive sub-cent required,
remaining and limit amounts as six-decimal USD. Larger quote rounding remains
conservative; admission arithmetic is unchanged. Before failures:
`refusal_preserves_subcent_required_remaining_and_limit` (store), plus
`refusal_keeps_subcent_amounts_visible_80x24` and `_120x36` (actual TUI).
All passed after the change. The core router already forwards the shared text.

## F9: setup vocabulary

Free and paid picker inline descriptions now say “Passed a short ranking check;
returned a usable vote for each entry” and “Passed the recorded plan contest;
the full model check has not finished”. The same translation handles cached
technical reasons. F1 defines Ready and Proven, names their practical limits,
and retains original status, reason, check version and time as technical evidence.
Save is recommended; price/save/back keys remain visible. The regression
`setup_vocabulary_{free,paid}_{80x24,120x36}` pass after the initial combined
regression failed before, with four 80x24/120x36 snapshots and rendered help checks.

Reserved CLI handoff: `crates/squad-cli/src/wizard.rs:2614`, exact replacement:
`format!("{notice}; Passed the recorded plan contest; the full model check has not finished")`.
The TUI translates the old upstream notice until that owner joins the change.

## F8: key screen

The first screen explains the product, the free contest's $0 price, the required
OpenRouter key and the no-key boundary (help/quit; no packaged offline demo).
The introduction wraps and contributes its actual wrapped height to field
placement. Check key is recommended; save timing/path and F1/Esc remain visible.
`key_screen_80x24` and `key_screen_120x36` pass after the initial combined
regression failed before, with new snapshots. Existing key snapshots
at other supported dimensions were reviewed for the same copy/layout change.

## F1: session scope; reserved strings still require integration

The shared store refusal and setup's setting instruction use “session limit”.
Both show: “Applies to this session only; resets each local calendar day. New
sessions have separate ledgers.” The environment setting, database names and
error identifiers are unchanged. Setup also translates the reserved CLI's old
“Daily budget” estimate until that owner changes its source. Allowed static
help and budget fallback text use the same scope.

`session_limit_setup_80x24`, `session_limit_setup_120x36`,
`session_limit_refusal_80x24` and `session_limit_refusal_120x36` pass after the
copy change; the initial combined regression failed before it. It checks setup, actual typed refusal, default Enter retaining the
draft without dispatch, and snapshots at 80x24 and 120x36.

Reserved exact string handoffs (base line numbers):

| File:line | Exact new text |
|---|---|
| `crates/squad-tui/src/session.rs:53` | `Session today {}{} / {} · pending {} · remaining {}` |
| `crates/squad-tui/src/app.rs:886` | `Free with free models. Remaining in this session today: ${:.2}.` |
| `crates/squad-tui/src/app.rs:891` | `Likely ${:.2}; at most ${:.2}. Remaining in this session today: ${:.2}.{}` |
| `crates/squad-tui/src/app.rs:896` | ` This exceeds the remaining session limit; choose a smaller version at admission.` |
| `crates/squad-tui/src/app.rs:911` and `crates/squad-tui/src/now_what.rs:2387` (change together; exact-match removal) | `The session limit still applies.` |
| `crates/squad-tui/src/help/mod.rs:173` | `Raise SQUAD_DAILY_MAX_USD in configuration and restart, or wait: this session limit resets each local calendar day. New sessions have separate ledgers.` |
| `crates/squad-tui/src/help/recovery.rs:171` | `The selected configuration exceeds the remaining funds. Choose a fitting option below, reduce the request, or wait for the next local calendar day. Approval cannot bypass the session limit. Applies to this session only; new sessions have separate ledgers.` |
| `crates/squad-tui/src/help/recovery.rs:213` | `The session limit stopped this run. Keep partial evidence; wait for the next local calendar day or change the configured limit before starting again. Applies to this session only; new sessions have separate ledgers.` |
| `crates/squad-tui/src/session_picker.rs:226` | `Session deleted. Session spending is retained.` |
| `crates/squad-tui/src/session_picker.rs:391` | `\n↑/↓ choose · Enter confirms · Esc keeps\nSession spending is retained.\n` |
| `crates/squad-cli/src/wizard.rs:2477` | `Paid option only: about ${:.2} at most for {priced} models{missing}. Session limit: ${budget:.2}.` |
| `crates/squad-cli/src/wizard.rs:2482` | `Scan price unavailable right now; session limit bounds it to ${budget:.2}.` |
| `crates/squad-core/src/router/prd_recovery.rs:356` | `Raise this session's limit to ${:.2} and review the PRD again` |

For `crates/squad-tui/src/widgets/help.rs:266`, use this complete format string:

```text
Review {} before starting.\nMembers: {}\nExpected cost: ${:.4}; upper bound: ${:.4}; remaining session limit: ${:.4}.\nInside your run allowance, Run (recommended): Enter runs this exact plan. Above it or with no allowance, Back (recommended): Enter / Esc / n / q goes back; Y explicitly approves. Enter never changes the selected price class. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.
```

The header and recovery strings remain outstanding until their owners join them.

PF-03 also needs `crates/squad-tui/src/app.rs:824–834` to select its notice by
`view.enter_runs(self.confirmation_limit_usd)`, rather than guided/recovery
origin. Exact inside text: `Run (recommended): Enter/y runs this exact plan; Esc/n cancels. The selected price class stays unchanged.` Exact above/no-allowance text: `Back (recommended): Enter/Esc/n goes back; Y explicitly approves this exact plan. The session limit still applies.`

## Independent width proofs and technical evidence

`independent-before.log` executes ten separate baseline failures: both key-screen
sizes, all four free/paid model-picker size cases, and setup/refusal at both sizes.
The original wizard and pre-scope refusal source were temporarily installed only
while holding the shared Cargo lock, then restored in `finally`; no restricted
file was changed. F7 has its own two independent rendered failures.

The picker also retains the exact sanitized judge notice for F1 technical evidence
and clears it when no notice is supplied. Tests inspect rendered help and check
that old judge evidence does not survive after clearing. Stored core records and
status identifiers remain unchanged.

The typed refusal's selected recovery action still needs its recovery owner to
label the fixed default: `crates/squad-core/src/router/mod.rs:146`, exact text
`Edit the draft and retry (recommended)`. The adjacent model-repair default at
line 144 should read `Choose different models (recommended)`. These labels must
remain attached to the recommended action when arrows move the selection.
The recovery function is outside this lane's ownership even though it shares
the router file. The refusal snapshots retain this outstanding omission.

CLI test handoff: `crates/squad-cli/src/wizard.rs:3217`, exact expected text:
`Scan price unavailable right now; session limit bounds it to $2.00.`

Wiki knowledge was linted (417 pages, zero errors, one existing to-do-link warning)
and pushed on `docs/squad-v100-blind-c-words` in the wiki repository; its shared
checkout branch and other workers' index/log edits were preserved.


## Final checks

- `cargo fmt --all --check`: passed.
- `cargo clippy -p squad-store -p squad-tui --all-targets -- -D warnings`: passed
  after the final setup-label source changes.
- Complete changed-crate run: store 168 passed, zero failed, one existing ignored.
- Complete final TUI run before the final setup fallback-label follow-up:
  1,370 passed, 14 existing ignored, one failure, solely
  `e2e_inventory::every_interactive_source_change_requires_an_inventory_review`.
  The required inventory/source-lock refresh is intentionally left to integration;
  none of `docs/e2e/*` or `scripts/e2e/cli-surface.json` was regenerated or committed.
- All earlier obsolete wording assertions were corrected to the displayed labels
  and practical help content. “budget” search still finds spending help.
- Ownership audit: zero changes in the explicitly forbidden files or CLI crate.

The last end-state audit added eight independent failing tests for the ready,
shaky, paid-key and no-model setup defaults at both dimensions. Their labels now
say recommended, retaining the same default action and all Back keys. The fixed
recommendation stays attached to its action rather than following arrow selection.

Final setup follow-up: all eight new default-label tests pass, alongside the four
free/paid vocabulary cases (12 total); the six existing proven-model cases also
pass. Current picker-status, dead-end, polish and hostile text-surface regressions
pass. The earlier partial replacement was caught by the new tests and corrected
before this final check. No price selection or recovery action changed.

The reserved follow-up help condition at `widgets/help.rs:319–323` must also treat
nonfinite or nonpositive confirmation limits as explicit approval cases, not only
`estimated_usd > confirmation_limit_usd`. Keep that condition aligned with the
new Enter dispatch. CLI test `crates/squad-cli/src/wizard.rs:3661` should expect
`Passed the recorded plan contest` after its notice source is updated.


Check receipts: `validation.json`, `store-final.log`, `tui-final.log`,
`clippy-final.log` and `setup-final.log`. The final full TUI log validates the
product before the last label-only follow-up; that follow-up has its independent
18-case passing receipt and final all-target Clippy/format checks.

The task-owned `/data/cache/targets/blind-c-words` directory was deleted and its
absence verified. No sibling target was removed. No `.snap.new` remains.

Next integration work is concrete: apply the reserved dispatch/UI/help/header/
recovery changes above, run the six-case dispatch contract, and regenerate the
interactive inventory against the merged source. PF-03 and those reserved copy
surfaces remain open; this branch does not claim complete product-rule compliance.

blocked
