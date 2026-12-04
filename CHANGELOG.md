# Changelog

All notable changes to Squad will be documented in this file, following
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

Changes since v0.9.0-beta.1.

### Compatibility and scripting

- **Changed:** Opening a beta session upgrades its database from schema 26 to 27. Back up the complete data directory while Squad is closed; restore that backup to return to the beta.
- **Changed:** When `SQUAD_JUDGE_MODEL` is unset, use `baidu/ernie-5.5-flash-preview:free` as judge. Explicit model settings are retained.
- **Changed:** Pin the implicit Claude, Fable, OpenAI and Grok defaults to `anthropic/claude-opus-5.5`, `anthropic/claude-fable-5.2`, `openai/gpt-6.2-sol` and `x-ai/grok-4.7`.
- **Changed:** Paid setup starts with Mid-price. Choose Cheap, Mid-price, Premium or individual models explicitly; presets require enough proven members.
- **Added:** Record the newest Squad version that writes a data directory and warn older updated builds about newer data. This advisory record does not reverse schema upgrades.
- **Added:** Use `SSL_CERT_FILE` with a PEM CA bundle to trust a private MCP OAuth issuer. Invalid, empty or unreadable bundles require correction before server startup.
- **Changed:** `squad catalog prove` requires `--free`, `--cheap` or explicit model IDs. Invalid selections and negative or nonfinite `--max-usd` values exit with usage code 2.
- **Changed:** With `--json`, help and version output use versioned JSON records; read their `text` field.
- **Changed:** Identify Squad with application and repository headers on OpenRouter requests, including public catalog requests. Catalog requests send no key or prompt, and the hints host receives no app headers.
- **Fixed:** Whole English refusals forfeit only their tournament seat, distinguish a model declining from provider filtering, and retain the original response for review.

- **Fixed:** Visible answers retain an explicit provider refusal flag in their usage receipt, independently of content filtering and the finish reason.

- **Fixed:** Room runtime errors retain a rejected submission’s original code and explanation.

- **Fixed:** New-mode execution retains typed submission refusals for work-local reporting.

- **Fixed:** Native tournament feedback preserves storage failures instead of mislabeling them as unusable work.

- **Fixed:** Router rejections identify actual SQL and store outages separately from domain internal errors.

- **Fixed:** Rejected results and Thinking updates fail only their assigned work, preserve recovery choices, and let the next queued job run.

- **Fixed:** Submission acknowledgements distinguish store outages, stale work, and domain refusals without losing their original diagnostics.

- **Fixed:** Executor submission refusals retain their original cause and recovery choices in a dedicated capability error.

- **Tests:** Positively unsent worker cancellations require a known zero-cost accounting record while still proving the executor was never polled.
- **Fixed:** Recovery plan caps include settled conservative estimates for earlier lost-receipt attempts, preserving the fresh quote and the existing late-correction accounting rules.

- **Fixed:** Tournament recovery upper-bound prices show all six decimal places from integer microdollars, so small or large caps are never rounded below their admitted amount.

- **Fixed:** Failed paid tournament recovery requires a separate one-use approval above the configured forecast threshold, with Stop selected and fresh price and daily-cap checks before work starts.
- **Fixed:** Tournament cutoffs, empty or filtered answers, and exhausted non-answer reminders forfeit only their seat while retaining actual provider usage.
- **Fixed:** Unclaimed ordinary replies stop blocking tournaments after two minutes, pause their dispatch clock during free-account quota waits, and offer safe dismissal or editing the original question.
