# 🎬 Squad 1.0.0 walkthrough filming guide

Everything here was run on a real release-candidate binary, not copied from docs.

| Fact | Value |
|:--|:--|
| Binary tested | `squad 0.9.0-beta.1 (commit 66a10e8c195b9845d3d5282dc2aabad26b784bef; built 2026-12-05T23:31:25Z; target x86_64-unknown-linux-gnu)` |
| Why it says 0.9.0-beta.1 | The branch has not had its version bumped yet (see "Doc/behaviour mismatches found") |
| Tested on | Linux x64, tmux, fresh config and data dirs, terminal 100x36 (also 80x24) |
| Tested | 2026-12-05 |
| Free models used | Super, Ultra, Nano (free roster), Ernie (free judge) |
| Paid models used | Haiku (`anthropic/claude-haiku-5.5`), Flash (`deepseek/deepseek-v4.1-flash`), Grok (`x-ai/grok-4.7`) |

Mac note: key names and screens are the same on macOS. The only tested OS was Linux. Anything about macOS (Focus, fonts) is setup advice, not tested behaviour. It is marked 🧰.

---

## 1. 🧭 One-screen overview

**What the video shows:** you type one question, several models answer, they vote, a champion wins, the plan gets attacked and patched, and a PRD (a build spec) is saved. Paid steps show the worst-case price and make you press an explicit key. Headless mode does the same chain without a screen.

| Cut | Length | Shots (see section 4 for each) |
|:--|:--|:--|
| ⚡ **Short** | about 90 s | S2 key and model picker (cut to the saved roster) → S4 three models answer → S6 tournament voting frame and champion (pre-recorded cut) → S11 paid approval screen → S13 headless exit 8 |
| 🎞️ **Medium** | about 5 min | S1 version → S2 setup → S3 free scan → S4 chat → S5 Ctrl+C cancel → S6 tournament (cut) → S7 read result → S8 Blow it up (cut) → S11 paid approval → S12 `[y/N]` and exit 6 → S13 exit 8 |
| 🎬 **Long** | 12 to 15 min | Everything: S1 to S17, with S8 to S10 cut hard (Nancy and PRD are slow on free models) |

**Rule of thumb:** film the free takes first. They cost $0.00. Film paid takes last.

**Real timings (free models, measured):**

| Step | Real time |
|:--|:--|
| Startup model check (first launch of a fresh data dir) | about 8 s |
| Setup key check | about 10 s |
| Setup free scan | 25 to 40 s |
| `@all` chat answer (3 free models) | 10 to 25 s |
| Tournament | 110 to 150 s |
| Blow it up | about 125 s |
| Patch the holes | about 65 s |
| Negative Nancy | 350 to 530 s |
| Write the PRD | about 25 min (it hit failover notices and retries) |
| Whole free chain, headless | under 15 min |

So you cannot film the PRD live without a time cut. Use the "Pre-record" shot list in section 4.

---

## 2. ✅ Setup checklist for the recording machine

| # | Item | Do this | Verified? |
|:--|:--|:--|:--|
| 1 | Fresh account | New macOS user (or new Linux user) with nothing from older Squad runs. No `~/.local/share/squad`, no `~/.config/squad` | advice |
| 2 | Install | Run the README install command (below). It installs the **latest published stable release**. | ✅ command runs |
| 3 | Check version | `squad --version` | ✅ |
| 4 | Terminal size | **100 columns by 36 rows** (all screens in this guide were captured at that size). The minimum is 80x24. | ✅ |
| 5 | Too-small check | At 70x20 the screen says `Terminal too small: needs 80×24, has 70×20. Resize to continue, or Ctrl+C to quit.` | ✅ |
| 6 | Font | 🧰 Any monospace font with the box and emoji glyphs. Use 18 pt or bigger so the status lines read on video. | advice |
| 7 | Theme | `squad theme list` shows 19 themes. Launch with one: `squad --theme dracula` (or `nord`, `dark`, `light`, `tokyo-night`). Tested: `--theme dracula` and `--theme nord` both start. | ✅ |
| 8 | Do Not Disturb | 🧰 macOS Focus: Do Not Disturb. Quit Slack, Mail, Messages. Hide the Dock and menu bar clock if you can. | advice |
| 9 | Key off camera | See below | ✅ |
| 10 | Work folder | `mkdir -p ~/film/work && cd ~/film/work` before every take. Saved results land in the **current folder** (see section 7). | ✅ |
| 11 | Set the money cap | `export SQUAD_DAILY_MAX_USD=2` before any paid take. | ✅ |

### 📦 The real install command

From the README (verified: the script is real, `--dry-run` works):

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
squad --version
```

To pin a release explicitly:

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash -s -- --version v1.0.0
```

⚠️ **On 2026-12-05 the first command installs v0.8.0** (checked with a real install into a scratch folder: `squad 0.8.0`). The v1.0.0 release does not exist yet. `--dry-run --version v1.0.0` prints a v1.0.0 download URL but that only shows the URL it would use, it does not prove the asset exists. **Before filming, run `squad --version` and confirm it says 1.0.0.** If it does not, do not film the install shot.

