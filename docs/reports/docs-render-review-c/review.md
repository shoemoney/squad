# Rendered README and roadmap review

Reviewed 2026-12-03, against `docs/v1.0.0-final-readme` at `03f4f043cc8ae68122537e448da321bb3266798c`.

## How I looked

I opened the requested [README](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md) and [roadmap](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md) in Chrome 158 on this machine, signed out of GitHub. I used one browser tab throughout and closed it afterward. Desktop was 1280 × 800 CSS pixels with GitHub's default file tree visible; phone was 390 × 800, at normal zoom. Phone testing resized the desktop browser; it was not a physical phone or a mobile user agent.

I read the rendered pages, scrolled through their sections, opened their substantive disclosure blocks, inspected all eight README diagrams and all three roadmap diagrams at both widths, and waited after bringing each frame into view. All eleven diagrams drew. No persistent blank diagram required a reload. Captures preserve both the GitHub chrome and the actual media served.

I let each of the twelve current recordings play for at least its full duration at desktop and phone widths. At phone width I verified that setup, chain, tournament, pricing and fail-over actually selected their `-close.gif` sources. The opening hero also uses the close-up on desktop. I separately opened and played all six archived beta recordings and all nineteen older per-mode clips, once each at desktop width. These are links inside the archive, not nineteen inline phone recordings. The longest was the older peer tournament, about 71 seconds. The capture sequences sample playback; PNGs are not continuous video records.

I followed all **115 distinct rendered article link destinations**, including heading permalinks, image links, disclosure-block links, the archive, external destinations and fragments. Repeated links to the same destination were deduplicated; GitHub's navigation and file-tree links were outside the two articles' scope. All checked fragments had a target. The known-pending source-install anchor now resolves. The linked OpenRouter key page leads to sign-in, as expected when signed out.

Repository reads were used to check claims after the rendered inspection, not as a substitute for it. I did not install or run Squad, make provider calls, rerun the 4,050-test gate, or repeat the clean-machine and ARM-board acceptance tests. A receipt-backed claim below means that the named receipt supports it, not that the experiment was repeated here.

**Independence limitation:** I did not open any `docs-render-review-*` report or another review of these pages. During the required link pass, the linked install-verification index returned a closing paragraph summarizing earlier documentation reviews. I did not follow those reviews or use that summary to form findings. The visual findings about phone media and repetition had already been recorded before this incidental exposure.

## Scores

