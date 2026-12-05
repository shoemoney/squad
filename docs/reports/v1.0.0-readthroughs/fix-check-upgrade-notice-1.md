**Verdict:** ACCEPT

**Defects:** None found.

**What was read**

I read every changed line of `git diff origin/main...HEAD` and the surrounding context needed to judge it:

- `CHANGELOG.md` — records the durable upgrade-notice forwarding and TUI persistence fixes.
- `crates/squad-core/src/room.rs:1126-1141` — adds the two public room forwards: `pending_upgrade_notice` (fresh, non-consuming, rechecks the recovery file) and `acknowledge_upgrade_notice` (only for explicit action, errors propagate).
- `crates/squad-core/tests/room_upgrade_notice.rs` — three fixtures covering fresh reads/reopen, deleted recovery file, failed ack/retry, and closed-handle `NOT_READY`.
- `crates/squad-tui/src/session.rs:147-156` — adds default `RoomPort` methods so existing test mocks continue to compile.
- `crates/squad-tui/src/room_adapter.rs` — wires the notice screen at startup and on session navigation, preserves drafts on early exit, and delegates through `RoomHandle`, `Arc<T>`, and `SwitchableRoom`.
- `crates/squad-tui/src/lib.rs` — exposes the new `upgrade_notice` module.
- `crates/squad-tui/src/upgrade_notice.rs` — full TUI screen: labelled choices with a preselected “Continue (recommended)” option, an Esc way out, walkthrough, exact-path copy with native/OSC52 fallback, and durable acknowledgment only on Continue or confirmed native copy.
- `crates/squad-tui/src/upgrade_notice/plain.rs` — store-backed plain/tool printer contract with idempotent, id-checked acknowledgment and escaping of control bytes.
- `crates/squad-tui/tests/upgrade_notice.rs` and `crates/squad-tui/tests/upgrade_notice_plain.rs` — unit tests for rendering, paging, copy refusal, SIGKILL replay, store adapter, and plain adapter invariants.
- Snapshot files, `docs/e2e/features-tui.md`, `docs/e2e/tui-source-lock.json`, `docs/reports/v1.0.0-core-upgrade-notice.md`, and `scripts/e2e/tui_inventory.py` — updated e2e inventory and hashes.
- I also inspected the unmodified `crates/squad-store/src/upgrade_notice.rs` and `crates/squad-store/src/writer.rs` to confirm the store-side facts the branch forwards.

**Assessment**

- The branch’s stated purpose is met: core forwards the durable notice; the TUI displays it with a recommended choice and an escape path; acknowledgment is only performed on an explicit Continue or a confirmed native clipboard copy; OSC52 copy leaves the notice pending because delivery is unconfirmed.
- Tests assert the exact behavior, not vacuously: they check fresh reads are non-consuming, reopen preserves the notice, deleted recovery files are reported as unavailable, failed acks keep the notice and allow retry, non-UTF8/long paths are refused or paged, SIGKILL before/after the first frame still replays, and the plain adapter enforces id/print/ack invariants.
- No billing/accounting files were changed; the notice is a non-spending disclosure that runs before the main event loop, so main’s billing rules (reviewed ceilings, no Enter approval of spend, no automatic resend of unknown outcomes, etc.) are not affected.

verified

