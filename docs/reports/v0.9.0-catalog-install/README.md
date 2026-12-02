# Catalog automation and v0.8.0 Linux install proof

Checked on dev2, 2026-12-02. Branch `fix/v0.9.0-catalog-and-install`, based on
`origin/integration/v0.9.0-rc1`. No workspace builds, provider calls, keys entered,
repository setting changes, main pushes, force-pushes or tags.

## A. Catalog automation

[Original job log](catalog-job.log) was retrieved with
`gh api repos/shoemoney/squad/actions/jobs/143359814772/logs` after the requested
`gh run view 46852288685 --repo shoemoney/squad --log-failed` returned no output.
[Failed run](https://github.com/shoemoney/squad/actions/runs/46852288685) committed
4 insertions and 62 deletions across the two catalog copies, pushed successfully,
then failed with:

```text
pull request create failed: GraphQL: GitHub Actions is not permitted to create or approve pull requests (createPullRequest)
```

The old comparison deleted every curated ID outside the free/tool list unless it
had complete paid proof and still existed upstream. That discarded notes for paid,
non-tool and vanished models. The updater now preserves every existing hint and
only adds free/tool models with a visible Needs a note marker. Vanished exact IDs
are listed separately in the body without deleting them. More than three vanished
IDs stops the run before writing. The existing 512-entry cap also remains.

The proposal writer handles PR denial after a successful ordinary push by leaving
the branch and writing a job summary with the compare link and manual-open option.
Existing proposal branches are preserved; a run-specific branch is used if needed.
No force-push remains. Missing-only proposals get an empty commit for body review.
The workflow still fails for fetch, validation and push errors.

Enable PR creation with **Settings → Actions → General → Workflow permissions →
Allow GitHub Actions to create and approve pull requests**. This report does not
change that setting. The live permission denial was diagnosed from the original
job; the corrected fallback was verified offline, not by running a scheduled job
against GitHub.

Validation:

```bash
python3 scripts/test-model-catalog.py
shellcheck scripts/propose-model-catalog.sh
bash -n scripts/propose-model-catalog.sh
```

[Nine tests pass](catalog-tests.log), including preserved notes/proof/hidden/order,
paid/non-tool entries, missing-only bodies, no input mutation, the pre-write mass
vanishing guard, capacity, fee eligibility, duplicate/no-change paths, simulated
PR denial and stale-branch handling. ShellCheck and Bash syntax checks exit 0.

Live, read-only comparison:

```bash
curl -fsSL --max-time 15 https://openrouter.ai/api/v1/models -o /tmp/squad-catalog-current.json
python3 scripts/update-model-catalog.py --models /tmp/squad-catalog-current.json
# Exit 1: five missing IDs exceed the default limit of three.
python3 scripts/update-model-catalog.py --models /tmp/squad-catalog-current.json \
  --max-missing 5 --body /tmp/squad-catalog-body.md
# Exit 0; dry run only, no --write.
```

The [guard error](catalog-guard.log) lists all five IDs. The [dry-run diff](catalog-dry-run.log)
adds only `scaledown/toolcall:free`; the [body](catalog-proposed-body.md) retains and
separately lists the five missing IDs. No catalog files were changed by this probe.

Remote branch state, checked before and after the work:

```text
$ git ls-remote origin refs/heads/automation/model-catalog
5649b42092797db0c8cbd49ca7a2f301fc65671b refs/heads/automation/model-catalog
```

The read-only GitHub compare reported 1 commit ahead / 301 behind main and two
files, each +2/-31. It was neither deleted nor pushed to. These ahead/behind counts
are a dated observation and can drift when main changes.

## B. Released v0.8.0 installs

All seven paths passed version, help and first-run key-screen checks. Each install
ran as a non-root user without Rust. Package-manager prerequisites were provisioned
as root first; no Rust toolchain was installed. Containers received no credentials,
no host home mounts and no environment files. Downloads were anonymous. After
installing, networking was disconnected before the first-run probe. No key was
entered and no provider generation was possible. The logs include complete command
arguments, output, exit status and raw terminal output containing **Squad setup ·
1 of 3 · Your OpenRouter key** and **Key: paste it here**.

| Clean image | Archive | `install.sh --version v0.8.0` |
|:--|:--|:--|
| `debian:stable-slim` | [PASS](squad-proof-debian-archive.log) | [PASS](squad-proof-debian-installer.log) |
| `ubuntu:24.04` | [PASS](squad-proof-ubuntu-archive.log) | [PASS](squad-proof-ubuntu-installer.log) |
| `fedora:latest` | [PASS](squad-proof-fedora-archive.log) | [PASS](squad-proof-fedora-installer.log) |

Homebrew: fresh `homebrew/brew:latest`, default user `linuxbrew` (uid 1000),
`brew install shoemoney/tap/squad` installed **0.8.0**, followed by successful
`squad --version`, `squad --help` and key screen: [full log](homebrew.log).
Homebrew installed prebuilt dependencies including GCC; it installed no Rust and
built no Squad workspace.

Reproduction from the repository root (Docker required):

```bash
python3 docs/reports/v0.9.0-catalog-install/run-install-matrix.py
bash docs/reports/v0.9.0-catalog-install/run-homebrew-proof.sh
```

The matrix provisions Debian/Ubuntu with `ca-certificates curl xz-utils python3
util-linux passwd`, Fedora with `curl xz tar python3 shadow-utils util-linux`, then
creates `tester`. The exact Docker commands and archive URLs are in each log.
It first tries the original manual-install line to reproduce its missing-directory
failure, then creates the directory and verifies the corrected command. The
installer path downloads the README's `main/install.sh` and pins its binary to
v0.8.0; each log records the downloaded script's SHA-256. No installer changes
were needed for these platforms.

Image digests used:

```text
debian@sha256:a64d9dbf633e2a2503afac76be521dc25d9b5765150b30d31a3914d4ae969cab
ubuntu@sha256:261d8cb462e9e7dba34577fd5e443220b1d9cc650157958bbab4523a5c5124e2
fedora@sha256:a7d72ba2745b100a3351087472e5ee7b2450af7cf331e7673007e3817612839c
homebrew/brew@sha256:b0072bfdebf5934ae24b93b44a1928a88057399b3283ffa0177bb86084fdedfd
```

Observed errors and remedies (no hypothetical failures):

| Observation | Evidence | Remedy |
|:--|:--|:--|
| Minimal Debian/Ubuntu images lacked curl and xz (Fedora already had both) | Initial `command -v` probes in matrix logs | Install the documented distro prerequisites before downloading. |
| Manual `install` failed: `cannot create regular file '/home/tester/.local/bin/squad': No such file or directory` | All three archive logs | README now creates `~/.local/bin` first and exports PATH. |
| Installer printed its PATH advice | All three installer logs | Export `PATH="$HOME/.local/bin:$PATH"`; add it to the shell profile for future terminals. |
| First Homebrew test harness tried to add Python with apt; the image's extra GitHub CLI apt source failed `NO_PUBKEY 5612B36462313325`, leaving `python3` absent | [Initial probe error](homebrew-initial-probe-error.log) | Homebrew itself had installed and run Squad successfully. The final harness uses a host-side PTY around `docker exec -it` and needs no additional container packages or apt changes. |

GitHub reported `private: false`, `default_branch: main` via
`gh api repos/shoemoney/squad --jq '{private,default_branch}'`. All seven anonymous
installs succeeded: **no current path needs a token**. No private-repository bypass
or token support is claimed for the installer. Public availability is dated evidence.

Source instructions were checked by reading `setup.sh`, `rust-toolchain.toml`,
the root and CLI manifests. `setup.sh` installs the pinned 1.99.1 toolchain, handles
C prerequisites, builds `cargo build --release --locked` and checks doctor. It
uses `CARGO_TARGET_DIR` if set, otherwise `target/release/squad`, and does not add
that binary to PATH. README now shows `cargo install --locked --path
crates/squad-cli --root /your/install/prefix` and explains the prefix's `bin` path
and checkout version. No source build was run. macOS installation was outside
this Linux matrix and is not claimed verified here.

All named test containers were removed. Docker images remain cached. Next:
review this branch's code and evidence; merge through the normal integration
review when ready, or retain the branch for later. No release is required.
