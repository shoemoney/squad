# Candidate TUI release runner

Build once, in the dedicated target directory. Never run concurrent builds on wick.

```sh
export CARGO_TARGET_DIR="$HOME/squad-targets/e2e-tui"
export CARGO_BUILD_JOBS=8
cargo build -p squad-cli --features review-state --bin squad --example mock_openrouter
cargo test -p squad-cli --features review-state --test pty --no-run --message-format=json > /tmp/squad-tui-artifacts.jsonl
```

The compiler artifact with `target.name == "pty"` has the PTY harness's
`executable` path. Pass that prebuilt executable to reuse the existing chain,
keyboard, help and lifecycle assertions against the candidate:

```sh
scripts/e2e/run-tui.sh "$CARGO_TARGET_DIR/debug/squad" \
  --pty-harness /absolute/path/from/compiler/artifact \
  --output /tmp/squad-tui-release-new
```

The sole required positional argument is the candidate binary. The runner discovers a prebuilt harness beside it (`e2e-pty`) or in its Cargo build directory; `SQUAD_E2E_PTY_HARNESS` and `--pty-harness` select an explicit helper. Its companion
fixture must be at `examples/mock_openrouter` beside it. Without an available compatible harness,
existing PTY-only contracts are explicitly NOT_RUN and the release check fails.
The harness must be built from this branch: `SQUAD_E2E_BINARY` selects the supplied
candidate instead of the binary baked into Cargo's test executable.

`--fast` runs tournament at 80x24, navigation, every theme, and NO_COLOR. It exits
according to the selected smoke journeys, while retaining GAP/NOT_RUN entries
for the remaining release surface. `--modes` narrows the mode matrix for diagnosis.
Full mode runs cover both 80x24 and 120x36; they use two independent PTYs by
default (`--workers 1` serializes them). Fixture endpoints, HOME, config, results,
SQLite stores, tmux sockets and cast recordings are private to each case.
All process cleanup is restricted to that case's owned resources.

The driver uses the review kit's state channel, fixture provider, PTY capture,
and recorder. It adds assertions on actual saved reports, explicitly chosen save
paths, exports, reader End/Home clamping, resume, and SQLite integrity/events.
Source strings are used only for rendered assertions and human-pause controls;
structural state IDs establish readiness. Screen text, state journals, casts,
request metadata and proof JSON remain in the chosen output directory. Never
commit its private synthetic settings or database folders.

`results.json` records the candidate/fixture/driver/inventory hashes, source
revision, each journey's duration and every stable feature ID. A feature is PASS
only if its mapped journeys executed successfully. Missing mappings are GAP;
omitted executions are NOT_RUN. Known missing session actions TUI-001 and TUI-002
retain assertions as XFAIL and fail the release check. Unexpected passes also
fail so that defect annotations must be reviewed.

The release launch budget is 19 minutes; individual waits have deadlines. This
is a launch budget, not a promise to terminate an in-flight case at 19 minutes.
The measured duration and any overrun belong in the release report.

`features-tui.md` is generated from code registries, contextual help hints,
commands, themes and recovery actions. The source lock additionally covers all
TUI Rust modules, catching newly added files and handler changes. Regeneration
requires reviewing the table; it does not turn GAP into evidence:

```sh
python3 scripts/e2e/tui_inventory.py --write
cargo test -p squad-tui --test e2e_inventory
```

After verification remove only `$HOME/squad-targets/e2e-tui`. Keep the small final
report in Git and the bulky run evidence outside Git.
