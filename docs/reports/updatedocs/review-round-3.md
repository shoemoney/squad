# Rendered landing-page review — round 3

Verdict: one material presentation issue remains: phone-size terminal evidence. Installation and the reviewed page's honesty/scannability checks pass within the limits below.

Reviewed 2026-12-03 after `READY-round-3`, submission `bf289af4a6719333f1ea8ad5ec681f10315cb2e3`. Reviewed the rendered GitHub README and linked pages in installed Google Chrome through Playwright. No README or documentation content was edited.

| Category | /10 | Assessment |
| --- | ---: | --- |
| First-screen clarity | 8 | Pain, potential, cost source and product definition are immediately clear. Desktop has the install command; phone command text is just below the viewport. |
| Proof | 7 | Playing synthetic demonstrations and explicit outcomes; clearly scoped supplied cost measurement. Much of the actual terminal evidence is too small on phone. |
| Visual finish | 8 | Distinctive compact branding, coherent headers, useful tables and readable vertical diagrams. Phone media sizing is the remaining weak point. |
| Accuracy and honesty | 9 | Clear beta/stable distinction, synthetic-recording labels, variable costs and explicit verification limits. No material contradiction found. |
| Install | 9 | Exact installer, version check and explicit key setup work in a fresh HOME. No authenticated provider run was attempted. |

## Ranked findings

1. **Medium — Most phone-size terminal evidence remains too small to read, including two wide static crops.** Screenshots: [hero and champion crop, light](round-3/390-light-01.jpg), [hero and champion crop, dark](round-3/390-dark-01.jpg), [chain and PRD crop](round-3/390-light-06.jpg), [result reader](round-3/390-dark-07.jpg), [setup](round-3/390-dark-10.jpg). Six 1312-pixel-wide GIFs render at **324 CSS pixels** on phone. The champion crop is **1200 → 324 pixels**, and the PRD crop **1130 → 324 pixels**; their small text shrinks along with the empty width, despite their short height. Captions clearly state the outcome and synthetic provenance, but the visitor cannot inspect the key terminal text inline. The separate **235- and 295-pixel fail-over snippets are readable at native size** ([example](round-3/390-light-09.jpg)), showing an appropriate scale. **Suggested change:** apply that native-size treatment to the champion/result, saved PRD and setup states: crop tightly around short lines, stack them vertically, or use a short annotated still with a readable font. Keep the full recording link and synthetic disclosure. Judge readability at the actual 324-pixel content width, not the media's original dimensions.

2. **Low — The phone install action narrowly misses the literal first-screen requirement.** Screenshots: [phone opening](round-3/390-light-00.jpg), [following section](round-3/390-light-01.jpg), [desktop opening](round-3/1280-light-00.jpg). At **390×900**, all three beats and the product definition are visible, but the install block spans **y=887.75–939.75**, leaving its command text below the bottom edge. At desktop width, the command is visible and the recording begins beneath it. **Suggested change:** trim roughly 40–50 pixels of opening spacing or badge/banner height if fitting the install action in this exact phone viewport is a release criterion. This is a small fit issue; one short swipe reveals it. [Measured geometry](round-3/opening-geometry.json).

## What passes

- Within ten seconds the purpose is clear: independent model answers and critique in a terminal through OpenRouter. Only the banner and badges precede the pain/potential/proof summary. The installer is one explicit command. The $1.15 number has a working source with date, revision and limits.
- Prerelease status is prominent in the badges and explanatory callout. The page explains that the default installer/Homebrew route selects a published stable release, while the branch is `0.9.0-beta.1`. The actual installer selected `0.8.0`, consistent with that explanation.
- All **16 visible images** loaded: banner, five badges, six animated GIFs and four static crops. Captured GIF states change, confirming playback. Desktop callouts are legible in both themes. Phone fail-over snippets are readable. Every recording has nearby synthetic-offline provenance and a full-size link. The decorative banner's tiny terminal labels should not be relied on as explanatory text.
- All **three diagrams render**, without error boxes. The simplified mind map and vertical workflow labels are readable at both widths and in both themes. The roadmap label “Stable” remains readable despite the controls touching its box edge. Full-page screenshots omit offscreen Mermaid iframe content; the section screenshots establish the actual rendering.
- Tables carry comparisons, pricing, installation routes and recovery instructions. The complete 19-mode inventory is collapsed behind a descriptive disclosure, with three entry points visible. Longer mechanism and recovery details are collapsed. Headers consistently use icon plus sentence case.
- Contents anchors resolve to existing rendered targets; clicking “Why Squad” reaches its expected hash. The roadmap has exactly **one work item** marked “In progress”, with done and planned work clearly separated. [Anchor/disclosure evidence](round-3/anchor-check.json).
- No desktop table/code overflow. Phone installer and PATH lines need horizontal scrolling (712/280 and 327/280 pixels); copy buttons remain visible. Pricing and platform tables fit. Recovery table scroll width is 326 versus a 324-pixel frame, without a consequential missing instruction. No page-wide horizontal spill was seen.

