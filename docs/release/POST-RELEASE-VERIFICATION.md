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

Use the already-running Docker daemon on a native x86_64 Linux host. Each
invocation below creates a new named `squad-prv-*` container using only the
default bridge. The verifier never starts a daemon or changes networks. It
installs distro tooling, uses a non-root product user, and removes the container.
Source worktrees use a child-only `022` checkout umask so executable-bit source
fingerprints match the reviewed helper receipts. Product homes and reports keep
private permissions. Only the verifier source directory and explicitly selected helper files are
mounted read-only; the report is the sole writable host mount. Report files
are returned to the invoking host UID/GID. No caller keys or `.env` files are
passed to the container.

Prepare the reviewed Linux test helpers first. The beta rehearsal used these
exact commands (the helper build uses `CARGO_BUILD_JOBS=6`, equivalent to `-j 6`):

```bash
git fetch origin test/v1.0.0-e2e-inventory-cli test/v1.0.0-e2e-tui test/v1.0.0-e2e-mcp-data
mkdir -p .release-tools
git worktree add --detach .release-tools/linux-helper-source origin/test/v1.0.0-e2e-mcp-data
# Check the one-minute load before each build; wait if above 24.
uptime
CARGO_TARGET_DIR="$PWD/.release-tools/linux-target" CARGO_BUILD_JOBS=6 \
  python3 .release-tools/linux-helper-source/scripts/e2e/prepare-mcp-data.py

git worktree add --detach .release-tools/linux-tui-source origin/test/v1.0.0-e2e-tui
uptime
CARGO_TARGET_DIR="$PWD/.release-tools/linux-target" cargo test --locked -j 6 \
  --manifest-path .release-tools/linux-tui-source/Cargo.toml \
  -p squad-cli --test pty --no-run --message-format=json > .release-tools/linux-pty-build.log
```

The helper source checkout must retain all Git executable bits. With a
restrictive caller umask, run each helper `git worktree add` in a
`(umask 022; git worktree add ...)` subshell before building. The MCP owner’s
fingerprint includes executable permission bits; a different checkout mode
invalidates its receipt even at the same source commit.

Select the **compiler-reported executable**, never a timestamp-based glob. The
rehearsal selected `debug/deps/pty-e4de281e72268611` from that JSON output. The
admission loads were 15.40 and 19.388; no build ran above the limit. Cargo
reported 84 seconds for the fixture, 8.91 seconds for the MCP test helper, and
96 seconds for the PTY helper. The release candidate was never built or
substituted. Cargo also compiles a development CLI as a test dependency; that
executable is not selected or installed.

For release day, build these helpers from the exact release tag containing the
merged runners, rather than beta owner branches. MCP's receipt must match the
suite source fingerprint and helper source commit. If those branches move,
rebuild their helpers before using the newer suite checkout. The verifier
fetches source refs on every invocation and records their exact SHAs.

```bash
export SQUAD_VERIFY_FIXTURE="$PWD/.release-tools/linux-target/debug/examples/mock_openrouter"
export SQUAD_VERIFY_TOOLS_MANIFEST="$PWD/.release-tools/linux-target/debug/squad-e2e-tools.json"
export SQUAD_VERIFY_MCP_TESTS="$PWD/.release-tools/linux-target/debug/squad-mcp-companion"
export SQUAD_VERIFY_PTY_HARNESS="$PWD/.release-tools/linux-target/debug/deps/pty-e4de281e72268611"
```

The verifier also downloads the immutable published v0.8.0 migration fixture
when the MCP owner provides `fetch-v080.py`. It prepopulates a private cache
with the archive and checksum, then runs that unmodified checker, including its
reviewed hardcoded checksum and version check. No `gh` login is needed. The
receipt and both hashes are recorded separately from the beta candidate;
fixture preparation failure remains red and does not skip unrelated MCP rows.

These are the exact completed beta matrix commands (each needs an empty report
directory). All use the public installer or independently checksum-verified
published archive, not a development executable:

