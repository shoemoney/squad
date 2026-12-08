# Six minutes: several answers, one plan you can inspect

Read [risks and validation](report.md) first. Rehearsed candidate: **0.9.0-beta.1**.
Use a status page for a model-routing API as the through-line. Avoid a question whose
answer needs current external facts. The fixture deliberately keeps some risks open:
“Complete” means the process finished, not that the plan is safe.

## Before you film

- Use the exact binary in the slate: `squad --version`. The default installer
  selects the latest stable release; the rehearsal used the explicit v0.9.0-beta.1 pin.
- Rehearse at **120×36** cells in a dark terminal; **100×30** is the checked
  minimum. Choose a readable font/crop on the recording display before the take.
- Wait for **Saved to** or **PRD saved**, not “Saving result”, before advancing.
  Enter accepts highlighted source/context summaries; **y** accepts a separate
  Y/N cost card. Enter on that cost card cancels.
- In the saved reader, **d** opens Run details and **d** returns. **End** moves
  to the bottom of the current page. **Esc** returns from the report to its menu.
- Keep PRD partial-coverage, remaining-risk and uncovered-DoD warnings visible.
  “Complete” describes the workflow, not a guarantee about its answer.
- The daily budget strip truncates sub-cent amounts to cents. Use saved Run
  details for per-run cost. Updated builds' F8 shows **session** member totals
  to six decimals; the v0.9.0-beta.1 build rehearsed here can show `n/a` there after contest work.
- **n** keeps guidance at the expert offer. Ctrl+C with a draft can ask to
  discard; read the prompt, or Ctrl+U then Ctrl+C to clear an unwanted draft.
  Setup has its own **q Quit setup** confirmation.
- At a 256-open-files warning, quit, run `ulimit -n 1024` in that shell and
  relaunch. Keep offline fixture labels visible; never imply a staged failure
  is a live provider outage.

## Prepare off camera

Preparation needs Python3.9+ and tmux; the released-binary driver uses the Python
standard library and does not require a review-state build, pyte or Pillow.
On macOS install the demo tools separately with `brew install python tmux`.
No dependency is downloaded implicitly. Resume needs Python3.9+ and the preserved
binaries. Squad itself does not require Python.

### Real models first: installed Squad and your key

Run the chain once before recording. This option needs only the released binary,
your OpenRouter key, and a terminal. It makes real provider calls. Start a new
private demo data folder with a small daily admission limit:

```bash
SQUAD_DAILY_MAX_USD=0.05 squad --data-dir "$HOME/squad-demo/real-take-01" --theme dark
```

If setup opens, paste the key off camera and choose the **free roster**. Free
models need no credit but have availability and request limits. At the guided
root choose Build a plan, Tournament, enter
`Design a public status page for a model-routing API`, then accept the participant
choice. After each saved result, Enter follows **Blow it up → Patch → Negative
Nancy → Write the PRD → Read**. Read every summary before accepting it. Leave
unresolved findings visible. Do not increase a cap just to keep a take moving.
A daily admission limit is not a provider hard-spend guarantee.

When the PRD is saved, quit. On camera, resume that same finished room:

```bash
SQUAD_DAILY_MAX_USD=0.05 squad --data-dir "$HOME/squad-demo/real-take-01" --theme dark -r
```

Use `-r SESSION-ID` if that folder contains several rooms. Keep the same data
folder and exported limit. Resume needs startup metadata and your key; it does
not regenerate the finished result unless you choose a new action. Label it
**REAL MODELS — prepared earlier** and every jump **TIME SKIP**. Record a separate
setup clip off camera if the edit needs it. Real provider quality, wait time and
failover cannot be scheduled; use the offline option for a deterministic fault
sequence. The `--live` preparation helper remains optional for experienced users
who explicitly select three free member IDs and a distinct free judge; it is not
needed for this two-command path.

### Offline checkpoints: installed Squad, Python 3 and tmux

From this checkout, run:

```bash
scripts/demo/prepare-session.sh --binary "$(command -v squad)" --capture --output "$HOME/squad-demo/take-01"
DEMO="$HOME/squad-demo/take-01/chain-120x36"
scripts/demo/preflight.sh --prepared "$DEMO"
```

