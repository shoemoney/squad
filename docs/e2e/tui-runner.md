# Running the terminal release journeys

Builds are serialized. On wick use the dedicated target directory and eight Cargo jobs:

```sh
export CARGO_TARGET_DIR="$HOME/squad-targets/e2e-tui"
export CARGO_BUILD_JOBS=8
export CARGO_INCREMENTAL=0
cargo build -p squad-cli --features review-state --bin squad --example mock_openrouter
cargo test -p squad-cli --features review-state --test pty --no-run
scripts/e2e/run-tui.sh "$CARGO_TARGET_DIR/debug/squad" --fast
scripts/e2e/run-tui.sh "$CARGO_TARGET_DIR/debug/squad" --source-commit "$(git rev-parse HEAD)"
```

The fast CI subset runs tournament, shared controls, themes, monochrome rendering,
and explicitly marked slice smoke journeys at 80x24. It deliberately leaves other
rows NOT_RUN. The complete release check includes all mode and slice journeys at
80x24 and 120x36, plus the existing real-binary PTY contracts. Long journeys are
excluded from `--fast`; slice authors opt smoke journeys in with `fast=True`.

The fixture defaults to `examples/mock_openrouter` beside the candidate. Use
`--provider /absolute/path/to/mock_openrouter` or `SQUAD_E2E_PROVIDER` to select
another location. Use `--pty-harness /absolute/path/to/pty-test-executable` to
select a prebuilt PTY harness explicitly.
The existing Rust PTY harness receives `SQUAD_E2E_BINARY` so it launches that exact
candidate. A missing or incompatible harness explicitly fails its affected contracts and the full check.

Six independent owned sessions run concurrently by default; `--workers 1` through
`--workers 6` changes that limit. Each has a private tmux socket, loopback fixture,
HOME, model checks, results, and databases. Builds stay serialized. The release
runner refuses to start more work after 24 minutes; its measured total must stay
under 25 minutes. `--only` is diagnostic and cannot supply complete release proof.

Output includes a feature-id pass/fail table and `results.json`. `manifest.json`
records the supplied binary, fixture and PTY harness hashes, every suite source
hash, inventory hash, and caller-supplied candidate revision. Each journey retains
rendered frames, casts, key dispatches, state observations, and private artifacts.
These raw directories stay outside Git; the checked-in report contains sanitized
results and durable-store receipts.

PASS requires assertions to succeed. Named product-defect assertions are retained
as XFAIL; harness failures stay FAIL, and an unexpected pass is XPASS. FAIL, XFAIL,
XPASS, GAP and NOT_RUN all fail the complete release check. An expected failure is
never a green release result. A reference-only or unreachable source row stays GAP
with its reason until a real journey demonstrates it.

After the frozen full run, run the complete workspace gate without inherited
terminal/theme overrides. Remove only the dedicated build target when done.

## Testing an installed artifact

`SQUAD_BIN` overrides the positional candidate and must be an absolute path. It
never falls back to the development binary. Supply the prebuilt native PTY test
kit from this checkout (built on the same OS/architecture):

```sh
SQUAD_BIN=/absolute/path/to/installed/squad \
SQUAD_E2E_PTY_HARNESS=/absolute/path/to/pty-test-executable \
  scripts/e2e/run-tui.sh --output /tmp/squad-installed-proof
```

The fixture servers used by these Rust contracts are embedded in the test kit;
they bind loopback and use synthetic credentials. A missing kit explicitly fails
each affected contract. For an installed binary compiled with `review-state`,
also supply `SQUAD_E2E_PROVIDER=/absolute/path/to/mock_openrouter` (or `--provider`)
to enable the entire structured-state suite without relocating the candidate.

A published binary normally omits the development review channel. Every journey
that asserts that channel is reported as **NEEDS_DEV_BUILD / needs dev build**,
including its feature IDs and the aggregate count. The other PTY contracts still
execute against the installed artifact. The run cannot pass while any journey
needs a development build; omitted hooks never become successful tests. This is
a capability limitation distinct from a FAIL caused by an older release's
behavior. JSON records the exact installed binary hash/version, hook detection,
kit hash, all statuses and totals.

The runner and kit use Unix PTYs on macOS and Linux; no Terminal.app or macOS-only
clipboard integration is required. Build the test kit on each platform rather
than copying a macOS executable to Linux. `--fast` and `--only` remain explicitly
incomplete diagnostics in installed mode as well.
