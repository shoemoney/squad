# 🎬 Squad 1.0.0 walkthrough filming guide

Use this guide to film a Squad walkthrough without guessing. Every screen below was copied from a running binary, and every key was pressed on it.

| Fact | Value |
|:--|:--|
| Binary | `squad 1.0.0 (commit 51ae4deff99e41fa5ab63c54191488841bd443cc; built 2026-12-06T03:33:11Z; target aarch64-apple-darwin)` |
| Captured on | macOS (Apple silicon), tmux, window 100 columns by 36 rows |
| Captured | 2026-12-05 |
| Free roster (used everywhere) | Super, Ultra, Nano. Ernie judges. |
| Paid roster (used everywhere) | The **Mid-price** preset: Haiku (`anthropic/claude-haiku-5.5`), Flash (`deepseek/deepseek-v4.1-flash`), Sol (`openai/gpt-6.1-sol`). Ernie still judges. |
| Test question | `Plan a launch for a small neighborhood coffee subscription: what are the five steps in the first 30 days?` |

Your commit and build time will differ on the final release. The version line must start with `squad 1.0.0`. If it does not, stop and do not film.

Mac note: 🧰 marks setup advice (Focus mode, fonts). It is advice, not a Squad behaviour.

---

## 1. 🧭 What the video shows

You type one question. Several models answer. They vote, a champion wins, the plan gets attacked and patched, and a PRD (a build spec) is saved. Paid steps show the worst-case price first and need an explicit key. Headless mode runs the same chain without a screen.

**Film the free takes first. They cost $0.00. Film the paid takes last.**

| Cut | Length | What it covers | Paid spend |
|:--|:--|:--|:--|
| ⚡ Short | 90 s | Version, picker, ask everyone, stop, tournament, paid approval screen, exit 8 | $0.00 |
| 🎞️ Medium | 300 s (5 min) | Short plus setup, resume, read a result, the free chain, save and export, a paid tournament and its stage quote screens, headless | about $0.05 (one paid tournament) |
| 🎬 Long | 800 s (13 min 20 s) | Everything, including a full paid chain, a paid question and the headless replay | about $0.84 |

### ⏱️ Real timings (free roster, measured)

Live time is from the key press to the finished screen. You cannot film the slow stages live, so each cut shortens them (see section 2).

| Step | Live time |
|:--|:--|
| First key check in setup | 2 s |
| Free scan | 50 s |
| `@all` answer, three models | 3 to 10 s |
| Tournament | 2 min 42 s |
| Blow it up | 2 min 10 s |
| Patch the holes | 1 min 59 s |
| Negative Nancy | 11 min 21 s |
| Write the PRD | 8 min 48 s |
| **Whole free chain in the room** | **27 min** |

**The same free chain, headless** (`squad run plan`, no screen): Tournament 3 min 58 s, Blow it up 2 min 17 s, Patch 1 min 11 s, Negative Nancy 8 min 7 s, Write the PRD 9 min 22 s. Total **24 min 56 s**, exit 0, ledger `$0.000000` (72 calls).

### ⏱️ Real timings (paid Mid-price roster, measured)

| Step | Live time |
|:--|:--|
| Tournament | 1 min 31 s |
| Blow it up | 1 min 39 s |
| Patch the holes | 30 s |
| Negative Nancy | 4 min 45 s |
| Write the PRD | 5 min 34 s |
| **Whole paid chain in the room** | **14 min** |

The paid chain is about twice as fast as the free one, and it costs about $0.65.

---

## 2. ✂️ The three cuts

Each cut lists its shots, the cut seconds for each (they add up to the stated length), and what to say in order. The shots themselves are in section 5. A shot's live time is how long it takes to film; the cut time is how long it stays in the edit.

### ⚡ Short cut: 90 s

Film order: S1, S3, S4, S5, S7, S14, S17, S21. Free takes first, then the paid approval screen (no spend), then headless.

| Shot | What is on screen | Cut | Narration (say this) |
|:--|:--|--:|:--|
| S1 | Version and command list | 5 s | Squad is one small program. This is the version, and these are all of its commands. |
| S3 | Free scan and model picker | 8 s | Squad checks which models answer right now. I pick my team, and the free ones are already ticked. |
| S4 | Ask everyone | 12 s | I asked three models at once and each one answers on its own. A question with no @ goes to everyone too. |
| S5 | Stop a reply, keep the room | 10 s | Ctrl+C stops the models but keeps my room. The letter q just types a q. |
| S7 | Build a plan: the tournament (free) | 25 s | Three models each write a plan. Then they score each other without knowing who wrote what, and the best plan wins. |
| S14 | Paid approval screen | 15 s | Before any paid step Squad shows the worst-case price. Enter does nothing here, so I have to press t on purpose. |
| S17 | Headless: exit 8, exit 6, replay | 10 s | In scripts there is no prompt. No consent flag means exit 8, a cap that is too low means exit 6, and nothing is spent either way. |
| S21 | Outro | 5 s | That is Squad. One question, many models, and a plan that survived attack. |
| | **Total** | **90 s** | |

### 🎞️ Medium cut: 300 s (5 min)

For the slow stages (S9, S10, S15) film the first seconds of each stage live, then cut to a finished screen you recorded earlier (see "Pre-record" in section 6).

| Shot | What is on screen | Cut | Narration (say this) |
|:--|:--|--:|:--|
| S1 | Version and command list | 5 s | Squad is one small program. This is the version, and these are all of its commands. |
| S2 | Setup: paste the key | 10 s | Squad needs one OpenRouter key. Free models still need a key, but they cost nothing. |
| S3 | Free scan and model picker | 15 s | Squad checks which models answer right now. I pick my team, and the free ones are already ticked. |
| S4 | Ask everyone | 20 s | I asked three models at once and each one answers on its own. A question with no @ goes to everyone too. |
| S5 | Stop a reply, keep the room | 20 s | Ctrl+C stops the models but keeps my room. The letter q just types a q. |
| S6 | Leave and come back | 8 s | Press Ctrl+C when idle to leave. squad dash r brings the same room back. |
| S7 | Build a plan: the tournament (free) | 30 s | Three models each write a plan. Then they score each other without knowing who wrote what, and the best plan wins. |
| S8 | Read the result | 12 s | Here is the full result with the scores and the winner. Esc goes back to the menu. |
| S9 | Blow it up and Patch (free) | 20 s | Now every model attacks the winning plan. Then the plan gets patched against what survived. |
| S10 | Negative Nancy and the PRD (free) | 15 s | The last two steps run the nastiest critic, then turn everything into a build spec. |
| S11 | Save and export | 20 s | Everything is a plain file. I can save the result or export the whole conversation with one command. |
| S14 | Paid approval screen | 30 s | Before any paid step Squad shows the worst-case price. Enter does nothing here, so I have to press t on purpose. |
| S15 | The paid chain, stage by stage | 25 s | Each paid stage shows its own worst case first. The real bill was far below it. |
| S17 | Headless: exit 8, exit 6, replay | 50 s | In scripts there is no prompt. No consent flag means exit 8, a cap that is too low means exit 6, and nothing is spent either way. |
| S19 | Doctor, catalog and models | 10 s | Doctor checks my setup. Catalog shows which free models are proven. |
| S21 | Outro | 10 s | That is Squad. One question, many models, and a plan that survived attack. |
| | **Total** | **300 s** | |

### 🎬 Long cut: 800 s (13 min 20 s)

Same story as the medium cut with every extra shot added. Slow stages are still cut hard: S10 is 20 minutes of live time and 60 s on screen.

