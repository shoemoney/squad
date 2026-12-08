<!-- Squad /save · shareable result. For the complete transcript and evidence, run /export tournament in the original room for its latest contest; see the appendix for this exact contest. -->
# Tournament: Pitch a tool that ends "works on my machine". Two sentences.

## Result

fable won the tournament after 4 elimination rounds (4 accepted rankings, including replays). Jury: peers · 5 actual voters · mean.

## Full result

**Champion:** fable · trophies 1

Jury: peers · 5 actual voters · mean

### Final placements

1. fable

2. claude

3. gemini

4. grok

5. muse

### Champion's final answer

Doppel replays the failure in a secrets-free sandbox, shows a side-by-side diff, and opens a pull request with the fix. Reproduce, see, fix: one command.

## How this was produced

- **Members:** claude, fable, gemini, grok, muse
- **Planned elimination rounds:** 4; replays do not add an elimination round.
- **Cost:** $0.0015
- **Date:** 2026-11-30
- **Session:** 01a22e99

## Appendix: evidence and provenance

- **Contest ID:** `01a22e9a-6300-70b9-9ab9-2fa74898abe8`
- **Complete transcript and evidence:** in the original room, run `/export tournament 01a22e9a-6300-70b9-9ab9-2fa74898abe8`.

## Accepted ranking · round 1 · replay 0

Jury: peers · 5 actual voters · mean

| Entry | Score | Ballots | Median | Last-place votes |
|---|---:|---:|---:|---:|
| claude | 8.000 | 4 | 8.000 | 0 |
| fable | 7.000 | 4 | 7.000 | 0 |
| gemini | 6.000 | 4 | 6.000 | 0 |
| grok | 4.000 | 4 | 4.000 | 1 |
| muse | 2.000 | 4 | 2.000 | 4 |

| Voter | Entry | Blind label | Score | Critique |
|---|---|---|---:|---|
| claude | gemini | Entry A | 6 | A hook only warns; it cannot fix drift. |
| claude | grok | Entry B | 5 | Dismisses the problem instead of answering it. |
| claude | fable | Entry C | 7 | Cloning the failing machine is clever; secrets are unaddressed. |
| claude | muse | Entry D | 1 | A happiness dashboard does not touch reproducibility. |
| fable | grok | Entry A | 3 | No mechanism and no user; this is a slogan. |
| fable | gemini | Entry B | 7 | Early warnings are useful, but nothing proves the tests pass. |
| fable | claude | Entry C | 7 | Clear mechanism and a concrete failure output. |
| fable | muse | Entry D | 2 | Off topic: nothing here fixes a failing build. |
| gemini | claude | Entry A | 8 | Strong idea; say how the snapshot stays small. |
| gemini | fable | Entry B | 7 | Reproducing anywhere is valuable, but how are secrets kept out? |
| gemini | muse | Entry C | 2 | Vague; no mechanism, no output, no user. |
| gemini | grok | Entry D | 4 | 'By definition' is not an argument. |
| grok | gemini | Entry A | 5 | Modest scope; a blocked push is annoying without a fix. |
| grok | fable | Entry B | 8 | Good hook; the pitch needs a safety story. |
| grok | claude | Entry C | 8 | Printing the first diff is the right UX. |
| grok | muse | Entry D | 3 | Nagging people is not a tool. |
| muse | grok | Entry A | 4 | A container is a tool, not a pitch. |
| muse | claude | Entry B | 9 | Credible, but lockfile drift in CI needs an answer. |
| muse | gemini | Entry C | 6 | Reasonable idea, thin on mechanism. |
| muse | fable | Entry D | 6 | Strong concept, light on how it works. |

1. claude · 8.000/10 · 4 ballots · mean; score 8.000/10; 4 ballots.
Voter 1: Strong idea; say how the snapshot stays small.
Voter 2: Printing the first diff is the right UX.
Voter 3: Clear mechanism and a concrete failure output.
Voter 4: Credible, but lockfile drift in CI needs an answer.

2. fable · 7.000/10 · 4 ballots · mean; score 7.000/10; 4 ballots.
Voter 1: Good hook; the pitch needs a safety story.
Voter 2: Strong concept, light on how it works.
Voter 3: Reproducing anywhere is valuable, but how are secrets kept out?
Voter 4: Cloning the failing machine is clever; secrets are unaddressed.