No Cargo, Rust toolchain, uv, pyte, Pillow, provider account or real key is needed.
`--capture` prepares the full chain at **120×36 and 100×30**; on macOS it also
captures owned native Terminal windows (Screen Recording/Automation permission
required). Without `--capture`, it prepares one 120×36 room and text evidence.
On other platforms it retains text captures. Output must be new. Preparation
checks for the development state channel up front, prints the selected driver,
and drives the actual app using named rendered markers and stable screen text.
This works with the published v0.9.0-beta.1 binary. It does not wait a fixed time
and assume a reply saved successfully.

The standard-library Python fixture mirrors the walkthrough's Rust fixture
contracts, including synthetic prices, malformed replies, automatic Patch
replacement and PRD context recovery. It binds only to loopback and has no
external-provider forwarding. Its credential and HOME/config/data are synthetic
and private; no user environment file is read. Keep this checkout, Python 3,
tmux, the installed binary and output directory in place: paths are absolute.
No sibling example executable is needed. Only owned processes/windows are closed.

| Launcher | Starts at |
|---|---|
| `"$DEMO/resume-BlowUp.sh"` | Finished tournament; Blow it up selected |
| `"$DEMO/resume-Patch.sh"` | Finished attack; Patch selected |
| `"$DEMO/resume-Nancy.sh"` | Finished patch; Negative Nancy selected |
| `"$DEMO/resume-Prd.sh"` | Finished Nancy; Write the PRD selected |
| `"$DEMO/resume.sh"` | Finished PRD; Read selected |

Every launcher starts a new private Python fixture for startup metadata and
cleans it up when Squad exits. Preparation actually opens every launcher and
checks its highlighted action before reporting success. Preflight checks the
exact prepared binary hash, saved PRD, session integrity and selected ledger.
Offline preflight needs no key and makes no provider probes; outside a terminal
it explicitly reports the captured preparation geometry. For a different live
opening ledger, pass its exact `--data-dir /path/to/sessions/SESSION-ID` and
export the same `SQUAD_DAILY_MAX_USD` used for that opening.

Owner-only `preflight.sh --live` remains available for two tiny real probes after
explicit free/paid model selection and a conservative price check; do not run it
for an offline take. It spends outside Squad's ledger. The offline tests make no
real provider calls.

**Editing contract:** display `TIME SKIP — resumed completed run; no new model calls`
on every jump between completed checkpoints. For fixture material, additionally
leave `OFFLINE FIXTURE — synthetic replies and prices` visible throughout. For an
owner-prepared real run use `REAL MODELS — prepared earlier` instead. The setup clip uses the free roster; the fault chain is a separate paid-class fixture room so billing controls are visible. Label that cut `TIME SKIP — separate prepared paid-class fixture room`. Never call an
offline replay a live provider failure. Only the short opening below is live; stop
waiting after eight seconds and use the labelled checkpoint.

## Six-minute beat sheet

Exact keys below use Enter for a highlighted choice, not a general approval rule.
At a separate `Y Confirm / N Cancel` cost card, **y** approves and Enter cancels.
Never press keys while a result is still saving. The panel must show its saved path.
The [capture index](captures/README.md) maps these beats to actual terminal text at both sizes.

