I'll read the earlier review and then inspect the diff line by line.

# Squad never-guess independent review 12

I read review 11 in full and every changed line of `git diff 9fcb522d5 HEAD -- crates` (three files: `crates/squad-cli/src/wizard.rs`, `crates/squad-cli/src/wizard/scan_admission.rs`, `crates/squad-cli/tests/paid_scan_intent.rs`). I did not run builds or tests.

## Earlier-review findings at HEAD

All findings from review 11 carry forward unchanged except the two "New defects" listed there, which this delta addresses.

### Carried review-8 findings (rows 1–39)

Rows **3, 6, 7, 12, 13, 25, 29, 35, 36, 38** remain **partly** open; row **39** remains **still open**; every other carried row remains in its review-11 disposition. This delta does not touch retirement, refresh, threshold documentation, the 80×6 Enter matrix, constructor/alias coverage, Negative Nancy folding, plain-key spending gates, retry/recovery, ignored TUI tests, or headless send preauthorization.

### Findings introduced in reviews 6–10

All remain **closed fully** at HEAD. The compact-consent changes refine the 20×2/30×3 path without regressing the closed review-9/10 findings.

### Review 11 new defects

| Finding | Disposition | Evidence at HEAD |
|---|---|---|
| 1. Compact saved-paid screen accepts an unlisted free scan | **Closed fully.** `f` is now ignored when the resize consent is `Compact` or `ResizeOnly`, and a PTY exercises both 20×2 and 30×3 saved-paid. | `crates/squad-cli/src/wizard.rs:1189–1196`, `crates/squad-cli/tests/paid_scan_intent.rs:558–583` |
| 2. 20×2 compact consent hides how to recover the paid option | **Closed fully.** The 20×2 text now includes "Resize" on the second row, and a PTY verifies that resizing to 80×24 restores the exact paid maximum before `a` can dispatch. | `crates/squad-cli/src/wizard/scan_admission.rs:618`, `crates/squad-cli/tests/paid_scan_intent.rs:585–618` |

## New defects in this delta, most serious first

1. **Low. Free-first compact resize cue and hidden-key guard are only PTY-tested at 20×2, not at 30×3.** At 30×3 the same `ClippedConsent::Compact` renderer runs and the "Resize" cue is still visible, but no test exercises Enter or the hidden `a`/`f` guard there. A regression that only manifests at 30×3 (e.g., a height-sensitive layout change) would not be caught. **Proposed test.** Extend `compact_free_first_resize_restores_paid_maximum_before_approval` to iterate over `[(20, 2), (30, 3)]` and assert the same resize cue, zero provider requests, and paid-maximum restoration at both sizes. `crates/squad-cli/tests/paid_scan_intent.rs:586–618`.

2. **Low. Saved-paid compact test does not verify the `a` key is rejected at 20×2 or 30×3.** The screen shows only Back, Esc, and resize; `a` is rejected only because `painted_quote` is `None`. An explicit guard matching the visible labelled list would be safer than relying on the painted-quote side effect. **Proposed test.** In `compact_saved_paid_ignores_hidden_free_scan`, after the `f` assertion, send `a` at each compact size and assert no `ping_requests`/`probe_requests` and that the compact Back choice remains on screen. `crates/squad-cli/tests/paid_scan_intent.rs:558–583`.

unverified

