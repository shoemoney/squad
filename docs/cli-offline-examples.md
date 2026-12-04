# Offline command examples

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
MCP initialization, send, every export format, planning, the three packaged completions,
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

To regenerate the command reference, release completions, and manual after a help
change:

```sh
python3 scripts/generate-cli-reference.py --binary "$CARGO_TARGET_DIR/debug/squad"
cargo test -p squad-cli --test cli_surface
```

The test checks the committed help snapshots, reference, and all four generated
release files. Bash and zsh syntax are checked on wick; fish syntax is checked
when fish is installed (fish is absent on wick). Generation is tested for all
three packaged shells regardless of which shells are installed. The command itself
also promises PowerShell and Elvish, as listed in the generated reference; the
release CLI gate requires all five to be advertised and generated. `dist-workspace.toml`
includes the generated files in both release archives; the Homebrew formula
installs them into its completion and man directories. The generator uses the
package version for the manual, so build timestamps and commits do not make the
committed asset stale on every build.

Out-of-territory observation: an idle `squad send '/stop' --json` currently returns
exit 1 with `INVALID_ENVELOPE` / `Unexpected local command response.` This audit
leaves the command execution handler unchanged. The README also needs a link to
the generated CLI reference and mention of `completions` and `man`; README edits
were excluded from this worker's territory.