| Time / budget | Press / show | What appears | Say | Proves / source |
|---|---|---|---|---|
| 0:00–0:20 / 20s | Start on the room's guided start screen. No keys for the first sentence. | Build a plan, Break something, Just chat. | “One model can give you one very confident answer. I want several independent attempts, then a way to challenge the winner.” | The problem and the guided entry. **Prepared room**, no model work. |
| 0:20–1:00 / 40s | Show the prepared setup clip: launch `squad --env-file /path/to/NEW-private-settings --data-dir /path/to/NEW-demo-root --theme dark setup`; type key **off camera**, Enter; on scan consent choose **f**, then Enter at the free picker. Show the masked-key frame for two seconds. **TIME SKIP — free scan completed earlier.** | Masked credential; free roster ticked; separate free judge; price classes; ready room. | “One OpenRouter key, several models. This free roster costs nothing per model reply, but those models have limits.” | First-run path in under a minute of screen time, not a guarantee that a provider scan takes under a minute. **Prepared setup clip**; committed rehearsal uses a synthetic credential. |
| 1:00–1:50 / 50s | Optional live start: Enter (Build), Enter (Tournament); type `Design a public status page for a model-routing API`; Enter (participants), Enter (everyone). If the highlighted computed shorter-plan summary appears, Enter. At a Y/N cost card review and press **y**. After at most 8s, Ctrl+C to stop working, then Ctrl+C to quit. **TIME SKIP** to `"$DEMO/resume-BlowUp.sh"`, Enter in shell. Press **v** to read the tournament; **d** for Run details, then **End**; **d** returns to the report and **Esc** to its result menu. | Tournament champion; saved report; anonymized rankings and critiques in the report. | “They write independently. The judge sees labelled entries, not the model names, and eliminates the weakest until one plan wins.” | Independent proposals and blind judging. **Optional real models** only for the opening; **resumed finished tournament** for the result. Fixture judge scores demonstrate mechanics, not quality. |
| 1:50–2:35 / 45s | Ctrl+C to quit. **TIME SKIP** to `"$DEMO/resume-Patch.sh"`. Enter (Patch), Enter at its source/cost summary. Pause for the short fixture step; on completion **F7**, then PgDn only if needed to see the `patching instead` notice naming the failed member and its replacement. **Esc** closes details. | The failure is recorded; another member completes the patch. Budget strip shows spent, pending and remaining; details retain the replacement after the transient error passes. For a precise per-run price, read the tournament/Nancy saved report, press **d** for Run details, then **End**; sub-cent budget totals round on the strip. | “That member couldn't finish, so another model takes over the same job automatically. A failed attempt can still cost money; pending reserves and unknown charges aren't zero.” | Actual app fail-over with deterministic injected failure. **Offline fixture running now**, synthetic replies/prices. If unavailable, **TIME SKIP** to `resume-Nancy.sh`, F7, show recorded replacement. Never force a real outage. |
| 2:35–4:00 / 85s | Resume the Patch result (`resume-Nancy.sh` if needed). Enter (Nancy), Enter (source/cost summary). **TIME SKIP** to `resume-Prd.sh` when Nancy has finished. Enter (Write PRD), Enter at the checked summary; if selected, Enter for the extractive-summary/staged recovery. **TIME SKIP** to `resume.sh` for the finished PRD. | The breadcrumb advances Tournament → Blow it up → Patch → Negative Nancy → PRD. Saved files and unresolved findings remain visible. | “Enter takes the suggested next step: attack it, patch it, ask for failure reasons, then turn the surviving plan into a saved PRD. Each step gets fresh context; the original material stays saved.” | The rehearsed complete chain uses Enter after the brief, including labelled context and cost summaries. **Prepared results** remove model waits. Keep every cut label. Do not imply missing coverage was reviewed. |
| 4:00–4:40 / 40s | At the finished PRD menu press Enter. PgDn once, **End**, **Home**, **Esc**. | Actual saved Markdown opens in Squad's reader. Overview, requirements, milestones, definition of done, remaining risks and partial-coverage warning. Press **d** to inspect Run details, then **d** to return to the same result position. End shows the bottom without endless blank scrolling. | “This is the file on disk. It includes what is still open and how it was produced, so the next person can review it before building.” | A usable artifact and bounded reader. **Resumed finished session**; no calls. Keep the caveats visible. |
| 4:40–5:30 / 50s | Enter at Read again only if returning from another screen; **q** leaves the reader. If the expert offer appears, **n** keeps guidance. **F8**, Down, **Esc**. Show the separately recorded free-picker clip again; Down moves the selection, Space ticks, **Esc** leaves without saving. Then in shell show `squad --env-file /dev/null --no-catalog-update catalog`. | Actual model IDs; in updated builds, session member usage (not per-run cost); proven-model list. The picker clip supplies FREE/PAID classes and the per-reply price basis, which the offline catalog list does not show. Budget strip remains a daily limit, not a per-run price. | “Ready means it answered; proven means it passed the listed contest checks, not that its answer is right. These prices use a stated reply size, and the daily limit includes reservations.” | Routing is inspectable; readiness, price estimates and billed usage have distinct meanings. **Prepared picker / offline list**, no scan on camera. |
| 5:30–6:00 / 30s | Ctrl+C to quit any open app. In shell type `squad mcp --help | head -4`, Enter. Finish on the install line below; **do not execute an install during the take**. | MCP entry point, then one copyable install command. | “Coding agents can call the same workflows through the MCP server. Install Squad, bring an OpenRouter key, and try the free roster.” | Same engine available to agents; clear next action. **Local help only**, no provider work. |