| Shot | What is on screen | Cut | Narration (say this) |
|:--|:--|--:|:--|
| S1 | Version and command list | 10 s | Squad is one small program. This is the version, and these are all of its commands. |
| S2 | Setup: paste the key | 20 s | Squad needs one OpenRouter key. Free models still need a key, but they cost nothing. |
| S3 | Free scan and model picker | 30 s | Squad checks which models answer right now. I pick my team, and the free ones are already ticked. |
| S4 | Ask everyone | 40 s | I asked three models at once and each one answers on its own. A question with no @ goes to everyone too. |
| S5 | Stop a reply, keep the room | 40 s | Ctrl+C stops the models but keeps my room. The letter q just types a q. |
| S6 | Leave and come back | 15 s | Press Ctrl+C when idle to leave. squad dash r brings the same room back. |
| S7 | Build a plan: the tournament (free) | 70 s | Three models each write a plan. Then they score each other without knowing who wrote what, and the best plan wins. |
| S8 | Read the result | 25 s | Here is the full result with the scores and the winner. Esc goes back to the menu. |
| S9 | Blow it up and Patch (free) | 50 s | Now every model attacks the winning plan. Then the plan gets patched against what survived. |
| S10 | Negative Nancy and the PRD (free) | 60 s | The last two steps run the nastiest critic, then turn everything into a build spec. |
| S11 | Save and export | 45 s | Everything is a plain file. I can save the result or export the whole conversation with one command. |
| S12 | Stop a contest | 20 s | I can stop a contest at any time. Squad keeps the room and offers a retry. |
| S13 | Paid scan and the Mid-price roster | 30 s | For paid models I run the paid scan once. The Mid-price preset picks three models for me. |
| S14 | Paid approval screen | 50 s | Before any paid step Squad shows the worst-case price. Enter does nothing here, so I have to press t on purpose. |
| S15 | The paid chain, stage by stage | 90 s | Each paid stage shows its own worst case first. The real bill was far below it. |
| S16 | A paid question in the room | 25 s | A small paid question shows its exact price. Y approves it, and Enter goes back. |
| S17 | Headless: exit 8, exit 6, replay | 80 s | In scripts there is no prompt. No consent flag means exit 8, a cap that is too low means exit 6, and nothing is spent either way. |
| S18 | Pick two members | 35 s | A tournament needs three members. For a debate I can type 1 2 to pick two. |
| S19 | Doctor, catalog and models | 30 s | Doctor checks my setup. Catalog shows which free models are proven. |
| S20 | Themes and the mode list | 15 s | Squad has 19 themes and 19 modes, and none of this needs a key. |
| S21 | Outro | 20 s | That is Squad. One question, many models, and a plan that survived attack. |
| | **Total** | **800 s** | |

---

## 3. ✅ Setup checklist for the recording machine

| # | Item | Do this |
|:--|:--|:--|
| 1 | Fresh account | New macOS user with nothing from older Squad runs: no `~/Library/Application Support/squad` folder. |
| 2 | Install | Once v1.0.0 is published, install it with the README command (`brew install shoemoney/tap/squad`, or the `install.sh` line). |
| 3 | Check version | `squad --version` must say `squad 1.0.0`. If it does not, do not film S1. |
| 4 | Terminal size | **100 columns by 36 rows.** All screens in this guide are that size. The minimum is 80 by 24. |
| 5 | Too-small check | At 70 by 20 you get `Terminal too small: needs 80×24, has 70×20. Resize to continue, or Ctrl+C to quit.` |
| 6 | Font | 🧰 A monospace font with box and emoji glyphs, 18 pt or bigger so status lines read on video. |
| 7 | Theme | `squad theme list` shows 19 themes. Start with one: `squad --theme dracula` (also `nord`, `dark`, `light`, `tokyo-night`). |
| 8 | Do Not Disturb | 🧰 Turn on Focus, quit Slack, Mail and Messages, hide the Dock. |
| 9 | Work folder | `mkdir -p ~/film/work && cd ~/film/work` before every take. Results are saved in the **current folder** (section 8). Film from a short path. |
| 10 | Key off camera | See below. |
| 11 | Money cap | Before any paid take: `export SQUAD_DAILY_MAX_USD=3`. |

### 🔑 Loading the key off camera

1. Open a **second terminal window** that is not being recorded.
2. Copy the OpenRouter key from your password manager. Do not type it and do not show the manager.
3. In the recorded window run `squad setup`. The key field is masked.
4. Paste with ⌘V. The field shows only dots.
5. Press Enter. The only path shown afterwards is `~/Library/Application Support/squad/.env` (mode 600).

For zero risk, press Enter and cut the video for the 2 to 10 seconds of the key check.

---

## 4. 🔁 Reset and retake steps

| I want to... | Run |
|:--|:--|
| 🔄 Retake with the key kept, everything else brand new | `find "$HOME/Library/Application Support/squad" -mindepth 1 -maxdepth 1 ! -name .env -exec rm -rf {} +` then `rm -f ~/film/work/*.md` |
| 🧼 Retake from the very first setup screen | `rm -rf "$HOME/Library/Application Support/squad"` then `rm -f ~/film/work/*.md` |
| ⏪ Keep a good run and re-film only the end | `squad -r` opens the newest session on its chain menu |
| 📁 Keep a finished take as a prop | `cp -R "$HOME/Library/Application Support/squad" ~/film/take1` before you reset |

Facts that matter when you retake:

1. Setting `SQUAD_DATA_DIR` alone does **not** give you the first setup screen. Squad still finds the key in the default folder.
2. After a reset, the first launch checks models again. Wait for the menu (`What are you here to do?`) before typing.
3. After a few sessions Squad asks `You seem to know your way around. Switch to expert mode?` Press `n` (Keep guidance), or `d` to stop being asked. The retake recipe above clears it too.
4. Never delete the chain's `.md` files in the middle of a run. The next stage reads them.

---

## 5. 🎥 Shots

Every shot has **Keys**, **You will see**, **Say**, **Time** and **If it goes wrong**. All screens were copied from the binary; wide lines are trimmed on the right. Paths are shown as `~`. An em dash in model text or a message is shown as a hyphen. Dollar limits on screen show the cap of the session that was captured ($3.50 on the free profile, $3.00 on the paid one). Yours shows your own cap.

### S1. 🏷️ Version and command list

**Keys**
```bash
squad --version
squad --help
```
**You will see**
```text
squad 1.0.0 (commit 51ae4deff99e41fa5ab63c54191488841bd443cc; built 2026-12-06T03:33:11Z; target aarch64-apple-darwin)
```
(The line wraps in a 100-column window.) `squad --help` lists these commands: `completions man modes run theme setup mcp ping send export catalog models sessions doctor help`.

**Say:** Squad is one small program. This is the version, and these are all of its commands.
**Time:** live 12 s · cut: short 5 s · medium 5 s · long 10 s
**If it goes wrong:** `command not found` → `export PATH="$HOME/.local/bin:$PATH"`.

---

### S2. 🔑 Setup: paste the key

**Keys**
```text
squad setup
⌘V            (paste the key from the clipboard)
Enter
```
**You will see, after the paste**
```text
┌ Squad setup · 1 of 3 · Your OpenRouter key ──────────────────────────────────────────────────────┐
│ Squad compares model answers, has models review them, and saves the result.                      │
│ Your first contest with free models: $0.00. An OpenRouter key is required.                       │
│ Without a key: read help and quit setup; no offline demo is included.                            │
│ Creating a key is free.                                                                          │
│ Get one here: https://openrouter.ai/keys                                                         │
│ ╭ Key: paste it here ──────────────────────────────────────╮                                     │
│ │ •••••••••••••••••••••••••••••••••••••••••••••••••••••••… │                                     │
│ ╰──────────────────────────────────────────────────────────╯                                     │
│ > [Enter] Check this key (recommended)                                                           │
│ Saved only when you finish setup or choose Save my key and try again later:                      │
│ ~/Library/Application Support/squad/.env                                                         │
```
After Enter the key is checked and step 2 opens:
```text
┌ Squad setup · 2 of 3 · Scan models before choosing ──────────────────────────────────────────────┐
│ Squad asks each model for a short reply, so you only choose ones that work.                      │
│ > Free scan: $0.00 (Enter/f Check free models) (recommended; no charge)                          │
```

**Say:** Squad needs one OpenRouter key. Free models still need a key, but they cost nothing.
**Time:** live 25 s · cut: medium 10 s · long 20 s
**If it goes wrong:** `✗ Key rejected; OpenRouter refused this key.` → paste a good key. `squad doctor --online` re-checks it.

---

### S3. 🧪 Free scan and model picker

