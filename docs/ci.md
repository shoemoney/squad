# 🛠️ Continuous integration

The workflow files in [`.github/workflows`](../.github/workflows/) define the checks. Runner inventory checked on 2026-12-03 through the repository Actions API: four self-hosted runners, all online at that observation.

## 🖥️ Runner routing

Pull requests use hosted runners. Other Rust runs use `CI_LINUX_RUNNER` / `CI_MACOS_RUNNER` when configured, falling back to hosted OS labels. Each OS normally has two test partitions; baseline dispatch uses one. The named inventory below is a dated observation, not a hardcoded routing promise.

| Pool | Registered names | Labels used for routing |
|---|---|---|
| Linux | `squad-ci-linux`, `squad-ci-linux-2` | `self-hosted`, `Linux`, `X64`, `squad-ci` |
| ARM Mac | `squad-ci-macos`, `squad-ci-macos-2` | `self-hosted`, `macOS`, `ARM64`, `squad-ci` |

The first Mac also has `squad-mac-release`. Registration is operational state, so recheck it before changing capacity. A runner handles one job at a time; matching labels select a pool rather than a particular machine.

In [`ci.yml`](../.github/workflows/ci.yml), `CI_LINUX_RUNNER` and `CI_MACOS_RUNNER` are JSON runner-label arrays. For Rust jobs, if a variable is empty, its leg falls back to GitHub-hosted `ubuntu-latest` or `macos-latest`. All pull-request events use hosted machines, including same-repository PRs. The displayed matrix names remain `rust (ubuntu-latest, 1/2)` / `2/2`, `rust (macos-latest, 1/2)` / `2/2`, `setup (ubuntu-latest)` and `setup (macos-latest)`.

## 🧪 CI jobs and triggers

CI runs on pull requests, manual dispatch, and pushes to `main`, `release-*`, `integration-*` and `integration/**`. Version tag pushes run Release instead. Newer runs cancel older runs for the same ref except on main and tags.

```mermaid
flowchart TD
    Trigger[CI trigger] --> Rust[Rust: Linux and macOS]
    Rust --> Checks[Format, Clippy, Nextest, doctests]
    Trigger --> Shell[Shellcheck and demo contracts]
    Trigger --> Native[Setup: Linux]
    Rust --> Mac[Setup: macOS after shards]
    Trigger --> Containers[Setup: Debian and Fedora]
```

| Job | Checks |
|---|---|
| `rust` | `setup.sh --yes --no-build`, isolated app state, format, Clippy, `ci-ensure-nextest.sh`, Nextest, doctests |
| `shellcheck` | Shell scripts and `python3 -m unittest discover -s scripts/demo -p 'test_*.py' -v` |
| `setup` (Linux) / `setup-macos` | Installer fixtures, shellcheck, offline Homebrew updater tests, full setup with dummy key, doctor setup tests. macOS waits for Rust shards, uses hosted PR runners and the self-hosted Mac pool for shipping pushes/dispatches |
| `setup-containers` | Full setup and doctor tests as a non-root installer user in Debian and Fedora |

The CI environment clears `OPENROUTER_API_KEY`. Installer checks use a dummy credential. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS` and `NEXTEST_TEST_THREADS` are set in the workflow. Self-hosted jobs bound persistent target storage with `scripts/ci-prune-target.sh`; they do not promise a full clean after every run.

## ⏱️ Completion guards

The Rust job sets `SQUAD_TEST_TIMEOUT_MULTIPLIER=10` only for non-PR Linux runs with `CI_LINUX_RUNNER` configured; other Rust legs use `1`. This scales fixture completion budgets, not product provider deadlines. [Test support](../crates/squad-test-support/src/lib.rs) owns that behavior.

[Nextest configuration](../.config/nextest.toml) defaults to two CI test workers and no retries; workflow environment overrides select one in baseline mode, three on macOS, and a runner-dependent two to four on Linux. It uses a slow timeout with a 60-second period that terminates after 20 periods. The [dated wait audit](ci-wait-audit.md) retains the investigation that led to these settings.

## 📦 Other workflows

| Workflow | Trigger and behavior |
|---|---|
| [Release](../.github/workflows/release.yml) | Version-like tags; cargo-dist plans, builds local/global artifacts, hosts the release, announces, then calls the Homebrew workflow |
| [Homebrew](../.github/workflows/update-homebrew-tap.yml) | Reusable workflow; stable releases only; tap-update failure is reported without failing the published release |
| [Model catalog](../.github/workflows/model-catalog.yml) | Daily at `09:23 UTC` and manual dispatch; offline comparison test followed by public catalog fetch and proposed changes |
| [macOS performance](../.github/workflows/mac-perf.yml) | Manual dispatch; explicit self-hosted ARM Mac labels; compiles before measurements and uploads evidence |

<details>
<summary>🔧 Runner provisioning and maintenance</summary>

- 🐧 [`install-ci-linux.sh`](../scripts/install-ci-linux.sh) provisions the original named Linux runner from a pinned image digest, with an internal Docker daemon and dedicated volumes. It refuses to replace an existing container. It does not provision the entire registered pool.
- 🍎 [`install-ci-macos.sh`](../scripts/install-ci-macos.sh) provisions the original dedicated Mac account and launch daemon from a checksum-verified runner archive. It refuses to replace an existing registration or service.
- 🔐 Both accept short-lived registration tokens on stdin. Keep runner state and credentials private.
- 🔎 Recheck the current pool with `gh api repos/shoemoney/squad/actions/runners --jq '.runners[] | {name,status,labels:[.labels[].name]}'`.

</details>

## 🔗 Documentation checks

Run these before merging documentation:

```sh
python3 -m unittest discover -s scripts/docs -p 'test_*.py'
python3 scripts/docs/check-links.py
python3 scripts/docs/check-source-lock.py
# Optional public-link probe; non-successes are recorded with reasons:
python3 scripts/docs/check-links.py --external --output /tmp/squad-doc-links.json
```

The link checker fails on missing internal files or Markdown anchors. It checks
tracked Markdown plus new unignored Markdown, inline/reference links and HTML
media attributes, excluding code examples. External URLs are checked separately:
network failures and example/local endpoints are explicitly unchecked, rather
than treated as proof of a broken public page.

🚧 Automatic CI wiring is pending: the publishing credential cannot update
`.github/workflows/ci.yml` without GitHub workflow scope, and this host has no
usable GitHub SSH identity. The checker and parser tests run locally; they are
not claimed to run automatically in CI.
