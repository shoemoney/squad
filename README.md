# Squad

Squad asks one question, **"What do you want to plan?"**, then sends your idea to five AI models at the same time. Each writes a complete product requirements document (PRD). The Squad Leader reads them all and writes one Ultimate PRD that takes the best of each.

Everything is saved as Markdown in the folder you started Squad from.

**Pain:** One model gives you one perspective on your plan. Comparing complete proposals and reconciling them takes work.

**Potential:** Get independent plans, a combined PRD and an adversarial review, with prices shown before spending. Optional CLI seats use existing subscriptions; plan quota still applies.

**Proof:** The [recorded Phase 3 default-roster runs](docs/benchmarks/cli-seats-p3/README.md#default-roster-five-writers-plus-default-squad-leader) measured OpenRouter savings of **45.26–100.00%** across three pairs. The [quality review](docs/benchmarks/cli-seats-p3/README.md#independent-quality-judgments-on-plan-billed-clis) found lower quality for Muse-routed plans on those tasks. These are historical measurements, not a savings or quality guarantee.

![Squad beta installation, price approval, writers and combined PRD in the terminal](docs/media/terminal-hero.gif)

*Demo: released v1.1.0-beta.1, mock OpenRouter, no paid calls. Prices and plans are fixture data. [All recordings and screenshots](docs/media/README.md).*

## Quick start

1. Get an OpenRouter key (free to create): https://openrouter.ai/keys
2. Install Squad (`install.sh`, Homebrew, or `cargo install --locked --path crates/squad-cli`).
3. Run `squad setup` and paste your key. It writes `~/.config/squad/.env` (private to you).
4. Run `squad`. The start menu has eight options: **💡 Plan My Idea** (1, recommended and preselected), **🧩 Plan a New Feature** (2: plan a feature against the real code of a repository), **🔍 Code Review** (3: every model reads all of a repository and reviews it), **🎨 Design Review** (4: models look at screenshots of a page and review its design, see below), **🥊 Start Debate** (5: two models argue a question and a third judges them, with the defaults, see below), **🔧 Custom debate** (6: pick the models and rounds first), **📂 Open a saved plan or debate** (7: a type-ahead list of your `./squad-prds/` plans, 🔍 reviews, 🧩 feature plans and 🥊 `./squad-debates/` debates, newest first) and **🚪 Quit** (8 or Esc). Choose Plan My Idea, type your idea, press Enter. Esc in the idea box returns to the menu. Each run saves your idea as `idea.txt` in its folder.

Squad first shows the **worst-case price** and asks before spending anything. A typical idea costs a few dollars: about $2-4 for the five PRDs and $2-4 for the combine, at today's OpenRouter prices.

CLI seats are optional. Muse’s Contributor effect is an owner-accepted known limitation (signed off 2026-12-15): Squad passes `--contributor-mode off`, verifies only flag acceptance, and cannot independently verify server-side behavior. The consent notice remains required before first use. See [CLI seats](docs/cli-seats.md).

## Other ways to install

The installer downloads the latest stable release, checks its SHA-256 checksum and puts one binary, `squad`, in `~/.local/bin`. No sudo.

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

**v1.1.0-beta.1 is a prerelease.** Stable **v1.0.1** remains the default install; to try the beta, explicitly pin its version:

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/v1.1.0-beta.1/install.sh -o /tmp/squad-beta-install.sh
bash /tmp/squad-beta-install.sh --version v1.1.0-beta.1
~/.local/bin/squad --version
```

If you chose a different install directory, run `squad --version` at that installed path. CLI seats stay disabled until configured explicitly.

With Homebrew:

```bash
brew install shoemoney/tap/squad
```

To build the beta from source (needs a Rust toolchain), check out its tag in a clone of this repository:

```bash
git checkout v1.1.0-beta.1
cargo install --locked --path crates/squad-cli
```

Released binaries cover macOS on Apple silicon (arm64) and Linux x86_64 with glibc 2.35 or newer. Anywhere else, build from source as above.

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

While a phase runs, the footer shows `⏱ 1m 12s · spent $0.0310 of up to $0.42`: elapsed time and what is counted against the price you approved. On plan seats it says `free: $0 on OpenRouter`.

The results screen has one tab per model plus **★ Combine → Ultimate PRD**. A model's tab shows live progress, then the PRD, or why it failed. Combine unlocks when every model has finished or failed and at least two PRDs exist. In the reader: arrows or j/k scroll, PgUp/PgDn page, Home/End jump, Esc returns.

**Ask me first.** In Plan My Idea, Combine asks before it merges. Squad finds where the writers disagreed and asks up to 5 questions, one at a time. Each question lists the options the writers chose, with how many writers chose each. The recommended option comes first and is selected. You can pick an option, type your own answer, or choose **Let the Squad Leader decide**. You can also skip the questions and combine straight away. One price covers the questions and the combine. Your answers outrank the drafts: the combine follows them, and so does Blow it up. They are saved as `<idea>-decisions.md` in the run folder. If you leave every question to the leader, no file is written. YOLO, Code Review, Plan a New Feature, Design Review and MCP runs do not ask. If the question call fails, Squad says so in one sentence and combines without questions. It works in the terminal and the browser.

Files land in `./squad-prds/<idea>/`:

```
squad-prds/a-tiny-habit-tracker/a-tiny-habit-tracker-opus.prd.md
squad-prds/a-tiny-habit-tracker/a-tiny-habit-tracker-ultimate.prd.md
```

When you answer at least one question, the answers are also saved as `a-tiny-habit-tracker-decisions.md` in the same folder.

Each folder also keeps `run.json`, the cost of every stage (the question call is its own `ask` stage) and the total, so a reopened run shows what it really cost (folders from older versions say "not recorded"). Milestones (a writer landing, all writers done, combine starting and finishing, the finished plan) have their own short effects in blank cells of the screen; `SQUAD_FX=lite` or `off`, mono and reduced motion turn them into static cues.

A later run with the same idea uses `a-tiny-habit-tracker-2`, and so on. Each PRD is checked for the 13 required sections; one that is missing some is reformatted once (never shortened): on the Squad Leader's plan when the leader is on a [CLI seat](docs/cli-seats.md#format-repair), otherwise by a cheap OpenRouter model (`SQUAD_FORMAT_MODEL`).

## Code Review and Plan a New Feature

![Code Review repository picker with file counts and the recommended next step](docs/media/web-code-review.png)

*Demo: the released web frontend reviewing the small local test repository; mock endpoint, no paid calls.*

Both modes make the models read your real code, not a summary of it. If the leader forgets the `# Changed sections` heading, Squad still splices rewritten sections that carry the Ultimate PRD's own headings. They use the same writers, fallbacks, retries, skip, combine, Blow it up, YOLO (`-y`) and hand-off as Plan My Idea.

- **Pick the repository.** The screen opens on the git root of the folder you ran `squad` in, with a type-ahead folder box (**Change folder**, Tab completes). It shows the repo name, how many files are read and left out (press `s` to see each left-out file with its reason), the size and the estimated tokens. A file you chose that is not read, for example because it looks like it holds a secret, is named on the price screen. The choices are **Read this repo (recommended)**, **Change folder** and **Back**.
- **The code pack.** Squad lists files with `git ls-files` (plus untracked files that are not ignored), or walks the folder honouring `.gitignore` outside git. It leaves out lockfiles, binaries, images, audio and video, fonts, archives, vendored and build folders (`node_modules`, `target`, `dist`, `vendor`, ...), minified files, Squad's own `squad-prds/` output and any file over 200 KB, each with a stated reason. The order is README, build manifests, source, then tests. Every file starts with `=== path (N lines) ===` and its lines are numbered, so every finding can cite `path:line`. The pack is saved as `code-pack.md` in the run folder with its SHA-256 (`code-pack.sha256`, and `pack_sha256` in `run.json`, which also records the mode), and the left-out files in `code-pack-skipped.md`.
- **Does it fit?** The pack's tokens, the prompt and room for an answer must fit each model's context window from OpenRouter's catalog (Claude models are counted at their denser tokenizer rate, about 1.7 characters per token, so a pack that only barely fits by the usual estimate is caught before any call; a provider's "prompt is too long" error leads to this same choice). When a model is too small you choose: swap in models that fit (a listed fallback first, else the cheapest paid model that fits; recommended), leave out the tests, limit to some folders or files (type-ahead), or cancel. When a plan seat is the one that is too small, the folders box shows the size of each folder or file and marks the ones that fit, in the terminal and the browser. It keeps what you typed if your choice is still too big, says how big it is and what the plan takes, and goes on to the paid ways only when you press Enter a second time. Nothing is sent before you choose; in YOLO the swap is taken by itself, and if no listed model is big enough YOLO stops and asks.
- **Caching and price.** The pack is the stable first block of every call in the run, marked `cache_control: ephemeral` (Anthropic and Gemini honour it; other providers cache automatically or not at all). The price screen shows the worst case with the whole pack counted for every call at full input price (a model that charges more to write the cache is counted at that higher rate, and a model with a long-prompt price tier is counted at the tier its input size reaches), plus a line "Typical cost: about $x" (display only) that bills a pack re-read by a model that already read it inside its cache lifetime at its listed `input_cache_read` price, and counts a typical output per stage (writer 8k, combine 10k, attack 3k, ruling 12k tokens) instead of every allowed token. The daily cap always applies.
- **🔍 Code Review.** Each writer produces a staff-engineer review as a PRD that hunts for wins: wasted tests, missed tests, speed improvements and architecture simplifications, plus bugs, security and maintainability. Every finding has `path:line`, an exact quote, the problem, a severity, the fix and its expected payoff, and the fix plan (phases, milestones, numbered line items, a checkable definition of done) is ranked by value. The Squad Leader merges the reviews with the pack in front of it, so duplicates merge and contradictions are settled by the code. The merged review opens with what to do first: **Fix first** (usually five to twelve items, each with its file and line, why it matters and the fix), then **Small stuff** (true findings that can wait, one line each), then **Not checked** (what the code in the pack cannot settle). The leader sorts by the harm a finding can cause and the evidence for it, not by the severity a writer gave it, and every finding lands in one of the three lists or is dropped in the analysis file with its reason. Sections 3 to 7 index the findings by topic, and the fix plan covers Fix first. Blow it up gives the attackers the pack as well, and adds the finding type **NOT IN CODE**: the PRD says something exists that the code lacks. Squad checks it mechanically: a NOT IN CODE finding whose `Missing` file, `path:line` or symbol is in the pack is thrown away, and a `Code` quote that is not in the pack loses only that field. The pack never holds symbolic links, files that resolve outside the repo, or possible secrets (`.env*` except `.env.example`, private keys, `*.pem`, `id_rsa*`, `.npmrc`, `.netrc`, and any file with a key or token pattern such as AWS, OpenRouter, GitHub or Slack); they are listed under `s` on the repo screen as "possible secret" and never printed. The pack holds at most 6 MB of code. The final file is `./squad-prds/<repo>-code-review/<repo>-code-review.prd.md`.
- **🧩 Plan a New Feature.** After the repository you type the feature in a multi-line box with faded example hints that rotate while it is empty. The writers plan it against the code: the existing code it touches (paths, types, functions with `path:line`), everything new labelled **NEW**, the integration plan, data and migration, tests, and phases, milestones and line items with a definition of done. Combine and Blow it up use the pack, with NOT IN CODE. If you earlier made a code review of the same repo, `Ctrl+R` includes it as context (off by default). The final file is `./squad-prds/<feature>-newfeature/<feature>-newfeature.prd.md`.
- **Hand-off.** "Build it with your coding agent" names the repository path and the final PRD, and tells the agent to work on a new branch inside the repo. A saved code run reopens with its mode (🔍 or 🧩 in the list, "Code Review of <repo>" on opening), and Blow it up on it reads the saved `code-pack.md` again, refusing a pack that no longer matches its hash.

