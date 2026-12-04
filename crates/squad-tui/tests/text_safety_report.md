> 📚 Historical record (2026-12-02); describes the project as it was then. For current guidance see [the living documentation](../README.md).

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

`text_surfaces.rs`: four tests, configured for 16 Unicode property cases and a table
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
there is at least one available cell. The clipping helpers return empty output for a zero-cell budget.
Width policy uses the locked unicode-width implementation per extended grapheme,
matching Ratatui's buffer writer rather than whole-string ligature compression.
It cannot enforce every terminal's font-dependent rendering of emoji.

The resize test uses an attacking contest and a streaming reply through fifty
seeded random sizes, including all listed sizes. It then compares the restored
120×36 buffer to a fresh render of the same session. Effects are disabled for
this equality check so frame-history-dependent animation is not mistaken for
layout corruption.

The original ten tests passed in release and in the full workspace gate. Later physical-column and property extensions found the two menu failures below.

## Render performance

Existing `render_path` benchmark, release build, `RENDER_ENFORCE=1`.
The comparison uses Rust 1.99.1 for both source versions, 400 messages,
2,088,000 source bytes, and 1,000 frames per scenario. Ten paired runs alternate
baseline/current order; values below are medians across runs. The baseline was
rebuilt from the integration commit in an archived source directory, and the
current package was explicitly cleaned before rebuilding to avoid shared-target
mtime reuse. Both executables were retained for paired runs.

| Viewport | Scenario | Before mean µs | After mean µs | Before p95 µs | After p95 µs |
|---|---|---:|---:|---:|---:|
| 80×24 | unchanged | 29.715 | 29.809 | 30.709 | 30.770 |
| 80×24 | line | 30.342 | 30.417 | 31.625 | 31.687 |
| 80×24 | page | 31.293 | 31.294 | 32.499 | 32.709 |
| 80×24 | stream | 32.478 | 32.364 | 38.187 | 38.084 |
| 80×24 | theme | 19.187 | 19.142 | 19.812 | 19.750 |
| 140×42 | unchanged | 62.466 | 64.355 | 64.396 | 66.646 |
| 140×42 | line | 62.870 | 64.793 | 65.188 | 67.396 |
| 140×42 | page | 64.070 | 65.744 | 66.272 | 68.354 |
| 140×42 | stream | 52.498 | 53.852 | 59.625 | 61.583 |
| 140×42 | theme | 38.800 | 39.939 | 39.958 | 41.208 |

No p95 regression distinguishable from the observed run noise: the largest
median increase is 3.49%, with overlapping ranges in every scenario and paired
changes of both signs. Small changes cannot be excluded on this shared host.
All allocation/reallocation/byte counters match, all parse-count assertions pass,
and every enforced 8,000 µs p95 / unchanged-frame allocation budget passes.
`text_safety_perf.json` retains ranges; `text_safety_perf_samples.jsonl` retains
all 200 scenario samples from ten balanced before/after pairs. Both executables
use Rust 1.99.1; baseline is `c82c3b4a`, final helper code is `b8fda6e2`.

## Gate and handoff

The exact workspace gate completed at `9bb17f83`: formatting and workspace
Clippy passed; tests failed in three targets: CLI `pty`, TUI `palette`, and TUI
`ux_r4_speed`. All ten original new tests passed in that full run. Existing tests
and snapshots have not been weakened or edited. The subsequent contextual-width
and residual-cell fixes were verified separately with targeted checks; the full
workspace test suite was not repeated after those final fixes.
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


Additional fixed helper defects found by physical-column checks:
- `لا` and several other script-specific ligatures have whole-string widths that
  differ from the sum of graphemes Ratatui writes. Prefix/middle/summary clipping
  and path wrapping now use shared `text::display_width`, with an ASCII fast
  path and saturating Unicode accumulation. Word wrapping and cached code-row
  measurements use the same policy, including saturating tab bounds.
- The final buffer defence previously retained newlines/tabs because the
  general Markdown sanitizer permits them. Unsafe residual cells now become a
  single replacement glyph, so neither controls nor multi-column remnants can
  overwrite adjacent cells. Complete strings remain sanitized before layout.

