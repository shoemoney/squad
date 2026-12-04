# 🧩 Prompt pack

The registered templates and compositions live in [`manifest.json`](../crates/squad-core/prompts/manifest.json). Defaults are embedded by [`embedded.rs`](../crates/squad-core/src/prompts/embedded.rs). The [specification](prd/09-prompt-pack.md) retains the design background; the registry and implementation define the current inventory.

## 🧱 Ownership and flow

```mermaid
flowchart LR
    Work[Authorized work inputs] --> Pack[Core prompt composition]
    Embedded[Embedded defaults] --> Pack
    Override[Validated local overrides] --> Pack
    Pack --> Renderer[PromptRenderer capability]
    Renderer --> Executor[Agents executor]
    Executor --> Provider[Provider request]
```

| Crate | Responsibility |
|---|---|
| `squad-protocol` | Work types, output contracts and renderer/reader capabilities |
| `squad-core` | Pack loading, composition, per-mode input projection and frozen prompt references |
| `squad-store` | Persisted work and provenance |
| `squad-agents` | Context assembly and provider execution through capabilities |

See [`prompts/`](../crates/squad-core/src/prompts/), [`capabilities.rs`](../crates/squad-protocol/src/capabilities.rs) and [`context.rs`](../crates/squad-agents/src/context.rs).

## 📂 Loading and overrides

[`load.rs`](../crates/squad-core/src/prompts/load.rs) implements the loading contract:

- 📦 `PromptPack::embedded()` uses defaults without consulting the override environment.
- 📁 `PromptPack::load()` reads optional UTF-8 overrides from `SQUAD_PROMPTS_DIR`.
- 🧾 Only registered filenames are read. Missing individual files retain defaults; other read errors fail loading.
- 🔒 An override manifest cannot change registered contracts.
- ✅ Template placeholder sets are validated. Duplicate registrations, missing embedded defaults and inventory mismatches fail loading.
- 🧩 Compositions validate declared user/system placeholders and registered repair composition where present.

## 🔎 Changing a template

1. 🧭 Find its registration and compositions in the manifest.
2. ✏️ Keep the declared placeholders and authorized input projection intact.
3. 🧪 Review the corresponding `inputs_*.rs` mapping and prompt-request tests under [`squad-core/tests`](../crates/squad-core/tests/).
4. 🔐 Check role projection and visibility in [`squad-agents`](../crates/squad-agents/src/context.rs).
5. 💾 Preserve frozen references and provenance used by resumed work.

<details>
<summary>📚 Finding per-mode contracts</summary>

Use the registry rather than a copied template count or output-budget table. Mode modules under [`squad-protocol/src`](../crates/squad-protocol/src/) define output validation; [`constants.rs`](../crates/squad-protocol/src/constants.rs) defines shared limits. [`render.rs`](../crates/squad-core/src/prompts/render.rs) owns template rendering and placeholder validation. Future work belongs in [ROADMAP](../ROADMAP.md).

</details>

## 💸 Spending defaults

| Setting | Default | Meaning |
|:--|--:|:--|
| `SQUAD_DAILY_MAX_USD` | `$150` | Daily admission limit |
| `SQUAD_DEBATE_CONFIRM_USD` | `$2` | Expected-cost threshold for confirmation |

The daily limit applies to one saved session and resets each local calendar day; a new session has its own ledger. These defaults come from [`constants.rs`](../crates/squad-protocol/src/constants.rs); prompt overrides do not change them.
