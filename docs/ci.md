# Automatic CI on project machines

Pushes to `main`, `release-*`, `integration-*`, and `integration/**` run
`.github/workflows/ci.yml`. It also runs for pull requests and manual dispatch.
Version tags run the Release workflow. Checks remain visible in GitHub; Rust
partition jobs include their `1/2` or `2/2` identity. There is no inbound webhook or public listener to configure:
the Actions runner connects outbound to GitHub.

## Routing

Repository variables select the workers for pushes and manual runs:

| Variable | Value |
|---|---|
| `CI_LINUX_RUNNER` | `["self-hosted","Linux","X64","squad-ci"]` |
| `CI_MACOS_RUNNER` | `["self-hosted","macOS","ARM64","squad-ci"]` |

The `ubuntu-latest` / `macos-latest` names describe compatibility legs; these
variables select their actual Rust workers. Installer, shellcheck and container
checks use standard hosted runners, freeing the self-hosted slots for Rust.
Deleting either variable returns that platform to hosted runners.

Both Linux and macOS run two independent native test partitions. Each runner
builds its own locked tree and generates the complete reference and both slice
inventories. There are no archive-builder or consumer jobs and no build-role
labels to configure. Existing shared `squad-ci` platform labels select the pool.

**All pull-request events use hosted runners**, including same-repository PRs.
Set the repository's fork contributor approval policy to
`all_external_contributors`. Review workflow changes before approving external
runs: a PR can modify its own workflow, including runner labels. Do not enable
`pull_request_target` to execute a contributor's checkout on these workers.

## Linux worker

Two persistent Linux runners each execute one job at a time. The original
`squad-ci-linux` runs in a Docker container with four CPUs, 16 GiB RAM, no extra
swap, and automatic restart. `squad-ci-linux-2` supplies the second independent
slot; both compile and execute their assigned native partition.
It starts a dedicated nested Docker daemon for the Debian/Fedora job containers.
The runner container requires privileged mode for this daemon. It has **no host
Docker socket, development home, credentials directory or published port**.
A job-start hook restores workspace ownership after installer containers change
it to their own user, before the next checkout.
It uses dedicated named volumes for registration state, work, Cargo, Rustup,
build outputs and its own Docker data. These are CI caches, not production data.

Build the runner image from `infra/ci/Dockerfile.linux`, using a reviewed pinned
`myoung34/github-runner:ubuntu-noble` digest. The deployed base is:

```text
myoung34/github-runner@sha256:332eb773befd8ae3ec7cf1370e31a3bf9b1e0b91c3f4aa70939e7fa078c234c1
```

On the selected Linux worker, with Docker installed and this repository checked
out, feed a short-lived repository registration token to the installer on stdin:

```bash
gh api -X POST repos/shoemoney/squad/actions/runners/registration-token --jq .token |
  ./scripts/install-ci-linux.sh myoung34/github-runner@sha256:332eb773befd8ae3ec7cf1370e31a3bf9b1e0b91c3f4aa70939e7fa078c234c1
```

The installer temporarily holds the registration token in a private env file,
removes that file on exit, and removes configuration variables from the runner's
job environment. It does not require or retain a personal access token. An
existing container causes installation to stop rather than replacing a busy job.

Status and logs, on that worker:

```bash
docker ps --filter name=squad-ci-linux
docker logs --tail 100 squad-ci-linux
docker exec -u runner squad-ci-linux docker info
```

Stop it with `docker stop squad-ci-linux`. Start it with
`docker start squad-ci-linux`; saved registration is reused. Remove the GitHub
runner registration separately when retiring it. Do not remove its cache volumes
while it is running, and do not prune the host's shared Docker data.

## ARM Mac worker

The original runner, `squad-ci-macos`, runs as hidden user `squad-ci`, with its own private
home at `/Users/squad-ci`, no password login, and no administrator membership.
It uses Homebrew's existing tools and the installed Xcode command-line tools.
Install those prerequisites as the administrator before registering the worker;
the CI account must not need administrator access to run `setup.sh --no-build`.
Cargo/Rustup and build caches belong to the CI account. The second Mac runner
provides another independent native partition slot. Cargo uses four workers on
self-hosted Macs; Nextest uses three processes with serial inner harnesses.

Download the official macOS ARM64 runner archive and its SHA256 from GitHub's
`repos/shoemoney/squad/actions/runners/downloads` API. Supply the local archive
path and published checksum to the installer, with a registration token on stdin:

```bash
gh api -X POST repos/shoemoney/squad/actions/runners/registration-token --jq .token |
  sudo -n ./scripts/install-ci-macos.sh /path/to/official-runner.tar.gz SHA256
```