| Criterion | Score | Evidence |
|---|---:|---|
| 1. First screen | **7/10** | Desktop shows the problem, mechanism, a moving tournament, $0.29 and the install command, although the command sits at the lower edge and the synthetic caption is below it. At 390 px the banner, badges and hero precede the problem statement; the initial screen does not explain the product or show installation. [Desktop](captures/readme-desktop-first.png), [phone](captures/readme-phone-first.png), [next phone view](captures/readme-phone-hero.png). Finding 3. |
| 2. Honest and consistent | **8/10** | Strong separation of stable, beta and unreleased candidate; synthetic recordings and failed PRD quality are disclosed. Core counts and dollar totals check out. However the linked beta notes call the published beta unreleased, and the beta-versus-candidate first-run comparison obscures behavior already in the beta. [Notes](captures/link-beta-notes-draft.png), [comparison](captures/readme-desktop-whats-new.png). Findings 4–5; claim checks below. |
| 3. Scannable | **7/10** | Contents links, mode groups, concise command rows and disclosures work well. The initial desktop README measured about 24,358 CSS px tall with disclosures at their defaults. Several topics repeat as diagram, “In words,” table and recording. Phone troubleshooting devotes most of a screen to a couple of rows. [Repeated mechanism](captures/readme-desktop-details-0.png), [phone troubleshooting](captures/readme-phone-troubleshooting.png). Findings 7 and 9. |
| 4. Diagrams and visual explanation | **6/10** | All eleven draw, and the pricing decision adds useful branching. Most linear diagrams spend a large frame restating a sentence. The mode picker becomes very small on the phone; the roadmap seat alternatives appear serial rather than branching from the choice. [Mode picker](captures/readme-phone-diagram-4.png), [seats](captures/roadmap-phone-diagram-2.png), [pricing](captures/readme-phone-diagram-5.png). Findings 6–8. |
| 5. Recordings and images | **6/10** | Every inline image loaded; the recordings animate, labels distinguish fixtures and older builds, and captions accurately limit the fail-over and pricing examples. Six full-terminal current clips shrink to roughly 6–7 px source text on the phone. Close-ups restore text size but cut off important context. There is no actual install recording here, and recovery and direct review results lack demonstrations. [Reader](captures/readme-phone-reader-start.png), [price](captures/readme-phone-price-start.png), [server](captures/readme-desktop-tools-start.png). Findings 1–2 and 10. |
| 6. Getting started | **8/10** | The stable route has ordered commands, prerequisites, expected output, key/roster guidance and resume/data-path explanations. The optional isolated beta route ends at `--version`, without a corresponding beta setup/launch command; bare `squad` still selects the stable install. [Stable](captures/readme-desktop-quick-start.png), [beta](captures/readme-desktop-beta-route.png). Finding 11. |
| 7. Roadmap | **8/10** | The overview distinguishes all five horizons, Now has an explicit six-item definition of done, and Next has no dates. The large overview diagram delays the detailed Now section, and “recorded here” for ARM verification lands at the top of a long internal integration log rather than a specific receipt. [Overview](captures/roadmap-desktop-overview.png), [Now](captures/roadmap-desktop-now.png), [Next](captures/roadmap-desktop-next.png). Findings 7–8 and 12. |
| 8. Phone width | **6/10** | The document width stays at 390 px. Overflowing tables have their own horizontal scroll; I scrolled the settings table successfully. Ordinary prose remains readable. Media and the mode picker are the main failures, followed by very tall wrapped table rows and the Mid cost table hiding its dollars until scrolled. [Scroll works](captures/readme-phone-table-scrolled.png), [platforms](captures/readme-phone-platform.png), [costs](captures/readme-phone-measured.png). Findings 1–2, 6 and 9. |
| 9. Delight | **8/10** | The terminal-pixel banner, colored seats, boxing vocabulary and specific “Bring a question” close have personality. “Pain / Potential / Proof” feels more like a pitch template, and repeated emoji, status language and diagrams dilute the energy. The desktop banner is only about 209 × 78 CSS px, making its seat labels ornamental rather than readable. [Opening](captures/readme-desktop-first.png), [dense reference](captures/readme-desktop-whats-new.png). Findings 3 and 7. |

## Findings, most serious first

All capture paths below are relative to this report. These are review findings and checks for a future change; no page or product changes were made.

### 1. Current full-terminal recordings are too small on phones — medium

**Page/sections:** README → The start menu; Read the result; Around the room (sessions, help, themes); Tool server; Command reference.

The responsive crops help five recordings, but these other current recordings remain 1312 px-wide full terminal views served at about 324 CSS px. A 26 px source font becomes about 6.4 CSS px. The reader's convergence table and help text cannot be comfortably read without zooming. The tool-server clip is mostly unused terminal area with very small output. The images load; this is a readability failure, not missing media.

**Captures:** [reader](captures/readme-phone-reader-start.png), [help](captures/readme-phone-help-start.png), [sessions](captures/readme-phone-sessions-start.png), [tool server](captures/readme-phone-tools-start.png), [CLI](captures/readme-phone-cli-middle.png).

**Check a fix:** Open each disclosure at 390 px, without zooming or following the full-file link, and read the feature's key action and resulting output during playback.

### 2. Phone close-ups lose the context that explains the feature — medium

**Page/sections:** README → opening hero, guided chain, pricing, member fail-over.

The crops genuinely load and their important text is larger. However sentences and filenames run out of the right edge. The price recording can show “Likely $0.17; at most $0.25” while the surrounding full-path limit and choices are outside the crop. The chain's revised plan is cut off; the fail-over error is truncated. The captions supply substantial missing context, especially for the capped quote, so this is a limited visual explanation rather than a false caption.

**Captures:** [chain](captures/readme-phone-chain-middle.png), [price](captures/readme-phone-price-start.png), [fail-over](captures/readme-phone-failover-middle.png), [desktop full quote for comparison](captures/readme-desktop-price-middle.png).

**Check a fix:** Watch the narrow source at 390 px and identify the selected action, applicable cost ceiling, replacement model and saved outcome from the recording itself. Check the served source, not the desktop GIF scaled down.