Dry run (safe, downloads nothing):

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh -o /tmp/install.sh && bash /tmp/install.sh --dry-run
```

Real output (2026-12-05):

```text
Latest published stable release: v0.8.0 (development README features may be newer).
[dry run] platform:  x86_64-unknown-linux-gnu
[dry run] release:   v0.8.0
```

### 🔑 Loading the key off camera

1. Open a **second terminal window** (not the one being recorded).
2. Copy the OpenRouter key to the clipboard from your password manager. Do not type it. Do not show the manager.
3. In the recorded window, run `squad setup`. The key field is masked.
4. Paste with the normal paste shortcut. The field shows only dots: `│ •••••••••••••••••••••••••••••… │`. I grepped every capture for the first 12 characters of the key and found none.
5. Press Enter. After setup, the only on-screen path is the file name: `/home/you/.config/squad/.env` (mode 600).

If you want zero risk, press Enter and cut the video for the 10 seconds of the key check.

---

## 3. 🔁 Reset and retake steps

Use **one throwaway profile folder per take**. Set these once per terminal window:

```bash
export FILM=$HOME/film
export XDG_CONFIG_HOME=$FILM/cfg XDG_DATA_HOME=$FILM/data XDG_CACHE_HOME=$FILM/cache
mkdir -p $FILM/work && cd $FILM/work
```

(On Linux this changes where config and data go. On macOS the data folder is `~/Library/Application Support/squad` unless you pass `--data-dir`. Pass `--data-dir $FILM/data` on every command if you want the same behaviour on both.)

| I want to... | Run |
|:--|:--|
| 🔄 Retake with the key kept, everything else brand new | `rm -rf $FILM/data $FILM/cache $FILM/work/*.md && mkdir -p $FILM/work` |
| 🧼 Retake from the very first setup screen | `rm -rf $FILM/cfg $FILM/data $FILM/cache $FILM/work/*.md` |
| ⏪ Keep a good run and re-film only the end | `squad -r` (resumes the newest session straight onto the chain menu) |
| 📁 Keep a finished take as a prop | `cp -r $FILM/data $FILM/data-takeN` before you reset |

⚠️ **Never delete the `.md` files in the work folder in the middle of a run.** The chain reads them. I deleted one and got: `Missing saved plan. Restore plan-a-launch-for-a-1.md and retry`. If it happens, `/save` writes a fresh copy, but the chain buttons are gone and you need a new take.

⚠️ After a reset, the **first launch runs the 8 second startup model check again**. Wait for the menu before typing. If you type early, the `?` in a question opens help (see section 8).

---

## 4. 🎥 Shots

Every shot has: **Keys**, **You will see**, **Say**, **Time**, **If it goes wrong**.
All text in "You will see" was copied from the binary. Lines are trimmed on the right to fit.

### S1. 🏷️ Version and help (10 s)

**Keys**
```bash
squad --version
squad --help
```
**You will see**
```text
squad 0.9.0-beta.1 (commit 66a10e8c195b9845d3d5282dc2aabad26b784bef; built 2026-12-05T23:31:25Z; target x86_64-unknown-linux-gnu)
```
(After the version bump this will say 1.0.0. If it still says beta, do not film this shot.)
`squad --help` lists: `completions man modes run theme setup mcp ping send export catalog models sessions doctor help`.

**Say:** "Squad is one small program. These are all the commands."
**If wrong:** `command not found` → `export PATH="$HOME/.local/bin:$PATH"`.

---

### S2. 🔑 Guided setup, key screen (20 s)

**Keys**
```bash
squad setup
```
Paste the key, then press Enter. (A bare `squad` with no key also opens this same screen. Verified.)

**You will see**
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
│ /home/you/.config/squad/.env                                                                     │
│ Alt+o Open key page · Enter Check key · Esc Quit setup options · F1 Help                         │
```
**Say:** "Squad needs one OpenRouter key. Free models still need a key, but they cost nothing."
**Time:** 10 s to check the key.
**If wrong:** `✗ Key rejected; OpenRouter refused this key.` (a made-up key gives exactly this) → paste a good key. Then the row in section 8.

---

### S3. 🧪 Free scan and model picker (45 s)

**Keys** (after the key is accepted)
1. Press `Enter` on **Free scan: $0.00**. (`f` does the same.)
2. Wait for the scan (25 to 40 s).
3. Press `Enter` on the picker to save and open the room. Free models super, ultra and nano are already ticked.

**You will see, scan choice**
```text
┌ Squad setup · 2 of 3 · Scan models before choosing ───────────────────────────────────┐
│ Squad asks each model for a short reply, so you only choose ones that work.│
│ > Free scan: $0.00 (Enter/f Check free models) (recommended; no charge)│
│ a  Optional paid scan (billed)│
│ Exact scan maximum: $0.512939. Includes each separately quoted ping and up to two ballot checks│
│ No paid model is called unless you choose a.│
```
**You will see, scanning**
```text
│ Asking each model for a one-word reply…  6 of 11 · 24.3s│
│   [ ] super          FREE ✓ resolved│
│   [ ] gemma          FREE ✗ request limit│
│   [ ] particle            · waiting for an answer│
```
**You will see, picker**
```text
┌ Choose models · 3 proven · ↑/↓ Move · e Expert · f All free · F1 Help ───────────────┐
│ FREE  no cost; limited and not always reliable│
│ > [x] super          FREE ✓ proven           reads images and video│
│   [x] ultra          FREE ✓ proven           large open model│
│   [x] nano           FREE ✓ proven           small open model│
│   [ ] ernie          FREE ✓ ready            general chat and reasoning│
│ PAID  need credits on your OpenRouter account│
│   [ ] claude         PAID ○ not checked      Paid models were not checked, so nothing is known…│
│ 3 ticked. You can tick up to 12. Enter saves (recommended).│
│ ernie will judge debates; it is not in the room (FREE)…│
│ Space Tick · Enter Save and open · r Retry scan · Esc Back · q Back · ? Help│
```
The saved file (`~/.config/squad/.env`) then holds, with the key hidden:
```text
SQUAD_MODEL_SUPER=nvidia/nemotron-3.5-super-vl:free
SQUAD_MODEL_ULTRA=nvidia/nemotron-3-ultra-550b-a55b:free
SQUAD_MODEL_NANO=nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free
SQUAD_JUDGE_MODEL=baidu/ernie-5.5-flash-preview:free
SQUAD_JUDGE_FALLBACKS=super,ultra,nano
```

**Say:** "Squad checks which models answer right now, then I pick my team. Free ones are pre-ticked."
**Time:** 45 s.
**If wrong:** a free model showing `✗ request limit` is normal (provider rate limit, `gemma` did it). Ignore it or press `r` to retry. Never film with fewer than 3 ticked.

---

### S4. 💬 The room: several models answer (40 s)

**Keys** (from the room after setup, or from the start menu press `c` for Just chat)
```text
c
@all In one sentence: what is the best first thing to automate in a small business?
Enter
```
**You will see, before typing**
```text
super · FREE         ╭ Start here ──────────────────────────────────────────────────────────────╮
ready                │ Key and members saved to: .env · Only you can read it│
ultra · FREE         │ Ask everyone: @all <question>│
nano · FREE          │ Run a contest: type $ to see 19 modes│
                     │ TIP: @super @ultra $debate tabs or spaces @judge│
```
**You will see, answered**
```text
super · FREE            business?
ready
927 tok · $0.00       nano · complete
ultra · FREE              Models: nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free · tier:
ready                   The best first thing to automate in a small business is its invoicing and
831 tok · $0.00         payment processing system.
nano · FREE
872 tok · $0.00       super · complete
                        Models: nvidia/nemotron-3.5-super-vl:free · tier: unknown · Cross-check:
                      ultra · complete
Cost unknown · Esc dismiss · F7: reserves and pending calls · F7 details · Esc close
```
Each model card on the left shows `$0.00`. (The footer says `Cost unknown`; that is a cosmetic quirk on free calls. See mismatches. Do not zoom on the footer.)

**Say:** "I asked three models at once. Each answers on its own."
**Time:** 10 to 25 s for the answers.
**If wrong:** nothing happens for 30 s+ → free model busy; take again. Section 8.

---

### S5. ✋ Cancel mid-stream, room stays open (25 s)

**Keys**
```text
@all Write a 600 word essay on why small businesses should automate invoicing.
Enter
(wait 4 s while the text streams)
Ctrl+C
```
**You will see, streaming**
```text
Free models: no charge · 3 replies in progress
ultra · streaming
    The Silent Killer of Small Business Cash Flow: Why Invoicing Automation Is
    ...
  nano: this attempt 0:03 / 5 min · ▶ Wait · /stop cancels
INPUT · Ctrl+F search · F6 focus · F1 help · Ctrl+C stop · Ctrl+P commands
```
**You will see, after Ctrl+C**
```text
 ultra · incomplete · cancelled
   ...Manual invoicing is a silent killer of momentum, profitability, and professional credibility. Autom
   Output stopped: cancelled before it finished.
 super · incomplete · cancelled
   Work cancelled before output. send again: Up recalls it
Work cancelled. Cost unknown: started calls may remain billable. · +1 notices · F7 · Esc close
INPUT · Ctrl+F search · F6 focus · F1 help · Ctrl+C quit · Ctrl+P commands
```
The room is still open and the half-written text is kept. The footer changes from `Ctrl+C stop` to `Ctrl+C quit`.

⚠️ **About `q`:** in the chat box `q` is just a letter. Typing `q` while streaming puts a `q` in the input line. `q` only quits on menus (the start menu says `q/Ctrl+C quit`). So film **Ctrl+C**, not `q`.

**Then show quit and resume (20 s):**
```text
Ctrl+C          (idle: leaves)
```
```text
Resume this session: squad -r 01a2488e · start a new session: squad.
```
```bash
squad -r
```
```text
 SQUAD / In one sentence: what is the · Resumed: 12 messages · FREE: Super, Ultra, Nano
```
(After a finished chain, `squad -r` shows `Resumed: Step finished; choose the next step.` and the chain menu.)

**Say:** "Ctrl+C stops the models but keeps my room. Press it again when idle to leave. squad dash r brings it back."
**If wrong:** the footer says `Ctrl+C stop` while models work and `Ctrl+C quit` when idle. Press it once to stop, check the footer, and only press again to leave.

---

### S6. 🏆 Build a plan: the tournament (free, 2.5 min live, 25 s cut)

**Keys** (fresh data dir; wait for the menu first)
```text
p                  (Build a plan)
a                  (Tournament)
Plan a launch for a small neighborhood coffee subscription: what are the five steps in the first 30 days?
Enter              (question)
Enter              (first 4 available = all 3 free models)
Enter              (Run, on the free preflight)
```
**You will see, start menu**
```text
╭ Start here · Ctrl+G: expert/guided ──────────────────────────────────────────────────────────────╮
│ What are you here to do?│
│ > 1. [p] Build a plan (recommended)│
│   2. [b] Break something│
│   3. [c] Just chat│
│     Compete for the best plan; find risks, fix them, save the PRD│
│     Cost: free with free models.│
│ ↑/↓ Enter · Esc chat · q/Ctrl+C quit · F1/? help · $/@ normal prompt│
```
**You will see, mode list:** `1. [a] Tournament (recommended)`, `Forge`, `Debate`, `Decide`, `Forecast`, `[f] Write the PRD (build spec)`, `Negotiate`, `Rank`, `Survey`, `[l] Census`.

**You will see, who takes part**
```text
│ Who takes part in Tournament? · free│
│ > Enter: first 4 available (recommended) · type all, numbers or names│
│ Available: [1] Super · [2] Ultra · [3] Nano│
```
**You will see, free preflight**
```text
┌ Preflight ───────────────────────────────────────────────────────────────────────────────────────┐
│ Cost           Full ceiling $0.000000 · 11 calls · Free (provider request limits apply)│
│ Members        super vs ultra vs nano│
│ Breakdown      Participants judging · 5 answer calls · 6 voting calls ·│
│ Mode           tournament│
│ ▶ [Enter/Y: Run (recommended)] · N Cancel · Esc Back│
```
**You will see, peer voting (the best frame to film)**
```text
 Now: voting · 0 of 3 ballots in
   Feedback from @super · Round 1
     @ultra · blind entry B · 8/10
     Highly detailed day-by-day plan with concrete tools, thresholds, unit economics...
     @nano · blind entry A · 6/10
     Clear five-step outline but lacks timelines, metrics, and concrete specifics...
 Now: voting · 1 of 3 ballots resolved
 Voting: 2 of 3 in · this vote 0:02 / 120 s · /stop cancels
```
Later frames: `Now: writing entries · 3 of 3 in`, `Now: revising · 1 of 2 in`, `Now: voting ... Round 2`.
**You will see, champion**
```text
🏆 Congratulations! Ultra is your champion. · Now what?
ultra won the tournament after 2 elimination rounds. Champion's final answer: recorded source text
Choose Read the result to review the result and supporting evidence.
Saved to ~/plan-a-launch-for-a-1.md
[Tournament] → Blow it up → Patch → Negative Nancy → PRD
> [b] 💣 Blow it up (recommended) · free
  [v] ▤  Read the result · free
  [n] !  Negative Nancy · free
  [q] →  Back to the room · free
```
**Say:** "Three models each write a plan. Then they score each other's plans without knowing who wrote them. The best one wins."
**Time:** 110 to 150 s live. Cut to the voting frame and the trophy.
**If wrong:** if you typed during the startup check and help opened, press `Esc` and wait. Section 8.

---

### S7. 📖 Read the result (15 s)

**Keys**
```text
v          (Read the result)
Esc        (back to the chain menu)
```
Use **Esc** to go back to the chain menu. **`q` goes to the room and the chain menu is gone** (verified; I lost it, then had to rerun). The reader footer says `Esc: menu · Enter/q: room`.

**You will see**
```text
plan-a-launch-for-a-1.md · ~/plan-a-launch-for-a-1.md
     Tournament: "Plan a launch for a small neighborhood coffee subscription: what are the five
     steps in the first 30 days?"
     ultra won the tournament after 2 elimination rounds.
     Champion: ultra · trophies 1
     Participants judging: 3 valid ballots. Each entry received 2 scores; voters never score
     themselves. Scores use "median".
     Final: ultra 8.5/10 over super 8.0/10 · participants judging.
     Final placements
     1. ultra
     2. super
     3. nano
Result · 4%
PgUp/Dn Home/End · d: technical details · Esc: menu · Enter/q: room · F1
```
**Say:** "Here is the full result, with the scores and the winner."
**Time:** 15 s. **If wrong:** if the chain menu is gone, use `squad -r` (it comes back).

---

### S8. 💣 Blow it up, 🩹 Patch, 😠 Negative Nancy (free)

From the chain menu press `b`, then `Y` on each quote screen.

**You will see, quote (free)**
```text
┌ Review the free follow-up quote ─────────────────────────────────────────────────────────────────┐
│ Likely $0.00; at most $0.00; session remaining $150.00.│
│ For: Attack the plan│
│ Using: Ultra's final plan; word count: 560│
│ Free with free models. Session remaining: $150.00.│
│ > [Y] Run this step · free (recommended)│
│   [q] Back to my result · free│
│ ↑/↓ Choose · Enter Use selected · Y Run · Esc/q Back · F1 Help│
```
| Step | Keys | Real time | Result text |
|:--|:--|:--|:--|
| Blow it up | `b` then `Y` | about 125 s | `Blow it up tested the plan · Now what?` / `10 retained consolidated findings: 4 Unruled, kept · 5 survived · 1 weakened; the worst is high / likely` / `Saved to ~/plan-a-launch-for-a-1-blown-up.md` |
| Patch the holes | `p` then `Y` | about 65 s | `Champion patched the plan · Now what?` / `Saved to ~/plan-a-launch-for-a-1-patched.md` |
| Negative Nancy | `n` then `Y` | 350 to 530 s | `Negative Nancy revised and reviewed the plan · Now what?` / `23 surviving findings, 18 fixed in the plan chain.` / `Saved to ~/plan-a-launch-for-a-1-nancy.md` |

During Nancy the status line reads `Reasons this will fail` / `attacking · step 5`.

The Patch quote adds one line: `Using: Ultra's final plan; word count: 560, 10 surviving findings, 0 fixed`.

**Say:** "Now every model attacks the winning plan. Then the plan gets patched. Then I run the nastiest critic."
**Time:** film the first 5 s of each, then cut. Nancy is 6 to 9 minutes.
**If wrong:** `Missing saved plan` (you deleted the `.md`). Section 8.

---

### S9. 📝 Write the PRD (free: pre-record)

From the chain menu press `w` then `Y`. The quote reads `For: Write PRD` / `Using: the revised plan; word count: 1334, 23 surviving findings, 18 fixed`.

Status lines you will see: `BASS ACKWARDS` / `building trees` / `defining done` / `revising`, and notices like `New attempt · judge could not answer. ultra is answering instead.`

Real time: **about 25 minutes** on free models. **Do not film this live.** Run it once before the shoot, then show the finished screen:

```text
PRD saved: ~/plan-a-launch-for-a-1-prd.md · Now what?
A PRD for “Neighborhood Coffee Subscription 30-Day Launch PRD” with 2 milestones and 4
definition-of-done items. PRD structure checks passed: 4/4. judge, nano, super had excluded replies;
see participation details. Choose Read the PRD to review structure checks.
Tournament → Blow it up → Patch → Negative Nancy → [PRD]
> [v] ▤  Read the PRD · free
```
Press `v` to read it. **Say:** "The last step turns everything into a build spec. It is saved as a normal markdown file."

**Pre-record trick:** finish the chain once, then film `squad -r`. It opens on this exact screen with `Resumed: Step finished; choose the next step.` (verified).

---

### S10. 💾 Saved documents and export (30 s)

**Keys, in the room**
```text
/save
```
```text
Saved Bass ackwards prd result (2097 lines) → ~/original-question-p-1.md
```
**Keys, in a plain terminal** (no model calls, free)
```bash
squad sessions
squad -r export room > transcript.md
head -20 transcript.md
```
**You will see**
```text
2026-12-05 17:44  5 messages  @all $tournament Plan a coffee subscription launch
Resume the latest with: squad -r. Use squad sessions --json for selection identifiers. A bare squad starts a new session.
```
`export room` writes a Markdown transcript (4733 lines for the full free chain) starting `# Squad transcript`.

`squad export --help` lists: `room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd` .

⚠️ Do not pipe `export room` into `head`. It exits 101 on the closed pipe (see mismatches). Redirect to a file first, as above.
⚠️ Typing `/export tournament` in the room did not work for me (see Troubleshooting). Use `/save` or the CLI export.

**Say:** "Everything is a plain file. Export the whole conversation with one command."

---

### S11. 💰 Paid approval screens (no spend until you press the key)

First set the roster to paid (see S3 and press `a` for the paid scan), or reuse a paid profile. Set the cap **before** you start:

```bash
SQUAD_DAILY_MAX_USD=2 squad
```
Then `p`, `a`, the question, `Enter`, `Enter` (default participants).

**You will see, the whole-path approval screen**
```text
┌ Whole guided path · before paid work ────────────────────────────────────────────────────────────┐
│ Tournament: Likely $0.18; at most $7.801952│
│ Peer voting · 5 answer calls · 6 voting calls · judge fallback (6 reserved calls)│
│ Members: haiku, flash, grok│
│ Session remaining $1.999083 · full path at most $22.521064.│
│ Whole path worst case $22.521064 exceeds available session funds $1.999083; quote stages│
│ separately.│
│ Explicit paid approval required: Enter goes back; 3/t/T approves this plan.│
│   1/f Free models · $0.00; keep the brief│
│   2/c Choose cheaper paid models; keep the brief│
│   3/t/T Keep chosen models · Run stage by stage│
│ > 4/q Cancel · keep the brief (recommended)│
│ Planned full-attempt bounds: upper limits, not charges.│
│ tournament: first-pass bound $1.09; all attempts $7.801952│
│ 1/2 Choose models · Enter Back · 3/t/T Run · Esc/q Cancel · F1 Help│
```
**Press `Enter` on camera.** It does not approve. It says `Cost preview cancelled. Your request is kept · Enter reviews it again` and spends nothing (ledger stayed $0.00).

**Approve with `t`** (this is the explicit key). The tournament then ran about 90 s.

**You will see, a later stage under a low limit**
Start with `SQUAD_DAILY_MAX_USD=2 SQUAD_DEBATE_CONFIRM_USD=0.05 squad -r`, then press `n` on the chain menu:
```text
┌ Review the paid follow-up quote ─────────────────────────────────────────────────────────────────┐
│ Likely $0.31; at most $1.804471; session remaining $1.804471.│
│ For: Run Negative Nancy│
│ Using: the patched plan; word count: 1115│
│ Uncapped maximum $3.27.│
│ Session remaining sets a hard remaining-budget cap of $1.80.│
│ Calls stop at the cap; saved result may be partial; limit is unchanged.│
│ Approval needs Y: above your $0.05 confirmation limit.│
│   [Y] Run this step · at most $1.804471│
│ > [q] Back to the result · free (recommended)│
│ ↑/↓ Choose · Enter Back · Y Run · Esc/q Back · F1 Help│
```
**Press `Enter`.** It goes back. Nothing is spent. **Press `Y` to approve** (I did not, to save money).

**With the default $2 limit** a cheaper stage shows the easy version, and Enter runs it:
```text
┌ Review the paid follow-up quote ─────────────────────────────────────────────────────────────────┐
│ Likely $0.06; at most $1.47; session remaining $1.94.│
│ For: Attack the plan│
│ > [Y] Run this step · Enter starts paid work · at most $1.47 (recommended)│
│   [q] Back to my result · free│
```
This is correct behaviour: Enter only works when the worst-case is under your limit. **Contest stages (Blow it up, Patch, Nancy) use `SQUAD_DEBATE_CONFIRM_USD`.** Plain `@haiku ...` questions use `SQUAD_CONFIRM_USD`. To film the "must press Y" screen, set `SQUAD_DEBATE_CONFIRM_USD=0.05`.

**Say:** "Before any paid step, Squad shows the worst-case price. If it is over my limit, Enter does nothing. I have to press Y on purpose."
**If wrong:** tournament starts straight away when you did not want it → you pressed `t`. Press `Ctrl+C` immediately (see S12).

---

### S12. 🛑 Cancel a paid run, room stays open (20 s)

While a paid tournament streams, press `Ctrl+C`.

**You will see**
```text
tournament · Stopped · Now what?
No result produced · retry, change models or leave
The contest ended before all work finished.
> [r] ↻  Retry with Haiku, Flash, Sol · priced when you start
  [m] ⚙  Change models
  [i] ▤  Edit the plan or question
  [q] →  Back to the room · free
```
`squad doctor` then showed `reserved $0.15` still held for the calls that were already sent. That is normal: sent work can keep a possible charge until it settles.

**Say:** "I can stop paid work at any time. Squad keeps the room and tells me what is still held."

---

### S13. 🤖 Headless `squad run plan` (60 s)

Needs a paid roster for the paid cases, and a **non-terminal** stdin (add `< /dev/null` so it cannot prompt).

**13a. Free plan, no flags needed** (free stages need neither flag)
```bash
squad run plan 'Plan a coffee subscription launch'
```
```text
Planning: tournament. Resume (recommended): squad -r run plan. Start over: squad run plan --start-over '<goal>'.
Tournament: worst case $0.000000; required budget $0.000000.
Planning: attack. ...
Blow it up: worst case $0.000000; required budget $0.000000.
...
PRD: worst case $0.000000; required budget $0.000000.
Completed.
Saved PRD: /home/you/.local/share/squad/sessions/01a24898-.../exports/coffee-subscription-launch-prd-...-prd.md
Usage: 72 calls; known cost $0.000000; unknown/not-final calls: 0.
```
Exit 0. About 13 minutes. Cut it.

**13b. Missing consent → exit 8** (paid roster, nothing spent)
```bash
SQUAD_DAILY_MAX_USD=2 squad run plan --start-over 'Plan a coffee subscription launch' < /dev/null; echo "exit=$?"
```
```text
Planning: tournament. Resume (recommended): squad -r run plan. Start over: squad run plan --start-over '<goal>'.
Participants: haiku, flash, sol
Tournament: worst case $10.789034; required budget $10.789034.
Planning stopped during Tournament [COST_EXCEEDED_APPROVAL]. Confirmation required: stage worst case $10.789034. No work started. [1] Review and replay with a bounded cap: squad run plan ... --yes --max-usd 10.789034;
exit=8
```
**13c. Cap too low → exit 6**
```bash
SQUAD_DAILY_MAX_USD=2 squad run plan --start-over 'Plan a coffee subscription launch' --yes --max-usd 0.01 < /dev/null; echo "exit=$?"
```
```text
Planning stopped during Tournament [DAILY_MAX_REACHED]. Stage worst case $10.789034 exceeds the remaining --max-usd allowance. No work started. Review the saved plan with squad --resume, or stop.
exit=6
```
**13d. In a terminal, you get `[y/N]` and Enter declines**
```bash
squad run plan --start-over 'Plan a coffee subscription launch'
```
```text
Stage worst case: $10.789034 (Tournament)
Confirm plan? [y/N]
```
Press Enter:
```text
Planning stopped during Tournament [WORK_CANCELLED]. Paid stage declined. No work started. [1] Stop (default);
```
(The shell showed exit 130 for the declined prompt.)

**13e. A real approved paid chat call** (cheap, measured)
```bash
SQUAD_DAILY_MAX_USD=2 squad send '@haiku @flash In one short sentence, why is a subscription good for a coffee shop?' --yes < /dev/null
```
```text
Question maximum: $0.013776 USD. Review 67a972d3-... (run 01a248b3-..., expires 2026-12-06 00:24:34 UTC).
Accepted.
Models: anthropic/claude-haiku-5.5 · tier: unknown · Cross-check: unknown (
haiku: A subscription gives a coffee shop predictable recurring revenue and
...
flash: Recurring subscription revenue gives a coffee shop predictable cash flow
Usage: 2 calls; known cost $0.00018; unknown-cost calls: 0
Completed.
```
**Say:** "In scripts there is no prompt. No consent flag means exit 8. A cap that is too small means exit 6. Nothing is spent either way."

⚠️ Do **not** use `--yes --max-usd 10.8` with Sol in the roster. It will spend up to that cap.

---

### S14. 🩺 Doctor and catalog (30 s)

```bash
squad doctor
squad doctor --online
squad catalog
squad models
```
**You will see (doctor, with a key and free roster)**
```text
Configuration: PASS - selected defaults and process environment; process environment overrides file values; parsing and references validated
Credential presence: PASS - present (value hidden)
Data directory: PASS - writable
Terminal capabilities: PASS - ...
Database version: PASS - schema 28; SQLite 3.54.1
OpenRouter reachability: PASS
OpenRouter key validity: PASS
Overall: PASS
```
(`--online` adds the last two PASS lines.) `squad doctor` with no key prints `Configuration: FAIL - No OpenRouter key is configured.` and `Overall: FAIL`.

`squad catalog` prints:
```text
Loading model catalog
Downloaded the latest model list and descriptions.
3 proven models listed
nvidia/nemotron-3.5-super-vl:free  FREE [proven]
  reads images and video
```
`squad models` prints `MODEL READINESS (7-day contest check)` with `readiness=ready` per member.

**Say:** "Doctor checks my setup. Catalog shows which free models are proven."

---

### S15. 🎨 Theme (10 s)

```bash
squad theme list
squad --theme dracula
```
`theme list` prints 19 names: `dark light mono dracula gruvbox-dark gruvbox-light nord solarized-dark solarized-light tokyo-night rose-pine everforest-dark kanagawa github-dark github-light catppuccin-mocha catppuccin-latte one-dark monokai` and a hint `Create a theme: squad theme new my-theme --from dracula`.

---

### S16. 📚 Modes list (10 s, offline)

```bash
squad modes
```
Prints the mode ids (no key needed): `forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank debate tournament grill census crosscheck survey probe`.

---

### S17. 🔚 Outro (10 s)

Show the PRD file in the work folder. **Say:** "That is Squad. One question, many models, a plan that survived attack."

---

## 5. 💸 Money

**Spend nothing first.** Film every free take (S1 to S10, S13a, S14 to S16) before touching a paid shot.

| Shot | Spends money? | Measured | Cap to set |
|:--|:--|:--|:--|
| S1 to S10 (free roster) | No | **$0.00** (ledger said `$0.00` after the whole chain) | none needed |
| S3 with `a` (paid scan) | **Yes**, starts at once | Ceiling shown **$0.512939**. Actual **$0.07** (ledger) for 22 models | cap 2 |
| S11 whole-path screen, press Enter | No | $0.00 | n/a |
| S11 paid tournament, approve with `t` (haiku, flash, grok) | **Yes** | about **$0.06**, took about 90 s. Quote said `Likely $0.18; at most $7.801952` | `SQUAD_DAILY_MAX_USD=2` |
| S11 paid Blow it up (Y or Enter under $2 limit) | **Yes** | about **$0.13**, about 230 s. Quote said `Likely $0.06; at most $1.47` | same |
| S11 paid Patch | **Yes** | about **$0.01**, about 25 s. Quote said `Likely $0.0019; at most $0.27` | same |
| S11 Negative Nancy approval screen | No (I stopped at the screen) | Quote: `Likely $0.31; at most $1.804471` | same |
| S11 Write the PRD (paid) | **Not run** | not measured | same |
| S12 cancel a paid run | Held, not spent | `reserved $0.15` after the cancel | same |
| S13b, S13c, S13d | No | $0.00 | n/a |
| S13e one `squad send` to two paid models | **Yes** | **$0.00018** | cap 2 |

**My total paid spend: about $0.27 settled** (scan $0.07 + chain stages $0.20 + chat $0.00018) **plus a $0.15 reservation** that was never charged. Well inside the $3 limit I was given. A full paid chain on the cheap trio should land around $0.7 to $1 (estimate, not measured, since I stopped before Nancy and the PRD).

**Cap to set before any paid recording:** `export SQUAD_DAILY_MAX_USD=2`. The cap is per session ledger. A new session gets a new ledger.

⚠️ **The cap does not stop approval.** With `SQUAD_DAILY_MAX_USD=3` and a stage whose "at most" was $10.80, pressing `t` still started the run and reserved the **entire** remaining $3.00 (`pending $3.00 · remaining $0.00`). It would stop at the cap, not before it. So the cap is your real ceiling. Keep it small and pick cheap models.

⚠️ The default Mid paid preset on this account was **Haiku + Flash + Sol** (`openai/gpt-6.1-sol`). If you do not want an OpenAI model on camera, edit `.env`: delete `SQUAD_MODEL_SOL`, add `SQUAD_MODEL_GROK=x-ai/grok-4.7`, and set `SQUAD_JUDGE_FALLBACKS=haiku,flash,grok`. (If you delete a member but leave it in `SQUAD_JUDGE_FALLBACKS`, Squad refuses to start. See Troubleshooting.)

---

## 6. 🧱 Shot order for filming

1. Reset (section 3). Free profile. Film S1 to S5.
2. Run the whole free chain once in a second window, in the background, to have S8 to S10 ready to cut in.
3. Film S6 and S7 live.
4. Film S8 for 5 s per step, then cut.
5. Film S10, S13a (cut), S14 to S16.
6. Switch to the paid profile with the cap set. Film S11, S12, S13b to S13e.

---

## 7. 📁 Where files go

| What | Where (tested on Linux) |
|:--|:--|
| Key and roster | `~/.config/squad/.env` (mode 600; `$XDG_CONFIG_HOME/squad/.env` if you set it) |
| Sessions and logs | `~/.local/share/squad/sessions/<id>/` (`log.md`, `squad.db`, `exports/`) |
| Chain results | **the current folder**: `plan-a-launch-for-a-1.md`, `...-blown-up.md`, `...-patched.md`, `...-nancy.md`, `...-prd.md` |
| `/save` output | the current folder, for example `original-question-p-1.md` |
| Headless PRD | `<data dir>/sessions/<id>/exports/<name>-prd-<id>-prd.md` |

The result line showed `Saved to /home/shoemoney/.t3/scratch/ 2026-12-05-.../plan-a-launch-for-a-1.md` with a stray space when the path was long. In a short work folder it reads `Saved to ~/plan-a-launch-for-a-1.md`. Film from a short path.

---

## 8. 🛠️ Troubleshooting (errors I really hit)

| What you see | Why | Fix |
|:--|:--|:--|
| `✗ Key rejected; OpenRouter refused this key.` then `CONFIG_INVALID` | Bad or revoked key | Paste a good key. `squad doctor --online` re-checks it. |
| `No OpenRouter key is configured. OPENROUTER_API_KEY is required. Run squad setup` (exit 3) | No key in the profile | `squad setup` |
| Help panel opens on its own: `Squad · Opening your room` over `Help · Esc / q / ? / F1 close` | You typed while the startup check ran (8 s on a fresh profile). A `?` in your question opens help. | Press `Esc`, wait for `What are you here to do?`, then type. |
| `Missing saved plan. Restore plan-a-launch-for-a-1.md and retry` | The result `.md` was deleted | `/save` restores a copy, but start a new take. Never `rm` the `.md` mid-run. |
| `Request cannot start as configured` / `The command is not supported here` / `details: INVALID_COMMAND` | A participant list like `1 2`, `1,2` or `haiku flash` at the "Who takes part" prompt, or typing it after a cancelled preview | Press `Esc`. Use plain `Enter` for the default group, or `a` / `m` on the approval screen. See mismatches. |
| `SQUAD_JUDGE_FALLBACKS must refer to distinct configured members.` (exit 3) | You removed a model from `.env` but it is still listed in `SQUAD_JUDGE_FALLBACKS` | Edit that line to name only members that exist. |
| `The configuration contains an invalid setting.` / `CONFIG_INVALID` on `squad -r run plan` of a finished plan | See mismatches | Use `squad -r export room`, or start a new plan with `--start-over`. |
| `Planning stopped during Tournament [COST_EXCEEDED_APPROVAL]` (exit 8) | Paid stage, no `--yes` | Add `--yes --max-usd <cap>` |
| `Planning stopped during Tournament [DAILY_MAX_REACHED]` (exit 6) | `--max-usd` smaller than the stage worst case | Raise the cap, or pick cheaper models |
| `Previous outcome unknown. The saved ledger shows $0.000000 held for the possible charge.` (exit 8 on resume) | You killed a headless plan while a call was in flight | `squad run plan --start-over '<goal>'`, or inspect with `squad -r export room --json` |
| `Terminal too small: needs 80×24, has 70×20.` | Window below 80x24 | Resize |
| `gemma ... ✗ request limit` / `OpenRouter says this model is busy (rate limited)` | Free model rate-limited | Ignore it, press `r` to retry |
| `New attempt · super could not answer. ultra is answering instead.` | Free model failed, Squad used another | Normal on free models. Keep filming. |
| Chain menu gone after reading a result | You pressed `q` in the reader | Use `Esc`. To recover: `squad -r` |
| `Cost preview cancelled. Your request is kept · Enter reviews it again` | You pressed Enter on a paid approval screen | Normal. Enter never approves above the limit. |
| `squad export room ... | head` exits 101 | Closed pipe | Redirect to a file first |
| Paid scan started without a second prompt | Pressing `a` on the scan screen starts it. The ceiling was on the screen before. | Only press `a` when you mean it. |

---

## 9. ⚠️ Doc/behaviour mismatches found

Each has an exact repro. Product code was not changed.

| # | Docs say | I saw | Repro |
|:--|:--|:--|:--|
| 1 | CHANGELOG has a `1.0.0 - 2026-12-05` section | Binary and README badge still say `0.9.0-beta.1`. `docs/install.md` still says "this 0.9.0-beta.1 development branch" | `squad --version` → `squad 0.9.0-beta.1 (commit 66a10e8c1...` |
| 2 | README install command installs the stable release | Installs **v0.8.0** today. No v1.0.0 asset exists. `--dry-run --version v1.0.0` prints a v1.0.0 URL anyway | `curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh -o i.sh && bash i.sh --dry-run` → `release: v0.8.0` |
| 3 | `docs/notes/filming-guide-1.0.md` is the existing guide (851 lines) | That path does not exist at HEAD `66a10e8c1` (no `docs/notes/` folder, no history for it) | `git log --all -- docs/notes/filming-guide-1.0.md` is empty |
| 4 | "A completed plan can export its PRD without new provider calls" (`docs/cli.md`, `squad run plan`) and "Use `squad -r run plan` in the same data directory to resume" | After a finished headless plan, `squad -r run plan`, `squad run plan`, `squad -r run plan --json` and `--no-ping` all exit **3** with `The configuration contains an invalid setting.` (`CONFIG_INVALID`), while `squad doctor` says `Overall: PASS` | Free profile: `squad run plan 'Plan a coffee subscription launch'` (exit 0), then `squad -r run plan < /dev/null; echo $?` → 3 |
| 5 | "Export without starting model calls" | `squad -r export room \| head -12` exits **101** (broken pipe) | `squad -r export room 2>&1 \| head -12; echo ${PIPESTATUS[0]}` → 101. Writing to a file exits 0. |
| 6 | Who-takes-part prompt: "type all, numbers or names" | `1 2`, `1,2`, `haiku flash` and `@haiku @flash` (two members, Tournament) all end in `Request cannot start as configured ... INVALID_COMMAND`. I did not prove whether the cause is the two-member count or the syntax. | Paid profile, `p`, `a`, question, `Enter`, then type `1 2`, `Enter` |
| 7 | README: "Enter never approves a quote above your confirmation limit" | True on both approval screens I saw, **but** the follow-up stage quotes for Blow it up, Patch, Nancy use `SQUAD_DEBATE_CONFIRM_USD`, not `SQUAD_CONFIRM_USD`. With only `SQUAD_CONFIRM_USD=0.05`, a `$0.27` Patch quote still said `Enter starts paid work` and Enter ran it. | `SQUAD_CONFIRM_USD=0.05 squad -r`, press `p` on the chain menu |
| 8 | `docs/getting-started.md`: "Cost confirmation uses the displayed approval key; Enter can cancel a cost confirmation" | Whole-path screen: matches. Setup paid scan: pressing `a` starts the scan immediately, with the ceiling only on the previous screen | Setup step 2, press `a` |
| 9 | Session cap | With stage worst case ($10.80) above remaining cap ($2.93), `t` still ran and reserved the whole `$3.00`. The screen did say "quote stages separately", so this may be by design, but it is easy to misread as "refused" | Paid profile, `SQUAD_DAILY_MAX_USD=3 squad`, run Tournament, press `t` |
| 10 | Free-model chain | Cosmetic: footer says `Cost unknown: started calls may remain billable` after free calls that show `$0.00`. Result line says `Champion's final answer: recorded source text` instead of the answer. | Any free `@all` question |
| 11 | README/docs give no timing | The free PRD stage took about 25 min with repeated failover notices, vs about 2 min for the tournament | Free chain, press `w` |

---

## 10. ✅ What was verified and what was not

| Area | Status |
|:--|:--|
| Guided setup with a real key, free scan, picker | ✅ run end to end |
| Paid scan and Mid/Cheap/Premium picker screen | ✅ run, $0.07 |
| Room with three free models answering | ✅ |
| Ctrl+C cancel, keep room, idle quit, `squad -r` | ✅ (free and paid) |
| Free chain: Tournament, Blow it up, Patch, Negative Nancy, PRD | ✅ all five, in the TUI and headless |
| Paid tournament, Blow it up, Patch | ✅ run (cheap trio) |
| Paid Negative Nancy and PRD | ⚠️ approval screen only (Nancy). PRD not run with paid models. |
| Whole-path approval, Enter backs out, explicit key | ✅ |
| Stage approval needing Y above limit, Enter backs out | ✅ |
| Headless exit 8 and exit 6, `[y/N]` prompt, `send --yes` | ✅ |
| `/save`, `squad export room`, `sessions`, `doctor`, `doctor --online`, `catalog`, `models`, `theme list`, `modes` | ✅ |
| Install command | ⚠️ script runs, installs v0.8.0. v1.0.0 asset does not exist yet. |
| macOS behaviour, Do Not Disturb, fonts | ❌ not tested (marked 🧰) |
| `squad mcp`, `squad ping` | ❌ not part of this guide |
