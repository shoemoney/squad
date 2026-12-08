# Round 9: saved-document reader

The saved reader now stops on the final rendered page, retains useful final lines, and shows a percentage or “100% · End of document”. Page Up/Down use the viewport height; Home/End and g/G go to the boundaries. The footer keeps F1 visible at 80 columns, and reader help lists every boundary key.

`<details>` is presented expanded as a labelled section, with its summary in bold and its Markdown body indented. Other HTML tags disappear while their text remains. Tables use measured cell widths, bold headers and right-aligned numeric cells. A table that cannot fit switches to wrapped **label: value** records. Prose has a 90-column content measure at wide sizes, centred margins, three heading treatments, hanging list continuations and punctuation-aware Unicode word wrapping. Long indivisible strings still wrap by grapheme within the available width. Empty documents have an explicit message; trailing blank presentation rows do not create an empty final page.

This addresses finding 3, the reader portion of finding 5, appendix navigation relevant to finding 9, and presentation in finding 10 of [the independent review](round-9.md). Saved-file payloads, identifier naming, score precision and the placement of participation disclosures remain with the export-writer work. No squad-core export writer was edited here.

## Native comparison

Before captures were retained verbatim from `origin/docs/ux-round-9` (reviewed application `03885b3ea905879b390faa1fba4a21f9ec32167e`). After captures use the same offline modes-a fixture family in separate executions, so dates, generated identifiers, champions and scores can differ. They are native Terminal.app PNGs captured by `scripts/review-kit/v2/mac_capture.py`, paired with text and ANSI; there is no raster substitute. See the [source/binary manifest](r9-reader-evidence/manifest.json). Light uses a matched normal/background/bold Terminal profile, as in the review’s full-light-profile comparison. The embedded Forge comparison uses Dark for a consistent terminal profile; this change does not claim to fix Light’s inherited bold-color dependency.

At 80×24, the reader keeps the local footer visible and uses hanging continuations to distinguish prose from list items. At 120×36, the content stays in a centred 90-column measure rather than stretching across the terminal. Both themes preserve heading hierarchy and numeric alignment. Compared qualitatively with [lazygit](reference-tuis/lazygit/80x24-main.png), [gitui](reference-tuis/gitui/80x24-menu.png) and [k9s](reference-tuis/k9s/80x24-help.png), the improvements are useful content at the boundary, aligned data, and discoverable local navigation. This is a layout/readability comparison, not a font-matched or performance benchmark.

Before: Page Down can leave only the footer.

![Before: blank end page](r9-reader-evidence/before/blank-end.png)

After: the final page and an explicit end cue remain visible.

![After: final tournament page](r9-reader-evidence/after/80x24-dark/tournament/007-reader-end.png)

Before: raw disclosure tags and ragged table columns.

![Before: HTML and table](r9-reader-evidence/before/80x24-dark/forge/reader.png)

After: a labelled, indented section and aligned numeric columns.

![After: section and table](r9-reader-evidence/after/80x24-dark/forge/006-reader-start.png)

The complete matrix below links to the initial reader and final page for Tournament, Forge, Rank and PRD. Every run also records Home, End, g, G, reader help, repeated paging at the end, and terminal restoration.