### 3. The opening reaches the phone reader before it explains itself — medium

**Page/section:** README → opening.

On desktop the problem and $0.29 proof are visible, with the installer at the screen's lower edge. The fixture caption and fuller stable-versus-candidate explanation require scrolling. On phone, the floating hero becomes a block above Pain, Potential and Proof. The initial screen is predominantly GitHub chrome, banner, badges and a cropped terminal; a stranger cannot yet tell what to install or why. The banner's tiny seat labels add little useful information at its desktop size.

**Captures:** [desktop first screen](captures/readme-desktop-first.png), [phone first screen](captures/readme-phone-first.png), [phone after scrolling](captures/readme-phone-hero.png).

**Check a fix:** Load the exact blob URL at both requested sizes from the top. Without scrolling, identify the problem, mechanism, real measured result, demo provenance and install route.

### 4. “Beta notes” contradicts the published-release status — medium

**Page/section:** README → What's new → Beta notes destination.

Both subject pages correctly say v0.9.0-beta.1 is published. Following Beta notes opens a page titled “draft release notes,” whose opening says “Unreleased draft for this branch” and that publication is pending. GitHub Releases shows the beta as a published prerelease. A newcomer following the release explanation gets conflicting status.

**Captures:** [link source](captures/readme-desktop-whats-new.png), [destination](captures/link-beta-notes-draft.png), [published release](captures/link-releases.png).

**Check a fix:** Follow Beta notes from the rendered README and compare its opening with the Releases page; all three must agree about publication and prerelease status.

### 5. The first-run comparison overstates what is new relative to the beta — medium

**Page/section:** README → What's new → First run row.

The beta column says `squad setup`, then `squad`; the candidate column presents automatic setup as the difference. Yet the published tag's `crates/squad-cli/src/main.rs:329` already detects a missing/invalid key and opens the wizard on a bare interactive launch. The linked getting-started guide also says the beta can open setup automatically. The earlier “Today (v0.8.0)” comparison is a different comparison and is reasonable; the later beta comparison needs that distinction.

**Capture:** [beta-versus-candidate table](captures/readme-desktop-whats-new.png).

**Check a fix:** Compare a fresh missing-key interactive launch on the published beta tag with the candidate, and ensure the row names the actual difference. Keep explicit setup as a valid recommendation without implying it is the only beta behavior.

### 6. The mode-choice diagram becomes small phone text — medium

**Page/section:** README → Modes → Which mode do I pick?

At 390 px the branching chart shrinks to fit its width, leaving labels much smaller than nearby 16 px prose, roughly 8 px by visual comparison. The supporting “In words” line makes it recoverable, but the picture does not meet the no-zoom legibility bar. Its large frame also includes considerable empty space below the tree.

**Capture:** [phone mode picker](captures/readme-phone-diagram-4.png).

**Check a fix:** At 390 px and normal zoom, read every node and yes/no edge at a glance, including Compare, Compete and Check, without relying on the prose translation.

### 7. Repeated linear diagrams and explanations slow scanning — low

**Pages/sections:** README → setup, guided chain, how it works, tool server, roadmap; ROADMAP → overview and Plans, not promises.

The diagrams render reliably and most labels are legible. Several occupy most of a screen to depict a simple sequence, then repeat it in “In words” prose and a table. The tool-server sequence does not show the shared roster, storage or budget boundaries that its prose discusses. The roadmap repeats its horizon explanation in its opening paragraph, overview table, diagram, prose translation and final disclaimer. This adds scrolling without a corresponding gain in understanding.

**Captures:** [setup](captures/readme-desktop-diagram-1.png), [mechanism plus repeated list](captures/readme-desktop-details-0.png), [server](captures/readme-desktop-diagram-7.png), [roadmap ending](captures/roadmap-desktop-diagram-3.png).

**Check a fix:** Locate setup, a mode, pricing, and Now's completion criteria from the rendered pages. Each retained visual should convey a relationship or decision beyond the immediately adjacent sentence, with no large unexplained gaps.

### 8. Seat alternatives look like a fallback sequence — low

**Page/section:** ROADMAP → Later → How seats will work.