## Design Review

![Design Review page address and optional repository form](docs/media/web-design-review.png)

*Demo: local page address entry in the released web frontend; mock endpoint, no paid calls.*

**🎨 Design Review** (start menu, 4) reviews a live page, or `localhost`, from screenshots. Type the page address (http or https, or `localhost:3000`); on line 2 (Shift+Enter) you may add the repository folder, so findings also cite `path:line` through the code pack. An invalid address is refused with the reason before anything runs.

- **Evidence.** Squad shells out to an installed Chrome or Chromium (`--headless=new --screenshot`; `SQUAD_CHROME` sets the path, the macOS and Linux locations are found on their own) and takes three stills: desktop 1440x900, narrow 390x844 with a phone user agent, and a tall desktop shot (the first 3200 px). They are saved in `design-evidence/` next to the final PRD with an index, and the console messages logged while the page loaded are listed for the models. If no browser is found, or the page does not load, Squad stops before sending anything and offers: install Chrome or Chromium (recommended), set `SQUAD_CHROME`, or cancel.
- **Vision models.** The screenshots go to every call as `image_url` parts (base64 data URLs); the evidence index (and the code pack, if a repo was given) is the cached first block. A model that does not list image input in the catalogue is swapped for the fallback on the fit screen, or the choice is yours; YOLO takes the swap.
- **Criteria.** Picaso's eight (visual identity, animated WebGPU background, motion and interaction choreography, usable excess, typography and iconography, Web Interface Guidelines, craft polish, responsive and performance; source `~/.claude/skills/picaso/SKILL.md`). Writers score each 1 to 10 with findings that name a screenshot (S1, S2, S3) and a region. Flare and maximal motion are intended, not defects.
- **NOT IN EVIDENCE.** Stills cannot show motion, hover, focus, scroll, menus, the WebGPU adapter, or frames advancing. Anything no screenshot shows is listed in section 4 and a new Blow it up finding type, **NOT IN EVIDENCE**, flags a claim that no screenshot supports.
- **Price.** Each model's catalogue `pricing.image` per screenshot, plus a 4,000-token bound per image, goes into every call's worst case, so the price screen, YOLO, the daily cap and the MCP `max_usd` gate all include it.
- **Output.** `./squad-prds/<site>-design-review/<site>-design-review.prd.md`: a scorecard, findings, what is not in evidence, a ranked fix plan with phases, milestones, line items and a checkable definition of done. MCP: `squad_design_review` (`url`, optional `repo_path`, `max_usd`, ...).
- **Not yet.** Hover and focus captures, scroll sequences, frame bursts, clips, forced reduced motion and a WebGPU probe (the spec's CDP capture) are not built; the stills are what the models judge.

## Model Debate

**🥊 Start Debate** (start menu, 5) makes two models argue a question while a third judges. It costs a fraction of a PRD run and saves a log you can research from.

![Terminal debate from the question and price approval to the ruling](docs/media/terminal-debate.gif)

*Demo: one-round debate against mock OpenRouter; the arguments, scores and displayed prices are fixture data, with no paid calls.*

**Start Debate** goes straight to the question box with the defaults: GPT Sol vs Gemini Neon, judged by Opus, 3 rounds, all on low reasoning. The line above the box names them; **Ctrl+O** opens the pickers below, prefilled with the current choices, and finishing them returns to the box with your question kept. If a default model is not in OpenRouter's catalog the box says which one, and Enter opens the replacement picker instead of dead-ending. **🔧 Custom debate** (menu 6) starts at the pickers.

Override the defaults in `.env` (or the environment): `SQUAD_DEBATE_MODEL_A`, `SQUAD_DEBATE_MODEL_B`, `SQUAD_DEBATE_JUDGE` (model ids, for example `~openai/gpt-sol-latest`) and `SQUAD_DEBATE_ROUNDS` (1 to 10). Blank or invalid values keep the built-in default.

CLI-seat debates name the active backends on the price screen and live panes. If a later prompt outgrows its approved OpenRouter price, approve the new bound (recommended), choose another configured model for an OpenRouter-only role when offered, or Stop/Esc. CLI-seat overrides keep Back to the choices and Check again across rounds, using the role’s picked model. A planning failure preserves and saves completed turns without calling the judge; a refusal before any completed turn returns to the prompt without saving an empty log. [Debate seats and race fixes](docs/cli-seats.md#debate-seats-phase-7b) describe the recovery behavior.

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

The terminal and local web front end both show the price and require approval even in YOLO for seat-related OpenRouter choices: Gemini attacks, combine and ruling, and CLI failure fallback policies.

Press Shift+Y on the start menu (Tab on the idea box) to roll the whole chain by itself: writers, combine, Blow it up, then the "Your plan is ready" finale with the agent prompt. A debate with YOLO on also skips its price screens: Shift+Y toggles it on every debate screen (Ctrl+Y or Tab on the pickers and the question box, where a capital Y is text), the header shows "🎲 YOLO on", and turning it off means the next paid step, the summary, shows its price. Seat-related OpenRouter choices still show prices. Otherwise there are no price screens; `SQUAD_DAILY_MAX_USD` is the safety net and still stops the run. `x` pauses it (Esc does not) and Shift+Y resumes. YOLO only auto-approves a run you started with it on: turning it off (Shift+Y, Tab on the idea box) ends the run's permission to spend at once, and a new plan or an opened folder starts clean. If a reader is open when the chain finishes, a banner says "Your plan is ready · F to open" and the finale opens on F or when you close the reader. The setting is remembered as `SET_YOLO=1` (on) or `SET_YOLO=0` (off) in `.env`; `SET_YOLO` in the environment overrides the file.

## Web front end (preview)

`squad -w` serves Squad to your browser instead of the terminal (same as `squad web`). Every flow of the
terminal is in the browser: the start menu (Plan My Idea, Plan a New Feature, Code Review, Design Review, Start
Debate, Custom debate, saved plans and debates), type-ahead for folders and models, the fit check, the price screen
(worst case, typical, approve or cancel), live writer streams in tabs, combine, the Blow it up battle with an action
line for every attacker and a ruling tally, the finale with the hand-off prompt (copy to clipboard), a reader for
PRDs (rendered on the server), debates with a spoiler-guarded judge, the YOLO switch and the daily cap meter. Every
decision shows a numbered list with one choice preselected and marked "(recommended)", and a way out. Press `?` for
the shortcuts; they follow the terminal (`1`-`9` pick a choice, Enter takes the first, `d`, `p`, `o`, `r`, `a`, `f`, `c`,
`n`, `Y`). Effects follow `prefers-reduced-motion` (and a switch in the footer); the background is WebGPU where the
browser has it, and a still grid otherwise (the footer says which). No script, font or style comes from outside
Squad, and the page needs no build step.

To try it without spending anything, run `scripts/dev/web-demo.sh`: it starts a fake OpenRouter
(`scripts/dev/mock-openrouter.py`, standard library only) and Squad against it, with a small repository to review.

### Browser tour

These captures use the **released v1.1.0-beta.1 binary** with the repository's mock OpenRouter and fake CLI fixtures. No paid calls or real accounts are used. Displayed prices, spend, plans and debate verdicts are demo data. Desktop sessions use a 1440 × 900 viewport; long screens are captured in full. [The media index](docs/media/README.md) includes the light theme, a 390 px phone view, all setup steps, and the capture sources.

![Web home screen with the recommended Plan My Idea choice and all modes](docs/media/web-home-dark.png)

*Demo home screen, dark theme. Start with the highlighted recommendation, choose another mode, or close the browser.*

#### Prompt and price

![Web price screen showing the worst-case and typical mock cost before approval](docs/media/web-price.png)

*Demo quote after entering an idea. Approve the displayed bound or cancel; nothing has been sent to a model yet. [Prompt entry](docs/media/web-prompt.png).*

#### Live writers

![A writer streams a mock PRD in the released web frontend](docs/media/web-stream.gif)

*Demo detail of the active writer, streamed by mock OpenRouter with no time cuts. In the full view, switch tabs to follow another draft.*

#### Results and combine

![The combined Ultimate PRD open in the web reader](docs/media/web-prd-reader.png)

*Demo Ultimate PRD after approving combine. The reader offers Back or the hand-off prompt. [Combine price](docs/media/web-combine-price.png) · [Completed writers](docs/media/web-results.png) · [Combined result](docs/media/web-combined.png).*

#### Debate verdict

![Web debate verdict with the recommended Save the log action](docs/media/web-debate-verdict.png)

*Demo three-round verdict from mock responses. Save the log, get a price for its summary, start another debate, or go back. [Debate price](docs/media/web-debate-price.png).*

#### Optional CLI seats

![CLI-seat walkthrough with OpenRouter preselected as the recommended backend](docs/media/web-seats-backends.png)

*Demo setup overlay, opened with Shift+S. OpenRouter stays the recommendation. [Walkthrough, health problems and doctor recording](docs/cli-seats.md#recorded-walkthrough).*

#### Settings, help and recovery

![Keyboard shortcuts dialog in the web frontend](docs/media/web-settings-help.png)

*Demo help opened with `?`; Close returns to the current screen. The header offers the colour theme and YOLO switch. [Light theme](docs/media/web-home-light.png) · [Phone view](docs/media/web-home-mobile.png).*

![Missing repository state explaining the problem and preselecting Change folder](docs/media/web-error-repository.png)

*Demo invalid folder: Change folder is recommended, and Back exits the flow. [Empty saved list](docs/media/web-empty-saved.png) · [Empty prompt guidance](docs/media/web-empty-prompt.png) · [Plan a New Feature](docs/media/web-new-feature.png).*

### Running the browser tests

`tests/web-e2e/` is a Playwright suite that drives the real page against the compiled binary and the fake OpenRouter,
so it spends nothing and needs no key. Each test starts its own mock and its own `squad -w local --no-open --port 0`
(it reads the printed link with the one-time token), so tests share nothing and run side by side. It covers sign-in and
reload, Plan My Idea from the price to the copied hand-off, cancel and Back, YOLO and the daily cap, a failing writer,
the fit check, Code Review, Plan a New Feature, Design Review with real Chrome screenshots, both debates, saved runs,
the keyboard, phone and desktop widths, reduced motion, the in-page overlay and contrast checks
(`scripts/dev/overlay-check.js`, `scripts/dev/contrast-check.js`), and the 401 and 403 security smoke tests.

```sh
cargo build --release                      # the suite uses target/release/squad (or set SQUAD_BIN)
cd tests/web-e2e
npm ci
npx playwright install chromium            # once; on Linux add --with-deps; unsupported OS: use E2E_CHANNEL=chrome below
npx playwright test                        # headless; about a minute
npx playwright test flags                  # one file; add --headed to watch it
E2E_WORKERS=1 npx playwright test          # one test at a time
```

Needs Node 20 or newer and Python 3 (for the mock). Design Review needs Chrome or Chromium to take its screenshots:
the suite uses `SQUAD_CHROME`, then an installed Chrome or Chromium, then Playwright's own Chromium, and skips that one
test with a clear message when none exists. On a machine Playwright has no Chromium build for, run
`E2E_CHANNEL=chrome npx playwright test` to use the installed Google Chrome. There are no retries: a failing test is a
real failure. `E2E_BROWSERS=all npx playwright test` also runs it in Firefox and WebKit. Inside a container, set
`SQUAD_CHROME_NO_SANDBOX=1` so the Design Review test can start Chrome. After a failure, `npx playwright show-report` (or the traces in `test-results/`) shows what the page did.

| Command | What it does |
|---|---|
| `squad -w` or `squad -w local` | Listens on this computer only (`127.0.0.1:8787`). Prints a link with a one-use token and opens it. |
| `squad -w all` | Listens on every network interface (port 8443). Refuses to start unless TLS and a login token are set up, and tells you exactly what is missing. |
| `squad -y -w local`, `squad -y -w all` | The same, with YOLO on for the session (`-y` is never written to `.env`; the daily cap still applies). |

For `-w all` you need all four of: `--tls-cert FILE` and `--tls-key FILE` (PEM), `--public-origin https://your.host`,
and a token of 32 or more characters in a private (`chmod 600`) file given as `--web-token-file FILE`
(or `SQUAD_WEB_TOKEN`). The token is never printed. Also: `--port N` (0 picks a free port), `--no-open`, and
`--web-allow-path DIR` (repeatable; the browser may only read repositories under the launch folder and these).
Each option has an environment variable: `SQUAD_WEB_PORT`, `SQUAD_WEB_CERT`, `SQUAD_WEB_KEY`, `SQUAD_WEB_ORIGIN`,
`SQUAD_WEB_TOKEN_FILE`; they may also be lines in `--env-file FILE` or the config folder's `.env` (the shell
environment wins over the file, and a flag wins over both). The `.env` in the folder you launch from is never read for
`SQUAD_WEB_*`, because it may belong to a repository you do not trust, and `SQUAD_WEB_TOKEN` is accepted only from the
shell environment (use `--web-token-file` for a file). The local link works once and expires after 10 minutes (press Enter in the terminal that runs Squad for a new one); a local
session never idles out (it ends after 7 days), and `-w all` sessions end after 12 hours idle (an open tab keeps its
session alive) or 7 days. You stay signed in after closing the browser. Squad sets no cookie: the page keeps the session in
that browser's storage for this address and port, so if you put `-w all` behind a proxy, give Squad its own host name or
port. Behind a proxy Squad sees only the proxy's address, so anyone's wrong tokens count against everyone and can
block new sign-ins: limit sign-in tries at the proxy. The browser is opened through a private page under Squad's data folder
(`~/.local/share/squad/run`), deleted when Squad stops, so the token never appears on a command line. `-w all` sends
HSTS for one day, without `includeSubDomains`. Up to 256 connections are served at once (32 per client address), and a
client must send its request within 15 seconds. Prices still come first: every price screen has a key, so a stale tab or a double click
cannot approve the wrong step.

## Blow it up

![Web finale after the mock attacks and ruling, with the hand-off prompt](docs/media/web-finale.png)

*Demo: released web frontend with mock OpenRouter, no paid calls; the findings and totals are fixture data.*

Once the Ultimate PRD exists, the **💥 Blow it up** tab becomes available. Enter shows the worst-case price and asks. Then every member reads the Ultimate PRD and lists its worst defects at the same time, and the Squad Leader rules ACCEPT or REJECT on each (reviewers are labelled A, B, C in random order, never by model) and writes **Ultimate v2** with the accepted fixes. If v2 lost a section or under 80% of v1's words, v1 stays and the screen says why; v1 is never overwritten.

```
squad-prds/a-tiny-habit-tracker/a-tiny-habit-tracker-ultimate-v2.prd.md   (the revised PRD)
squad-prds/a-tiny-habit-tracker/a-tiny-habit-tracker-blow-it-up.md        (every defect, then the rulings)
```

On the blow tab: Enter reads v2, `f` the findings, `v` v2, `u` the original. To blow up a run you already have, without paying for new PRDs: `squad --open ./squad-prds/<idea> --idea "what you typed"`.

## Configuration

Squad reads `./.env`, else `~/.config/squad/.env` (macOS: `~/Library/Application Support/squad/.env`), or the file named by `--env-file`. Process environment variables win. The `./.env` of the folder you launch in may belong to a repository you do not trust, so `SQUAD_CHROME` is never read from it. `OPENROUTER_BASE_URL`, `SET_YOLO`, `SQUAD_DAILY_MAX_USD` and `SQUAD_CONFIRM_USD` are read from it only when its `OPENROUTER_API_KEY` is the key Squad uses (a different key, or none, means it is not yours); otherwise only values that make Squad safer still apply (`SET_YOLO` off, a lower cap or confirm limit), and the rest are ignored without a message. `--env-file` and the config-folder file are always trusted. `squad setup` run in such a folder drops those lines from `./.env` (and says which) before it saves your key there; the YOLO toggle never writes `SET_YOLO=1` into a `./.env` that is not yours. See [`.env.example`](.env.example):

```dotenv
OPENROUTER_API_KEY=
SQUAD_JUDGE_MODEL=~anthropic/claude-opus-latest
SQUAD_MODEL_GEMINI=~google/gemini-neon-latest
SQUAD_MODEL_GPT=~openai/gpt-sol-latest
SQUAD_MODEL_GROK=~x-ai/grok-latest
SQUAD_MODEL_HAIKU=~anthropic/claude-haiku-latest
SQUAD_MODEL_KIMI=~moonshotai/kimi-pro-latest
SQUAD_FORMAT_MODEL=~anthropic/claude-haiku-latest
# SQUAD_FALLBACK_MODELS=~anthropic/claude-haiku-latest
# SQUAD_DAILY_MAX_USD=150
# SQUAD_CHROME=/path/to/chrome   # Design Review's browser; found on its own when unset
```

Models ending in `-latest` are OpenRouter aliases, priced from OpenRouter's own model list. A model OpenRouter does not list is skipped, with the reason shown, rather than called at an unknown price.

## Money

- The worst case (every allowed output token at the listed price) is shown, and your approval asked, before the five calls and before the combine.
- The real cost is shown afterwards. It is usually well under the worst case.
- `SQUAD_DAILY_MAX_USD` (default 150) is a hard daily cap; Squad refuses to start work that would pass it.
- An attempt whose outcome is unknown (a dropped connection) is counted at its maximum.
- A failed call is tried again on the same model, up to 3 attempts with a 5 s wait, then on each model in `SQUAD_FALLBACK_MODELS` (default `~anthropic/claude-haiku-latest`), 3 tries each. Errors a retry cannot change (HTTP 400, 401, 403, 404, 422) are not retried: the call goes straight to the next fallback with a plain line saying so, while 429, 5xx and timeouts keep their retries. The Squad Leader is tried 3 times and never falls back. The price screen shows the worst case of all of it ("up to $X extra, approved now"), every attempt counts against the daily cap at its real cost (worst case when unknown), and retrying stops if the cap would be passed. A fallback's PRD is saved as `<idea>-<member>-via-<fallback>.prd.md`.

### Optional CLI seats

**v1.1.0-beta.1 is a prerelease** with optional CLI seats. Stable **v1.0.1** remains the default for the installer and Homebrew; the beta requires `install.sh --version v1.1.0-beta.1` as shown above. Savings figures above are historical measurements.

`squad setup` now offers **Keep every seat on OpenRouter (recommended)** after the key. This adds one optional screen; its first Enter keeps OpenRouter and closes it when no CLI seats are configured. To inspect or change seats later, press **Shift+S** on the terminal start menu or in local web (`squad -w local`). Follow the six numbered steps, confirm a CLI outside the project, choose its model and check its plan login. **Save** atomically writes the pin, model and seat to `~/.config/squad/seats.env` (or `$XDG_CONFIG_HOME/squad/seats.env`) and reloads the next quote without restarting. **Esc / Back** returns one step without writing; Back from Review returns one step and keeps the draft; closing the walkthrough discards the unsaved draft. First setup recommends OpenRouter; reopened setup recommends reviewing saved seats. CLI seats are opt-in. Admitted Muse, Claude Code, Workspace Gemini, personal Google Antigravity and Codex show their account and stage limits. Debate A, B and Judge can also be assigned to admitted Muse or Claude Code seats; summaries use the leader seat. Gemini writes PRDs only; Antigravity and Codex write PRDs and attack in Blow it up; none of the three leads or debates. Debate failures offer the picked OpenRouter role model (priced before approval), Check again, or Stop/Back. Disable all includes debate roles. A [real one-round Muse/Claude debate](docs/benchmarks/cli-seats-p7b/README.md) saved both turns and its ruling with three plan calls and $0 OpenRouter spend. Remote web cannot open setup or inspect host paths. The eight start-menu options are unchanged.

Local stdio MCP can use those saved seats with `squad mcp --allow-cli` and
per-call `use_cli_seats: true` plus `max_usd`. Each call defaults to failing a
seat problem; `allow_openrouter_fallback: true` explicitly permits its priced
OpenRouter remainder. HTTP MCP and remote web cannot use plan seats. Quotes name
`cliSeats` and `counterfactualUsd`; receipts bind the seat map and installation
pins used by that roster. Saved routed debates retain each turn’s backend and the actual judge backend; changed paid prices require a fresh approved quote. See [MCP consent and recovery](docs/mcp.md#local-cli-seat-consent). To run a plan, feature or review job on the seats, pass `use_cli_seats: true` and `max_usd` and leave `allow_openrouter_fallback` out; it costs $0 on OpenRouter only when every writer and the Squad Leader are on a plan seat, and any role without one is still paid there. If the real drafts outgrow a seat the run stops and says what was saved.

Opt individual member seats and the Squad Leader into your local Muse plan. Members can write PRDs and attacks; the leader can combine, rule and revise. Design Review stays on OpenRouter; [format repair](docs/cli-seats.md#format-repair) follows the Squad Leader. Admitted Muse and Claude Code seats can argue and judge debates; summaries use the leader seat. Verified Muse versions: **Muse Code 1.5.1 (1.5.1-R11278.1)**, recommended, and 1.4.28 (1.4.28-R10562.1), still accepted. Keep the pinned release in a [private frozen folder](docs/cli-seats.md#pinned-muse-installation), since a normal install updates itself. Streaming answers run in private homes with tools disabled. Squad passes `--contributor-mode off`; the effect is verified only as flag acceptance (owner-accepted known limitation, signed off by the owner 2026-12-15). Muse defaults to Contributor mode, which permits Meta to train on sent content; the quote and proof notices disclose this before use. Linux requires the recorded version, launcher, runtime and interpreter digests. macOS and other pins are unqualified; local proof strings cannot expand admission. Doctor shares this rule. Unknown launchers or missing runtime hashes are refused; changed installations require a new reviewed qualification record. The price screen separates plan quota, OpenRouter cost and the CLI seats’ gross counterfactual and the net estimated OpenRouter saving, including shared-model cache effects. Terminal and local web share typed seat recovery choices, including explicit priced fallback. Recovery menus fit 80×24 terminals. Concurrent seat failures remain reachable, and approved CLI runs save secret-free seat and per-turn measurements alongside the PRDs. Paid failure policies require bounds in the approved quote; `ask` remains the default. Muse’s combined estimated prompt cap is 60,000, backed by complete leader-answer proofs up to 100,963 native input tokens. Overrides only lower it. A leader-cap choice appears before writers start. Routing stays on OpenRouter until CLI seats are explicitly saved. See [CLI seats](docs/cli-seats.md) for setup, proof, limits and rollback, and the [Phase 3 measurement note](docs/benchmarks/cli-seats-p3/README.md) for complete-pipeline costs, quality and every failure. Savings estimates are not measured savings.

Claude Code **2.1.346** seats are admitted on Linux with the exact qualified
native binary and an inherited `CLAUDE_CODE_OAUTH_TOKEN`. Before each model or
probe (except tokenless binary confirmation), Squad runs non-interactive `claude doctor` in the same private home and
environment. Only “no server-managed settings” passes; applied, failed, skipped,
unrecognized or timed-out outcomes refuse before model dispatch. macOS,
stored-login copy and accounts with managed settings remain excluded. Known
policy restrictions can only remove capabilities; unknown defaults and remote-control startup refuse. A health check shares one doctor result across its three probes. Inconclusive checks offer Try again; only applied settings produce the managed-account refusal. No Claude
complete prover is available. Inherited-token forwarding is a deliberate plan
deviation because stored-login refresh/write-back remains unproven; tokens enter
only the private child environment. Keep OpenRouter (recommended), inspect the
[setup guide](docs/cli-seats.md), or Back.

If Muse restarts an answer partway (it can when writing Chinese or Japanese text), Squad keeps only the finished one.

Build log: [The alias was the pin](blog/2026-12-21-the-alias-was-the-pin.md), on moving the leader seat to a newer model.

**Which CLIs can be a seat:**

| CLI | Version | What the seat can do | Status | Login |
| --- | --- | --- | --- | --- |
| Claude Code | 2.1.346 | Writes, attacks, leads, debates | Admitted on Linux, inherited plan token | `claude setup-token` |
| Muse Code | 1.5.1 (1.5.1-R11278.1) recommended; 1.4.28 (1.4.28-R10562.1) still accepted | Writes, attacks, leads, debates | Admitted on Linux for each recorded full pin; macOS unqualified | `muse login` |
| Codex CLI | 0.180.0 | Writes and attacks | Admitted on Linux, exact release folder; tools removed, `gpt-6.3-astra` at low effort | `codex login` with a ChatGPT plan; [pinned install](docs/cli-seats.md#codex-cli-01800-pinned-member-seat) |
| Antigravity CLI (`agy`) | 1.5.30 | Writes and attacks | Admitted on Linux, exact native pin; personal Ultra tested; paid weekly and five-hour quota required; AI credits off | one private login home per account; [install and sign-in](docs/cli-seats.md#antigravity-pinned-install-and-account-setup) |
| Gemini CLI | 0.73.0 | Writes only | Admitted on Linux; Gemini Code Assist Standard/Enterprise (Workspace) login only | sign in with `gemini` once |
| Qwen Code | 0.29.10 | Nothing yet | **Not admitted**: Token Plan key mode is built, the four live model steps await the key | a key alone does not enable it |
| Grok | 1.0.112 | Nothing | **Deferred**: no subscription login; isolation unverified | not offered |
| Kimi | 2.10.0 | Nothing | **Excluded**: stdin probe failed its marker check | use OpenRouter |
| opencode | 1.19.6 | Nothing | **Deferred**: no complete isolation proof | not offered |
| Copilot CLI, Cursor agent, droid, Mistral Vibe, iFlow | not installed on the checked machines | Nothing | **Deferred** pending local qualification | not offered |

"Leads" means combine and ruling. A stage a seat cannot do runs on OpenRouter
under your seat failure setting, with the price shown first. An Antigravity
attacker whose prompt is over its seat's limit sits out that round instead: it
is shown as sat out with the reason, costs nothing and is not a failure.

**"Unsafe CLI workspace root".** Squad will not start a seat while a folder above its private workspace holds something that could configure the CLI, such as a `.git` or a `CLAUDE.md`. The message names the path to move or remove. Empty `.git`, `.agents` and `.codex` folders are ignored, because Codex's Linux sandbox makes them in `/tmp` for a moment.

**Code Review effort.** Set `SQUAD_CLI_REVIEW_EFFORT=high` (writers and attackers) and `SQUAD_CLI_REVIEW_LEADER_EFFORT=medium` (combine and ruling) in `seats.env` to make Claude Code, Codex and Antigravity seats think harder in Code Review only. Values are `low`, `medium` and `high`; unset keeps each seat's normal setting. See [Code Review effort](docs/cli-seats.md#code-review-effort).

CLI attacks use explicit task/document parts, with the document first and the nonce contract last. Claude and Muse retain the normal ten-finding review depth. Gemini is offered for writers only. Configured Gemini attacks, combine and ruling use OpenRouter with the seat failure policy: `ask` opens the seat choices, `fail` sends no paid call, and paid choices always show prices even in YOLO. Price-screen choices: **[Enter] Approve priced attacks and ruling (recommended)**; **[Esc] Back without sending** (edit `seats.env` to change seats). See the [current benchmark record](docs/benchmarks/cli-seats-p5/README.md).
Gemini account checks have a separate 30-second budget, cancelled by the run’s Cancel command. Every Gemini timeout stops automatic retries, including the hard 240-second process cap. Doctor uses human account-status words; all record-backed kinds consult admission before probing. Hostile Gemini/Qwen smoke checks streamed text and reasoning as separate channels even when a subsequent tool event causes Safety. Gemini bare positive controls share production’s 240-second ceiling without retries. Qwen qualification is a developer step that changes the admission gate in an isolated checkout.
The first-run key screen keeps main's wording and Esc Quit footer. Buffered cancellation stops planning health, and cancelled account checks return Back. Later estimates and plan savings count Gemini attacks as OpenRouter. Attack transports share one instruction source without changing no-seat messages. Muse local proof cannot expand its admission; Qwen advice states adding a key does not enable this build.
Both native positive controls require every decoded canary and settle whole process groups. Runtime
pins exempt only the exact native-addon python build-shim path; missing binaries recommend OpenRouter.

Gemini seats require **Gemini Code Assist Standard/Enterprise (Workspace)** logins. Since June 18, 2026, personal AI Pro/Ultra and free individual accounts need **Antigravity CLI (`agy`)**, whose Squad qualification is tracked separately below. Google still supports paid API keys in Gemini CLI; Squad refuses API billing for these plan-billed seats. See [Google's transition notice](https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/). Known personal tiers are refused with priced OpenRouter, Workspace sign-in and Back choices. The only tested Gemini account gets Code Assist through Google Developer Program Premium (`gdp-premium-tier`). A company-licensed Standard/Enterprise account has not been captured.

Gemini CLI **0.73.0** seats run on Linux with the exact qualified package (launcher and package inventory
are pinned), a copied Gemini Code Assist Standard/Enterprise (Workspace) login, a deny-all tool policy, no extensions or MCP servers, and every
customization surface checked against live positive controls. Account checks mirror the pinned CLI: an object with absent/false admin applicability is inert; applicable
controls must have audited types and cannot inject or rewrite MCP servers. Gemini processes are capped at
240 seconds, before the CLI’s first five-minute admin-controls poll. Prompts go through stdin; a 2 MB
prompt passed. Squad caps Gemini prompts at 400,000 estimated tokens. Gemini retries capacity errors by
itself, so one call can spend more than one plan request. Accounts whose administrator injects MCP servers (Workspace or Cloud admin controls) are refused before any
model process starts; controls that only restrict are allowed. Failed requests, malformed response types and unknown applicable MCP shapes refuse with retry/OpenRouter/Back choices. A hidden or missing pinned CLI shows “CLI not found” and offers its OpenRouter model (recommended; price shown
next), entry of the binary path, and Back. See [CLI seats](docs/cli-seats.md#phase-5-gemini-and-qwen) and the
[Phase 5 record](docs/benchmarks/cli-seats-p5/README.md).

Qwen Code **0.29.10** has an inherited QwenCloud Token Plan key mode (`QWEN_TOKENPLAN_KEY`, pinned endpoint and
`qwen3.8-max`, no stored login ever copied, the key only in the private seat environment). A Token Plan is a
fixed-fee Credits subscription that stops when spent and never falls back to pay-as-you-go; its usage policy
asks for interactive use, so enabling a headless seat is your call. This build refuses Qwen even with a valid key; live qualification is pending.

See the [Phase 4 record](docs/benchmarks/cli-seats-p4/README.md). Ten matched default-roster pairs completed all stages: $16.390257 OpenRouter for A versus $0 for Muse writers + Claude leader B (100% reduction). A/B blind means were 8.2475/7.2875 for writers and 8.3625/7.3375 for Ultimates; order agreement and every repair are reported there. All twenty final documents pass section checks.

Claude seat diagnostics identify missing tokens/binaries, pin updates and managed
settings separately. `squad doctor --seats` also warns when a lowered leader cap
cannot fit the default combine; retrying an inconclusive account check keeps a
priced OpenRouter fallback available. See [CLI seats](docs/cli-seats.md).

Ten small-roster pairs (two writers) and three unmodified default-roster pairs (five writers) completed writers, combine, attacks and ruling. Measured OpenRouter spend reduction was median 100.00% (range 100.00%–100.00%; aggregate 100.00%) for the small roster and median 100.00% (range 45.26%–100.00%; aggregate 70.17%) for the default roster. Plan-billed Gemini and Codex judges assessed independent writer alternatives and final Ultimates in separate calls, both randomized label orders. On comparisons with stable orders and judge consensus, all-OpenRouter A won 8 writer/6 Ultimate pairs; routed B won 0/0. This is a billing comparison, with quality differences reported explicitly. See the [measurement note](docs/benchmarks/cli-seats-p3/README.md) for per-pair scores, agreement, every failure and retained v1.

Phase 3's default roster stopped at three pairs because further Muse-led pairs would
have cost about $12 of OpenRouter baseline spend for a result already measured:
lower quality. Phase 4 completed ten default-roster pairs after Linux Claude Code
Squad Leader admission; its measured costs, quality and limits are recorded above.

Debate paid fallback allowances are consumed on dispatch, even on failure,
once per role across all rounds. Check again retries the CLI; further paid
work requires a new price approval. Back from that price returns to recovery. Background browser refreshes preserve the current recovery question.

## MCP server: every mode for coding agents

`squad mcp` lets Claude Code, Codex, Cursor and any MCP client use Squad. Tools: `squad_plan_idea`,
`squad_plan_feature`, `squad_code_review`, `squad_design_review`, `squad_debate` (each returns a `runId` at once), `squad_quote`
(worst-case upper bound, caching figure, pack stats, fit check, a one-use receipt), `squad_run_status`,
`squad_run_result`, `squad_run_cancel`, `squad_runs_list` and `squad_roster`. `squad_plan_feature` and
`squad_code_review` take `focus` (repo-relative files or folders) so a big repo can be planned or reviewed one part at a time.

```sh
claude mcp add --transport stdio squad -- /path/to/squad --env-file ~/.config/squad/.env mcp
codex mcp add squad -- /path/to/squad --env-file ~/.config/squad/.env mcp
```

Money stays gated: with no `max_usd` a paid call only quotes; a run starts only if its complete worst case is
at or below `max_usd`; above `SQUAD_CONFIRM_USD` (default $2) the server needs `--allow-self-confirm`, and a receipt does not lift that;
`SQUAD_DAILY_MAX_USD` always applies; MCP runs never use YOLO. `repo_path` is confined to `--allow-path`
folders (default: where you start the server). Also serves Streamable HTTP on loopback with a bearer token.
Details: [docs/mcp.md](docs/mcp.md), setups: [docs/mcp-clients.md](docs/mcp-clients.md).

## Other commands

- `squad mcp [--http ADDR] [--allow-path DIR] [--allow-self-confirm] [--allow-cli]`: the MCP server above.

- `squad doctor [--online]`: show the configuration, including what your plan seats run and how many plan calls you have made today; with `--online`, check every model is listed with a price.
- `squad setup`: enter your key and write the configuration file.
- `squad theme list` / `squad theme new <name> --from dracula`, and `--theme <name>`: see [THEMES.md](THEMES.md). If your theme cannot be loaded, Squad says why on the start screen and uses the default one.
- `squad -y` / `squad --yolo`: start with YOLO on for this session (no price screens; the daily cap still applies). It beats `SET_YOLO`, is never written to `.env`, and Shift+Y still toggles in the app.
- `squad --help`, `squad --version`.

## Building

```sh
cargo build --release     # two crates: squad-ui (look and feel) and squad-cli (the app)
cargo nextest run --workspace
```

Earlier versions had many more features (modes, `run plan`, sessions). The MCP server is back, rebuilt on this engine. They were removed on purpose and live in git history on the branch `archive/full-squad-1.0`; `docs/steps/parked.md` lists what to bring back. The plan for this version is in `docs/steps/step-1.md`.

License: Apache-2.0.

Muse on Linux (1.5.1 recommended, 1.4.28 still accepted) requires the recorded
launcher, selected payload and Bash interpreter of one release. Old unselected payloads do not affect admission. A refused pin names the failed field and offers
**Use OpenRouter (recommended)**, cause-specific guidance, and **Back**;
reinstall is offered for version/launcher/runtime mismatches, while bash/OS
mismatches require a new reviewed record;
local proof cannot unlock it. Contributor-off is verified only as flag acceptance;
read the consent limits and owner-accepted known limitation in [CLI seats](docs/cli-seats.md).

Antigravity defaults to `gemini-4-neon-medium`, validated by `agy models`; other listed Gemini 4 or Claude models can be entered explicitly.

Kimi paid login and owned-agent harness probes passed (not production admission); the large-stdin transport proof failed. Kimi remains unavailable as a seat until transport and isolation proof pass.
