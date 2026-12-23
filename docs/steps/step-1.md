# Step 1 — Six models write a PRD, the Squad Leader combines them

Status: building. Owner of the requirements: Jeremy. One step at a time: nothing beyond this step is built until this step is proven on real models and Jeremy has seen it.

## What step 1 is

1. Squad asks **"What do you want to build?"**
2. Jeremy types the idea and presses Enter.
3. All six Squad members get the idea **at the same time**, each wrapped in the same preprompt and postprompt (below), and each writes a complete PRD.
4. Each PRD is checked locally for the 13 required sections. Only if a PRD is missing sections, a cheap fast model reformats it (it may move text, never delete it).
5. The results screen appears right away and fills in as models finish (decided 2026-12-06: open as they land):
   - one tab per model plus a special tab, **★ Combine → Ultimate PRD**;
   - a model's tab shows live progress until its PRD lands, then the PRD can be opened; a failed model's tab shows why;
   - ★ Combine unlocks when every model has finished or failed and at least 2 PRDs exist;
   - Tab / → moves right, Shift-Tab / ← moves left, **Enter** opens the selected PRD full screen, **Esc** goes back.
6. Choosing **★ Combine → Ultimate PRD** sends ALL finished PRDs to the Squad Leader (the ultimate judge) with the leader prompt (below). The result is shown in the same reader. (What happens after that is step 2.) Since then, Plan My Idea first asks up to 5 questions about the disagreements, see [ask me first](step-3-ask-first.md).
7. Every PRD is saved the moment it lands, and the Ultimate PRD when it is written, in the folder Squad was started from:
   `./squad-prds/<idea>/<idea>-<model>.prd.md` and `./squad-prds/<idea>/<idea>-ultimate.prd.md`
   (`<idea>` is a short lowercase slug of the idea; `<model>` is the member name such as `opus`; if the idea folder already exists from an earlier run, the new run uses `<idea>-2`, `<idea>-3`, …). The results screen shows the folder.

Everything else (the 19 modes, `run plan` and its six stages, `$mode` commands, Now-what menus for modes) is removed from what the user can reach. The look (themes, banner, colours, motion, layout) stays exactly as it is.

## Environment file

```dotenv
OPENROUTER_API_KEY=

# Ultimate judge (Squad Leader)
SQUAD_JUDGE_MODEL=~anthropic/claude-fable-latest

# Default Squad members
SQUAD_MODEL_GEMINI=~google/gemini-neon-latest
SQUAD_MODEL_OPUS=~anthropic/claude-opus-latest
SQUAD_MODEL_GPT=~openai/gpt-sol-latest
SQUAD_MODEL_GROK=~x-ai/grok-latest
SQUAD_MODEL_DEEPSEEK=~deepseek/deepseek-flash-latest
SQUAD_MODEL_KIMI=~moonshotai/kimi-pro-latest

# Cheap fast model used only to repair a PRD that is missing required sections
SQUAD_FORMAT_MODEL=~deepseek/deepseek-flash-latest

# Models a member falls back to, in order, after 3 failed tries of its own (added in the step 1 close-out)
SQUAD_FALLBACK_MODELS=minimax/minimax-m4,meta/muse-ember
```

All seven `~…-latest` aliases were checked against OpenRouter's model list on 2026-12-06: all exist.

## Prompts

Each member call is two messages. **System** = the preprompt. **User** = `USER IDEA:` + the idea + the postprompt. Keeping the rules in the system message and the required structure right after the idea makes models follow both.

### Preprompt (system message)

```text
You are a principal product manager and staff engineer who writes in-depth, implementation-ready plans. Your PRDs are specific enough that an engineer or a coding agent can start building immediately with zero follow-up.

NON-NEGOTIABLE BEHAVIOR:
- You NEVER ask the user a question. You always deliver the complete PRD in one response.
- Build exactly what the user asked for. Do not reinterpret, rename or reframe the product into something else. Where the idea is vague, choose the most sensible reading of the user's own words, commit to it, and label it DECISION with a one-line reason.
- Prefer the simplest design that fully works. Every mechanism you introduce must be specified end to end (who calls it, what state it changes, how it fails); an extra mechanism that is half-specified is worse than none.
- You are concrete. Name the exact technologies, data structures, screens, endpoints, file names, numeric targets and edge cases. Never use "robust", "seamless" or "user-friendly" unless you define them measurably.
- You are honest. Never invent facts about real products, laws or APIs. When something depends on an outside fact, mark it VERIFY and continue with your best assumption.
- You think across the whole lifecycle: design, build, test, launch, operate, and what can go wrong.
```

