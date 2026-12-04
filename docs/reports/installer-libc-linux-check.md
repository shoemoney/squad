# Installer libc Linux check

**All requested installer/libc checks passed on Linux.** No installer, setup,
test, or install-guide source was changed. This verifies installer decisions and
local installation mechanics, with synthetic shell payloads rather than a
released Squad ELF executable.

Input: `origin/fix/v1.0.0-release-verifier-mac` at
`01c8fec93205231350de668d7b04d3c0970cc96f`.
Validation began in a detached worktree at that exact head. This report branch is
`test/v1.0.0-installer-libc-linux`, based on that head.

## Native Linux results

Host: **dev4, Linux x86_64**, native `ldd` first line:

```text
ldd (Ubuntu GLIBC 2.43-2ubuntu2.7) 2.43
```

`/lib/ld-musl-x86_64.so.1` **does not exist** on this box, including no dangling
symlink. The mixed-machine proof is the separate real Debian/musl-tools case below.

| Check | Result |
| --- | --- |
| `bash scripts/test-installer-unit.sh` | 93 passed, zero failed/skipped; also 3/3 recovery probes |
| `bash scripts/test-setup.sh` | Passed; repeats the 93 contracts/3 probes, plus 8/8 stock-machine and 15/15 demo tests, and setup shell contracts |
| ShellCheck 0.11.0, CI file selection | All 29 shell files passed, exit 0 |

ShellCheck used the unchanged CI command:

```bash
shellcheck install.sh setup.sh scripts/*.sh scripts/demo/*.sh scripts/ops/*.sh scripts/release/*.sh
```

Setup's package-manager, Cargo and rustup operations are test stubs. No actual
Cargo command or build was needed. Parent test runs unset NO_COLOR, COLORTERM,
SQUAD_THEME and COLORFGBG; fixture-specific environments remain unchanged.

The four named libc cases ran successfully in both entry points:

| Case suffix | Installer (`libc/…`) | Setup (`setup-libc/…`) |
| --- | --- | --- |
| `glibc-only` | PASS: installs | PASS: reaches mocked package manager |
| `musl-only` | PASS: plain refusal, no install/download | PASS: refuses before package manager |
| `glibc-with-stray-musl-loader` | PASS: installs | PASS: reaches mocked package manager |
| `neither-detectable` | PASS: cannot determine, labelled repair/cancel, no guess | PASS: same safe refusal |

The mixed unit fixture virtualizes the retired `/lib` glob. At this fixed head
that literal is absent, so its installer/setup source copy is byte-identical.
It proves PATH-probe selection; it does not itself put a loader in real `/lib`.
The unknown fixture supplies unrecognized `ldd` output. Setup admission success
reaches a mocked `apt-get` exit 42, not an actual toolchain installation.

## Real installer on this box

Executed the actual `install.sh` twice with a clean child environment, a
throwaway HOME and explicit throwaway prefix, first `--dry-run`, then using
`SQUAD_BASE_URL=file://…` and version `v99.88.77`. The latter archive contains a
clearly labelled synthetic shell executable and a genuine SHA-256 sidecar.
Both commands exited **0**. The dry run selected `x86_64-unknown-linux-gnu` and
changed/downloaded nothing. The local run verified the checksum, executed the
staged version probe and installed atomically into the temporary prefix.
The installed fixture reported `squad 99.88.77 (synthetic installer fixture)`.

Decision: successful PATH `ldd --version` identifies GNU/glibc 2.43, satisfying
the 2.35 minimum. No filesystem-loader inference was used. Real `~/.local/bin`
was neither selected nor on the child PATH. The temporary HOME/prefix were
removed. No published Squad version was downloaded or installed.

## Existing Docker daemon and distro coverage

Docker **was already running** before this check (29.1.3). Direct socket access
was denied; existing `sudo -n docker` access worked. No daemon was started,
reconfigured or restarted.

Reused the contract bootstrap from `test/v1.0.0-installer-linux-recheck` at
`127760600b93e9c00769228a5cbe7343d51157c1`,
`docs/reports/v1.0.0-installer-linux-recheck/evidence/contracts.sh`.
Its package bootstrap and assertion phase were split at `cat /etc/os-release`,
without changing assertions, to disconnect bridge networking before test execution.
Only the checked-out input and owned check files were mounted read-only. Each
container had two CPUs/2 GiB; at most two ran concurrently. Image identities and
all commands/output are recorded in the evidence directory.

