# 💸 Know the price before you run

[First run](getting-started.md) · [Measured examples](costs.md) · [Recovery](troubleshooting.md)

## 🧰 What you need

Squad uses your OpenRouter key and credit. A free roster still needs a key and working free models. Catalog pricing determines whether a model is free; its name alone does not.

## 💰 Read the quote

| Display | Meaning |
|:--|:--|
| 🔮 **Likely / estimate** | Forecast for this work, not a guaranteed bill |
| 🧱 **At most / reserve** | Bounded work allowance, including supported retries and replacements |
| 🧮 **Remaining** | Today's limit minus known spend and pending reservations in this session |
| 🧾 **Actual** | Provider-reported cost used to settle the ledger |
| ⏳ **Pending / unknown** | Unsettled work; missing cost is not counted as zero |

Guided work shows likely and maximum cost before starting. The setup scan is different: its consent shows the **at most** bound, paid model/role scope and daily limit; it does not currently show a separate likely figure. Free checks show no charge. Reading catalog/key metadata is not a model generation; `/ping` and paid setup checks can generate billed replies.

```mermaid
flowchart TD
    A[Read quote and remaining budget] --> B{Likely work fits?}
    B -->|Yes| C[Choose highlighted run action]
    C --> D{Full maximum fits?}
    D -->|Yes| E[Run with quoted bounds]
    D -->|No| F[Run with disclosed remaining-budget cap]
    F --> G[Stop before exceeding cap; result may be partial]
    B -->|No| H[Choose smaller work or cheaper models]
    H --> A
    B --> I[Deliberately select raise-limit option]
    I --> A
    A --> J[Esc: back without starting]
```

## ⌨️ What Enter approves

- ▶️ **Guided review and follow-ups:** Enter chooses the highlighted action after the quote is ready. A paid run says **Run this step · Enter starts paid work**.
- 🛑 **Ordinary expert cost confirmation:** Cancel is normally preselected; Enter/Esc cancels and `y` confirms. A repaired guided plan can preselect Confirm. Read the footer, since Enter follows that screen's selected action.
- 🧱 **Daily cap:** Enter does not raise it. A likely-affordable run may use a hard cap equal to the remaining budget and stop with a partial result. Every attempt must fit before dispatch.
- 🎛️ **Price class:** Enter keeps the selected class. Cheap, Mid-price, Premium and Free changes require their labelled selection. An unavailable preset is not silently replaced by another class.

## 🛡️ Set your limit

| Setting | Default | Scope |
|:--|:--|:--|
| `SQUAD_DAILY_MAX_USD` | `$150` | Local-day cap in the session ledger, including pending work; not an account-wide OpenRouter cap |
| `SQUAD_DEBATE_CONFIRM_USD` | `$2` | Expected-cost threshold above which normal admission requires confirmation |

For a deliberately smaller limit, launch from the shell:

```bash
SQUAD_DAILY_MAX_USD=5 squad
```

> 👀 **You should see:** a $5 daily limit for this launch's session, unless an effective persisted limit takes precedence. Free scanning does not erase your original paid limit. Read the actual budget display before approving work.

`--yes` in headless use approves confirmation; it does not bypass admission, pricing or the daily cap. A reservation is headroom, not an extra charge: do not add it to actual spend. Failed attempts can cost money, and unknown receipts can retain a hold.

## 🆓 Free is a choice, not an availability promise

Choose free members **and a free judge**. Fresh setup defaults to free scanning. Free-only keys can proceed directly to free checks; paid-capable keys see optional paid-scan consent. Exhausted free quota offers [save-and-try-later, paid consent, quit and help](getting-started.md#-when-the-free-daily-quota-runs-out). There is no automatic upgrade to paid work. Supported prices include token and applicable request/search fees; unknown or unsupported prices can refuse with `COST_UNKNOWN`.

<details>
<summary>📏 Other bounds</summary>

| Bound | What to do |
|:--|:--|
| 👥 Up to 12 configured members | Check the selected mode's minimum roles and participants |
| 📚 Model context capacity | Reduce material or select an offered checked summary/larger-context option |
| 🔁 Output and retry bounds | Read truncation or format-failure recovery; more attempts are not unlimited |
| 🔒 One writer per session | Close the owning process before opening the same session elsewhere |

</details>

**Next:** ▶️ accept the highlighted affordable action · 🎛️ select cheaper/smaller work · ↩️ Esc to keep the saved result without starting more work.
