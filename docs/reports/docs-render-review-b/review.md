# Squad rendered documentation review

Reviewed 2026-12-03 (America/Chicago).

**Revision scope:** Scores and findings describe the initial checkout and rendered pages at **040deffd5861cebc56d2a71d13c18bfc0557de52** ([pinned README](https://github.com/shoemoney/squad/blob/040deffd5861cebc56d2a71d13c18bfc0557de52/README.md), [pinned roadmap](https://github.com/shoemoney/squad/blob/040deffd5861cebc56d2a71d13c18bfc0557de52/ROADMAP.md)). Late in the pass, after the recording playback, the moving branch's README changed from 486 to 607 lines and added diagrams and phone close-ups. I did not perform a second complete review of that newer version. Final supplementary captures use the pinned revision, so newer changes are not silently mixed into the scores. Findings must be rechecked against a later head before treating them as current defects.

## How I looked

I opened the [README](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md) and [roadmap](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md) in Chrome 158 on this machine, logged out, in light mode. I used one browser tab, with GitHub's file tree left in its default desktop state. Viewports were **1280 × 800** and **390 × 844 CSS pixels**. Phone captures are 780 × 1688 pixels because of the device scale factor; this was a width simulation with the desktop user agent, not a physical phone test.

I scrolled both rendered documents, opened the disclosure blocks, and inspected the images and tables. All four Mermaid diagrams drew after being scrolled into view and allowed to settle. No persistent blank diagram was found, so no blank-render defect is claimed. I checked their phone rendering without zooming. I followed each distinct rendered content-link destination, including image wrappers, archive clips and heading anchors, in the same tab. Repeated links to the same destination were deduplicated; GitHub's global navigation was outside the two documents' link scope.

I played all 37 linked GIFs in the browser for at least their encoded running time, with additional loading margin. The inventory below records durations. Inspection used sampled frames during playback; it was not a frame-by-frame audit. Full playback was at desktop width; phone inspection sampled the inline recordings and diagrams. The roadmap has no animated recording. Desktop captures cover every main section and the named subsections; additional captures document phone tops and problem areas. A viewport capture is not necessarily the entire height of a long section.

I cross-checked claims against the checkout at `040deffd5861cebc56d2a71d13c18bfc0557de52`, the rendered release list, and the README's pinned live receipts. I did not install Squad, enter a key, spend money, rerun provider journeys, or run the test suite. Receipt checks establish what the recorded evidence says, not a fresh reproduction. I did not open the excluded review directory. During link checking, the linked install-proof landing page exposed a short retrospective about earlier documentation reviews; I stopped reading that material and did not use it in the judgments here.

## Scores

| Criterion | Score | Evidence |
|---|---:|---|
| 1. First screen | **6/10** | At 1280 × 800, the problem, potential workflow, measured $0.29 and install command are present. The working demo begins below the fold, the explicit terminal-app description is below that demo, and the precise stable/beta/candidate explanation comes later. At 390 px the first screen does not reach the measured proof or install. See F3 and the two top captures. |
| 2. Honest and consistent | **7/10** | Versions, model counts, commands and the two cost totals check out. Prerelease state is explicit, and the limits on the live PRD evidence are unusually candid. Two checkable contradictions remain: takeover disclosure in the saved result (F1), and the blanket recording-provenance statement (F2). The 4,000+ test count remains unverified (F10). |
| 3. Scannable | **8/10** | The contents grid, mode groups, short tables and disclosure blocks make direct lookup easy. But repeated explanations of the chain, pricing and release state, combined with large inline terminal canvases, make a sequential read long and repetitive. F8. |
| 4. Diagrams and visual explanation | **6/10** | Every diagram draws and its labels remain readable at both widths. The fail-over branch explains a real alternative. The guided-chain drawing is about 800 CSS px high, while the roadmap arrows repeat adjacent prose and tables. There is no comparably useful picture of blind entries, voting and elimination, or the proposed mixed-seat topology. F5. |
| 5. Recordings and images | **7/10** | All linked GIFs loaded and played; current captions identify candidate builds and synthetic prices. The current result-reader caption correctly identifies Readback. Phone text is too small to inspect, large current clips extend beyond one desktop viewport, and archived live provenance conflicts with Known limits. F2/F4 and the missing-recording list below. |
| 6. Getting started | **8/10** | The stable command sequence is ordered, prerequisites are concrete, and expected version/setup/start-menu behavior is described. The installer success state is not described, and the optional beta command requires a script download that is only delegated to another page. Candidate setup footage follows stable instructions, requiring careful attention to labels. F7. |
| 7. Roadmap | **9/10** | Shipped/Now/Next/Later/Exploring are distinct, dated releases are listed, no 1.0 release is implied, and Now has an explicit gate list. “Saved PRD quality” describes an existing problem rather than an observable passing condition. F6. |
| 8. Phone width | **7/10** | Both pages keep document width at 390 CSS px; wide tables have their own horizontal scrolling. Diagrams remain legible. However, terminal recordings shrink to about 324 px wide, and the roadmap's “How sure” column starts outside the visible table area. F4. |
| 9. Delight | **8/10** | The pixel banner, boxing/room metaphor and names such as Blow it up give the project identity. The six badges and frequent emoji labels compete with the opening copy, and the banner's seat labels are too small to read. The Pain/Potential/Proof labels feel more formulaic than the stronger closing line. F9. |

## Findings, most serious first

### F1 — Saved-result recovery disclosure is promised and then contradicted

- **Page / section:** README, Member fail-over.
- **What is wrong:** The opening says another member takes over “and the result says so”; the diagram repeats “Done: result says so,” and the closing prose says recovery is disclosed. The caption directly below the recording says the saved patch reader itself does **not** name the member who took over. A newcomer cannot tell whether disclosure survives in the saved artifact or is only transient room activity. This is a documentation contradiction even without deciding which behavior the product should have.
- **Captures:** [diagram and promise](captures/readme-desktop-failover.png), [recording and surrounding explanation](captures/readme-desktop-failover-caption.png).
- **Check a fix:** Follow the recorded failure through the room and into the saved patch, then read the prose, diagram and caption together. They should describe the same disclosure location and scope.

### F2 — “Every recording” is not synthetic

- **Page / section:** README, Evidence and limits → Known limits; Modes → Earlier builds.
- **What is wrong:** Known limits says every recording on the page is the synthetic offline fixture. The archive instead says “unless the demo page says live.” That linked page identifies Grill, Census, Crosscheck, Survey, Probe and the eleven older new-mode recordings as live. This covers sixteen of the linked archive clips. The archive qualification is useful, but the blanket statement conflicts with it.
- **Captures:** [Known limits](captures/readme-desktop-known-limits.png), [archive wording](captures/readme-desktop-archive.png), [Grill playback](captures/play-docs-media-grill.png).
- **Check a fix:** Compare the provenance statement against every entry in the playback inventory and `docs/demo.md`. Inline candidate footage and archived live footage should each have an unambiguous scope.

### F3 — The first screen offers installation before showing the app working

- **Page / section:** README, opening.
- **What is wrong:** At the requested desktop width with GitHub's default file tree, the 800 px fold ends at the install command. The demo begins below it. The succinct “one terminal room” product description and exact v0.8.0 installer/v0.9.0-beta.1/candidate explanation are farther down, after the hero. On phone width, even proof and installation are below the initial screen. The parts exist, but do not meet the one-screen introduction criterion.
- **Captures:** [desktop top](captures/readme-desktop-top.png), [phone top](captures/readme-phone-top.png), [introduction after hero](captures/readme-desktop-intro-body.png).
- **Check a fix:** Load the direct blob URL in a fresh 1280 × 800 viewport with the default file tree and no scroll. A stranger should be able to identify the terminal product, see working behavior, understand the installed version, and find installation in that view.

### F4 — Phone recordings show motion more successfully than readable evidence

- **Page / section:** README, hero and terminal recordings; ROADMAP, thirty-second table.
- **What is wrong:** A 1312 px-wide hero is displayed at 324 CSS px on phone width, roughly one quarter of its source width. Its paragraphs, vote details and footer keys cannot be comfortably read at normal scale. Opening the GIF is an escape route, not inline readability. Desktop clips with a 1120 px source height also exceed a viewport after their section heading. The roadmap table scrolls correctly, but its certainty column is initially hidden, so the “thirty-second” summary requires horizontal discovery.
- **Captures:** [phone hero](captures/readme-phone-hero.png), [desktop session canvas](captures/readme-desktop-around-room.png), [phone roadmap table](captures/roadmap-phone-summary.png), [phone platform table](captures/readme-phone-platforms.png).
- **Check a fix:** At 390 px and normal zoom, read a participant name, a score, a price and the key instruction from the inline footage. Verify table content remains locally scrollable and that certainty is discoverable without guessing. Do not count a zoomed original as an inline pass.

### F5 — Several large diagrams add little explanation

- **Page / section:** README, Guided chain / How it works / Roadmap; ROADMAP, thirty-second version / How seats will work.
- **What is wrong:** The guided-chain sequence occupies about 800 px of vertical space and is repeated in a sentence and a step table. Both roadmap diagrams are tall arrows through already-labelled horizons; the full roadmap additionally puts Exploring at the end of the same arrow chain despite explicitly saying it is not committed. The page explains blind work, ranking and elimination chiefly in text, and describes three seat sources plus a mixed room without showing that relationship. All diagrams rendered; this is about explanatory value, not a loading failure.
- **Captures:** [guided chain](captures/readme-desktop-guided-chain.png), [README roadmap](captures/readme-desktop-roadmap.png), [full roadmap diagram](captures/roadmap-desktop-diagram.png), [seats explanation](captures/roadmap-desktop-seats.png).
- **Check a fix:** Ask what relationship each diagram teaches that its adjacent sentence/table does not. Check that uncommitted ideas do not visually look like inevitable stages. Read every diagram at 390 px without zooming.

### F6 — One release gate does not define a passing result

- **Page / section:** ROADMAP, Now: 1.0.0, release qualification.
- **What is wrong:** The introduction says done means every checkbox is true. Most boxes name observable checks. The PRD-quality box instead says the live runs had quality problems, without saying what must be true of a replacement PRD to check that box. Visitors can see the blocker but cannot tell what resolves it.
- **Capture:** [qualification gates](captures/roadmap-desktop-now.png).
- **Check a fix:** Give a reviewer a saved PRD and the gate text alone. They should be able to decide pass/fail and identify the supporting evidence.

### F7 — Expected install results and the optional beta sequence are incomplete inline

- **Page / section:** README, Quick start / Other ways to install.
- **What is wrong:** The expected-results paragraph starts at `squad --version`; it does not identify the installer's successful completion or installed path. The beta row begins `bash install.sh ...` “after downloading install.sh” without the preceding download command. The linked install guide supplies detail, so this is friction rather than a dead end. The nearby setup recording is for the candidate, while the primary commands install stable.
- **Captures:** [stable sequence](captures/readme-desktop-quick-start.png), [alternate installations](captures/readme-desktop-install-options.png), [candidate comparison](captures/readme-desktop-coming-in-1.png).
- **Check a fix:** Walk the primary commands from a clean shell and compare each result with the text. Separately try the beta row from a directory with no `install.sh`; all required preparation should be explicit or unmistakably delegated.

### F8 — Lookup is good; continuous reading repeats the same material

- **Page / section:** README, Contents / Guided chain / How it works / Why it is different / What's new / Roadmap.
- **What is wrong:** The chain is introduced in the opening, repeated as a diagram, explained in a step table, and restated in concept and comparison tables. Stable/candidate first-run and pricing distinctions recur in Coming in 1.0, Pricing, What's new and Roadmap. Large default-visible clips separate these explanations. A contents link makes lookup fast, but a first visit still involves substantial repeated scrolling.
- **Captures:** [concept table](captures/readme-desktop-how-it-works.png), [comparison table](captures/readme-desktop-different.png), [What's new](captures/readme-desktop-whats-new.png).
- **Check a fix:** Read top to bottom once, marking each newly learned fact. Check whether repeated tables and explanations earn their vertical space while retaining the useful lookup structure.

### F9 — Small banner details and opening decoration lose some personality

- **Page / section:** README, banner / badges / opening copy.
- **What is wrong:** The banner renders at about 295 × 110 px on desktop: SQUAD is clear, but the six seat labels and small terminal lines are not. Six badges and three prominently labelled pitches make the opener busier than the confident closing sentence. This is a modest presentation judgment, not a broken asset.
- **Capture:** [opening](captures/readme-desktop-top.png).
- **Check a fix:** At normal desktop and phone scale, identify the seat labels without opening the SVG. Then read the opening aloud and check whether the labels and decoration help the product's own voice.

### F10 — The test-count headline lacks a matching count in the evidence checked

- **Page / section:** README, product summary.
- **What is wrong:** “4,000+ automated tests” is a specific numeric claim. The integration tracker records a full gate of 3,900 passes plus 17 ignored at its named revision. A simple source count finds 3,535 test attributes in this checkout, but generated/parameterized tests mean that is **not** a runtime test count. Neither check establishes the advertised total for this branch. I did not build and enumerate the suite, so this is unverified, not a demonstrated false claim.
- **Capture:** [summary claim](captures/readme-desktop-intro-body.png).
- **Check a fix:** Link a revision-specific test inventory or receipt that defines what is counted and supports a total above 4,000. Do not infer it from source attributes or combine overlapping runs.

## Claim checks

“Pass” means the stated scope matches the evidence inspected; it does not imply fresh execution.

| # | Specific claim | Result and evidence |
|---:|---|---|
| 1 | Latest published release is v0.9.0-beta.1, a prerelease | **Pass.** Rendered Releases lists it as Pre-release. |
| 2 | Latest stable is v0.8.0 | **Pass.** Releases labels v0.8.0 Latest. |
| 3 | 1.0.0 is not released | **Pass.** No 1.0 release in the inspected list; candidate workspace version remains 0.9.0-beta.1 in Cargo.toml. |
| 4 | Unversioned installer selects stable | **Pass by inspection.** install.sh resolves GitHub's releases/latest, consistent with the stable release label. No installation performed. |
| 5 | Rust and Ratatui | **Pass.** Cargo workspace and crates/squad-tui/Cargo.toml (ratatui dependency). |
| 6 | Local SQLite sessions | **Pass.** crates/squad-store/src/open.rs opens a rusqlite connection; sessions.rs manages the local session stores. |
| 7 | Production model calls use OpenRouter | **Pass by inspection.** config.rs defaults to https://openrouter.ai/api/v1/ and openrouter.rs implements transport. Synthetic fixture overrides are separately disclosed. |
| 8 | Catalog has 34 models: 11 free, 23 paid | **Pass.** Counted model keys in catalog.json and builtin-catalog.json; both agree. |
| 9 | 19 modes | **Pass.** ContestKind has 19 variants; the captured offline modes output lists the same nineteen. |
| 10 | Cheap complete chain cost $0.293141, rounded to $0.29 at top | **Pass against receipts.** Pinned live report round three records that figure and workflow completion. Not rerun. |
| 11 | Mid complete run $0.859450 | **Pass against receipts.** Pinned round five-b MID2 total matches. The five listed stage costs plus $0.064547 setup sum to $0.859450. |
| 12 | Mid figure includes $0.064547 paid setup | **Pass.** MID2 setup row matches; the report separately discloses the discarded $0.067105 setup outside this total. |
| 13 | Completed live chains did not establish PRD quality | **Pass.** Round three quality failure and five-b appendix contradictions are disclosed in the pinned report. |
| 14 | Source toolchain is Rust 1.99.1 | **Pass.** rust-toolchain.toml pins channel 1.99.1; workspace rust-version 1.99 is compatible. |
| 15 | Shipped binary targets are Apple Silicon macOS and Linux x64 | **Pass.** dist-workspace.toml targets aarch64-apple-darwin and x86_64-unknown-linux-gnu; installer matches. |
| 16 | Linux archive requires glibc 2.35+ | **Pass by inspection.** install.sh MIN_GLIBC is 2.35 with detection/refusal paths. No native ABI test performed. |
| 17 | Installer does not require awk and checks prerequisites | **Pass by inspection.** Installer command checks and checksum/tar paths are explicit; no awk invocation found. |
| 18 | Minimum terminal size is 80 × 24 | **Pass against support docs.** docs/terminal-support.md states the contract and recorded xterm/tmux checks. Not retested in a terminal. |
| 19 | Daily maximum defaults to $150; confirmation threshold to $2 | **Pass.** constants.rs DEFAULT_DAILY_MAX_USD = 150.0 and DEFAULT_DEBATE_CONFIRM_USD = 2.0; config.rs consumes them. |
| 20 | Cheap/Mid/Premium each choose three; Mid defaults | **Pass by inspection.** squad-tui wizard.rs price-class enum and selection logic; squad-cli wizard.rs applies Mid. Overlap warning agrees with code. |
| 21 | squad -r resumes newest; bare squad starts new | **Pass by inspection.** sessions.rs documents and implements None for new interactive selection and Some("") for newest; captured help agrees. |
| 22 | Linux/macOS session roots | **Pass.** protocol config.rs uses .local/share on Linux and Library/Application Support on macOS, under squad; getting-started agrees. Environment overrides remain possible. |
| 23 | Command reference reflects branch help | **Pass.** All listed commands appear in docs/install-proof/refresh-branch-offline.txt and CLI definitions. |
| 24 | Tool server lists 13 tools; five direct review modes | **Pass.** mcp/mod.rs defines thirteen tool methods, including Tournament, Grill, Forge, Blow it up and Negative Nancy; the recording shows discovery/roster, not an executed review. |
| 25 | Paid direct reviews require max_usd; HTTP is authenticated | **Pass by inspection.** Direct tool descriptions enforce the ceiling, docs/mcp.md explains it, and mcp/http.rs implements authentication. |
| 26 | Candidate footage reports 0.9.0-beta.1 | **Pass.** docs/media/v1.0.0/index.md pins e97894622 and explicitly explains the unchanged version string; command-line footage agrees. |
| 27 | Fail-over disclosure is in the result | **Conflict.** Section/diagram promise it; the same section's caption says the saved patch reader does not name the replacement. F1. |
| 28 | Every recording on this page is synthetic | **Conflict.** Sixteen linked historical clips are documented as live in docs/demo.md. F2. |
| 29 | ARM/static work is built but held for after 1.0 | **Pass against tracker, not fresh hardware verification.** INTEGRATION-STATE records ARM64 verified revision 95e065f27 and explicit after-1.0 placement; current dist targets omit it. |
| 30 | Plain interactive work is deferred beyond 1.0 | **Pass against tracker/current help.** Tracker names the deferred branch; current --plain help describes headless alternatives. I did not independently evaluate that other branch's usability. |
| 31 | Apache-2.0 license | **Pass.** LICENSE and workspace license agree; NOTICE exists and its link resolves. |
| 32 | 4,000+ automated tests | **Unverified.** Inspected counts do not establish that total for this revision; no suite enumeration performed. F10. |

## Features that deserve a recording and have none here

- **Installing the recommended stable build:** setup.gif begins inside the application, while command-line.gif shows version/doctor/modes. Neither shows the recommended curl install completing on a clean machine.
- **Recovery from a context-size refusal:** the prose offers summaries, staged PRDs, changed models and editable briefs, but no current clip follows one of those choices through to a result.
- **A direct coding-client review:** tool-server.gif demonstrates initialization, thirteen tools and roster discovery. It does not show a plan submitted for review or the resulting findings.
- **Cancellation and resumption of unfinished work:** command keys and session reopening are documented, but no current clip demonstrates cancelling active work and following the recovery choices.

The old mode archive provides breadth, and the chain covers Negative Nancy and PRD generation. I do not count unreleased roadmap ideas as missing product demonstrations.

## Links that failed or landed surprisingly

No document-content destination produced a reproducible missing-page failure during this pass. All inspected fragment destinations existed. The OpenRouter key URL redirects logged-out visitors to a sign-in page with a return-to-keys destination; that is expected authentication, but a newcomer should anticipate creating/signing into an account. GitHub media links open GitHub file viewers rather than immediately presenting a separate full-resolution player.

The badge image destinations are SVG documents; an initial attempt to read HTML body text there was inapplicable, not a link failure. The badges visibly loaded inline and their direct SVG destinations were checked separately. No credentials were entered and no external action was submitted.

## Playback inventory

All 37 loaded and completed at least one encoded duration in the browser. Durations come from the checked-in GIF frame delays. Static captures are samples, not substitutes for playback. Historical live/fixture labels below follow docs/demo.md; candidate and beta recordings use the offline fixture.

| Recording | Duration (s) | Provenance | Playback capture |
|---|---:|---|---|
| [v1.0.0/hero.gif](../../../docs/media/v1.0.0/hero.gif) | 21.20 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-hero.png) |
| [v1.0.0/setup.gif](../../../docs/media/v1.0.0/setup.gif) | 18.40 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-setup.png) |
| [v1.0.0/chain.gif](../../../docs/media/v1.0.0/chain.gif) | 36.20 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-chain.png) |
| [v1.0.0/start-menu.gif](../../../docs/media/v1.0.0/start-menu.gif) | 6.40 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-start-menu.png) |
| [v0.9.0/hero.gif](../../../docs/media/v0.9.0/hero.gif) | 28.80 | Earlier beta build; fixture | [sample](captures/play-docs-media-v0.9.0-hero.png) |
| [v0.9.0/start-menu.gif](../../../docs/media/v0.9.0/start-menu.gif) | 11.20 | Earlier beta build; fixture | [sample](captures/play-docs-media-v0.9.0-start-menu.png) |
| [v0.9.0/chain.gif](../../../docs/media/v0.9.0/chain.gif) | 32.40 | Earlier beta build; fixture | [sample](captures/play-docs-media-v0.9.0-chain.png) |
| [v0.9.0/result-reader.gif](../../../docs/media/v0.9.0/result-reader.gif) | 11.60 | Earlier beta build; fixture | [sample](captures/play-docs-media-v0.9.0-result-reader.png) |
| [v0.9.0/member-failover.gif](../../../docs/media/v0.9.0/member-failover.gif) | 11.60 | Earlier beta build; fixture | [sample](captures/play-docs-media-v0.9.0-member-failover.png) |
| [v0.9.0/setup.gif](../../../docs/media/v0.9.0/setup.gif) | 9.70 | Earlier beta build; fixture | [sample](captures/play-docs-media-v0.9.0-setup.png) |
| [tournament.gif](../../../docs/media/tournament.gif) | 18.12 | Historical; fixture | [sample](captures/play-docs-media-tournament.png) |
| [tournament-peers.gif](../../../docs/media/tournament-peers.gif) | 70.76 | Historical; fixture | [sample](captures/play-docs-media-tournament-peers.png) |
| [debate.gif](../../../docs/media/debate.gif) | 24.28 | Historical; fixture | [sample](captures/play-docs-media-debate.png) |
| [grill.gif](../../../docs/media/grill.gif) | 18.63 | Historical; live | [sample](captures/play-docs-media-grill.png) |
| [census.gif](../../../docs/media/census.gif) | 22.90 | Historical; live | [sample](captures/play-docs-media-census.png) |
| [crosscheck.gif](../../../docs/media/crosscheck.gif) | 17.63 | Historical; live | [sample](captures/play-docs-media-crosscheck.png) |
| [survey.gif](../../../docs/media/survey.gif) | 18.84 | Historical; live | [sample](captures/play-docs-media-survey.png) |
| [probe.gif](../../../docs/media/probe.gif) | 23.01 | Historical; live | [sample](captures/play-docs-media-probe.png) |
| [forge.gif](../../../docs/media/forge.gif) | 23.70 | Historical; live | [sample](captures/play-docs-media-forge.png) |
| [forecast.gif](../../../docs/media/forecast.gif) | 24.00 | Historical; live | [sample](captures/play-docs-media-forecast.png) |
| [decide.gif](../../../docs/media/decide.gif) | 23.00 | Historical; live | [sample](captures/play-docs-media-decide.png) |
| [negotiate.gif](../../../docs/media/negotiate.gif) | 23.00 | Historical; live | [sample](captures/play-docs-media-negotiate.png) |
| [blow_it_up.gif](../../../docs/media/blow_it_up.gif) | 24.90 | Historical; live | [sample](captures/play-docs-media-blow_it_up.png) |
| [readback.gif](../../../docs/media/readback.gif) | 24.50 | Historical; live | [sample](captures/play-docs-media-readback.png) |
| [debug.gif](../../../docs/media/debug.gif) | 24.50 | Historical; live | [sample](captures/play-docs-media-debug.png) |
| [trace.gif](../../../docs/media/trace.gif) | 22.90 | Historical; live | [sample](captures/play-docs-media-trace.png) |
| [rank.gif](../../../docs/media/rank.gif) | 22.90 | Historical; live | [sample](captures/play-docs-media-rank.png) |
| [tune.gif](../../../docs/media/tune.gif) | 24.80 | Historical; live | [sample](captures/play-docs-media-tune.png) |
| [bass_ackwards_prd.gif](../../../docs/media/bass_ackwards_prd.gif) | 23.90 | Historical; live | [sample](captures/play-docs-media-bass_ackwards_prd.png) |
| [v1.0.0/result-reader.gif](../../../docs/media/v1.0.0/result-reader.gif) | 12.00 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-result-reader.png) |
| [v1.0.0/sessions.gif](../../../docs/media/v1.0.0/sessions.gif) | 9.00 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-sessions.png) |
| [v1.0.0/help.gif](../../../docs/media/v1.0.0/help.gif) | 9.00 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-help.png) |
| [v1.0.0/themes.gif](../../../docs/media/v1.0.0/themes.gif) | 12.00 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-themes.png) |
| [v1.0.0/price-prompt.gif](../../../docs/media/v1.0.0/price-prompt.gif) | 14.80 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-price-prompt.png) |
| [v1.0.0/member-failover.gif](../../../docs/media/v1.0.0/member-failover.gif) | 26.00 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-member-failover.png) |
| [v1.0.0/tool-server.gif](../../../docs/media/v1.0.0/tool-server.gif) | 8.00 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-tool-server.png) |
| [v1.0.0/command-line.gif](../../../docs/media/v1.0.0/command-line.gif) | 10.60 | 1.0 candidate; fixture | [sample](captures/play-docs-media-v1.0.0-command-line.png) |

