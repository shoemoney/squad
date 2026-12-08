# Round 7 · finishing pass

All eight clips: Squad v0.8.0, offline fixture, recorded 2026-12-02. [Build](build.json), [verification](verification.json), [captions](captions.md).

| Clip | GIF bytes | MP4 bytes | Seconds | R6 delta | Max words | Evidence |
|---|---:|---:|---:|---:|---:|---|
| [hero](media/hero.gif) | 2,530,318 | 998,229 | 20.2 | +1.0 | 15 | [contact](hero/contact.png), [timeline](hero/timeline.json), [measure](hero/measure.json), [scan](hero/credential-scan.json) |
| [guided-start](media/guided-start.gif) | 1,792,041 | 712,965 | 19.4 | +1.4 | 20 | [contact](guided-start/contact.png), [timeline](guided-start/timeline.json), [measure](guided-start/measure.json), [scan](guided-start/credential-scan.json) |
| [chain](media/chain.gif) | 2,106,256 | 844,413 | 21.6 | +0.0 | 15 | [contact](chain/contact.png), [timeline](chain/timeline.json), [measure](chain/measure.json), [scan](chain/credential-scan.json) |
| [themes](media/themes.gif) | 2,313,292 | 1,005,194 | 13.3 | +0.9 | 3 | [contact](themes/contact.png), [timeline](themes/timeline.json), [measure](themes/measure.json), [scan](themes/credential-scan.json) |
| [expert](media/expert.gif) | 1,353,241 | 569,497 | 12.9 | +1.5 | 10 | [contact](expert/contact.png), [timeline](expert/timeline.json), [measure](expert/measure.json), [scan](expert/credential-scan.json) |
| [first-run](media/first-run.gif) | 1,135,664 | 426,312 | 13.4 | +0.2 | 24 | [contact](first-run/contact.png), [timeline](first-run/timeline.json), [measure](first-run/measure.json), [scan](first-run/credential-scan.json) |
| [failure](media/failure.gif) | 1,046,748 | 353,491 | 10.6 | +0.0 | 10 | [contact](failure/contact.png), [timeline](failure/timeline.json), [measure](failure/measure.json), [scan](failure/credential-scan.json) |
| [mcp](media/mcp.gif) | 1,137,210 | 406,023 | 17.1 | +1.0 | 16 | [contact](mcp/contact.png), [timeline](mcp/timeline.json), [measure](mcp/measure.json), [scan](mcp/credential-scan.json) |

The 35-word limit, two-sided reading budget and before-60% named payoff gate remain enforced. Palette-name insets appear directly and hold 2.5 s; spotlight camera moves still ease for 0.4 s. Durations stay within 1.5 s of round six (the requested approximately-one-second bound). [Hold gate](checks/hold-check.json), [crop gate](checks/crop-check.json).

## Scope and provenance

[All reviewer findings](reviewer-response.md), [build/source proof](build-source.json), [product issues](product-bugs.md). The rebuild is byte-identical to the verified round-six application and fixture. The fetched integration has no changes in crates. Hero, chain, failure and MCP retain their round-six raw captures; guided-start, themes, expert and first-run are named retakes. No application code or fixture response text changed.

Every frame carries the offline-fixture/version caption. Cuts remain labelled; no speed changes or frozen output frames. Cards remain opaque throughout 0.4-second moves, over real dimmed/blurred terminal context. Palette-name insets appear directly so all three 2.5-second holds and the new saved notice fit without prolonging the clip. Each clip has one fixed published canvas size; the caption bar stays 1320 px wide.

## Compact framing and source excerpts

Shorter canvases replace the excessive dark vertical space. Live context is a vertical source viewport chosen at blank terminal rows and fitted to the fixed canvas height. The sharp card uses whole original raster excerpts at the declared scale. Tight word excerpts can omit neighbouring complete words, but never partial glyphs. No text is synthesized, retyped, erased or reflowed by the editor.

The two-cell right-edge gate still applies to every published key card and 420 px render. Original source rectangles additionally require two clear pixels on their right and bottom edges to detect clipped glyphs before composition; these internal excerpt boundaries are not the published card edge. Published unzoomed frames require the same two-cell right margin and a two-pixel bottom margin. There are no per-clip crop exemptions. Real UI rules/cursors are distinguished from text. All source windows remain available for inspection.

The guided setup and question/participants cards compare separately named source steps. Its question excerpt starts at “job queue”; the complete submitted prompt is retained in the source. The onboarding card compares real free-scan consent with a working free picker row; its final card combines the complete actual typed @all question with the two separately attributed answers. Captions disclose these comparisons. Historical proven-model ordering is not demonstrated by a fresh profile.

## Reading and timing

Every spotlight keeps the same 35-word maximum and stable hold in [max(2.5 s, words/3), that minimum + 1 s]. Zero-word room shots are not cards: first-run’s key screen lasts the requested 1.5 s, and expert’s initial guided menu lasts 2 s. Hero’s final card holds exactly 4 s; each entry receives more reading time. The explicit roughly-one-second duration allowance is enforced as ±1.5 s against the immutable round-six measurements; actual deltas are in the table.

Each timeline names its payoff. Hero and guided-start use the score/elimination decision, followed by the champion. Chain uses the saved PRD; themes the kept light preview; expert the shortcut strip; first-run the attributed answers; failure the rejection/repair instruction; MCP the findings. All begin at full size before 60% of the measured duration.

## Visual inspection

Inspected all 78 actual contact sheets, one-second key strips and 420 px renders. Final inspected image hashes are recorded in visual-review.json. Theme source consistency is checked separately in [theme-consistency.json](checks/theme-consistency.json); closing the picker naturally rewraps the transcript to full room width while retaining the logical tail position. No physical-phone playback or live-provider quality is claimed.

## Final verification

The complete final command exited 0: [pipeline.log](pipeline.log), [pipeline-exit.json](pipeline-exit.json). All 28 cards pass the reading gate; all 120 crop checks pass. Every credential scan reports zero matches. All 78 inspected image hashes match the final files, and the 24 published GIF/MP4/tape files match their evidence copies. No new application defect was confirmed; the carried-over cosmetic report repetition is documented with its original frame. The release target was cleaned under the build lock: [cleanup.json](cleanup.json). README.md is unchanged by this finishing pass.
