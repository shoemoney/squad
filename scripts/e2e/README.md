# Offline binary release gate

Use an installed artifact without building or replacing it:

```bash
SQUAD_BIN=/absolute/path/to/installed/squad \
SQUAD_E2E_FIXTURE=/absolute/path/to/mock_openrouter \
SQUAD_E2E_RESULTS=/tmp/squad-e2e-results.json \
  scripts/e2e/run-all.sh
```

The positional `scripts/e2e/run-all.sh BINARY` interface also works. Conflicting
positional and environment candidates fail usage; the runner never falls back
to a development candidate. `suite.py` accepts the same `SQUAD_BIN` interface.

By default the aggregate runner executes the CLI suite and attempts both owner
runners. It forwards the exact selected path as `SQUAD_BIN`, the compatibility
`SQUAD_E2E_BINARY`, and the positional argument. TUI uses `run-tui.sh`; MCP/data
uses `run-mcp-data.sh` or `run-mcp.sh`. Alternative owner paths can be supplied
with `SQUAD_E2E_TUI_RUNNER` and `SQUAD_E2E_MCP_DATA_RUNNER`. Each owner receives
`SQUAD_E2E_RESULTS`; JSON paths printed as `JSON: PATH` or `JSON results: PATH`
are also collected. Owner feature records and logs remain attached to the
aggregate JSON. Package fetches are disabled with `UV_OFFLINE=1`.

`--areas cli` explicitly selects only the command-line half; the other rows stay
DELEGATED with their owner evidence. `--areas tui,mcp-data` is also available.
An omitted helper or unavailable dev-only hook is never silently skipped: its
rows say **NEEDS_DEV_BUILD**, include a reason and count, and make the runner fail.
Missing owner drivers or prerequisites are reported the same way. An owner
assertion failure remains FAIL. No owner PASS is invented for an absent result.

Python 3.8+ and Bash 3.2 or newer are required. The wrapper uses no `xz`, `gawk`,
`gsed`, external `timeout`, `sha256sum`, `readlink -f`, or GNU `dirname --`.
Python's standard library handles hashing, path resolution, process timeouts and
result aggregation. The TUI/MCP owners document their own optional driver
prerequisites in [the TUI inventory](../../docs/e2e/features-tui.md) and
[the MCP/data inventory](../../docs/e2e/features-mcp-data.md).

Build only the offline provider helper if it is not already available:

```bash
export CARGO_TARGET_DIR="$HOME/squad-targets/e2e-cli"
export CARGO_BUILD_JOBS=4
cargo build -p squad-cli --example mock_openrouter
SQUAD_BIN=/absolute/path/to/installed/squad \
SQUAD_E2E_FIXTURE="$CARGO_TARGET_DIR/debug/examples/mock_openrouter" \
  scripts/e2e/run-all.sh --areas cli
```

Without a fixture, provider-free CLI cases still run and every remaining case
and mapped row explicitly reports NEEDS_DEV_BUILD. The runner does not invoke
Cargo. A supplied helper can be built separately from the candidate.

Every provider case starts its own owned loopback provider, clears inherited
environment, sets synthetic credentials, and uses a temporary HOME, working
directory and data directory. Unexpected external HTTP uses a closed loopback
proxy. Fixture exports are parsed as data, never evaluated by a shell. Only
owned child processes receive signals. Temporary state and provider processes
are cleaned on success, failure and timeout. No real model calls or credential
files are used.

The suite asserts actual process status and output channels, parses versioned
JSON, and reads SQLite and exported files after process exit. Mode cases require
terminal success, no hidden failed work, private Markdown exports, and real human
continuations for paused modes. The dedicated fallback case requires the two
failed original judge attempts and a successful replacement model.

The final table lists every stable feature ID, status and owner, plus owner
feature tables where available. GAP, FAIL, NOT_RUN, XFAIL and NEEDS_DEV_BUILD
make a requested release run fail. DELEGATED is explicit owner evidence, not a
passing CLI test. NOT_APPLICABLE is limited to `APPDATA` and `LOCALAPPDATA`:
Windows is unsupported and those variables only select Windows paths.
The JSON preserves all process arguments, output, status, feature results and
owner logs. Timeouts retain partial stdout/stderr and their timeout budget.

The public installed `v0.9.0-beta.1` proof is in
[installed-beta.md](../../docs/e2e/installed-beta.md). It lists all beta failures
against current contracts rather than suppressing failures for an old version.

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
