# On-ramp capture report

Captured product commit `4dbc6663ab8b7927ebfe873e1ce133f83deedbcd`. [Complete index](index.md) · [exact input/launch manifest](index.json) · [measurements](measurements.json) · [sanitized local HTTP log](requests.json) · [cleanup](cleanup.json).

Reproduce from the repository root with `scripts/onramp-evidence.py`. Requires Python 3, tmux, X11 `DISPLAY=:1`, xterm, xdotool, ImageMagick (`import`, `convert`) and Tesseract. The command checks available memory, builds only squad and mock_openrouter using CARGO_BUILD_JOBS (eight jobs in this run; four by default), captures the matrix, measures startup four times per condition, and cleans its owned terminals and fixture. No release build or full test suite is involved.

This recorded run took **951.4 seconds** (including build). This run built the worktree binaries; build duration is recorded separately in runtime.json. Cargo build artifacts were cleaned separately after the full gate and captures, as recorded in ../onramp-r4.txt.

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
| baseline | 4 | 0.948 | 0.943–0.963 | 0, 0, 0, 0 |
| cold | 4 | 1.323 | 1.316–1.344 | 10, 10, 10, 10 |
| warm | 4 | 0.836 | 0.830–0.851 | 0, 0, 0, 0 |

- Cold added startup time: median **0.376 s**, spread **0.353 to 0.399 s** (4 paired trials). Warm deltas compare a resumed session with a fresh disabled baseline, so they include session initialization differences and cannot isolate ping/cache overhead.
- Warm added startup time: median **-0.116 s**, spread **-0.126 to -0.091 s** (4 paired trials). Warm deltas compare a resumed session with a fresh disabled baseline, so they include session initialization differences and cannot isolate ping/cache overhead.

**Catalog transport is loopback-only.** Explicit SQUAD_TEST_CATALOG_MODELS_URL and SQUAD_TEST_CATALOG_HINTS_URL connect the normal credential-free catalog loader to the fixture. Captures cover successful update, unchanged inventory, failed-fetch fallback and rejected schema. These timings include local catalog/cache work and cannot estimate production internet latency.

## Unreached cases

None: every indexed case was reached.

## Visible findings and limits

The paid picker defaults to **9 members**; the untouched default selection opens a room.
The picker states its 12-member limit and, when the list continues, how many rows are shown. The highlighted row carries the full model ID. Paid, mixed-failure and all-failure cases include bottom-of-list captures. Mono captures are machine-checked to contain no colour codes.

The adapter gives ordinary chat replies and plain-text debate arguments member names instead of raw SOURCE or CURRENT_TURN routing markers. This changes provider fixture content, never captured screen output. Structured mode JSON answers are unchanged. The adapter extends only test behavior: successful mode contracts come from the existing `wizard-paid` Rust fixture. It supplies synthetic free/paid key metadata, injects selected or all model failures, and delays pings. Missing model entries come from this exact checkout’s `builtin-models.json` because the older static wizard fixture omits newer built-in IDs. No screen is altered, blurred, reconstructed, or filtered.

Each independent case gets fresh HOME, XDG config/data and application data. A later-run case first completes genuine setup in that home, then relaunches. Product processes receive a cleared environment, loopback provider, explicit synthetic settings file and no inherited key. The driver never reads `.env`. The app has no display environment, so browser opening prints a link without touching another desktop window. Only the driver’s uniquely titled xterm is captured by window ID. Pane text, ANSI cells, history and PNG OCR are checked for the synthetic keys; an unmasked key aborts the run without blurring it.

## Happy-path frame strips

- [80x24 dark frame strip](80x24-dark-frame-strip.png) (full-size real terminal frames, in order).
- [80x24 light frame strip](80x24-light-frame-strip.png) (full-size real terminal frames, in order).
- [80x24 mono frame strip](80x24-mono-frame-strip.png) (full-size real terminal frames, in order).
- [140x42 dark frame strip](140x42-dark-frame-strip.png) (full-size real terminal frames, in order).
- [140x42 light frame strip](140x42-light-frame-strip.png) (full-size real terminal frames, in order).
- [140x42 mono frame strip](140x42-mono-frame-strip.png) (full-size real terminal frames, in order).
