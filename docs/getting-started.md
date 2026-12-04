# 🚀 From first launch to a saved result

The daily limit applies to one saved session and resets each local calendar day; a new session has its own ledger.

[Install](install.md) · [Pricing](pricing-and-limits.md) · [Recovery](troubleshooting.md)

## 🧰 Ready to begin

> 🆕 **Coming with the next batch:** approval requires a fresh press of the printed key. Enter with any modifier does nothing on a spending review. On a repair screen, Enter goes forward only while the price class is unchanged and no approval is attached. These are pending batch rules, not a claim about the checked release trunk. <!-- pending: next-batch-approval -->

- 📦 Install Squad and check `squad --version`. These instructions describe the 1.0 branch; earlier published releases can differ.
- 🖥️ Use an interactive terminal at least **80 columns × 24 rows**.
- 🔑 Create an [OpenRouter key](https://openrouter.ai/keys), even for free models. Free availability and provider quotas can stop a run.
- 💰 Choose your spending limit before starting. Paid work spends your OpenRouter credit.

```bash
squad setup
```

> 👀 **You should see:** the key-entry screen, or **Choose where to keep setup** if the settings destination is unusable. On this branch, a fresh bare `squad` also opens setup when no roster has been chosen, including when a key was supplied through the environment.

No key yet? From a source checkout with the pinned Rust toolchain, try the
[offline fixture](offline-fixture.md) with synthetic replies and prices:

```bash
cd /path/to/squad
scripts/offline-room.sh --scenario happy
```

The fixture supplies its own fake key and isolated settings; it does not validate
an OpenRouter key or demonstrate real model quality.

## 🔐 Keep your key out of shell history

Choose one route; never paste the key into a shell command or print it for checking.

1. **Recommended — masked setup:** run `squad setup` in a terminal, paste into its masked key field, choose your models and finish to save privately. Setup writes the settings file with owner-only permissions (`0600` on Unix).
2. **Session only — hidden prompt:** use Bash to read the key without echo, then pass it through the environment for that launch. The key is not part of the command saved in history; it leaves this subshell when Squad exits.

   ```bash
   bash -c 'set +x; IFS= read -r -s -p "OpenRouter key (hidden): " OPENROUTER_API_KEY </dev/tty || exit; printf "\n" >/dev/tty; export OPENROUTER_API_KEY; squad'
   ```

3. **Private settings file — useful for MCP:** choose an absolute path in a private directory and run `squad setup --env-file /absolute/private/squad.conf`. Setup saves the file privately after you finish. Reuse it with `squad --env-file /absolute/private/squad.conf mcp`; client arguments contain the file path, never the key. Keep the file out of version control and do not display its contents.

If an older setup screen fails, use the hidden prompt or a supported newer setup build; do not replace a key placeholder in a command line. `squad doctor` can check credential presence without displaying the key. Do not use shell tracing while handling credentials.

## 🧭 The first-run decision tree

```mermaid
flowchart TD
    Start[Launch setup] --> Destination[Choose writable settings or session only]
    Destination --> Key[Enter and validate key]
    Key --> Scan[Scan free models or explicitly approve paid scan]
    Scan --> Ready{Usable models?}
    Ready -->|Yes| Run[Finish setup, review quote and run]
    Run --> Saved[Saved result and next actions]
    Ready -->|No| Later[Try later, paid consent or quit]
```

## 🔐 Choose where the key lives

Setup tests the **settings-file destination before model information is downloaded or model checks begin**. It proves private create/write/rename access in the parent directory without writing the key. This is a setup check, separate from installing the binary.

| Screen | Default / next key | Alternative / way out |
|:--|:--|:--|
| 📁 **Choose where to keep setup** | `Enter` or `s`: Continue for this session only | `p`: type a writable settings-file path; `q`/`Esc`: exit |
| 🔑 **OpenRouter key** | Paste the key, then `Enter`: check this key | `Alt+O`: open the key page; `F1`: help; `Esc`: Quit setup choices |
| 🆓 **Scan models before choosing**, when offered | Fresh paid-capable key: `Enter`/`f` checks free models | `a`: approve the displayed paid scan; `Esc`/`q`: back to key |
| ✅ **Choose models** | Review checked members and judge; `Enter` finishes setup | Arrows move, `Space` toggles, `r` rescans, `Esc` goes back |

A validated key stays in memory until you **finish setup**, or explicitly select **Save my key and try again later**. Esc, quit and Ctrl+C do not save it. A quit confirmation defaults to continuing setup; choose its labelled exit to leave. Session-only setup never writes the credential and asks for it again after exit; it can retain nonsecret model IDs in the session.

A free-only key can proceed directly into free checks without the optional paid-scan consent screen. For a paid scan, read its **at most** price and checked scope before pressing `a`. After scanning, `1` chooses **Cheap**, `2` **Mid-price**, `3` **Premium**, and `f` **Free**. Fresh paid setup starts at Mid-price. Enter accepts the displayed selection; it does not choose a different price class. If the preset cannot supply its required ready models, setup explains that and waits for a deliberate alternative.

## 🆓 When the free daily quota runs out

The screen says **No usable models right now** and, for account quota evidence, **OpenRouter reports that this account's daily free-model quota is exhausted.** It shows the reset in local time when known. Ordinary rate limits are not presented as a daily quota reset.

| Control | What happens |
|:--|:--|
| 💾 **Enter / s**, preselected | **Save my key and try again later**: save only the validated key, preserve model settings, then exit. Run `squad` after the displayed reset. In session-only mode this instead says **Try later (key is not saved)**. |
| 💳 **p** | **Choose paid models**: opens fresh priced consent. A key without credits needs credits or a funded key before paid scanning. |
| 🚪 **q / Esc** | **Quit without saving the key**: leave settings unchanged. |
| ❔ **F1 / ?** | Open help without scanning or saving; `Esc` closes help first. |

These are three action rows plus help on this branch. There is no automatic paid fallback. If some free models still work, setup keeps those available rather than claiming every free model is blocked.

## 🏁 Make your first saved result

1. 🧱 In the room choose **Build a plan**, then **Tournament**, using arrows and `Enter`.
2. ✍️ Type a small question, for example “Design a local checklist app for one person.” Submit it and review the participant selection.
3. 💰 Read the checked summary, **likely** cost, **maximum** cost and remaining budget. In guided review, `Enter` accepts the highlighted run choice; `Esc` goes back. A limit refusal offers a smaller/cheaper choice or an explicitly selected limit change. Enter never approves admission estimates or reservations above the limit.
   Ordinary expert cost review preselects cancellation: Enter cancels and `y` approves. Guided checked review can select Run for Enter. See [what Enter approves](pricing-and-limits.md#price-controls).
4. ⏳ Let the contest finish. The result menu saves the result and shows its filename. If saving fails, use the offered retry or choose a writable path with `/save <path>`; do not treat an error as a saved file.
5. 📖 Choose the labelled read action to inspect the saved result. You already have your first saved output; continuing the chain is optional.

> 👀 **You should see:** a completed result, its saved path and **Now what?** choices. Provider failures or a budget stop can instead produce a partial result with recovery choices. Read that status before relying on the output.

<details>
<summary>🔁 Continue to a PRD</summary>

The guided chain offers **Blow it up**, **Patch the holes**, **Negative Nancy**, then **Write the PRD**. Each step uses saved material and has a fresh quote. Enter runs the highlighted step within the current limit. `q`/`Esc` returns to the result. **More actions** offers alternatives. A chain forecast is not a reservation or a promise that every stage fits; later stages are checked against their actual saved inputs.

</details>

## ⌨️ Keep these controls nearby

| Control | Effect |
|:--|:--|
| ❔ F1 | Context help; close help before choosing an action |
| 🧭 Ctrl+P | Command palette |
| 🎛️ Ctrl+G | Guided/expert presentation |
| 🛑 Ctrl+C | Cancel active work; when idle, exit. Read local confirmation/recovery choices |
| ↩️ Ctrl+J / Alt+Enter | Newline; Shift+Enter needs terminal keyboard support |

## 💾 Sessions and saved files

| Item | Location / control |
|:--|:--|
| 🍎 Default macOS data root | `~/Library/Application Support/squad` |
| 🐧 Default Linux data root | `~/.local/share/squad`; absolute `XDG_DATA_HOME` changes its base |
| 🛠️ Explicit root | `--data-dir` or `SQUAD_DATA_DIR` |
| 🗄️ Session database | `sessions/<session-id>/squad.db` under the data root |
| 📝 Result files | The result reader shows the actual path; `/save <path>` chooses a destination; PRD filenames end in `-prd.md` |

```bash
squad sessions
squad -r
```

> 👀 **You should see:** saved session IDs, then the newest resumed session. Bare `squad` starts a new session. Close Squad before backing up the whole data directory.

**Next:** 📖 read the saved file · 🔁 continue with the highlighted follow-up · 🚪 leave the result and exit when idle.
