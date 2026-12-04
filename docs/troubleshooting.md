# 🔧 Troubleshooting: message → meaning → next step

[Install](install.md) · [First result](getting-started.md) · [Prices and limits](pricing-and-limits.md)

## 🧰 Start with an offline check

```bash
squad doctor
```

> 👀 **You should see:** configuration paths, local storage/terminal checks and a next-step instruction. On a fresh install without a key, failure is expected. This command stays offline and does not prove that a provider will answer.

## 🔐 Setup and credentials

Text in backticks is copied from source. `{path}`, `{line}` and other braces mark runtime values, not text to type. The table uses the exact relevant message where a longer diagnostic adds details.

| Message | Meaning | One thing to do |
|:--|:--|:--|
| `OPENROUTER_API_KEY is required. Add it to .env or the process environment.` | No effective key | 🔑 Run `squad setup` in a terminal. |
| `OPENROUTER_API_KEY is a placeholder or contains whitespace/control characters; replace it with your key.` | The configured value is not usable | 🔑 Replace it with the actual key through setup. |
| `Environment file not found: {path}.` | Explicit file is absent | 📁 Correct the `--env-file` path. |
| `Cannot read environment file: {path}.` | Selected file cannot be read | 🔓 Give your user read access to that file. |
| `Invalid environment file: {path}, line {line}.` | Dotenv syntax is invalid | ✏️ Fix the named line. |
| `This input file cannot store private settings. Choose another file or continue session-only.` | Null-file input cannot save credentials | 📁 Press `p` at destination choices and choose a writable settings file. |
| `Choose a regular settings file, or continue session-only.` | Destination is a directory or special file | 📁 Choose a regular file with `p`. |
| `The settings file is read-only. Choose another file or continue session-only.` | Existing file refuses saving | 🧠 Press `s` to continue session-only. |
| `The settings directory is read-only. Choose another file or continue session-only.` | Parent permissions block writing | 📁 Choose a writable file with `p`. |
| `The parent path is not a directory. Choose another file or continue session-only.` | A parent component is a file | 📁 Choose a different destination with `p`. |
| `The existing settings file cannot be read to preserve its current settings. Choose another file or continue session-only.` | Setup cannot preserve existing settings safely | 📁 Choose a readable, writable destination with `p`. |
| `Cannot create and atomically replace a private write-check file in the settings directory. Choose another file or continue session-only.` | Parent write/rename probe failed | 🧠 Choose `s` for session-only setup. |
| `No usable models right now` | Approved scan found no eligible models | 💾 Choose `s` to save the key and try later, if the labelled save row is offered. |
| `OpenRouter reports that this account's daily free-model quota is exhausted.` | Account-wide provider free quota is used | ⏳ Use the displayed save-and-try-later action and retry after the shown reset. |
| `This key has no paid credits. Add credits at OpenRouter or enter a funded key, then check it to review the paid scan price. Esc opens Quit setup. Nothing is saved yet.` | Paid option needs a funded key | ↩️ Press Esc and choose the labelled exit if you want to stay free. |
| `Model prices could not be loaded. No model checks were sent. Enter retries; Esc opens Quit setup.` | Catalog lookup failed before checks | 🌐 Restore connectivity, then press Enter. |

