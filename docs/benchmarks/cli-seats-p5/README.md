# Phase 5: Gemini and Qwen

Raw evidence (outside git): `/data/cache/cli-seats/evidence-p5/` on dev3.

## Verdicts

| Kind | Verdict | Evidence |
| --- | --- | --- |
| Gemini CLI 0.73.0 | **Admitted, Linux**, exact launcher + package pin, any Google account whose admin controls cannot inject MCP servers (pre-spawn check) | `gemini/smoke-final.log` (five steps), `gemini/system-proof.log`, `gemini/captures/`, fixtures in `crates/squad-cli/tests/fixtures/cli/gemini/0.73.0/` |
| Qwen Code 0.29.10 | **Inherited Token Plan key mode built and proven without the plan; not admitted** (record `admitted: false`; the key was not in the vault and was not supplied, so the four live model calls have not run) | `pass2/qwen/` (`.env` proof, surfaces proof, system proof, error captures, invalid-key smoke), fixtures under `.../qwen/0.29.10/` |
| Codex | Not substituted: Phase 2 exclusion unchanged; installed 0.177.4 not evaluated | docs/cli-seats.md |

## Mixed-vendor Code Review (real run, review mode)

Target: three small Rust modules from this repo (`calls.rs`, `lock.rs`, `extract.rs`, 22 KB), default five-writer
roster. Routing: `gemini` member on **Gemini CLI** (`gemini-3.8-flash`), `haiku` member and the Squad Leader on
**Claude Code** (`opus`), `gpt`, `grok` and `kimi` on OpenRouter. Muse is admitted but was not used (its call
limit for this phase was 0). Run folder: `mixed/run1/`.

| Stage | Result |
| --- | --- |
| Writers | all five PRDs complete (Gemini and Claude on plan, three on OpenRouter) |
| Combine | Claude Opus leader, complete |
| Attacks | OpenRouter attackers complete; the Claude and Gemini attackers answered without the nonce frame ("answer format not recognized", one call each, no retry) and stayed unanswered, as designed |
| Ruling | Claude Opus leader, complete; Ultimate v2 saved |

OpenRouter spend: **$0.504723**. Counterfactual typical (all seats on OpenRouter): $1.767139, estimated
saving 77%. CLI calls: 6 (Gemini 2, Claude 4). Fallbacks: 0.

## Usage per CLI

| CLI | Model calls | Limit |
| --- | --- | --- |
| Gemini | about 34 (3 were API 400 failures while finding the empty-tool-list problem; it also retries internally) | 40 |
| Qwen | 0 plan model calls (mock provider, plus 4 quota-free requests with an invalid key: 2 `curl`, 1 CLI, 1 smoke) | 40 |
| Claude | 4 | 6 |
| Muse | 0 | 0 |
| OpenRouter, whole phase | $0.504723 | $10 |

## Gates (dev3)

fmt and clippy `-D warnings` clean; `nextest --workspace` 992 passed, 10 skipped; Python unittest 22 OK;
no-seat golden fixtures unchanged.

## Pass 2

| Item | Result |
| --- | --- |
| P1 Qwen | Inherited Token Plan key mode: pinned URL/model, key only in the private env, `.env` proof, redaction across chunks, plan-error classes from real CLI captures and one real-endpoint 401, surfaces and system layer proven with positive controls (mock provider). Billing: a fixed-fee Credits subscription with a hard stop, no pay-as-you-go; Credit Packs, if you hold them, are consumed after the plan quota. Live five-step smoke pending the key. |
| P2 Gemini admin controls | Table in [docs/cli-seats.md](../../cli-seats.md#gemini-cli-0730): one control (`requiredMcpServers`) can inject MCP servers, so a pre-spawn `loadCodeAssist` + `fetchAdminControls` check was added. The qualified login is a Workspace account (`standard-tier`, `gdp-premium-tier`) with no controls delivered. 0 model calls. |
| P3 macOS cancellation race | `killpg` EPERM while the last group member is still exiting; bounded exit-evidence window. Wick: 4/60 failed before, 0/60 after under load. |
| Usage this pass | Gemini model calls 0 (total about 34 of 40); Qwen plan model calls 0 (of 40); Claude 0; OpenRouter $0 |
