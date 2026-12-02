# Round-four recipe preparation

All 26 findings in `origin/review/recordings-r3-codex:docs/reports/recordings-review/round-3-codex.json` were read. This is a blocked rehearsal on application integration a3a15aac, not round-four publication or acceptance of polish-f.

The compact recipe is 1320 px wide, DejaVu Sans Mono 32, padding 48, LetterSpacing 0: the real room reports **63 × 25 cells**. A second actual preflight reports **66 × 27**. Both are rejected by the application's hard 80 × 24 minimum (`crates/squad-tui/src/layout.rs:4`). No application code or minimum was changed. Wider footage was not substituted. The room gate blocks hero, guided-start, chain, themes and expert immediately, and first-run before its required first question. Those six stories remain unexercised.

| Findings | Prepared response | What remains to verify |
|---|---|---|
| 1–3 hero | Ready question at Show; actual expanded entries held two seconds each before delayed blind ballots; complete score/elimination view; four-second result; Now what endpoint. No zoom. | Entire compact sequence is blocked by the room minimum, so the entry navigation and payoff layout are not claimed to work yet. |
| 4–5 guided-start | 2.5-second participant hold; shortened complete answer held five seconds; labelled model-wait cut. | Compact menu, participant and reader layout blocked. |
| 6–7 chain | Attack → visible stale-worker finding → fenced patch → PRD title and Definition of done. Nancy omitted. Shorter admission holds gated on a ready quote; no magnification. | Entire story blocked; PRD paging/layout must be tested on a compatible candidate. |
| 8–11 product text | Do not conceal duplicate Overview or cache paths with a crop. Polish-f is an application dependency. | No claim that polish-f is present. |
| 12–14 themes | Three contrasting palettes, including a light palette, each held two seconds; asynchronous answers behind picker; final keep confirmation. | Compact picker navigation, light palette and re-wrapping need a compatible room. |
| 15–16 expert | Guided → Ctrl+G → whole compact strip → invoke Blow it up and open its result → Ctrl+G back. Target six to eight seconds. | Real runtime and compact strip layout remain blocked. |
| 17–18 free consent | First-run fixture has synthetic account credits so the consent step is offered; choose `f` only. Failure uses a free-only account, whose existing wizard auto-scans. No paid calls. | First-run is blocked before its final question; polish-f's Free scan wording is not assessed. |
| 19–23 wizard/recovery | No camera cropping; visible masked replacement; labelled measured scan cut; repaired picker hold. First-run continues to a short first question/answer. | Repaired picker currently ellipsizes its descriptions at 63 columns: retained as a visual layout failure. |
| 24 MCP wording | Preserve the exact actual stage notifications and request `rounds: 2`; keep their transcript. | Current app still calls five attack/revision stages rounds. Await polish-f; do not relabel them in the client. |
| 25–26 MCP result | Wrap client output at 44 characters. Label the removed sparse wait. Actual saved report excerpt contains its title, first finding, first evidence and basename; hold five seconds. No zoom. | Inspect the actual contact, all moment strips and phone renders before accepting this rehearsal. |

The new `recording-compact` fixture retains distinct 9/8/6 scores and concrete queue plans. Plan lines, finding titles, critiques and mitigation strings are at most 38 characters (below the requested approximately 44). `wizard-recording-compact` adds the short first-question response without changing real providers. The older showcase fixture and public round-three media remain unchanged.

`record-all.sh <binary> 4-dryrun` now emits all eight resolved tapes, exercises 63/66-column preflights, and, if the room is blocked, continues with the independent wizard-repair and MCP stories. It writes a failed verification/crop result and exits nonzero instead of presenting two clips as a complete set. On a candidate that supports the narrow room it attempts all eight.

`checks/crop-check.json` checks full-size key frames and every 420 px derivative with Tesseract word boxes. All text must leave at least two character cells at the right and bottom. Any zoom key frame must exist and is checked too. A visual application-layout veto prevents a geometric margin pass from approving app-rendered ellipses or truncated content. Synthetic self-tests prove safe text passes and right/bottom edge text fails; those tests are not candidate footage. The current recipe uses zero zooms, so neither text nor controls are hidden by a camera crop.

The rehearsal is pinned to a3a15aac88084c24bdaaec8bdea6d5c99b111729, merged as 3ddfb5f2. Integration advanced again during preparation; this is not an automatic authorization to publish round four. The later observed 915dec5c also retains MIN_WIDTH = 80.
