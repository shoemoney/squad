# Tune

`$tune` evolves a prompt against hidden cases, executes every candidate on one fixed model, and chooses a winner on unseen cases. Use it when prompt behavior can be measured against a task.

**Status: enabled.**

```text
@all $tune Answer clearly and concisely.
--
Answer support questions accurately, state uncertainty, and avoid invented facts.
```

Put each `--` on its own line. An optional third segment chooses the model to optimize for:

```text
$TUNE_GENERATIONS=1 @all $tune Summarize the following input: {{input}}
--
Summarize faithfully in three sentences, preserving important qualifications.
--
@fable
```

Without an executor segment, the judge's resolved model executes all prompts. A named executor leaves the participant set and contributes no cases or mutations. Select three to twelve other members. The original prompt is limited to 1,200 words, with at most one `{{input}}` token. A quoted message can supply the prompt when no inline prompt precedes the first separator. `/set TUNE_GENERATIONS=3` controls the default; the range is 1–6 and admission freezes it.

1. Members independently propose up to three cases and three criteria. At least two proposals and four cases must survive validation.
2. The judge selects four to six existing cases, at most two per member, and freezes two to four sourced criteria. It invents no case. The app privately seeds and persists the split: two or three train cases and two or three held-out cases.
3. The fixed executor runs the original on train cases. The blind judge scores its outputs from 0 to 4 per criterion. A perfect baseline ends immediately.
4. Three members per generation write mutually blind mutations. They see only the champion, task and a digest of train labels, criterion names, scores and short notes. They never receive cases, expectations, rubric descriptions, executor outputs or held-out information. The app rejects notes that copy six consecutive hidden words.
5. The executor runs each candidate/case pair once, retaining the output across later sheets and restarts. Each judge sheet rescans the original, champion and complete variants together under fresh anonymous letters. A variant promotes only with a gain of at least 0.05 in that same sheet. Ties prefer shorter prompts, then the persisted seed.
6. The original and at most two recent champions run on held-out cases. A variant wins only if it beats the original there by at least 0.05. Ties prefer the earlier champion. No promotion means no held-out pass.

Executions are bare: one user message with `{{input}}` substituted, or the candidate as the system message and case input as the user message. Neither receives a Squad template, persona, history or redaction. The output ceiling is 1,024 visible tokens. A cut-off answer is retained and marked truncated. Executors get two plain attempts; structured member and judge calls follow D75, including one repair for invalid output. Missing baseline cases are dropped; fewer than two remaining train cases fails. Incomplete variants cannot promote. Held-out cases missing for any finalist are dropped for all finalists; no usable held-out case fails explicitly.

`/stop` fences outstanding work. Restart preserves the admitted prompt, models, generation limit, seed, split, rotation, anonymous maps and accepted outputs. Ordinary participant work submitted during a tune contest is held until the contest ends.

The human report includes the winning prompt verbatim, a unified line diff, lineage and stated changes, train and held-out score tables, regressions, generation scores, remaining failures and skipped work. `/export tune [contest-id]` adds the reusable suite with its split, every proposal, candidate, execution, scoring sheet with private label maps, and digest. Export contains the hidden suite for the human; do not send that archive to subsequent prompt authors.

Six members at the default three generations make at most **60 calls**: 15 member, 39 executor and 6 judge calls, reserving **126 attempts**. A six-member one-generation smoke is capped at 34 calls and 72 attempts. Three members at one generation are capped at 31 calls and 66 attempts. Actual cost depends on token prices and output lengths. Preflight prices executor calls separately; reservations are worst-case holds and unused amounts are released as the suite shrinks, generations empty or the run ends.

## Example run

One release `squad send` ran on dev3 on 2026-11-26 with the default six-model roster, default executor (`anthropic/claude-fable-5.2`), `SQUAD_DAILY_MAX_USD=150`, `TUNE_GENERATIONS=1`, `--yes`, `--env-file /dev/null` and a fresh private data directory. The credential was fetched into the process environment off-screen from the documented aigate vault API, with its connection environment sourced privately (`aigate-key` was absent on this box); no real project `.env` was read.

```text
$TUNE_GENERATIONS=1 @all $tune Reply with one helpful sentence.
--
Classify a support message as exactly one lowercase label: billing for payments, refunds or invoices; technical for errors, access or setup; other for everything else. If billing and technical both apply, billing wins. Return only the label.
```

The CLI exited **0**, reason **`tuned`**, after **149.53 seconds**. Actual reported spend was **$0.520068** across **31 Tune work calls / 31 Tune provider attempts**. Tune work cost $0.518620; 4 startup capability probes added $0.001448, for 35 total provider attempts. The initial worst-case reservation was **$24.999033** for 72 attempts; the final reservation was **$0.000000**, with **0 unknown-cost calls**. The retained suite had 3 train and 3 held-out cases. Skipped work: 0.

| Work | Calls | Attempts | Actual reported cost |
|---|---:|---:|---:|
| `tune.cases` | 6 | 6 | $0.122862 |
| `tune.execute` | 18 | 18 | $0.088840 |
| `tune.freeze` | 1 | 1 | $0.093448 |
| `tune.mutate` | 3 | 3 | $0.057406 |
| `tune.score` | 3 | 3 | $0.156064 |
| Startup capability probes | 4 | 4 | $0.001448 |

Short excerpt from the actual exported report:

> Tuned: 0.14 to 1.00 on held-out cases.
>
> Reason: `tuned`

A conditional G=3 cost projection is **$0.827763**: the measured $0.520068, plus two generations of three mutations, 9 executions and one scoring call, priced using the observed per-work costs for those classes (all attempts included). This assumes the same 3 train cases, similar response lengths and retries, and no early saturation. It is an extrapolation, not another live run or a price guarantee. This run's train champion reached 1.00; if identical results recurred at G=3, saturation would skip the extra generations and keep the cost at the one-generation amount.

The generated suite is a smoke check of this task, not a general prompt-quality benchmark. The original temporary artifacts from that development run are not shipped in this repository. For committed integrated accounting and its limitations, see [the integrated Tune measurement](../costs.md#integrated-tune-executor-cost).

## 💸 Limits

Tune keeps its executor model fixed so a replacement does not change the experiment. A format failure or exhausted executor can still stop the run. [Pricing and limits](../pricing-and-limits.md) · [Recovery](../troubleshooting.md).