The Answer source diamond has one outgoing path to Local model, followed by dotted “or” arrows to Coding-plan client and OpenRouter. A flowchart reader can interpret this as trying local first, then falling through. The prose instead describes three alternative sources chosen for each seat, with mixed rooms. The picture is less precise than the text.

**Captures:** [desktop](captures/roadmap-desktop-diagram-2.png), [phone](captures/roadmap-phone-diagram-2.png).

**Check a fix:** Ask a reader who has only seen the diagram whether every seat starts with a local model. Their understanding should match the prose's independent three-way choice.

### 9. Tables stay contained but become laborious on phones — low

**Page/sections:** README → Troubleshooting, What's new, Pricing and limits, Platform grid; ROADMAP → overview.

There is no document-level horizontal overflow. The settings and platform tables scroll correctly inside their boxes. However long unbreakable error names leave narrow recovery columns, producing very tall troubleshooting rows. The Mid cost table's longest bar forces a 459 px table into a 324 px content area; the dollars are offscreen, unlike the Cheap table. Comparing Cheap and Mid requires both vertical and horizontal navigation.

**Captures:** [troubleshooting](captures/readme-phone-troubleshooting.png), [Cheap and Mid boundary](captures/readme-phone-measured.png), [settings after horizontal scroll](captures/readme-phone-table-scrolled.png), [roadmap overview](captures/roadmap-phone-overview.png).

**Check a fix:** At 390 px, read an error and its recovery together, and compare both runs' step costs. Confirm horizontal movement remains confined to each table and every column remains reachable.

### 10. Some important journeys have no recording here — low

**Page/sections:** README → Quick start, Troubleshooting/recovery, Tool server.

There are many recordings, but no recording on these pages of the actual stable installer reaching a first saved result. Setup starts after installation and is a candidate fixture. Recovery prose mentions summaries, staged PRDs, editable briefs and checked retries, but the main chain shows the successful path; fail-over covers a different kind of recovery. The server recording shows initialization, discovery and roster output, not a direct review returning findings or a saved report.

There is also no current standalone demonstration here of normal Just chat. Most non-chain mode demonstrations exist only in the clearly labeled older archive; that is different from having no recording at all.

**Captures:** [Quick start](captures/readme-desktop-quick-start.png), [recovery table](captures/readme-desktop-troubleshooting.png), [server output](captures/readme-desktop-tools-start.png), [archive](captures/readme-desktop-details-4.png).

**Check a fix:** A visitor should be able to watch the named journey through its promised output, with the version, fixture/live status, cuts and costs identified.

### 11. The optional beta route stops before trying the beta — low

**Page/section:** README → Quick start → optional beta commands.

The commands install the beta in a separate folder and print its version. They do not show setup or launch using that explicit executable path. Following the earlier bare `squad` commands still invokes stable v0.8.0, because the beta directory is not added to PATH. The isolation is useful, but the next action is missing.

**Captures:** [desktop commands](captures/readme-desktop-beta-route.png), [phone commands](captures/readme-phone-beta-route.png).

**Check a fix:** On a machine with stable already in PATH, follow the optional route literally and verify that the next documented interactive command runs the beta while preserving stable.

### 12. Roadmap evidence links require substantial archaeology — low

**Page/section:** ROADMAP → Next → ARM64 “recorded here”; Now → live receipts.

The ARM link lands at the top of a long coordinator log with source hashes, push holds and many unrelated lanes. The live receipt opens on an older “still fail” summary even though rounds five and five-b later support the README's numeric quote claims. Both links work; the landing points make verification harder than the surrounding confident status text suggests.

**Captures:** [ARM link source](captures/roadmap-desktop-next.png), [receipt landing](captures/link-live-receipt-opening.png).

**Check a fix:** Follow each link and reach the evidence for that specific claim directly, with its tested revision and remaining limits visible. The landing summary should distinguish historical failures from the later result.

## Claim checks

“Supported” denotes code/docs/release evidence within this review's scope. Historical test and live receipts were inspected, not rerun.

