# 📚 Offline command examples

The executable examples use the same `mock_openrouter` provider as the
[review kit](review-kit/README.md). The runner starts its own loopback fixture,
clears inherited configuration and credentials, loads `/dev/null` explicitly,
disables catalog updates and startup pings, and creates disposable data directories.
It never opens a GUI or runs a real model. Synthetic prices and keys belong to the
fixture. Its process and temporary directories are removed on exit.

```sh
export CARGO_TARGET_DIR="$HOME/squad-targets/cli-surface"
export CARGO_BUILD_JOBS=6
cargo build -p squad-cli --bin squad --example mock_openrouter
python3 scripts/test-cli-offline-examples.py \
  --binary "$CARGO_TARGET_DIR/debug/squad" \
  --provider "$CARGO_TARGET_DIR/debug/examples/mock_openrouter"
```

The script prints each exact command after checking its exit code. Run it without
`--scope` for the complete set; repeat `--scope NAME` to inspect selected exports.
It runs examples for the root help and version, modes, sessions, models, catalog,
catalog proof, doctor (including `--env`, `--online`, and `--setup-status`), themes,
MCP initialization, send, every export format, planning, all three completions,
and the manual. `setup` is checked for the documented noninteractive refusal
(exit 2); interactive setup belongs to the wizard's terminal tests.

Every saved-result export uses an ID read from its own fixture session. Grill
first creates a plan with `squad send '@member0 Build a database service'`, then
uses `squad send '@member0 $grill' --yes --json`. Question-first Grill requests a
human choice before a Grill run exists. Readback uses the unambiguous spec
`The service retains records for thirty days.` to avoid a human choice. Debug
pauses for a human observation: the runner requires exit 1 together with the
`contest.awaiting_human` record, then exports the saved investigation. This is an
expected pause, not a completed diagnosis.

## 🔧 Maintaining the command reference

Build the binary once, then compare each expandable help block in
[the CLI reference](cli.md) with `squad ... --help`. The existing
`scripts/generate-cli-reference.py --check` compares an unadorned generated page
byte-for-byte and currently rejects the navigable reference layout. Running the
generator without `--check` overwrites that navigation and also writes release
assets outside this page. Update the generator and its freshness check together
when maintaining the layout; do not silently discard the contents grid.

The committed CLI help snapshots separately cover every subcommand. Completion
and manual generation use `squad completions bash`, `squad completions zsh`,
`squad completions fish` and `squad man`; generation itself needs no provider.

## 🔁 Offline execution flow

```mermaid
flowchart LR
    A[Build binary and provider example] --> B[Start private loopback fixture]
    B --> C[Use isolated HOME and data directory]
    C --> D[Run commands and validate exits]
    D --> E[Read saved contest IDs and export]
    E --> F[Stop provider and remove temporary data]
```

| Check | Expected behavior |
| --- | --- |
| Help, modes, themes, completions, manual | No generation calls |
| Catalog proof | Synthetic fixture generations and accounting |
| Debug example | Exit 1 with `contest.awaiting_human`, then export saved investigation |
| Noninteractive setup | Exit 2 with terminal requirement |
| Mode exports | Use IDs obtained from the example's own session |

An idle `squad send '/stop' --json` returns exit 1 with `INVALID_ENVELOPE` and
`Unexpected local command response.` This is a command-handler issue, not a
fixture requirement. Session rename/delete examples in [the 1.0 reference](cli.md#session-management-10)
are checked against the unmerged feature branch's source and tests, not this runner.
