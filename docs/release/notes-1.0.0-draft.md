# Squad 1.0.0 release notes — draft

Squad brings several language models into a terminal room to work on a question or plan. You can compare their answers, ask them to find weaknesses, revise the result and save a document. Guided menus help you choose the next step, while commands and the tool server let you use the same work from scripts and coding tools.

The release number is the target in [the release runbook](RELEASING.md); the previous stable baseline is recorded in [the changelog](../../CHANGELOG.md#080---2026-12-02). This draft describes implemented changes, not a claim that publication or product acceptance has finished. It was reconciled with the published [beta notes](https://github.com/shoemoney/squad/releases/tag/v0.9.0-beta.1) and the candidate and beta sections of [CHANGELOG.md](../../CHANGELOG.md).

## What you can do since the previous stable release

- **Keep a plan moving after a failure.** Retain completed work across checked retries, resume with the room's saved roster and use eligible replacement models. Context and budget refusals explain available repairs, including bounded summaries and staged document generation. Free-roster recovery checks the judge as well as the participants. See the beta Fixed entries in [CHANGELOG.md](../../CHANGELOG.md).
- **Read and save the answer.** Saved results put the answer first, disclose failed replies and keep supporting run details available. The document reader stops at the end and supports navigation through long prose, code and tables. Literal paths, links and quoted material survive rendering. See the beta Fixed entries in [CHANGELOG.md](../../CHANGELOG.md).
- **Get help where you are.** Contextual help stays open through background checks and returns to the existing selection. Guided menus retain their choices; cancellation preserves partial work and recovery choices. See the beta Changed entries in [CHANGELOG.md](../../CHANGELOG.md).
- **Use scripts and coding tools.** Headless commands separate human results from explicit protocol JSON. Shell completions, a manual page, clearer doctor checks and a generated CLI reference make the command interface easier to discover. The tool server returns public reports and structured refusals and cleans up cancelled work. See the candidate and beta sections in [CHANGELOG.md](../../CHANGELOG.md).
- **Understand provider failures and costs.** Responses retain reported charges and usage details, including failed requests; routing checks structured-output support, honors cooldowns and redacts credentials from failed-response metadata. These changes have offline contract fixtures, not a new live-provider quality claim. See the candidate section in [CHANGELOG.md](../../CHANGELOG.md).

The [macOS rehearsal](../reports/v1.0.0-release-rehearsal-macos.md) records the measured local packaging checks and the failing full acceptance gate. No published 1.0.0 download or tap update was tested.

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

## 💾 Upgrade from v0.9.0-beta.1

**Planned for the unreleased 1.0 candidate: saved-data versions 26 or 27 become 28.** <!-- pending: schema-28 -->
Each call’s settled charge is stored as one whole-number amount in millionths of a dollar, with provider receipts kept separately from estimates. <!-- pending: schema-28 -->
A replaced tournament seat no longer blocks its replacement. <!-- pending: schema-28 -->

1. **Before upgrading, close every Squad process, including MCP servers.** Opening the updated candidate saves a private recovery copy before the first incompatible write and upgrades versions 26 or 27 to 28. <!-- pending: schema-28 --> The copy covers this session database, not settings or exports. <!-- pending: schema-28 -->
2. **Identify the exact recovery file printed by the upgrade notice.** It is `<data-dir>/sessions/<UUID>/squad.db.recovery-v26-before-v28-<nonce>.db` or `squad.db.recovery-v27-before-v28-<nonce>.db` in that same session folder. <!-- pending: schema-28 --> The old version in the filename determines which older build can read it; a normal successful reopen does not create another migration copy. <!-- pending: schema-28 -->
3. **To roll back, close all Squad processes again and keep the full upgraded root unchanged for later results and billing reconciliation.** Make a separate rollback root; substitute your absolute paths, full session UUID and exact recovery filename below. <!-- pending: schema-28 -->

   ```bash
   DATA='/absolute/path/to/upgraded-data'
   ROLLBACK='/absolute/path/to/rollback-data'
   SESSION='full-session-UUID'
   RECOVERY='squad.db.recovery-v26-before-v28-exact-nonce.db'
   test -d "$DATA/sessions/$SESSION" && test ! -e "$ROLLBACK" &&
     cp -Rp "$DATA" "$ROLLBACK"
   ```

   **You should see:** no error; the new rollback directory contains a copy of the upgraded root, while the original stays unchanged. Do not proceed if the copy fails or the destination already existed.
4. **In the separate copy only, move the upgraded database and all SQLite sidecars aside, then restore the named recovery image as `squad.db`.** Keep the original recovery file and mode `0600`; never lower `user_version`. <!-- pending: schema-28 -->

   ```bash
   (
     set -eu
     cd "$ROLLBACK/sessions/$SESSION"
     test -f "$RECOVERY"
     mkdir rollback-safety
     for suffix in '' -wal -shm -journal; do
       if [ -e "squad.db$suffix" ]; then
         mv "squad.db$suffix" rollback-safety/
       fi
     done
     cp -p "$RECOVERY" squad.db
     chmod 600 squad.db
     cmp "$RECOVERY" squad.db
     ls -l squad.db "$RECOVERY"
   )
   ```

   **You should see:** `cmp` prints nothing, and `ls` shows both files; the restored `squad.db` starts with `-rw-------`. The safety folder holds the upgraded database and any sidecars that existed. <!-- pending: schema-28 --> Repeat in the separate copy for each session you need to restore. <!-- pending: schema-28 -->
5. **Use a compatible older executable to open the separate rollback root.** For a version-26 recovery image, use v0.9.0-beta.1; version 27 needs a version-27-compatible build, not the beta. <!-- pending: schema-28 --> With that older executable selected on PATH, run:

   ```bash
   squad --data-dir "$ROLLBACK" -r "$SESSION"
   ```

   **You should see:** the session at its pre-upgrade snapshot; later changes are absent there and remain in the untouched upgraded root. <!-- pending: schema-28 --> Neither the beta nor a version-27-only build can open the upgraded version-28 database. <!-- pending: schema-28 -->

Explicit model settings and saved rosters stay in use; existing settings and keys need no format change or move. Session-only keys must be supplied again after exit. With no explicit judge setting, the default judge is the free Ernie model; paid setup starts with Mid-price and offers Cheap and Premium. The writer-version warning is advisory and cannot reverse a database upgrade.

The default data root is `~/Library/Application Support/squad` on macOS or `~/.local/share/squad` on Linux; use your actual root if overridden by `--data-dir`, `SQUAD_DATA_DIR` or `XDG_DATA_HOME`.
If `fix/v1.0.0-paid-tournament-stall` is integrated, use that updated build for its new tournament recovery actions; older schema-27 builds can omit mapped round feedback or reject those saved choices. <!-- pending: schema-28 --> <!-- pending: fix/v1.0.0-paid-tournament-stall -->
See [data compatibility](../data-compatibility.md) and [session controls](../session-management.md) for the shared upgrade and recovery guidance.

## Known limitations

- Archives cover Apple Silicon macOS and GNU Linux x64; other platforms have no prebuilt release. The Linux glibc minimum is **2.35**, specified in [installation prerequisites](../install.md#-before-you-start) and checked in the [release runbook](RELEASING.md).
- Session rename and deletion are implemented in this candidate. Use the exact candidate acceptance report to assess their coverage; older beta reports do not describe the current implementation.
- Human screen-reader and broader native-terminal verification remain incomplete; see the [existing candidate notes](notes-v1.0.0.md#upgrade-and-limitations).
- Context limits, invalid responses, rate limits, model availability and spending caps can prevent completion. Summaries reduce coverage, and model agreement does not establish correctness. See the [existing candidate limitations](notes-v1.0.0.md#upgrade-and-limitations).
- Failover is selective; peer ballots retain their assigned voter and Tune retains its executor. See the [existing candidate notes](notes-v1.0.0.md#upgrade-and-limitations) and beta fixes in [CHANGELOG.md](../../CHANGELOG.md).
- The stable release and the Homebrew tap PR require public acceptance on the exact tag; offline fixtures and a local Mac formula rehearsal do not establish live model quality or acceptance of published artifacts. Linux rehearsal results apply only to the source and artifacts recorded in that report. See [RELEASING.md](RELEASING.md).
