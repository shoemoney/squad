# 💸 Know the price before you run

> ⚠️ The daily limit applies to one saved session and resets each local calendar day; a new session has its own ledger. It is not an account-wide or machine-wide cap. `SQUAD_DAILY_MAX_USD` keeps its current name; deletion retains the session ledger. See [session management](session-management.md).

[First run](getting-started.md) · [Measured examples](costs.md) · [Recovery](troubleshooting.md)

## 🧰 What you need

Squad uses your OpenRouter key and credit. A free roster still needs a key and working free models. Catalog pricing determines whether a model is free; its name alone does not.

Enter runs work inside your limit and never approves work above it: this applies to admission estimates and reservations, not the final provider bill. A final charge can exceed its estimate; further paid attempts are refused when the session’s remaining daily balance cannot fund them.

The terminal app and `squad send` have a daily limit and confirmation threshold, with no separately configurable per-job ceiling. A terminal per-job ceiling is a 1.1 candidate, not current behavior. <!-- pending: terminal-per-job-1.1 --> `--max-usd` for `squad run plan` and `squad send` is pending and is not available in the checked trunk. <!-- pending: spend-admission -->

## 💰 Read the quote

| Display | Meaning |
|:--|:--|
| 🔮 **Likely / estimate** | Forecast for this work, not a guaranteed bill |
| 🧱 **At most / reserve** | Bounded work allowance, including supported retries and replacements |
| 🧮 **Remaining** | Today's limit minus known spend and pending reservations in this session |
| 🧾 **Actual** | Provider-reported cost used to settle the ledger |
| ⏳ **Pending / unknown** | Unsettled work; see the current-trunk no-ID exception below |

### 💵 How amounts are displayed

Pending the words branch (`fix/v1.0.0-tui-blind-c-words`): whole-cent amounts show two decimal places. <!-- pending: fix/v1.0.0-tui-blind-c-words --> A displayed ceiling rounds up and the amount left rounds down, so rounding never promises more room or less cost than is true. <!-- pending: fix/v1.0.0-tui-blind-c-words --> Amounts below one cent show their first two significant digits and never appear as `$0.00`. <!-- pending: fix/v1.0.0-tui-blind-c-words --> Machine output is never rounded for display and carries the ledger’s value as a decimal number; the integer ledger is the authority.

Guided work shows likely and maximum cost before starting. The setup scan is different: its consent shows the **at most** bound, paid model/role scope and daily limit; it does not currently show a separate likely figure. Free checks show no charge. Reading catalog/key metadata is not a model generation; `/ping` and paid setup checks can generate billed replies.

```mermaid
flowchart TD
    Quote[Read quote and remaining budget] --> Fits{Likely work fits?}
    Fits -->|Yes| Bound{Full maximum fits?}
    Bound -->|Yes| Run[Approve bounded run]
    Bound -->|No| Cap[Approve disclosed remaining-budget cap]
    Cap --> Partial[May stop with a partial result]
    Fits -->|No| Repair[Select smaller work, cheaper models or explicit limit change]
    Quote --> Back[Esc: leave without starting]
```

<a id="price-controls"></a>

## ⌨️ What Enter approves

> 🆕 **Coming with the next batch:** approval requires a fresh press of the printed key. Enter with any modifier does nothing on a spending review. On a repair screen, Enter goes forward only while the price class is unchanged and no approval is attached. These are pending batch rules, not a claim about the checked release trunk. <!-- pending: next-batch-approval -->

- ▶️ **Guided review and follow-ups:** Enter chooses the highlighted action after the quote is ready. A paid run says **Run this step · Enter starts paid work**.
- 🛑 **Ordinary expert cost confirmation:** Enter/Esc/`n` cancels; `y` approves. Checked guided review can preselect Run, so Enter approves the displayed plan. Above the confirmation threshold, the ordinary footer says **Enter: Back to edit the request**. This approval threshold is separate from the daily admission cap; neither Enter nor Y bypasses that cap.
- 🧱 **Daily cap:** the run action does not raise it; a limit change requires its labelled choice. A likely-affordable run may use a hard cap equal to the remaining budget and stop with a partial result. Every attempt must fit before dispatch.
- 🎛️ **Price class:** Enter keeps the selected class. Cheap, Mid-price, Premium and Free changes require their labelled selection. An unavailable preset is not silently replaced by another class.

These defaults are pinned by `paid_confirmation_defaults_to_cancel_and_requires_literal_y`
in [preflight tests](../crates/squad-tui/tests/preflight.rs),
`unrelated_stale_and_native_direct_confirmations_keep_enter_to_cancel` and
`matching_checked_paid_prd_confirmation_preselects_approve_and_enter_confirms`
in [recovery tests](../crates/squad-tui/tests/context_recovery.rs), and
`guided_paid_tournament_review_already_approves_its_exact_plan_once` in
[stage admission tests](../crates/squad-cli/tests/stage_admission.rs).

An above-limit panel cannot approve an uncapped run above the effective daily
limit. When the likely cost fits but the maximum does not, the selected run may
instead have a disclosed hard remaining-budget cap; Enter approves that capped
plan and it may stop partial. If the likely cost does not fit, choose an offered
repair or deliberately select a limit change. Enter never silently raises it.
`captured_c_unchanged_capped_prd_quote_uses_one_explicit_approval` and
`genuinely_unaffordable_quote_rolls_back_failed_speculation_before_forecasting`
in the same stage admission tests pin these cases.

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

`--yes` in headless use approves confirmation; it does not bypass admission, pricing or the daily cap. On the checked trunk, ended failed or cancelled attempts with no stored or supplied provider request ID can settle at zero and release their hold. Other unresolved receipts can retain holds. **Coming with 1.0, pending integration:** retain uncertainty and possible charges for the no-ID case too. <!-- pending: fix/v1.0.0-one-admission -->

A reservation is headroom, not an extra charge: do not add it to actual spend. Failed attempts can cost money, and unknown receipts can retain a hold.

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
