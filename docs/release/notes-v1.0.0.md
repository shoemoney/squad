# Squad 1.0.0 — draft

**Unreleased candidate draft.** Installation instructions refer to published releases; this candidate is not yet published. The [macOS rehearsal](../reports/v1.0.0-release-rehearsal-macos.md) records clean installer/archive and local Homebrew results. These receipts came from the rehearsal branch, whose build identifies itself as 1.0.0; importing its documentation does not change this branch’s package version. Full acceptance remains failing; these checks do not authorize publication.

This candidate improves setup, spending reviews, recovery and saved results since v0.9.0-beta.1.

## 🔑 First run and setup

- Find cost and budget help more easily and avoid duplicate checks when a member and judge use the same model.
- Start guided setup with an existing environment key, choose a writable or session-only settings destination, and see current model availability instead of stale successes.
- Approve paid model checks before they run and save your key only by completing setup or choosing the explicit save-for-later action.

## 💰 Money and limits

- Keep provider-reported charges for failed replies and model checks.
- See the outcome and reported cost of `squad run plan` and `squad catalog prove`.
- Run an explicitly free Census even when paid work has reached its cap.
- Review the paid chain before starting and see each stage’s likely price and maximum.
- Keep your selected paid models when you choose to review and approve each stage separately.
- Approve a follow-up at the price shown.
- Ask for approval again if its input or price changes.

## 🧭 The guided chain

- After a restart or model change, keep the reviewed retry and cancel choices.
- Wait until a replacement model’s full reply is saved before marking Patch as failed.
- Try other eligible Patch models without repeating models that already failed on the same input.
- Remove completed or outdated recovery prompts and show the current problem first.
- Accept quoted attack evidence despite harmless formatting changes.
- Reject invented quotations and update retry instructions to request a valid quotation.
- Keep completed PRD outlines after a restart or judge failure.
- If no suitable judge can combine the outlines, assemble them locally and say so.

## 📝 PRD quality

- Keep your original request and revised plan when writing the product requirements document (PRD).
- Check for missing requested features and tasks that depend on another task’s output; list gaps that remain.
- Check that final tasks match earlier proposed fixes, risks, open questions and stated prerequisites.
- Keep old review findings as history and leave undecided choices open.
- Limit PRD repairs to the retries already allowed.
- Do not turn one planner’s suggestion into a requirement when it conflicts with your request.

## 📄 Results and saved documents

- Show readable command results by default; use `--json` for machine-readable records.
- Keep literal links and code fences in saved output.
- Count only results the run accepted, and show which Negative Nancy stage recorded each finding.
- When Crosscheck has no proposed fix, say so instead of repeating the risk as though it were a fix.

## 🎛️ Modes

- Preserve Forecast rules and dates across restart.
- Keep Grill constraints when rebuilding the plan.
- Keep Tune’s proposed and winning prompts in readable output.
- Explain how to recover if Tune’s saved history is damaged.
- Treat cut-off negotiations as incomplete.
- Keep separator lines in pasted mode input.
- If Probe or Negotiate needs more models, offer model selection before retrying.

## 🗂️ Sessions

- Keep idle quit and active stop controls visible when resuming a room with compact start choices.

- Rename sessions or confirm deletion from the session picker and `squad sessions` commands.
- Keep saved files by default and retain external exports and daily spending when deleting a session.
- Refuse copied sessions whose saved identity does not match their folder.
- If deletion cannot safely record that a session is being removed, keep its data.
- Refuse deletion of an open session.
- Keep deleted sessions from being reopened by an earlier resume request.
- Restore saved models when resuming a session.

## 🔌 The tool server

- Close the room even when cancellation cleanup takes too long.
- Keep credentials out of child-process environment variables.
- Reject HTTP tokens containing spaces, control characters or non-ASCII characters.

## 📦 Install and platforms

- Generate Bash, Zsh and Fish completions with `squad completions` and a manual with `squad man`.
- Use `--version` to see the source commit, build date and target.
- Get clearer checks and fixes from `squad doctor`.
- Install on stock macOS without a separate xz command when tar already supports it, with clearer prerequisite errors and custom-path removal instructions.
- Download release archives for Apple Silicon macOS or GNU Linux x64, with platform prerequisites in the [installation guide](../install.md).
- Install the published stable release with `brew install shoemoney/tap/squad` after its formula update has merged, or use the [release installer instructions](../install.md).

## 🛡️ Reliability

- Wait for provider cooldowns and request structured replies only where the provider supports them.
- Hide credentials echoed in error details.
- Refuse sessions with incomplete saved history or damaged model selections instead of reopening inconsistent data.
- Reduce repeated work when resizing long conversations or reopening saved history.
- Reach reports, case cards, copying, streaming actions and contextual help with the advertised controls, and retain your result when cancelling a follow-up.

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

## Upgrade and limitations

- Follow the [beta upgrade and rollback steps](#-upgrade-from-v090-beta1) before opening saved sessions with the candidate.
- Resume the newest session with `squad -r`, or pass its identifier to resume a particular session.
- An OpenRouter key is required even for free models, and rate limits, availability, context limits and spending caps can still stop work.
- Review saved findings and unresolved criteria because model agreement and automated document checks do not establish correctness.
- Failover remains selective, with peer ballots retaining their assigned voter and Tune retaining its executor.
- Interactive plain mode is planned for the first release after 1.0.
- No prebuilt Intel Mac or Windows archive is supplied in 1.0.
- Linux ARM64 and static musl archives are planned for 2.0, not promised; no date is committed.
- Human screen-reader and broader native-terminal verification remain incomplete.
