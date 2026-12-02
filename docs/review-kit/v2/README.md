# Offline review kit — executable v3 journeys

Run the candidate itself, without provider accounts or user configuration:

```sh
CARGO_TARGET_DIR="$HOME/squad-targets/kit3" CARGO_BUILD_JOBS=4 cargo build --release -p squad-cli --features review-state --bin squad --example mock_openrouter
scripts/review-kit/v2/run-all.sh "$HOME/squad-targets/kit3/release/squad" /tmp/squad-review-new
```

The output directory must be new. The fixture executable must be beside the
binary at `examples/mock_openrouter`. On wick `uv` supplies pinned pyte/Pillow;
else install those packages for Python 3 first. tmux, Menlo and macOS are required
for this runner. It does not build during review. Serialize the build with other
workers and remove only your dedicated Cargo target directory when finished.

Open `<out>/index.md` from the top. It lists application defects first, followed
by every journey's status, state trail, and text/ANSI/PNG frames, then one key
matrix. `results.json`, `summary.json`, `key-matrix.json` and `manifest.json`
provide machine-readable results and the binary hash/source revision. Exit 0
means every execution/assertion passed. Any missing journey, unmet state wait,
failed application assertion or deadline failure makes the command nonzero.
No journey is silently skipped. The runner has a 24-minute launch budget; an
in-flight case has bounded waits. Allow about 25 minutes, excluding compilation.

## Executable recovery and setup journeys

Every entry in `scenarios.json` maps to a callable in `journeys.py:SCENARIOS`.

| Journey | Failure injected | Success assertion |
|---|---|---|
| no-judge | Two debating members; judge is one of them; no fallbacks | Recoverable failure decision, with captures |
| one-member | One-member room asked to debate | Structural failure state |
| malformed | Fixture emits invalid output | Failure captured; healthy provider retry completes after explicit cost approval |
| setup-all-fail | All scan probes fail | Failed picker captured; retry/change-key recovery reaches saved ready room |
| paid-scan | Paid fixture key/catalog | Paid consent shown, explicit `a`, roster saved and ready room reached |
| save-repair | Result directory temporarily read-only | Failed save captured; `/save <chosen path>` produces a nonempty file |
| credential-repair | Local gate rejects the original fixture credential | Repair instructions captured; rotate synthetic credential, restart/resume same endpoint, resubmit; gate proves 401 then 200 and result completes |
| cost-confirmation | Threshold below real synthetic quote | Structural cost confirmation; `y` approval; completed result |
| post-init-panic | Feature-gated panic after terminal initialization | Nonzero exit and exact stty/alternate-screen/cursor restoration |
| chaos-chain | Native rotating failures across five chain steps | Distinct failed targets in durable work events; Enter-only dispatch; PRD saved, reader reached and left |
| setup-no-key | Empty private settings | Key screen to saved ready room |
| setup-bad-key | Rejected synthetic credential, then replacement | Rejection state followed by saved ready room |
| setup-good-key | Healthy synthetic credential | Picker to saved ready room |
| transcript-65536 | Exact-size canonical fixture events | Real Squad resume renders markers; cursor/body acknowledgement samples recorded |

All journeys run at **80×24 and 120×36**. Cost confirmation uses `y` deliberately:
Enter cancels a preflight. The chaos fixture is free and its follow-up choices are
pressed with Enter only after the initial brief. The credential gate never logs
headers or payloads. The retained fixture settings/exports contain only synthetic
tokens in each run's private folder; no user HOME, `.env`, or account is read.

A completed failure assertion is a passing *test*, not a successful model answer.
`app-defect` means a correctly reached state violated a specific success assertion;
`kit-error` means evidence could not be established. Do not score the app down
merely because a kit-error exists. Read captures and error details. Key-matrix
“pass” means the case ran; only its explicit help open/close assertions are a UX
conformance check. Other key behavior remains recorded evidence for the reviewer.

## Key matrix

Fresh owned app/fixture instances isolate each key. Fourteen state kinds × five
keys × two sizes produce **140 cases**: root, submenu, input, participants,
running, result, reader, failure, help, palette, theme, setup key, setup consent,
and setup picker. Keys are q, Esc, Ctrl+C, ?, F1. Each case saves before/after
structural snapshots and text/ANSI/PNG frames. F1 must open help (or close it
when already open); the other documented help-close keys must close it.

## Lifecycle

