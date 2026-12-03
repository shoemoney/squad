# Offline binary release gate

Build the development fixture once, then point the runner at any executable,
including an installed release artifact. The runner does not build or replace
that executable. Python 3 and the fixture are the only runner dependencies.

```bash
export CARGO_TARGET_DIR="$HOME/squad-targets/e2e-cli"
export CARGO_BUILD_JOBS=6
cargo build -p squad-cli --bin squad --example mock_openrouter
SQUAD_E2E_FIXTURE="$CARGO_TARGET_DIR/debug/examples/mock_openrouter" \
SQUAD_E2E_RESULTS=/tmp/squad-e2e-results.json \
  scripts/e2e/run-all.sh /absolute/path/to/squad
```

Every case starts its own owned loopback provider, clears inherited environment,
sets synthetic credentials, and uses a temporary HOME, working directory and
data directory. Unexpected external HTTP uses a closed loopback proxy. Fixture
exports are parsed as data, never evaluated by a shell. Only owned child
processes receive signals. Temporary state and provider processes are cleaned
on success and failure. No real model calls or credential files are used.

The suite asserts actual process status and output channels, parses versioned
JSON, and reads SQLite and exported files after process exit. Mode cases require
terminal success, no hidden failed work, private Markdown exports, and real human
continuations for paused modes. The dedicated fallback case requires the two
failed original judge attempts and a successful replacement model.

The final table lists each stable feature ID and PASS, FAIL, GAP, NOT_RUN,
NOT_APPLICABLE or DELEGATED. GAP makes the release gate fail. NOT_APPLICABLE is
limited to `APPDATA` and `LOCALAPPDATA`: Windows is not a supported platform,
so their Windows-only path selection is excluded with that reason. These rows
are not counted as passing tests. DELEGATED means evidence belongs to
[the TUI owner](../../docs/e2e/features-tui.md) or
[the MCP/data owner](../../docs/e2e/features-mcp-data.md); it is never counted as a
passing CLI test. The JSON file includes the binary path, case durations, every
process's arguments, stdout, stderr and status, and feature-level results.
Use `suite.py BINARY --fixture FIXTURE --case CASE --output PATH` for focused
repairs; NOT_RUN rows are not release evidence.

## Inventory maintenance

The inventory is derived from code, rather than help documentation:

- `e2e_inventory.rs` walks Clap's complete built command tree, including generated
  help/version arguments, short forms, aliases, nested commands and export scopes.
  It also walks the shared mode verb registry, slash vocabulary, mutable setting
  registry and contextual key-binding registry.
- `inventory.py` scans production Rust for configuration/environment names and
  direct environment reads, and derives palette entries from those same
  registries and the palette's explicit literals and help destinations. It also
  indexes MCP tool declarations, wire arguments and aliases for the sibling owner. Test modules and test support
  are excluded. Environment templates such as `SQUAD_MODEL_<NICK>` represent
  arbitrary configured member names; registry-generated room seeds are expanded.
- Explicit rows cover process exits, output contracts, files, resume, failover and
  doctor checks. `coverage.json` assigns a real process case to each CLI feature.
  A new source-derived feature has GAP until coverage is deliberately assigned.

After changing a surface, update the snapshot and table, and implement coverage:

```bash
E2E_UPDATE_INVENTORY=1 cargo test -p squad-cli --test e2e_inventory every_parser
python3 scripts/e2e/inventory.py
cargo test -p squad-cli --test e2e_inventory
```

Both stale-source guards run in `cargo test --workspace`. Committing a regenerated
table alone does not make its GAP rows pass the process release gate. Source
line numbers intentionally regenerate after formatting or integration merges.

Shell lint: `shellcheck scripts/e2e/run-all.sh` (validated with 0.12.0, including
SC2337). The wrapper works with Bash 3.2 as well as newer Bash.

`collect.py RESULT.json [FOCUSED.json ...] --output DIR` archives full runner
outputs in `cli-process-evidence.json.gz` and writes a compact `cli-results.json`
with channel sizes/hashes, test results and current inventory ownership. Earlier
runs remain in the archive; focused reruns replace only their named test in the
summary. GAPs still produce a failing collector exit status.

UI-only preference flags (`--theme`, `--expert`, `--guided`) and the effects,
banner and tips settings belong to the TUI owner. CLI cases exercise their
syntax and validation; visual behavior is linked to the sibling evidence.
The fullscreen startup itself is also TUI-owned; its refusal without a TTY and
the plain-mode handoff are separately proven by the CLI process suite.