### User message

```text
USER IDEA:
{the idea exactly as typed}

Create the complete PRD for this project from start to finish, using exactly this structure and numbering:

1. Product summary: what is being built, in the user's own terms; one-line pitch; target user; the core problem it solves.
2. Decisions made: a numbered list of every DECISION you made on the user's behalf (platform, stack, art style, monetization, scope, and so on), each with a one-line reason.
3. Scope: MVP features, stretch features, and explicit non-goals.
4. Users and key scenarios: user stories, each with acceptance criteria.
5. Functional requirements: numbered FR-1, FR-2 and so on, each testable.
6. Non-functional requirements: performance, security, privacy, accessibility and reliability, with numeric targets.
7. Technical design: stack with reasons, architecture, data model, key interfaces, third-party services, and folder or module layout.
8. Phases and milestones: for each phase the goal, a duration estimate, and numbered line items. Each line item states what to build, its dependencies, and its definition of done.
9. Definition of done: for every milestone and every line item, exactly what done looks like as observable, checkable criteria (a test passes, a metric is met, a demo works). Never write "works well" or "is complete" on its own.
10. Testing plan: unit, integration, end-to-end and manual tests, naming the cases that matter most.
11. Release and operations: build, deployment, monitoring, analytics, rollback, support, and a launch plan.
12. Risks: a table of risk, likelihood, impact and mitigation.
13. Ready-to-code checklist: the first 15 tasks in order, each small enough to finish in one day, each with its own done criteria.

RULES:
- Number everything so it can be referenced. Use tables where they help.
- Do not skip any section. If one truly does not apply, say why in one line.
- Never ask a question. Never end with an offer to continue. End with the checklist.
- Output only the PRD in Markdown.
- Before you finish: where the project calls for them, make sure section 8 defines its phases, milestones and the numbered line items under each. Always define clearly what done looks like: section 9 gives every phase, milestone and line item (for a small project, every feature) its own observable, checkable definition of done.
```

### Squad Leader prompt (ultimate judge)

Jeremy's combine prompt (2026-12-06), adapted to one call: the plans arrive in the message as anonymised files, the three outputs are parts of one answer that Squad saves as `<idea>-combine-analysis.md` (with a header naming which member wrote which file), `<idea>-ultimate.prd.md` (the master PRD, 16 sections) and `<idea>-combine-audit.md`. The leader gets the model's full output limit (128k tokens for Opus). An answer without `# Master PRD` is saved whole as the Ultimate. The leader gets the same system message, then:

```text
USER IDEA:
{the idea exactly as typed}

You are a principal product manager and staff engineer. Your job is to read every source PRD below and merge them into ONE complete, extremely detailed master PRD.

The {N} source PRDs were written independently for this idea by different expert models. They are below in full, in random order, as the files {list}.

## Step 1: Read everything
Read every file in full. Do not skim and do not skip any.

## Step 2: Analyze before writing
Write the analysis first, as the part headed `# Analysis`. It contains:
- The source files, each with its approximate word count.
- A one-paragraph summary of each source file, and the file's apparent purpose.
- A traceability table: every requirement, feature, constraint, risk, milestone and decision found, with its source filename and section.
- A list of CONFLICTS between files (different technologies, dates, scope, numbers, names). For each, record both versions, then choose the better one and give a one-line reason. Do not ask which to choose; make the decision.
- A list of DUPLICATES and how you merged them.
- A list of GAPS: things the files imply but never define.

## Step 3: Write the master PRD
Then write the part headed `# Master PRD`. It must be very verbose and complete: preserve every detail from the sources, and add the specifics needed to fill gaps. Never drop a requirement just to save space. Use exactly this structure, as numbered `##` headings:

