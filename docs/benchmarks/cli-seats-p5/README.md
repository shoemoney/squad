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
| Attacks | OpenRouter attackers complete; the Claude and Gemini attackers were recorded with invalid transport framing ("answer format not recognized", one call each, no retry) and stayed unanswered; raw replies were not retained, so their exact cause is unknown |
| Ruling | Claude Opus leader, complete; Ultimate v2 saved |

OpenRouter spend: **$0.504723**. Counterfactual typical (all seats on OpenRouter): $1.767139, estimated
saving 77%. CLI calls: 6 (Gemini 2, Claude 4). Fallbacks: 0.

## Historical usage per CLI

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


## Fix 1 review repairs (2026-12-14)

Evidence: `/data/cache/cli-seats/evidence-p5/fix1/` on dev3. Production Qwen remains unadmitted,
including with the exact installed package and a well-formed synthetic Token Plan key. Exit 55 never
means quota. Only a structured retry paired with HTTP 429 does; unknown/5xx retries continue within the
original budget. See the guide's [explicit plan deviations](../../cli-seats.md#phase-5-deviations-from-the-plan).

The live stored Gemini account was refreshed in a private copy. `loadCodeAssist` returned an object with
string tier/project fields, but `fetchAdminControls` returned `{}`. The new strict shape requirement
correctly refuses it as could-not-check. Masked request/response shapes are in `live-preflight.log`.
The production five-step smoke was attempted with the committed script and stops at step 1, before any
model. Consequently steps 2–5 have no new production proof.

The bare customization canaries now use distinct user/extension MCP names, explicitly enable the linked
extension, and allow native `activate_skill`. The harness decodes and joins assistant deltas before
searching markers. Native `bare-positive2.jsonl` contains every model-visible marker; its old raw-JSON
substring checks falsely missed markers split across records. `positive-replay.json` checks all nine
surfaces against that unchanged native capture and filesystem/listing observations. A third live attempt
after the decoder fix timed out at 180 seconds; it is retained, not counted as a passing smoke.

| Bare surface | Native evidence after decoding |
| --- | --- |
| SessionStart hook | marker fired |
| User MCP | marker fired |
| Extension MCP | distinct marker fired |
| Memory | answer canary present |
| Skill | enabled listing, successful `activate_skill`, answer canary present |
| Extension | enabled listing, context answer canary present |
| Agent | answer canary present |

The all-kind mixed run routed Gemini to Gemini CLI; Haiku and leader/ruling to Claude; GPT, Grok and Kimi
to Muse (planned 2 Gemini, 4 Claude and 6 Muse calls). It stopped before any model at the strict Gemini
account check: `mixed/summary.json`, `success: false`, actual OpenRouter **$0.000000**. No model counter
was created. A new counterfactual/saving is unavailable because no quote/run completed; the historical
$0.504723 / $1.767139 comparison above is not a measurement of this attempt.

The original `mixed/run1/run.json` records Claude/Gemini framing as invalid, and the findings file keeps
only “The answer was not in the expected format.” There are no raw attacker replies in that run's saved
artifacts. Neither a specific model-ignored line nor a prompt/parser cause can be established from those
records. The parser and nonce requirement were retained; the new mixed run could not reach attackers.

Fix 1 use: Gemini **3 bare model CLI invocations** (one with no skill activation, one with activation,
one timed out; native CLI internals may use multiple requests), Qwen **0 model calls** (quota-free exact
package confirmation/refusal only), Claude **0 model calls**, Muse **0 model calls**, OpenRouter **$0**.
The mixed runner uses the existing aigate Claude selection and a private seat environment; no real Claude
login is copied or modified. New full-smoke/all-kind mixed completion remains blocked by the Google
response shape, and the earlier attack framing cause remains unverified.