| Size/theme | Mode | Before | After / final page |
| --- | --- | --- | --- |
| 120x36-dark | bass_ackwards_prd | [PNG](r9-reader-evidence/before/120x36-dark/bass_ackwards_prd/reader.png) | [Read](r9-reader-evidence/after/120x36-dark/bass_ackwards_prd/006-reader-start.png) / [End](r9-reader-evidence/after/120x36-dark/bass_ackwards_prd/007-reader-end.png) |
| 120x36-dark | forge | [PNG](r9-reader-evidence/before/120x36-dark/forge/reader.png) | [Read](r9-reader-evidence/after/120x36-dark/forge/006-reader-start.png) / [End](r9-reader-evidence/after/120x36-dark/forge/007-reader-end.png) |
| 120x36-dark | rank | [PNG](r9-reader-evidence/before/120x36-dark/rank/reader.png) | [Read](r9-reader-evidence/after/120x36-dark/rank/006-reader-start.png) / [End](r9-reader-evidence/after/120x36-dark/rank/007-reader-end.png) |
| 120x36-dark | tournament | [Review fault: 80×24 Dark](r9-reader-evidence/before/blank-end.png) | [Read](r9-reader-evidence/after/120x36-dark/tournament/006-reader-start.png) / [End](r9-reader-evidence/after/120x36-dark/tournament/007-reader-end.png) |
| 120x36-light | bass_ackwards_prd | [PNG](r9-reader-evidence/before/120x36-light-matched/bass_ackwards_prd/reader.png) | [Read](r9-reader-evidence/after/120x36-light/bass_ackwards_prd/006-reader-start.png) / [End](r9-reader-evidence/after/120x36-light/bass_ackwards_prd/007-reader-end.png) |
| 120x36-light | forge | [PNG](r9-reader-evidence/before/120x36-light-matched/forge/reader.png) | [Read](r9-reader-evidence/after/120x36-light/forge/006-reader-start.png) / [End](r9-reader-evidence/after/120x36-light/forge/007-reader-end.png) |
| 120x36-light | rank | [PNG](r9-reader-evidence/before/120x36-light-matched/rank/reader.png) | [Read](r9-reader-evidence/after/120x36-light/rank/006-reader-start.png) / [End](r9-reader-evidence/after/120x36-light/rank/007-reader-end.png) |
| 120x36-light | tournament | [Review fault: 80×24 Dark](r9-reader-evidence/before/blank-end.png) | [Read](r9-reader-evidence/after/120x36-light/tournament/006-reader-start.png) / [End](r9-reader-evidence/after/120x36-light/tournament/007-reader-end.png) |
| 80x24-dark | bass_ackwards_prd | [PNG](r9-reader-evidence/before/80x24-dark/bass_ackwards_prd/reader.png) | [Read](r9-reader-evidence/after/80x24-dark/bass_ackwards_prd/006-reader-start.png) / [End](r9-reader-evidence/after/80x24-dark/bass_ackwards_prd/007-reader-end.png) |
| 80x24-dark | forge | [PNG](r9-reader-evidence/before/80x24-dark/forge/reader.png) | [Read](r9-reader-evidence/after/80x24-dark/forge/006-reader-start.png) / [End](r9-reader-evidence/after/80x24-dark/forge/007-reader-end.png) |
| 80x24-dark | rank | [PNG](r9-reader-evidence/before/80x24-dark/rank/reader.png) | [Read](r9-reader-evidence/after/80x24-dark/rank/006-reader-start.png) / [End](r9-reader-evidence/after/80x24-dark/rank/007-reader-end.png) |
| 80x24-dark | tournament | [Review fault: 80×24 Dark](r9-reader-evidence/before/blank-end.png) | [Read](r9-reader-evidence/after/80x24-dark/tournament/006-reader-start.png) / [End](r9-reader-evidence/after/80x24-dark/tournament/007-reader-end.png) |
| 80x24-light | bass_ackwards_prd | [PNG](r9-reader-evidence/before/80x24-light-matched/bass_ackwards_prd/reader.png) | [Read](r9-reader-evidence/after/80x24-light/bass_ackwards_prd/006-reader-start.png) / [End](r9-reader-evidence/after/80x24-light/bass_ackwards_prd/007-reader-end.png) |
| 80x24-light | forge | [PNG](r9-reader-evidence/before/80x24-light-matched/forge/reader.png) | [Read](r9-reader-evidence/after/80x24-light/forge/006-reader-start.png) / [End](r9-reader-evidence/after/80x24-light/forge/007-reader-end.png) |
| 80x24-light | rank | [PNG](r9-reader-evidence/before/80x24-light-matched/rank/reader.png) | [Read](r9-reader-evidence/after/80x24-light/rank/006-reader-start.png) / [End](r9-reader-evidence/after/80x24-light/rank/007-reader-end.png) |
| 80x24-light | tournament | [Review fault: 80×24 Dark](r9-reader-evidence/before/blank-end.png) | [Read](r9-reader-evidence/after/80x24-light/tournament/006-reader-start.png) / [End](r9-reader-evidence/after/80x24-light/tournament/007-reader-end.png) |

All 16 cases passed the [capture audit](r9-reader-evidence/audit.json).

![After: bounded measure in Light at 120×36](r9-reader-evidence/after/120x36-light/tournament/006-reader-start.png)

## Verification

Two properties cover arbitrary row counts/requested offsets/viewport heights and actual rendered documents over random lengths, widths and heights. Focused tests cover HTML summaries and body text, expanded-section streaming equivalence, narrow stacked tables, numeric alignment, header styling, hanging list continuations and attached punctuation. Reader key dispatch is tested with a laid-out long document, including Shift+G, while existing menu/return/help assertions remain in place. The Enter-only PTY journeys require the new Enter/q, Home/End and F1 footer controls, then verify that Enter leaves the reader; their timeouts and provider/chain assertions are unchanged. A setup-help PTY readiness predicate now waits for the same selected model row and detail text that its existing assertions require, preventing a picker-header paint from satisfying the wait early.

Three snapshot diffs were read before acceptance: aligned Markdown table headers and hanging continuations in Nancy and Survey. The generic chrome/text wrapper retains its prior Unicode equivalence contract; document wrapping is applied by Markdown layout.

The exact final gate passed with exit code 0 on `deb52a10e89f7da0f085b5d1e40a6ce6ef6f9d1b`, after merging integration `32708bc09c08b7e795672f448b638e2a476ed84e`. See the [verification record](r9-reader-evidence/final-gate.json), [complete gate log](r9-reader-evidence/final-gate.log.gz) and [52 passing CLI PTY checks](r9-reader-evidence/pty-controls.log.gz). Existing ignored manual/release-budget tests remain unchanged.

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Reproduce the native matrix after building the app and fixture with `review-state`:

```sh
CARGO_TARGET_DIR="$HOME/squad-targets/r9-reader" CARGO_BUILD_JOBS=8 \
  cargo build -p squad-cli --features review-state --bins --example mock_openrouter
python scripts/review-kit/r9_reader.py \
  --binary "$HOME/squad-targets/r9-reader/debug/squad" \
  --output /tmp/r9-reader-captures
```

The driver uses private data/settings, synthetic fixture credentials and loopback provider endpoints. Private fixture state is removed after each run. The build target is removed after the final checks.