| Image | Result |
| --- | --- |
| `debian:stable-slim` | 93/93 contracts + 3/3 recovery; native local install exit 0 |
| `ubuntu:22.04` | 93/93 contracts + 3/3 recovery; native local install exit 0 |
| `ubuntu:24.04` | 93/93 contracts + 3/3 recovery; native local install exit 0 |
| `fedora:latest` | 93/93 contracts + 3/3 recovery; native local install exit 0 |
| `rockylinux:10` | 93/93 contracts + 3/3 recovery; native local install exit 0 |
| `opensuse/tumbleweed:latest` | 93/93 contracts + 3/3 recovery; native local install exit 0 |
| `archlinux:latest` | 93/93 contracts + 3/3 recovery; native local install exit 0 |
| `debian:12` | 93/93 contracts + 3/3 recovery; native local install exit 0 |
| `alpine:latest` | plain musl refusal, exit 1 |

This is **9/9 matrix rows**: eight glibc images execute **744 installer-contract
cases plus 24 recovery probes**, while Alpine verifies actual musl refusal.
Additionally, each of the eight glibc images ran a fresh unprivileged real
`install.sh` local-artifact smoke using its **actual system `ldd`**: **8/8 passed**.
These use the same image IDs as their contract rows, no published executable.

Two explicitly requested extra containers also passed:

- **Actual Alpine:** installer exit 1, no destination created, plain explanation
  with labelled recommended glibc/cancel choices.
- **Debian 12 with actual `musl-tools`:** `/lib/ld-musl-x86_64.so.1` exists while
  system `ldd` reports GNU/glibc. The installer verified and installed the local
  fixture, exit 0. This is the physical mixed-libc proof the unit fixture lacks.

Alpine's consequential output:

```text
This looks like a musl system (for example Alpine). The Squad release is built
for glibc and will not run here, so it was not installed.

There is no verified musl build; Linux ARM64 and musl are planned for 2.0.
A — Use a supported glibc distribution (recommended).
B — Advanced manual source compilation is unverified; check prerequisites:
    https://github.com/shoemoney/squad/blob/main/docs/install.md#from-source
C — Cancel; nothing installed.
INSTALLER_EXIT=1
```

All test phases used loopback/local files with external container networking
disconnected after OS package preparation. Public base-image/package downloads
were used for provisioning; no published Squad version or provider was contacted.
No failing case output exists to paste: every requested case passed.

## Findings and cleanup

No concrete defect was found in the input installer/setup libc change.
The historical matrix helper still chooses its Alpine assertion branch from
loader-file presence and checks exit/state rather than the explanation. It is
unsuitable as a general mixed-libc classifier. It was left unchanged; dedicated
extra probes check actual mixed-libc installation and plain musl refusal.
This observation is for the release-scripts owner; no fix was attempted.

All **19 containers** created by this run (nine matrix, eight native glibc smoke,
two extra probes) were removed and individually checked absent. No other
container was stopped, removed or changed. Normal shared image caches remain.
Temporary native HOME/prefix and check scratch files are removed; no Cargo build
folder was created. CPU boost remains off. All 29 checked script hashes still
match the input commit. Only this report and its evidence are committed.

Evidence: [summary](installer-libc-linux-check/summary.json),
[native commands/results](installer-libc-linux-check/native.json),
[container identities/cleanup](installer-libc-linux-check/containers.json),
[native distro smoke results](installer-libc-linux-check/native-images.json).
Complete logs and non-executable verification-driver transcripts accompany them.

Verified checks: native installer/setup/ShellCheck, four named libc cases,
nine-image matrix, real Alpine refusal and Debian/musl-tools installation.

## Hardened probe rerun — 2026-12-04

Merged `origin/fix/v1.0.0-release-verifier-mac` at
`526feedc9efa8ff60d2583fcd03aeac5698b2661` into this same report branch.
Merge checkpoint: `ffc55b238`; no conflicts. Installer, setup, test and other
script sources are byte-identical to that input (`git diff 526feedc9 -- install.sh
setup.sh scripts` is empty). No script defect was found or repaired.

