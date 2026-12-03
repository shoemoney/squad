# Dev2 resource inventory and CI incident

Date: 2026-12-03. This inventory includes the earlier proof attempts and the
final existing-daemon/default-bridge rerun. Names reused in repeated attempts
are listed with their instance counts; old per-instance IDs were not all
retained. Current host-container IDs are recorded in
[host-created-containers.log](round3/host-created-containers.log).

## CI incident and required correction

Starting auxiliary `dockerd --bridge none` processes with separate data/exec
roots did not isolate host networking. The coordinator reported that starts at
**19:58:13 UTC and 20:25:53 UTC deleted the real docker0 bridge twice**, took the
CI runner off the network and killed a `main` test job. The CI worker rebuilt
the bridge. These starts were my error. Earlier report wording implying that
separate roots/namespace kept the host network unaffected was incorrect.

After the coordinator's STOP, I made **no auxiliary Docker API calls** and did
not stop/restart the remaining auxiliary daemon. I repeated all five container
rows on the existing daemon using only `sudo -n docker`, its default bridge,
and an offline fixture inside each container. Before every Docker step, the
script checked docker0 and required both named Linux runners online. Gates are
retained in [host-docker-gates.log](round3/host-docker-gates.log).
No network create/remove/prune, system prune, host network mode or access to
`squad-ci-linux` was used after STOP.

## Daemons and transient services

| Resource created | State left |
| --- | --- |
| First auxiliary dockerd, started 19:58:13 UTC; data `/tmp/squad-arm64-r2/docker-engine/data`, exec `.../exec`, socket `.../docker.sock`; default containerd namespace | Stopped before STOP; its data/exec roots removed before STOP. PID was not retained. |
| Replacement auxiliary dockerd, started 19:58:35 UTC; same data root, exec `.../exec2`, socket `.../isolated.sock`, containerd namespace `squad-arm64-r2` | Stopped before STOP; roots removed. A leftover `exec2/netns/default` bind mount was unmounted before STOP. PID was not retained. |
| Auxiliary dockerd, started 20:25:53 UTC; PID **535494**, data `/tmp/squad-arm64-r3/docker-engine/data`, exec `.../exec`, socket `.../isolated.sock`, containerd namespace `squad-arm64-r3` | **Left running and untouched after STOP.** CI worker owns shutdown and data/mount cleanup. Last read-only process observation: dockerd, state Sl. No claim that this cleanup is complete. |
| Python artifact mirror, round2 and round3, loopback TCP 38461 | Both task-owned processes terminated. |
| Rust offline fixture, round2 and round3, loopback TCP 38462 | Both task-owned host processes terminated. |
| Static offline fixture processes inside final default-bridge containers | Ended with their task containers; all five containers removed. |
| Round2 SSH reverse-forward session and its `sleep 3600` command | Removed before STOP; Pi SSH service retained. |
| Round3 SSH `-N` reverse-forward session | Terminated by its recorded task-owned PID; fresh SSH verified Pi listeners and proof directory absent. |

Auxiliary startup logs show a client connection to the existing
`/run/containerd/containerd.sock`; no separate containerd or rootless daemon
was explicitly started.

The existing Docker daemon, containerd and CI services are not task-created
resources. I did not restart/stop them. CI network outages caused by the auxiliary
starts are nevertheless part of this task's impact; affected CI rerun results
are owned by the CI worker and not verified by this report.

## Networks

| Network / network resource | State left |
| --- | --- |
| Existing host `docker0` / default bridge | **Deleted twice by my auxiliary daemon starts**, restored by CI worker. Present/UP and both Linux runners online before each final Docker step. |
| Existing host Docker `host` network mode | Used in earlier attempts; no host-network mode used after STOP. No explicit Docker network-create call was issued. |
| Auxiliary daemons' automatic built-in networking metadata and namespace handles | Round2 removed before STOP. Round3 remains with PID 535494 and its root; deliberately unqueried/untouched after STOP for CI worker cleanup. Exact auxiliary network IDs were not retained. |
| Default-bridge endpoints of final `squad-arm64-safe-*` containers | Removed through normal removal of those five owned containers. No explicit network removal or pruning. |
| Pi reverse-forward loopback listeners on ports 38461/38462, IPv4/IPv6 | Absent after both proof rounds; no Pi interface, firewall, routes or service settings changed. |

## Containers

Recorded auxiliary deletion events retain all 15 round2 and five round3 IDs in
[historical-auxiliary-container-ids.json](round3/historical-auxiliary-container-ids.json).

Every name below was created by this task. I removed only these task containers;
no CI or unrelated container was stopped or removed.

