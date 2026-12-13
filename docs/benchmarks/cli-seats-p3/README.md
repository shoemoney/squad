# Phase 3: complete-pipeline CLI-seat benchmark

10 matched pairs completed the full pipeline: 4 idea, 3 feature and 3 code-review pairs. Each arm ran writers, combine, Blow it up attacks and ruling. The roster was **two writers and the default leader**, fixed in both arms to retain room for full-pipeline retries under the 140-turn round cap. This is a spend-and-quality comparison for that roster; it does not establish a five-writer result.

18 of 20 arms saved Ultimate v2. Required-section failures and rejected rewrites are reported below. Completing the requested stages does not establish equal document quality.

## Method

- A: no CLI routes; the harness now also explicitly sets `SQUAD_SEATS_OFF=1`. First-wave A receipts independently confirm zero CLI calls. First two default OpenRouter writers (`~google/gemini-neon-latest`, `~openai/gpt-sol-latest`) and leader (`~anthropic/claude-opus-latest`). B: those writer/attacker seats and the leader on Muse; default CLI model, version `1.4.28-R10562.1`, Contributor mode off. Built-in paid repair/fallback calls, when made, are included in dollars and receipts.
- Ten different small tasks were used, four idea, three feature and three code-review. The saved idea and code-pack hashes match within every pair. Pair JSON contains both non-null start times, alternating first-arm order and the exact wait.
- Each second arm started strictly more than one hour after its first arm’s last pack call. Idea mode has no code pack, so its wait starts from the first arm’s end. Pairs overlap in time. A delay is a timing control, not proof that every provider prefix is cold.
- OpenRouter arms have an $8 per-arm ceiling. All bills and in-flight remaining ceilings are bounded under the $30 round cap. Muse usage is checked before new pairs; the weekly threshold is 85%. A shared guarded counter carries the prior 43 model spawns forward and refuses calls above the 140-turn round limit.
- Framing failures use bounded normal engine retries; successful writer PRDs are retained. Ruling retries repeat the attacks through the ordinary Blow flow. Every original failure and extra call remains counted. Changed CLI nonce instructions make each retry a fresh framed request.
- The benchmark measures spend and document quality, not latency. Early runs used debug integrity hashing; later runs used an optimized runner. Receipt and recovery instrumentation was repaired during the first-arm wave. Prompt builders and no-seat request goldens remained unchanged. Earlier framing refusals with missing usage retain null fields.

## Per-pair results

Scores are averages of two blind judgments with anonymous X/Y labels swapped. Agreement is whether both orders selected the same winner (ties included). Every row links its sanitized call receipts, stage costs, word counts and section diagnostics.

| Pair | Mode | Order | Wait (s) | A USD | B USD | B CLI calls | Writer scores A/B | Ultimate scores A/B | Agreement writer/Ultimate |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- | --- |
| [1](r2-pair-1.json) | idea | A first | 3601.801 | $1.401480 | $0.000000 | 7 | 7.50/7.50 | 7.50/7.50 | no/no |
| [2](r2-pair-2.json) | feature | B first | 3602.780 | $0.798755 | $0.000000 | 6 | 8.50/7.50 | 8.50/7.50 | yes/yes |
| [3](r2-pair-3.json) | review | A first | 5372.226 | $0.522231 | $0.000000 | 6 | 7.00/7.00 | 7.00/7.00 | no/no |
| [4](r2-pair-4.json) | idea | B first | 3784.406 | $1.446061 | $0.000000 | 7 | 8.50/7.50 | 8.50/7.50 | yes/yes |
| [5](r2-pair-5.json) | feature | A first | 4588.930 | $0.849131 | $0.000000 | 6 | 7.50/7.50 | 7.50/7.50 | no/no |
| [6](r2-pair-6.json) | review | B first | 3604.610 | $0.441862 | $0.000000 | 7 | 7.00/7.00 | 7.00/7.00 | no/no |
| [7](r2-pair-7.json) | idea | A first | 3653.499 | $1.400411 | $0.000000 | 6 | 8.50/8.50 | 8.50/8.50 | no/no |
| [8](r2-pair-8.json) | feature | B first | 3681.813 | $0.778929 | $0.000000 | 9 | 8.50/7.50 | 8.50/7.50 | yes/yes |
| [9](r2-pair-9.json) | review | A first | 3771.621 | $0.503989 | $0.000000 | 6 | 7.50/7.50 | 7.50/7.50 | no/no |
| [10](r2-pair-10.json) | idea | B first | 3712.677 | $1.508612 | $0.000000 | 6 | 8.00/8.00 | 8.00/8.00 | no/no |

Complete-pipeline aggregate spend reduction (`1 − sum(B)/sum(A)`): **100.00%**. Median pair reduction: **100.00%**, range **100.00%–100.00%**. This prices OpenRouter calls only; it does not price subscription fees, plan quota, time or equal-quality delivery.

