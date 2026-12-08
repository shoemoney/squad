# Stock-machine installation and first-minute audit

2026-12-03, hueb, macOS arm64. Every product invocation below used `/bin/bash`
3.2.57 and a fresh temporary HOME, with the equivalent of:

```sh
env -i HOME="$temporary_home" PATH=/usr/bin:/bin:/usr/sbin:/sbin TERM=xterm-256color /bin/bash install.sh
```

The driver used Python outside that environment to orchestrate subprocesses and
allocate real pseudo-terminals. No Homebrew tools entered the binary install or
first-run PATH. No real credentials, user env files or provider calls were used.
Restricting PATH does not uninstall this machine's Command Line Tools; installer
contracts additionally use a closed command whitelist. Physical factory-image
and Terminal.app testing are not claimed.

## Release scenarios

Both releases are published assets, downloaded anonymously and checksum verified.
The default installer resolves stable v0.8.0; opting into beta requires a tag.
[Raw scenario statuses](evidence/matrix.json), [beta native matrix](evidence/test-install-beta.txt),
[stable native matrix](evidence/test-install-stable.txt).

| Scenario | v0.9.0-beta.1 | v0.8.0 |
| --- | --- | --- |
| Default, empty HOME | PASS: latest stable resolves v0.8.0 | PASS: v0.8.0 |
| `--dry-run`, default/latest | PASS; no binary installed by dry run | PASS |
| `--version TAG`, default directory | PASS | PASS |
| `--dir`, custom directory | PASS | PASS |
| Upgrade over an existing copy | PASS; only `squad` remains | PASS |
| Public `curl …/main/install.sh \| bash -s -- --version TAG` | PASS | PASS |
| Download public script to file, then `/bin/bash install.sh` | PASS | PASS |
| `--uninstall --dir` | PASS; removes binary | PASS |
| Wrong tag | PASS refusal, HTTP 404, no installed file | PASS refusal |
| Unreachable HTTPS proxy, upgrade existing copy | PASS refusal, original executable retained, no staging residue | PASS refusal |
| Read-only install directory (mode 0555, non-root) | PASS refusal with `--dir` advice | PASS refusal |
| Binary `--version` | PASS: 0.9.0-beta.1 | PASS: 0.8.0 |
| Binary `--help` | PASS, no config/key required | PASS |
| Offline `doctor` | Expected exit 1: missing key, setup instructions, writable data directory | Same |
| Real PTY, 120×36, no key/config, full 60 seconds | Setup screen, no panic; Ctrl+C exit 130 | Same |
| PTY with no locale variables and empty TERM | Setup screen, clean interruption | Same |
| PTY with TERM=dumb | Plain headless-command guidance, exit 0 | Older release still opens setup TUI; use headless commands on dumb terminals |
| README completion install instructions | N/A: none exist in main or release README; binary has no completion command | Same |
| README man-page install instructions | N/A: none exist in main or release README; use `squad help` | Same |

The terminal observations are recorded in [beta first minute](evidence/v0.9.0-beta.1-first-minute.txt)
and [stable first minute](evidence/v0.8.0-first-minute.txt). These are terminal transcripts with control sequences removed for readability. [Beta doctor](evidence/v0.9.0-beta.1-binary-doctor.txt) and
[stable doctor](evidence/v0.8.0-binary-doctor.txt) preserve the actionable missing-key output.

## Scripts and documented developer paths

Runtime prerequisites are distinct from optional development and recording tools.
Normal stock-PATH invocations must either work or diagnose the missing documented
prerequisite before starting a build, provider, recording or service.

