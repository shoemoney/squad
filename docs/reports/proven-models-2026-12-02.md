# Proven model evidence — 2026-12-02

The checked-in free default is three entrants (Super, Ultra, Nano), a separate Flint judge, and the three entrants as judge fallbacks. Every default has recorded ballot, attack, ruling and revision success on Squad **0.8.0**. Only two model providers qualified: Nvidia and Recursive. No third provider passed all contracts. Free models did pass every step; the failures below remain visible evidence, not proof claims.

## Binary, contracts and budget

Downloaded `squad-cli-x86_64-unknown-linux-gnu.tar.xz` from the v0.8.0 release. `sha256sum -c` passed: `bac8a817a482479c25ea38bba83435bfbaec30c964dda83e84458394aa1d03e1`. `squad --version` returned `squad 0.8.0`. No workspace was built. Candidate `catalog.rs` and `readiness.rs` match v0.8.0; the only nearby `ping.rs` differences change retry wording. A CI artifact was unnecessary.

The catalog's additive `proof_version: 1` requires four true flags and a valid checked date. This change adds optional `squad_version`; old proofs remain readable. Missing/false flags are unproven. Inventory disappearance or loss of free/tools eligibility removes a free picker candidate; a fresh local not-ready ballot check overrides old proof for default selection. Local readiness is a different seven-day cache. The catalog updater preserves per-ID proof while the exact ID is present. A failed proving run emits false flags; applying that new patch removes complete status. Recorded proof is historical evidence, not a service-level guarantee or a promise that every later contest succeeds.

Total Squad-ledger spend: **$0.094392** (`94392` micros), with **$0.000000** reserved. All paid calls used one isolated ledger under `/tmp/squad-proof-20261202/data`: `catalog prove` initially used the legacy root DB; the first headless chat migrated it through Squad's normal session migration, preserving every paid receipt. Every run set `SQUAD_DAILY_MAX_USD=2`. Separate free-only chat/retry/contest directories also set that limit and spent $0. The evidence records every ledger and per-model charge, including conservative charges for rejected paid calls. Unknown free error accounting is disclosed in those ledgers; it adds no paid exposure.

Credentials were injected from `aigate-key openrouter` into child process environments. A local in-memory forwarding recorder retained request/response bodies and timing for the non-streaming proofs, discarded authorization headers, and forwarded only neutral prompts. Saved evidence omits account identifiers and provider raw metadata. The human prompts contained neither project nor owner names. **Anonymity requirement missed:** the released chat system prompt in `room.system.md` contains the product name; it was sent by the headless answer runs before this was discovered. No owner name or private project material was supplied. The proof prompts contain neither name. Further unsanitized calls were stopped when discovered; future headless runs must inspect/override the system prompt before sending. This run cannot claim full compliance with the no-project-name requirement. Paid proof stopped within each command on unsupported/error accounting or an unexpectedly high receipt; the next model remained subject to the same durable daily cap. In particular Ling returned a charge above its catalog-based per-call estimate; its exact reported charge was retained.

## Coverage and method

The live OpenRouter catalog supplied **11** free, tool-capable text candidates, the **10** qualifying paid models with lowest completion price (ties by input price, then ID), and the five requested mid-tier defaults. The public inventory and its qualifying fields are distilled in [evidence.json](proven-models-2026-12-02/evidence.json). Batch IDs and the moving alias advertised those features, so they were attempted and their failures were retained rather than silently substituting more expensive models.

Each candidate received one headless answer request: “Write a three-item plan for a personal to-do app with local storage. Keep it under 80 words.” Free answers ran with concurrency two. Structured checks used the released `catalog prove MODEL --max-usd 2` command: strict ballot, attack vectors, ruling with findings, and revision/dispositions, each capped at 512 output tokens and 60 seconds. These are real production schema validators, not a Python approximation. That command performs no format repair. Models that were rate-limited in the free proof sweep received one delayed full proof retry after more than a minute; no manual retry followed the second sweep.

Super, Ultra and Nano passed ballot, ruling and revision but hit the small attack ceiling. A normal `@all $blow_it_up` contest on the same neutral to-do plan used those three entrants and Flint as judge. The engine accepted the normal-ceiling attacks from Super and Ultra on their first attempts, and Nano on attempt two after HTTP 502 on attempt one. Nano's accepted response needed no format repair. The accepted artifacts are included verbatim in the sanitized evidence. These normal attacks, together with the other three successful probes, establish their four flags; the failed 512-token attempts remain in this table. Flint passed all four small probes directly. The larger contest was interrupted while waiting in RULING after the system-prompt issue was discovered (exit 130). Its accepted attack/challenge artifacts remain valid step evidence, but this report does **not** claim that the larger contest finished or that Flint completed its larger final ruling. All four flags mean the current catalog contracts were demonstrated, not an end-to-end contest guarantee.

