# README design review — round 2

Reviewed 2026-12-02: [rendered README](https://github.com/shoemoney/squad/blob/docs/v0.8.0-readme-flare/README.md), branch `docs/v0.8.0-readme-flare`, commit `5ee105e4fa48afa3d8575274b7f2473a84910a0e`.

**Overall: 8.83/10**, the arithmetic mean of 7, 9, 10, 8, 9 and 10. No blocking defect found. The architecture overview is a successful showpiece; the main remaining work is a faster phone introduction and easier access to reference material.

## Scores

| Criterion | Score | Rendered-page evidence |
| --- | ---: | --- |
| 1. First screen | **7/10** | Desktop communicates the product, motivation and copyable install command within the first 1400 × 1000 viewport. At 420 × 900, the first screen ends partway through Potential, before Proof or installation; the opening fixture also falls short of the requested live proof of value (F1–F2). |
| 2. Architecture | **9/10** | Architecture is the next major section after Install, before Finish setup, and its colored six-boundary overview renders legibly at both widths. The dependency graph, runtime diagram, press-Enter flow and contest diagrams all render, but the wide optional sequences shrink too far on the phone (F4). |
| 3. Flare with taste | **10/10** | The terminal masthead, themed heading emojis, short bold labels, colored diagrams and theme grid give the page personality and recognizable landmarks. Nothing material left: the decoration supports the hierarchy and remains subordinate to the instructions. |
| 4. Scannability | **8/10** | All 25 navigation-table links reach visible headings at both widths, and the job-to-mode chooser makes selecting a mode quick. Commands and keys lack a direct navigation destination, while some reference tables remain long stretches of narrow rows on the phone (F3, F5). |
| 5. Rendering quality | **9/10** | The full scroll at both widths showed loaded images/GIFs, rendered Mermaid, working folds and no exposed HTML or navigation target trapped inside a closed fold; the phone document measured 420 px wide. Optional wide diagrams have tiny labels and viewer controls over their content on the phone, despite working-looking full-size escape links (F4). |
| 6. Honesty | **10/10** | The opening explicitly labels the v0.5.0 clip as a 2026-11-29 synthetic offline fixture and separates it from the historical live cost measurement; other visible captions distinguish older live and scripted footage. The linked rendered cost document reports two judged ten-round debates averaging $2.812, consistent with $2.81; nothing material left in the disclosures checked, although F2 concerns the strength of the chosen proof. |

## Findings, most serious first

### F1 — hurts: installation misses the first phone screen

**Screenshots:** [phone-first-screen.png](/var/tmp/readme-review-r2/phone-first-screen.png), [phone-scroll-001.png](/var/tmp/readme-review-r2/phone-scroll-001.png), [desktop-first-screen.png](/var/tmp/readme-review-r2/desktop-first-screen.png).

**Where:** masthead and TL;DR. GitHub's mobile chrome, the logo, definition and multi-line Pain/Potential text consume the first 900 px; installation is on the following screen. A stranger learns what Squad does, but must scroll to discover the immediate action.

**Change:** put the copyable install directly after the one-sentence definition, reduce the masthead's vertical footprint, and tighten each beat to one short statement. Move the existing longer qualifications into the recording disclosure fold, retaining every fact and the visible fixture/version warning. Desktop already gets the command onto its first screen.

### F2 — hurts: the opening proof demonstrates a workflow, not a live model outcome

**Screenshots:** [desktop-first-screen.png](/var/tmp/readme-review-r2/desktop-first-screen.png), [desktop-fold-00.png](/var/tmp/readme-review-r2/desktop-fold-00.png).

**Where:** ✅ Proof and the first GIF. The caption is admirably candid, but the featured demonstration uses synthetic responses; the separate $2.81 figure proves historical spend, not the usefulness of the competing answers. This leaves the brief's requested real clip unmet at the place where a prospective user is deciding whether the product is worth trying.

**Change:** feature a short, clearly versioned excerpt from an existing live contest recording, showing a substantive result or exported artifact. Keep the current fixture recording and its complete provenance in the workflow fold, and retain the measured number with its source. No claim that the older live clip depicts v0.8.0 is needed.

### F3 — hurts: no direct route to the command and key reference

**Screenshots:** [phone-nav-10.png](/var/tmp/readme-review-r2/phone-nav-10.png), [phone-scroll-061.png](/var/tmp/readme-review-r2/phone-scroll-061.png), [phone-fold-09.png](/var/tmp/readme-review-r2/phone-fold-09.png).

**Where:** Where to go → The room → Room manual. The room link correctly lands on a visible heading, but that section begins with feature demonstrations; the addressing/command/key reference fold appears much later, after the theme material. The separate Reference manual destination starts with privacy and recovery topics, so a reader seeking one slash command or keyboard shortcut has to infer the correct route.

**Change:** add a visible “Commands and keys” heading immediately before the room-manual fold and a direct link to that heading in Where to go. Keep the long reference folded and add a compact “Addressing · Slash commands · Keys” introduction at that landing point; the navigation target should remain outside the fold.

### F4 — hurts: optional wide diagrams are unreadable inline on the phone

**Screenshots:** [phone-fold-05.png](/var/tmp/readme-review-r2/phone-fold-05.png), [phone-fold-06.png](/var/tmp/readme-review-r2/phone-fold-06.png), [phone-fold-02.png](/var/tmp/readme-review-r2/phone-fold-02.png), [phone-detailed-runtime-diagram-part-1.png](/var/tmp/readme-review-r2/phone-detailed-runtime-diagram-part-1.png). Desktop comparison: [desktop-fold-05.png](/var/tmp/readme-review-r2/desktop-fold-05.png).

**Where:** Architecture's expanded runtime and contest-sequence folds. The sequence text becomes only a few pixels high at 420 px, and GitHub's pan/zoom controls cover the right and lower portions; the detailed runtime view has the same density problem. This is a legibility issue rather than a Mermaid failure, and the existing full-size links and readable vertical eight-step alternative limit its severity.

**Change:** lead with the existing portrait eight-step flow, put the full-size link before each wide diagram, and label the sequence folds explicitly as wide diagrams requiring zoom on a phone. For a polished inline version, embed a static portrait summary with room around its labels and link to the complete sequence, preserving the full graph and source as optional detail. The main six-boundary overview and press-Enter flow already demonstrate the right mobile treatment.

### F5 — hurts: reference tables become long columns of sentence fragments

**Screenshots:** [phone-scroll-007.png](/var/tmp/readme-review-r2/phone-scroll-007.png), [phone-scroll-008.png](/var/tmp/readme-review-r2/phone-scroll-008.png), [phone-scroll-069.png](/var/tmp/readme-review-r2/phone-scroll-069.png), [phone-scroll-070.png](/var/tmp/readme-review-r2/phone-scroll-070.png).

**Where:** Architecture's crate inventory and MCP's tool table. The crate inventory repeats the boundary explanation before the later architecture flows, while long unbroken tool names leave little width for MCP descriptions; individual rows consume large parts of a phone screen. The tables contain useful information and remain readable, but their default expansion slows the path through optional implementation detail.

**Change:** fold the full crate inventory beside its dependency graph, keeping the short boundary overview visible. In MCP, show a short table of the common entry points and put the complete tool reference in a clearly named fold; retain every tool and description. This preserves the requested table structure and content while reducing the default scroll.

## Coverage and evidence

The review used real Google Chrome 158 on this machine's `DISPLAY=:1`, with a throwaway profile and DevTools protocol control. Desktop was 1400 × 1000 CSS px; phone was true CDP mobile emulation at 420 × 900, device scale factor 1, with `innerWidth` and document width both verified as 420. It was not a narrowed desktop window. The browser windows/tabs opened for the review were closed afterward.

- Scrolled the entire default page at each width, through Licence and the footer: **64 desktop** and **100 phone** overlapping captures, inspected as contact sheets and targeted full-resolution images. Screenshots and diagnostic logs remain in `/var/tmp/readme-review-r2/`; `desktop-scroll-log.json` and `phone-scroll-log.json` record coverage.
- Followed **all 25** Where to go links at **both** widths. All passed after GitHub's scroll animation settled: Quick start, Architecture, Finish setup, At a glance, What's new, Guided mode, Start free, Now what?, The arena, New modes, The room, Costs, Coding agents, MCP server, CLI, Configuration, Reference manual, Troubleshooting, Known limits, Roadmap, Public repo, Dev checks, Contributing, Notices and Licence. Evidence: `desktop-nav-00.png`–`24.png`, `phone-nav-00.png`–`24.png`, and both `*-nav.json` logs.
- Expanded and inspected **12 folds at each width**: recording provenance; crate graph; detailed runtime; press-Enter flow; eight-step contest; compact contest sequence; detailed contest sequence; mode comparison diagrams; Debate in full; Room manual; cost charts; full measurement table. Evidence: `desktop-fold-00.png`–`11.png` and `phone-fold-00.png`–`11.png`; additional captures cover the lower runtime and vertical-flow diagrams.
- Followed the opening cost source to its rendered document. [costs-source-measurement.png](/var/tmp/readme-review-r2/costs-source-measurement.png) shows the two-run $2.812 mean and range. The final browser inspection found no incomplete or zero-width README images and confirmed commit `5ee105e`.

GitHub intermittently returned its “Unicorns” service-error page. A fresh query request loaded the same branch and content successfully; that transient GitHub failure is not scored as a README defect. Markdown source was used only to locate sections and evidence links. No build, installation, model call or README edit was performed.

## Could not judge

- Whether the application currently behaves exactly as every documented mode, command and recovery path claims; no runtime validation was requested.
- Independent recording provenance, absence of editing in every clip, or underlying provider receipts. Captions, visible recordings and the linked measurement document were checked; the experiments were not reproduced.
- Preservation of every fact against an earlier README revision. This was a design review of the specified rendered revision, not a deletion audit.
- Physical-phone browser differences, other viewport sizes, dark mode, assistive technology, and every optional subsection or outbound link beyond the stated coverage. CDP phone emulation used the desktop Chrome user agent.

**Recommended next step:** address F1–F4, then recheck the same rendered phone viewport and retain the working overview, mode chooser and candid provenance captions. F5 can follow as a reference-density improvement. This review makes no changes to README.md.

verified
