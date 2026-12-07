# Squad

Squad asks one question, **"What do you want to plan?"**, then sends your idea to six AI models at the same time. Each writes a complete product requirements document (PRD). The Squad Leader reads them all and writes one Ultimate PRD that takes the best of each.

Everything is saved as Markdown in the folder you started Squad from.

## Quick start

1. Get an OpenRouter key (free to create): https://openrouter.ai/keys
2. Install Squad (`install.sh`, Homebrew, or `cargo install --path crates/squad-cli`).
3. Run `squad setup` and paste your key. It writes `~/.config/squad/.env` (private to you).
4. Run `squad`. The start menu offers **💡 Plan My Idea** (recommended, preselected; or press 1), **🥊 Start Debate** (2: two models argue a question and a third judges them, with the defaults, see below), **🔧 Custom debate** (3: pick the models and rounds first), **📂 Open a saved plan or debate** (4: a type-ahead list of your `./squad-prds/` plans and 🥊 `./squad-debates/` debates, newest first) and **🚪 Quit** (5 or Esc). Choose Plan My Idea, type your idea, press Enter. Esc in the idea box returns to the menu. Each run saves your idea as `idea.txt` in its folder.

Squad first shows the **worst-case price** and asks before spending anything. A typical idea costs a few dollars: about $2-4 for the six PRDs and $2-4 for the combine, at today's OpenRouter prices.

## Using it

| Key | What it does |
|---|---|
| Enter | Send your idea; approve a price; on the results, the recommended step of the Next list at a decision point (while a step runs, one plain "While you wait" line shows instead and Enter and 1-9 do nothing) |
| o | Open the focused PRD in the reader |
| Tab / → | Next tab |
| Shift-Tab / ← | Previous tab |
| Esc | Go back (or cancel a price) |
| c | While Blow it up runs: give the auto-camera back (Tab, arrows or Enter take it over) |
| f, v, u | On the Blow it up tab: findings, v2, the original Ultimate PRD |
| a | Agent prompt: copy, save or open a ready-to-paste build prompt for the Ultimate PRD or v2 (also the "Build it with your coding agent" step of the Next list; not repeated in the footer) |
| p | Show or hide the prompt Squad sent (folded to one line by default) |
| r | Retry a failed member (price first) |
| n | New idea (when nothing is running) |
| ? | Show every key (the footer shows the main ones and "? More keys" on narrow terminals) |
| q, Ctrl-C | Quit |

While a phase runs, the footer shows `⏱ 1m 12s · spent $0.0310 of up to $0.42`: elapsed time and what is counted against the price you approved.

The results screen has one tab per model plus **★ Combine → Ultimate PRD**. A model's tab shows live progress, then the PRD, or why it failed. Combine unlocks when every model has finished or failed and at least two PRDs exist. In the reader: arrows or j/k scroll, PgUp/PgDn page, Home/End jump, Esc returns.

Files land in `./squad-prds/<idea>/`:

```
squad-prds/a-tiny-habit-tracker/a-tiny-habit-tracker-opus.prd.md
squad-prds/a-tiny-habit-tracker/a-tiny-habit-tracker-ultimate.prd.md
```

Each folder also keeps `run.json`, the cost of every stage and the total, so a reopened run shows what it really cost (folders from older versions say "not recorded"). Milestones (a writer landing, all writers done, combine starting and finishing, the finished plan) have their own short effects in blank cells of the screen; `SQUAD_FX=lite` or `off`, mono and reduced motion turn them into static cues.

A later run with the same idea uses `a-tiny-habit-tracker-2`, and so on. Each PRD is checked for the 13 required sections; one that is missing some is reformatted once by a cheap model (never shortened).

## Model Debate

**🥊 Start Debate** (start menu, 2) makes two models argue a question while a third judges. It costs a fraction of a PRD run and saves a log you can research from.

**Start Debate** goes straight to the question box with the defaults: GPT Sol vs Gemini Neon, judged by Opus, 3 rounds, all on low reasoning. The line above the box names them; **Ctrl+O** opens the pickers below, prefilled with the current choices, and finishing them returns to the box with your question kept. If a default model is not in OpenRouter's catalog the box says which one, and Enter opens the replacement picker instead of dead-ending. **🔧 Custom debate** (menu 3) starts at the pickers.

Override the defaults in `.env` (or the environment): `SQUAD_DEBATE_MODEL_A`, `SQUAD_DEBATE_MODEL_B`, `SQUAD_DEBATE_JUDGE` (model ids, for example `~openai/gpt-sol-latest`) and `SQUAD_DEBATE_ROUNDS` (1 to 10). Blank or invalid values keep the built-in default.

