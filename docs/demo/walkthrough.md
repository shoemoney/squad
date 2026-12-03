# Six minutes: several answers, one plan you can inspect

Read [risks and validation](report.md) first. Rehearsed candidate: **0.9.0-beta.1**.
Use a status page for a model-routing API as the through-line. Avoid a question whose
answer needs current external facts. The fixture deliberately keeps some risks open:
“Complete” means the process finished, not that the plan is safe.

## Prepare off camera

Preparation needs Python 3, tmux and uv (or pyte/Pillow already installed). Resume needs Python 3 and the preserved binaries.

Build once (six jobs; one build at a time on the selected development host):

**Published-binary limitation (macOS beta acceptance):** this preparation command
requires a `review-state` development binary. The published v0.9.0-beta.1 binary
does not emit the state channel: preparation times out and creates no usable
checkpoint launchers. For a take using that exact release, drive an isolated
loopback fixture room with terminal keys and preserve its data for `squad -r`;
do not assume the launchers below have been generated. See the
[macOS acceptance report](../reports/v0.9.0-beta-acceptance-macos.md).

```bash
CARGO_TARGET_DIR="$HOME/squad-targets/demo" CARGO_BUILD_JOBS=6 \
  cargo build -p squad-cli --features review-state --bin squad --example mock_openrouter
scripts/demo/prepare-session.sh --binary "$HOME/squad-targets/demo/debug/squad" \
  --capture --output "$HOME/squad-demo/take-01"
```

The output must be new. The normal command without `--capture` prepares one 120×36
session. `--capture` also rehearses setup and the complete chain at 120×36 and 100×30.
It uses the review kit's state channel, private HOME/config/data, `/dev/null` instead
of an environment file, a loopback provider, and synthetic prices. It never reads
the real user data directory. Only its own processes are stopped. Keep the preparation
directory in place: saved paths are absolute. Do not move it after preparing.

For the matrix below, set `DEMO="$HOME/squad-demo/take-01/chain-120x36"` in the
presenter's shell **off camera**. Each checkpoint has a launcher:

| Launcher | Starts at |
|---|---|
| `"$DEMO/resume-BlowUp.sh"` | Finished tournament; Blow it up selected |
| `"$DEMO/resume-Patch.sh"` | Finished attack; Patch selected |
| `"$DEMO/resume-Nancy.sh"` | Finished patch; Negative Nancy selected |
| `"$DEMO/resume-Prd.sh"` | Finished Nancy; Write the PRD selected |
| `"$DEMO/resume.sh"` | Finished PRD; Read selected |

These launchers start a private loopback fixture for startup metadata, then clean it
up when Squad exits. They are offline; they still need that fixture executable.
Keep this checkout, Python 3, the binary and sibling `examples/mock_openrouter` until recording is finished.
The data stays separate from all ordinary Squad sessions.

For an optional **real** finished run, export the key off camera and three distinct
free member IDs as `DEMO_FREE_MODEL`, `DEMO_FREE_MODEL_2`, `DEMO_FREE_MODEL_3`,
and a fourth distinct free ID as `DEMO_FREE_JUDGE`, then run:

```bash
scripts/demo/prepare-session.sh --live --binary /path/to/squad \
  --output "$HOME/squad-demo/live-take-01"
```

This makes actual provider calls. It checks every catalog price component is zero,
uses only those free seats and the separate free judge, and sets a $0.05 daily admission limit.
The stated catalog token/request ceiling is **$0.00**, not a promise of availability.
It stops after 15 minutes or a failed step and never silently substitutes fixture
answers. Its `resume.sh` inherits the key at launch; no key is serialized. A paid
live chain is intentionally outside this preparation tool's scope: daily admission
limits cannot guarantee a paid per-run hard ceiling.

Before recording, export `SQUAD_THEME=dark`, unset `NO_COLOR`, set `SQUAD_BINARY`
to the rehearsed executable, and run:

```bash
scripts/demo/preflight.sh --binary "$SQUAD_BINARY" --prepared "$DEMO" \
  --data-dir /path/to/live-opening-root/sessions/EXACT-SESSION-ID
# Owner only, off camera, after choosing DEMO_FREE_MODEL and DEMO_PAID_MODEL:
scripts/demo/preflight.sh --live --binary "$SQUAD_BINARY" --prepared "$DEMO" \
  --data-dir /path/to/live-opening-root/sessions/EXACT-SESSION-ID
```

Use the exact session leaf containing `squad.db`, not its parent. It checks today's
actual spend, reservations, unresolved charges and any in-room daily-limit override.
Use that same selected session and exported daily limit for the live opening.
`--live` sends exactly one tiny free and one tiny paid completion (16 output tokens
each), only after catalog pricing gives a conservative combined bound below $0.049.
It refuses unknown/additional billable components or costly models before sending
completions. These direct probes are separate from Squad's ledger. A timeout is a
failure, never a silent retry. No key or raw provider error is printed.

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
| 4:40–5:30 / 50s | Enter at Read again only if returning from another screen; **q** leaves the reader. If the expert offer appears, **n** keeps guidance. **F8**, Down, **Esc**. Show the prepared free-picker clip again; Down moves the selection, Space ticks, **Esc** leaves without saving. Then in shell show `squad --env-file /dev/null --no-catalog-update catalog`. | Actual model IDs and per-member usage; proven-model list; FREE/PAID classes and a per-reply price basis. Budget strip remains a daily limit, not a per-run price. | “Ready means it answered; proven means it passed the listed contest checks, not that its answer is right. These prices use a stated reply size, and the daily limit includes reservations.” | Routing is inspectable; readiness, price estimates and billed usage have distinct meanings. **Prepared picker / offline list**, no scan on camera. |
| 5:30–6:00 / 30s | Ctrl+C to quit any open app. In shell type `squad mcp --help | head -4`, Enter. Finish on the install line below; **do not execute an install during the take**. | MCP entry point, then one copyable install command. | “Coding agents can call the same workflows through the MCP server. Install Squad, bring an OpenRouter key, and try the free roster.” | Same engine available to agents; clear next action. **Local help only**, no provider work. |

Close on:

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

The default install line installs stable **0.8.0**, not the rehearsed beta. To offer
the exact filmed version, use the README's explicit `--version v0.9.0-beta.1`
beta install line. Keep `squad --version` in the recording slate.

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