**Keys**
```text
Enter         (on "Free scan: $0.00"; f does the same)
(wait about 50 s)
Enter         (on the picker: saves and opens the room)
```
**You will see, while scanning**
```text
┌ Squad setup · 2 of 3 · Checking which models answer ─────────────────────────────────────────────┐
│ Asking each model for a one-word reply…  1 of 11 · 8.0s                                          │
│ Downloaded the latest model list and descriptions.                                               │
│   [ ] super          FREE ✓ resolved                                                             │
│   [ ] ultra               · waiting for an answer                                                │
```
**You will see, the picker** (super, ultra and nano are already ticked)
```text
┌ Choose models · 3 proven · ↑/↓ Move · e Expert · f All free · F1 Help ───────────────────────────┐
│ FREE  no cost; limited and not always reliable                                                   │
│ > [x] super          FREE ✓ proven           may fumble contests; fine for chat                  │
│   [x] ultra          FREE ✓ proven           large open model                                    │
│   [x] nano           FREE ✓ proven           small open model                                    │
│   [ ] ernie          FREE ✓ ready            general chat and reasoning                          │
⋮
│ 3 ticked. You can tick up to 12. Enter saves (recommended).                                      │
│ ernie will judge debates; it is not in the room (FREE); Passed the recorded plan contest; the    │
│ full model check has not finished                                                                │
│ Using free models. Have fun, but they are limited and not reliable.                              │
│ Prices per reply: 500 input + 500 output tokens (about 375 words each).                          │
│ Space Tick · Enter Save and open · r Retry scan · Esc Back · q Back · ? Help                     │
```
The saved file `~/Library/Application Support/squad/.env` then holds, with the key hidden:
```text
SQUAD_MODEL_SUPER=nvidia/nemotron-3.5-super-vl:free
SQUAD_MODEL_ULTRA=nvidia/nemotron-3-ultra-550b-a55b:free
SQUAD_MODEL_NANO=nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free
SQUAD_JUDGE_MODEL=baidu/ernie-5.5-flash-preview:free
SQUAD_JUDGE_FALLBACKS=super,ultra,nano
```

**Say:** Squad checks which models answer right now. I pick my team, and the free ones are already ticked.
**Time:** live 65 s · cut: short 8 s · medium 15 s · long 30 s
**If it goes wrong:** a free model showing `✗ request limit` is normal (the provider is busy). Press `r` to scan again. Never film with fewer than 3 ticked.

---

### S4. 💬 Ask everyone

**Keys**
```text
c             (Just chat, on the start menu)
@all In one sentence: what is the best first thing to automate in a small business?
Enter
Name one good name for a coffee shop, in two words.
Enter         (no @ at all: it still goes to everyone)
```
**You will see, the empty room**
```text
super · FREE         ╭ Start here ──────────────────────────────────────────────────────────────╮
ready                │ Key and members saved to: ~/Library/Application Support/squad/.env ·     │
ultra · FREE         │ Only you can read it                                                     │
ready                │ Ask everyone: @all <question>                                            │
nano · FREE          │ Ask one: @super …                                                        │
ready                │ Run a contest: type $ to see 19 modes                                    │
                     │ Ctrl+P commands · F1 help · Ctrl+C quit                                  │
                     │ TIP: @all what's the most underrated Unix command?                       │
```
**You will see, the @all answers**
```text
super · FREE          me · complete
ready                   In one sentence: what is the best first thing to automate in a small
1098 tok · $0.00        business?
ultra · FREE
ready                 nano · complete
833 tok · $0.00           Models: nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free · tier:
nano · FREE             unknown
ready                     · Cross-check: unknown (independent verification unknown).
936 tok · $0.00         The best first thing to automate in a small business is its invoicing and
                        payment processing system.
                      super · complete
                          Models: nvidia/nemotron-3.5-super-vl:free · tier: unknown · Cross-check:
                          unknown (independent verification unknown).
                        Automate your most frequent repetitive manual task-typically invoicing or
                        appointment scheduling-to immediately reclaim time, cut errors, and build
                        momentum for further automation.
                      ultra · complete
                          Models: nvidia/nemotron-3-ultra-550b-a55b:free · tier: unknown · Cross-
                          check: unknown (independent verification unknown).
                        Automate the repetitive, high-volume task that consumes the most staff
                        time and has the clearest measurable ROI-usually invoicing/payment
                        collection, appointment scheduling, or lead capture/follow-up.
─ Input · To squad ─────────────────────────────────────────────────────────────────────────────────
```
**You will see, the question with no @** (all three answer: `Copper Cup`, `Brew Haven`, `Steady Grounds`)
```text
                      me · complete
                        Name one good name for a coffee shop, in two words.
                      super · complete
                          Models: nvidia/nemotron-3.5-super-vl:free · tier: unknown · Cross-check:
                          unknown (independent verification unknown).
                        Copper Cup
                      nano · complete
                          Models: nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free · tier:
                        unknown
                          · Cross-check: unknown (independent verification unknown).
                        Brew Haven
                      ultra · complete
                          Models: nvidia/nemotron-3-ultra-550b-a55b:free · tier: unknown · Cross-
                          check: unknown (independent verification unknown).
                        Steady Grounds
```

**Say:** I asked three models at once and each one answers on its own. A question with no @ goes to everyone too.
**Time:** live 45 s · cut: short 12 s · medium 20 s · long 40 s
**If it goes wrong:** nothing happens for 30 s or more → a free model is busy. Press `Ctrl+C`, then ask again.

---

### S5. ✋ Stop a reply, keep the room

**Keys**
```text
@all Write a 600 word essay on why small businesses should automate invoicing.
Enter
(wait 4 s while the text streams)
q             (types the letter q in the chat box; it does not quit)
Ctrl+C
```
**You will see, streaming**
```text
                        from predefined templates, populates client data, and sends them
                        electronically with built‑in payment links. The system can integrate with
                        existing accounting software, automatically recording revenue and updating
                        accounts receivable.
                        Fact: Automation eliminates manual data entry, cutting the error rate by
                        up to 90 % in comparable businesses. Fact: Electronic delivery reduces
                        mailing costs and accelerates receipt, often resulting in payment within
                     ▌  days rather than█
  ultra: this attempt 0:04 / 5 min · ▶ Wait · /stop cancels
─ Input · To @super @ultra @nano ───────────────────────────────────────────────────────────────────
> q
INPUT · Ctrl+F search · F6 focus · F1 help · Ctrl+C stop · Ctrl+P commands
```
**You will see, after Ctrl+C**
```text
                      super · incomplete · cancelled
                          Models: unknown · tier: unknown · Cross-check: unknown (independent
                          verification unknown).
                        Work cancelled before output. send again: Up recalls it
                        - Output stopped: cancelled before it finished.
Work cancelled. Cost unknown: started calls may remain billable. · +1 notices · F7 · Esc close
─ Input · To @super @ultra @nano ───────────────────────────────────────────────────────────────────
> q
INPUT · Ctrl+F search · F6 focus · F1 help · Ctrl+C quit · Ctrl+P commands
```
The room stays open, the half-written text is kept, and the footer changes from `Ctrl+C stop` to `Ctrl+C quit`.

**The same thing with `/stop`.** Press `Backspace` to remove the `q`, ask again, and type:
```text
/stop
Enter
```
**You will see**
```text
                        Work cancelled before output. send again: Up recalls it
                        - Output stopped: cancelled before it finished.
                      nano · incomplete · cancelled
                          Models: unknown · tier: unknown · Cross-check: unknown (independent
                          verification unknown).
                        Work cancelled before output. send again: Up recalls it
                        - Output stopped: cancelled before it finished.
Work cancelled. Cost unknown: started calls may remain billable. · +1 notices · F7 · Esc close
─ Input · To squad ─────────────────────────────────────────────────────────────────────────────────
> @all your question…
INPUT · Ctrl+F search · F6 focus · F1 help · Ctrl+C quit · Ctrl+P commands
```

**Say:** Ctrl+C stops the models but keeps my room. The letter q just types a q.
**Time:** live 45 s · cut: short 10 s · medium 20 s · long 40 s
**If it goes wrong:** the footer says `Ctrl+C stop` while models work and `Ctrl+C quit` when idle. Press it once, read the footer, and only press again to leave.

---

### S6. 🚪 Leave and come back

**Keys**
```text
Ctrl+C        (idle: leaves)
```
```bash
squad -r
```
**You will see**
```text
Resume this session: squad -r 01a2496c · start a new session: squad.
```
and after `squad -r` the header:
```text
 SQUAD / In one sentence: what is the · Resumed: 16 messages · FREE: Super, Ultra, Nano
```
After a finished chain, `squad -r` opens on the chain menu with `Resumed: Step finished; choose the next step.`

**Say:** Press Ctrl+C when idle to leave. squad dash r brings the same room back.
**Time:** live 20 s · cut: medium 8 s · long 15 s
**If it goes wrong:** you pressed Ctrl+C while models were still working. That only stops them. Press it again once the footer says `Ctrl+C quit`.

---

### S7. 🏆 Build a plan: the tournament (free)

