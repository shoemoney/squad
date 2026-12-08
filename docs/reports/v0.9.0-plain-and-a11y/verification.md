# Accessibility and scripting verification

Date: 2026-12-02. Host: reek, macOS arm64.
Production commit checked: `8f80465720a63ef8d24e45510052816be3096365`.
Pinned toolchain: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, with rustfmt and Clippy.
The pinned toolchain was installed in the isolated `$HOME/squad-rustup-a11y`
rustup home because recovery/rollback of the shared installation failed during
the initial toolchain check.

## Required gate

Environment: `RUSTUP_HOME=$HOME/squad-rustup-a11y`,
`CARGO_TARGET_DIR=$HOME/squad-targets/a11y`, `CARGO_BUILD_JOBS=6`,
`RUST_TEST_THREADS=6`. One build ran at a time. Test deadlines and ignore policy
were retained; the test thread cap limits contention on the shared host.

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Result: **exit 0**. Formatting and Clippy passed. Cargo reported **3055 passed,
0 failed, 14 ignored**, across 399 result summaries including doc tests.
The existing command-palette snapshot's stale numeric inventory expectation was
refreshed; menu, key-handling and palette implementation files were not changed.

## Contract evidence

- Real PTYs cover non-empty NO_COLOR with forced colour, TERM=dumb refusal before configuration/session allocation, ASCII provider/UI glyphs under LC_ALL=C, and terminal restoration/ASCII exit output.
- Pure capability tests cover colour-force depth/zero precedence and reduced-motion override. Effects tests assert no periodic wake with effects off. The ASCII fallback is tested over every Unicode scalar and preserves distinct state markers.
- Real binaries cover stdin/file input, invalid/oversized input, quiet output, versioned command/send JSON, deferred budget exit 6 without generation requests, HTTP-401 exit 5 with quiet diagnostics, and saved PRD content.
- SIGINT tests cover startup and active generation: exit 130, released room lock, and no work left running. Partial-result and usage categories retain explicit assertions.
- Linear menu/result tests cover explicit Selected/Option/Result labels, control sanitization and suppression of duplicate snapshots.

See [the CLI contract tests](../../../crates/squad-cli/tests/accessibility_scripting.rs)
and [presentation tests](../../../crates/squad-tui/tests/accessibility.rs).
All generation used loopback fixtures; no live provider was called.

## Documented examples

[Eight examples ran through the real binary](examples.md), including both the
file-based README plan command and the JSON plan command. The saved Markdown
exactly matched the decoded plan.saved JSON body. The captured
[fixture PRD](example-prd.md) is the fixture's canned Status page document.
The fixture process and temporary home were removed.

## Plain-controller handoff

Detection, CLI flag, environment setting, and the separate append-only linear
renderer are complete. Interactive menu/controller wiring remains in the menu
and key-handling territory; the entry point currently prints headless
alternatives. Exact wiring is described in
[Accessibility and scripting](../../accessibility-and-scripting.md).

The dedicated `$HOME/squad-targets/a11y` directory was removed after verification.