**Saved debates.** 📂 Open a saved plan or debate also lists the folders in `./squad-debates/`, tagged 🥊. Opening one shows its log in a reader (Tab switches to the summary when one exists, Esc goes back) with the options **Summarize and save (recommended)** (priced first unless YOLO is on; the summary is written beside the log and the log is not touched), **Start a new debate on the same question** and **Back**.

1. **Pick the models.** Model 1 argues side A, model 2 side B, then the judge. Each is a type-ahead list of OpenRouter's models with price and a short label; the recommended default is first and marked (GPT Sol, Gemini Neon, judge Claude Opus). Model 2's list never offers model 1; pick a judge from a third company so it has no family bias.
2. **Rounds.** 3 is recommended; 1 to 10 are offered (type a number to jump).
3. **The question.** "What should they debate?" with a faded example that changes every few seconds while the box is empty (for example "Is WebGPU or Three.js better for web 3D?"). For an "X or Y" question each model gets one option; any other question has side A argue for and side B against. Enter gets the price and then starts (with YOLO on, it starts at once); Ctrl+O on the Start Debate path changes the models or rounds.
4. **The price.** The worst case is shown first and you approve it (Enter) or cancel (Esc). With YOLO on there is no price screen, and `SQUAD_DAILY_MAX_USD` still stops it. Every call is low reasoning effort.
5. **The debate.** Each round both sides argue, one after the other: the opener, then a rebuttal of it. A always opens a round and B answers, so no side speaks twice in a row, and each turn is told not to repeat earlier points. A turn is held to about 400 words in the prompt and by a token limit. Both sides stream live: two columns on a wide terminal (100+ columns), one side at a time on a narrow one (Tab switches). `p` unfolds every prompt exactly as sent, `t` shows the model's reasoning (folded to "💭 thinking…" with the seconds by default), `d` shows a provider's own error text, and the arrows, PgUp/PgDn and End scroll. Esc asks whether to keep going, finish the turn and judge what exists, or stop.
6. **A debater that fails for good** (3 tries) stops the debate and asks: try again (recommended), swap in the fallback model (when `SQUAD_FALLBACK_MODELS` has one), or end the debate and judge what exists.
7. **The judge** sees the transcript only as Debater A and Debater B, never the model names, weighs factual accuracy and names any claim that is wrong. While it thinks, the screen shows the question, each side's position, the turn counts and a live "writing its ruling" line; the raw answer is hidden (it would give the winner away) until you press `t`. It returns a winner (or a tie), a score for each round, the strongest argument of each side and what would change the outcome. Then the winner is revealed with fireworks, and then who was who. Enter skips the reveal; `t` shows the judge's own call. Reduced motion (`SQUAD_FX=off`) and mono show everything at once.
8. **The end screen:** 🔄 **Start Fresh** (back to the menu), 💾 **Save Log**, 📝 **Summarize and Save Log** (recommended) and 🚪 **Exit**. A saved item shows "✓ saved" and the recommendation moves on (Summarize after Save Log, then Start Fresh); `r` reads the ruling again, and the cost line reads "Debate $x · Summary $y · Total $z". Saved files, with their absolute paths shown afterwards:

```
squad-debates/is-webgpu-or-three-js-better/is-webgpu-or-three-js-better-debate-log.md      (the raw back-and-forth and the ruling)
squad-debates/is-webgpu-or-three-js-better/is-webgpu-or-three-js-better-debate-summary.md  (the Squad Leader's research summary)
```

The summary is written by the Squad Leader (`SQUAD_JUDGE_MODEL`, low effort) from the debate and the ruling; its price is shown first, unless YOLO is on. "Points both sides accepted" lists only claims both sides explicitly conceded; contested points go under "Still disputed". A later debate with the same question uses `-2`, and so on.

## YOLO mode

Press Shift+Y on the start menu (Tab on the idea box) to roll the whole chain by itself: writers, combine, Blow it up, then the "Your plan is ready" finale with the agent prompt. A debate with YOLO on also skips its price screens: Shift+Y toggles it on every debate screen (Ctrl+Y or Tab on the pickers and the question box, where a capital Y is text), the header shows "🎲 YOLO on", and turning it off means the next paid step, the summary, shows its price. There are no price screens; `SQUAD_DAILY_MAX_USD` is the safety net and still stops the run. `x` pauses it (Esc does not) and Shift+Y resumes. YOLO only auto-approves a run you started with it on: turning it off (Shift+Y, Tab on the idea box) ends the run's permission to spend at once, and a new plan or an opened folder starts clean. If a reader is open when the chain finishes, a banner says "Your plan is ready · F to open" and the finale opens on F or when you close the reader. The setting is remembered as `SET_YOLO=1` (on) or `SET_YOLO=0` (off) in `.env`; `SET_YOLO` in the environment overrides the file.