**Keys** (start `squad` and wait for the menu first)
```text
p             (Build a plan)
a             (Tournament)
Plan a launch for a small neighborhood coffee subscription: what are the five steps in the first 30 days?
Enter         (the question)
Enter         (first 3 available = all three free models)
Enter         (Run, on the free preflight)
```
**You will see, the start menu**
```text
╭ Start here · Ctrl+G: expert/guided ──────────────────────────────────────────────────────────────╮
│ What are you here to do?                                                                         │
│ > 1. [p] Build a plan (recommended)                                                              │
│   2. [b] Break something                                                                         │
│   3. [c] Just chat                                                                               │
│     Compete for the best plan; find risks, fix them, save the PRD                                │
│     You provide: a goal or question, then choose models.                                         │
│     You get: a plan you can test, improve and save as a PRD.                                     │
│     Cost: free with free models.                                                                 │
```
**You will see, the mode list:** `1. [a] Tournament (recommended)`, `Forge`, `Debate`, `Decide`, `Forecast`, `[f] Write the PRD (build spec)`, `Negotiate`, `Rank`, `Survey`, `[l] Census`.

**You will see, who takes part**
```text
│ Who takes part in Tournament? · free                                                             │
│ > Enter: first 3 available (recommended) · or type all, 1 2 or names                             │
│ Available: [1] Super · [2] Ultra · [3] Nano                                                      │
```
**You will see, the free preflight**
```text
┌ Preflight ───────────────────────────────────────────────────────────────────────────────────────┐
│ Cost           Full ceiling $0.000000 · 11 calls · Free (provider request limits apply)          │
│ Session limit  Applies to this session only; resets each local calendar day. New sessions have   │
│                separate ledgers.                                                                 │
│ Members        super vs ultra vs nano                                                            │
│ Breakdown      Participants judging · 5 answer calls · 6 voting calls ·                          │
│                honorary judge only if needed (6 reserved attempts) ·                             │
│                default: first 3 of your 3 members                                                │
│ Field          3 models (selected) · 2 All 3 models · 3 Choose…                                  │
│ Mode           tournament                                                                        │
│ Search         Search fees: Sonar Pro Search per request; unbounded fees refused.                │
│ Context        Expected cost is a forecast. Reservations grow before bounded calls; the          │
│                tournament can stop at the session limit. Room history is frozen when you submit  │
│                the brief.                                                                        │
│ ▶ [Enter/Y: Run (recommended)] · N Cancel · Esc Back                                             │
```
**You will see, peer voting** (the best frame to film)
```text
                          Now: voting · 0 of 3 ballots in
                          Feedback from @super · Round 1
                            @ultra · blind entry B · 9/10
                      │     Detailed day-by-day 30-day plan with validation, operations, pilot,
                          iteration, launch, and clear success metrics; minor assumption on local
                      │     roaster capacity.
                            @nano · blind entry A · 5/10
                          Lists five high-level steps but lacks day-by-day timing, specific costs,
                          validation targets, and contingency details needed for a feasible 30-day
```
Later frames: `Now: writing entries · 3 of 3 in`, `Now: revising · 1 of 2 in`, `Now: voting ... Round 2`.

**You will see, the champion**
```text
🏆 Congratulations! Ultra is your champion. · Now what?
ultra won the tournament after 2 elimination rounds. The champion's final answer is recorded below.
Choose Read the result to review the result and supporting evidence.
Saved to ~/film/work/plan-a-launch-for-a-1.md
[Tournament] → Blow it up → Patch → Negative Nancy → PRD
> [b] 💣 Blow it up (recommended) · free
  [v] ▤  Read the result · free
  [n] !  Negative Nancy · free
  [q] →  Back to the room · free
```

**Say:** Three models each write a plan. Then they score each other without knowing who wrote what, and the best plan wins.
**Time:** live 2 min 42 s · cut: short 25 s · medium 30 s · long 70 s
**If it goes wrong:** the screen opened help or typed text into the chat → you typed before the menu was ready. Press `Esc` and wait for `What are you here to do?`.

---

### S8. 📖 Read the result

**Keys**
```text
v             (Read the result)
Esc           (back to the chain menu)
```
Use **Esc**, not `q`. `q` goes to the room and the chain menu is gone. `squad -r` brings it back.

**You will see**
```text
plan-a-launch-for-a-1.md · ~/film/work/plan-a-launch-for-a-1.md
     Tournament: "Plan a launch for a small neighborhood coffee subscription: what are the five
     steps in the first 30 days?"
     Models: nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free · tier: unknown; nvidia/
     nemotron-3-ultra-550b-a55b:free · tier: unknown; nvidia/nemotron-3.5-super-vl:free · tier:
     unknown · Cross-check: recorded model review (independent verification unknown).
     ultra won the tournament after 2 elimination rounds. The champion's
     final answer is recorded below.
     Full result
     Champion: ultra · trophies 1
     Participants judging: 3 valid ballots. Each entry received 2 scores; voters never score
     themselves. Scores use "median".
     Final: ultra 8.5/10 over super 8.0/10 · participants judging.
     Final placements
     1. ultra
     2. super
     3. nano
```
The footer reads `PgUp/Dn Home/End g/G · d: technical details · Esc: menu · Enter/q: room · F1`.

**After Esc** the chain menu is back with the cursor on `[v] Read the result`.
**After q** this appears and the chain menu is gone:
```text
╭ Start here · Ctrl+G: expert/guided ──────────────────────────────────────────────────────────────╮
│ What are you here to do?                                                                         │
```

**Say:** Here is the full result with the scores and the winner. Esc goes back to the menu.
**Time:** live 30 s · cut: medium 12 s · long 25 s
**If it goes wrong:** the chain menu is gone → run `squad -r`. It opens on the chain menu again.

---

### S9. 💣 Blow it up and 🩹 Patch the holes (free)

**Keys** (from the chain menu)
```text
b             (Blow it up)
Y             (on the quote screen)
p             (Patch the holes, after Blow it up finishes)
Y
```
**You will see, the free quote**
```text
┌ Review the free follow-up quote ─────────────────────────────────────────────────────────────────┐
│ Likely $0.00; at most $0.00; session remaining $3.50.                                            │
│ For: Attack the plan                                                                             │
│ Using: Ultra's final plan; word count: 600                                                       │
│ Free with free models. Session remaining: $3.50.                                                 │
│ Session limit: Applies to this session only; resets each local calendar day. New sessions have   │
│ separate ledgers.                                                                                │
│ > [Y] Run this step · free (recommended)                                                         │
│   [q] Back to my result · free                                                                   │
```
**You will see, when Blow it up finishes**
```text
Blow it up tested the plan · Now what?
9 retained consolidated findings: 4 Unruled, kept · 4 survived · 1 weakened; the worst is critical /
likely · the recorded text · risk score 12 points. Choose Read the result to review the result and
supporting evidence.
Saved to ~/film/work/plan-a-launch-for-a-1-blown-up.md
```
**You will see, when Patch finishes**
```text
Champion patched the plan · Now what?
Accepted revision of the source plan. The revision and available source evidence follow. Choose Read
the result to review the result and supporting evidence.
Saved to ~/film/work/plan-a-launch-for-a-1-patched.md
```

**Say:** Now every model attacks the winning plan. Then the plan gets patched against what survived.
**Time:** live 4 min 10 s · cut: medium 20 s · long 50 s
**If it goes wrong:** a stage shows `unavailable` on the menu → it already ran. Pick the next item.

---

### S10. 😠 Negative Nancy and 📝 the PRD (free)

**Keys**
```text
n             (Negative Nancy)
Y
w             (Write the PRD)
Y
```
Nancy takes about 11 minutes and the PRD about 9 on the free roster. **Do not film them live.** Film the first 5 seconds of each, then cut to a finished screen from a run you did earlier (section 6).

**You will see, when Nancy finishes**
```text
Negative Nancy revised and reviewed the plan · Now what?
The recorded text is retained below. The retained result follows. Choose Read the result to review
the result and supporting evidence. This describes the Nancy stage only.
27 surviving findings, 26 fixed in the plan chain. This Nancy stage: 27 open reasons; 0 earlier
findings are retained.
Saved to ~/film/work/plan-a-launch-for-a-1-nancy.md
```
**You will see, the PRD quote**
```text
┌ Review the free follow-up quote ─────────────────────────────────────────────────────────────────┐
│ Likely $0.00; at most $0.00; session remaining $3.50.                                            │
│ For: Write PRD                                                                                   │
│ Using: the revised plan; word count: 1313, 27 surviving findings, 26 fixed                       │
```
**You will see, when the PRD finishes**
```text
PRD saved: ~/film/work/plan-a-launch-for-a-1-prd.md · Now what?
A PRD for “`"Neighborhood Coffee Subscription 30-Day Launch PRD"`” with 2 milestones and 6
definition-of-done items. PRD structure checks passed: 4/4. nano, ultra had excluded replies; see
participation details. Choose Read the PRD to review structure checks.
Tournament → Blow it up → Patch → Negative Nancy → [PRD]
> [v] ▤  Read the PRD · free
```
Press `v` to read the PRD. It is a normal markdown file.

