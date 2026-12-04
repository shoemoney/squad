# Second review follow-up

Historical record: prompt fallback and disclosure gaps below are superseded by `free-quality-mitigations-third-followup.md`.

Crosscheck admissions now retain their effective pack in the private map. The runtime reads that pack rather than current template files. Sessions from release 0dd4b95f that predate this map select the byte-for-byte release normalization template. No old event, work reference or provenance is rewritten. Historical custom overrides that were never stored cannot be recovered if their original files have been lost; the fallback covers the release defaults. Runtime inputs still use the session configuration; this fix preserves template source, not arbitrary later configuration changes.

Tune report JSON includes `gradeSource: "model"`. Legacy reports default to the same known grading path when deserialized; report exports and JSON event presentation also disclose it. No grade or winner changes.

Forecast revision bodies remain unchanged. New accepted events store application warnings separately in `data.warnings`. Legacy event presentation computes the same disclosure without mutating saved events. The warning is about wording, not support, correctness or access to another model's answer. No rejection, repair request or probability change follows from it.

The detector skips paired straight/curly quotes and Markdown block quotes. It recognizes percentages and numeric forms near probability, chance or likelihood, including a number before the probability word. It cannot reliably resolve attribution outside quoted spans, nested or unbalanced quotations, all Markdown/code syntax, spelled-out numbers, every language or all possible probability expressions. Nearby counts can still look like estimates. Quoted model-owned estimates are skipped as well as quoted source numbers. Absence of a warning does not certify compliance or evidence quality.

Offline regression checks cover pending normalization restart message bytes, pack serialization, legacy Tune loading/JSON, numeric and quoted probability forms, and persisted warning annotations with unchanged accepted revision bodies and no extra attempts.

## Resumed verification

Code head tested: `c8955d1b4ebbb2a8f69106d05c8547192ba2c15d`.

All Cargo commands used `CARGO_TARGET_DIR=$HOME/squad-build-internal/mitigations` and `CARGO_BUILD_JOBS=8`. The full test command also used `RUST_TEST_THREADS=8`. No timeout multiplier or deadline was changed.

```sh
rtk cargo fmt --all --check
rtk cargo clippy --offline -p squad-protocol -p squad-store -p squad-agents -p squad-core -p squad-cli -p squad-tui --all-targets -- -D warnings
rtk cargo test --offline -p squad-agents -p squad-core -p squad-cli -p squad-tui -p squad-protocol -p squad-store --no-fail-fast
rtk proxy python3 scripts/e2e/tui_inventory.py --check
rtk proxy python3 scripts/e2e/inventory.py --check
rtk proxy python3 scripts/e2e/inventory_mcp_data.py --check
```

Formatting and Clippy passed. Cargo separately reported the existing redundant homepage metadata warning in the CLI manifest. Full tests passed: **4,892 passed, 15 ignored, 13 filtered out, 454 suites**. This includes CLI onramp, tool-server and terminal-session tests. No failing tests remain in this run; neither known TUI workflow timeout occurred. Inventory checks passed: 785 TUI rows (11 existing gaps), 837 CLI features and 483 mapped MCP/data rows.

The pending-normalization regression starts with the exact release template, saves allocated work, removes the new pack map to recreate the release store layout, and reopens with the changed current pack. It compares both provider messages byte-for-byte and checks that no replacement prompt map was written into the legacy session. This is a release-layout replay fixture, not a claim that an archived release executable generated the test database.