1. Executive summary: goal, target users, value, and success metrics.
2. Source map: which source file contributed to which part of the PRD.
3. Decisions and assumptions: every conflict resolution and gap-filling choice, tagged DECISION or ASSUMPTION, each with a reason. Mark anything dependent on an outside fact as VERIFY.
4. Scope: must-have (MVP), later phases, and explicit non-goals.
5. Users, personas and key scenarios: user stories with acceptance criteria.
6. Functional requirements: numbered FR-001, FR-002 and so on, each testable, each citing its source file.
7. Non-functional requirements: performance, security, privacy, compliance, accessibility, reliability, observability, with numeric targets.
8. Architecture and technical design: stack and reasons, components, data model, interfaces and APIs, infrastructure, security design, folder or module layout.
9. Phases and milestones: for each phase give its goal, entry criteria, duration estimate, dependencies, and numbered line items (for example 2.3.4). Each line item includes: what to build, owner or role, dependencies, inputs, outputs, and a DONE block.
10. Definition of done: EVERY phase, milestone and line item has a DONE block with observable, checkable criteria (a test passes, a metric is met, a demo works, a document is approved). Never write vague criteria such as "works well" or "is complete".
11. Testing and QA plan: unit, integration, end-to-end, security, performance and manual tests, with the cases that matter most.
12. Release, deployment and operations: environments, CI/CD, monitoring, alerting, rollback, runbooks, support.
13. Risks and mitigations: table with likelihood, impact, owner, mitigation.
14. Dependencies and open items: external services, approvals, legal or compliance gates, and unresolved items marked VERIFY.
15. Traceability matrix: requirement ID, source file and section, phase, and the line item that implements it. Every requirement must map to at least one line item.
16. Ready-to-code checklist: the first 20 tasks in order, each finishable in a day, each with its own DONE criteria.

## Rules
- NEVER ask questions. Make the best decision, record it, and keep going.
- Number everything so it can be cross-referenced.
- Be bold and specific: name exact technologies, files, numbers and edge cases.
- You have room for a very long answer, up to about 90,000 words. Use what the plan needs, and always finish all three parts.
- Preserve any legal, safety or compliance constraints from the sources. If sources disagree on one, keep the stricter version.

## Step 4: Verify before finishing
Plan the master PRD so that every check below passes. Then write the part headed `# Audit`, giving PASS or FAIL with evidence for each check:
1. Every source file is listed in the source map.
2. Every requirement from the analysis appears in the master PRD.
3. Every line item has a DONE block.
4. Every requirement maps to a line item in the traceability matrix.
5. No section from the structure above is missing.

End the audit with a short report: the number of files read, requirements merged, conflicts resolved and line items created.

Output exactly these three parts, in this order, and nothing else: `# Analysis`, `# Master PRD`, `# Audit`.

