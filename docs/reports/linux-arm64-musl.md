# Linux ARM64 and musl lane — parked for 2.0

On 2026-12-04 the coordinator relayed the owner's decision to defer this entire
lane to 2.0. Work stopped immediately; this is a partial proof, not a four-target
acceptance or release authorization. Nothing is ready for the 1.0 integrator.

## Source and changes retained

Branch: `feat/v1.0.x-linux-arm64-r2`. Merge `33af79d6c` brings release trunk
`c1d41a628` into original lane `95e065f27`. Conflicts were limited to:

- `CHANGELOG.md`: retained trunk's PRD/setup changes and lane's target entry.
- `install.sh`: combined trunk's actionable download errors and guarded atomic
  replacement with lane's missing-asset guidance and staged execution check.

Existing lane targets, Rustls/ring, bundled SQLite and ELF gates remain. No new
system dependency was added. CI's existing lane setup uses cargo-zigbuild 0.24.1,
Zig 0.14.1 and native musl-tools. This run installed its cross tools in a private
user folder, and added user Rust target components; these were removed at shutdown.

The retained verifier changes select all four Linux targets using architecture
and positively identified libc, preserve x64 glibc 2.35 / ARM64 glibc 2.28 floors,
allow explicit `--musl`, and support ARM64 and Alpine containers. Unknown libc
fails with recovery choices. Documentation now labels these as planned for 2.0.

## What was proven before the stop

The binary source was merge `33af79d6c`; it honestly reports `0.9.0-beta.1`.
The local mirror's `v1.0.1` label was hypothetical, not a tag or publication.

| Artifact | Build / proof |
| --- | --- |
| `aarch64-unknown-linux-gnu` | Completed on dev4, dist profile/thin LTO, locked, six jobs, Zig glibc 2.28. Real Pbutters Pi 5 (`192.168.1.16`), Ubuntu/glibc 2.39. |
| `x86_64-unknown-linux-musl` | Build interrupted on the stop instruction. No completed artifact or runtime claim. |
| `aarch64-unknown-linux-musl` | Build and runtime proof not started. |
| `x86_64-unknown-linux-gnu` | Refreshed build and runtime proof not started. |

The GNU ARM64 binary is 74,190,384 bytes; its locally packaged archive is
16,696,672 bytes. `file` identifies a stripped AArch64 PIE using
`/lib/ld-linux-aarch64.so.1`; `ldd` resolves libc, libm, libpthread and libdl on the
Pi. The ELF gate confirms maximum required `GLIBC_2.28`.
[Full file output](linux-arm64-musl-evidence/pi-gnu-file.stdout),
[ldd output](linux-arm64-musl-evidence/pi-gnu-ldd.stdout).

Pi checks passed: version, help, keyless `modes`, expected missing-key doctor,
80×24 first-launch setup, session-only destination selection, Esc then q, clean
exit and terminal restoration. Initial setup took 10.611 ms; key entry appeared
at 37.598 ms. Initial terminal RSS was 14,264 KiB. These are single warm runs,
not benchmark distributions. Version/help timings and all check results are in
[checks.json](linux-arm64-musl-evidence/pi-gnu-checks.json).

Colour SGR, Unicode box drawing, alternate screen, mouse enable/disable and
continued operation after an SGR mouse report were observed through an SSH
session sized to 80×24. Cooked mode and alternate screen were restored. These
prove emitted terminal protocol; physical display/font rendering was not reviewed.
[Raw terminal capture](linux-arm64-musl-evidence/pi-gnu-setup.ansi.gz).

The first harness attempt waited for key entry while the new trunk correctly
showed its `/dev/null` destination chooser. It timed out. The harness was fixed
to select the offered session-only path; the subsequent complete journey passed.
The initial attempt is retained, not presented as a product failure.

The real merged installer downloaded the local ARM64 GNU archive and checksum
from a temporary Pi loopback HTTP mirror, selected GNU automatically, validated
the staged executable, installed an identical binary and uninstalled it.
[Installer transcript](linux-arm64-musl-evidence/pi-gnu-install.log).

Other completed checks: 49 installer contracts, 45 target/install/checksum/setup
contracts, 12 verifier contracts, Bash syntax, ShellCheck and diff whitespace.
The dist plan lists macOS ARM64 and all four Linux archives/checksums. The
hypothetical plan does not create tags or release assets.

## Not proven or not started

No refreshed musl runtime was run. Alpine 3.20.10 and CentOS 7.9/glibc 2.17
containers were prepared on the existing daemon's default bridge, but no Squad
artifact was executed there before cancellation. No pure-logic target tests,
compiled Rust startup journeys, complete end-to-end inventory, native Pi OS,
ARM server, public-asset installation or publication was started. Prior lane
reports describe different source checkpoints and do not close these gaps.

Installer selection outside the Pi was verified by contracts, not this run's
real binaries: x64 GNU on glibc 2.35+, ARM64 GNU on glibc 2.28+, musl on identified
older glibc/musl, explicit `--musl` on Linux; unknown libc refuses to guess.

## Shutdown and next step

Owned build/compiler/wait processes were stopped, including the interrupted
x64 musl compiler. The two task containers were removed. Pbutters' owned
`~/squad-arm64-r2-20261204` directory was removed and absence confirmed; the
loopback mirror had already exited through its trap, and no task process remained.
No Pi package, service, network, Wi-Fi or reboot change was made. The desk
assistant at `.31` was untouched. Dev4 boost remained disabled throughout.

The private build/tool directory and added Rust targets were removed after
pushing the parked commit. The completed ARM64 GNU archive/checksum is retained
under `~/.t3/artifacts/squad-linux-arm64-r2` as partial evidence.

Recommended next action: leave this branch parked for 2.0. Review this report if
needed; restarting the remaining build/runtime matrix requires a new instruction.
