# round-4 · fresh candidate recording; visual inspection complete

All clips are offline fixtures, with an unzoomed permanent caption. Camera moves are labelled “zoom”; every removed wait is labelled TIME CUT with its measured duration. No playback speed changes. [Build](build.json).

| Clip | GIF bytes | MP4 bytes | Dimensions | GIF / MP4 seconds | GIF / MP4 frames | MP4 fps | Evidence |
|---|---:|---:|---|---:|---:|---:|---|
| [hero](media/hero.gif) | 5,313,568 | 2,366,507 | 1320 × 964 | 21.20 / 21.20 | 211 / 212 | 10 | [contact](hero/contact.png), [measure](hero/measure.json), [edits](hero/timeline.json), [scan](hero/credential-scan.json) |
| [guided-start](media/guided-start.gif) | 2,335,618 | 999,885 | 1320 × 964 | 13.80 / 13.80 | 132 / 138 | 10 | [contact](guided-start/contact.png), [measure](guided-start/measure.json), [edits](guided-start/timeline.json), [scan](guided-start/credential-scan.json) |
| [chain](media/chain.gif) | 5,573,987 | 2,353,928 | 1320 × 964 | 25.40 / 25.40 | 232 / 254 | 10 | [contact](chain/contact.png), [measure](chain/measure.json), [edits](chain/timeline.json), [scan](chain/credential-scan.json) |
| [themes](media/themes.gif) | 4,789,345 | 1,701,295 | 1320 × 964 | 12.80 / 12.80 | 128 / 128 | 10 | [contact](themes/contact.png), [measure](themes/measure.json), [edits](themes/timeline.json), [scan](themes/credential-scan.json) |
| [expert](media/expert.gif) | 1,441,709 | 670,013 | 1320 × 964 | 7.40 / 7.40 | 74 / 74 | 10 | [contact](expert/contact.png), [measure](expert/measure.json), [edits](expert/timeline.json), [scan](expert/credential-scan.json) |
| [first-run](media/first-run.gif) | 2,886,334 | 1,253,406 | 1320 × 964 | 14.40 / 14.40 | 144 / 144 | 10 | [contact](first-run/contact.png), [measure](first-run/measure.json), [edits](first-run/timeline.json), [scan](first-run/credential-scan.json) |
| [failure](media/failure.gif) | 1,938,815 | 968,783 | 1320 × 964 | 14.90 / 14.90 | 148 / 149 | 10 | [contact](failure/contact.png), [measure](failure/measure.json), [edits](failure/timeline.json), [scan](failure/credential-scan.json) |
| [mcp](media/mcp.gif) | 1,839,861 | 765,949 | 1320 × 964 | 15.70 / 15.70 | 151 / 157 | 10 | [contact](mcp/contact.png), [measure](mcp/measure.json), [edits](mcp/timeline.json), [scan](mcp/credential-scan.json) |

Phone checks: full-size key PNGs and 420 px derivatives accompany each clip. Inspect those and every contact/strip before marking visual review complete. See [known limitations](limitations.md) for the observed build behavior and unexercised cases.

[Captions](captions.md).

[Reviewer finding response](preparation.md).

[Retained product issues](product-bugs.md).

[Artifact verification](verification.json).

[Visual inspection record](visual-review.md).

MCP: [all progress events](mcp/mcp-progress.jsonl), [actual saved report](mcp/job-queue-review.md).

Chain: [actual saved PRD](chain/saved-report.md).

## Acceptance and provenance

[Dry-run index](../round-4-dryrun/index.md). Final footage is fresh from candidate **b61e2dde**, after **21763480** passed the requested ancestor check at 11:30 UTC. The wait began at 10:59 UTC and did not time out. [Exact source and fixture differences](candidate-source.json), [release build](release-build.log). No production application code was changed for these captures.

**Crop gate: 88 images, zero failures.** [Full check](checks/crop-check.json), [safe/unsafe gate self-test](checks/crop-gate-self-test.json), [fixture line lengths](checks/fixture-line-lengths.json). All eight credential scans are zero, with every GIF and MP4 frame OCR-scanned; no real key was loaded. All GIFs are below 8 MB and use 10 fps sampling, including chain; all MP4s are 10 fps. The shorter 7.4-second expert clip follows the round-four brief.

Viewed every one of the 8 contacts, 23 strips and 36 phone derivatives, including the optimized-GIF samples. [Image hashes](visual-review.json), [what was readable at 420 px](visual-review.md). Nonfixture descriptions and footer text are shown unzoomed; punch-in windows contain whole payoff lines. The caption remains unzoomed and each camera move says “zoom.” Every removed wait is measured and labelled; no silent speed changes.

[All per-clip story/reviewer changes](preparation.md). Guided-start and chain did not need wait cuts with this fixture pace; no cut was invented. The free setup profile starts with zero proven models, so proven ordering is not claimed. Nothing was left unrecorded. Nancy is deliberately omitted from chain under the revised brief.

## Still wrong in the app

- The theme picker covers the end of the wait-status row while answers arrive. The transcript itself re-wraps correctly. [Unzoomed frame](themes/marks/everforest.png).
- The expanded attack transcript still prints a literal `###` heading. [Unzoomed frame](expert/steps/attack-result.png).

[Product-bug details](product-bugs.md). [Seven polish-f checks and prior fixes](fix-verification.md). These defects remain in the uncropped source frames and unzoomed portions of the clips; they were not repaired with application-code changes.

[Recording target cleanup](cargo-clean.log): cargo clean succeeded; `/data/cache/targets/recordings` was removed after recordings and checks completed.
