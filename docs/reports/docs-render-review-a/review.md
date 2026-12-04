# Squad rendered documentation review

Reviewed 2026-12-03. The main obstacle for a newcomer is the quick start's version mismatch. The cost evidence also needs reconciliation, and several diagrams and recordings lose their meaning at phone width.

## How I looked

- Opened the actual [README](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md) and [roadmap](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md) in Chrome 158 on this Mac, logged out of GitHub, light appearance, with the default GitHub file tree visible.
- Reviewed at **1280 × 800 CSS px** and **390 × 844 CSS px**, without zooming. Some PNGs have twice the CSS dimensions because of display pixel density.
- No browser tab existed initially. Opened one tab, reused it for both pages and every destination, then closed it.
- Read the rendered sections, opened the authored disclosure blocks, scrolled every Mermaid frame into view, waited for drawing, and reloaded to resolve initial cropped/short frames. **All 15 diagrams eventually drew**, including the sequence diagram inside a disclosure. No persistent blank-diagram finding.
- Repeated the diagram captures after fresh navigation at phone width. Some excess frame height seen after desktop-to-phone resizing disappeared; that transient spacing is excluded from findings.
- Played the six embedded current recordings and followed all 25 distinct recording links, allowing at least one complete loop at each linked destination. Sampled frames during playback; did not attempt to read every line of every historical terminal transcript. Playback intervals and captures are below.
- Followed **104 unique rendered article link destinations**, deduplicating repeated destinations across the pages: 33 fragment links, 10 badge asset links, 25 GIF links, and 36 other destinations. Fragment targets existed. Badge images loaded inline; their standalone destinations are image views rather than ordinary document pages.
- Checked claims against this checkout at **2b55da834d7d130fe4e7162550376ace73fe4224**, the matching remote documentation branch head, repository evidence, and the rendered release list.
- Did not install or run Squad, make provider calls, enter a key, rerun the workspace suite, or test physical phone hardware. This is a rendered-document review with repository claim checks, not a fresh product acceptance test.
- Saved **86 PNG captures**. No project content was changed.

## Scores

Scores apply to the two-page visitor experience; the first-screen and getting-started scores primarily concern the README.

| # | Criterion | Score | Evidence |
|---|---|---:|---|
| 1 | First screen | **4/10** | At 1280 × 800, GitHub chrome, the banner and nine badges occupy the first screen. The pain, measured $0.29, installer and working demonstration are below it. [readme-desktop-top.png](captures/readme-desktop-top.png); finding 4. |
| 2 | Honest and consistent | **6/10** | Prerelease/candidate labels are explicit, and most mechanical claims have repository support. The quick start pairs stable installation with candidate expectations; $0.86 lacks a matching linked receipt; universal pricing language exceeds the linked live evidence. Findings 1–3 and the claim table. |
| 3 | Scannable | **7/10** | Contents links work, headings are descriptive, and disclosures help. Core ideas, How it works and The guided chain repeat the conceptual introduction before Quick start; the pie chart repeats the immediately following groups. [readme-desktop-04.png](captures/readme-desktop-04.png), [readme-desktop-07.png](captures/readme-desktop-07.png); finding 8. |
| 4 | Diagrams | **5/10** | All draw after waiting. The vertical process and fail-over diagrams explain useful relationships. The horizontal chain, sequence, pricing flow and release timeline become tiny; controls cover labels. The timeline is already small on desktop. [readme-phone-diagram-4.png](captures/readme-phone-diagram-4.png), [roadmap-phone-diagram-2.png](captures/roadmap-phone-diagram-2.png); finding 5. |
| 5 | Recordings and images | **7/10** | All authored images load. Current recordings show their captions' behavior and disclose synthetic beta fixtures; historical clips are separated and labelled. Text becomes unreadable on phones, old clips are dense even on desktop, and candidate paid approval has no current recording. Findings 6 and 9. |
| 6 | Getting started | **5/10** | Copyable commands and a clear expected-screen paragraph exist, but the installed version does not deliver that paragraph's candidate behavior. The stable setup instruction appears after the recording and first-run table. [readme-desktop-13.png](captures/readme-desktop-13.png), [readme-desktop-setup-played.png](captures/readme-desktop-setup-played.png); finding 1. |
| 7 | Roadmap | **8/10** | Shipped/Now/Next/Later/Exploring and the five unchecked release gates are easy to distinguish. “Not released” is explicit. “Ships in the first release after 1.0” conflicts with the closing refusal to commit to a release. [roadmap-desktop-04.png](captures/roadmap-desktop-04.png); finding 7. |
| 8 | Phone width | **6/10** | Both documents remain 390 CSS px wide; tables with wider content have their own horizontal scrolling. Body text and contents wrap. Tiny diagram labels, overlaid controls, heavily wrapped tables and reduced terminal recordings make the experience awkward. [readme-phone-contents.png](captures/readme-phone-contents.png), [readme-phone-platforms.png](captures/readme-phone-platforms.png); findings 5–6. |