Close on:

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

The default install line installs the latest stable release. Use an explicit
`--version v0.9.0-beta.1` pin to offer the exact rehearsed (historical) version. Keep
`squad --version` in the recording slate.

## Ninety-second cut

| Time | Keys / image | Spoken line / proof |
|---|---|---|
| 0–10s | Guided root, then prepared masked-key/free-picker frame. | “One key, several independent answers.” Setup is a labelled prepared clip. |
| 10–30s | `resume-BlowUp.sh`; **v**, **End**, **Esc**. | “They answer blind; a judge picks a winner.” **TIME SKIP — completed tournament.** |
| 30–50s | `resume-Patch.sh`; Enter, Enter; **F7**, **Esc** after completion. | “When one cannot finish, another takes over. Failed attempts still count.” **OFFLINE FIXTURE**, synthetic prices; if cut, label the skip to `resume-Nancy.sh`. |
| 50–70s | Prepared chain menus in order; Enter through highlighted choices; jump to `resume.sh`, Enter. | “Attack, patch, challenge, then save a PRD.” Label **every** completed-result jump. |
| 70–82s | **End**, **Home** in the saved PRD. | “Keep the remaining risks and the actual file.” No calls. |
| 82–90s | MCP help and install line. | “Agents can call it too. Bring an OpenRouter key and try the free roster.” |

## Terminal and recovery

Use a dark terminal, `SQUAD_THEME=dark`, true color, `TERM=xterm-256color`, and
`SQUAD_FX=off` for predictable captures. Prefer **120 columns × 36 rows**, a mono
font at **18–20 pt** on a 1440p/4K display, and increase the recording crop until
text is readable at 1080p. **100×30 is the rehearsed minimum**, not an invitation
to shrink type to fit. Set the size in cells after choosing the font. Hide the tmux
status bar if used. Make F7/F8 reach the terminal; use Fn if your keyboard assigns media actions to those keys. Close unrelated terminal tabs, notification banners, chat,
password managers, key editors and shell-history suggestions. Keep only the app,
the already-open walkthrough and prepared launch commands. Load credentials before
sharing the screen; never display an environment file or shell tracing.

| Likely failure | Say | Exact recovery |
|---|---|---|
| Provider stalls, rate-limits or fails | “That provider is busy. Here's the completed run so we can inspect the result.” | After 8s **Ctrl+C** cancels working calls; **Ctrl+C** again quits once idle. Launch the matching checkpoint. Display **TIME SKIP** and the source label. Do not mash Enter during work. |
| Budget/context refusal appears | “The app stops before it starts work it cannot admit.” | If the highlighted **Shorter plans** or **extractive summary** is the rehearsed choice, Enter. Otherwise **Esc** preserves the material, Ctrl+C quits, then use the labelled finished checkpoint. Never raise a real cap on camera. |
| Wrong menu, tiny terminal, or surprise expert offer | “I'll put the readable view back.” | Resize to 120×36; **Esc** closes the current overlay. **n** keeps guidance at the expert offer. Use **Ctrl+G** only to restore the guided menus if you deliberately switched to expert. If unsure, Ctrl+C from idle and resume the matching checkpoint. |

Before the take, open each launcher once in the owner's terminal. PTY text validates
keys and layout; it cannot certify native font widths, terminal shortcuts, or the
owner's recording crop. Keep a copy of the finished PRD open as a final fallback.