3. gemini · 6.000/10 · 4 ballots · mean; score 6.000/10; 4 ballots.
Voter 1: A hook only warns; it cannot fix drift.
Voter 2: Reasonable idea, thin on mechanism.
Voter 3: Early warnings are useful, but nothing proves the tests pass.
Voter 4: Modest scope; a blocked push is annoying without a fix.

4. grok · 4.000/10 · 4 ballots · mean; score 4.000/10; 4 ballots.
Voter 1: Dismisses the problem instead of answering it.
Voter 2: No mechanism and no user; this is a slogan.
Voter 3: 'By definition' is not an argument.
Voter 4: A container is a tool, not a pitch.

5. muse · 2.000/10 · 4 ballots · mean; score 2.000/10; 4 ballots.
Voter 1: Nagging people is not a tool.
Voter 2: Off topic: nothing here fixes a failing build.
Voter 3: A happiness dashboard does not touch reproducibility.
Voter 4: Vague; no mechanism, no output, no user. · ELIMINATED

## Accepted ranking · round 2 · replay 0

Jury: peers · 5 actual voters · mean

| Entry | Score | Ballots | Median | Last-place votes |
|---|---:|---:|---:|---:|
| claude | 9.000 | 4 | 9.000 | 0 |
| fable | 8.000 | 4 | 8.000 | 0 |
| gemini | 7.000 | 4 | 7.000 | 1 |
| grok | 4.000 | 4 | 4.000 | 4 |

| Voter | Entry | Blind label | Score | Critique |
|---|---|---|---:|---|
| claude | grok | Entry A | 5 | Still no mechanism; 'sort of solves it' is not a pitch. |
| claude | gemini | Entry B | 7 | Auto-patching is a real step up from warning. |
| claude | fable | Entry C | 8 | The secrets allowlist answers my worry; show the diff output. |
| fable | gemini | Entry A | 8 | Rerunning tests to prove the fix is smart. |
| fable | grok | Entry B | 3 | Barely changed; the feedback was ignored. |
| fable | claude | Entry C | 8 | Tight and testable; the 2 KB figure makes it credible. |
| gemini | claude | Entry A | 9 | Best pitch so far: mechanism, size and output in two lines. |
| gemini | grok | Entry B | 4 | Slightly less dismissive, but empty. |
| gemini | fable | Entry C | 8 | Much stronger: reproduction plus safety in one sentence. |
| grok | claude | Entry A | 9 | The one-line fix is a real step beyond reporting. |
| grok | gemini | Entry B | 6 | Better, but auto-patching can cause side effects. |
| grok | fable | Entry C | 9 | Clear and safer; the diff would seal it. |
| muse | claude | Entry A | 10 | Good; show a sample of the diff output. |
| muse | grok | Entry B | 4 | Does not explain what makes the container match production. |
| muse | fable | Entry C | 7 | Good revision that used the feedback directly. |
| muse | gemini | Entry D | 7 | Improved; unclear which divergences it can patch safely. |

1. claude · 9.000/10 · 4 ballots · mean; score 9.000/10; 4 ballots.
Voter 1: Tight and testable; the 2 KB figure makes it credible.
Voter 2: Good; show a sample of the diff output.
Voter 3: The one-line fix is a real step beyond reporting.
Voter 4: Best pitch so far: mechanism, size and output in two lines.

2. fable · 8.000/10 · 4 ballots · mean; score 8.000/10; 4 ballots.
Voter 1: Much stronger: reproduction plus safety in one sentence.
Voter 2: Good revision that used the feedback directly.
Voter 3: The secrets allowlist answers my worry; show the diff output.
Voter 4: Clear and safer; the diff would seal it.

3. gemini · 7.000/10 · 4 ballots · mean; score 7.000/10; 4 ballots.
Voter 1: Auto-patching is a real step up from warning.
Voter 2: Better, but auto-patching can cause side effects.
Voter 3: Rerunning tests to prove the fix is smart.
Voter 4: Improved; unclear which divergences it can patch safely.

4. grok · 4.000/10 · 4 ballots · mean; score 4.000/10; 4 ballots.
Voter 1: Still no mechanism; 'sort of solves it' is not a pitch.
Voter 2: Slightly less dismissive, but empty.
Voter 3: Does not explain what makes the container match production.
Voter 4: Barely changed; the feedback was ignored. · ELIMINATED

## Accepted ranking · round 3 · replay 0