Setup checks its destination before downloading model metadata. A typed/validated key is saved only by finishing setup or the labelled **Save my key and try again later** action. `q`/Esc/Ctrl+C do not save it. [Quota choices and keys](getting-started.md#-when-the-free-daily-quota-runs-out).

## 💰 Work, storage and terminal errors

| Message | Meaning | One thing to do |
|:--|:--|:--|
| `Daily max of ${max} reached. Raise SQUAD_DAILY_MAX_USD or wait until tomorrow.` | Daily ledger cannot admit this work | 🎛️ Select an offered cheaper/smaller option. |
| `This step may cost up to ${maximum}; ${remaining} is left of today's ${limit} limit.` | Saved follow-up does not fit as requested | 🎛️ Choose the preselected fitting version or cheaper models. |
| `Cannot price {target} ({model}) for {kind}: {cause}. A worst-case reservation requires both input and output prices. Choose a model with published prices, or cancel.` | `COST_UNKNOWN`: a safe bound is unavailable | 🎛️ Select a model with known published prices. |
| `Confirmation required. Re-run with --yes in noninteractive mode.` | Headless work needs explicit approval | 💰 Review the quote, then rerun with `--yes` only if approved. |
| `Room main is already open in another squad process (pid {pid}).` | Another process owns the session | 🔒 Close that process normally. |
| `Data directory is not writable: {path}.` | Data root cannot be written | 📁 Relaunch with a writable `--data-dir`. |
| `Cannot resolve data directory without HOME; set SQUAD_DATA_DIR or --data-dir.` | No default data location | 📁 Supply `--data-dir` explicitly. |
| ``Setup requires a terminal. Run `squad setup` in an interactive terminal to configure OPENROUTER_API_KEY.`` | Setup was launched through redirected input/output | 🖥️ Run setup in an interactive terminal. |
| `Terminal too small: needs 80×24, has {width}×{height}. Resize to continue, or Ctrl+C to quit.` | Window cannot show the room | 🖥️ Enlarge it to at least 80×24. Active-work controls can replace the quit wording. |
| `Paste refused: the draft would be {bytes} bytes and the limit is {limit}. Nothing was inserted.` | Paste would exceed the draft bound | ✂️ Reduce the pasted text. |
| `Automatic Patch failover stopped: no untried eligible replacement remains in the admitted price class. Change models; the saved plan and findings are kept.` | Bounded replacements are exhausted | 🎛️ Choose the offered model repair. |

HTTP 401, 429 and 5xx details are provider-supplied and can vary. A rejected key needs replacement; a rate limit needs the shown wait/reset; a failed model may need replacement. Do not treat those status codes as a fixed Squad message. For `CONTEXT_TOO_LARGE`, choose the offered checked summary or a fitting roster. Keep completed work after a save error and retry `/save <writable-path>`.

## 📦 Installer recovery

| Exact message or template | Meaning | One thing to do |
|:--|:--|:--|
| `This looks like a musl system (for example Alpine).` | Installer found a musl loader; this can also happen on glibc hosts with musl installed alongside it | 📥 On a glibc host use the verified manual GNU archive route; on musl use a supported glibc OS. |
| `HOME is not set. Choose a directory: --dir <path> or SQUAD_INSTALL_DIR.` | No default binary destination | 📁 Supply `--dir` explicitly. |
| `install directory resolves to /; choose another with --dir.` | Destination becomes filesystem root | 📁 Choose a user-owned directory. |
| `{dir} is not writable. Choose another directory with --dir <path>; the installer never uses sudo.` | Binary destination rejects writes | 📁 Rerun with `--dir "$HOME/bin"`. |
| `{dest} is a directory. Choose another --dir <path> or move that directory aside, then retry. Nothing was installed.` | A directory blocks the binary filename | 📁 Choose another install directory. |
| `invalid SHA-256 checksum in the release sidecar. Nothing was installed. Retry the download or choose another --version <tag>.` | Sidecar is malformed | 📥 Retry from the trusted release source. |
| `checksum mismatch for {archive} (expected {want}, got {got}). Nothing was installed. Retry with a trusted release source or choose another --version <tag>; do not bypass verification.` | Download integrity failed | 📥 Download again from the trusted source. |
| `could not create a temporary directory. Set TMPDIR to a writable directory and retry. Nothing was installed.` | Temporary storage is unavailable | 📁 Set `TMPDIR` to a writable directory. |

Missing-tool errors name the needed package; install the [prerequisites](install.md#-before-you-start). Download errors name the failed URL; check the published release tag and connection. For shell `squad: command not found`, apply the installer's printed PATH instruction. The binary installer checks its destination after downloading; setup's earlier destination check concerns settings, not the executable.

<details>
<summary>🔎 Sources and upgrade recovery</summary>

Messages are from [configuration](../crates/squad-protocol/src/config.rs), [setup destination](../crates/squad-cli/src/wizard/setup_destination.rs), [quota](../crates/squad-cli/src/wizard/quota.rs), [unavailable choices](../crates/squad-cli/src/wizard/unavailable.rs), [wizard](../crates/squad-cli/src/wizard.rs), [admission](../crates/squad-core/src/router/bounds.rs), [budget recovery](../crates/squad-core/src/router/budget_recovery.rs), [terminal screens](../crates/squad-tui/src/screens.rs), and [installer](../install.sh).

Before upgrading, close Squad and back up the entire data root. Older binaries reject newer database schemas; keep the pre-upgrade copy if rollback may be needed. Do not delete a live session lock or modify a database to bypass admission.

</details>

**Next:** 🔧 apply the row's fix · ❔ open F1 help on the stopped screen · 🚪 use its labelled Back/Exit without starting more work. [Report a bug](https://github.com/shoemoney/squad/issues) with version and redacted diagnostics, never a key or `.env`.