```bash
/bin/bash scripts/release/verify-release.sh v0.9.0-beta.1 --linux --image ubuntu:24.04 --method installer --report .release-evidence/linux-rechecked-ubuntu-installer
/bin/bash scripts/release/verify-release.sh v0.9.0-beta.1 --linux --image ubuntu:24.04 --method archive --report .release-evidence/linux-rechecked-ubuntu-archive
/bin/bash scripts/release/verify-release.sh v0.9.0-beta.1 --linux --image debian:stable-slim --method installer --report .release-evidence/linux-rechecked-debian-installer
/bin/bash scripts/release/verify-release.sh v0.9.0-beta.1 --linux --image debian:stable-slim --method archive --report .release-evidence/linux-rechecked-debian-archive
/bin/bash scripts/release/verify-release.sh v0.9.0-beta.1 --linux --image fedora:latest --method installer --report .release-evidence/linux-rechecked-fedora-installer
/bin/bash scripts/release/verify-release.sh v0.9.0-beta.1 --linux --image fedora:latest --method archive --report .release-evidence/linux-rechecked-fedora-archive
```

| Image | Method | Wall seconds | Process exit |
| --- | --- | --- | --- |
| ubuntu:24.04 | installer | 2176.514 | 1 |
| ubuntu:24.04 | archive | 2168.246 | 1 |
| debian:stable-slim | installer | 2220.048 | 1 |
| debian:stable-slim | archive | 2200.608 | 1 |
| fedora:latest | installer | 2023.913 | 1 |
| fedora:latest | archive | 2114.253 | 1 |

Measured on 2026-12-03; wall time includes clean-image tooling setup, source
checkout, smoke checks, suites, uninstall and report copy. Runs overlap on a
shared host, so these are rehearsal durations rather than performance rankings.

For `v1.0.0` release-day acceptance, use the same six commands with tag `v1.0.0`
and new `.release-evidence/1.0.0-<image>-<method>` report directories. Never
reuse a nonempty directory. See the [Linux rehearsal report](../reports/post-release-verification-2026-12-03/LINUX-REPORT.md)
for all rows, exact image digests, source revisions, seeded failure proofs,
runner-owner requests and cleanup receipts. Beta failures are not waived.

After the last run, remove only the owned helper source worktrees and target:

```bash
git worktree remove --force .release-tools/linux-helper-source
git worktree remove --force .release-tools/linux-tui-source
rm -rf .release-tools/linux-target
```

A released Linux binary cannot prove candidate-only `SQUAD_REVIEW_STATE`
journeys, a development feature configuration, or the full Rust unit/integration
suite against a development candidate. MCP rows `mcp-material-directory-swap`
and `mcp-output-task-error` additionally require the compiled `e2e-hooks`
markers (`SQUAD_E2E_RACE_BARRIER` and `SQUAD_E2E_TASK_PENDING`). Keep each
such row explicit and obtain separate Linux development-build evidence. The
current MCP clock proof is Darwin-only even with that feature: its owner must
provide a Linux monotonic-clock adapter while preserving the production
30-minute advertised TTL. Generic cargo-build hints do not become green
verification-tool skips; the verifier retains these MCP classifications as
unverified support rows until that evidence contract is supplied. A compiled mock provider, MCP
companion or PTY helper supplies test support; it does not replace the installed
candidate or prove new candidate behavior. Missing helpers, GAPs, omitted rows,
XFAIL and nonzero runner exits remain failures. The beta's missing embedded
commit/build metadata is not retroactively proven by associating its checksum
and version with a fetched Git tag; the report distinguishes that association
from embedded or reproducible-build provenance.

Ubuntu 24.04, Debian stable and Fedora latest test their recorded userlands on
the host kernel. They do not prove the glibc 2.35 minimum (also test Ubuntu
22.04), distro-specific kernels, a desktop display server, or macOS behavior.
The PTY smoke uses its own controlling terminal; Docker `-t` is unnecessary.
`LANG=C` and the product factory PATH are deliberate. Kernel network isolation
from all outbound traffic is not claimed; fixtures use loopback and unexpected
HTTP requests are directed at a closed loopback proxy.

Native Linux automatically chooses Ubuntu 24.04 if Docker works and `--keep`
and `--live` are absent. `--image` chooses one of the three supported images.
`--linux` requires Docker and fails red if it is unavailable. Native `--keep`
retains the sandbox after uninstall; `--linux --keep` is refused. Do not use
`--live` for this matrix. An amd64 run from an arm64 Mac is an emulation check,
not native Linux signal/timing acceptance.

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
