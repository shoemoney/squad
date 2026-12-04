# 💸 What does a run cost?

[Pricing and limits](pricing-and-limits.md) · [First saved result](getting-started.md)

## 🧰 Use measured evidence, then check your quote

There is no fixed price per Squad run. Model prices, prompt size, output, retries and the selected workflow all affect the bill. **Prices move; the quote shown by the app before each step is the number to trust.** A likely quote is a forecast. Its maximum and your remaining daily budget determine the safe execution bounds.

## 📊 Real guided-chain examples

| Date | Class | Actual recorded total | Evidence |
|:--|:--|--:|:--|
| 2026-12-03 | 🪙 Cheap | **$0.29** | [Frozen-source round three](reports/v1.0.0-first-run-live.md#frozen-source-retest--cc90c0395), ledger $0.293141 |
| 2026-12-03 | ⚖️ Mid-price | **$0.86** | [Round five-b, complete MID2](reports/v1.0.0-first-run-live.md#round-five-b--full-mid-chain-at-30-same-frozen-binary), ledger $0.859450 |

Both chains reached a saved PRD through Tournament, attack, Patch and Negative Nancy. They are individual observations, not averages or quality claims. The report records document defects and recovery limits. The Mid figure excludes a separate discarded setup attempt. [Measurement context](live-run-costs.md).

## 🧮 Compare the right numbers

| Number | Use it for | Do not infer |
|:--|:--|:--|
| 🔮 Likely | Planning the next step | A guaranteed bill |
| 🧱 Maximum | Understanding bounded attempts and possible reservation | The amount actually charged |
| 🧾 Actual | Reviewing settled provider usage | A price for a different prompt or roster |
| ⏳ Pending | Seeing unsettled reservations | An extra fee to add to actual |
| 🆓 Catalog-free | Choosing no-charge models and judge | Unlimited requests or guaranteed availability |

<details>
<summary>📚 Historical studies and why older headline averages are absent</summary>

Earlier versions used different rosters, output bounds and admission rules. Their reports remain under [reports](reports/), including [integration evidence](reports/v0.2.0-integration-step5/) and [receipt reconciliation](reports/v0.2.0-debug-reconciliation/). They are historical evidence, not estimates for the 1.0 guided chain.

The terminal help still displays these historical six-member observations; the exact displayed values come from [the embedded help implementation](../crates/squad-tui/src/help/costs.rs). The original study arithmetic is retained in [round-four cost examples](reports/ux-rounds/round-4-perplexity.md#cost-examples); later single-run totals belong to the historical v0.2.0 build recorded by [source-head.txt](reports/v0.2.0-integration-step5/source-head.txt). Keep
this table alongside the newer guided-chain evidence so its numbers can be checked
against the help implementation. Ranges summarize completed runs from the original
study; single totals come from the v0.2.0 integration measurements. They are not
current quotes, averages for the guided chain, or promises about another roster.

| Mode | Historical paid observation shown in help |
| --- | ---: |
| Debate | $2.778–$2.845 |
| Tournament | $1.707–$1.784 |
| Grill | $0.897–$0.971 |
| Census | $2.243–$2.418 |
| Crosscheck | $2.516–$2.542 |
| Survey | $1.500–$1.715 |
| Probe | $0.854–$0.961 |
| Forge | $0.441333 |
| Forecast | $0.471815 |
| Decide | $0.443567 |
| Negotiate | $2.022003 |
| Blow it up | $1.765600 |
| Readback | $0.420513 |
| Debug | $1.357046 |
| Trace | $0.356130 |
| Rank | $0.155734 |
| Tune | $0.552148 |
| Bass Ackwards PRD | $2.146136 |

</details>

**Next:** ▶️ inspect your step's quote · 🎛️ choose a cheaper class or smaller task · ↩️ leave without starting work.
