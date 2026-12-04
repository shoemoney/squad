# Squad 1.0.0 release notes — draft

Squad brings several language models into a terminal room to work on a question or plan. You can compare their answers, ask them to find weaknesses, revise the result and save a document. Guided menus help you choose the next step, while commands and the tool server let you use the same work from scripts and coding tools.

The release number is the target in [the release runbook](RELEASING.md); the previous stable baseline is recorded in [the changelog](../../CHANGELOG.md#080---2026-12-02). This draft describes implemented changes, not a claim that publication or product acceptance has finished. It was reconciled with the published [beta notes](https://github.com/shoemoney/squad/releases/tag/v0.9.0-beta.1) and the beta and Unreleased sections of [CHANGELOG.md](../../CHANGELOG.md).

## What you can do since the previous stable release

- **Keep a plan moving after a failure.** Retain completed work across checked retries, resume with the room's saved roster and use eligible replacement models. Context and budget refusals explain available repairs, including bounded summaries and staged document generation. Free-roster recovery checks the judge as well as the participants. See the beta Fixed entries in [CHANGELOG.md](../../CHANGELOG.md).
- **Read and save the answer.** Saved results put the answer first, disclose failed replies and keep supporting run details available. The document reader stops at the end and supports navigation through long prose, code and tables. Literal paths, links and quoted material survive rendering. See the beta Fixed entries in [CHANGELOG.md](../../CHANGELOG.md).
- **Get help where you are.** Contextual help stays open through background checks and returns to the existing selection. Guided menus retain their choices; cancellation preserves partial work and recovery choices. See the beta Changed entries in [CHANGELOG.md](../../CHANGELOG.md).
- **Use scripts and coding tools.** Headless commands separate human results from explicit protocol JSON. Shell completions, a manual page, clearer doctor checks and a generated CLI reference make the command interface easier to discover. The tool server returns public reports and structured refusals and cleans up cancelled work. See the Unreleased and beta sections in [CHANGELOG.md](../../CHANGELOG.md).
- **Understand provider failures and costs.** Responses retain reported charges and usage details, including failed requests; routing checks structured-output support, honors cooldowns and redacts credentials from failed-response metadata. These changes have offline contract fixtures, not a new live-provider quality claim. See Unreleased in [CHANGELOG.md](../../CHANGELOG.md).

## Install or upgrade after publication

Check the release page and the tap's merged formula before using these stable commands. A successful release upload alone does not mean the Homebrew update has merged.

```bash
curl -qfsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
squad --version
```

```bash
brew install shoemoney/tap/squad
# Existing Homebrew installation:
brew update
brew upgrade squad
squad --version
```

Expect the version prepared by the [tag-day checklist](RELEASING.md). Close Squad and back up its data directory before upgrading. Application writer warnings and SQLite schema compatibility are separate; see [data compatibility](../data-compatibility.md) and [installation instructions](../install.md). An OpenRouter key is required even for free models; no provider calls were made for this release-mechanics rehearsal.

## Known limitations

- **to confirm at tag time:** archives cover Apple Silicon macOS and GNU Linux x64; other platforms have no prebuilt release. The Linux glibc minimum is **2.35**, specified in [installation prerequisites](../install.md#-before-you-start) and checked in the [release runbook](RELEASING.md).
- **Sessions:** the picker supports `r` to rename and `d`/Delete to open a Keep-default deletion dialog; shell equivalents are `squad sessions rename` and `squad sessions delete`. These controls are implemented in `crates/squad-tui/src/session_picker.rs` and `crates/squad-cli/src/sessions.rs`. The only-session deletion journey still needs its final release acceptance check. See [session management](../session-management.md).
- **to confirm at tag time:** human screen-reader and broader native-terminal verification remain incomplete; see the [existing candidate notes](notes-v1.0.0.md#upgrade-and-limitations).
- **to confirm at tag time:** context limits, invalid responses, rate limits, model availability and spending caps can prevent completion. Summaries reduce coverage, and model agreement does not establish correctness. See the [existing candidate limitations](notes-v1.0.0.md#upgrade-and-limitations).
- **to confirm at tag time:** failover is selective; peer ballots retain their assigned voter and Tune retains its executor. See the [existing candidate notes](notes-v1.0.0.md#upgrade-and-limitations) and beta fixes in [CHANGELOG.md](../../CHANGELOG.md).
- **to confirm at tag time:** the stable release and the Homebrew tap PR require public acceptance on the exact tag; offline fixtures and this Mac's local formula rehearsal do not establish live model quality or Linux installation success. See [RELEASING.md](RELEASING.md).