| Repeated native check | Result |
| --- | --- |
| Installer contracts | **113 passed, 0 failed/skipped**, plus **3/3 recovery probes** |
| Setup harness | **Passed**, repeats 113/3, plus **8/8 stock-machine** and **15/15 demo** tests |
| ShellCheck 0.11.0 | **29/29 files passed**, same CI selection, exit 0 |
| Four named libc cases, both installer and setup | **8/8 passed**: glibc-only, musl-only, glibc-with-stray-musl-loader, neither-detectable |
| Real host dry run and local-artifact install | **2/2 passed**, GNU/glibc selected |

Dev4 still has no `/lib/ld-musl-x86_64.so.1`, including no dangling symlink.
Actual trusted `/usr/bin/ldd` reports Ubuntu GLIBC 2.43. Real installation again
uses a synthetic version 99.88.77 shell payload, genuine checksum, throwaway
HOME/prefix and a local file mirror; real `~/.local/bin` is excluded.

The existing Docker daemon (29.1.3) remained running; none was started. All nine
matrix rows passed at this input: Debian stable/12, Ubuntu 22.04/24.04, Fedora,
Rocky 10, openSUSE Tumbleweed, Arch, and Alpine. Each of eight glibc rows passed
**113 contracts plus 3 recovery probes**: **904 contract executions and 24 probes**
in total. Alpine plainly refused, exit 1. The separate actual Alpine refusal
and Debian 12 with actual musl-tools local installation also passed. The latter
has the real musl loader and GNU system ldd; trusted ldd correctly permits it.
The historical matrix helper limitation described above remains unchanged.

### Additional actual Linux cases

| Case | Observation |
| --- | --- |
| Fake earlier PATH `ldd` prints musl | **PASS**: GNU/glibc decision unchanged, dry run exit 0, fake invocation marker absent; **0.027904 s** |
| Fake earlier PATH `ldd` sleeps forever in a loop | **PASS**: no hang, dry run exit 0; **0.026770 s** wall time, fake invocation marker absent |
| Real Debian container without any `ldd` | **PASS**: removed `/usr/bin/ldd` and `/bin/ldd` only inside our container; `command -v ldd` confirms absence; plain refusal exit 1, no destination |

PATH fakes were executable and before `/usr/bin:/bin`; these tests set no
`SQUAD_TEST_SYSTEM_ROOT`. The trusted system probe wins, so neither fake runs.
Timings use Python's monotonic clock around the complete installer subprocess,
with an outer 15-second test guard. This proves resistance to PATH shadowing on
this real glibc host. The named timeout contracts also pass, but use a Python
timer fixture; they do not qualify GNU timeout's actual TERM/KILL timing.

The no-ldd container's consequential output was:

```text
error: Cannot determine the running C library from ldd --version; nothing installed.
A — Restore the system ldd and coreutils timeout, then retry (recommended).
B — Use a supported glibc machine.
C — Cancel; keep existing installations.
INSTALLER_EXIT=1
```

No failed case output exists: all requested cases passed. All test phases use
clean environments (NO_COLOR, COLORTERM, SQUAD_THEME and COLORFGBG absent), with
intentional harness fixtures preserved. Package bootstrap uses bridge networking;
container test phases run after disconnection, and no published Squad release is
downloaded or installed. No Cargo build runs; CPU boost remains off.

The eight supplementary real glibc local-artifact installation smokes also
passed using the exact matrix image IDs and actual system ldd. All **20 containers**
created for this rerun (nine matrix, eight glibc smokes, Alpine and mixed-libc
extras, and missing-ldd) were removed and individually confirmed absent. Unrelated
containers, shared image caches and daemon configuration were left alone.
Temporary HOME/prefix and verification scratch are removed; no build folder was
created. The report worktree is retained as the deliverable.

Rerun evidence: [native results](installer-libc-linux-check/hardened-rerun/native-summary.json),
[matrix and extra results](installer-libc-linux-check/hardened-rerun/containers.json),
[real distro install results](installer-libc-linux-check/hardened-rerun/native-images.json),
[absent-ldd result](installer-libc-linux-check/hardened-rerun/no-ldd.json),
[cleanup](installer-libc-linux-check/hardened-rerun/cleanup.json).
Raw logs, source hashes and non-executable check-driver transcripts are alongside.

Verified checks: 113 installer contracts/3 recovery probes, setup harness,
29-file ShellCheck, all four named libc cases, nine-image Linux matrix, real
Alpine/mixed-libc installs, eight native glibc smokes, and all three added Linux cases.

verified
