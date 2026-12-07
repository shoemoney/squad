# Squad

Squad asks one question, **"What do you want to plan?"**, then sends your idea to six AI models at the same time. Each writes a complete product requirements document (PRD). The Squad Leader reads them all and writes one Ultimate PRD that takes the best of each.

Everything is saved as Markdown in the folder you started Squad from.

## Quick start

1. Get an OpenRouter key (free to create): https://openrouter.ai/keys
2. Install Squad (`install.sh`, Homebrew, or `cargo install --path crates/squad-cli`).
3. Run `squad setup` and paste your key. It writes `~/.config/squad/.env` (private to you).
4. Run `squad`. The start menu offers **💡 Plan My Idea** (recommended, preselected; or press 1), **📂 Open a saved plan** (2: a type-ahead list of your `./squad-prds/` folders, newest first) and **🚪 Quit** (3 or Esc). Choose Plan My Idea, type your idea, press Enter. Esc in the idea box returns to the menu. Each run saves your idea as `idea.txt` in its folder.

Squad first shows the **worst-case price** and asks before spending anything. A typical idea costs a few dollars: about $2-4 for the six PRDs and $2-4 for the combine, at today's OpenRouter prices.

## Using it

| Key | What it does |
|---|---|
| Enter | Send your idea; approve a price; on the results, the recommended step of the Next list |
| o | Open the focused PRD in the reader |
| Tab / → | Next tab |
| Shift-Tab / ← | Previous tab |
| Esc | Go back (or cancel a price) |
| c | While Blow it up runs: give the auto-camera back (Tab, arrows or Enter take it over) |
| f, v, u | On the Blow it up tab: findings, v2, the original Ultimate PRD |
| a | Agent prompt: copy, save or open a ready-to-paste build prompt for the Ultimate PRD or v2 (Combine and Blow it up tabs, and their readers) |
| p | Show or hide the prompt Squad sent (folded to one line by default) |
| r | Retry a failed member (price first) |
| n | New idea (when nothing is running) |
| q, Ctrl-C | Quit |

The results screen has one tab per model plus **★ Combine → Ultimate PRD**. A model's tab shows live progress, then the PRD, or why it failed. Combine unlocks when every model has finished or failed and at least two PRDs exist. In the reader: arrows or j/k scroll, PgUp/PgDn page, Home/End jump, Esc returns.

Files land in `./squad-prds/<idea>/`:

```
squad-prds/a-tiny-habit-tracker/a-tiny-habit-tracker-opus.prd.md
squad-prds/a-tiny-habit-tracker/a-tiny-habit-tracker-ultimate.prd.md
```

A later run with the same idea uses `a-tiny-habit-tracker-2`, and so on. Each PRD is checked for the 13 required sections; one that is missing some is reformatted once by a cheap model (never shortened).

## YOLO mode

Press Shift+Y on the start menu (Tab on the idea box) to roll the whole chain by itself: writers, combine, Blow it up, then the "Your plan is ready" finale with the agent prompt. There are no price screens; `SQUAD_DAILY_MAX_USD` is the safety net and still stops the run. `x` pauses it (Esc does not) and Shift+Y resumes. The setting is remembered as `SET_YOLO=1` (on) or `SET_YOLO=0` (off) in `.env`; `SET_YOLO` in the environment overrides the file.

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
- A failed call is tried again on the same model, up to 3 attempts with a 5 s wait, then on each model in `SQUAD_FALLBACK_MODELS` (default `minimax/minimax-m4,meta/muse-ember`), 3 tries each; the Squad Leader is tried 3 times and never falls back. The price screen shows the worst case of all of it ("up to $X extra, approved now"), every attempt counts against the daily cap at its real cost (worst case when unknown), and retrying stops if the cap would be passed. A fallback's PRD is saved as `<idea>-<member>-via-<fallback>.prd.md`.

## Other commands

- `squad doctor [--online]`: show the configuration; with `--online`, check every model is listed with a price.
- `squad setup`: enter your key and write the configuration file.
- `squad theme list` / `squad theme new <name> --from dracula`, and `--theme <name>`: see [THEMES.md](THEMES.md).
- `squad --help`, `squad --version`.

## Building

```sh
cargo build --release     # two crates: squad-ui (look and feel) and squad-cli (the app)
cargo nextest run --workspace
```

Earlier versions had many more features (modes, `run plan`, MCP, sessions). They were removed on purpose and live in git history on the branch `archive/full-squad-1.0`; `docs/steps/parked.md` lists what to bring back. The plan for this version is in `docs/steps/step-1.md`.

License: Apache-2.0.
