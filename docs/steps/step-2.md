# Step 2 — Blow it up (light, one round)

Status: spec. Starts only after the step 1 close-out below is merged. One step at a time.

## Step 1 close-out (do first, separate commit)

1. Price screen title says the real member count ("Four PRDs…", "Six PRDs…"), never a fixed "Six".
2. A refusal that arrives as an HTTP error before any streamed byte (429 rate limit, 404 no endpoint) is a definite no-charge: count $0, not "up to $X, may have been billed".
3. **A failed member call never ends as an empty failed tab** (Jeremy's decision, 2026-12-06; replaces "never resend a possibly-billed call" for model calls). On any failure (HTTP error, 429, 5xx, dropped stream, timeout, cut-off or empty answer) the same model is tried again, up to 3 attempts in all, with a flat 5 s wait between attempts (a provider `Retry-After` replaces it only when longer, capped at 60 s). The member view shows OpenRouter's real status and error text and a countdown: `OpenRouter returned HTTP 429: <message> — retrying in 5 s — attempt 2 of 3 · falls back to minimax/minimax-m4 after 3 failures`.
4. After 3 failures the member falls back, in order, to the models in `SQUAD_FALLBACK_MODELS` (default `minimax/minimax-m4,meta/muse-ember`), each also up to 3 attempts with the same messages (`Fallback 1 of 2: minimax/minimax-m4, attempt 1 of 3`). The tab shows `deepseek → minimax-m4`; the file is `<idea>-<member>-via-<fallback>.prd.md`; the PRD is used like any other. The tab ends failed only when every attempt of every fallback failed, and then lists each attempt's error.
5. The same retry-then-fallback applies to the format repair call and, in step 2, to member attacks. The Squad Leader (combine and the step 2 ruling) is tried up to 3 times on the same model and has no fallback.
6. Money: every attempt is held against the daily cap before it is sent and counted at its real cost (its worst case when unknown). The price screen adds a line `If a model fails: up to 3 tries, then minimax-m4, then muse-ember — up to $X extra, approved now` (X is the worst case of all retries and fallbacks). Retrying stops, with the reason shown, if the daily cap would be passed.
7. Every transcript starts with `Sent to <model> at HH:MM for this idea only. No earlier conversation is included.` and the idea's first line; the sent prompt sits between `<prompt>` and `</prompt>`, faded and folded to one line (`p` shows or hides it); a call that fails before any answer keeps the idea beside the error.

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

Same as step 1: up to 64,000 output tokens, medium effort, time limits scale with the allowance, all text visible, prices shown before spending, every failed attempt is retried and falls back as in the close-out, each counted against the daily cap. Expected cost on the default team: about $2.50-3 per round, about 10 minutes.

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

## Live run 1 (SHOE idea, 2026-12-06): not proven
- Six attackers found 60 defects for $1.39. DeepSeek hit HTTP 429 three times and the MiniMax fallback took over live.
- The leader (Fable) ACCEPTED all 60 and rejected none, so the ruling did not filter anything.
- The full rewrite of the 14,434-word Ultimate hit the 64k output limit. The guard kept v1, as designed. Total $4.50, no v2.
- Open problems:
  - one-call full rewrite cannot fit;
  - the ruling rubber-stamps;
  - attackers get the "visionary PM" system prompt, which is the wrong role for a critic;
  - the price screen lacks the fallback line.
- The same day's raw-idea ladder showed plain Kimi (9.27) scoring level with the Ultimate (9.23), and our prompt lowering 3 of 5 models. Step 1's prompt gets fixed before step 2 resumes.

## Revision plan (after step 1 is confirmed on a second idea)
1. **Patch, don't rewrite.** The leader outputs only the changed sections. Squad splices them into v1, so there is no output-limit cutoff and no lost text.
2. **Attackers get their own system prompt** (Jeremy's direction, 2026-12-06: "adversarial technical reviewers that can spot issues in a PRD that need expanded on, are clearly wrong, or just need more clarification"). Draft:
   > You are an adversarial technical reviewer. You read a PRD the way a skeptical principal engineer and security reviewer would before signing off on it. Your job is to find the places that:
   > - are clearly wrong: incorrect, unsafe, infeasible, or contradicting another part of the PRD;
   > - need to be expanded: too thin for an engineer to build from;
   > - need clarification: two engineers could read them and build different things.
   >
   > You never praise, summarise or rewrite the PRD. You only report issues, each tied to the exact text it is about.

   Each finding states `Type: WRONG | EXPAND | CLARIFY`, `Section`, `Quote` (the exact PRD text), `Problem` and `Fix`.
3. **The ruling filters.** Squad drops any finding whose quote does not appear in the PRD, before the leader sees it. The leader fixes every real WRONG and weighs EXPAND and CLARIFY against length.
4. **Proof** is a blind head-to-head of v2 against v1, in both orders, with neutral judges ("which is better", nothing else).

### Built (branch step-2/blow-revision)
- Attack calls use their own `REVIEWER_SYSTEM` prompt (members still write PRDs with `PREPROMPT`); findings are `Type` / `Section` / `Quote` / `Problem` / `Fix`.
- Quote check before the leader: a finding is dropped unless its quote is in the Ultimate PRD (whitespace collapsed, `*` `_` and backticks stripped, case ignored; `...` or `…` splits a quote into fragments that must appear in order). Dropped findings are listed per reviewer under "Dropped: quote not found in the PRD". With no survivor the leader is not called.
- The leader outputs `# Rulings` and `# Changed sections` (only the sections it changed, each starting with its original heading). Squad splices them into v1 by number (16-section master or 13-section member structure, detected as `guard_v2` does); everything else stays byte for byte. Unknown section numbers are skipped and reported. `guard_v2` and the truncation check still apply.
- The findings file records each replaced section with its word count before and after.
- Not yet proven live; the blind head-to-head in the Definition of done still applies.

## Live run 2 (revised Blow it up, SHOE Ultimate from revision B, 2026-12-06): passed
Run:
- Cost $1.41 (attacks $0.49), about 9 minutes.
- 42 findings: 32 WRONG, 8 EXPAND, 2 CLARIFY. All 42 quotes were found in the PRD, so none were dropped.
- Leader rulings: 33 after merging duplicates, all ACCEPT. Many issues were found independently by 3-4 reviewers.
- Splice: sections 1, 3, 6, 7 and 8 replaced, the rest unchanged byte for byte. v2 has 19,208 words against v1's 16,891.

Verdict (Jeremy, with an outside review): **v2 is better.**
- It is honest about billing: chain-clock time, not verified CPU time.
- It names the risk of a seller delaying `completeJob`, with mitigations.
- The refund claim now carries its real condition (the token has no pause or blocklist).
- Metrics are measurable: a p95 dispatch target and a completion-delay target.
- §7 has concrete non-functional numbers, such as the cold-image pickup math and a restore drill.

Cost of the change: sections grew 30-40% and are harder to skim, and the stricter targets mean more work.

Still open:
- The leader rejected nothing. Cross-examination is the next lever if findings turn out to be junk.
- The price screen still lacks the fallback cost line.
