# Tune: Answer in one concise sentence

## Result

Tuned: 0.50 to 1.00 on held-out cases.

## Full result

Tuned: 0.50 to 1.00 on held-out cases.

### Winning prompt

PROMPT improved and concise; handle uncertainty.

### Diff

```diff
--- original
+++ winner
@@ -1,1 +1,1 @@
-Answer in one concise sentence
\ No newline at end of file
+PROMPT improved and concise; handle uncertainty.
\ No newline at end of file
```

### Lineage

Generation 0 · original

Generation 1 · perplexity
- Add precision — Avoid incomplete answers (T1)

### Held-out scores

| Case | Criterion | Original | Winner |
|---|---|---:|---:|
| H1 | Correctness | 2 | 4 |
| H1 | Conciseness | 2 | 4 |
| H2 | Correctness | 2 | 4 |
| H2 | Conciseness | 2 | 4 |
| H3 | Correctness | 2 | 4 |
| H3 | Conciseness | 2 | 4 |

## How this was produced

- **Members:** member0, member1, member2, perplexity
- **Cost:** $0.0005
- **Date:** 2026-12-02
- **Session:** not recorded

## Appendix: evidence and provenance

<details>
<summary>Evidence and provenance</summary>

- **Contest ID:** `01a2388b-fe8b-7181-9d35-b2d40b0b063b`
- **Complete transcript and evidence:** in the original room, run `/export tune 01a2388b-fe8b-7181-9d35-b2d40b0b063b`.

## Train scores (last sheet)

| Case | Criterion | Original | Winner |
|---|---|---:|---:|
| T1 | Correctness | 2 | 4 |
| T1 | Conciseness | 2 | 4 |
| T2 | Correctness | 2 | 4 |
| T2 | Conciseness | 2 | 4 |
| T3 | Correctness | 2 | 4 |
| T3 | Conciseness | 2 | 4 |

## Generations

| Generation | Champion | Best variant | Promoted |
|---|---|---|---|
| 1 | 0.50 | 1.00 | true |

Skipped member @member0 at tune.cases, tune.mutate

Skipped work 01a2388b-fe96-7117-a6b8-fe5723b42bc3

Skipped work 01a2388c-00e6-71fd-92b4-970c8ab78840

</details>
