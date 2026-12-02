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

- **Contest ID:** `01a238ba-5a3c-70fb-9c52-59a6edd916fd`
- **Complete transcript and evidence:** in the original room, run `/export tune 01a238ba-5a3c-70fb-9c52-59a6edd916fd`.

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

Skipped work 01a238ba-5a4c-752f-a2e9-980d148c8732

Skipped work 01a238ba-5c9f-77f7-be3f-552c76bf0718

</details>
