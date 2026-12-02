# On-ramp capture report

Captured product commit `0d52c7dfdaa498e599e29ab705d91474dbfed729`. [Complete index](index.md) · [exact input/launch manifest](index.json) · [measurements](measurements.json) · [sanitized local HTTP log](requests.json) · [cleanup](cleanup.json).

Reproduce from the repository root with `scripts/onramp-evidence.py`. Requires Python 3, tmux, X11 `DISPLAY=:1`, xterm, xdotool, ImageMagick (`import`, `convert`) and Tesseract. The command checks available memory, builds only squad and mock_openrouter with four jobs, captures the matrix, measures startup four times per condition, and cleans its worktree build artifacts. No release build or full test suite is involved.

This recorded run took **330.3 seconds** (excluding the separately completed build). Build duration is recorded separately in runtime.json when the driver builds; this run reused the explicitly built binaries. The explicit build log is retained separately when --skip-build is used.

## Measurements

A pasted synthetic key followed by Enter to validate and Enter to accept the default free selection reaches the room. Browser/rejected-key detours and debate inputs are excluded. A paste counts as one action; the typed equivalent counts each character.


Later-run timings use identical default configurations in isolated homes. Each trial bootstraps a real first run. Baseline disables catalog and ping. Cold starts a new session with force-ping; warm resumes that cold session inside the cache TTL. Times run from process launch to the first observed room, with 25 ms polling. Cold and baseline create fresh sessions; warm resumes. They include process/terminal launch and the product’s 750 ms startup display, with raw paired deltas shown below. The warm comparison is limited by the fresh-versus-resume baseline difference. The fixture injects 350 ms per parallel ping. These are offline overhead measurements, not real-provider latency.

| Condition | Runs | Median seconds to room | Range | Ping requests/run |
|---|---:|---:|---|---|


**Catalog transport is loopback-only.** Explicit SQUAD_TEST_CATALOG_MODELS_URL and SQUAD_TEST_CATALOG_HINTS_URL connect the normal credential-free catalog loader to the fixture. Captures cover successful update, unchanged inventory, failed-fetch fallback and rejected schema. These timings include local catalog/cache work and cannot estimate production internet latency.

## Unreached cases

None: every indexed case was reached.

## Visible findings and limits

The picker states its 12-member limit and, when the list continues, how many rows are shown. The highlighted row carries the full model ID. Paid, mixed-failure and all-failure cases include bottom-of-list captures. Mono captures are machine-checked to contain no colour codes.

The adapter gives ordinary chat replies and plain-text debate arguments member names instead of raw SOURCE or CURRENT_TURN routing markers. This changes provider fixture content, never captured screen output. Structured mode JSON answers are unchanged. The adapter extends only test behavior: successful mode contracts come from the existing `wizard-paid` Rust fixture. It supplies synthetic free/paid key metadata, injects selected or all model failures, and delays pings. Missing model entries come from this exact checkout’s `builtin-models.json` because the older static wizard fixture omits newer built-in IDs. No screen is altered, blurred, reconstructed, or filtered.

Each independent case gets fresh HOME, XDG config/data and application data. A later-run case first completes genuine setup in that home, then relaunches. Product processes receive a cleared environment, loopback provider, explicit synthetic settings file and no inherited key. The driver never reads `.env`. The app has no display environment, so browser opening prints a link without touching another desktop window. Only the driver’s uniquely titled xterm is captured by window ID. Pane text, ANSI cells, history and PNG OCR are checked for the synthetic keys; an unmasked key aborts the run without blurring it.

## Happy-path frame strips

