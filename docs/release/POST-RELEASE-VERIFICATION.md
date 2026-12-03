# Verify the published Squad release

Run this after publication and after merging the three E2E runners into the
release commit. The candidate always comes from GitHub's published archive;
the verifier never builds Squad. A green developer build is not a substitute.

## Verification tooling

Run from a writable Git checkout of `shoemoney/squad`. The controller needs
Python 3.9+, Git, curl, system tar, and Bash. The TUI harness additionally needs
`pyte==0.8.2` and `pillow==12.3.0`. Set up an isolated tooling environment:

```bash
python3 -m venv .release-tools
PIP_CACHE_DIR="$PWD/.release-tools/pip-cache" .release-tools/bin/pip install pyte==0.8.2 pillow==12.3.0
export PATH="$PWD/.release-tools/bin:$PATH"
```

The product and installer receive a fresh HOME, empty working directory and
`/usr/bin:/bin:/usr/sbin:/sbin`, with no caller credentials or configuration.
Python and Git are controller tooling, not added to the product's PATH.
Suite runners receive a Python shim so they can use the tooling environment;
the CLI runner itself explicitly restores the product's factory PATH.
No existing `.env` file is opened. Provider traffic is directed to loopback;
the no-key smoke environment also points external HTTP proxies at a closed
loopback port. This is process isolation, not a kernel network firewall.

The archives do not include the development `mock_openrouter` companion or
Rust MCP/PTY test executables. To run fixture-backed features, build **only
the fixture tooling**, outside the installed candidate. On this shared Mac:

```bash
CARGO_TARGET_DIR="$HOME/squad-targets/post-release" cargo build --locked -j 8 \
  -p squad-cli --example mock_openrouter
export SQUAD_VERIFY_FIXTURE="$HOME/squad-targets/post-release/debug/examples/mock_openrouter"
```

Use the reviewed suite source revision for that fixture. Its hash is recorded
in the report. The verifier copies it into its sandbox. Remove your owned
tooling target afterward. Without the companion, the CLI/MCP prerequisite
failure and every omitted inventory row remain explicit failures. The TUI
review-state journeys need a different **candidate** build and are explicitly
reported as `needs dev build`; the verifier never substitutes one.

## Release day: macOS Apple silicon

```bash
/bin/bash scripts/release/verify-release.sh v1.0.0 --method installer --report .release-evidence/1.0.0-macos-installer
/bin/bash scripts/release/verify-release.sh v1.0.0 --method archive --report .release-evidence/1.0.0-macos-archive
# Run after the 1.0.0 tap update has merged:
/bin/bash scripts/release/verify-release.sh v1.0.0 --method homebrew --report .release-evidence/1.0.0-macos-homebrew
```

The shell entrypoint works with Apple's Bash 3.2. Homebrew is bootstrapped into
an owned disposable prefix outside the OS temporary tree. Existing host taps,
Cellar, cache and installed Squad are untouched. This is a nondefault-prefix
Homebrew rehearsal; also validate the standard-prefix formula in a fresh VM
or user account before claiming standard-prefix installation acceptance.
The tap is not rewritten to match TAG: if it serves another version, the
installed-byte comparison or version check fails.

## Release day: Linux x86_64

Run on a supported glibc distribution (Ubuntu 22.04+, Debian 12+):

```bash
/bin/bash scripts/release/verify-release.sh v1.0.0 --method installer --report .release-evidence/1.0.0-linux-installer
/bin/bash scripts/release/verify-release.sh v1.0.0 --method archive --report .release-evidence/1.0.0-linux-archive
```

When Docker's daemon works, native Linux automatically uses a disposable
`linux/amd64` Ubuntu 24.04 container. The container installs only verification
tooling, copies the verifier, fetches suite sources independently, and mounts
only the report directory writable. It never forwards keys. On a native Linux
host, an explicitly supplied `SQUAD_VERIFY_FIXTURE` executable is mounted read-only
and copied as harness tooling; macOS executables are never passed to Linux.
Without a Linux fixture, missing companion tooling remains a reported prerequisite failure. Without
Docker, the command uses the host with a fresh HOME and factory PATH. The
report identifies the OS; `/.dockerenv` prevents recursive containers. `--keep`
and `--live` select native execution; `--linux --keep` is refused.

On this Mac Docker's daemon was unavailable. The coordinator's exact Linux
beta rehearsal command is:

```bash
/bin/bash scripts/release/verify-release.sh v0.9.0-beta.1 --method installer --report .release-evidence/beta-linux-installer
/bin/bash scripts/release/verify-release.sh v0.9.0-beta.1 --method archive --report .release-evidence/beta-linux-archive
```

For that beta rehearsal, build the Linux fixture from its owner branch first
(the beta source itself lacks the current traffic-observation fixture API):