Jury: peers · 5 actual voters · mean

| Entry | Score | Ballots | Median | Last-place votes |
|---|---:|---:|---:|---:|
| fable | 9.000 | 4 | 9.000 | 0 |
| claude | 8.000 | 4 | 8.000 | 2 |
| gemini | 6.000 | 4 | 6.000 | 4 |

| Voter | Entry | Blind label | Score | Critique |
|---|---|---|---:|---|
| claude | gemini | Entry A | 6 | A rollback helps, but auto-patching still worries me. |
| claude | fable | Entry B | 9 | The side-by-side diff makes the value visible at a glance. |
| fable | gemini | Entry A | 7 | No evidence the patch is safe; weakest of the three. |
| fable | claude | Entry B | 7 | Solid, but the pitch did not change since last round. |
| gemini | claude | Entry A | 8 | Still strong, yet it ignored last round's feedback. |
| gemini | fable | Entry B | 9 | Best revision in the field: it shows the culprit instantly. |
| grok | gemini | Entry A | 5 | Safer than before, yet others do more. |
| grok | fable | Entry B | 10 | Reproduce, then see why: a complete story. |
| grok | claude | Entry C | 8 | Same text again; others improved, this did not. |
| muse | claude | Entry A | 9 | Credible but static; no new idea this round. |
| muse | gemini | Entry B | 6 | Improving, but still behind both rivals. |
| muse | fable | Entry C | 8 | Sharp and concrete; this overtook the early leader. |

1. fable · 9.000/10 · 4 ballots · mean; score 9.000/10; 4 ballots.
Voter 1: The side-by-side diff makes the value visible at a glance.
Voter 2: Reproduce, then see why: a complete story.
Voter 3: Best revision in the field: it shows the culprit instantly.
Voter 4: Sharp and concrete; this overtook the early leader.

2. claude · 8.000/10 · 4 ballots · mean; score 8.000/10; 4 ballots.
Voter 1: Still strong, yet it ignored last round's feedback.
Voter 2: Same text again; others improved, this did not.
Voter 3: Solid, but the pitch did not change since last round.
Voter 4: Credible but static; no new idea this round.

3. gemini · 6.000/10 · 4 ballots · mean; score 6.000/10; 4 ballots.
Voter 1: A rollback helps, but auto-patching still worries me.
Voter 2: Improving, but still behind both rivals.
Voter 3: Safer than before, yet others do more.
Voter 4: No evidence the patch is safe; weakest of the three. · ELIMINATED

## Accepted ranking · round 4 · replay 0

Jury: peers · 5 actual voters · mean

| Entry | Score | Ballots | Median | Last-place votes |
|---|---:|---:|---:|---:|
| fable | 9.000 | 4 | 9.000 | 2 |
| claude | 8.000 | 4 | 8.000 | 3 |

| Voter | Entry | Blind label | Score | Critique |
|---|---|---|---:|---|
| claude | fable | Entry A | 9 | Reproduce, see, fix in one command is the whole pitch. |
| fable | claude | Entry A | 7 | Offers a fix now, but cannot reproduce a teammate's failure. |
| gemini | claude | Entry A | 8 | Suggested fixes help; reproduction is still missing. |
| gemini | fable | Entry B | 9 | Opening a pull request closes the loop; most complete entry. |
| grok | fable | Entry A | 10 | Wins on completeness: it fixes, not just reports. |
| grok | claude | Entry B | 8 | Good fix flow, narrower than the other finalist. |
| muse | claude | Entry A | 9 | Clean and honest, yet less complete overall. |
| muse | fable | Entry B | 8 | Strongest end-to-end story of the two finalists. |

1. fable · 9.000/10 · 4 ballots · mean; score 9.000/10; 4 ballots.
Voter 1: Wins on completeness: it fixes, not just reports.
Voter 2: Reproduce, see, fix in one command is the whole pitch.
Voter 3: Strongest end-to-end story of the two finalists.
Voter 4: Opening a pull request closes the loop; most complete entry.

2. claude · 8.000/10 · 4 ballots · mean; score 8.000/10; 4 ballots.
Voter 1: Suggested fixes help; reproduction is still missing.
Voter 2: Good fix flow, narrower than the other finalist.
Voter 3: Clean and honest, yet less complete overall.
Voter 4: Offers a fix now, but cannot reproduce a teammate's failure. · ELIMINATED