| # | Specific claim | Check and result |
|---|---|---|
| 1 | Rust terminal app using Ratatui | **Supported.** Cargo workspace and `crates/squad-tui/Cargo.toml:20` declare Rust/Ratatui. |
| 2 | Model calls use OpenRouter | **Supported for the current product.** Agent/provider implementation and `crates/squad-cli/Cargo.toml` describe OpenRouter; local/client seats are explicitly future work. |
| 3 | Sessions use local SQLite | **Supported.** `crates/squad-store/Cargo.toml:18` uses bundled rusqlite; session allocation/storage code persists rooms locally. |
| 4 | 19 modes | **Supported.** `crates/squad-protocol/src/parser/types.rs:664` registers 19 implemented mode verbs; four additional reserved verbs are explicitly excluded, and `why_it_fails` is an alias. Matches the rendered four groups (4 + 5 + 6 + 4). |
| 5 | Negative Nancy accepts `$why_it_fails` | **Supported.** The same registration macro maps that spelling to `negative_nancy`. |
| 6 | Catalog has 34 models, 11 free, 23 paid | **Supported.** Counted 34 `catalog.json` model keys, 11 with `:free`; remainder 23. This checks the shipped catalog, not today's provider availability. |
| 7 | 4,050 tests passed at `2380d62ae0` | **Receipt-supported.** `docs/reports/v1.0.0-first-run-and-attack-recovery.md:64` records that exact commit, 4,050 passes and 17 ignored entries. Not a claim about a fresh run at this docs head. |
| 8 | Latest published release is v0.9.0-beta.1, a prerelease | **Supported.** Browser Releases page marks it Pre-release, dated 2026-12-03. |
| 9 | Latest stable is v0.8.0 | **Supported.** Releases marks v0.8.0 Latest, dated 2026-12-02. |
| 10 | Untagged installer selects stable | **Supported.** `install.sh:249` resolves GitHub `releases/latest`, with the latest-release API fallback. The rendered release list corroborates the version. Installer not executed here. |
| 11 | 1.0.0 is not released | **Supported.** No 1.0 release in the browser release list; workspace still reports `0.9.0-beta.1`; draft notes and qualification tracker agree. |
| 12 | Rust 1.99.1 for source builds | **Supported.** `rust-toolchain.toml` pins 1.99.1; workspace minimum is 1.99. |
| 13 | Published installers cover macOS arm64 and Linux x64, glibc 2.35+ | **Supported.** Installer platform detection/help and published beta release notes agree; ARM64 Linux/musl are deferred in the roadmap. |
| 14 | Missing commands are checked before downloads; no awk required | **Supported by code.** Installer prerequisite checks precede download work; latest-tag parsing uses shell built-ins. Clean-stock-machine execution not repeated. |
| 15 | `squad modes` works offline | **Supported by code.** `crates/squad-cli/src/args.rs:265` defines the configuration/provider-free inventory; the CLI recording shows its output. |
| 16 | Bare `squad` starts new; `squad -r` resumes newest | **Supported.** `crates/squad-cli/src/args.rs:11` examples and `sessions.rs:308` selection contract agree. |
| 17 | Linux/macOS data paths | **Supported by docs/code contract.** `docs/getting-started.md:50` gives the same defaults and documents overrides; README matches. |
| 18 | Default daily cap $150; confirmation threshold $2 | **Supported.** `crates/squad-protocol/src/constants.rs:162` and :165 define 150.0 and 2.0. The default applies to the room/session ledger, not all use of an OpenRouter account. |
| 19 | Cheap chain cost $0.293141 including $0.064445 setup; hero rounds to $0.29 | **Receipt-supported and arithmetically correct.** Pinned live report round three gives $0.293141. The six README step values sum exactly to $0.293141. The report records a workflow pass and PRD-quality failure, which README discloses. |
| 20 | Mid chain $0.859450 including $0.064547 setup | **Receipt-supported and arithmetically correct.** Pinned report round five-b separates complete MID2 $0.859450 from discarded setup $0.067105 and combined spend $0.926555. The six README rows sum to $0.859450. |
| 21 | Live paid stages show numeric likely/maximum quotes | **Receipt-supported, with qualification retained.** Pinned rounds five/five-b include stage quotes, including Patch and PRD. The top of the linked report is an older summary; finding 12. |
| 22 | Free replacements stay free; paid replacements fit bounds; peer ballots/Tune are exceptions | **Supported.** `crates/squad-core/src/router/failover.rs:27`, :35 and :129–162 enforce those distinctions. |
| 23 | Paid direct reviews require `max_usd`; stdio/authenticated HTTP are available | **Supported.** Five direct review descriptions in `crates/squad-cli/src/mcp/mod.rs:195` onward and the MCP argument definitions agree. The discovery clip lists 13 tools; it does not demonstrate all tools completing. |
| 24 | Candidate recordings still report beta version and use synthetic output/prices | **Supported.** The CLI recording visibly reports `0.9.0-beta.1`; `docs/media/v1.0.0/index.md` identifies build `e97894622`, fixture setup and phone crops. Captions correctly avoid claiming live model quality. |
| 25 | Beta first run requires a separate setup step, as the What's new comparison implies | **Misleading comparison.** The published beta's `main.rs:329–352` already opens setup on bare interactive launch with a missing/invalid key; linked getting-started docs say so. Stable v0.8.0 and beta behavior should not be conflated. Finding 5. |

