> 📚 Historical record (2026-12-02); describes the project as it was then. For current guidance see [the living documentation](../performance.md).

# Offline review kit

**Current wick runner:** [executable v3 journeys](v2/README.md) — one command,
all recovery/setup cases, both sizes, key/lifecycle matrices and a real 64 KiB
session. The Linux/X11 instructions below describe the original backend.

Run from the repository root on dev3. No build or model call is made during review.
The release binary and Rust fixture provider were built once from commit
`672cb9a45abe1770c0e637f1328fff47fa797a8a` with six Cargo jobs.
Their paths and SHA-256 hashes are in `scripts/review-kit/pin.json`.
They live in `/data/review-kit/bin/`; keep those files when cleaning Cargo output.
Another machine needs copies of both binaries (Linux x86-64), or a separate native build.
For a candidate, pass `--source-commit SHA --binary PATH --provider PATH`; the manifest records that source and both binary hashes. Use `REVIEW_KIT_BINARY` and `REVIEW_KIT_PROVIDER` to override.

## Commands

| Tool | One command | What to inspect |
|---|---|---|
| Offline driver and synchronized recorder | `scripts/review-kit/drive.sh large-32k --size 80x24 --theme dark` | Each key's PNG, text, ANSI, latency, HTTP status and original cast |
| Interactive review | `scripts/review-kit/drive.sh happy --attach` | The app's final decision menu; Ctrl+B then D finishes the recording |
| Pixel diff | `scripts/review-kit/diff.sh before.png after.png diff.png` | Exact changed pixels; different dimensions are reported without resizing |
| Folder diff | `scripts/review-kit/diff-dir.sh before/ after/ diffs/` | Markdown table, missing files and per-frame diff images |
| Contrast | `python3 scripts/review-kit/contrast.py` | All 19 themes, emitted RGB pairs and flagged thresholds |
| Scenario list | `scripts/review-kit/drive.sh --list` | Available scripted journeys |

Requirements: Python 3, tmux, xterm, xdotool, ImageMagick (`import`, `compare`,
`identify`), Linux `unshare`, `ip`, `setpriv`, passwordless sudo and an X11 desktop
(`DISPLAY=:1` by default). Existing repo capture method: private tmux, fixed
DejaVu Sans Mono 10pt xterm, direct ImageMagick window capture. No browser needed.
If the pinned binaries are missing, restore them from dev3 rather than rebuilding
while reviewing. If dependencies are missing, install their distro packages.

Both provider and app run as the invoking user in a new network namespace with
only loopback enabled. A clean child environment, private HOME/config/data and
`--env-file /dev/null` prevent loading credentials. No `.env` is read. Provider
responses use the existing `mock_openrouter` mode contracts, with a loopback
adapter for failures, context metadata and synthetic plan size. All quoted prices
are synthetic. No local or remote model runs.

## Scenarios

| Name | Journey |
|---|---|
| happy | Tournament to result menu |
| large-32k | At least 32 KiB saved result → Blow it up → Patch the holes → Negative Nancy → Write the PRD |
| large-64k | Same journey with at least 64 KiB saved result |
| large-74k | Same journey with at least 74 KiB saved result |
| auth-401 | Synthetic HTTP 401 during contest |
| rate-429 | Synthetic HTTP 429 with one-second Retry-After |
| timeout-504 | Synthetic HTTP 504 during contest |
| context-refused | 1,024-token metadata versus large plan/context |
| save-failed | Read-only result directory while saving |
| disconnect-resume | Dropped provider connection, kill own app, resume same data with healthy provider |
| cancelled-contest | Delayed provider, stop contest, capture remaining choices |

Fixtures contain only synthetic prose, exactly 32,768, 65,536 and 75,776 bytes.
Candidate plans use bounded prefixes that fit the unchanged 32 KiB tournament entry allowance. The 74 KiB case also returns valid 1,024-byte ranking critiques; the full saved report crosses 74 KiB. Before follow-ups, the driver verifies accepted entries, zero forfeiture messages and the actual saved-file size. `large-result-proof.json` records both plan and report bytes. No data is injected into SQLite. Compatible/incompatible rosters are checked in alongside them.

## Evidence and timing

Default outputs are `/data/review-kit/runs/<scenario>-<date-time>/`. `--output DIR`
chooses a new directory; existing output is never overwritten. `state/` retains
only disposable review data. `requests.json` records paths/statuses, never bodies
or authorization. `events.jsonl` states the binary hash, source pin, geometry,
font, key dispatch, capture timestamp and settling measurements.

`session.cast` is native asciinema v2, written directly from tmux's raw PTY output.
Play it with `asciinema play PATH/session.cast`. The cast event time and JSON `t`
are seconds since the same Python `time.monotonic()` origin (CLOCK_MONOTONIC),
recorded in the manifest. No replay-derived PNG is substituted for a screenshot.
Settling requires identical pane text and SGR for 0.4 seconds; it is sampled every
25 ms, with a 15-second cap. Timers/animations may never settle: those rows say
`settled:false` and have null latency. Latency includes tmux input dispatch and
stability confirmation, not pixel scanout or physical keyboard latency.

Small committed samples keep one final 80×24 PNG/text per scenario. Full runs and
casts remain on dev3. A nonzero driver exit preserves the actual last screen and
records the unreached expectation; do not interpret that as a successful journey.
See [findings.md](findings.md) for observed limitations.

## Human checks

A real macOS terminal still needs a native binary and Jeremy's terminal/font,
scale, TERM, cell geometry and tmux status recorded. Check clipboard contents,
emoji width, shortcuts and Retina legibility there. Orca and VoiceOver need human
reading/focus tasks and live announcement checks. This kit does not provide those.
Matched lazygit/k9s/btop/helix/gitui/yazi reference captures also remain separate
work. Terminal default colours and DIM are conditional in the contrast report;
rerun with the actual terminal values before making accessibility claims.

Next: run `happy` (recommended), inspect committed samples, or stop. In an attached
review, use the displayed app choices; Ctrl+B then D returns and cleans up.

Validate an existing recording without opening it:
`python3 scripts/review-kit/check-output.py /data/review-kit/happy-v3`.
It checks cast v2, shared clock origin, ordered timestamps, every PNG/text/ANSI
file and capture timestamps within the cast. The 11 sample runs and additional
140×42 Dracula happy run passed. Self image/folder comparisons reported zero
changed pixels. Shellcheck, Bash syntax and Python compilation passed.

## Executable v3 journeys

See [current commands and assertions](v2/README.md), [v3 report](v3/report.md),
and [small sample index](v3/sample-index.md). Bulky evidence stays outside Git.
