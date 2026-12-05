**Verdict: CHANGES NEEDED**

## Defects

1. **The branch does not implement or test the Today-spend midnight rollover that its purpose claims.**  
   - `crates/squad-tui/src/free_quota.rs` (no relevant change), `crates/squad-tui/tests/free_quota.rs` (no relevant test)  
   - **Failure scenario:** The stated purpose says "the Today spend figure never shows yesterday's total after midnight on the physical day." The diff contains no code or tests for `daily_spend.day` rollover. The only related logic is in `crates/squad-core/src/router/free_quota.rs` (reservation transfer across local midnight), which this branch inherits from `main` via merge `606a432d0` but does not itself add, modify, or exercise. If that inherited logic regresses, or if the TUI forwarding of `RoomSnapshot.daily_spend` ever drifts, this branch has no test to catch it.  
   - **Proposed test:** Add a TUI test that replays a `RoomSnapshot` whose `daily_spend.day` is yesterday, advances the session past local midnight, and asserts the budget widget label reflects today's date and the spend/reserved values belong to the new day. Alternatively, assert that `room_adapter::snapshot` forwards `state.daily_spend.day` unchanged into `Session::snapshot.daily_spend.day`.

2. **`render_status` can overwrite other transient billing notices on the status row.**  
   - `crates/squad-tui/src/free_quota.rs:1055-1062`  
   - **Failure scenario:** While held/rearmed work is active and `quota_held_back` is true, `render_status` draws over the top status row without checking `app.notice`. If a billing-related notice (e.g., a receipt correction or daily-max message) is in `app.notice`, the held-status line replaces it, so that billing notice does not reach the screen.  
   - **Proposed test:** Set `app.notice` to a billing message while held work is in the background state, render the UI, and assert either the notice is still visible or it is merged into the held-status line.

3. **Held-contest paid-quote visibility depends on the core contract sending a matching `work_id`.**  
   - `crates/squad-tui/src/free_quota.rs:1004`  
   - **Failure scenario:** `latest_quote` requires `n.work_id == work` whenever a held row is selected. If core emits a contest-scoped `FREE_QUOTA_PAID_QUOTE` with `work_id = None`, the held screen still advertises `[p] Pay to continue` and `[c] Run this contest` but hides the price text, so the user can queue `FreeQuotaPaidFor` without having seen the complete quote.  
   - **Proposed test:** Extend `review_quotes_must_follow_and_belong_to_selected_hold` with a quote whose `contest_id` matches the selected held contest and whose `work_id` is `None`; assert the price appears and that approving with `c` uses that quote ID.

## What I read

- Full `git diff origin/main...HEAD` output (165 k chars, 15 files), including deleted lines and all added tests.
- `crates/squad-tui/src/free_quota.rs` — new held-work state machine, rendering, quote selection, reset guidance, status line.
- `crates/squad-tui/src/session.rs` — new quota-held session fields, `FreeQuotaPaidFor` tracking, error retirement, system-notice transcript recording.
- `crates/squad-tui/src/app.rs` — `FreeQuotaPaidFor` quote-pending classification and `interrupt()` held-work guard.
- `crates/squad-tui/src/ui.rs` — `render_status` hook.
- `crates/squad-tui/tests/free_quota.rs` — all 38 new held/rearmed tests and helpers.
- `crates/squad-tui/src/layout.rs` — status/spend row allocation.
- `crates/squad-protocol/src/requests.rs` and `crates/squad-protocol/src/free_quota.rs` — `FreeQuotaPaidFor`, `CancelHeldWork`, `FreeQuotaHoldFacts`, `FreeQuotaHoldState`, `FreeQuotaResetKind` contracts.
- `crates/squad-core/src/router/free_quota.rs` on `origin/main` — existing local-midnight reservation-transfer logic.
- `docs/reports/v1.0.0-tui-quota-held.md` and `CHANGELOG.md`.

unverified

