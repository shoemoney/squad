# Tune: PROMPT answer clearly

3 held-out cases scored. Tuned: 0.50 to 1.00 on held-out cases.
Read the result and its supporting evidence below.

## Full result

Tuned: 0.50 to 1.00 on held-out cases.

### Winning prompt

PROMPT improved and concise; handle uncertainty.

### Diff

```diff
--- original
+++ winner
@@ -1,1 +1,1 @@
-PROMPT answer clearly
\ No newline at end of file
+PROMPT improved and concise; handle uncertainty.
\ No newline at end of file
```

### Lineage

Original prompt · original

Generation 1 · perplexity
- Add precision — Avoid incomplete answers (Training case 1)

### Held-out scores

| Case            | Criterion   | Original | Winner |
| --------------- | ----------- | -------: | -----: |
| Held-out case 1 | Correctness | 2        | 4      |
| Held-out case 1 | Conciseness | 2        | 4      |
| Held-out case 2 | Correctness | 2        | 4      |
| Held-out case 2 | Conciseness | 2        | 4      |
| Held-out case 3 | Correctness | 2        | 4      |
| Held-out case 3 | Conciseness | 2        | 4      |

## Supporting evidence

## Train scores (last sheet)

| Case            | Criterion   | Original | Winner |
| --------------- | ----------- | -------: | -----: |
| Training case 1 | Correctness | 2        | 4      |
| Training case 1 | Conciseness | 2        | 4      |
| Training case 2 | Correctness | 2        | 4      |
| Training case 2 | Conciseness | 2        | 4      |
| Training case 3 | Correctness | 2        | 4      |
| Training case 3 | Conciseness | 2        | 4      |

## Generations

| Generation | Champion | Best variant | Promoted |
| ---------- | -------- | ------------ | -------- |
| 1          | 0.50     | 1.00         | true     |

Dropped case P4:a: duplicate

Dropped case P4:b: duplicate

## Run details

### How this was produced

- **Members:** member0, member1, member2, perplexity
- **Cost:** $0.0026
- **Date:** 2026-12-03
- **Session:** 01a23d93-0137-74ac-89b0-038803d973ac

- **Contest ID:** `01a23d93-0c97-77de-b598-3e23a44ca743`
- **Complete transcript and evidence:** in the original room, run `/export tune 01a23d93-0c97-77de-b598-3e23a44ca743`.



### Verbatim source


````markdown
$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly
--
provide helpful concise answers
````