| Script/path | Exercise and result |
| --- | --- |
| `install.sh` | Release matrix above; 42 closed-PATH contracts, 0 failures, 3 Linux-only skips on macOS |
| `setup.sh` | Stock-PATH `--help`; full fixture-based `scripts/test-setup.sh` passes without host changes |
| `scripts/test-install.sh` | Native network/mirror suite: 18 passed, 0 failed for each published tag; 7 Docker cases skipped per run |
| `scripts/test-setup.sh` | Normal invocation under fresh HOME/system PATH passes |
| `scripts/test-setup-doctor.sh` | Help and prerequisite handling checked; real source-build path left to existing CI, not run on shared host |
| `scripts/test-update-homebrew-tap.sh` | Normal invocation under stock PATH passes all updater fixtures |
| `scripts/update-homebrew-tap.sh` | Help succeeds; stock PATH diagnoses missing gh before network/tap edits; updater fixtures pass |
| `scripts/ci-ensure-nextest.sh` | Non-mutating help checked; missing Cargo diagnosed before download; no host toolchain changed |
| `scripts/install-ci-linux.sh`, `scripts/install-ci-macos.sh` | Explicit help paths only; installing services would violate audit constraints |
| `scripts/offline-room.sh` | Full actual launcher under stock PATH/Bash 3.2, with shell stand-ins only for built Rust artifacts; provider start, export parsing, app invocation and cleanup pass; missing Cargo/tmux diagnosed |
| Main `scripts/demo/preflight.sh` | Stock-PATH help and no-key offline refusal; missing Python diagnosed using a closed PATH; no live probes |
| Main `scripts/demo/prepare-session.sh` | Stock-PATH help; normal invocation with beta binary refuses missing tmux before creating output; missing Python diagnosed; 13 demo contracts pass |
| Release `scripts/demo/preflight.sh` | Same stock-PATH help and missing-Python checks; no live probes |
| Release `scripts/demo/prepare-session.sh` | Same stock-PATH refusal; full optional-tool rehearsal with documented tmux available completes all five checkpoint launchers and saves PRD; 15 demo contracts pass |
| `docs/demo/fixture-shell.sh`, sourced | Missing built artifacts diagnosed before creating scratch files or spawning provider; readiness failure now cleans up |
| `docs/demo/peer-tournament-shell.sh`, sourced | Propagates fixture startup failure instead of continuing with an invalid environment |
| `docs/demo/record-peer-tournament.sh` | Stock PATH refuses missing Cargo before build/recording; help lists recording prerequisites |
| `docs/demo/typeahead-record.sh` | Help and missing-tool entry guard checked; owned driver cleaned up when recording exits; full recording not run |
| `docs/demo/new/record-all.sh` | Stock macOS refuses Linux-only mount-namespace recording with alternative; help works; paid historical recording intentionally not run |
| `docs/demo/tools/mkgif.sh` | Help, prerequisite and shell checks; full encoding needs ffmpeg/gifsicle and supplied media |
| `docs/media/v0.8.0/record-all.sh` | Help checked; replaces missing macOS realpath with Python path resolution; historical media regeneration not run |

Historical evidence/reproduction scripts under `docs/reports`, planning documents,
and live/paid recording workflows are not represented as completed rehearsals.
No full source build, service installation, paid recording or Linux perf run is
claimed. The Rust app's keyless startup, doctor and help revealed no new Rust
source defect requiring a coordinator reproduction. The older dumb-terminal
behavior is reproduced above and already differs in the beta.

## Defects and fixes

| Defect | Fix / regression evidence |
| --- | --- |
| Offline launcher uses Bash 4 `mapfile`; stock Bash 3.2 cannot launch room | Replace with read loop; native full-launcher fixture executes that path |
| Directory named `<install-dir>/squad` receives staged file instead of atomic replacement | Refuse with recovery advice; closed-PATH test asserts directory stays empty and no staging file remains |
| Predictable `.squad.new.$$` staging path | Create staging file exclusively with mktemp; retain atomic rename and cleanup |
| Download, unpack, staging, rename and removal failures lack next steps | Add connection/proxy/tag, free-space/permissions or directory recovery; download-failure regression verifies old executable remains unchanged |
| Shell-profile failure exits unsuccessfully after binary was already installed | Report installed state and manual PATH line; obstructed-profile fixture passes |
| macOS installer suite still requires missing xz to fail despite libarchive support | Preserve negative xz assertion for tar requiring external xz; add actual system-tar/no-xz positive case and native stock-PATH unpack/checksum test |
| Demo wrappers print command-not-found for missing Python; main wrapper implicitly installs packages through uv even for help | Diagnose Python 3.9+; help has no dependency download; capture packages and tmux diagnosed before preparation |
| Main demo resolves a binary name against cwd instead of PATH | Resolve command names with shutil.which; release branch already had this behavior |
| Offline fixture starts provider/build without diagnosing Cargo, tmux or missing built files | Early checks and actionable developer prerequisites |
| Sourced fixture continues after missing executable or readiness failure | Preflight artifacts, check provider liveness, clean scratch files on failure; wrapper propagates failure |
| Historical Mac recorder assumes `realpath`, and default `/usr/bin/python3` disregards installed Python | Use Python Path.resolve and PATH-selected Python; eliminate git solely for locating repository |
| GIF helper assumes shared `/tmp/sqrec/tmp.gif`, ignores errors and splits filenames | Unique temporary directory, cleanup, quoted paths, strict errors, explicit ffmpeg/gifsicle prerequisites |
| Typeahead recorder can leave its background driver waiting after tmux failure | Preflight Cargo/tmux; trap kills and waits for owned driver and private tmux server |
| Historical Linux live recorder starts with GNU/Linux assumptions on macOS | Explicit Linux refusal with offline-demo alternative before any recording work |
| Maintainer helpers fail with raw missing-tool errors | Add safe help and prerequisite diagnostics; retain existing updater contracts |
| README suggests every missing xz needs installation; no distinction between binary and demo tools | Match tested macOS/Linux prerequisites and add installer/PATH recovery rows; document optional recording tools separately |