## Link-check inventory

The initial render had **111 distinct destinations: 37 GIFs, 35 fragments, six badge SVGs and 33 other pages/files**. Repeated image wrappers and repeated footer links were deduplicated. These results apply to the revision/time of inspection, not a guarantee about the moving branch later.

The GIFs are listed above. The other pages/files followed were:

| Destination as linked | Observed outcome |
|---|---|
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/banner.svg](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/banner.svg) | GitHub media file viewer loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/LICENSE](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/LICENSE) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/install.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/install.md) | Expected GitHub page/file loaded |
| [openrouter.ai/keys](https://openrouter.ai/keys) | Redirected to OpenRouter sign-in; return URL points to keys |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/getting-started.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/getting-started.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/install-proof/README.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/install-proof/README.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/modes/README.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/modes/README.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/demo.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/demo.md) | Expected GitHub page/file loaded |
| [Pinned live acceptance report](https://github.com/shoemoney/squad/blob/225c05835/docs/reports/v1.0.0-first-run-live.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/costs.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/costs.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/pricing-and-limits.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/pricing-and-limits.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/troubleshooting.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/troubleshooting.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/mcp.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/mcp.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/mcp-clients.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/mcp-clients.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/mcp-fixture-examples.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/mcp-fixture-examples.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/install-proof/refresh-branch-offline.txt](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/install-proof/refresh-branch-offline.txt) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/terminal-support.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/terminal-support.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/accessibility-and-scripting.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/accessibility-and-scripting.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/CHANGELOG.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/CHANGELOG.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/release/notes-v0.9.0-beta.1.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/release/notes-v0.9.0-beta.1.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/release/notes-v1.0.0.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/release/notes-v1.0.0.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/review-kit/v2/README.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/review-kit/v2/README.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/reports/v0.9.0-beta.1/report.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/reports/v0.9.0-beta.1/report.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/reports/m6-ops-security.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/reports/m6-ops-security.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/v1.0.0/index.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/v1.0.0/index.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/NOTICE](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/NOTICE) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/issues](https://github.com/shoemoney/squad/issues) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/releases](https://github.com/shoemoney/squad/releases) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/divider.svg](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/divider.svg) | GitHub media file viewer loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/release/INTEGRATION-STATE.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/release/INTEGRATION-STATE.md) | Expected GitHub page/file loaded |
| [github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/plans/after-v1-todo.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/plans/after-v1-todo.md) | Expected GitHub page/file loaded |

Fragment destinations followed (all resolved to an existing rendered target):

| Page | Fragment | Result |
|---|---|---|
| README or linked guide | [-contents](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-contents) | Target found |
| README or linked guide | [-quick-start](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-quick-start) | Target found |
| README or linked guide | [-the-guided-chain](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-the-guided-chain) | Target found |
| README or linked guide | [-how-it-works](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-how-it-works) | Target found |
| README or linked guide | [-why-it-is-different](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-why-it-is-different) | Target found |
| README or linked guide | [-modes](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-modes) | Target found |
| README or linked guide | [-read-the-result](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-read-the-result) | Target found |
| README or linked guide | [-around-the-room](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-around-the-room) | Target found |
| README or linked guide | [-tool-server-for-coding-agents](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-tool-server-for-coding-agents) | Target found |
| README or linked guide | [-pricing-and-limits](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-pricing-and-limits) | Target found |
| README or linked guide | [-member-fail-over](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-member-fail-over) | Target found |
| README or linked guide | [-command-reference](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-command-reference) | Target found |
| README or linked guide | [-platform-grid](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-platform-grid) | Target found |
| README or linked guide | [-troubleshooting](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-troubleshooting) | Target found |
| README or linked guide | [-whats-new](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-whats-new) | Target found |
| README or linked guide | [-roadmap](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-roadmap) | Target found |
| README or linked guide | [-evidence-and-limits](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-evidence-and-limits) | Target found |
| README or linked guide | [from-source](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/install.md#from-source) | Target found |
| README or linked guide | [-coming-in-10](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-coming-in-10) | Target found |
| README or linked guide | [-sessions-and-saved-files](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/getting-started.md#-sessions-and-saved-files) | Target found |
| README or linked guide | [-the-price-rules](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-the-price-rules) | Target found |
| README or linked guide | [-measured-on-real-models-2026-12-03](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-measured-on-real-models-2026-12-03) | Target found |
| README or linked guide | [-license](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-license) | Target found |
| README or linked guide | [-contributing](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#-contributing) | Target found |
| README or linked guide | [top](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md#top) | Target found |
| ROADMAP | [-squad-roadmap](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md#-squad-roadmap) | Target found |
| ROADMAP | [-the-thirty-second-version](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md#-the-thirty-second-version) | Target found |
| ROADMAP | [-shipped](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md#-shipped) | Target found |
| ROADMAP | [-now-100-release-qualification](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md#-now-100-release-qualification) | Target found |
| ROADMAP | [-next-planned-for-the-first-releases-after-10](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md#-next-planned-for-the-first-releases-after-10) | Target found |
| ROADMAP | [-later-planned-no-commitment](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md#-later-planned-no-commitment) | Target found |
| ROADMAP | [-how-seats-will-work](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md#-how-seats-will-work) | Target found |
| ROADMAP | [-how-the-web-front-end-will-work](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md#-how-the-web-front-end-will-work) | Target found |
| ROADMAP | [-exploring-not-committed](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md#-exploring-not-committed) | Target found |
| ROADMAP | [-plans-not-promises](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md#-plans-not-promises) | Target found |

Direct badge destinations all rendered SVG documents: [status: prerelease](https://camo.githubusercontent.com/0927f56531b9ba6b138771c53d38e94fa21408eb18c31ad8af71d62acfa071a5/68747470733a2f2f696d672e736869656c64732e696f2f62616467652f7374617475732d70726572656c656173652d6f72616e6765), [latest: 0.9.0-beta.1](https://camo.githubusercontent.com/8661c5299d4bdee64823173474f46b2163f5fab94a9cab32ee197282ac763ff6/68747470733a2f2f696d672e736869656c64732e696f2f62616467652f6c61746573742d302e392e302d2d626574612e312d626c7565), [1.0.0: in qualification](https://camo.githubusercontent.com/3d59f66bace9bd5129ea70020454f67908aebcb5f64b6de7fffffdd8080e8fb5/68747470733a2f2f696d672e736869656c64732e696f2f62616467652f312e302e302d696e2532307175616c696669636174696f6e2d79656c6c6f77), [Rust](https://camo.githubusercontent.com/944fd21bd2a00535fcde6aa16b4a6e480d708851bc2dfd09a57e7506fdf71b92/68747470733a2f2f696d672e736869656c64732e696f2f62616467652f527573742d6237343130653f6c6f676f3d72757374266c6f676f436f6c6f723d7768697465), [macOS arm64 | Linux x64](https://camo.githubusercontent.com/288e3143bb72d136d2a62c0ddab45bc692bba56ae3c7022f8b128c772db58c9c/68747470733a2f2f696d672e736869656c64732e696f2f62616467652f6d61634f5325323061726d36342532302537432532304c696e75782532307836342d696e666f726d6174696f6e616c), [now: 1.0.0 qualification](https://camo.githubusercontent.com/b5e9ab683bba00fefd214dea5ba6b3297b9948bb1553175a5482dc1a250411f3/68747470733a2f2f696d672e736869656c64732e696f2f62616467652f6e6f772d312e302e302532307175616c696669636174696f6e2d79656c6c6f77).

## Capture organization

**95 PNG captures** are saved under [captures/](captures/). `readme-desktop-*` and `roadmap-desktop-*` cover sections and expanded details; `*-phone-*` cover page tops and phone problem areas. `play-docs-media-*` contains one sampled frame per recording. The initial branch-view captures and final pinned-view captures depict the same reviewed source revision. The late 607-line revision is excluded from the committed evidence.

Only this report and its captures are part of this review change. Browser tabs opened for the review were closed. No application or project documentation was edited.
