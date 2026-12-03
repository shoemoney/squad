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

Generation 1 · member1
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

- **Members:** member0, member1, member2, member3, perplexity
- **Cost:** $0.0006
- **Date:** 2026-12-03
- **Session:** not recorded

## Appendix: evidence and provenance

<details>
<summary>Evidence and provenance</summary>

- **Contest ID:** `01a23936-f718-7385-8b60-0557cdf85af8`
- **Complete transcript and evidence:** in the original room, run `/export tune 01a23936-f718-7385-8b60-0557cdf85af8`.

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

Dropped case P4:a: duplicate

Dropped case P4:b: duplicate

Dropped case P5:a: duplicate

Dropped case P5:b: duplicate

</details>
