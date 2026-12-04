# Blind C words lane

## PF-03: policy and footer ready; app dispatch integration required

The before test `enter_confirmation_contract_inside_above_and_without_limit`
failed: at 80x24 with a $1 allowance, Enter queued DebateCancel for a $0.1234
plan. Its executable test body is in `pf03-dispatch-contract.rs`; paste it into
`crates/squad-tui/tests/preflight.rs` (which supplies its helpers/imports) after
app integration. It covers 80x24 and 120x36, inside/above/no allowance, literal y,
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
`setup_vocabulary_is_plain_and_keeps_technical_evidence_at_both_sizes` failed
before and passes after, with four 80x24/120x36 snapshots and rendered help checks.

Reserved CLI handoff: `crates/squad-cli/src/wizard.rs:2614`, exact replacement:
`format!("{notice}; Passed the recorded plan contest; the full model check has not finished")`.
The TUI translates the old upstream notice until that owner joins the change.

## F8: key screen

The first screen explains the product, the free contest's $0 price, the required
OpenRouter key and the no-key boundary (help/quit; no packaged offline demo).
The introduction wraps and contributes its actual wrapped height to field
placement. Check key is recommended; save timing/path and F1/Esc remain visible.
`key_screen_explains_product_key_requirement_and_no_key_boundary` failed before
and passes after at 80x24 and 120x36, with new snapshots. Existing key snapshots
at other supported dimensions were reviewed for the same copy/layout change.
