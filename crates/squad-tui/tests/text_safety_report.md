# Text safety verification

Base: `origin/integration/v0.9.0-rc1` at `c82c3b4a`.
Branch: `test/v0.9.0-text-safety`.
Host: reek; memory pressure reported 64% free before builds. Installed the
repository's pinned Rust 1.99.1 toolchain with clippy and rustfmt. Builds use
`CARGO_BUILD_JOBS=6` and `/Users/shoemoney/squad-targets/text`, sequentially.
Fixtures are offline; no provider calls or service changes.

## Fixed defects

- `help_prefix` split ZWJ emoji and omitted truncation markers. It now reserves
  a cell for an ellipsis and clips only at extended grapheme boundaries.
- `shorten_middle` split emoji, flags and combining sequences at both ends.
  Both retained slices now end on grapheme boundaries.
- Startup identifier clipping counted characters rather than terminal cells;
  it now uses the same grapheme-aware clipping helper.
- `wrap_path` returned unbounded lines for long components. It now sanitizes
  controls, marks shortened components, and fits every line to the width.
- Markdown wrapping returned overwide rows when a single grapheme exceeded
  the pane, including at width five where padding leaves one content cell.
  Such graphemes now display an ellipsis without splitting the cluster.
- Direct styled wrapping retained DEL, carriage returns, escape sequences and
  bidi controls. This public boundary now sanitizes unsafe input before layout.
- Editor wrapping allowed oversized tabs/graphemes and bidi controls in
  display cells. It now bounds display cells while retaining source ranges.
- Width accumulation and cursor lookup use saturating arithmetic; empty cursor
  row lists no longer panic. Zero-width summary clipping returns immediately.

## Coverage and limits

`text_safety.rs`: six tests, including 128 Unicode property cases, saved failure
seeds, grapheme-boundary checks for both truncation ends, source-range checks,
style boundaries inside clusters, and Markdown/editor/path/summary widths.

`text_surfaces.rs`: four tests, including 16 Unicode property cases and a table
of CJK, emoji with ZWJ and skin tones, flags, combining marks, RTL and bidi
controls, zero-width characters, tabs/CRLF, ANSI/OSC/C1/control attacks, prompt
and key-hint spoof attempts, empty strings, and 65,536-byte unbroken lines.

Sizes: 80×24, 81×25, 100×30, 120×36, 200×60, 79×23, 40×10, 1×1.
Surfaces: room transcript and structured contest prose, model slugs in the
roster, notices and status/footer rows, composer, guided menus and participant
material, completed/failed result menus, reader, palette query, help filter and
notice, theme-picker labels/notices, key-entry status, scan estimate, model
picker candidates/results/message, readiness failure, and compact/expert menus.
Typed identifiers remain valid fixture identifiers; arbitrary prose does not
replace schema discriminants or IDs. The composer rejects drafts over 32 KB;
the tests assert that rejection, while 64 KB model output still reaches the
other text surfaces.

Assertions reject unsafe buffer symbols and symbols that overrun the terminal
edge. Room checks protect the fixed composer chrome and footer; generated
line counters remain allowed. Truncation checks require visible ellipses when
there is at least one available cell. Width zero returns empty output.
Width policy is the locked unicode-width implementation, not every terminal's
font-dependent rendering of emoji.

The resize test uses an attacking contest and a streaming reply through fifty
seeded random sizes, including all listed sizes. It then compares the restored
120×36 buffer to a fresh render of the same session. Effects are disabled for
this equality check so frame-history-dependent animation is not mistaken for
layout corruption.

Final targeted release run: all ten tests passed. No screen-level defect was
established by the new render fixtures; the full gate found the PTY failure below.

## Render performance

Existing `render_path` benchmark, release build, `RENDER_ENFORCE=1`.
The comparison uses Rust 1.99.1 for both source versions, 400 messages,
2,088,000 source bytes, and 1,000 frames per scenario. Five paired runs alternate
baseline/current order; values below are medians across runs. The baseline was
rebuilt from the integration commit in an archived source directory, and the
current package was explicitly cleaned before rebuilding to avoid shared-target
mtime reuse. Both executables were retained for paired runs.

| Viewport | Scenario | Before mean µs | After mean µs | Before p95 µs | After p95 µs |
|---|---|---:|---:|---:|---:|
| 80×24 | unchanged | 30.203 | 30.075 | 30.542 | 30.792 |
| 80×24 | line | 30.706 | 31.195 | 31.584 | 32.000 |
| 80×24 | page | 31.726 | 31.712 | 32.708 | 32.708 |
| 80×24 | stream | 32.848 | 32.879 | 38.333 | 38.459 |
| 80×24 | theme | 19.379 | 19.457 | 19.791 | 19.875 |
| 140×42 | unchanged | 64.858 | 64.622 | 66.667 | 66.041 |
| 140×42 | line | 65.197 | 65.145 | 66.750 | 67.083 |
| 140×42 | page | 68.942 | 66.381 | 67.959 | 67.958 |
| 140×42 | stream | 54.377 | 57.801 | 62.459 | 63.250 |
| 140×42 | theme | 40.149 | 40.295 | 40.958 | 41.083 |

No observed p95 regression beyond timing noise: the largest median increase
is 1.32%, with overlapping before/after ranges in all scenarios. Mean samples
include scheduler outliers; the full ranges are in `text_safety_perf.json`. Allocations, reallocations and
bytes per frame are identical in every paired scenario. Unchanged frames use
4 allocations plus 6/8 reallocations at 80/140 columns. Parsing remains zero
for unchanged/scroll/theme scenarios and exactly 1,000 passes for streaming.
Every enforced budget passed (8,000 µs p95 and unchanged-frame allocation cap).

## Gate and handoff

Pending final workspace gate. Existing tests have not been weakened or edited.
The earlier targeted `ux_r4_speed` run found two legacy-reference conflicts:
`wrapping_buffers_equal_original_after_resize_theme_and_edit` expects a blank
clipped wide character at width one, while safe layout now shows an ellipsis;
`wrapping_matches_original_for_arbitrary_styled_unicode` compares against a
reference that preserves unsafe controls and overwide graphemes. The reference
contract needs reconciliation with the new safety requirements while retaining
the stronger buffer, sanitization and width assertions.


Full-gate PTY handoff (outside text-helper territory):
`crates/squad-cli/tests/pty.rs:922`,
`no_color_renders_without_colour_and_colour_is_the_default` timed out after 30 s.
Screen: 100×32 NO_COLOR room. Input: start with two offline streaming replies, send
`@all hello` + Enter, wait until both fixture answers appear, then send Ctrl+C
once. The process remains open with “Cancelling work…” and a “Nothing is
running” panel. Capture: `text_safety_pty_failure.txt`.
Suggested fix for the key/lifecycle owner: make idle/active detection agree with
terminal reply completion before showing idle guidance, or make the PTY wait
for the documented terminal/idle state before its quit assertion. Keep the
NO_COLOR and terminal-restoration assertions; do not extend the timeout or drop
the exit check to hide the mismatch. No key, menu, help, theme or screen-layout
code was edited here.
