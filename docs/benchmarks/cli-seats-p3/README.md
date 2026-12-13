# CLI seats Phase 3 measurement — 2026-12-13

Two alternating A/B pairs measured **attempted OpenRouter spend**, writer output
and blind PRD quality. **No complete-run savings rate is established:** every
benchmark arm stopped at a limit, and the arms completed different later stages.

A uses Squad's default five OpenRouter members and Opus leader. B uses the same
requested roster, routing all five fitting writers and the leader to Muse Code
1.4.28-R10562.1, with Contributor mode off. Both receive the same small offline
Python habit-tracker pack and feature request. Every run has a $5 ceiling.

| Pair/order | A spend | B spend | Attempt-spend reduction | Writer words A / B | PRDs produced A / B | Blind preference (A / B score) |
|---|---:|---:|---:|---:|---:|---|
| 1 (A first) | $0.833135 | $0.000000 | 100% | 15,851 / 18,539 | 5/5 / 4/5 | A (9 / 7) |
| 2 (B first) | $0.885656 | $0.000000 | 100% | 16,044 / 21,928 | 5/5 / 5/5 | B (7 / 9) |

Every produced writer PRD passes all **11 required section checks**. This is a
structural check, separate from semantic quality. Pair 1 B produced four of the
five requested PRDs: the `gpt` seat's Muse turn failed nonce framing. The exact
malformed framing shape was not retained. No automatic retry or paid repair
followed that failure. Both A arms also saved complete 11-section Ultimate PRDs,
with 4,631 and 4,337 words. Neither B arm could combine its source PRDs.

The outside review used `google/gemini-2.5-flash-lite` through OpenRouter, with
randomized X/Y labels, source names removed and instructions not to reward length
alone. It judged **available completed writer PRDs**, not pipeline completion.
Pair 1 compared five A documents with four B documents; pair 2 compared five each.
The ranking split: A won pair 1 (9–7), B won pair 2 (9–7). This small evaluation
does not establish quality equivalence or a consistent winner. The judge charged
$0.0070964 and $0.0075048, both below the $0.10 per-pair ceiling.

Aggregate observations:

- Attempted run spend: **$1.718791 A → $0.000000 B**, a 100% observed reduction.
  A completed writers and combine; B stopped before combine. This is **not a
  matched complete-pipeline saving**.
- Writer-stage spend: **$0.604719 A → $0.000000 B**. B returned nine PRDs from ten
  writer turns; A returned ten from ten. This is not an equal-completion claim.
- Produced writer PRDs: 31,895 words in ten A files versus 40,467 words in nine B
  files (averages about 3,190 and 4,496). Muse outputs were longer on this feature
  task; the shorter idea-mode outputs observed in Phase 2 did not recur here.
- **Complete-run reduction: unavailable**, because neither pair has two completed
  pipelines. There is no basis for claiming the 80–95% full-run target.

The washouts were 3605.134874 and 3602.141835 seconds after the first arms'
last dispatched pack calls. Both exceed one hour. Both arms' pack SHA-256 is
`6fccb7541f640eddaddb3b3b5754227359ddc3bbffabeba370b5c11f3b9764e2`.
Every OpenRouter pack call reported zero cache-read and cache-write tokens on
this small pack. CLI cache tokens are unavailable/not applicable to OpenRouter.
Per-call values, timestamps, outcomes and every attempt remain in
[pair-1.json](pair-1.json) and [pair-2.json](pair-2.json), including failed arms.

Observed stop conditions:

- A1 and A2 spent $0.833135 and $0.885656, then refused Blow it up holds of about
  $4.22 because the sum would exceed $5. No attack or ruling request was sent.
- B1 and B2 spent $0 OpenRouter, then refused estimated combine prompts of 44,801
  and 51,307 tokens against the proven 8,192-token limit. Limits were not raised;
  prompts were not truncated and no paid combine was substituted.
- Separate real role smokes saved a Muse Ultimate PRD (all 16 master sections),
  and then findings plus v2 through two Muse attacks and a Muse ruling on a
  bounded seeded v1. They prove those routes, rather than default-roster completion.

| Run | OpenRouter calls | Muse turns | OpenRouter cost | Result |
|---|---:|---:|---:|---|
| Pair 1 A | 6 | 0 | $0.833135 | Writers + combine; dollar hold stopped Blow |
| Pair 1 B | 0 | 5 | $0.000000 | Four PRDs; one framing failure; combine too big |
| Pair 2 B | 0 | 5 | $0.000000 | Five PRDs; combine too big |
| Pair 2 A | 6 | 0 | $0.885656 | Writers + combine; dollar hold stopped Blow |
| Leader smoke | 0 | 1 | $0.000000 | Ultimate saved; later attack input too big |
| Attack/ruling smoke | 0 | 3 | $0.000000 | Findings and v2 saved from seeded v1 |
| Pair 1 blind review | 1 | 0 | $0.0070964 | A preferred |
| Pair 2 blind review | 1 | 0 | $0.0075048 | B preferred |

Paid total: **$1.7333922**, below $30. Each benchmark/smoke run's ceiling was
$5; each blind review's ceiling was $0.10. The phase used **14 Muse turns** of
80 allowed; 13 had valid framing and one had invalid framing (92.86% valid).
The daily counter agrees with those 14 recorded turns. No login/logout or manual
login-folder edit was performed. The private evidence keeps before/after login
hashes and guarded CLI write-back is the only login-writing path used here.

Code validation: fmt and strict workspace/all-target Clippy clean; **894 tests
passed, zero failed, seven existing skips**. Four Python measurement checks pass.
All six no-seat golden tests pass and eight golden fixture files remain
byte-identical to main. Native macOS was not run; hosted CI was not inspected. No PR was opened.

[Implementation and carry-over report](implementation.md) records each 3.1–3.6
step, verification and deviations. The first and second benchmark arms span
record/diagnostic fixes; prompt builders and default request bodies remain
unchanged. Raw PRDs, logs and blinded review inputs/responses stay outside the
repository under the private Phase 3 evidence directory.
