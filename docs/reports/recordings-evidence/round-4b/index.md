# round-4b · live-context spotlights

Same binary, fixture and exact raw captures as [round 4](../round-4/index.md). No new takes. [Build](build.json).

| Clip | GIF bytes | MP4 bytes | Seconds | FPS | Evidence |
|---|---:|---:|---:|---:|---|
| [hero](media/hero.gif) | 5,559,142 | 2,474,467 | 18.3 | 10 | [contact](hero/contact.png), [measure](hero/measure.json), [timeline](hero/timeline.json), [scan](hero/credential-scan.json) |
| [guided-start](media/guided-start.gif) | 3,087,500 | 1,322,339 | 13.8 | 10 | [contact](guided-start/contact.png), [measure](guided-start/measure.json), [timeline](guided-start/timeline.json), [scan](guided-start/credential-scan.json) |
| [chain](media/chain.gif) | 6,724,056 | 2,946,236 | 25.4 | 10 | [contact](chain/contact.png), [measure](chain/measure.json), [timeline](chain/timeline.json), [scan](chain/credential-scan.json) |
| [themes](media/themes.gif) | 7,474,448 | 2,373,135 | 12.8 | 10 | [contact](themes/contact.png), [measure](themes/measure.json), [timeline](themes/timeline.json), [scan](themes/credential-scan.json) |
| [expert](media/expert.gif) | 2,714,937 | 1,213,015 | 7.4 | 10 | [contact](expert/contact.png), [measure](expert/measure.json), [timeline](expert/timeline.json), [scan](expert/credential-scan.json) |
| [first-run](media/first-run.gif) | 3,682,282 | 1,584,230 | 14.4 | 10 | [contact](first-run/contact.png), [measure](first-run/measure.json), [timeline](first-run/timeline.json), [scan](first-run/credential-scan.json) |
| [failure](media/failure.gif) | 2,371,434 | 1,045,504 | 14.9 | 10 | [contact](failure/contact.png), [measure](failure/measure.json), [timeline](failure/timeline.json), [scan](failure/credential-scan.json) |
| [mcp](media/mcp.gif) | 1,662,773 | 817,735 | 15.7 | 10 | [contact](mcp/contact.png), [measure](mcp/measure.json), [timeline](mcp/timeline.json), [scan](mcp/credential-scan.json) |

Whole source strips are spotlighted over the same live frame at 30% brightness with a light blur. Cards occupy 90% of the width and at least 40% of terminal height. Short payoffs include neighbouring whole source strips at their own fit scales; their source rectangles and scales are recorded. No text is retyped or reflowed. Caption remains unzoomed; all camera moves and cuts are labelled.

## Inspection and checks

The edit pipeline `docs/media/v0.8.0/edit-round.sh 4 4b` completed successfully. It renders from the retained, hash-verified original raw captures without rebuilding or recording. [Successful pipeline log](edit-round.log), [verification](verification.json), [source hashes](checks/source-capture-check.json), [capture recovery provenance](source-recovery.json).

All eight GIFs are below 8,000,000 bytes. All MP4s are 10 fps, including chain; GIF optimization merges duplicate frames without changing duration. Sizes and frame counts are in each linked measure file. No playback speed changes were applied. Wait cuts say TIME CUT; hero also labels the 4.9-second omission of its repeated plan-reader scene as CUT.

[Crop gate](checks/crop-check.json): **101 images, zero failures**. Every full-size key frame, every 420 px render and every source strip clears the checked boundaries. The two-character-cell right margin is applied to each sharp strip. Source bottom edges have a two-pixel glyph clearance; full card bottoms are also checked. [Gate self-test](checks/crop-gate-self-test.json) accepts safe margins and rejects edge-touching text at full and phone sizes.

[Spotlight geometry](checks/spotlight-check.json): **22 cards pass**. Every full-size card is 90% of frame width and at least 40% of terminal height, using whole source text rather than blank filler. The same real frame remains live behind it at 30% brightness and light blur. Cards have a thin border, soft shadow and a 0.4-second ease. The caption stays unzoomed.

[Credential scan](checks/credential-scan.json): **zero matches** across tapes, GIFs, edited MP4s and retained raw captures. Every decoded frame is covered; identical pixel frames are OCRed once. Exact raw hashes permit reuse of an earlier successful raw scan after an edit. No real key was retrieved; there is no real-key prefix to test. All eight clips are offline fixtures, recorded 2026-12-02; no paid or live model calls.

[Visual inspection](visual-review.json): **8 contact sheets, 22 every-frame strips and 35 phone renders viewed**, with current hashes. Checked for void backgrounds, lingering tiny cards, incomplete lines, repaint defects and readable payoffs. [Reviewer response](reviewer-response.md), [captions](captions.md), [limits](limitations.md).

## Readable at 420 px

| Clip | Readable payoff | Render |
|---|---|---|
| hero | Claude champion, saved filename, Now what? and highlighted Blow it up | [champion and menu](hero/champion-next-step-420.png) |
| guided-start | Complete LedgerQueue answer and champion line | [answer](guided-start/first-result-420.png) |
| chain | Stale-worker finding, fencing fix, PRD title, Overview and Definition of done | [finding](chain/findings-420.png), [title](chain/camera-prd-title-420.png), [requirements](chain/prd-content-420.png) |
| themes | Selected palette names, including light, and kept answer | [light](themes/light-420.png), [kept room](themes/kept-theme-420.png) |
| expert | Whole shortcut strip and attack finding | [strip](expert/expert-420.png), [result](expert/attack-result-420.png) |
| first-run | Free ready model rows and first answer | [picker](first-run/picker-420.png), [answer](first-run/first-answer-420.png) |
| failure | Rejection cause, options and repaired picker rows | [cause](failure/cause-and-options-420.png), [repair](failure/repair-420.png) |
| mcp | Findings, saved report title and readable filename | [findings](mcp/result-420.png), [report](mcp/report-420.png) |

Hero now devotes the removed repeated-reader time to scores and the champion/menu. Its last spotlight stays full size through the final frame. The source capture and all original app text remain unchanged.

## Still wrong in the app

Same candidate **b61e2dde**, binary SHA **eb1feac8ef5232cfd60f7e5c2c63abea9a6e0f48bc978962d7b228e5456d5d46**, fixture SHA **d1d087092fa043a9ee771f965784adb5a26230a135e8dd1289db1a2f02703194**. No rebuild or production change for this edit.

- Theme picker still covers the tail of the live wait-status row: [source frame](themes/marks/everforest.png). Transcript re-wrap is fixed.
- Expanded attack transcript still shows a literal `###` heading: [source frame](expert/steps/attack-result.png), [spotlight](expert/attack-result-420.png).

[Product bug detail](product-bugs.md) and [candidate fix verification](fix-verification.md). Fresh setup shows zero proven models, so this does not demonstrate proven-model ordering. README.md remains untouched. The recording target had already been cleaned after round four and was not rebuilt.
