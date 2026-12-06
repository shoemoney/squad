# Step 2 — Blow it up (light, one round)

Status: spec. Starts only after the step 1 close-out below is merged. One step at a time.

## Step 1 close-out (do first, separate commit)

1. Price screen title says the real member count ("Four PRDs…", "Six PRDs…"), never a fixed "Six".
2. A refusal that arrives as an HTTP error before any streamed byte (429 rate limit, 404 no endpoint) is a definite no-charge: count $0, not "up to $X, may have been billed".
3. Those definite no-charge refusals are retried automatically, at most twice, after the provider's Retry-After or 5 s then 15 s, and the member view says so ("rate limited by the provider, retrying in 5 s"). Anything that may have been billed is still never resent automatically. Seen live: DeepSeek Flash got HTTP 429 on 2 of 2 runs on 2026-12-06 while the identical single request succeeded.

## What step 2 is

When the Ultimate PRD exists, the results screen offers **💥 Blow it up** (locked until the Ultimate PRD lands).

1. Squad shows the worst-case price for the round and asks (Enter approve, Esc cancel).
2. **Attack:** every Squad member reads the Ultimate PRD at the same time and returns its most serious concrete defects (at most 10), each with a fix. Each member's view streams its prompt and answer live, exactly like step 1.
3. **Ruling and rewrite:** when every member has finished or failed (and at least 2 answered), the Squad Leader gets the Ultimate PRD and all defects, labelled by reviewer letter in random order (no model names). In one call it rules on every defect (ACCEPT or REJECT with a one-line reason, duplicates merged) and writes **Ultimate v2** with every accepted fix applied. Its prompt and output stream live.
4. Guard: if v2 is missing required sections or keeps less than 80% of v1's words, v1 stays the Ultimate PRD and the screen says why. v2 is never saved over v1.
5. Files, next to the step 1 files:
   - `<idea>-ultimate-v2.prd.md`: the revised PRD only;
   - `<idea>-blow-it-up.md`: every member's defects, then the leader's rulings table.
6. The reader shows v2, the findings file, and v1, all reachable from the results screen.

## Prompts

Attack: system message = the step 1 preprompt. User message:

```text
USER IDEA:
{the idea exactly as typed}

Below is a PRD written for this idea. Act as a ruthless principal engineer, security reviewer and product critic. Find its most serious concrete defects: things that are wrong, missing, unsafe, infeasible, contradictory, or not testable. List at most 10, most serious first. Only real defects: fewer is fine. No praise, no summary, no questions.

For each defect use exactly:
### D{n}. {short title}
- Section: {section number}
- Defect: {what is wrong, quoting the PRD where you can}
- Why it matters: {the concrete consequence}
- Fix: {the exact change to make}

=== PRD ===
{the Ultimate PRD}
```

Ruling and rewrite (leader): system message = the step 1 preprompt. User message:

```text
USER IDEA:
{the idea exactly as typed}

Below is a PRD, followed by the defects that independent reviewers found in it. Reviewers are labelled A to {last} in random order; a defect's ID is its reviewer letter and number, for example B-D3.

1. Rule on every defect: ACCEPT when it is real and material, REJECT when it is wrong, already handled, or not worth its cost. Give a one-line reason. Merge duplicates and say which IDs you merged.
2. Then write the complete revised PRD with every accepted fix applied. Keep everything else. Do not shorten or summarise. Use exactly the same 13-section structure and numbering.

Output exactly two parts and nothing else:
# Rulings
| ID | Verdict | Reason |
...
# Revised PRD
{the complete PRD}

Never ask a question.

=== PRD ===
{the Ultimate PRD}

=== DEFECTS ===
--- Reviewer A ---
...
```

## Settings

Same as step 1: up to 64,000 output tokens, medium effort, time limits scale with the allowance, all text visible, prices shown before spending, nothing that may have been billed is resent automatically. Expected cost on the default team: about $2.50-3 per round, about 10 minutes.

## Definition of done

1. The step 1 close-out items behave as written (tests, plus DeepSeek seen recovering from a 429 in a live run).
2. 💥 Blow it up is offered only when the Ultimate PRD exists; price shown first; Esc sends nothing.
3. All members attack in parallel with the exact prompt; a failed member never blocks the round.
4. The leader's rulings table covers every defect ID; v2 has all 13 sections; the 80% guard holds; v1 is never overwritten.
5. Both new files are saved and readable from the results screen.
6. Proven live on Jeremy's Mac on today's SHOE run (its Ultimate PRD as v1).
7. Measured: v2 beats v1 head-to-head (blind askem panel, both A/B orders), and Jeremy reads the accepted findings and agrees they are real. If v2 does not beat v1, step 2 is reported as not adding value and we decide together whether to keep it.

## Not in step 2

Negative Nancy (a second round) stays parked until this one round proves its worth. The old Blow it up's separate challenge stage is folded into the leader's ruling.