`text_cell_columns.rs` adds five passing tests against the actual buffer writer,
including Arabic, Hebrew, Buginese, Lisu, Tifinagh, Old Turkic, emoji, halfwidth
Katakana sound marks, a protected adjacent column, residual control cells,
cached code resizing, and oversized Indic-cluster cursor metadata. The first
three failed before the fixes: `لا` occupied two cells at budget one; `ꓹꓼ` did
the same in a path component; the cell sanitizer retained a raw newline.

Menu handoff (outside helper territory): `text_menu_handoff.rs` is an active
failing regression, with no ignore or weakened assertion. Screen: 80×24 grouped
menu, icon `•`, label `"لا"` repeated 32 times, price `$1.00`, compact mode.
Actual: the line ends in ` · $`; the rest of the price disappears with no
ellipsis. Capture: `text_safety_menu_failure.txt`. Suggested fix: use shared
`text::display_width` for private `compact_text`/`icon_row` fit decisions and
padding, retaining grapheme clipping. Keep the full price, wrap it, or disclose
its omission. Do not edit the test to accept the silent clipping.

Palette handoff: `palette_draws_only_its_own_rectangle_and_snapshot` in
`crates/squad-tui/tests/palette.rs:821` expects `1 of 174`, while the current
inventory renders `1 of 175`. The snapshot diff contains only this count change.
Confirm the intended inventory and reconcile the snapshot without weakening the
rectangle-preservation assertions. This is unrelated to the text-helper edits.


Final check summary at `b8fda6e2`:
- Formatting and `cargo clippy --workspace --all-targets -- -D warnings` pass.
- `text_safety`: 6 passed; `text_cell_columns`: 5 passed.
- `text_surfaces`: 3 passed, 1 failed in expert menu rendering.
- `text_menu_handoff`: 1 failed in grouped menu rendering.
- All 16 existing Markdown regressions pass on the final helper code. The
  render-path allocation/cache regression passed during targeted verification;
  final release benchmarks rechecked allocation and parse-count budgets.
- The full workspace gate above predates the final contextual-width and buffer
  hardening. It was run once as requested; there is no clean full-workspace verdict.

The final cell-width policy also includes Ratatui's extra cells for halfwidth
Katakana dakuten/handakuten. The buffer writer demonstrated `ｶﾞ` taking three
cells at a two-cell budget before this fix. Source clipping, wrapping and cursor
metadata now share that policy. An oversized eight-base Indic conjunct also
keeps the ellipsis's actual one-cell width in its cursor metadata.

Additional expert-menu handoff: the saved case in
`text_surfaces.proptest-regressions` leaves U+3F5B0 (two cells) at column 99 of a
100×30 expert menu. This is the failure in
`arbitrary_content_on_major_room_surfaces`; no assertion was removed or relaxed.
Capture: `text_safety_expert_failure.json`, including the escaped input, rendered
rows, location and measured width. Suggested fix: route expert menu rows through
safe grapheme layout and use the shared written-cell measurements, so a two-cell
glyph wraps or becomes an ellipsis before a one-cell remainder. The expert menu
currently renders directly through Paragraph wrapping; that code was not edited.

Composer chrome checks allow intentional recipient/line-counter changes by
comparing the full caption to a clean session with the same user draft. The fixed
title and footer remain separately protected. Cases include a valid `@alpha`
draft and a forged input-title string, alongside the hostile-content corpus.

Remaining failures are preserved for the menu/key/test-inventory owners.
No menus, key handling, help, theme or screen layout implementation was edited.


Final result: fourteen new tests pass and two menu regressions remain failing.
The latter are the grouped-price check and the expert-menu property check, with
reproduction data preserved. No test was ignored or weakened to obtain a pass.

Build cleanup: `/Users/shoemoney/squad-targets/text` was removed and its absence
verified. The temporary baseline source archive and benchmark executables were
also removed. Benchmark samples and captures are retained in this directory.
