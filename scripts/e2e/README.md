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
runners. It captures SHA-256, `--version` and source commit once, makes a private executable
copy, and forwards that copy as `SQUAD_BIN`, the compatibility `SQUAD_E2E_BINARY`,
and the positional argument. It verifies the original and copy at case boundaries;
a changed hash invalidates the run. Reports retain the originally selected path.
For older artifacts without an embedded commit, supply the full release commit
with `SQUAD_SOURCE_COMMIT`; its provenance is recorded as caller-supplied. TUI uses `run-tui.sh`; MCP/data
uses `run-mcp-data.sh` or `run-mcp.sh`. Alternative owner paths can be supplied
with `SQUAD_E2E_TUI_RUNNER` and `SQUAD_E2E_MCP_DATA_RUNNER`. Each owner receives
`SQUAD_E2E_RESULTS`; JSON paths printed as `JSON: PATH` or `JSON results: PATH`
are also collected. Owner feature records and logs remain attached to the
aggregate JSON. Package fetches are disabled with `UV_OFFLINE=1`.

`--areas cli` explicitly selects only the command-line half; the other rows stay
DELEGATED with their owner evidence and the aggregate exits nonzero.
`--areas tui,mcp-data` is also available for diagnostics. Only the full required
registry, every supported row PASS exactly once, can return final acceptance.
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
with channel sizes/hashes, test results and the registry captured by the run.
Earlier runs remain in the archive; focused reruns replace only their named test
and must have the same candidate and verdict-input contract. The collector
refuses stale or missing manifests and mappings absent from the recorded run.

UI-only preference flags (`--theme`, `--expert`, `--guided`) and the effects,
banner and tips settings belong to the TUI owner. CLI cases exercise their
syntax and validation; visual behavior is linked to the sibling evidence.
The fullscreen startup itself is also TUI-owned; its refusal without a TTY and
the plain-mode handoff are separately proven by the CLI process suite.

Owner acceptance contract
-------------------------

Each owner receives `SQUAD_E2E_MANIFEST` (the frozen verdict-input manifest),
`SQUAD_E2E_IDENTITY` (the captured identity JSON),
`SQUAD_E2E_REQUIRED_REGISTRY` (its exact canonical master rows), and
`SQUAD_E2E_RESULTS` (its output path). Its report must include the supplied `manifest`, `identity`,
`runValid: true`, and every required ID exactly once in `masterFeatures` or
`features`. Missing, duplicate, extra, delegated, GAP and XFAIL rows cannot
produce final acceptance. A report for another candidate hash is rejected.

Every PASS row must name a PASS `test` with executed `commands` recording
`binarySha256` and `exit`, or name `journeys` whose PASS records include that
hash and nonempty `observations`. A nonempty all-PASS list alone proves nothing.
An explicitly supplied fixture must be honored and attested as
`fixtureIdentity: {path: ABSOLUTE_PATH, sha256: HASH}`. An absent attestation
fails loudly, including when the TUI driver ignores an external fixture.
Unsupported Windows path variables are the only N/A exclusions.

Run `python3 scripts/e2e/test_runner.py` for seeded rejection checks covering
binary replacement, mixed hashes, incomplete registries, delegated rows, missing
observations, ignored fixtures, noisy quiet output, unsaved/deferred work,
missing bus events, incorrect JSON errors, doctor mappings and palette origins.

Verdict-input manifest
----------------------

Before executing cases, the run saves and embeds a SHA-256 manifest containing
the entire driver package (including `observations.py`, the collector and this
README), the exact feature registry, coverage mapping and platform exclusions.
It also pins the Rust sources read by inventory derivation, fixture source/data,
the executed fixture binary, and any external owner runner overrides. The
candidate hash and captured version are part of the same contract. Direct CLI
runs write `RESULT.json.manifest.json`; the aggregate writes a manifest beside
its owner results and shares it with every child. Local imports read source
rather than a shared bytecode cache.

The run checks these inputs again before publishing results and invalidates PASS
observations on a change. Collection requires every pinned file and fixture to
match, and uses only the registry and feature-to-case mapping stored in that
manifest. A new feature cannot borrow an older case result. Keep fixture/runner
files available until collection has finished. Outputs should be outside the
driver package. Reports from before manifests were introduced are historical
and cannot be recollected as current evidence.

