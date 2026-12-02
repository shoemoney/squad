# round-4-dryrun · pipeline dry run; not for review or publication

All clips are offline fixtures, with an unzoomed permanent caption. Camera moves are labelled “zoom”; every removed wait is labelled TIME CUT with its measured duration. No playback speed changes. [Build](build.json).

| Clip | GIF bytes | MP4 bytes | Dimensions | GIF / MP4 seconds | GIF / MP4 frames | MP4 fps | Evidence |
|---|---:|---:|---|---:|---:|---:|---|
| [hero](media/hero.gif) | 5,343,173 | 2,389,249 | 1320 × 964 | 21.20 / 21.20 | 210 / 212 | 10 | [contact](hero/contact.png), [measure](hero/measure.json), [edits](hero/timeline.json), [scan](hero/credential-scan.json) |
| [guided-start](media/guided-start.gif) | 2,212,345 | 936,465 | 1320 × 964 | 13.80 / 13.80 | 138 / 138 | 10 | [contact](guided-start/contact.png), [measure](guided-start/measure.json), [edits](guided-start/timeline.json), [scan](guided-start/credential-scan.json) |
| [chain](media/chain.gif) | 5,372,455 | 2,321,348 | 1320 × 964 | 25.40 / 25.40 | 228 / 254 | 10 | [contact](chain/contact.png), [measure](chain/measure.json), [edits](chain/timeline.json), [scan](chain/credential-scan.json) |
| [themes](media/themes.gif) | 5,407,484 | 1,964,940 | 1320 × 964 | 12.80 / 12.80 | 128 / 128 | 10 | [contact](themes/contact.png), [measure](themes/measure.json), [edits](themes/timeline.json), [scan](themes/credential-scan.json) |
| [expert](media/expert.gif) | 1,466,930 | 743,039 | 1320 × 964 | 7.40 / 7.40 | 73 / 74 | 10 | [contact](expert/contact.png), [measure](expert/measure.json), [edits](expert/timeline.json), [scan](expert/credential-scan.json) |
| [first-run](media/first-run.gif) | 2,995,785 | 1,304,669 | 1320 × 964 | 14.60 / 14.60 | 143 / 146 | 10 | [contact](first-run/contact.png), [measure](first-run/measure.json), [edits](first-run/timeline.json), [scan](first-run/credential-scan.json) |
| [failure](media/failure.gif) | 1,931,505 | 955,964 | 1320 × 964 | 14.90 / 14.90 | 147 / 149 | 10 | [contact](failure/contact.png), [measure](failure/measure.json), [edits](failure/timeline.json), [scan](failure/credential-scan.json) |
| [mcp](media/mcp.gif) | 1,827,911 | 780,212 | 1320 × 964 | 15.80 / 15.80 | 149 / 158 | 10 | [contact](mcp/contact.png), [measure](mcp/measure.json), [edits](mcp/timeline.json), [scan](mcp/credential-scan.json) |

Phone checks: full-size key PNGs and 420 px derivatives accompany each clip. Inspect those and every contact/strip before marking visual review complete. See [known limitations](limitations.md) for the observed build behavior and unexercised cases.

[Captions](captions.md).

[Reviewer finding response](preparation.md).

[Retained product issues](product-bugs.md).

[Artifact verification](verification.json).

MCP: [all progress events](mcp/mcp-progress.jsonl), [actual saved report](mcp/job-queue-review.md).

Chain: [actual saved PRD](chain/saved-report.md).

## Phone and boundary acceptance

[88 image checks: PASS](checks/crop-check.json). All eight GIFs are under 8 MB. All GIF encodes use 10 fps sampling; MP4s are 10 fps. [Phone inspection and precise scope](visual-review.md). [Short fixture line measurements](checks/fixture-line-lengths.json). Credential scans are zero for every clip.

## Still wrong in the app

This rehearsal uses pre-polish-f application commit aa4c908c. Cache paths, duplicate Overview, consent copy, clipped theme backdrop, raw Markdown status headings, two hint rows and old MCP stage wording remain visible. [Each issue and its unzoomed frame](product-bugs.md). These are not camera fixes; the final round will use a new build.