## Homebrew

The machine already had Squad 0.8.0 installed. To avoid changing that shared
installation, copied this Mac's Homebrew implementation to a temporary prefix
inside the worktree, with private HOME/cache/log/temp directories; tapped the
public `shoemoney/tap` and executed the documented install command there.
Auto-update/analytics and unrelated dependency cleanup were disabled. The formula
has no runtime dependencies. This is a non-default-prefix Homebrew test, not a
claim to have reinstalled the shared `/opt/homebrew` keg.

| Scenario | Result |
| --- | --- |
| Tap formula version | 0.8.0, as documented for stable during beta |
| `brew install shoemoney/tap/squad` | Exit 0, checksum verified by Homebrew |
| Installed `squad --version`, `squad --help` | Exit 0, 0.8.0 and expected commands |
| `brew test shoemoney/tap/squad` | Exit 0 |
| `brew uninstall squad` | Exit 0; isolated keg and executable link absent afterward |
| Existing host Squad installation | Preserved |

See [clean install/test/uninstall log](evidence/brew-default-cycle.txt).
An initial audit-driver attempt disabled Homebrew's API and caused it to clone
homebrew/core during uninstall; the owned clone was stopped and the default-API
cycle rerun successfully. No Squad defect was inferred from that driver setting.

## CI and verification limits

`setup (macos-latest)` and `setup (ubuntu-latest)` already invoke
`scripts/test-setup.sh`; that entry point now executes
`python3 scripts/test-stock-machine.py` and all `scripts/demo/test_*.py` contracts.
The workflow file itself is unchanged.
Each product subprocess clears the environment and uses the exact stock PATH;
the installer actually unpacks an xz fixture and verifies its checksum with native
system tools. Existing closed-PATH contracts still enforce the documented
installer command whitelist, including wget and missing-tool cases.
`scripts/test-install.sh` also runs the native regression before its network matrix.

Local [stock check](evidence/stock-ci.txt): 5 tests pass. Local
[installer contracts](evidence/installer-contracts.txt): 42 pass. Local
[main demo suite](evidence/demo-main-tests.txt): 13 pass;
[release demo suite](evidence/demo-release-tests.txt): 15 pass.
ShellCheck passes all touched shell scripts. No Rust source changed.

`python3 scripts/test-stock-machine.py --seed-missing-tool` injects an undeclared
command only into the temporary installer copy. It exits 1 at the successful
install oracle with `squad_undeclared_tool: command not found`, while the remaining
checks pass: [seed evidence](evidence/seed-missing-tool.txt). No existing test was weakened.

The second branch is `fix/v1.0.0-stock-machine-demo`, based on
`origin/release-1.0.0`, commit `ee8ed45c4`; it changes only `scripts/demo/` and
its tests. Its standard-library demo rehearsal used documented tmux outside the
stock PATH, after separately proving the stock-PATH prerequisite refusal.

Linux execution remains unverified locally: Docker is not running on this host
(`/var/run/docker.sock` absent), and no service was started or reconfigured.
The new Linux CI job must supply that platform's execution evidence. The existing
real-doctor source-build checks and full optional recordings remain CI/developer
checks, not completed factory-machine scenarios.