`provenance.driverCheckout.statusPorcelainEmpty` records whether the test
checkout was clean at capture time. The process runner never builds a candidate:
`candidateBuild.performedByRunner` is false and `sourceCleanliness` is explicitly
not attested. An installed release binary is identified by hash and version
only; its embedded commit does not prove it was built from clean sources. An
external build/gate must record its own pre-build `git status --porcelain`
cleanliness if it needs that additional provenance.

The two added seeded checks weaken an assertion in a copied `observations.py`
after recording, and add a new registry feature mapped to an already passing
case. Both collectors must reject the run and write no accepted result.

## Session listing output contract

`squad sessions --json` returns a versioned `sessions` record on stdout and no
human text on stderr. A damaged session remains listed with `damaged: true`, its
`storePath`, and a `diagnostic` containing its ID, the failure, and labelled
Restore (recommended) and Start fresh choices. Healthy rows omit `diagnostic`.
Listing succeeds with exit 0 even when an individual store is damaged; command
failures retain the documented error exit codes. Human listing retains stderr
recovery instructions; `--quiet` suppresses them.

The CLI harness resolves temporary roots and executable paths before comparing
filesystem locations, including macOS `/var` and `/private/var` aliases. Binary
content is still pinned and checked by SHA-256.

Completion tests always require bash, zsh, and fish. PowerShell and Elvish rows
require generation when the candidate advertises them; otherwise they require
exit 2, supported-shell guidance, and help. The reconciled base advertises and
generates all five, while the verifier's older candidate promised only three.
The optional rows remain in the inventory and are executed in either case.

Deletion never reclaims an existing `.deleted` receipt, including a recognizable
pending reservation from an interrupted operation. A live session whose receipt
cannot be reserved refuses with exit 5 and labelled Keep data (recommended) and
Recover choices. An already retired session retains SESSION_NOT_FOUND exit 4. New reservations use
exclusive creation before any conversation data is scrubbed. Cleanup may remove
only the current failed operation's own uncommitted reservation.


## CLI consumer assertions

The selected semantic cases use an owned loopback recording proxy in front of
our offline provider. It records request bodies and response status, never
headers. Tests check actual quote context, tournament token limits, reasoning
budgets, prompt settings, judge selection, ping requests, catalog fetches and
paid-proof accounting. Verbose JSON delivers usage records in event sequence;
ordinary JSON defers them until other events have been printed. Quota cases
inject a real provider 429 after a successful saved reply and check exit 7,
resume guidance and all text/JSON/quiet combinations.

`prove_semantics.py --fixture PATH --output DIRECTORY` temporarily ignores each
covered input in committed CLI source, builds that mutant, and requires its
consumer assertion to fail. It restores exact source bytes in `finally` and
rebuilds the healthy binary. Do not run other builds or edit those source files
during this campaign. Backups remain under the owned Cargo target while it
runs. The campaign checks CI activity before every Cargo invocation and uses
`nice -n 15`; CI always takes priority. Mutation evidence includes the patch,
source hashes, assertion failure and restored-source verification. These
mutations must never be committed.


The 1.0 completion gate pins Bash, Zsh, Fish, PowerShell and Elvish from the
frozen release reference (`97b1a2184:docs/cli.md`, `squad completions`). Each must
be advertised and generate a nonempty script with the session lifecycle commands,
exit 0 and empty stderr. Candidate help cannot select a smaller required set.
A future additional shell needs an explicit contract decision and its own
inventory value row. Packaged Bash/Zsh/Fish assets are a separate distribution
subset. Historical three-shell candidates fail this current-release gate; they
are not given a candidate-selected compatibility exemption.


The CLI crate's release integration tests invoke Cargo internally. Local runners
that must yield to a shared CI worker can set `SQUAD_TEST_CARGO` to a wrapper
executable that checks CI activity, waits when necessary, then executes the real
Cargo at low priority. The wrapper must keep stdout clean for `cargo metadata`.
This test-only override covers every nested Cargo invocation in `tests/release.rs`;
without it, those tests use Cargo's normal `CARGO` value. Cargo itself replaces
`CARGO` in test processes, so configuring that variable alone is insufficient.
