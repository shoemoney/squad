**Verdict: ACCEPT**

## Defects

None.

## What I read

- `git diff 0b06a1187 HEAD` in full (11 files, 123 insertions, 67 deletions).
- `crates/squad-tui/src/free_quota.rs` — held-screen quote matching, approval key handling, and `background_status` replacement for the room status line.
- `crates/squad-tui/src/ui.rs` — integration of `background_status` into the room notice stack instead of a top-row overwrite.
- `crates/squad-tui/tests/free_quota.rs` — additions to `review_quotes_must_follow_and_belong_to_selected_hold`, updated snapshot expectations, and the new `background_hold_and_billing_notice_have_separate_lines` test.
- `crates/squad-tui/tests/room_adapter.rs` — new daily-spend day/value forwarding assertions.
- Updated snapshot files `free_quota__quota_held_*.snap` and `free_quota__quota_reopened_*.snap`.
- `CHANGELOG.md` and `docs/reports/v1.0.0-tui-quota-held.md`.

The three earlier findings are closed:

1. **Today-spend rollover:** `room_adapter.rs` now asserts that `room_adapter::snapshot` forwards a new authoritative `daily_spend.day` and values into `Session::snapshot.daily_spend`, and that the resulting label uses the new numbers rather than the previous day's.
2. **Billing notices hidden by held status:** `free_quota::render_status` was replaced by `free_quota::background_status`, which returns a string merged into the room's existing notice list in `ui.rs`. A test verifies both a billing notice and the held status appear together after leaving the held screen.
3. **Contest-scoped paid quote with `work_id = None`:** `latest_quote` now accepts quotes whose `work_id` is `None` for the selected contest, the held screen shows the price and enables `[c]` only when such a quote is visible, and approval sends `work_id: None` with the disclosed quote ID. A test exercises exactly this scenario.

No changes touch `squad-core` billing calculation or main's local-midnight reservation-transfer logic; the TUI-side rules remain consistent with main.

unverified