## Findings, most serious first

### 1. Quick start describes a different version from the one its commands install

**Page / section:** README — lead installer, Quick start, Platform grid.

The copyable quick-start block installs the latest stable release, exports PATH, prints a version and runs `squad`. Directly below it, “You should see” describes automatic setup and Cheap/Mid/Premium presets on the unreleased candidate. The page itself later says the command installs **v0.8.0**, where the newcomer must first run `squad setup`. That correction comes after a recording and a four-row first-run table. The “What's new” table also distinguishes beta manual setup from candidate automatic setup. The 🆕 marker acknowledges the distinction, but does not make the pasted sequence produce the promised screen.

**Captures:** [readme-desktop-13.png](captures/readme-desktop-13.png); [readme-desktop-setup-played.png](captures/readme-desktop-setup-played.png); [readme-phone-quick-start.png](captures/readme-phone-quick-start.png). The rendered [release list](https://github.com/shoemoney/squad/releases) confirms stable v0.8.0.

**Check a fix:** On a fresh supported machine, copy the displayed sequence verbatim, record `squad --version`, and compare each subsequent screen with the adjacent expected result. The setup prerequisite and release selection must be visible before the commands are copied.

### 2. The measured-cost presentation does not reconcile with its linked receipts

**Page / section:** README — Proof; Pricing and limits → Measured on real models.

The **$0.29 Cheap** figure rounds the linked round-three **$0.293141** correctly. That same row says workflow PASS but **PRD quality FAIL**. The headline presents the saved PRD without that qualification.

The **$0.86 Mid** bar and table have no matching amount in the linked live report. Its Mid run records **$0.912328 including setup/resume**. The five listed task-stage amounts total **$0.847193**, so excluding setup still does not explain $0.86 to the nearest cent. The Mid result also required Tournament-only selection and a same-session budget relaunch. “One run each” and “prices move” do not explain which costs the displayed number includes.

**Captures:** [readme-desktop-10.png](captures/readme-desktop-10.png); [readme-desktop-lead.png](captures/readme-desktop-lead.png). **Repository evidence:** [live receipts](../v1.0.0-first-run-live.md), round three and “Mid chain and budget behavior.”

**Check a fix:** Trace each displayed value to a named revision, scenario and set of receipt rows; sum those rows and check rounding. Identify whether setup, retries and resume checks count, and whether the saved artifact passed its document-quality check. No new paid run is needed merely to reconcile existing receipts.

### 3. Universal candidate pricing claims are stronger than the linked acceptance evidence

**Page / section:** README — What's new; Why it is different; Pricing and limits; guided-chain “Enter” language. Roadmap — Now.

The README states that **every paid step** shows a likely and maximum price, and that Enter **never changes** the chosen class. The linked live report records Patch as “priced when you start,” without a numeric price, and describes a Mid full-path review that selected Free models by default, requiring `t` to retain Mid. Later repository repair notes describe fixes, so this is an **evidence/version mismatch**, not a claim that those historical defects necessarily remain in the current code. A stranger cannot tell which current guarantee has a matching live pass. The roadmap's “In qualification” wording is appropriately more cautious.

**Captures:** [readme-desktop-09.png](captures/readme-desktop-09.png); [roadmap-desktop-03.png](captures/roadmap-desktop-03.png). **Evidence:** [live report](../v1.0.0-first-run-live.md); [repair report](../v1.0.0-first-run-and-attack-recovery.md).

**Check a fix:** Match the public wording to source-pinned acceptance evidence. For a behavioral pass, exercise all five paid stages and an insufficient-budget choice, recording numeric quotes, selected class and dispatched roster. Keep unresolved or historical results distinguishable from current passes.

### 4. The first screen does not introduce the problem or show the app working

**Page / section:** README — top.

At the requested desktop width, the initial screen ends at the badges. The problem statement, outcome, believable measured amount, installation command and actual app recording are all farther down. On the phone, even the pain paragraph only begins near the bottom of the initial viewport. The banner communicates branding and model seats, but does not demonstrate the planning workflow.

**Captures:** [readme-desktop-top.png](captures/readme-desktop-top.png); [readme-phone-top.png](captures/readme-phone-top.png).

**Check a fix:** Open the exact GitHub URL in a clean tab at 1280 × 800 and 390 × 844, with no scrolling. Ask a first-time reader to identify the problem, outcome, demonstration, measured result and install action from that screen.

### 5. Several drawn diagrams are not legible without zooming, and controls obscure content

**Page / sections:** README — Core ideas, sequence disclosure, guided chain, pricing flow, cost chart, MCP, Roadmap. Roadmap — horizon overview, Shipped timeline, Now, seats and web diagrams.

Fresh phone loads confirm the problem. The six-node guided chain is reduced to tiny labels; the release timeline's dates and themes are smaller still. The default diagram controls occupy a substantial part of the phone frame and overlap nodes or the Mid bar. On desktop, the eight-column release timeline still uses very small type. By contrast, the vertical “How it works” flow and fail-over state diagram retain much better label sizes. **All diagrams draw**; this finding concerns readability and information density, not missing content.

**Captures:** [readme-phone-diagram-1.png](captures/readme-phone-diagram-1.png); [readme-phone-diagram-3.png](captures/readme-phone-diagram-3.png); [readme-phone-diagram-4.png](captures/readme-phone-diagram-4.png); [readme-phone-diagram-7.png](captures/readme-phone-diagram-7.png); [roadmap-phone-diagram-2.png](captures/roadmap-phone-diagram-2.png); [roadmap-desktop-02.png](captures/roadmap-desktop-02.png).

**Check a fix:** Reload at each width, scroll each frame into view and wait for its height to settle. Read every label without zoom or pan, with the normal controls present. Check both the rendered picture and its table/text equivalent.

### 6. Recordings load but cannot be read comfortably at phone width

**Page / sections:** README — hero, guided chain, saved reader, fail-over and setup; older per-mode recording links.

The current GIFs are **1312 px wide**, reduced to about **324 CSS px** in the phone article. Even their useful close-ups have very small terminal text; setup roster names and supporting reader details are hard to read. Older full-terminal clips such as Grill, Census and Tune contain dense prose or JSON at desktop width. The historical disclosure honestly warns that those screens are old, and time cuts/exports are visibly labelled in the clips where used.

**Captures:** [readme-phone-quick-start.png](captures/readme-phone-quick-start.png); [readme-phone-diagram-8.png](captures/readme-phone-diagram-8.png); [recording-grill.png](captures/recording-grill.png); [recording-census.png](captures/recording-census.png); [recording-tune.png](captures/recording-tune.png).

**Check a fix:** Play each recording at the displayed 390 px page width without zooming or opening another view. Verify that the action named by its caption can be followed and that the important terminal words can be read at playback speed.

### 7. One roadmap status sounds like a release promise

**Page / section:** Roadmap — Next; Plans, not promises.

The ARM64/static-build status says **“Ships in the first release after 1.0.”** The closing paragraph says nothing after Now commits to a date **or a release**. Those statements imply different certainty. The plain-mode neighbor is more conditional: “Ships when that test is clean.” This does not undermine the otherwise clear horizon structure.

**Captures:** [roadmap-desktop-04.png](captures/roadmap-desktop-04.png); [roadmap-desktop-09.png](captures/roadmap-desktop-09.png).

**Check a fix:** Read only the overview, Next statuses and closing disclaimer. Each item should convey the same level of commitment in all three places.

### 8. Repeated conceptual material delays the practical path

**Page / sections:** README — Core ideas, How it works, The guided chain, Modes.

The visitor gets a feature mindmap, a general draft/rank/attack/patch flow, the detailed five-step chain, then a pie chart of mode groups and the groups themselves. The pie chart adds percentages to categories whose counts are already supplied; it does not help choose a mode. The contents links are effective, but a linear first reading takes several screens of repeated explanation before Quick start.

**Captures:** [readme-desktop-04.png](captures/readme-desktop-04.png); [readme-desktop-05.png](captures/readme-desktop-05.png); [readme-desktop-06.png](captures/readme-desktop-06.png); [readme-desktop-07.png](captures/readme-desktop-07.png).

**Check a fix:** Time a new reader finding installation, choosing a first mode and identifying the saved output. Check whether each retained diagram answers a distinct question beyond the neighboring prose/table.

### 9. Important candidate behavior has no current recording

**Page / sections:** README — What's new; Pricing and limits; Tool server; Quick start.

The current recordings are explicitly beta fixtures, which is honest. They do not demonstrate the candidate's paid preset selection, likely/maximum quote, refusal or hard-ceiling decision, or automatic first-run setup. MCP has a topology diagram and configuration links, but no visible client-to-saved-result journey on these pages.

**Captures:** [readme-desktop-09.png](captures/readme-desktop-09.png); [readme-desktop-12.png](captures/readme-desktop-12.png); [readme-desktop-13.png](captures/readme-desktop-13.png).

**Sections deserving a recording with no matching current one:** candidate first run and paid presets; paid quote/ceiling approval; budget/context recovery choices; MCP client invocation through a saved result. The existing chain does show ordinary progress and fail-over; it does not cover all these branches. Planned roadmap features do not need recordings before they exist.

**Check a fix:** Compare each clip against its caption, visible build version and claimed behavior. A current fixture can demonstrate controls if its synthetic scope is labelled; a price or model-quality claim needs its own real-run evidence.

### 10. “Full-size recording” still lands in a scaled GitHub viewer

**Page / sections:** README — all six current recording captions.

These links open GitHub blob pages, with file navigation and a content-column image. For example, the 1312 px hero is still scaled inside the roughly 927 px desktop content area. The destination works, but the label suggests a native-size escape from the small inline view that the first landing does not deliver.

**Captures:** [recording-hero.png](captures/recording-hero.png); [recording-result-reader.png](captures/recording-result-reader.png).

**Check a fix:** Follow the caption link at the requested widths and compare displayed image width with its intrinsic width. Confirm that a visitor can reach and read the intended larger view, or that the label accurately names the destination.

## Claim checks

“Supported” means matching code, repository evidence or release-list support was found. It does not mean the behavior was freshly executed during this review.

| # | Specific claim | Check and result |
|---|---|---|
| 1 | Latest published release is v0.9.0-beta.1, a prerelease | **Supported.** Rendered Releases page labels it Pre-release and dates it 2026-12-03. [releases-desktop.png](captures/releases-desktop.png). |
| 2 | Latest stable is v0.8.0 | **Supported.** Releases labels 0.8.0 Latest; beta notes explicitly say stable users remain on it. |
| 3 | 1.0.0 is not released | **Supported.** No 1.0 release in the rendered list; [Cargo.toml](../../../Cargo.toml) remains 0.9.0-beta.1 and [1.0 notes](../../release/notes-v1.0.0.md) are draft. |
| 4 | Unpinned installer chooses stable | **Supported.** [install.sh](../../../install.sh), `resolve_latest`, resolves GitHub `releases/latest`; release list and [install guide](../../install.md) agree about v0.8.0. |
| 5 | Pasted quick start produces automatic setup and paid presets | **Mismatch.** The pasted commands choose stable while the expected result describes candidate behavior; finding 1. |
| 6 | Bare fresh candidate launch opens setup | **Supported in code.** [main.rs](../../../crates/squad-cli/src/main.rs), `first_model_setup`/`needs_setup`, invokes the wizard for a fresh interactive launch. Not executed here. |
| 7 | Cheap, Mid and Premium exist; paid default is Mid | **Supported in code.** [wizard.rs](../../../crates/squad-cli/src/wizard.rs) applies `PaidPriceClass::Mid` and maps 1/3/other selections to Cheap/Premium/Mid. |
| 8 | Catalog has 34 models | **Supported.** Counted 34 keys in [catalog.json](../../../catalog.json). |
| 9 | Catalog has 11 free and 23 paid models | **Supported.** 11 catalog keys end in `:free`; 23 do not. This is packaged inventory, not a live availability check. |
| 10 | There are 19 modes | **Supported.** Counted 19 [ContestKind](../../../crates/squad-protocol/src/contest.rs) variants and compared the [captured modes output](../../install-proof/refresh-branch-offline.txt). |
| 11 | Source toolchain is Rust 1.99.1 | **Supported.** [rust-toolchain.toml](../../../rust-toolchain.toml) pins 1.99.1; workspace minimum is 1.99. |
| 12 | Published target grid is macOS arm64 and Linux x64 | **Supported.** [dist-workspace.toml](../../../dist-workspace.toml) lists aarch64-apple-darwin and x86_64-unknown-linux-gnu; rendered releases have those archives. |
| 13 | Linux archive requires glibc 2.35+; musl is not shipped | **Supported by docs/release evidence.** [Install guide](../../install.md) and rendered beta release notes agree; no fresh Linux installation here. |
| 14 | Apache-2.0 license | **Supported.** [LICENSE](../../../LICENSE) is Apache License, Version 2.0; NOTICE destination resolves. |
| 15 | Rust/Ratatui terminal application | **Supported.** Rust workspace and [TUI dependencies](../../../crates/squad-tui/Cargo.toml) include Ratatui 0.30. |
| 16 | Local SQLite sessions | **Supported.** [Store dependencies](../../../crates/squad-store/Cargo.toml) bundle rusqlite, with the event/session store in that crate. |
| 17 | Daily default is $150 | **Supported.** [constants.rs](../../../crates/squad-protocol/src/constants.rs) sets `DEFAULT_DAILY_MAX_USD = 150.0`. |
| 18 | Confirmation threshold default is $2 | **Supported.** Same constants file sets `DEFAULT_DEBATE_CONFIRM_USD = 2.0`. |
| 19 | Minimum interactive terminal is 80 × 24 | **Supported.** [layout.rs](../../../crates/squad-tui/src/layout.rs) defines MIN_WIDTH 80 and MIN_HEIGHT 24; app checks them. |
| 20 | MCP offers five direct review tools and paid ones require max_usd | **Supported.** [MCP declarations](../../../crates/squad-cli/src/mcp/mod.rs) expose Nancy, Blow it up, tournament, Grill and Forge; [backend](../../../crates/squad-cli/src/mcp/backend/modes.rs) rejects paid/unknown-price selection without a ceiling. |
| 21 | MCP uses stdio or authenticated HTTP | **Supported.** [Captured help](../../install-proof/refresh-branch-offline.txt) and [HTTP implementation](../../../crates/squad-cli/src/mcp/http.rs) agree. |
| 22 | Fail-over retains role/input, with paid bounds and free restrictions | **Supported in code.** [failover.rs](../../../crates/squad-core/src/router/failover.rs) implements replacement eligibility and original-call pricing checks. Current recording visibly shows takeover. |
| 23 | Peer ballots and Tune's frozen executor do not substitute members | **Supported.** Same file explicitly declines TuneExecute and a fixed-voter tournament ballot. |
| 24 | Cheap full-chain measured cost was $0.29 | **Supported with qualification.** [Live report](../v1.0.0-first-run-live.md) records $0.293141, but marks PRD quality FAIL; finding 2. |
| 25 | Mid full-chain measured cost was $0.86 | **Not substantiated by linked receipt.** Its Mid total is $0.912328; listed task-stage subtotal is $0.847193. Finding 2. |
| 26 | Every paid step has numeric likely/max quotes; Enter never changes class | **Not established by linked live evidence.** It records missing Patch quotes and a Mid-to-Free default; later repair notes need a matching current live pass. Finding 3. |
| 27 | 4,000+ tests | **Supported as a reported suite size.** [Repair report](../v1.0.0-first-run-and-attack-recovery.md) records 4,050 passes at 2380d62ae0. The [batch-seven gate](../v1.0.0-batch7-gate.json) records 3,900 at a different revision. No exact-head count or suite rerun here. |
| 28 | Plain mode is not yet a full interactive wizard | **Supported.** [Captured help](../../install-proof/refresh-branch-offline.txt) describes headless alternatives; roadmap makes the numbered interactive journey a future release item. |
| 29 | ARM64 is built/verified but deferred beyond 1.0 | **Partially supported.** [Integration state](../../release/INTEGRATION-STATE.md), “Green platform boundary,” names verified ARM64 revision 95e065f27 and defers it. A direct board transcript is not linked from the roadmap and was not independently reproduced. |
| 30 | Later seats, media and web work are plans; SQLite stays authoritative and Redis is optional | **Supported as planning intent.** [After-v1 working list](../../plans/after-v1-todo.md) matches the roadmap's scope and architecture wording. Not shipped-behavior claims. |
| 31 | Commands and resume behavior match branch help | **Supported.** Compared the command table, `-r`, new-session default, doctor and MCP against [captured branch help](../../install-proof/refresh-branch-offline.txt). |

## Links that failed or surprised

**Failed links: none found among the 104 distinct article destinations followed.** All 33 document fragment targets existed. Every authored inline image had a completed load and nonzero natural dimensions.

- **Surprising:** the six “Full-size recording” links land in GitHub file viewers and still scale the image; finding 10.
- **Expected authentication:** [openrouter.ai/keys](https://openrouter.ai/keys) lands on “Sign In | OpenRouter” for this logged-out session. No key was entered.
- **Reachable but mismatched evidence:** [First-run live receipts](../v1.0.0-first-run-live.md) resolves correctly, but does not establish all neighboring claims; findings 2–3.
- Links in disclosure blocks were included, including all historical recordings, settings/recovery details, prerequisite links and the roadmap's owner working list. GitHub's global navigation/file-tree links were outside the authored-page link inventory.

## Capture index

Desktop section captures are viewport captures, not full-page composites. A long section may continue below its capture.

| README section | Desktop capture |
|---|---|
| Initial screen | [readme-desktop-top.png](captures/readme-desktop-top.png) |
| Lead proof / demo | [readme-desktop-lead.png](captures/readme-desktop-lead.png) |
| 📚 Contents | [readme-desktop-01.png](captures/readme-desktop-01.png) |
| 🚦 What's new | [readme-desktop-02.png](captures/readme-desktop-02.png) |
| 🥋 Why it is different | [readme-desktop-03.png](captures/readme-desktop-03.png) |
| 💡 Core ideas | [readme-desktop-04.png](captures/readme-desktop-04.png) |
| 🧠 How it works | [readme-desktop-05.png](captures/readme-desktop-05.png) |
| 🧭 The guided chain | [readme-desktop-06.png](captures/readme-desktop-06.png) |
| 🥊 Modes | [readme-desktop-07.png](captures/readme-desktop-07.png) |
| 📖 Read the result | [readme-desktop-08.png](captures/readme-desktop-08.png) |
| 💸 Pricing and limits | [readme-desktop-09.png](captures/readme-desktop-09.png) |
| 📏 Measured on real models, 2026-12-03 | [readme-desktop-10.png](captures/readme-desktop-10.png) |
| 🛟 Member fail-over | [readme-desktop-11.png](captures/readme-desktop-11.png) |
| 🔌 Tool server for coding agents | [readme-desktop-12.png](captures/readme-desktop-12.png) |
| 🚀 Quick start | [readme-desktop-13.png](captures/readme-desktop-13.png) |
| 🎹 Command reference | [readme-desktop-14.png](captures/readme-desktop-14.png) |
| 📦 Platform grid | [readme-desktop-15.png](captures/readme-desktop-15.png) |
| 🔧 Troubleshooting | [readme-desktop-16.png](captures/readme-desktop-16.png) |
| 📍 Roadmap | [readme-desktop-17.png](captures/readme-desktop-17.png) |
| 🧪 Evidence and limits | [readme-desktop-18.png](captures/readme-desktop-18.png) |
| 📄 License | [readme-desktop-19.png](captures/readme-desktop-19.png) |
| 🤝 Contributing | [readme-desktop-20.png](captures/readme-desktop-20.png) |

The expanded sequence is in [readme-desktop-sequence.png](captures/readme-desktop-sequence.png). Current inline playback captures also include [hero](captures/readme-desktop-hero-played.png), [chain](captures/readme-desktop-chain-played.png), [start-menu](captures/readme-desktop-start-menu-played.png), [result-reader](captures/readme-desktop-result-reader-played.png), [member-failover](captures/readme-desktop-member-failover-played.png), [setup](captures/readme-desktop-setup-played.png).

| Roadmap section | Desktop capture |
|---|---|
| Initial screen | [roadmap-desktop-top.png](captures/roadmap-desktop-top.png) |
| ⚡ The thirty-second version | [roadmap-desktop-01.png](captures/roadmap-desktop-01.png) |
| ✅ Shipped | [roadmap-desktop-02.png](captures/roadmap-desktop-02.png) |
| 🔨 Now: 1.0.0, release qualification | [roadmap-desktop-03.png](captures/roadmap-desktop-03.png) |
| ⬜ Next: the first releases after 1.0 | [roadmap-desktop-04.png](captures/roadmap-desktop-04.png) |
| ⬜ Later: planned | [roadmap-desktop-05.png](captures/roadmap-desktop-05.png) |
| 🪑 How seats will work | [roadmap-desktop-06.png](captures/roadmap-desktop-06.png) |
| 🌐 How the web front end will work | [roadmap-desktop-07.png](captures/roadmap-desktop-07.png) |
| 💭 Exploring, not committed | [roadmap-desktop-08.png](captures/roadmap-desktop-08.png) |
| 🙋 Plans, not promises | [roadmap-desktop-09.png](captures/roadmap-desktop-09.png) |

The seats diagram after reloading is also captured in [roadmap-desktop-seats-reload.png](captures/roadmap-desktop-seats-reload.png).

Phone tops: [readme-phone-top.png](captures/readme-phone-top.png), [roadmap-phone-top.png](captures/roadmap-phone-top.png). Other phone areas: [readme-phone-contents.png](captures/readme-phone-contents.png), [readme-phone-quick-start.png](captures/readme-phone-quick-start.png), [readme-phone-platforms.png](captures/readme-phone-platforms.png).

| Diagram, in document order | Phone capture |
|---|---|
| README — Core ideas | [readme-phone-diagram-1.png](captures/readme-phone-diagram-1.png) |
| README — How it works | [readme-phone-diagram-2.png](captures/readme-phone-diagram-2.png) |
| README — Sequence disclosure | [readme-phone-diagram-3.png](captures/readme-phone-diagram-3.png) |
| README — Guided chain | [readme-phone-diagram-4.png](captures/readme-phone-diagram-4.png) |
| README — Modes pie | [readme-phone-diagram-5.png](captures/readme-phone-diagram-5.png) |
| README — Pricing flow | [readme-phone-diagram-6.png](captures/readme-phone-diagram-6.png) |
| README — Measured cost | [readme-phone-diagram-7.png](captures/readme-phone-diagram-7.png) |
| README — Fail-over | [readme-phone-diagram-8.png](captures/readme-phone-diagram-8.png) |
| README — MCP | [readme-phone-diagram-9.png](captures/readme-phone-diagram-9.png) |
| README — Roadmap overview | [readme-phone-diagram-10.png](captures/readme-phone-diagram-10.png) |
| Roadmap — Horizon overview | [roadmap-phone-diagram-1.png](captures/roadmap-phone-diagram-1.png) |
| Roadmap — Release timeline | [roadmap-phone-diagram-2.png](captures/roadmap-phone-diagram-2.png) |
| Roadmap — Now release journey | [roadmap-phone-diagram-3.png](captures/roadmap-phone-diagram-3.png) |
| Roadmap — Seats | [roadmap-phone-diagram-4.png](captures/roadmap-phone-diagram-4.png) |
| Roadmap — Web front end | [roadmap-phone-diagram-5.png](captures/roadmap-phone-diagram-5.png) |

## Recording playback ledger

Each destination loaded and played for at least the interval below, which exceeds one encoded loop (including the roughly 71-second peer tournament). Screens are sampled during playback; the PNGs are not substitute recordings. The six current clips were also viewed embedded in the README. Historical clips were viewed at their linked GitHub destinations.

| Recording | Playback interval, seconds | Capture |
|---|---:|---|
| Beta fixture — hero | 30 | [frame](captures/recording-hero.png) |
| Beta fixture — chain | 34 | [frame](captures/recording-chain.png) |
| Beta fixture — start-menu | 13 | [frame](captures/recording-start-menu.png) |
| Older gallery — tournament | 20 | [frame](captures/recording-tournament.png) |
| Older gallery — tournament-peers | 73 | [frame](captures/recording-tournament-peers.png) |
| Older gallery — debate | 26 | [frame](captures/recording-debate.png) |
| Older gallery — grill | 20 | [frame](captures/recording-grill.png) |
| Older gallery — census | 25 | [frame](captures/recording-census.png) |
| Older gallery — crosscheck | 19 | [frame](captures/recording-crosscheck.png) |
| Older gallery — survey | 21 | [frame](captures/recording-survey.png) |
| Older gallery — probe | 25 | [frame](captures/recording-probe.png) |
| Older gallery — forge | 26 | [frame](captures/recording-forge.png) |
| Older gallery — forecast | 26 | [frame](captures/recording-forecast.png) |
| Older gallery — decide | 25 | [frame](captures/recording-decide.png) |
| Older gallery — negotiate | 25 | [frame](captures/recording-negotiate.png) |
| Older gallery — blow_it_up | 27 | [frame](captures/recording-blow_it_up.png) |
| Older gallery — readback | 27 | [frame](captures/recording-readback.png) |
| Older gallery — debug | 27 | [frame](captures/recording-debug.png) |
| Older gallery — trace | 25 | [frame](captures/recording-trace.png) |
| Older gallery — rank | 25 | [frame](captures/recording-rank.png) |
| Older gallery — tune | 27 | [frame](captures/recording-tune.png) |
| Older gallery — bass_ackwards_prd | 26 | [frame](captures/recording-bass_ackwards_prd.png) |
| Beta fixture — result-reader | 13 | [frame](captures/recording-result-reader.png) |
| Beta fixture — member-failover | 13 | [frame](captures/recording-member-failover.png) |
| Beta fixture — setup | 11 | [frame](captures/recording-setup.png) |

## Review boundary

This report and its captures are the complete change. Rendering was visually inspected, linked destinations were followed, claim support was checked, and every saved PNG passed an image-integrity check. Product behavior and the current-head test suite were not re-certified by this document review.