**Say:** The last two steps run the nastiest critic, then turn everything into a build spec.
**Time:** live 20 min 10 s · cut: medium 15 s · long 60 s
**If it goes wrong:** `New attempt · super could not answer. ultra is answering instead.` is normal on free models. Keep filming.

---

### S11. 💾 Save and export

**Keys, in the room**
```text
/save
```
```text
/export tournament
Enter         (opens the save dialog with the name squad-export.md)
Enter         (saves it)
```
**You will see**
```text
Saved Tournament result (653 lines) → ~/film/work/plan-a-launch-for-a-1.md
⋮
                     ┌ Export ─────────────────────────────────────────────────────────────────────┐
                     │ Save Markdown export                                                        │
                     │                                                                             │
                     │ Enter a destination path below. Existing files are preserved.               │
                     │ Enter Save · Esc Cancel                                                     │
```
and after the second Enter:
```text
Exported to squad-export.md
```

**Keys, in a plain terminal** (no model calls, free)
```bash
squad sessions
squad -r export room | head -8
```
**You will see** (`squad sessions`, then the export)
```text
01a2496c  2026-12-05 22:36  10 messages  @all In one sentence: what is the best first thing to automa…
01a2498d-d  2026-12-05 22:21  1 message  $tournamentPlan a launch for a small neighborhood coffee sub…
01a2496e  2026-12-05 22:21  13 messages  $tournamentPlan a launch for a small neighborhood coffee sub…
⋮
# Squad transcript
Accepted replies and the available outcome are recorded below. Review
the evidence before acting on this run. nano returned an unusable reply;
that reply did not contribute to the result. ultra
returned an unusable reply; that reply did not contribute to the result.
exit=0
```
`squad -r export room | head -8` exits **0**. `export room` writes a Markdown transcript starting `# Squad transcript`. `squad export --help` lists `room`, `tournament`, `bass_ackwards_prd`, `blow_it_up`, `negative_nancy` and 15 more.

**Say:** Everything is a plain file. I can save the result or export the whole conversation with one command.
**Time:** live 60 s · cut: medium 20 s · long 45 s
**If it goes wrong:** `The result could not be saved: a file already exists at the destination.` → in the dialog press `Ctrl+U`, type a new name such as `tournament-export.md`, then Enter. Existing files are never overwritten.

---

### S12. 🛑 Stop a contest

**Keys** (while a tournament runs)
```text
Ctrl+C
```
**You will see**
```text
tournament · Stopped · Now what?
Models: unknown · tier: unknown · Cross-check: unknown (independent verification unknown).
No result produced · retry, change models or leave
The contest ended before all work finished.
Read full error: e.
No partial tournament result is available for ‘Plan a coffee launch’. Try /export tournament to
inspect this contest.
> [r] ↻  Retry with Super, Ultra, Nano · free
  [m] ⚙  Change models
  [i] ▤  Edit the plan or question
  [q] →  Back to the room · free
```
`q` goes back to the room. The room stays open.

**Say:** I can stop a contest at any time. Squad keeps the room and offers a retry.
**Time:** live 30 s · cut: long 20 s
**If it goes wrong:** the contest kept running → press `Ctrl+C` once more only after the footer says `Ctrl+C stop`.

---

### S13. 💳 Paid scan and the Mid-price roster

Do this on the paid profile with the cap set first:
```bash
export SQUAD_DAILY_MAX_USD=3
squad setup
```
**Keys**
```text
(paste the key, Enter)
a             (Optional paid scan. It spends money at once.)
(wait about 90 s)
Enter         (on the picker: saves the preselected Mid-price roster)
```
**You will see, the scan choice** (the ceiling is on the screen before you press `a`)
```text
┌ Squad setup · 2 of 3 · Scan models before choosing ──────────────────────────────────────────────┐
│ Squad asks each model for a short reply, so you only choose ones that work.                      │
│ > Free scan: $0.00 (Enter/f Check free models) (recommended; no charge)                          │
│ a  Optional paid scan (billed)                                                                   │
│ Exact scan maximum: $0.512939. Includes each separately quoted ping and up to two ballot checks  │
│ per role; unused checks are released. Session limit: $3.50.                                      │
│ a spends real money at once, up to the worst case above. f is free and safe.                     │
│ Change session limit: quit, then run SQUAD_DAILY_MAX_USD=5 squad.                                │
│ No paid model is called unless you choose a.                                                     │
```
**You will see, the picker**
```text
┌ Choose models · 8 proven · ↑/↓ Move · e Expert · f All free · F1 Help ───────────────────────────┐
│ FREE  no cost; limited and not always reliable                                                   │
│   [ ] super          FREE ✓ proven           reads images and video                              │
│   [ ] ultra          FREE ✓ proven           large open model                                    │
│   [ ] nano           FREE ✓ proven           small open model                                    │
│   [ ] ernie          FREE ✓ ready            general chat and reasoning                          │
│   [ ] particle       FREE ✓ ready            general chat; lightly tested                        │
│   [ ] tinsel         FREE ✓ ready            stealth                                             │
│   [ ] flint          FREE ✓ ready            recursive                                           │
│ PAID  each message is charged to your OpenRouter credits                                         │
│   [ ] claude         PAID ✓ ready            about $0.01 per reply                               │
│   [ ] fable          PAID ✓ ready            about $0.03 per reply                               │
│   [ ] openai         PAID ✓ ready            about $0.0063 per reply                             │
│   [ ] grok           PAID ✓ ready            about $0.0040 per reply                             │
│   [ ] muse           PAID ✓ ready            about $0.01 per reply                               │
│   [x] haiku          PAID ✓ proven           about $0.00035 per reply                            │
⋮
│ > [x] flash          PAID ✓ proven           about $0.00027 per reply                            │
│   [ ] neon           PAID ✓ proven           about $0.0090 per reply                             │
│   [x] sol            PAID ✓ proven           about $0.0063 per reply                             │
│   [ ] mini           PAID ✓ proven           about $0.000025 per reply                           │
⋮
│ Paid preset: Mid-price · 1 Cheap · 2 Mid-price · 3 Premium · f Free                              │
│ Sample reply range $0.00027–$0.0063; presets may overlap. Fees included.                         │
│ 3 ticked. You can tick up to 12. Enter saves (recommended). 3 more models below ↓                │
│ ernie will judge debates; it is not in the room (FREE); Passed the recorded plan contest; the    │
│ full model check has not finished                                                                │
│ 0 free + 3 paid models ticked: each message costs money.                                         │
│ Mid-price: three distinct proven models selected by relative price rank. Presets overlap when    │
│ the pool is small. 1 Cheapest three · 2 Middle three · 3 Highest three · f Free; Space           │
│ customises.                                                                                      │
│ Ticked replies: about $0.0069; 500 input + 500 output tokens each.                               │
│ Space Tick · Enter Save and open · r Retry scan · Esc Back · q Back · ? Help                     │
```
The saved file then holds:
```text
SQUAD_MODEL_HAIKU=anthropic/claude-haiku-5.5
SQUAD_MODEL_FLASH=deepseek/deepseek-v4.1-flash
SQUAD_MODEL_SOL=openai/gpt-6.1-sol
SQUAD_JUDGE_MODEL=baidu/ernie-5.5-flash-preview:free
SQUAD_JUDGE_FALLBACKS=haiku,flash,sol
```
💸 **Spend: $0.062143** on the ledger (ceiling shown: $0.512939).

**Say:** For paid models I run the paid scan once. The Mid-price preset picks three models for me.
**Time:** live 90 s · cut: long 30 s
**If it goes wrong:** the picker shows fewer than three proven paid models → press `r` to scan again. Do not tick a different class of model; the guide uses Mid-price only.

---

### S14. 💰 Paid approval screen (no spend until you press t)

