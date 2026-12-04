# Running-libc detection and installer verification

On Linux x86_64, `install.sh` and `setup.sh` select the first existing
`ldd` at `/usr/bin/ldd` or `/bin/ldd`. They look up `ldd` on PATH only
if both fixed locations are absent. The selected executable runs under the first
executable `timeout` at `/usr/bin/timeout` or `/bin/timeout`. Linux requires a
system coreutils-compatible timer at one of those locations. The command
`timeout -k 1 2 ldd --version` sends TERM at two seconds and escalates to KILL
one second later when needed.

The probes use the first bounded output line and the exit status. A recognized
GNU banner requires exit 0. A recognized musl banner may return 0 or 1 and
leads to the unsupported-platform message. A missing timer, unrecognized
banner, failed GNU probe, or timeout causes a refusal with recovery choices
before downloads or package actions. An unreadable glibc version also stops
the prebuilt installer, which requires glibc 2.35 or newer. Setup retains the
native-source glibc route. Both scripts classify the running libc from the
probe result, without inspecting the presence of loader files. macOS skips
the Linux probe.

## Portable fixtures

`scripts/test-installer-unit.sh` runs the installer and setup cases with
temporary system roots. The fixtures cover GNU, musl, stray musl loader,
unknown libc, fixed-path preference and ordering, PATH fallback, hanging
probes with and without a GNU banner, unknown first lines, failed GNU probes,
missing system timer, and the macOS path. The 28 libc cases use a Python timer
fixture that sends SIGKILL directly on expiry. The resulting shell behavior
and time bound are portable across macOS and Linux. The fixture uses tiny
shell payloads for installs and a stub package manager for setup.

The final-rename fixtures execute the staged candidate's version probe before
forcing `mv` to fail on the exact staged path. They verify the existing
executable's bytes, no staging or download residue, and a failure diagnostic.
A newly created install prefix may remain as an empty directory after a
failure at this stage.

## GNU timeout in a disposable Linux container

On 2026-12-04, both unchanged entry points ran in a cached x86_64 Debian
Bookworm container (`python:3.12-slim-bookworm`,
`sha256:44cf1793efa7c7a476bb0f2cff81443f4a072c90c1cb127e2924933daa3e8c64`).
The source bind mount was read-only and networking was disabled. The check
replaced only the container's `/usr/bin/ldd` with a fixture and left
`SQUAD_TEST_SYSTEM_ROOT` unset. The actual fixed-path GNU coreutils
`timeout` 9.1 executed the probe. Both fixture modes printed a valid GNU banner
and hung. The first recorded TERM and exited. The second ignored TERM and
forked a child that inherited the ignore disposition.

| Entry point | TERM case | KILL case |
| --- | ---: | ---: |
| `install.sh` | 2.012 s | 3.008 s |
| `setup.sh` | 2.009 s | 3.007 s |

All four invocations exited 1 with the libc refusal and recovery choices.
The harness checked that fixture PIDs had disappeared after collecting
exited children. PATH stubs recorded zero probe, timer, download or package
calls, and no install prefix or download directory remained. This run covers
GNU timeout handling on one Linux image. Native release ELF compatibility
across the supported distributions requires a separate build and install
campaign.

## Historical regression run

The original four libc scenarios ran through each entry point. The
glibc-only acceptance and musl-only refusal already passed. The cases with
a stray musl loader or no identifiable libc failed before the change and
passed after the probe took over. That earlier harness reproduced the old
loader-file check by redirecting the hardcoded path to a temporary directory.

The original red run of `scripts/test-installer-unit.sh` recorded 87 passed,
4 failed, and 3 skipped. The subsequent green run through
`scripts/test-setup.sh` recorded 91 installer contracts passed, 0 failed, and
3 historical skips, along with passing recovery, stock-machine, demo, and
mocked-setup checks. These counts describe the historical harness.
The historical red and green logs are under `docs/reports/v1.0.0-libc-probe/`
on `origin/test/v1.0.0-installer-libc-linux`.
