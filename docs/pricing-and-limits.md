# 💸 Pricing and limits

[Back to Squad](../README.md) · [Historical measured runs](costs.md)

Squad uses your OpenRouter key. Paid generations spend its credit. Free roster setup selects catalog-priced free members and a free judge; it is not an exemption from provider rate limits or availability checks. Do not assume a model remains free because its name contains `free`: Squad checks catalog pricing.

| Display / setting | Meaning |
|:--|:--|
| Expected cost | Forecast for the admitted work, not a guaranteed bill |
| Upper bound / reserved cost | Conservative per-attempt allowance with bounded retries |
| `SQUAD_CONFIRM_USD=2` | Prepared ordinary quotes above this threshold require approval. Values round down to microdollars. |
| `SQUAD_DEBATE_CONFIRM_USD=2` | Contest worst-case reserved ceiling threshold above which approval is required |
| `SQUAD_DAILY_MAX_USD=150` | Default session spending limit, resetting each local calendar day; shared only by work in that session's ledger |
| Actual cost | Provider-reported usage settles the reservation; unknown receipts can retain a hold |

The setting retains its existing environment-variable name for compatibility. Each session has its own SQLite spend ledger. There is no account-wide daily ceiling across sessions; creating another session starts a separate ledger. Some app screens still call this a “daily” budget; its scope is one session, with a reset each local calendar day.

Contest confirmation checks the worst-case reserved ceiling, not the expected cost. It does not guarantee enough budget for every round and retry. A contest can start and later stop at the session limit. Each provider attempt must reserve its bounded cost before dispatch, including replacements. `send --yes` and MCP self-confirmation never bypass this limit. A contest whose expected cost is below the threshold but whose reserved ceiling is above it still requires approval; a contest whose reserved ceiling is below the threshold but whose expected cost is above it is approved automatically.

A reservation is headroom, not an additional charge. Do not add it to actual spend. Estimates include supported catalog request/search fees as well as token prices; unknown or unsupported pricing can refuse with `COST_UNKNOWN`. Failed attempts may still cost money.

`squad catalog prove --cheap` includes paid models and spends real money up to the `--max-usd` cap; it is not a free command. `--free` tests current catalog-priced free models without paid generations. Paid proof requires `--max-usd`.

A caller ceiling of `--max-usd 0` refuses any paid quote, but some contest modes return `COST_UNKNOWN` rather than `DAILY_MAX_REACHED` when the cap is zero because the preview cannot bound the cost at that ceiling.

## 🆓 Start free

Use the first-run model picker to select the free roster and a free judge. Available models and their context limits change; there is no promised permanent list. Recovery that offers a free roster checks that selection again, including the PRD judge. Replacing a model can change answer quality and context capacity.

`squad doctor` is offline. `squad doctor --online` reads catalog/key endpoints without billed generation probes. In-room `/ping` performs model reachability checks and may cost money. Paid scans require consent; free and cached checks are labelled.

## 📏 Other limits

| Limit | Consequence |
|:--|:--|
| 1–12 configured members | Individual modes require their own participant counts and roles |
| Model context capacity | Large follow-ups can be refused; an offered extractive summary has partial coverage |
| Output and attempt bounds | Truncation or invalid structured output can exhaust a step |
| One writer process per session | Close an MCP server before opening that session in the TUI |

The **$2.81** README example is the historical mean of two judged, ten-round `@claude @openai` debates in [the recorded study](costs.md#seven-member-roster-update). It does not estimate the current default roster, a free roster or your question. All review-kit prices are synthetic.