## URLs and linked documents

GET-checked **55 unique targets**, covering README links, displayed image/animation URLs and the installer URL. **All reached HTTP 200.** Some initial API-context GETs returned GitHub 429; those were retried, with the last two confirmed 200 by normal Chrome page navigation. No 404 or 5xx was observed. Fragment validity was checked separately. [Per-URL status log](round-3/url-status.json).

Loaded and visually inspected three linked rendered pages:

| Page | Assessment | Capture |
| --- | --- | --- |
| Install | Explains stable/tag/source selection, prerequisites, PATH and explicit setup; no prior project knowledge needed to reach key entry. | [Full page](round-3/install-full.jpg) |
| Getting started | Stable setup instructions agree with the README; beta auto-setup is explicitly distinguished. Key requirement and controls are clear. | [Full page](round-3/getting-started-full.jpg) |
| Recorded live costs | Clearly labels $1.15 as a supplied measurement without a published ledger export or representative live result; cost example only, not effectiveness/quality proof. | [Full page](round-3/live-run-costs-full.jpg) |

The synthetic demonstrations show workflow behavior, not live model quality. The supplied cost source does not independently establish that the plan is good. The page states those limits, including that model agreement does not establish truth and Trace only checks supplied sources. No material unsupported effectiveness claim was found in the reviewed pages.

## Fresh-HOME install and first command

Executed the displayed command exactly:

```sh
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

Temporary HOME: `/var/folders/l0/0t54f2kj3p3gv1710klgvhym0000gn/T/squad-review-home-5rwoix9k`; process environment cleared of credentials/settings. The installer exited **0**, verified the checksum and installed **squad 0.8.0** in that HOME's `.local/bin`. It printed the appropriate PATH instruction.

After the documented PATH export, the first command **`squad --version`** printed `squad 0.8.0` and exited **0**. The next documented command **`squad setup`** opened **“Squad setup · 1 of 3 · Your OpenRouter key”** in a **120×36 interactive PTY**, with the key URL, masked field and private macOS config path. Esc exited **0**, confirming no setup changes were saved. [Installer output](round-3/install.txt), [result](round-3/first-run-result.txt), [PTY transcript](round-3/first-run.ansi.txt).

This verifies the install and unauthenticated first steps. No key was supplied, so model selection and live provider work were not tested. The real user's Homebrew, Terminal app and running services were untouched.

## Visual method and comparison

Captured fresh Chrome contexts at CSS widths **1280 and 390**, viewport height **900**, in GitHub light and dark themes. Inspected all four full-page captures and every overlapping section capture. Committed screenshots are downscaled JPEGs (desktop 1040 pixels wide, phone 351); layout judgments use the original dimensions. The section captures are authoritative for lazy-rendered Mermaid diagrams.

Compared with the rendered READMEs of [junegunn/fzf](https://github.com/junegunn/fzf/blob/master/README.md) and [sharkdp/bat](https://github.com/sharkdp/bat/blob/master/README.md). Squad has recognizable terminal branding, a compact purpose statement and a useful feature/reference structure. Its explicit evidence and release limits read as considered rather than promotional. Desktop presentation looks coherent beside those polished tools; the inline phone evidence prevents the same finished impression at the smaller width.
