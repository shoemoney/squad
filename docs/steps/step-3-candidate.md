# Step 3 (candidate) — Score first; the top scorer becomes Squad Leader

Status: idea from Jeremy (2026-12-06), parked until step 2 (Blow it up) is proven. One step at a time.

## Idea
Before the combine, score all finished PRDs. The member whose PRD scores highest becomes the Squad Leader for the combine (and for Blow it up's ruling), instead of a fixed `SQUAD_JUDGE_MODEL`.

## Why
- Cost: the leader call is about 65% of a run today (Fable, $40 per million output tokens; run of 2026-12-06: $3.03 of $4.68). If GPT-Sol ($10/M) wins, the combine costs about a quarter.
- Quality: the leader is the model that just proved it writes the best plan for this idea.
- Transparency: the user sees a scoreboard of all PRDs.

## Decision (Jeremy, 2026-12-06)
Scorer: **Claude Haiku 5.5** (`~anthropic/claude-haiku-latest`, $0.10/$0.50 per million, a few cents per run) scores every finished PRD blind, using the same retry-and-fallback system as the members: up to 3 tries 5 seconds apart, then DeepSeek Flash (`~deepseek/deepseek-flash-latest`), then MiniMax M4 (`minimax/minimax-m4`), 3 tries each. Configurable as `SQUAD_SCORER_MODEL` and `SQUAD_SCORER_FALLBACK_MODELS`. The screen shows which model scored. Why Haiku (revised the same day): Artificial Analysis Intelligence Index on OpenRouter, 2026-12-06: Haiku 5.5 = 37, DeepSeek Flash = 32, Gemini 3.8 Flash = 31 (at $4.12/M output, 8x Haiku). DeepSeek Flash was also rate-limited on 3 of 3 runs that day. The first plan (DeepSeek Flash, falling back to Gemini 3.8 Flash) is superseded. Options that were considered:
- Peer review (recommended): each member scores the other PRDs blind, never its own; averages pick the leader. About $0.50-1 per run.
- One cheap judge (chosen: Haiku 5.5): about $0.01, noisy (today's 13-judge panel disagreed by up to 1.5 points on one PRD).
- Small cheap panel (3 fast models): about $0.05.

## Proof required
First, before any code: Haiku scores the existing PRDs with the jury prompt, and its ranking is compared with the 13-judge panel. If the order disagrees badly, the cheap judge is wrong and we stop here.

Every comparison uses the score ladder (Jeremy, 2026-12-06): the idea typed as-is into one model (no prompt of ours) → first PRD → Combined → v2 → this step, all on the same blind panel.

Top-scorer-led Ultimate vs Fable-led Ultimate on the same PRDs: blind askem head-to-head, both A/B orders, plus the cost difference. Watch for self-preference (the leader favouring its own plan even when anonymised).

## Data to start from
Blind askem scores of the 2026-12-06 SHOE run (step 1 prompts): GPT 9.22, Kimi 9.20, Opus 8.93, Gemini 8.69, Grok 8.29, Ultimate (Fable) 9.23. Files: /data/Projects/Squad-test-runs/shoe-marketplace-tournament/step1-2026-12-06/.