The installer verifies the checksum before extraction and registers the runner
without putting the token in command arguments. It creates launch daemon
`ai.shoemoney.squad-ci`, which starts at boot and restarts after an unexpected
exit. The service runs at reduced scheduling priority. Installers refuse to
replace an existing registration or service.

Status and logs, on the Mac:

```bash
sudo launchctl print system/ai.shoemoney.squad-ci
sudo tail -100 /Users/squad-ci/logs/runner.log
sudo tail -100 /Users/squad-ci/logs/runner.err
```

Stop it with `sudo launchctl bootout system/ai.shoemoney.squad-ci`; start it with
`sudo launchctl bootstrap system /Library/LaunchDaemons/ai.shoemoney.squad-ci.plist`.

## What a new runner needs

Nothing installed by hand. `setup.sh --yes --no-build` installs the pinned Rust
toolchain only (it skips cargo-nextest and cargo-insta unless `--dev-tools` is
given), and the `rust` job then runs `scripts/ci-ensure-nextest.sh`, which
downloads the pinned cargo-nextest (0.9.152, override with `NEXTEST_VERSION`)
into `$CARGO_HOME/bin`, or compiles it if the download fails. A runner that
already has that version skips the install. Tests use the `insta` library, so
cargo-insta is not needed in CI. The build and Cargo folders must be writable
by the runner user (uid 1001 in our Linux image).

## Checks and credentials

All Rust checks use `rust-toolchain.toml` and the committed lockfile: formatting,
Clippy with warnings denied, Nextest (which builds and runs unit/integration
tests once), and separate documentation tests. Installer fixtures, shellcheck
and full Debian/Fedora installs also run.
The workflow defaults to four Cargo workers (two for hosted PRs). Self-hosted
Linux normal runs use six workers on the original runner and eight on runner2;
baseline runs retain four. Installer subprocesses inherit the job settings.
`RUST_TEST_THREADS=1` keeps inner Rust harnesses serial. Nextest runs two
`count:k/2` partitions per OS without retries. macOS uses three test processes;
Linux partitions use four on `squad-ci-linux-2`, three on the original runner,
and two on hosted fallback workers. The `cli-lifecycle` group reserves every
process slot for PTY, release, onramp and session-index fixtures. The latter
already launches eight cold workers internally; its five-second product lock
budget and concurrent-launch assertions remain unchanged.

Each native partition builds from its own checkout and persistent target folder.
There is no shared test archive or prebuilt release producer. Release fixtures
retain their normal locked Cargo build fallback in private owned snapshots.

CI saves unpartitioned/partition inventories and actual execution logs to prove
that partitioning neither loses nor duplicates tests. The `baseline` dispatch
input uses the original serial/native scheduler for comparison. See
[CI speed evidence](reports/v1.0.0-ci-speed.md) for measurements and proof status.
Jobs on each runner execute sequentially; newer pushes cancel older non-main,
non-tag runs of the same branch.

All lint jobs use ShellCheck **0.12.0**, installed or copied job-locally by
`scripts/ci-ensure-shellcheck.sh` with verified platform checksums and an actual
version check. Each current-step invocation uses its returned absolute path;
`GITHUB_PATH` exposes the same tool to later steps. Host package-manager versions
do not select CI lint behavior.

`baseline=true` runs one unpartitioned native Rust job per OS with the original
serial settings and auxiliary routing. Use `ci-collect-speed.py` for current
runs and `--legacy-baseline` for older workflows with unpartitioned `rust (OS)`
job names. Compare actual executed identities as well as summary counts.

CI uses loopback model fixtures and an empty API key. Container installer checks
use a dummy key. No live OpenRouter key or real `.env` belongs on either worker.
Registration tokens must never be printed, committed or passed on command lines.
Keep runner credential files private; do not include them in support archives.

## Linux fixture storage

`ci-nextest-with-tmpfs.sh` gives each Linux partition a private, executable 4 GiB
tmpfs for `TMPDIR` during Nextest only. Cargo targets, release
artifacts and macOS fixture storage stay on disk. The tests retain their WAL,
locking, disk-full and process crash/reopen assertions. Disk-full fixtures use
SQLite page limits, and no fixture claims to simulate host power loss.

The helper measures the same 100 FULL-sync SQLite commits on disk and tmpfs,
samples scratch usage and cgroup memory every 0.5 seconds, and saves those
measurements with test evidence. EXIT/INT/TERM handling detaches the task-owned
mount; an always cleanup step and the next partition also clean stale mounts
left by forced termination. Cleanup removes only empty mountpoint directories.