The roadmap's “ARM64 built/verified” and “plain mode built/in usability testing” are **documented status, not independently reproduced here**. The qualification tracker names the deferred lanes, including ARM64 verification and plain interactive work. Its current branch and external verification results were not rebuilt. The six unchecked Now boxes are release criteria, not claims that those gates have already passed.

## Recordings and diagram coverage

The twelve current recording families were viewed inline at both widths: hero/tournament (21.2 s, close 21.4 s), setup (18.4/18.6 s), chain (36.2/36.4 s), start menu (6.4 s), result reader (12 s), sessions (9 s), help (9 s), themes (12 s), price prompt (14.8/15 s), member fail-over (26/26.2 s), tool server (8 s), command line (10.6 s). Each played for at least a complete loop. The opening and How it works reuse the same tournament family. Phone crops are actual alternate assets, not simulated scaling.

The six beta and nineteen older recordings were each followed from the archive and played at desktop width. Captures `archive-01` through `archive-25` correspond to the following order:

| Capture number | Linked recording | Approximate duration |
|---|---|---:|
| 01 | [v0.9.0/hero.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/v0.9.0/hero.gif) | 29 s viewed |
| 02 | [v0.9.0/start-menu.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/v0.9.0/start-menu.gif) | 12 s viewed |
| 03 | [v0.9.0/chain.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/v0.9.0/chain.gif) | 33 s viewed |
| 04 | [v0.9.0/result-reader.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/v0.9.0/result-reader.gif) | 12 s viewed |
| 05 | [v0.9.0/member-failover.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/v0.9.0/member-failover.gif) | 12 s viewed |
| 06 | [v0.9.0/setup.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/v0.9.0/setup.gif) | 10 s viewed |
| 07 | [tournament.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/tournament.gif) | 19 s viewed |
| 08 | [tournament-peers.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/tournament-peers.gif) | 72 s viewed |
| 09 | [debate.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/debate.gif) | 25 s viewed |
| 10 | [grill.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/grill.gif) | 19 s viewed |
| 11 | [census.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/census.gif) | 23 s viewed |
| 12 | [crosscheck.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/crosscheck.gif) | 18 s viewed |
| 13 | [survey.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/survey.gif) | 19 s viewed |
| 14 | [probe.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/probe.gif) | 24 s viewed |
| 15 | [forge.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/forge.gif) | 24 s viewed |
| 16 | [forecast.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/forecast.gif) | 24 s viewed |
| 17 | [decide.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/decide.gif) | 24 s viewed |
| 18 | [negotiate.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/negotiate.gif) | 24 s viewed |
| 19 | [blow_it_up.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/blow_it_up.gif) | 25 s viewed |
| 20 | [readback.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/readback.gif) | 25 s viewed |
| 21 | [debug.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/debug.gif) | 25 s viewed |
| 22 | [trace.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/trace.gif) | 23 s viewed |
| 23 | [rank.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/rank.gif) | 23 s viewed |
| 24 | [tune.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/tune.gif) | 25 s viewed |
| 25 | [bass_ackwards_prd.gif](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/bass_ackwards_prd.gif) | 24 s viewed |

For every archive entry there is a `captures/archive-NN-start.png` and `captures/archive-NN-middle.png`. Some start captures caught image loading; the later capture and completed playback confirmed the image loaded. Those transient blanks are not reported as broken images.