Five independent cases per size cover normal q, idle Ctrl+C, working Ctrl+C,
SIGTERM and a controlled post-initialization panic. A holding shell records
`stty -g` before/after the app; assertions also require the app's raw output to
leave the alternate screen and show the cursor. The wrapper does not inject
restoration escapes. Working Ctrl+C first cancels in place, then idle quit is
used to finish restoration verification. Signal delivery targets only the app
child of that run's owned shell. Existing services are never signalled.

## Real exact-size session and latency

`transcript.squad_session` creates a valid session through the real headless CLI,
then replaces canonical fixture user/assistant event bodies and corresponding
history projections while the store is closed. The two visible source bodies
sum to **65,536 UTF-8 bytes**, with 1,024 unique fixed-size `SCROLL-00000` records.
UI chrome, author labels, system notices and duplicate context projections are
not counted as transcript body bytes. SQLite integrity and the canonical byte
sum are asserted. The app resumes this actual session; no separate fixture-only
schema is used for the executable journey.

`latency.json` contains 20 cursor acknowledgements for typing and 10 transcript
body acknowledgements for paging. The callback excludes header/status rows;
rotating status prose cannot acknowledge a scroll. These are tmux dispatch to
observed-state timings, not optical scanout or physical keyboard latency.
The old standalone `persist` helper is retained for compatibility/self-tests;
the review runner does not use it.

## State channel and recorder

The CLI feature `review-state` enables the TUI feature and setup instrumentation.
Without that feature, instrumentation is compiled out. Only structural IDs,
selection, action IDs, boolean errors/outcomes and help metadata are emitted.
No prompt, notice, editor contents, credential or raw typed text enters telemetry.
Setup stages are `setup.key`, `setup.consent`, `setup.picker`, `setup.quit`.
Room IDs include guided stages, `decision.ready`, `decision.admission`,
`cost.confirmation`, `contest.running`, `failure.ready`, `reader.ready` and
`quit.confirmation`. Help metadata uses its displayed topic and opening origin.
`input_origin` identifies the surface before dispatch; it is not a claim that
that surface consumed every global key. This runner does not depend on that field.

The fault switch `SQUAD_REVIEW_FAULT=after-init` is a development-only test hook
inside feature-gated telemetry, used only by the owned lifecycle fixture.
Do not set it for ordinary sessions. The process ID disambiguates per-process
telemetry clocks after restart. The driver journal and cast segments share one
run monotonic origin. Journal timestamp assignment and writes use one lock.
Every respawn attaches a fresh numbered cast segment; the credential journey
exercises this path. No English screen string is used as a readiness predicate.

## PNG backend and permission on wick

**Every PNG from run-all is explicitly labelled RASTERISED PTY, NOT A NATIVE
SCREENSHOT.** It renders the actual captured SGR cells with pyte/Pillow/Menlo.
Native font fallback, bold weight, DIM, Retina rendering and flicker are not
certified. Missing glyphs in this renderer must not be filed as app defects.
Native capture remains unavailable on wick because Screen Recording is denied.
The native helper never silently falls back; this suite explicitly selects the
labelled raster backend requested for this host.

The observed host is the headless **`t3` runner**:
`/Users/shoemoney/.t3/runtime/versions/0.1.14-nightly.20261201.5564/t3`
(parent of the Codex process). Grant **Screen Recording / Screen & System Audio
Recording** to that `t3` host in **System Settings → Privacy & Security**, then
restart the T3 server/runner. Granting only Terminal.app does not authorize this
headless process. If the owner instead launches the review command directly in
Terminal.app, grant that host application. AppleScript native-window control
also needs **Automation: t3 → Terminal.app**. Do not edit the TCC database.
Verify the actual permission with `python3 scripts/review-kit/v2/mac_capture.py`;
it fails loudly when denied. The versioned host path may change after an update.

## Self-tests and evidence

```sh
uv run --with pyte==0.8.2 --with pillow==12.3.0 python -m unittest discover -s scripts/review-kit/v2 -v
```

Tests cover structural waits, serialized timestamps, recorder segmentation,
negative help assertions, exact persistence, body/cursor acknowledgement timeout,
permission failure, explicit raster geometry, missing-fixture failure reporting,
and executable coverage of every declared scenario. Actual app behavior is
verified by run-all, not by fake callbacks. See [the v3 report](../v3/report.md)
and [small sample index](../v3/sample-index.md) for the measured run and gates.
Full evidence is deliberately kept outside Git. The old v2 validation directory
is historical and must not be mistaken for the v3 run.
