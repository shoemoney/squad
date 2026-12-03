# ✅ Documentation verification

Checked on Apple silicon macOS on 2026-12-02. This is evidence for the documentation work, not a release certification.

## 📦 Published install attempts

Each attempt uses a new temporary HOME and download directory, an explicit clean environment, and no user credential/config files.

| Method | Transcript | Result |
|:--|:--|:--|
| Published installer, macOS arm64 | [Transcript](macos-installer.txt) | Installed v0.8.0; version and help ran |
| Published archive, macOS arm64 | [Transcript](macos-archive.txt) | SHA-256 passed; installed v0.8.0; version and help ran |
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

The README reuses the existing v0.8.0 hero, chain and guided-start recordings. Captions describe only their demonstrated flow and identify synthetic offline responses. [Existing provenance](../reports/recordings-evidence/round-7/index.md). No new recording was made for this documentation work.