README diagram captures 1–8 correspond to setup, guided chain, tournament, mode picker, pricing, fail-over, tool server and roadmap. Roadmap diagram captures 1–3 correspond to horizons, seats and plan lifecycle. Both `desktop` and `phone` variants are saved. No zoom controls were used to make a diagram pass.

## Link results

**Failed links: none found among the 115 distinct rendered destinations.** All checked fragment targets exist. The pending `docs/install.md#from-source` link now has a From source target; it is not counted as a failure. [Install destination capture](captures/link-source-resolves.png).

**Surprising or confusing landings:**

- [Beta notes](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/release/notes-v0.9.0-beta.1.md): an unreleased draft for a published beta (finding 4).
- [Live receipts](https://github.com/shoemoney/squad/blob/225c05835/docs/reports/v1.0.0-first-run-live.md): opens on older failures before the later rounds supporting the claim (finding 12).
- [ARM verification / qualification tracker](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/release/INTEGRATION-STATE.md): opens an internal coordination log, not the specific ARM receipt (finding 12).
- [Cost detail](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/costs.md): begins with historical November measurements, rather than the new Cheap/Mid figures. It is labeled historical internally; not a broken link.
- [OpenRouter keys](https://openrouter.ai/keys): redirects to sign-in for this signed-out visitor. Expected, not a failure.

Beyond media and article fragments, the following distinct destinations were followed successfully. Badge image destinations loaded as SVG documents; GitHub-generated image/permalink links were included in the 115 count.

- [docs/media/banner.svg](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/banner.svg)
- [LICENSE](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/LICENSE)
- [docs/reports/v1.0.0-first-run-and-attack-recovery.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/reports/v1.0.0-first-run-and-attack-recovery.md)
- [docs/install.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/install.md)
- [OpenRouter keys](https://openrouter.ai/keys)
- [docs/getting-started.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/getting-started.md)
- [docs/install-proof/README.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/install-proof/README.md)
- [docs/modes/README.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/modes/README.md)
- [docs/demo.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/demo.md)
- [THEMES.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/THEMES.md)
- [Pinned live acceptance report](https://github.com/shoemoney/squad/blob/225c05835/docs/reports/v1.0.0-first-run-live.md)
- [docs/costs.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/costs.md)
- [docs/pricing-and-limits.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/pricing-and-limits.md)
- [docs/troubleshooting.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/troubleshooting.md)
- [docs/mcp.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/mcp.md)
- [docs/mcp-clients.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/mcp-clients.md)
- [docs/mcp-fixture-examples.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/mcp-fixture-examples.md)
- [docs/install-proof/refresh-branch-offline.txt](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/install-proof/refresh-branch-offline.txt)
- [ROADMAP.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/ROADMAP.md)
- [docs/terminal-support.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/terminal-support.md)
- [docs/accessibility-and-scripting.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/accessibility-and-scripting.md)
- [CHANGELOG.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/CHANGELOG.md)
- [docs/release/notes-v0.9.0-beta.1.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/release/notes-v0.9.0-beta.1.md)
- [docs/release/notes-v1.0.0.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/release/notes-v1.0.0.md)
- [docs/review-kit/v2/README.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/review-kit/v2/README.md)
- [docs/reports/v0.9.0-beta.1/report.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/reports/v0.9.0-beta.1/report.md)
- [docs/reports/m6-ops-security.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/reports/m6-ops-security.md)
- [docs/media/v1.0.0/index.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/v1.0.0/index.md)
- [NOTICE](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/NOTICE)
- [GitHub Issues](https://github.com/shoemoney/squad/issues)
- [GitHub Releases](https://github.com/shoemoney/squad/releases)
- [docs/media/divider.svg](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/media/divider.svg)
- [README.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/README.md)
- [docs/release/INTEGRATION-STATE.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/release/INTEGRATION-STATE.md)
- [docs/plans/after-v1-todo.md](https://github.com/shoemoney/squad/blob/docs/v1.0.0-final-readme/docs/plans/after-v1-todo.md)

## Delivery check

The report and 188 PNG captures are confined to `docs/reports/docs-render-review-c/`. Every PNG decodes. The subject README, roadmap and all other project files remain unchanged. This review verifies rendered inspection, link traversal and the listed claim checks; it does not certify the release or the product's live model performance.

