# On-ramp capture report

Captured product commit `2b4009f07aa48b751dd1fd30106eb704d7f71e92`. [Complete index](index.md) · [exact input/launch manifest](index.json) · [measurements](measurements.json) · [sanitized local HTTP log](requests.json) · [cleanup](cleanup.json).

Reproduce from the repository root with `scripts/onramp-evidence.py`. Requires Python 3, tmux, X11 `DISPLAY=:1`, xterm, xdotool, ImageMagick (`import`, `convert`) and Tesseract. The command checks available memory, builds only squad and mock_openrouter with four jobs, captures the matrix, measures startup four times per condition, and cleans its worktree build artifacts. No release build or full test suite is involved.

This recorded run took **130.8 seconds** (excluding the separately completed build). Build duration is recorded separately in runtime.json when the driver builds; this run reused the explicitly built binaries. The initial small debug build for this evidence took 131 seconds on this host.

## Measurements

A pasted synthetic key followed by Enter to validate and Enter to accept the default free selection reaches the room. Browser/rejected-key detours and debate inputs are excluded. A paste counts as one action; the typed equivalent counts each character.

- 80x24 dark: **3 actions with paste**, 24 keystrokes if typed.
- 80x24 light: **3 actions with paste**, 24 keystrokes if typed.
- 80x24 mono: **3 actions with paste**, 24 keystrokes if typed.
- 140x42 dark: **3 actions with paste**, 24 keystrokes if typed.
- 140x42 light: **3 actions with paste**, 24 keystrokes if typed.
- 140x42 mono: **3 actions with paste**, 24 keystrokes if typed.

Later-run timings use identical default configurations in isolated homes. Each trial bootstraps a real first run. Baseline disables catalog and ping. Cold starts a new session with force-ping; warm resumes that cold session inside the cache TTL. Times run from process launch to the first observed room, with 25 ms polling. Cold and baseline create fresh sessions; warm resumes. They include process/terminal launch and the product’s 750 ms startup display, with raw paired deltas shown below. The warm comparison is limited by the fresh-versus-resume baseline difference. The fixture injects 350 ms per parallel ping. These are offline overhead measurements, not real-provider latency.

| Condition | Runs | Median seconds to room | Range | Ping requests/run |
|---|---:|---:|---|---|
| baseline | 4 | 0.958 | 0.951–0.961 | 0, 0, 0, 0 |
| cold | 4 | 1.327 | 1.318–1.335 | 10, 10, 10, 10 |
| warm | 4 | 0.844 | 0.836–0.846 | 0, 0, 0, 0 |

- Cold added startup time: median **0.369 s**, spread **0.367 to 0.374 s** (4 paired trials). Warm deltas compare a resumed session with a fresh disabled baseline, so they include session initialization differences and cannot isolate ping/cache overhead.
- Warm added startup time: median **-0.112 s**, spread **-0.125 to -0.108 s** (4 paired trials). Warm deltas compare a resumed session with a fresh disabled baseline, so they include session initialization differences and cannot isolate ping/cache overhead.

**Catalog network overhead: unavailable.** This candidate deliberately disables remote catalog fetching for a custom provider URL. The captured line says “catalog updates disabled”; both successful remote update and actual network-fallback status are marked FAILED TO REACH. The timings measure the local catalog path plus ping, and must not be quoted as a measurement of cold/warm remote catalog overhead.

## Unreached cases