## Blow it up

Once the Ultimate PRD exists, the **💥 Blow it up** tab becomes available. Enter shows the worst-case price and asks. Then every member reads the Ultimate PRD and lists its worst defects at the same time, and the Squad Leader rules ACCEPT or REJECT on each (reviewers are labelled A, B, C in random order, never by model) and writes **Ultimate v2** with the accepted fixes. If v2 lost a section or under 80% of v1's words, v1 stays and the screen says why; v1 is never overwritten.

```
squad-prds/a-tiny-habit-tracker/a-tiny-habit-tracker-ultimate-v2.prd.md   (the revised PRD)
squad-prds/a-tiny-habit-tracker/a-tiny-habit-tracker-blow-it-up.md        (every defect, then the rulings)
```

On the blow tab: Enter reads v2, `f` the findings, `v` v2, `u` the original. To blow up a run you already have, without paying for new PRDs: `squad --open ./squad-prds/<idea> --idea "what you typed"`.

## Configuration

Squad reads `./.env`, else `~/.config/squad/.env` (macOS: `~/Library/Application Support/squad/.env`), or the file named by `--env-file`. Process environment variables win. See [`.env.example`](.env.example):

```dotenv
OPENROUTER_API_KEY=
SQUAD_JUDGE_MODEL=~anthropic/claude-fable-latest
SQUAD_MODEL_GEMINI=~google/gemini-neon-latest
SQUAD_MODEL_OPUS=~anthropic/claude-opus-latest
SQUAD_MODEL_GPT=~openai/gpt-sol-latest
SQUAD_MODEL_GROK=~x-ai/grok-latest
SQUAD_MODEL_DEEPSEEK=~deepseek/deepseek-flash-latest
SQUAD_MODEL_KIMI=~moonshotai/kimi-pro-latest
SQUAD_FORMAT_MODEL=~deepseek/deepseek-flash-latest
# SQUAD_FALLBACK_MODELS=minimax/minimax-m4,meta/muse-ember
# SQUAD_DAILY_MAX_USD=150
```

Models ending in `-latest` are OpenRouter aliases, priced from OpenRouter's own model list. A model OpenRouter does not list is skipped, with the reason shown, rather than called at an unknown price.

## Money

- The worst case (every allowed output token at the listed price) is shown, and your approval asked, before the six calls and before the combine.
- The real cost is shown afterwards. It is usually well under the worst case.
- `SQUAD_DAILY_MAX_USD` (default 150) is a hard daily cap; Squad refuses to start work that would pass it.
- An attempt whose outcome is unknown (a dropped connection) is counted at its maximum.
- A failed call is tried again on the same model, up to 3 attempts with a 5 s wait, then on each model in `SQUAD_FALLBACK_MODELS` (default `minimax/minimax-m4,meta/muse-ember`), 3 tries each. Errors a retry cannot change (HTTP 400, 401, 403, 404, 422) are not retried: the call goes straight to the next fallback with a plain line saying so, while 429, 5xx and timeouts keep their retries. The Squad Leader is tried 3 times and never falls back. The price screen shows the worst case of all of it ("up to $X extra, approved now"), every attempt counts against the daily cap at its real cost (worst case when unknown), and retrying stops if the cap would be passed. A fallback's PRD is saved as `<idea>-<member>-via-<fallback>.prd.md`.

## Other commands

- `squad doctor [--online]`: show the configuration; with `--online`, check every model is listed with a price.
- `squad setup`: enter your key and write the configuration file.
- `squad theme list` / `squad theme new <name> --from dracula`, and `--theme <name>`: see [THEMES.md](THEMES.md).
- `squad -y` / `squad --yolo`: start with YOLO on for this session (no price screens; the daily cap still applies). It beats `SET_YOLO`, is never written to `.env`, and Shift+Y still toggles in the app.
- `squad --help`, `squad --version`.

## Building

```sh
cargo build --release     # two crates: squad-ui (look and feel) and squad-cli (the app)
cargo nextest run --workspace
```

Earlier versions had many more features (modes, `run plan`, MCP, sessions). They were removed on purpose and live in git history on the branch `archive/full-squad-1.0`; `docs/steps/parked.md` lists what to bring back. The plan for this version is in `docs/steps/step-1.md`.

License: Apache-2.0.