**Keys**
```bash
SQUAD_DAILY_MAX_USD=3 squad
```
```text
p
a
Plan a launch for a small neighborhood coffee subscription: what are the five steps in the first 30 days?
Enter         (question)
Enter         (first 3 available = Haiku, Flash, Sol)
```
**You will see, the whole-path approval screen**
```text
┌ Whole guided path · before paid work ────────────────────────────────────────────────────────────┐
│ Tournament: Likely $0.25; at most $4.650728                                                      │
│ Peer voting · 5 answer calls · 6 voting calls · judge fallback (6 reserved calls)                │
│ Members: haiku, flash, sol                                                                       │
│ Session remaining $3.00 · full path at most $21.712082.                                          │
│ Session limit: Applies to this session only; resets each local calendar day. New sessions have   │
│ separate ledgers.                                                                                │
│ Contest limit $2.00 (SQUAD_DEBATE_CONFIRM_USD) · 3/t/T spends up to $4.650728                    │
│ Whole path worst case $21.712082 exceeds available session funds $3.00; quote stages separately. │
│ PRD projection uses partial source coverage; approval is required later.                         │
│ 3 models (selected) · [a] All 3 models · [m] Choose… · [Esc] Back                                │
│ Explicit paid approval required: Enter goes back; 3/t/T approves this plan.                      │
│   1/f Free models · $0.00; keep the brief                                                        │
│   2/c Choose cheaper paid models; keep the brief                                                 │
│   3/t/T Keep chosen models · Run stage by stage                                                  │
│ > 4/q Cancel · keep the brief (recommended)                                                      │
│ Planned full-attempt bounds: upper limits, not charges.                                          │
│ tournament: first-pass bound $1.56; all attempts $4.650728                                       │
│ attack: first-pass bound $1.58; all attempts $4.082892                                           │
│ patch: first-pass bound $1.60; all attempts $3.288470                                            │
│ nancy: first-pass bound $1.89; all attempts $4.301308                                            │
│ prd: first-pass bound $0.88; all attempts $5.388684                                              │
│ F1: assumptions and projections; each later stage is quoted again.                               │
│ 1/2 Choose models · Enter Back · 3/t/T Run · Esc/q Cancel · F1 Help                              │
```
**Press `Enter` on camera.** It does not approve:
```text
Cost preview cancelled. Your request is kept · Enter reviews it again · Es… · F7 details · Esc close
```
Enter again to review the screen again. **Approve with `t`.** The tournament then runs about 80 seconds and costs about $0.05 (section 6).

**Say:** Before any paid step Squad shows the worst-case price. Enter does nothing here, so I have to press t on purpose.
**Time:** live 2 min 30 s · cut: short 15 s · medium 30 s · long 50 s
**If it goes wrong:** the tournament started when you did not want it → you pressed `t`. Press `Ctrl+C` at once. The room stays open.

---

### S15. 🧾 The paid chain, stage by stage

After the tournament, press `b`, `p`, `n`, `w` in turn. Each opens its own quote. **`Y` runs the stage on every quote screen.**

**You will see, a stage under your confirmation limit** (Blow it up, limit $2.00 by default)
```text
┌ Review the paid follow-up quote ─────────────────────────────────────────────────────────────────┐
│ Likely $0.08; at most $1.95; session remaining $2.95.                                            │
│ For: Attack the plan                                                                             │
│ Using: Haiku's final plan; word count: 1307                                                      │
│ Likely $0.08; at most $1.95. Session remaining: $2.95.                                           │
│ Session limit: Applies to this session only; resets each local calendar day. New sessions have   │
│ separate ledgers.                                                                                │
│ > [Y] Run this step · Enter starts paid work · at most $1.95 (recommended)                       │
│   [q] Back to my result · free                                                                   │
```
**You will see, a stage over the limit** (Negative Nancy: Enter backs out, only `Y` runs it)
```text
┌ Review the paid follow-up quote ─────────────────────────────────────────────────────────────────┐
│ Likely $0.40; at most $2.903306; session remaining $2.903306.                                    │
│ For: Run Negative Nancy                                                                          │
│ Using: the patched plan; word count: 1089                                                        │
│ Uncapped maximum $4.25.                                                                          │
│ Session remaining sets a hard remaining-budget cap of $2.90.                                     │
│ Calls stop at the cap; saved result may be partial; limit is unchanged.                          │
│ Session limit: Applies to this session only; resets each local calendar day. New sessions have   │
│ separate ledgers.                                                                                │
│ Approval needs Y: above your $2.00 contest confirmation limit (SQUAD_DEBATE_CONFIRM_USD).        │
│   [Y] Run this step · at most $2.903306                                                          │
│ > [q] Back to the result · free (recommended)                                                    │
```
Contest stages (Blow it up, Patch, Nancy, PRD) use `SQUAD_DEBATE_CONFIRM_USD` (default $2.00). To film the "must press Y" screen on a cheap stage, start with a low limit:
```bash
SQUAD_DAILY_MAX_USD=3 SQUAD_DEBATE_CONFIRM_USD=0.05 squad -r
```
Press `b`:
```text
┌ Review the paid follow-up quote ─────────────────────────────────────────────────────────────────┐
│ Likely $0.16; at most $1.345469; session remaining $1.345469.                                    │
│ For: Attack the plan                                                                             │
│ Using: the PRD; word count: 9042                                                                 │
│ Uncapped maximum $3.99.                                                                          │
│ Session remaining sets a hard remaining-budget cap of $1.34.                                     │
│ Calls stop at the cap; saved result may be partial; limit is unchanged.                          │
│ Session limit: Applies to this session only; resets each local calendar day. New sessions have   │
│ separate ledgers.                                                                                │
│ Approval needs Y: above your $0.05 contest confirmation limit (SQUAD_DEBATE_CONFIRM_USD).        │
│   [Y] Run this step · at most $1.345469                                                          │
│ > [q] Back to the result · free (recommended)                                                    │
```
**Press `Enter`.** It goes back to the chain menu and nothing is spent. **Press `Y` to run.**

**You will see, when the chain finishes**
```text
PRD saved: ~/film/work/plan-a-launch-for-a-2-prd.md · Now what?
A PRD for “`"Neighborhood Coffee Subscription Launch PRD"`” with 2 milestones and 8
definition-of-done items. PRD structure checks passed: 4/4. haiku returned an unusable reply; that
reply did not contribute to the result. Choose Read the PRD to review structure checks.
Tournament → Blow it up → Patch → Negative Nancy → [PRD]
> [v] ▤  Read the PRD · free
```

The measured cost of every stage is in section 6.

**Say:** Each paid stage shows its own worst case first. The real bill was far below it.
**Time:** live 12 min 28 s · cut: medium 25 s · long 90 s
**If it goes wrong:** you pressed `Y` on the wrong stage → `Ctrl+C` stops it (S12) and the room stays open.

---

### S16. 🪙 A paid question in the room

**Keys**
```bash
SQUAD_DAILY_MAX_USD=3 SQUAD_CONFIRM_USD=0.0001 squad
```
```text
@haiku @flash In one short sentence, why is a subscription good for a coffee shop?
Enter
Enter         (on the quote: goes back, nothing is spent)
Up            (recalls the question)
Enter
Y             (approves this exact quote)
```
Plain questions use `SQUAD_CONFIRM_USD`. The tiny value makes the "must press Y" screen appear. **You will see**
```text
┌ Preflight ───────────────────────────────────────────────────────────────────────────────────────┐
│ Cost           Upper bound: $0.013776                                                            │
│ Session limit  Applies to this session only; resets each local calendar day. New sessions have   │
│                separate ledgers.                                                                 │
│ Mode           Exact room quote                                                                  │
│ Y approves this exact quote. Enter goes back.                                                    │
│ Enter/Esc Back (recommended) · Y Run                                                             │
```
Enter backs out:
```text
Cost preview cancelled. Your request is kept · Enter reviews it again
```
After `Y` the answer arrives and the header shows `Session limit: $0.00018 / $3.00`.

**Say:** A small paid question shows its exact price. Y approves it, and Enter goes back.
**Time:** live 40 s · cut: long 25 s
**If it goes wrong:** a panel asks `Switch to expert mode?` → press `n`.

---

### S17. 🤖 Headless `squad run plan`

Use a plain terminal in the work folder, on the paid profile. Add `< /dev/null` so nothing can prompt.