- 80x24 dark 04-catalog-updated: Custom offline provider selects local catalog; no successful remote update shown. [screen](80x24-dark-04-catalog-updated.png)
- 80x24 dark 15-frame-05-default-debate: Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. [screen](80x24-dark-15-frame-05-default-debate.png)
- 80x24 dark 04-catalog-offline: Candidate disables catalog updates for loopback providers; injected catalog failure cannot reach a fetch/fallback result. [screen](80x24-dark-04-catalog-offline.png)
- 80x24 light 04-catalog-updated: Custom offline provider selects local catalog; no successful remote update shown. [screen](80x24-light-04-catalog-updated.png)
- 80x24 light 15-frame-05-default-debate: Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. [screen](80x24-light-15-frame-05-default-debate.png)
- 80x24 mono 04-catalog-updated: Custom offline provider selects local catalog; no successful remote update shown. [screen](80x24-mono-04-catalog-updated.png)
- 80x24 mono 15-frame-05-default-debate: Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. [screen](80x24-mono-15-frame-05-default-debate.png)
- 140x42 dark 04-catalog-updated: Custom offline provider selects local catalog; no successful remote update shown. [screen](140x42-dark-04-catalog-updated.png)
- 140x42 dark 15-frame-05-default-debate: Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. [screen](140x42-dark-15-frame-05-default-debate.png)
- 140x42 dark 04-catalog-offline: Candidate disables catalog updates for loopback providers; injected catalog failure cannot reach a fetch/fallback result. [screen](140x42-dark-04-catalog-offline.png)
- 140x42 light 04-catalog-updated: Custom offline provider selects local catalog; no successful remote update shown. [screen](140x42-light-04-catalog-updated.png)
- 140x42 light 15-frame-05-default-debate: Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. [screen](140x42-light-15-frame-05-default-debate.png)
- 140x42 mono 04-catalog-updated: Custom offline provider selects local catalog; no successful remote update shown. [screen](140x42-mono-04-catalog-updated.png)
- 140x42 mono 15-frame-05-default-debate: Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. [screen](140x42-mono-15-frame-05-default-debate.png)

## Visible findings and limits

1. The default free-room debate fails after the requested participant picks, showing **MODEL UNAVAILABLE**, **No verdict produced**, and advice to rerun. No rounds, budgets, model settings, or fixture mode contracts are changed to bypass it. This evidence cannot establish a completed first contest.
The paid picker starts with **16 members selected**, while the picker limit shown in the too-few case is 1–12. Users must untick members before the default paid selection can be saved.
The offline catalog path says **Updating model catalog from repo** followed by **catalog updates disabled**. The successful-fetch and network-fallback wording are unavailable under the required loopback setup.
Inspect the 80-column picker for shortened model IDs without ellipses and notes consuming ID space. Lower picker rows require scrolling; paid, mixed-failure and all-failure cases include bottom-of-list captures.
In the failed debate capture, the free-room status changes from “no spend” to a dollar budget display. The Rust fixture returns synthetic nonzero streamed usage even for free models; this is a fixture/accounting interaction, not evidence of a real charge.

The adapter extends only test behavior: successful mode contracts come from the existing `wizard-paid` Rust fixture. It supplies synthetic free/paid key metadata, injects selected or all model failures, and delays pings. Missing model entries come from this exact checkout’s `builtin-models.json` because the older static wizard fixture omits newer built-in IDs. No screen is altered, blurred, reconstructed, or filtered.

Each independent case gets fresh HOME, XDG config/data and application data. A later-run case first completes genuine setup in that home, then relaunches. Product processes receive a cleared environment, loopback provider, explicit synthetic settings file and no inherited key. The driver never reads `.env`. The app has no display environment, so browser opening prints a link without touching another desktop window. Only the driver’s uniquely titled xterm is captured by window ID. Pane text, ANSI cells, history and PNG OCR are checked for the synthetic keys; an unmasked key aborts the run without blurring it.

## Happy-path frame strips

- [80x24 dark frame strip](80x24-dark-frame-strip.png) (full-size real terminal frames, in order).
- [80x24 light frame strip](80x24-light-frame-strip.png) (full-size real terminal frames, in order).
- [80x24 mono frame strip](80x24-mono-frame-strip.png) (full-size real terminal frames, in order).
- [140x42 dark frame strip](140x42-dark-frame-strip.png) (full-size real terminal frames, in order).
- [140x42 light frame strip](140x42-light-frame-strip.png) (full-size real terminal frames, in order).
- [140x42 mono frame strip](140x42-mono-frame-strip.png) (full-size real terminal frames, in order).
