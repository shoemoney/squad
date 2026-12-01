<!-- Squad /save · shareable result. For the complete transcript and evidence, run /export tournament in the original room for its latest contest; see the appendix for this exact contest. -->
# Tournament: Pitch a tool that ends "works on my machine". Two sentences.

## Result

fable won the tournament after 4 elimination rounds (4 accepted rankings, including replays). Final: fable 9.0/10 over claude 8.0/10 · entrants voted.

## Full result

**Champion:** fable · trophies 1

Entrants voted: 5 valid ballots. Each entry received 4 scores; voters never score themselves. Scores use mean.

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
- **Voting:** Entrants (peer voting)
- **Planned elimination rounds:** 4; replays do not add an elimination round.
- **Cost:** $0.0015
- **Date:** 2026-11-30
- **Session:** 01a22ea3

## Appendix: evidence and provenance

- **Contest ID:** `01a22ea3-a0c2-7539-b30b-5887b4e0dac3`
- **Complete transcript and evidence:** in the original room, run `/export tournament 01a22ea3-a0c2-7539-b30b-5887b4e0dac3`.

## Accepted ranking · round 1 · replay 0

Entrants voted: 5 valid ballots. Each entry received 4 scores; voters never score themselves. Scores use mean.

**Round 1 · claude · score 8.0/10**

- fable · blind Entry D · 7/10: Clear mechanism and a concrete failure output.
- gemini · blind Entry C · 8/10: Strong idea; say how the snapshot stays small.
- grok · blind Entry B · 8/10: Printing the first diff is the right UX.
- muse · blind Entry B · 9/10: Credible, but lockfile drift in CI needs an answer.

**Round 1 · fable · score 7.0/10**

- claude · blind Entry D · 7/10: Cloning the failing machine is clever; secrets are unaddressed.
- gemini · blind Entry B · 7/10: Reproducing anywhere is valuable, but how are secrets kept out?
- grok · blind Entry D · 8/10: Good hook; the pitch needs a safety story.
- muse · blind Entry A · 6/10: Strong concept, light on how it works.

**Round 1 · gemini · score 6.0/10**

- claude · blind Entry C · 6/10: A hook only warns; it cannot fix drift.
- fable · blind Entry B · 7/10: Early warnings are useful, but nothing proves the tests pass.
- grok · blind Entry C · 5/10: Modest scope; a blocked push is annoying without a fix.
- muse · blind Entry D · 6/10: Reasonable idea, thin on mechanism.

**Round 1 · grok · score 4.0/10**

- claude · blind Entry B · 5/10: Dismisses the problem instead of answering it.
- fable · blind Entry C · 3/10: No mechanism and no user; this is a slogan.
- gemini · blind Entry D · 4/10: 'By definition' is not an argument.
- muse · blind Entry C · 4/10: A container is a tool, not a pitch.

**Round 1 · muse · score 2.0/10**

- claude · blind Entry A · 1/10: A happiness dashboard does not touch reproducibility.
- fable · blind Entry A · 2/10: Off topic: nothing here fixes a failing build.
- gemini · blind Entry A · 2/10: Vague; no mechanism, no output, no user.
- grok · blind Entry A · 3/10: Nagging people is not a tool.

Eliminated: muse · lowest mean

## Accepted ranking · round 2 · replay 0

Entrants voted: 5 valid ballots. Each entry received 4 scores; voters never score themselves. Scores use mean.

**Round 2 · claude · score 9.0/10**

- fable · blind Entry B · 8/10: Tight and testable; the 2 KB figure makes it credible.
- gemini · blind Entry C · 9/10: Best pitch so far: mechanism, size and output in two lines.
- grok · blind Entry C · 9/10: The one-line fix is a real step beyond reporting.
- muse · blind Entry B · 10/10: Good; show a sample of the diff output.

**Round 2 · fable · score 8.0/10**

- claude · blind Entry B · 8/10: The secrets allowlist answers my worry; show the diff output.
- gemini · blind Entry B · 8/10: Much stronger: reproduction plus safety in one sentence.
- grok · blind Entry A · 9/10: Clear and safer; the diff would seal it.
- muse · blind Entry A · 7/10: Good revision that used the feedback directly.

**Round 2 · gemini · score 7.0/10**

- claude · blind Entry A · 7/10: Auto-patching is a real step up from warning.
- fable · blind Entry C · 8/10: Rerunning tests to prove the fix is smart.
- grok · blind Entry B · 6/10: Better, but auto-patching can cause side effects.
- muse · blind Entry D · 7/10: Improved; unclear which divergences it can patch safely.

**Round 2 · grok · score 4.0/10**

- claude · blind Entry C · 5/10: Still no mechanism; 'sort of solves it' is not a pitch.
- fable · blind Entry A · 3/10: Barely changed; the feedback was ignored.
- gemini · blind Entry A · 4/10: Slightly less dismissive, but empty.
- muse · blind Entry C · 4/10: Does not explain what makes the container match production.

Eliminated: grok · lowest mean

## Accepted ranking · round 3 · replay 0

Entrants voted: 5 valid ballots. Each entry received 4 scores; voters never score themselves. Scores use mean.

**Round 3 · fable · score 9.0/10**

- claude · blind Entry B · 9/10: The side-by-side diff makes the value visible at a glance.
- gemini · blind Entry A · 9/10: Best revision in the field: it shows the culprit instantly.
- grok · blind Entry A · 10/10: Reproduce, then see why: a complete story.
- muse · blind Entry C · 8/10: Sharp and concrete; this overtook the early leader.

**Round 3 · claude · score 8.0/10**

- fable · blind Entry A · 7/10: Solid, but the pitch did not change since last round.
- gemini · blind Entry B · 8/10: Still strong, yet it ignored last round's feedback.
- grok · blind Entry C · 8/10: Same text again; others improved, this did not.
- muse · blind Entry A · 9/10: Credible but static; no new idea this round.

**Round 3 · gemini · score 6.0/10**

- claude · blind Entry A · 6/10: A rollback helps, but auto-patching still worries me.
- fable · blind Entry B · 7/10: No evidence the patch is safe; weakest of the three.
- grok · blind Entry B · 5/10: Safer than before, yet others do more.
- muse · blind Entry B · 6/10: Improving, but still behind both rivals.

Eliminated: gemini · lowest mean

## Accepted ranking · round 4 · replay 0

Entrants voted: 5 valid ballots. Each entry received 4 scores; voters never score themselves. Scores use mean.

**Round 4 · fable · score 9.0/10**

- claude · blind Entry A · 9/10: Reproduce, see, fix in one command is the whole pitch.
- gemini · blind Entry A · 9/10: Opening a pull request closes the loop; most complete entry.
- grok · blind Entry A · 10/10: Wins on completeness: it fixes, not just reports.
- muse · blind Entry B · 8/10: Strongest end-to-end story of the two finalists.

**Round 4 · claude · score 8.0/10**

- fable · blind Entry A · 7/10: Offers a fix now, but cannot reproduce a teammate's failure.
- gemini · blind Entry B · 8/10: Suggested fixes help; reproduction is still missing.
- grok · blind Entry B · 8/10: Good fix flow, narrower than the other finalist.
- muse · blind Entry A · 9/10: Clean and honest, yet less complete overall.

Eliminated: claude · lowest mean
