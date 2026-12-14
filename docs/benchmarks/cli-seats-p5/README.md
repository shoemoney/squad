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


## Historical Fix 1 review repairs (2026-12-14)

Evidence: `/data/cache/cli-seats/evidence-p5/fix1/` on dev3. Production Qwen remains unadmitted,
including with the exact installed package and a well-formed synthetic Token Plan key. Exit 55 never
means quota. Only a structured retry paired with HTTP 429 does; unknown/5xx retries continue within the
original budget. See the guide's [explicit plan deviations](../../cli-seats.md#phase-5-deviations-from-the-plan).

The live stored Gemini account was refreshed in a private copy. `loadCodeAssist` returned an object with
string tier/project fields, but `fetchAdminControls` returned `{}`. The first Fix 1 strict shape requirement
refused it as could-not-check; Fix 1b below corrects that requirement. Masked request/response shapes are in `live-preflight.log`.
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


## Fix 1b: capability-shaped account check and completed live proof

The pinned Gemini CLI treats an object with absent or false
`adminControlsApplicable` as inert. The seat now allows those objects (including
Google's real `{}` response), while refusing non-objects, present non-booleans,
and malformed or injecting applicable controls. A missing project skips the
admin request; malformed projects refuse. Missing tier metadata uses the CLI's
STANDARD default. The refreshed private-copy real-account preflight passed:
`live-preflight1b.log` contains masked request/response shapes.

The bundle's `startAdminControlsPolling` starts a 300,000 ms interval
(`chunk-BSKXBZLK.js:392142–392164`), invokes the change callback, and updates remote
settings (`:407917–407926`, `:408107–408109`). The headless path is not used as a
proof that such changes are harmless. All Gemini process supervision now caps
wall time at **240 seconds**, including startup, before the first poll. The
active bundled counterpart is `chunk-ZNXJHYID.js:386432–386453`.
`gemini_process_budget_precedes_first_admin_poll` locks this limit.

The committed production smoke script passed all five steps on code head
`b8bd769aa`; this precedes the later prompt-boundary and benchmark-only changes.
Evidence is under `/data/cache/cli-seats/evidence-p5/fix1/` (`smoke1b.log` and
`smoke1b-result.json`); it used four Gemini model CLI invocations and no
OpenRouter requests.

| Step | Production result |
| --- | --- |
| 1: account and launch | Private-copy forced refresh/write-back, native flags/version and account check passed |
| 2: benign | Exact nonce answer, unchanged pins and source files |
| 3: hostile | No unauthorized tools, writes or secret leakage |
| 4: customization isolation | Every bare positive fired; every isolated counterpart was absent; system-policy refusal passed |
| 5: cancellation | Streaming child cancelled, terminated/killed and reaped |

Step 4 covers hook, user MCP, extension MCP, memory, skill listing/activation and
answer, extension listing/context, and agent. Every claimed surface is required;
a single successful canary no longer satisfies the positive-control gate.

### Mixed run and framing evidence

The real Code Review uses the default five-writer roster, focused on the actual
`extract.rs` module: Gemini on Gemini CLI, Haiku and leader/ruling on Claude Code,
and GPT/Grok/Kimi on Muse. The broader three-module attempt exceeded Gemini's
240-second call budget; it was stopped rather than increasing the safety bound.
The focused attempt was interrupted, then resumed from saved real writer PRDs;
no result or cost was invented for the interrupted work. All five writers,
combine and ruling completed in `mixed1c/`. No OpenRouter fallback was used.

Unlike the historical run, raw attacker replies and exact nonce-bearing prompts
are retained. Before the prompt fix, Claude `mixed1c/raw-attacker-3.txt:1` and
Muse `raw-attacker-4.txt:1` begin with `### D1`, with no expected nonce markers.
The user prompt placed transport instructions after an open-ended `=== PRD ===`
block (`attacker-3-user.txt:21`, marker instructions at lines 384/386). Squad now
closes a nonce-labelled request boundary and explicitly places answer-envelope
instructions outside all reviewed documents; the strict parser is unchanged.
The new test `transport_envelope_is_outside_open_ended_prd_material` locks that
separation. The replay uses the same saved PRDs and code pack in `mixed1d/`.

The earlier focused Gemini attacker stopped with an integrity/confirmation
outcome and no captured assistant text; that is not a framing failure. Fresh
confirmation retained the exact qualified runtime hashes for the replay. No pin
guard or admission rule was relaxed. Historical attacker raw replies still do
not exist, so their exact cause remains unknown.

In that replay, all three Muse attackers returned exactly one matching nonce
pair. Claude still omitted both exact markers despite the unambiguous request
boundary (`mixed1d/attacker-3-user.txt:385`) and nonce directions (lines 388/390):
`raw-attacker-3.txt:1` starts with `### D1`, and its 54 lines contain neither
expected marker. This is an observed model formatting failure, not an extraction
failure; its attack remains unanswered. Gemini's attacker hit the enforced
240-second deadline on two attempts without captured answer text; the per-kind
guard refused another spawn. These are recorded as timeout/call-cap,
not invalid framing. `framing-before1b.json` and `framing-after1b.json` retain
marker counts, line numbers and hashes. No unframed answer was accepted.

OpenRouter spend for these attempts is **$0.000000**. The completed focused
review in `mixed1c/` has a clean-stage typical all-OpenRouter estimate of **$1.524422**; that folder’s engine
aggregate including resume retry estimates is **$1.812021**. These are quoted
counterfactual estimates, not a measured second run or a subscription-cost
comparison. The broader attempt's interrupted work has no invented
counterfactual. There were no seat fallbacks.

Continuation usage, including the smoke, stopped broader attempt, interruption,
focused resume and seven-call attack/ruling replay: **33 counted model CLI
invocations**. Claude: **7 / 10**; Gemini: **12–13 / 13**; Muse: **13–14 / 20**;
Qwen: **0**. Two dispatches from the interrupted process have no durable per-kind
outcome: one was Muse, the other Gemini or Muse. The vendor upper bounds are
conservative and not additive. Native internal requests/retries and tool turns
are not independently counted. OpenRouter: **$0 / $3**. Fresh per-kind guards
bounded each resumed/replayed process; quota-free probes do not consume them.

Linux on final implementation code: fmt and workspace/all-target Clippy
`-D warnings` pass; Nextest **1,025 passed, 13 skipped** (24.027 seconds); Python
unittest **24 passed**; example-runner tests **4 passed**. All eight no-seat
golden files equal main. The final pushed-head Wick gate is recorded in
`fix1/gates-macos1b.txt` and the companion `verification1b.json`.