Total paid spend, including both-order judges: **$9.814586**. Muse model turns used: **74/140**, including **8 capacity proofs**; benchmark CLI calls: **66**. Paid fallback transitions and every per-stage dollar amount are in the pair records.

## Blind quality and document checks

The same cheap OpenRouter judge, `google/gemini-2.5-flash-lite`, judged 10 pairs twice. Each request compared both the writer bundle and final Ultimate. Labels were randomized per pair, then reversed. Raw requests, responses and mappings remain outside git. The effective final document is v2 when accepted; retained v1 is explicitly labeled.

| Metric | A | B | Both orders agreed |
| --- | ---: | ---: | ---: |
| Writer quality, mean /10 | 7.85 | 7.55 | 3/10 pairs |
| Ultimate quality, mean /10 | 7.85 | 7.55 | 3/10 pairs |

| Words: median (range) | A | B |
| --- | ---: | ---: |
| Writer PRDs | 2,846.0 (1,496–4,062) | 3,725.5 (2,406–7,251) |
| Effective final Ultimate | 3,655.5 (1,648–7,557) | 6,750.0 (4,796–16,233) |

The **11-section feature check passed 18/18** primary documents. Idea writers use 13 required sections and their master Ultimate uses 16; code review uses 9. The mode-appropriate check passed **58/60** writer/final documents. Per-file counts, including intermediate v1 and v2, are committed in each pair JSON. Routed effective final Ultimates passing their mode’s required-section check: **8/10**. No missing section is treated as a pass.

## Failures and repairs

- Pair 1 B: member:gpt — answer format not recognized; dispatched=true, framing=invalid.
- Pair 1 B: rewrite rejected; No changed section could be applied to v1. Effective final: v1 retained.
- Pair 1 B: `an-offline-cli-stores-one-boolean-ultimate.prd.md` is missing required sections [9, 10].
- Pair 4 B: member:gpt — answer format not recognized; dispatched=true, framing=invalid.
- Pair 6 B: member:gpt — answer format not recognized; dispatched=true, framing=invalid.
- Pair 8 B: leader — answer format not recognized; dispatched=true, framing=invalid.
- Pair 10 B: rewrite rejected; v2 is missing section(s) 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13. Effective final: v1 retained.
- Pair 10 B: `plan-a-single-user-offline-envelope-ultimate.prd.md` is missing required sections [9, 10].

- The first feature/review writer classification also included the v1 combine because those filenames lack `-ultimate`. The corrected selector requires the two roster-writer suffixes. Twelve affected judgments were excluded and rerun in both orders; original bodies are retained under `quality-superseded/` and their $0.061125 is included in the round total. The corrected primary-document counts exclude intermediate combines.
- A first partial-folder resume stopped before a model call because the product opener intentionally requires two PRDs. The measurement helper now restores a selected failed writer directly, without inventing a second PRD or weakening the product opener. The first no-call resume log was overwritten by the subsequent resume; the coordinator’s no-progress event and observed error are retained in the evidence/provenance note.
- Earlier measurement saves lost code metadata. Before resuming those code arms, the helper verified the source pack was byte-identical to the saved pack and reconstructed only that metadata. New saves preserve it.
- One roughly 65k-input capacity call returned valid markers and 6,851 words, below its requested 8,800-word minimum. It remains failed length evidence. The passing roughly 100k-input proof produced 13,040 words / 15,809 output tokens. All eight capacity calls, including short-answer repeats, are in the [admission record](muse-cap-admission.json).

## Cache accounting

Per-call cache-read and cache-write values are included exactly when available. Null means missing evidence; zero means an explicit reported zero. CLI turns do not inherently mean a cold provider cache. Some first-arm framing failures lost usage in the earlier receipt path; the repaired path retains reported usage on framing rejection. Missing old values were not reconstructed.

| Route | Calls | Read reported | Known read-token subtotal | Write reported | Known write-token subtotal |
| --- | ---: | ---: | ---: | ---: | ---: |
| OpenRouter | 60 | 60/60 | 521 | 60/60 | 89,758 |
| Muse | 66 | 63/66 | 632,256 | 0/66 | 0 |

## Verification and evidence

Linux: `cargo fmt --check` and strict workspace/all-target Clippy pass. Nextest: **905 passed, zero failed, seven existing skips**. Two measurement-recovery tests pass. All eight no-seat golden fixtures remain byte-identical to origin/main. Evidence and branch diff secret scans returned zero hits. Native macOS and hosted CI were not rerun; no PR or merge was created.

Raw PRDs, calls, proofs, judge bodies, source packs and logs live only in `/data/cache/cli-seats/evidence-p3-r2/`. No key, env file or login file is stored there or committed. Keys entered through environment variables, never argv. No CLI login/logout or manual login-file edits were performed. Model calls used the guarded copy/write-back path.

The earlier [pair 1](pair-1.json) and [pair 2](pair-2.json) were incomplete attempts under the old 8,192-token / $5 limits. They remain historical evidence and are excluded from this complete-pipeline comparison.