## Completion deadlines under load

Self-hosted Rust jobs run `scripts/ci-prune-target.sh` after
normal completion, including test failures. Cancelled builds defer this check
until the next pre-build guard, avoiding races with compiler teardown.
Rust also checks storage before building. The guard
retains warm artifacts until the Linux target exceeds200GiB (Mac60GiB) or available disk falls
below 60 GiB, then uses `cargo clean --offline`. Downloaded crates and toolchains
remain. Each guard logs target size and available disk; runner jobs stay serial
on each machine.

Tests share `squad-test-support` (a development dependency only). Set
`SQUAD_TEST_TIMEOUT_MULTIPLIER` to a positive integer to scale completion guards.
It defaults to **1**, and CI sets **10** on hosted pull-request runners and the shared self-hosted Linux runner, where tournament and MCP fixtures overran the 1x guards; malformed, zero, negative, non-Unicode and overflowing values
fail instead of silently disabling a deadline. Poll intervals, assertions,
provider timeout contracts, fixture delays and performance limits are unchanged.
Protected total caps, including the Enter-only8192-token chain45s cap, remain
unscaled. Completed conditions return immediately; a larger budget adds no delay after
work finishes. The release fixture also uses bounded kills as intentional crash
stimuli; those caller budgets scale, so its negative cases can take longer in CI.
`Deadline` bounds synchronous polling; `timeout` bounds asynchronous work;
`wait_until` also reports the last observed condition state. Async timeout errors
identify the waiting test/helper, budget, multiplier and pending-completion state;
contest helpers retain their detailed work/contest dumps.

Startup recovery PTYs use `ping-timeout-response`: the fixture returns HTTP 504
for one member while every other model answers normally. They retain the normal
product ping budget and assert all eight checks arrived and exactly seven passed.
The old one-second override raced healthy loopback traffic against scheduler
load, so it could replace the intended rejection with unrelated timeouts.
`ping-timeout` still holds its response for cancellation and timeout tests; a
paused-clock transport test separately checks the real one-second ping deadline
after the fixture has received the request.

Forced startup exit restores terminal modes before running storage cleanup.
The `startup_cleanup` regression blocks that cleanup until process exit and
requires the restore bytes, cooked input and conventional signal status. Storage
locks must not consume the independent exit path's restoration window.

The Rust job sets **10** only for non-PR Linux jobs routed via `CI_LINUX_RUNNER`.
Hosted PR jobs and macOS keep **1**. A 15s guard becomes 150s; the largest 90s guard
becomes 900s. This accommodates scheduler and SQLite delays on dev2 without
changing product deadlines. It cannot make OOM or unlimited overload reliable.

Nextest's `ci` profile defaults to **two** process slots for manual use;
the workflow gives macOS **three**, with Linux budgets as listed above. There are no retries, and the inner Rust harness
stays at **one**. It reports slow tests every 60s and terminates a
test after 20 periods (20 minutes). Previously only the default slow-test warning applied;
there was no configured nextest terminating timeout causing these failures.
The outer limit leaves room above the largest 900s guard and catches blocked
native calls or a task that cannot yield to its asynchronous timeout.

`cargo test --workspace` duplicated the unit/integration suite already run by
nextest, and also ran doctests before the separate doctest step. CI now runs
nextest once plus `cargo test --workspace --doc`. Nextest builds the binaries;
the separate full build step was redundant too. Clippy still checks all targets.

The historical `origin/todo/2026-11-28-ci-speed` branch proposed removing
duplicate gates and changing dependency optimization and fixture scheduling.
Those experiments were not adopted then. The v1.0 candidate above keeps the
existing optimization levels, assertions and deadlines, uses line-table debug
information, and disables dev/test incremental output to reduce linking time
and disk usage. Formatting, Clippy and doctests each run once per OS; only
Nextest is partitioned. Auxiliary installer and shell checks run on standard
hosted runners so they do not consume the self-hosted test slots.

See [the wait audit](ci-wait-audit.md) for individual guards, observation windows,
and contention evidence. To reproduce the stalled-contest diagnostic, run:

```bash
SQUAD_TEST_TIMEOUT_MULTIPLIER=1 cargo test --offline -p squad-core --test tune_workflows stalled_contest_deadline_diagnostic -- --nocapture
```

This test supervises a deliberately failing child with a real OneShot tune contest
that is never woken. It asserts the timeout text, multiplier and queued work state.
The parent's success means the child's expected failure was verified.
