# Canonical PTY regeneration race

Main CI run 46222202725 failed waiting for regeneration on the v0.2.2 source.
This was a test synchronization race, rather than a regeneration regression.

The audit waited for `message.final` in SQLite, then sent F6, Down, Down, and
`r` in one write. The focused message was the earlier ordinary reply. The two
Downs were intended to cross the quoted user message to its member reply.
A durable commit does not imply that the TUI has consumed its room-feed event.
The biased select in `squad-tui/src/event_loop.rs` handles queued input first,
so both Downs could run before the reply became selectable and clamp at the
user message. `regenerate_focused` correctly refused that non-member target.
The failure screen's eventual completed reply did not prove it was present
when the keys were processed.

The test now waits for the specific reply's completed rendered row before
navigation, then waits for that reply's focus notice with `r Regen` before
sending `r`. It also asserts that the supersession identifies that exact reply.
No product behavior or deadlines changed.

## Reproduction

All runs used dev3, `CARGO_TARGET_DIR=$HOME/.cache/squad-verify-target`,
`RUST_TEST_THREADS=1`, local fake OpenRouter responses, and this single test:

```sh
cargo test -p squad-cli --test pty \
  canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery \
  -- --exact --nocapture
```

Loaded runs kept `stress-ng --cpu 32 --quiet` running throughout each batch,
then terminated and reaped that process. Each repetition started a fresh test
process and fixture. Baseline source: release-0.2.2 (`2245f2a`).

- Before, no added load: 10 passed, 0 failed.
- Before, CPU load: 6 passed, 4 failed. All four failures timed out waiting for
  regeneration with `Focus a member reply to regenerate it`, matching CI.
- After, CPU load: 20 passed, 0 failed.

## Workspace gates

The final chained gate exited 0 on dev3 with `CARGO_BUILD_JOBS=4` and
`RUST_TEST_THREADS=4` (same target directory):

```sh
cargo fmt --all --check &&
cargo clippy --workspace --all-targets -- -D warnings &&
cargo test --workspace
```

Workspace totals: **1,800 passed, 0 failed, 4 ignored**, including the canonical
PTY audit. No live or paid provider calls were used.

Earlier gate attempts are not counted as successful: the serial run was
terminated with exit 143 after 550 passing tests and no reported failures; a
run with default test concurrency failed the separate five-second bounded-ingress
timeout in `agents_worker::full_capacity_one_mailbox_never_blocks_bounded_ingress_or_loses_durable_work`.
That test passed in the final four-thread workspace run. No unrelated code was
changed, and no PTY deadline was raised.