**17a. Missing consent → exit 8** (nothing is spent)
```bash
squad run plan --start-over 'Plan a coffee subscription launch' < /dev/null; echo "exit=$?"
```
```text
Planning: tournament. Resume (recommended): squad -r run plan. Start over: squad run plan --start-over '<goal>'.
Participants: haiku, flash, sol
Tournament: worst case $4.645946; required budget $4.645946.
Planning stopped during Tournament [COST_EXCEEDED_APPROVAL]. Confirmation required: stage worst case $4.645946. No new work started for this stage. [1] Review and replay with a bounded cap: squad run
plan 'Plan a coffee subscription launch' --yes --max-usd 4.645946; [2] Run in a terminal to confirm
[y/N]; [3] Stop (default).
Run squad export room --resume to inspect the saved session, or squad --resume to open it.
1. Recommended - Follow the repair above, or inspect command help: squad --help
2. Inspect saved data without starting work: squad doctor
3. Exit; keep saved files and results.
No new work started for this stage; no new provider charge is possible for it. Stages that already ran keep their saved results and charges.
exit=8
```
**17b. Cap too low → exit 6** (nothing is spent)
```bash
squad run plan 'Plan a coffee subscription launch' --yes --max-usd 0.01 < /dev/null; echo "exit=$?"
```
```text
Resuming tournament. Resume (recommended): squad -r run plan. Start over: squad run plan --start-over '<goal>'.
Participants: haiku, flash, sol
Tournament: worst case $4.645946; required budget $4.645946.
Planning stopped during Tournament [DAILY_MAX_REACHED]. Stage worst case $4.645946 exceeds the remaining --max-usd allowance. No new work started for this stage; nothing was sent.
1. Recommended - Start over with a higher cap: squad run plan --start-over '<goal>' --yes --max-usd
<cap> (a new plan runs every stage again, so stages already completed here are re-run and charged again)
2. Keep what is saved: squad export room (a resume can raise the cap only while no stage has been approved or charged; after that it keeps the lower of the saved and requested cap)
3. Exit; keep saved results.
No new work started for this stage; no new provider charge is possible for it. Stages that already ran keep their saved results and charges.
exit=6
```
**17c. Replay with the cap that exit 8 printed** (it spends money). No `--start-over` is needed. Squad resumes the saved plan:
```bash
squad run plan 'Plan a coffee subscription launch' --yes --max-usd 4.645946
```
```text
Resuming tournament. Resume (recommended): squad -r run plan. Start over: squad run plan --start-over '<goal>'.
Participants: haiku, flash, sol
Tournament: worst case $4.645946; required budget $4.645946.
```
This cap only covers the first stage. The run does the Tournament, then stops at Blow it up with exit 6. To run more stages the cap must cover the **sum of the stage worst cases**, not the money you expect to spend. With `--start-over --max-usd 25` the run went on past the Tournament:
```bash
squad run plan --start-over 'Plan a coffee subscription launch' --yes --max-usd 25 < /dev/null
```
```text
Planning: tournament. Resume (recommended): squad -r run plan. Start over: squad run plan --start-over '<goal>'.
Participants: haiku, flash, sol
Tournament: worst case $4.645946; required budget $4.645946.
Planning: attack. Resume (recommended): squad -r run plan. Start over: squad run plan --start-over '<goal>'.
Participants: haiku, flash, sol
Blow it up: worst case $2.198840; required budget $2.198840.
Planning: patch. Resume (recommended): squad -r run plan. Start over: squad run plan --start-over '<goal>'.
Patch: worst case $0.390940; required budget $0.390940.
```
Paid work really started on this command, so set the money cap first (section 6).

**17d. In a terminal you get `[y/N]` and Enter declines**
```bash
squad run plan --start-over 'Plan a coffee subscription launch'
```
```text
Stage worst case: $4.645946 (Tournament)
Confirm plan? [y/N]
```
Press Enter:
```text
Planning stopped during Tournament [WORK_CANCELLED]. You declined this paid stage. Nothing was sent
```
That run exits **130**. (The same decline with output piped exits 8.)

**17e. A free plan needs no flags**
```bash
squad run plan 'Plan a coffee subscription launch'
```
```text
Planning: tournament. Resume (recommended): squad -r run plan. Start over: squad run plan --start-over '<goal>'.
Tournament: worst case $0.000000; required budget $0.000000.
Planning: attack. ...
Blow it up: worst case $0.000000; required budget $0.000000.
Planning: patch. ...
Patch: worst case $0.000000; required budget $0.000000.
Planning: negative Nancy. ...
Negative Nancy: worst case $0.000000; required budget $0.000000.
Planning: PRD. ...
PRD: worst case $0.000000; required budget $0.000000.
Completed.
Saved PRD: ~/Library/Application Support/squad/sessions/01a2496e-5a5a-7204-91a6-5fc0349c366c/exports/coffee-subscription-launch-plan-01a24999-e6a3-7030-90ea-98737c4841d5-prd.md
Usage: 72 calls; known cost $0.000000; unknown/not-final calls: 0.
```
It exits 0 after 24 min 56 s. Cut it. In a data folder that already has sessions this command continues the newest session. Add `--start-over` to give the plan a session of its own.

**17f. A finished plan**
```bash
squad -r 01a2496e run plan < /dev/null; echo "exit=$?"
```
```text
Resolving 4 models...
Completed.
Saved PRD: ~/Library/Application Support/squad/sessions/01a2496e-5a5a-7204-91a6-5fc0349c366c/exports/coffee-subscription-launch-plan-01a24999-e6a3-7030-90ea-98737c4841d5-prd.md
Usage: 72 calls; known cost $0.000000; unknown/not-final calls: 0.
exit=0
```
A finished plan replays its saved result: exit 0, no model calls, no spend. Use the session id. Plain `squad -r run plan` opens the newest session, and if that session has no plan it prints `There is no plan to resume.` and exits 2.

**Say:** In scripts there is no prompt. No consent flag means exit 8, a cap that is too low means exit 6, and nothing is spent either way.
**Time:** live 4 min · cut: short 10 s · medium 50 s · long 80 s
⚠️ Never film 17c with a roster that has a premium model in it. It can spend up to the cap you pass.
**If it goes wrong:** exit 8 and exit 6 both say `No new work started`. Re-run with the flag the message names.

---

### S18. 👥 Pick two members

**Keys**
```text
p
c             (Debate)
Tabs or spaces for indentation?
Enter
1 2           (or 1,2)
Enter
```
**You will see**
```text
│ Who takes part in Debate? · free                                                                 │
│ > Enter: everyone (all) (recommended) · or type numbers: 1 2 or 1,2                              │
│ Available: [1] Super · [2] Ultra · [3] Nano                                                      │
```
Both `1 2` and `1,2` start a debate between Super and Ultra: `super vs ultra · Opening`.

A **tournament needs three members**. Typing `1 2` or `1,2` there gives:
```text
 Request cannot start as configured
 The command is not supported here. Open /help commands, choose a listed command and edit the
 draft.
 This command or option is not supported.
 1. Recommended: inspect retained evidence and account settings before starting more work.
 2. Edit the request or model settings without submitting new work.
 3. Exit; keep saved work.
 Reference: saved event; use its event or run identifier
 Cost unknown: unknown counts calls without a final cost. Already started provider calls may remain
 billable. Check the accompanying usage total or OpenRouter usage at https://openrouter.ai/activity
 before retrying; a retry starts a new potentially billable call.
 details: INVALID_COMMAND
```
`Esc` goes back to the mode list. `1 2 3` or plain Enter works.

**Say:** A tournament needs three members. For a debate I can type 1 2 to pick two.
**Time:** live 45 s · cut: long 35 s
**If it goes wrong:** `INVALID_COMMAND` → press `Esc`, then Enter on the default group.

---

### S19. 🩺 Doctor, catalog and models

**Keys**
```bash
squad doctor --online | grep -E '^(Configuration|Credential|Data directory|Database|OpenRouter|Overall)'
squad catalog
squad models
```
**You will see**
```text
Configuration: PASS - selected defaults and process environment; process environment overrides f
Credential presence: PASS - present (value hidden)
Data directory: PASS - writable
Data directory mode: 0700
Database version: PASS - schema 28; SQLite 3.54.1
OpenRouter reachability: PASS
OpenRouter key validity: PASS
Overall: PASS
```
With no key the same command prints `Configuration: FAIL - No OpenRouter key is configured.`, `Credential presence: FAIL - missing`, `Overall: FAIL` and exits 1.

`squad catalog` prints:
```text
Loading model catalog
Model list is up to date.
3 proven models listed
nvidia/nemotron-3.5-super-vl:free  FREE [proven]
  reads images and video
```
`squad models` prints `MODEL READINESS (7-day contest check)` and one line per member, such as `ultra (member): nvidia/nemotron-3-ultra-550b-a55b:free ... readiness=ready`.