=== plan-a.prd ===
...
```

### Format repair (cheap model, only when sections are missing)

```text
The PRD below must use exactly these 13 numbered top-level sections: {list}. Reorganise it into that structure. Keep every sentence, number, table and list item: move text, never delete or summarise it. Where a section has no content, write one line saying it was not covered. Output only the PRD in Markdown.
```

### Why these changes to the draft prompts

- The idea goes between the rules and the structure, so each model reads the rules first and the required structure last, right before it writes.
- The leader sees plans as plan-a.prd, plan-b.prd... in random order, never model names, so it judges content, not brands.
- Jeremy's combine prompt replaces "pick one direction": the leader analyses every source (summaries, traceability, conflicts with a decision each, duplicates, gaps), then writes a 16-section master PRD that preserves every detail, then audits it.
- The cheap model never rewrites a good PRD. It only reorganises one that is missing sections, and it may not delete text. A cheap model rewriting frontier output would lower its quality.
- Measured evidence for the design (2026-12-06, blind panel of about 13 judge models): one strong model writing from five independent plans scored 9.26-9.30 against 8.94-9.04 for a single Opus PRD on the same idea. Combining independent plans is where the value is.

## Decisions taken with Jeremy (2026-12-06)

- Finished PRDs open as they land; Combine waits for all.
- No length target in the prompt (PRDs ran 5,700-22,000 words in testing).
- Format repair model: DeepSeek Flash ($0.20 per million output tokens), not Gemini Flash ($7.50).
- Save path: `./squad-prds/<idea>/<idea>-<model>.prd.md`.
- Expected cost per idea at today's OpenRouter prices: about $4-8 (six PRDs $2-4, Fable combine $2-4).
- Step 1 deletes the 19 modes, `run plan`, MCP, export and every other feature step 1 does not use, instead of hiding them (decided 2026-12-06). Git history is the archive: branch `archive/full-squad-1.0`. The visual identity (themes, banner, colours, motion, layout) is kept. See `docs/steps/parked.md` for features to bring back later.

## Generation settings (learned the hard way)

- Every member call and the leader call: up to 64,000 output tokens, reasoning effort medium. Anthropic and OpenAI models ignore reasoning token budgets, and a smaller limit cut PRDs off mid-document.
- Time limit per call scales with the allowance (up to 30 minutes); a slow model (Grok has been the slowest) never blocks the others from showing.
- Money rules stay: show the worst-case price before spending, ask before paid work, show the real cost after.

## Definition of done for step 1

1. With only the `.env` above, `squad` opens on "What do you want to build?".
2. One idea → six PRDs requested in parallel; each row shows live progress; a failed model shows its reason and never blocks the rest.
3. Every finished PRD has all 13 sections (checked locally; repaired once by the format model if not).
4. Results screen: six model tabs plus ★ Combine → Ultimate PRD; Tab/Shift-Tab/arrows, Enter, Esc work as described; the reader scrolls a long PRD smoothly.
5. ★ Combine produces the Ultimate PRD from all finished PRDs and shows it in the reader.
6. All seven files are saved and the folder is shown.
7. No mode, `$command` or `run plan` stage is reachable.
8. Proven live on Jeremy's Mac with real models on one idea, recorded, and shown to Jeremy before step 2 starts.

## Step 1 revision A (2026-12-06)

Three changes after the first live run. Nothing else changed.

1. **Everything visible, live.**
   - A member's view shows the exact prompt that was sent (system message, then user message, labelled), then the model's text streaming in as tokens arrive. Reasoning deltas, when OpenRouter streams them, show in a dim "thinking" block apart from the answer.
   - A format repair shows its own prompt and output in that member's view; a retry does the same.
   - The Combine view shows the full leader prompt (system plus user, with every Plan A...) and then the Squad Leader's output live.
   - The full text is stored, not a preview. Saved `.prd.md` files stay PRD-only.
   - Auto-follow keeps the newest text on screen; Up/Down, PgUp/PgDn and Home scroll back without being pulled forward; End resumes following.
   - How it stays smooth: finished lines are wrapped once and cached per width, only the unfinished last line is wrapped again, only the rows in view are built, the engine sends one batch per network read, and the terminal loop draws at most about 30 times a second.
2. **Results screen layout.** A "Ready to read" panel on its own background at the top: "Select a model's PRD to read while the others come in". It lists finished PRDs, failed members (marked) and Combine (locked until ready). Tab/Shift-Tab/arrows move focus; Enter opens the full-screen reader; Esc returns. Below it, a "Watching" line (all models) and the live view of the focused one, with a line saying what Enter will do.
3. **Manual retry.** On a failed member, `r` shows that model's worst-case price and asks (Enter approves, Esc cancels), then calls it once. Never automatic. The provider's real error text (status, message, provider name, raw text) is shown.

## Step 1 revision B (2026-12-06): faithful, simple prompts
A raw-idea ladder (the idea typed plain into one model, no prompt of ours) showed the old prompt lowering 3 of 5 models. Same 13 judges, SHOE idea:
- Grok: 8.88 plain, 8.29 with the old prompt.
- Opus: 9.14 plain, 8.93 with the old prompt.
- Plain Kimi scored 9.27, level with the Ultimate at 9.23.

The judges' reasons named two causes:
- The product was reframed. One judge wrote "replaces the requested buy/sell marketplace with compute rental".
- Invented branded mechanisms were left half specified.

Revision B makes three changes:
- It drops the "bold, creative, signature hook, seed not ceiling" wording.
- It adds "build exactly what the user asked for" and "simplest design that fully works; every mechanism specified end to end".
- Section 1 becomes "Product summary", and the leader picks the most faithful and sound plan as its base instead of the "strongest creative direction".

Test with the revised prompt, same panel: Grok scored 8.91 and Opus 9.24. Jeremy approved it the same day. Definition of done for step 1 (revised later that evening):
- No plain-answer baselines. Jeremy: "forget the plain answers".
- The judge prompt is only the brief, the PRD and "Score this PRD out of 10." No criteria list, and nothing about length.
- The Ultimate must beat the best writer PRD in a blind head-to-head, run in both orders.

## Reasoning effort (Jeremy, 2026-12-06)
Members write their PRDs at **low** reasoning effort (also their Blow it up attacks and format repairs). The Squad Leader (Opus) combines and rules at **low** too: it was set to high, then lowered the same evening before its first combine. Jeremy's combine prompt already makes it write its analysis out, and on Claude a high effort reserves most of max_tokens for hidden thinking, which would squeeze the master PRD. Before this, every call used medium. Constants `MEMBER_EFFORT` and `LEADER_EFFORT` live in `money.rs`.

## Next lineup change, queued (Jeremy, 2026-12-06: "use the glm where you want")
After the revision B run is scored, GLM 5.4 (`z-ai/glm-5.4`, pinned because `~z-ai/glm-latest` still showed 5.3 pricing; $1.40/$4.40, AA index 42) replaces Grok (index 35, about $6/M output, last in the blind jury). One change, one test. GLM then leaves the judge panel so that no judge scores its own family's plan.
After that, still one change per run (checked against the Artificial Analysis index Jeremy shared, 2026-12-06):
1. ~~MiniMax M4 replaces DeepSeek Flash as a writer.~~ Dropped the same evening. MiniMax ignores low reasoning effort: it thought through 125k characters before writing, so the DeepSeek slot took 27 minutes against 7 for the other writers. Instead, Qwen4 Max (`qwen/qwen4-max`, 43, $4.27) replaces DeepSeek Flash, timing measured.
   Fallbacks become Haiku 5.5 first (fast, reliable), then MiniMax M4. The format-repair model moves from DeepSeek Flash (HTTP 429 all day) to Haiku 5.5.
2. A sixth company's writer is tried only if the five-writer runs leave room on time and cost.

Rule kept: one writer per company, and no Anthropic writers while Opus leads.

## Result: revision B with Jeremy's combine prompt (SHOE idea, 2026-12-06)
Setup:
- 5 writers on low effort: Gemini, GPT, Grok, Kimi, and the DeepSeek slot (written by MiniMax after HTTP 429).
- Opus combines on low effort with Jeremy's prompt.
- Cost: writers $0.84, combine $1.85, total $2.69. The old run cost $4.68.
- Time: combine 9 minutes. The DeepSeek slot took 27 minutes because MiniMax ignores low effort.

Judging:
- The judge prompt is neutral: brief, PRD, "score it" or "which is better". No criteria.
- A full round robin of all 6 PRDs, every pair in both orders, 409 judge votes (one per judge; a looping judge's repeats are ignored).
- Position bias: A was chosen 58% of the time.

| PRD | Head-to-head win rate | 0-10 score |
|---|---|---|
| **Ultimate** | **97%** (133/137) | 9.22 |
| GPT | 64% | 9.36 |
| DeepSeek slot (MiniMax) | 59% | 9.11 |
| Kimi | 58% | 9.20 |
| Grok | 13% | 8.71 |
| Gemini | 8% | 8.59 |

Ultimate vs GPT, the best writer: 23 to 3, and it won from both positions.

The control was GPT's PRD cut to sections 1-6 (1,755 of 6,300 words, with no phases, milestones or done criteria). Judges still scored it 8.09. The 0-10 scale is compressed and cannot rank good against great, so **head-to-heads are the scoreboard from now on.**

Step 1 is met on this idea. Before calling it proven, the next idea gets the same treatment. Grok and Gemini (at low effort) are clearly the weakest writers, which backs the queued GLM 5.4 swap.

## Fallback: Haiku only (Jeremy, 2026-12-06: "why wouldnt we just do claude-haiku-latest and call it good")
`SQUAD_FALLBACK_MODELS=~anthropic/claude-haiku-latest`. MiniMax M4 was dropped as a second fallback because it ignores low reasoning effort and took 20 minutes. If Haiku is down, Anthropic is likely down too, and then the Opus leader cannot run either. A run needs only 2 finished writers.


## Confirmed on a second idea: clinic scheduling (2026-12-06)
Same setup:
- 5 writers on low effort; Haiku filled the DeepSeek slot after HTTP 429.
- Opus combines on low effort with Jeremy's prompt.
- Cost: writers $0.64. Combine: a 14,642-word master PRD with 41 conflicts resolved and 62 line items; self-audit 5/5 PASS.

Neutral round robin: every pair in both orders, 405 judge votes, position bias 61% to A.

| PRD | Head-to-head win rate |
|---|---|
| **Ultimate** | **96%** (129/134) |
| Kimi | 59% |
| DeepSeek slot (Haiku) | 57% |
| GPT | 56% |
| Grok | 27% |
| Gemini | 4% |

**Step 1 is proven on two different ideas:** the Ultimate won 97% and 96% of its head-to-heads. The tally counts one vote per judge, because one judge (Ling) looped and repeated its JSON 116 times. Gemini at low effort came last on both ideas, so it gets replaced after Grok.