```bash
git fetch origin test/v1.0.0-e2e-mcp-data
git worktree add --detach .release-tools/fixture-source origin/test/v1.0.0-e2e-mcp-data
CARGO_TARGET_DIR="$HOME/squad-targets/post-release" cargo build --locked -j 8 \
  --manifest-path .release-tools/fixture-source/Cargo.toml -p squad-cli --example mock_openrouter
export SQUAD_VERIFY_FIXTURE="$HOME/squad-targets/post-release/debug/examples/mock_openrouter"
# Run both beta commands above, then clean only these owned paths:
git worktree remove --force .release-tools/fixture-source
rm -rf "$HOME/squad-targets/post-release"
```

To explicitly request the container from a Mac with a working Docker daemon,
add `--linux`. An amd64 run on an arm64 host is an emulation smoke check; it
does not prove native scheduling, signal behavior, timing, or the glibc 2.35
floor (Ubuntu 24.04 has newer glibc). Native Linux acceptance is still needed.
The script never starts Docker or changes system settings.

## Reports and exit status

Each run needs a new empty report directory. `REPORT.md` is the human entrypoint;
`summary.json` has `schema_version: 1`, the exact tag/method/platform, independent
archive and candidate hashes, installed version, source SHAs, checks, and suites.
Each suite records status, counts by original row status, skipped count, failing
row IDs, development-only row IDs, and the original per-row details. Raw JSON,
install/uninstall transcripts and suite logs are retained. The standalone offline
smoke checks a completed tournament in SQLite and writes `offline-result.md`.

Only the requested beta rehearsal (`v0.9.0-beta.1`) and the stable tap rehearsal
(`v0.8.0`) use the three owner branches, each in its own detached worktree.
Every other tag uses three checkouts of **that tag**. Missing runners or tables
are failures; release day cannot silently use a newer developer test checkout.

- `PASS`: all inventoried supported rows and smoke checks pass.
- `PASS_WITH_DEV_LIMITATIONS`: every supported row passes, and the runner has
  explicitly classified candidate-only capabilities as `NEEDS_DEV_BUILD`.
  This is not full developer-suite acceptance.
- `FAIL`: installation, checksum, version, smoke, uninstall, a suite process,
  an assertion, XFAIL/XPASS, GAP, unknown status, or an omitted row failed.
  The process exits nonzero. Missing dependencies never become a green skip.

The installer removes its binary and promises to retain config/key/session
data. The verifier enumerates retained files and rejects files outside those
product locations. Archive installation removes its copied executable;
Homebrew runs `brew uninstall` and audits its Cellar, symlinks and installed
completions/manual. Homebrew bootstrap metadata is recorded and cleaned as
tooling. All disposable checkouts and sandboxes are removed afterward.
`--keep` retains the native sandbox after uninstall for investigation, but
still unregisters the suite worktrees. Never commit the sandbox or tooling.

## Failure decisions

| Failure | Release response |
| --- | --- |
| Checksum mismatch, wrong bytes/version, corrupt archive, unexpected network use, credential exposure, data loss | Stop acceptance; owner withdraws/yanks a demonstrably unsafe release and preserves sanitized evidence. Publish a new immutable version after repair. |
| Supported behavior assertion or crash; failed clean start/quit or uninstall residue | Reproduce the named row, fix it, publish a patch release, and rerun all methods/platforms. Never waive the whole suite because beta is old. |
| Tap behind requested TAG or formula installation failure | Stop tap acceptance; fix the tap with a reviewed update. Published installer/archive evidence remains independently useful. |
| Missing Python packages, fixture, companion test executable, unavailable Docker | Repair verification tooling or use the documented native Linux command, then rerun. This is unverified product coverage, not a product pass. |
| Explicit `NEEDS_DEV_BUILD` review hook | Document the capability limitation and obtain separate development-build evidence. Supported released-binary rows must still pass. |
| GAP, NOT_RUN, skipped row, or unexpected suite output | Ask that runner's owner for executable coverage/reporting. Release acceptance remains failed. |

Do not mutate or republish an existing tag. Follow the withdrawal/patch procedure
in [RELEASING.md](RELEASING.md). This verifier never tags, publishes or yanks.

## Optional real-provider check

`--live` is off by default and was **not rehearsed**. The caller supplies
`OPENROUTER_API_KEY` only through the process environment using their own secret
manager. Do not put a key in arguments, a file, or the report. The controller
passes that one environment entry to a fresh process without inspecting or
printing its value; all other inherited environment entries are excluded.
The child uses `--env-file /dev/null`, runs one `decide` mode with `openrouter/free`
for every member and judge, and discards all stdout/stderr. Only the exit code
is recorded. `--live --linux` is refused so Docker never receives a key.

```bash
# Only after securely exporting OPENROUTER_API_KEY yourself:
/bin/bash scripts/release/verify-release.sh v1.0.0 --method archive --live --report .release-evidence/1.0.0-live
```

## Verifier checks

```bash
/bin/bash scripts/test-verify-release.sh
shellcheck scripts/release/verify-release.sh scripts/test-verify-release.sh
```

The fast checks are network-free: bad arguments, explicit dev limitations,
missing/XFAIL rows failing closed, and Markdown/JSON report compatibility.