**Say:** Doctor checks my setup. Catalog shows which free models are proven.
**Time:** live 45 s · cut: medium 10 s · long 30 s
**If it goes wrong:** `Overall: FAIL` → read the first `FAIL` line. It names the fix.

---

### S20. 🎨 Themes and the mode list

**Keys**
```bash
squad theme list
squad --theme dracula
squad modes
```
`theme list` prints 19 names: `dark light mono dracula gruvbox-dark gruvbox-light nord solarized-dark solarized-light tokyo-night rose-pine everforest-dark kanagawa github-dark github-light catppuccin-mocha catppuccin-latte one-dark monokai`, then `Create a theme: squad theme new my-theme --from dracula`.

`squad modes` prints 19 mode ids and needs no key: `forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank debate tournament grill census crosscheck survey probe`.

**Say:** Squad has 19 themes and 19 modes, and none of this needs a key.
**Time:** live 25 s · cut: long 15 s
**If it goes wrong:** the theme did not apply → check the spelling against `squad theme list`.

---

### S21. 🔚 Outro

Show the saved files in the work folder (`ls ~/film/work`).

**Say:** That is Squad. One question, many models, and a plan that survived attack.
**Time:** live 15 s · cut: short 5 s · medium 10 s · long 20 s
**If it goes wrong:** the folder is empty → you filmed from another folder. `cd ~/film/work` and run `squad -r`.

---

## 6. 💸 Money

**Set the cap first, before any paid take:** `export SQUAD_DAILY_MAX_USD=3`. Squad keeps a ledger per session, so a new session starts a new ledger. For headless runs also pass `--max-usd`.

**Free shots cost $0.00.** The ledger said `$0.00` after the whole free chain.

### Which shots spend money

| Shot | Spends? | Measured on this build |
|:--|:--|:--|
| S1 to S12, S18 to S21 (free roster) | No | $0.00 |
| S13 paid scan, key `a` | **Yes, at once** | $0.062143 (ceiling on screen: $0.512939) |
| S14 whole-path screen, Enter | No | $0.00 |
| S14 key `t` (tournament) | **Yes** | $0.047034 |
| S15 Blow it up, Patch, Nancy, PRD, key `Y` | **Yes** | $0.044775, $0.004885, $0.143228, $0.414518 |
| S15 press Enter on a quote over the limit | No | $0.00 |
| S16 one paid question, key `Y` | **Yes** | $0.00018 |
| S17a exit 8, S17b exit 6, S17d decline | No | $0.00 |
| S17c replay, first stage only | **Yes** | $0.125024 (Tournament, headless) |
| S17c with `--start-over --max-usd 25`, as far as it got (Tournament, Blow it up, part of Patch) | **Yes** | $0.186641 |
| S12 stop a paid reply with Ctrl+C | Held, not spent | the header showed `pending $0.077` for the calls already sent |

### 🧾 The full paid chain, measured

Mid-price roster (Haiku, Flash, Sol), cap $3, one run, in the room: Tournament, Blow it up, Patch, Negative Nancy, Write the PRD. "Quote" is what the screen said before the stage. "Actual" is the settled amount on Squad's own ledger.

| Stage | Quote: likely / at most | Actual | Live time |
|:--|:--|--:|--:|
| Tournament | $0.25 / $4.650728 | $0.047034 | 1 min 31 s |
| Blow it up | $0.08 / $1.95 | $0.044775 | 1 min 39 s |
| Patch the holes | $0.0019 / $0.36 | $0.004885 | 30 s |
| Negative Nancy | $0.40 / $2.903306 (uncapped $4.25) | $0.143228 | 4 min 45 s |
| Write the PRD | $0.55 / $2.760078 (uncapped $12.99) | $0.414518 | 5 min 34 s |
| **Total** | whole path at most **$21.712082** | **$0.654440** | **14 min** |

Read it like this:

1. The "at most" number is a ceiling, not a bill. The real bill was about 3 percent of it.
2. For Nancy and the PRD the "at most" equals the money left in the session, because the uncapped maximum is higher than the cap.
3. Pressing `t` reserves the whole session limit while the stage runs (the status line shows `pending $3.00 · remaining $0.00`). Only the real charge is billed.
4. Use the roster in S13 and nothing else. Costs for other rosters were not measured.

### 🆓 The full free chain, measured

| Stage | Live time |
|:--|:--|
| Tournament | 2 min 42 s (from the first key) |
| Blow it up | 2 min 10 s |
| Patch the holes | 1 min 59 s |
| Negative Nancy | 11 min 21 s |
| Write the PRD | 8 min 48 s |
| **Total** | **27 min**, cost $0.00 |

### 📏 Spend plan for a full filming day

| Item | Cost |
|:--|--:|
| S13 paid scan | $0.06 |
| S14 and S15 one full paid chain | $0.65 |
| S16 one paid question | $0.00 |
| S17c replay (first stage) | $0.13 |
| **One take of everything paid** | **about $0.84** |

Keep the cap at $3 so a stage that goes long cannot run away.

### 🎞️ Pre-record the slow stages

1. Run the whole chain once on the free profile before the shoot. That run takes 27 minutes.
2. For the shoot, film the first seconds of each slow stage live, then film `squad -r`. It opens on the finished chain menu (`Resumed: Step finished; choose the next step.`), which is the screen to cut to.
3. Do the same on the paid profile: one run, then `squad -r` for the finished screens.

---

## 7. 🧱 Shot order for filming

1. Reset (section 4). Free profile. Film S1 to S6.
2. In a second window run the whole free chain in the background (27 minutes). It gives you finished screens for S9 and S10.
3. Film S7 and S8 live.
4. Film S9 and S10 for 5 seconds per stage, then cut to the finished screens.
5. Film S11, S12, S18, S19, S20, then S21 for the free cuts.
6. Switch to the paid profile with the cap set. Film S13, S14, S15, S16, S17 last.

---

## 8. 📁 Where files go

| What | Where (macOS) |
|:--|:--|
| Key and roster | `~/Library/Application Support/squad/.env` (mode 600) |
| Sessions and logs | `~/Library/Application Support/squad/sessions/<id>/` (`log.md`, `squad.db`, `exports/`) |
| Chain results | **the current folder**: `plan-a-launch-for-a-1.md`, `...-blown-up.md`, `...-patched.md`, `...-nancy.md`, `...-prd.md` (a `-2` is added if the name is taken) |
| `/save` output | the current folder, for example `original-question-p-1.md` |
| `/export` output | `squad-export.md` in the current folder, or the name you type |
| Headless PRD | `~/Library/Application Support/squad/sessions/<id>/exports/<name>-prd.md` |

On Linux the data folder is `~/.local/share/squad`. Everything else is the same.

Long paths wrap in the result line (`Saved to /…/ plan-a-launch-for-a-1.md` with a stray space). A short work folder under `~` shows `Saved to ~/film/work/plan-a-launch-for-a-1.md`.

---

## 9. 🛠️ If a screen looks different

| What you see | Why | Fix |
|:--|:--|:--|
| `✗ Key rejected; OpenRouter refused this key.` | Bad or revoked key | Paste a good key. `squad doctor --online` re-checks it. |
| `Terminal too small: needs 80×24, has 70×20.` | Window below 80 by 24 | Resize |
| `You seem to know your way around. Switch to expert mode?` | Squad offers expert menus after a few sessions | Press `n` (or `d` to stop being asked) |
| `gemma ... ✗ request limit` | A free model is rate limited | Ignore it or press `r` to scan again |
| `New attempt · super could not answer. ultra is answering instead.` | A free model failed and Squad used another | Normal on free models. Keep filming. |
| `Request cannot start as configured` / `INVALID_COMMAND` | Two members typed for a Tournament | `Esc`, then Enter for the default group |
| `Cost preview cancelled. Your request is kept · Enter reviews it again` | You pressed Enter on a paid approval screen | Normal. Enter never approves above the limit. |
| `The result could not be saved: a file already exists at the destination.` | The export name is taken | `Ctrl+U`, type another name, Enter |
| Chain menu gone after reading a result | You pressed `q` in the reader | `squad -r` |
| `Planning stopped during Tournament [COST_EXCEEDED_APPROVAL]` (exit 8) | Headless paid stage without `--yes` | Add `--yes --max-usd <cap>` |
| `Planning stopped during ... [DAILY_MAX_REACHED]` (exit 6) | `--max-usd` smaller than the stages' worst cases added up | Raise the cap |
| `Planning stopped during Patch [MODE_INVALID_OUTPUT]` (exit 1) | A model answered in the wrong format | Start again with `--start-over`, or run the chain in the room |
