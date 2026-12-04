# ✅ First-result checklist

[Full walkthrough](getting-started.md) · [Install](install.md) · [Recovery](troubleshooting.md)

## 🔐 Choose a key-entry route

1. **Recommended:** `squad setup` uses masked key entry and saves privately when you finish.
2. **Session only:** use the [hidden prompt](getting-started.md#-keep-your-key-out-of-shell-history); never paste the key into a command.
3. **Private settings file:** use `squad setup --env-file /absolute/private/squad.conf` and reuse the path, not the key, in client commands.

## 🧰 Prerequisites

- 📦 A supported binary and the [platform prerequisites](install.md#-before-you-start).
- 🖥️ An interactive terminal at least **80×24**.
- 🔑 An OpenRouter key, including for free models.
- 💰 A deliberate choice of free or paid models and a spending limit.

## 🏁 Walk from nothing to a saved file

| Done | Check | You should see / do next |
|:--|:--|:--|
| ☐ | 📦 Install and check version/help | Successful checksum, install path, version and help; use release-matching guidance if the installed screens differ |
| ☐ | 📁 Start `squad setup` | Settings destination checked before network model lookup; if invalid, Enter/s session-only, p writable file, q/Esc exit |
| ☐ | 🔑 Paste key, Enter | Validation without saving; F1 help, Esc Quit setup choices |
| ☐ | 🆓 Choose scan | When consent is offered, Enter/f free; a approves the paid bound. Free-only keys can start free checks directly |
| ☐ | 🎛️ Review members and judge | Free roster and free judge, or deliberately selected paid class: 1 Cheap, 2 Mid-price, 3 Premium |
| ☐ | 💾 Finish setup with Enter | Explicit save of key/roster; session-only keeps the key in memory |
| ☐ | 🧱 Choose Build a plan → Tournament | Arrows and Enter; type a small brief and review participants |
| ☐ | 💰 Review quote | Likely, maximum and remaining budget; Enter runs the selected affordable action, Esc goes back |
| ☐ | 📝 Wait for completion and save | Result filename and Now what? menu; resolve any save failure before counting the file as saved |
| ☐ | 📖 Read the result | Inspect the saved text and any partial/failure disclosure |
| ☐ | 🚪 Finish deliberately | Continue a quoted follow-up, go back, or quit when idle |

```mermaid
flowchart LR
    A[Install] --> B[Check destination]
    B --> C[Validate key]
    C --> D[Choose scan and roster]
    D --> E[Explicit finish setup]
    E --> F[Review task quote]
    F --> G[Run inside limit]
    G --> H[Read saved file]
```

## 🛟 If a step stops

| Stop | Available path |
|:--|:--|
| 📁 Cannot save settings | Enter/s session-only, p choose file, q/Esc exit |
| 🆓 No usable free models | Enter/s save key and try later, p paid consent, q/Esc quit without saving; F1/? help |
| 💰 Work exceeds budget | Choose the offered cheaper/smaller version; deliberately select a limit change only if wanted; Esc returns |
| 📚 Context too large | Use the offered checked summary or a suitable roster, or return to edit |
| 📝 Result write failure | Keep completed work and retry saving to a writable path |

Esc, quitting and Ctrl+C never save an uncommitted setup key. The **Save my key and try again later** row is a labelled save action, including when Enter selects it. Enter does not silently change price class or raise the spending limit.

<details>
<summary>🧪 Maintainer checks behind this checklist</summary>

Source contracts live in [wizard orchestration](../crates/squad-cli/src/wizard.rs), [destination checks](../crates/squad-cli/src/wizard/setup_destination.rs), [unavailable-model decisions](../crates/squad-cli/src/wizard/unavailable.rs), [PTY regressions](../crates/squad-cli/tests/pty.rs), [picker tests](../crates/squad-tui/tests/picker_current_status.rs), and [admission](../crates/squad-core/src/router/bounds.rs). These sources were read, not freshly compiled in this documentation pass. Published-release installation was exercised separately in [the install matrix](install-proof/README.md).

`squad doctor --setup-status` appends one stable status: `SQUAD_DOCTOR_STATUS=ready`, `missing_api_key`, or `failed` with the same prefix. It is offline and cannot be combined with `--online`. Its branch tests are in [doctor.rs](../crates/squad-cli/tests/doctor.rs); do not infer provider readiness from an offline pass.

</details>

**Next:** 🚀 [walk through setup](getting-started.md) · 🔧 [resolve the stopped step](troubleshooting.md) · ⏹️ stop with your existing files preserved.