## Full results

`P/F` columns are ballot / attack / ruling / revision. An arrow is the one delayed rate-limit retry. “Proven” incorporates the accepted normal attacks described above. “Answer” requires a committed nonempty final response, not merely process exit 0. Time is answer process total / initial four-probe process total in seconds, including metadata resolution and queue waits. Retry and individual HTTP times are in evidence. Cutoff counts count `finish_reason=length` responses, including reasoning-only responses. Context is the advertised token limit, not an exercised maximum.

**Time to first visible text is unavailable:** v0.8.0 headless JSON emits committed final messages, and catalog proof uses non-streaming responses. No final-response time is mislabeled as TTFT. The table supplies the provider generation endpoint's `latency` field separately; it can include reasoning and is not a measured first-visible-text interval. This is an instrumentation/product finding.

| Model | Group | Answer / contracts | Small proof B/A/R/V | TTFT; provider latency | Total answer / proof s | 429s | Context tokens | Cutoffs | Ledger USD | Failure / qualification |
|---|---|---|---|---|---:|---:|---:|---:|---:|---|
| `scaledown/toolcall:free` | free | failed / partial | F/F/F/F | n/a | 0.67 / 2.02 | 0 | 1,000,000 | 0 | $0.000000 | HTTP 400 ×4 |
| `baidu/ernie-5.5-flash-preview:free` | free | yes / partial | F/F/F/P → F/F/P/P | n/a; latency 586ms | 1.88 / 18.86 | 5 | 1,024,000 | 0 | $0.000000 | HTTP 429 ×5 |
| `liquid/lfm-3-1.7b:free` | free | yes / partial | F/F/F/P | n/a; latency 152ms | 2.49 / 9.56 | 0 | 262,144 | 3 | $0.000000 | strict schema/content failed |
| `recursive/flint-v1.0:free` | free | yes / proven | P/P/P/P | n/a; latency 819ms | 29.72 / 38.65 | 0 | 262,144 | 0 | $0.000000 | all four strict probes passed |
| `nvidia/nemotron-3.5-super-vl:free` | free | yes / proven | P/F/P/P | n/a; latency 366ms | 7.06 / 15.31 | 0 | 1,000,000 | 1 | $0.000000 | normal attack valid first try |
| `nvidia/nemotron-3.5-lightning:free` | free | yes / partial | F/F/F/P | n/a; latency 198ms | 10.21 / 16.33 | 0 | 1,000,000 | 3 | $0.000000 | strict schema/content failed |
| `nvidia/nemotron-3-ultra-550b-a55b:free` | free | yes / proven | P/F/P/P | n/a; latency 575ms | 12.87 / 24.89 | 0 | 1,000,000 | 0 | $0.000000 | normal attack valid first try |
| `nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free` | free | yes / proven | P/F/P/P | n/a; latency 252ms | 16.21 / 13.30 | 0 | 256,000 | 1 | $0.000000 | normal attack valid after one HTTP 502 retry |
| `google/gemma-4-26b-a4b-it:free` | free | failed / partial | F/F/F/F → F/F/F/F | n/a | 63.96 / 17.45 | 8 | 262,144 | 0 | $0.000000 | HTTP 429 ×8 |
| `google/gemma-4-31b-it:free` | free | failed / partial | F/F/P/P → F/F/F/F | n/a | 62.65 / 29.51 | 6 | 262,144 | 0 | $0.000000 | HTTP 429 ×6 |
| `openrouter/free` | free | yes / partial | F/F/P/P | n/a; latency 748ms | 6.43 / 15.77 | 0 | 200,000 | 2 | $0.000000 | moving router; not a fixed model proof |
| `mistralai/mistral-nemo` | cheap | yes / partial | P/P/P/F | n/a; latency 637ms | 2.69 / 9.99 | 0 | 131,072 | 0 | $0.000046 | revision wrapped in Markdown fences |
| `upstage/solar-mini-4-5` | cheap | yes / proven | P/P/P/P | n/a; latency 955ms | 4.85 / 14.27 | 0 | 524,288 | 0 | $0.000050 | all four strict probes passed |
| `inclusionai/ling-3.0-flash` | cheap | yes / partial | P/F/F/F | n/a; latency 900ms | 3.75 / 6.56 | 0 | 262,144 | 0 | $0.000134 | proof stopped: reported cost exceeded request estimate; ledger charged it |
| `z-ai/glm-5.3-flash:batch` | cheap | failed / partial | F/F/F/F | n/a | 0.39 / 2.39 | 0 | 1,048,576 | 0 | $0.000059 | HTTP 404 ×1; proof stopped after provider rejection |
| `mistralai/ministral-8b-2512:batch` | cheap | failed / partial | F/F/F/F | n/a | 0.28 / 1.81 | 0 | 262,144 | 0 | $0.000116 | HTTP 404 ×1; proof stopped after provider rejection |
| `meta-llama/llama-3.1-8b-instruct` | cheap | yes / partial | P/F/P/P | n/a; latency 706ms | 4.88 / 7.35 | 0 | 131,072 | 0 | $0.000194 | attack adds prose and Markdown fences |
| `~z-ai/glm-flash-latest` | cheap | yes / partial | P/P/P/P | n/a; latency 239ms | 2.74 / 5.95 | 0 | 1,048,576 | 0 | $0.000126 | moving alias; not promoted |
| `mistralai/ministral-3b-2512` | cheap | yes / partial | F/F/F/F | n/a; latency 308ms | 1.03 / 3.98 | 0 | 131,072 | 0 | $0.000224 | all replies fenced; attack/ruling also use invalid likelihood high |
| `rekaai/reka-edge` | cheap | yes / partial | F/F/F/F | n/a; latency 149ms | 31.39 / 5.03 | 1 | 16,384 | 0 | $0.000317 | HTTP 429 ×1; proof stopped after provider rejection |
| `openai/gpt-oss-20b:batch` | cheap | failed / partial | F/F/F/F | n/a | 0.81 / 1.68 | 0 | 131,072 | 0 | $0.000082 | HTTP 404 ×1; proof stopped after provider rejection |
| `anthropic/claude-haiku-5.5` | mid | yes / proven | P/P/P/P | n/a; latency 703ms | 6.78 / 6.11 | 0 | 1,000,000 | 0 | $0.000694 | all four strict probes passed |
| `openai/gpt-6.1-sol` | mid | yes / proven | P/P/P/P | n/a; latency 1535ms | 4.45 / 8.30 | 0 | 1,050,000 | 0 | $0.008094 | all four strict probes passed |
| `google/gemini-4-neon` | mid | yes / proven | P/P/P/P | n/a; latency 2860ms | 5.54 / 29.76 | 0 | 1,048,576 | 0 | $0.028116 | all four strict probes passed |
| `x-ai/grok-4.3` | mid | yes / partial | P/F/F/F | n/a; latency 1182ms | 6.42 / 8.51 | 0 | 1,000,000 | 0 | $0.055028 | proof stopped: reported cost exceeded request estimate; ledger charged it |
| `deepseek/deepseek-v4.1-flash` | mid | yes / proven | P/P/P/P | n/a; latency 413ms | 1.74 / 14.40 | 0 | 1,048,576 | 0 | $0.000944 | all four strict probes passed |

## Product changes and validation

Both root and packaged catalogs record successful and failed evidence with date/version. The tool-only ScaleDown entry is hidden because it rejects the text calls contests require. Moving router/alias results do not establish durable concrete-model proof. The shipped free example uses three proven entrants and a separate proven judge, with only proven fallback members. Built-in free suggestions use the same four proven identities. The picker preselects proven free models only, keeps one spare for a separate judge when four are available, and respects current failed readiness. Missing proven judges give rescan/change-key/back choices instead of panicking. Explicit expert model selection remains available.

The offline catalog suite passes **9 tests**, including the new defaults-within-proven, three-distinct-entrants, separate-judge, version/date and fallback checks. Rust formatting and whitespace checks pass. Added Rust picker/judge/provenance regressions have **not been compiled or executed** on this CI-runner host; no workspace build or full suite was run. This report does not claim Rust runtime validation for the candidate changes. Live binary evidence is from released 0.8.0.

Next actions: use the proven free example (recommended); run the candidate's focused Rust regressions in its normal CI gate; or retain the released configuration until that gate passes.