| Daemon / names | Instances and state |
| --- | --- |
| Existing daemon diagnostics: `squad-arm64-r2-test`, `squad-arm64-r2-direct`, `squad-arm64-r2-alpine-latest`, `squad-arm64-r2-alpine320` | One each; removed before STOP. The older Alpine diagnostic had been running `sleep 3600`; the other three were Created at cleanup. IDs are in the round2 local cleanup log. |
| Round2 auxiliary unnamed `echo isolated-runtime-ready` smoke container | One, automatically removed; ID `21ea773588d4225e000dc71959b4d4a908858eb945907c3d8ab1590019a8be82`; generated name not retained. |
| Round2 auxiliary: `squad-arm64-r2-alpine-latest`, `squad-arm64-r2-alpine320` | Two instances each (initial/final CLI-only runs), all removed before daemon cleanup. |
| Round2 auxiliary: `squad-arm64-r2-rocky9` | Four instances (interrupted preparation, old observer, modern observer, CLI-only rerun), all removed. |
| Round2 auxiliary: `squad-arm64-r2-debian11` | Four instances (active repo failure, certificate bootstrap failure, official archive success, CLI-only rerun), all removed. |
| Round2 auxiliary: `squad-arm64-r2-amazon2023` | Two instances (initial/final CLI-only), all removed. |
| Round3 auxiliary: `squad-arm64-r3-alpine-latest`, `squad-arm64-r3-alpine320`, `squad-arm64-r3-rocky9`, `squad-arm64-r3-debian11`, `squad-arm64-r3-amazon2023` | One each, removed by the completed matrix **before STOP**. Auxiliary daemon not queried afterward. |
| Existing daemon final default-bridge: `squad-arm64-safe-alpine-latest-5173`, `squad-arm64-safe-alpine320-5173`, `squad-arm64-safe-rocky9-5173`, `squad-arm64-safe-debian11-5173`, `squad-arm64-safe-amazon2023-5173` | One each, all removed after successful runtime/uninstall checks. Existing-daemon final task-prefix query had no containers. |

## Images

No custom image was built. These are **all tags pulled/used** by this task:
`alpine:latest`, `alpine:3.20`, `rockylinux:9`, `debian:11`,
`amazonlinux:2023`.

- Existing daemon: left cached; no image removal/prune. Exact retained digests
  are in [host-image-inventory.txt](round3/host-image-inventory.txt).
- Round2 auxiliary: copies removed with its data root before STOP.
- Round3 auxiliary: copies remain in its retained data root as last used;
  not queried or deleted after STOP. CI worker owns eventual cleanup.

## Task-created temporary directories and other footprint

| Path / group | State left |
| --- | --- |
| `/data/cache/targets/arm64` | Removed after round one. |
| `/data/cache/targets/arm64-round2` | Removed after initial full runtime proof. |
| `/data/cache/targets/arm64-round3` | Removed after checkpoint rebuild and final proof. |
| `/tmp/squad-static-probe` | Removed; historical source remains in the report. |
| `/tmp/squad-arm64-r2/` including `assets`, `evidence`, `observer-python` and run logs/scripts | Retained as incident/proof evidence. Its `docker-engine` subtree is absent. Old auxiliary-daemon matrix scripts renamed `.disabled`; not executed after STOP. |
| `/tmp/squad-arm64-r3/` including `assets`, `evidence`, run logs/scripts and PID records | Retained as current proof/incident evidence. Old auxiliary-daemon matrix script renamed `.disabled`. Mirror, fixture and tunnel PID records are historical; those processes are terminated. |
| `/tmp/squad-arm64-r3/docker-engine/` and its data/exec/socket/namespace paths | **Retained untouched for CI worker; auxiliary PID 535494 left running as instructed. Do not delete this root while that daemon is active.** |
| `/tmp/squad-arm64-r3/observer-python` | Docker bind destination for the read-only observer runtime under round2; retained as part of task root. No live task container uses it. |
| `/tmp/squad-arm64-wiki` | Separate wiki worktree; removed after wiki commit/push. |
| ShellCheck download/tool directories from installer subtask (`/tmp/squad-shellcheck-012`; reused `/tmp/shellcheck-v0.12.0`) | Left in place. The latter was reused, not established as task-created. |
| Installer/unit/ELF-check `mktemp` and Python TemporaryDirectory children | Removed by EXIT traps/context managers; generated individual names were not retained. Container-local children ended with their containers. |
| Pi home proof directories `squad-arm64-proof.DtLOl2`, `squad-arm64-db-proof`, `squad-arm64-round2`, `squad-arm64-round3` | Removed; fresh SSH verified current directory and listener absence. No Pi packages installed. |

Persistent build tooling added on dev2: user uv cargo-zigbuild 0.24.1 with Zig
0.14.1; native `musl`, `musl-dev`, `musl-tools` packages. These remain installed.
Public source-reference files and task logs under `/tmp/squad-*` remain as
non-running scratch evidence; none contains an actual credential. Shared Cargo
registry/toolchain caches and the shared lockfile were retained.

The environment is **not claimed fully restored**: auxiliary PID 535494 and its
root are explicitly handed to the CI worker, and affected CI reruns are outside
this task's verification. Final runtime checks passed under the required existing
daemon/default-bridge rules.
