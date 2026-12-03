# ✅ Documentation verification

Checked on Apple silicon macOS on 2026-12-02. This is evidence for the documentation work, not a release certification.

## 📦 Published install attempts

Each attempt uses a new temporary HOME and download directory, an explicit clean environment, and no user credential/config files.

| Method | Transcript | Result |
|:--|:--|:--|
| Published installer, macOS arm64 | [Transcript](macos-installer.txt) | Installed v0.8.0; version and help ran |
| Published archive, macOS arm64 | [Transcript](macos-archive.txt) | SHA-256 passed; installed v0.8.0; version and help ran |
| Source build from pushed branch | [Transcript](source.txt) | Installed 0.9.0-beta.1 from a fresh clone; version/help passed (exit 0) |
| Isolated Homebrew checkout | [Transcript](macos-homebrew.txt) | Failed: inherited sandbox restriction in Homebrew; the user's Homebrew was not changed |

Linux execution could not run: the Docker client reports no daemon at `/var/run/docker.sock`. Linux instructions are based on installer/platform source and published asset checks, plus [earlier clean-container evidence](../reports/v0.9.0-catalog-install/README.md); they were not freshly executed on this Mac. No service was started or stopped. A published beta was not assumed to exist.

## 🔎 Mechanism sources

| Claim | Source |
|:--|:--|
| Branch version and compiler | [Workspace manifest](../../Cargo.toml), [toolchain pin](../../rust-toolchain.toml) |
| Archive platforms | [Distribution config](../../dist-workspace.toml), [installer](../../install.sh) |
| Modes and syntax | [Parser teaching inventory](../../crates/squad-protocol/src/parser/teaching.rs), offline binary inventory |
| Daily cap and confirmation defaults | [Constants](../../crates/squad-protocol/src/constants.rs), [configuration parsing](../../crates/squad-protocol/src/config.rs) |
| Blind peer inputs | [Tournament jury](../../crates/squad-core/src/router/tournament_jury.rs) |
| Selective replacement and budget checks | [Fail-over](../../crates/squad-core/src/router/failover.rs) |
| Saved chain material | [Follow-up types](../../crates/squad-protocol/src/followup.rs) |
| SQLite and forward migrations | [Room](../../crates/squad-core/src/room.rs), [schema](../../crates/squad-store/src/schema.rs) |
| CLI flags and commands | [Argument definitions](../../crates/squad-cli/src/args.rs) |
| Historical $2.81 debate | [Study and arithmetic](../costs.md#seven-member-roster-update) |

## 🎞️ Media

The first-pass evidence reused the v0.8.0 recordings ([historical provenance](../reports/recordings-evidence/round-7/index.md)). The current README uses the separately prepared v0.9.0 recordings and crops; their [provenance](../media/v0.9.0/index.md) identifies synthetic offline responses. This documentation pass did not create media.

## 🧩 Diagram

The first-pass Mermaid block in README and docs was rendered with mermaid-cli 11.15.0, using the installed Chrome headless shell with a Puppeteer `executablePath` and `headless: true`. Rendering succeeded; the output was visually inspected. [Source](diagram-1.mmd) · [Rendered diagram](diagram-1.png).

## 🧪 Offline branch checks

Built the native `squad` binary and `mock_openrouter` example with `--features review-state`, `CARGO_BUILD_JOBS=8` and the dedicated `~/squad-targets/readme` directory. All runtime tests used a new HOME, `--env-file /dev/null`, and loopback fixture endpoints. No real provider generations were sent.

| Check | Evidence | Result |
|:--|:--|:--|
| Version, help, flags, offline inventory and plain mode | [CLI transcript](branch-offline.txt), [build command and binary hash](build.json) | Branch identifies as 0.9.0-beta.1; inventory contains 19 modes |
| Every mode name submitted to the fixture | [Commands, exits and terminal summaries](all-modes.json) | All admitted; Debug and Readback pause for human input with typed partial exit 1. Other exit-0 results can include an explicit selection or plan pause, not completion |
| Setup, rejected credential repair, cost confirmation, failure-injected guided chain | [Journey results](offline-journeys.json) | Passed; Enter-only chaos chain saves a PRD, opens and leaves its reader |
| F1, Ctrl+P, Ctrl+G, idle Ctrl+C | [Keys and first-screen text](keys.json) | Passed at 80×24 and 120×36 |
| Local references, image alt text, external URLs | [Link results and exact scope](links.json) | No missing checked paths or image alt text; all checked URLs returned 200 |

The review kit's process/state harness was reused with recording and raster capture disabled. These checks produce text/JSON transcripts, not new media. The first healthy-provider attempt at the chaos helper reached the saved PRD but could not satisfy the failure-injection assertion; the corrected `chaos-chain` fixture passed. An initial keyboard helper used the wrong structural state ID; the corrected surface assertions passed. Neither harness mismatch establishes an application defect.

Coverage limits: no paid-provider calls, fresh Linux execution, successful isolated Homebrew installation, physical native-terminal capture or human screen-reader session. Runtime smoke uses bounded one-round/generation settings where supplied; it does not remeasure default-roster live prices. Published version checks use [latest release metadata](https://api.github.com/repos/shoemoney/squad/releases/latest) and the [published formula](https://raw.githubusercontent.com/shoemoney/homebrew-tap/main/Formula/squad.rb).

The dedicated `~/squad-targets/readme` build directory and the fresh source clone were removed after verification. No service was stopped.

## 🔄 Second-pass provenance

The earlier transcripts are historical first-pass evidence. The updated branch merges current integration with both documentation branches. Fresh second-pass results are stored with the `refresh-` prefix; a historical pass is not represented as a fresh run.

### 🎬 Second-pass layout and recordings

All four current README Mermaid blocks rendered successfully with mermaid-cli and the installed Chrome headless shell. The mindmap PNG was inspected. Light and dark local Markdown simulations were inspected at phone width; their page scroll widths equal the viewport. This is a simulation, not proof of the GitHub renderer: independent rendered-page review subsequently completed three rounds, with the limits recorded below. Tables live inside details wrappers. The new media paths and alt text were checked; [recording provenance](../media/v0.9.0/index.md) distinguishes fixture footage from the separate [real-run ledger figures](../live-run-costs.md).

Fresh published macOS installer and archive runs passed. The isolated Homebrew attempt again hit its inherited sandbox restriction. Linux execution remains unavailable on this host, so Linux and successful Homebrew execution remain unverified. The `refresh-` transcripts preserve these attempts.

### ✅ Current branch verification complete

| Fresh check | Result | Evidence |
|:--|:--|:--|
| Native review-state release build | Passed | [Binary hash and source](refresh-build.json) |
| Guided chain, setup, credential repair, cost approval | Passed | [Journeys](refresh-offline-journeys.json) |
| Keyboard contracts at both tested sizes | Passed | [Keys](refresh-keys.json) |
| Current version, mode inventory, CLI/MCP help | Passed | [CLI transcript](refresh-branch-offline.txt) |
| Fresh-HOME locked source install | Passed; version and help exit 0 | [Source install](refresh-source.txt) |
| Published macOS installer and archive | Passed | [Installer](refresh-macos-installer.txt), [archive](refresh-macos-archive.txt) |
| Isolated Homebrew | Sandbox failure; unverified | [Attempt](refresh-macos-homebrew.txt) |

The dedicated build directory was removed after these checks. Linux execution remains unverified on this host. Rendered GitHub review subsequently completed three rounds; see the closeout and remaining limits below.

## 🏁 Rendered review closeout

Three independent rendered-review rounds completed. [Final response and residual limits](../reports/updatedocs/response-round-3.md). Installation, disclosures, diagrams and reviewed links pass within the recorded scope; wide terminal media remains difficult to inspect inline on phones. A final small opening-height adjustment has only a local light/dark simulation, not a fourth independent GitHub review. Polling stopped at the requested three-round limit.
