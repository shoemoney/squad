# README design review — round 1

Reviewed 2026-12-02. **Overall: 6.0/10.** The page is lively, the diagrams render, and the contents links work. It needs a stronger first screen and a readable mobile architecture showpiece before it meets the brief.

Subject: [rendered README on docs/v0.8.0-readme-flare](https://github.com/shoemoney/squad/blob/docs/v0.8.0-readme-flare/README.md), commit `6df10506dfa6392b1b302b0f955c9909d7f58b61`. This is a review of that rendered revision, not later changes to the branch.

## Method and coverage

- Used real, headed Google Chrome on this machine's `DISPLAY=:1`, launched through cua-driver in a throwaway profile. Desktop screenshots include native-window captures with ImageMagick `import`; phone screenshots capture the same Chrome page through CDP at exactly 420 × 820 CSS pixels. This was GitHub's renderer, not a local Markdown preview.
- Scrolled the entire page from the banner through Licence and the footer at both widths. The desktop pass used an approximately 1400-pixel window (1356-pixel content viewport), followed by focused checks at a 1400-pixel content viewport. The phone pass used 420 pixels. Retained 82 overlapping desktop scroll captures and 130 phone captures; reviewed their contact sheets and inspected relevant screenshots at full size.
- Expanded nine sections: recording provenance; Why a squad; inspect/pin/uninstall; other installation methods; Debate in full; Tournament in full; Room manual; full measurement table; and the environment-variable table. Confirmed the sections opened and inspected their content. Expanded the recording provenance at phone width too.
- Followed all 24 links in the authored “Where to go” table at **each** width. After GitHub's scrolling settled, all 48 checks landed on visible headings, with no heading inside a closed details element. The machine-readable records are `toc-results.json` and `phone-toc-results.json` in the evidence directory.
- Followed the cost-source link to the rendered `docs/costs.md`. Its per-mode summary reports two completed judged ten-round debates with a $2.812 mean, supporting the README's rounded $2.81 historical figure.
- Built nothing and did not edit `README.md`. Closed the review browser session afterward.

All evidence is on this machine in `/var/tmp/readme-review-r1/`. Screenshot names below identify the exact evidence; the files are outside the repository and are not bundled into this report's commit.

## Scores

| Criterion | Score | Evidence |
| --- | ---: | --- |
| 1. First screen | **4/10** | The desktop first screen contains the banner, eleven badges, a slogan and part of the beta notice; it does not show the install command or a plain definition of the terminal app. The phone first screen is almost entirely branding and badges, while the useful Pain/Potential/Proof table and installation line require further scrolling. The three beats exist and explain the idea once reached, but the ten-second entrance test fails. |
| 2. Architecture | **5/10** | Architecture is the next major section after the complete four-step Quick start, rather than directly after the quick installation line. All four architecture diagrams render, and the crate table plus commit/reserve/notify explanations communicate useful system boundaries. The desktop big-picture diagram spans several screens; on the phone, its labels and especially the contest sequence are too small to read comfortably at the default scale. |
| 3. Flare with taste | **7/10** | Emoji headings, mode markers, the animated terminal banner and the tournament-to-PRD chain make the page recognisable and help separate topics. Most icons accompany words, so the reader does not have to decode emoji alone; the opening badge stack is the main excess, displacing more useful introductory information. Nothing material beyond that opening hierarchy issue needs removal from the visual vocabulary. |
| 4. Scannability | **6/10** | The job-to-mode table, consistent mode headings and working 24-link contents table give a reader useful entry points; the tested folds retain visible headings and expose optional detail. However, the phone contents table hides its lookup column, the architecture section is exceptionally tall, and long unfolded passages remain in Tournament and Guided setup. Finding a mode is considerably easier than finding one setup key or recovery rule within those passages. |
| 5. Rendering quality | **7/10** | No broken image, raw HTML or unrendered Mermaid was observed during either complete scroll, and all 48 tested contents-link destinations remained visible. Horizontal scrolling is contained within wide tables and code blocks, rather than causing the whole phone page to overflow; several sections explicitly explain this. The material defects are mobile diagram scaling and blank diagram space, plus horizontal scrolling in primary navigation, rather than missing content. |
| 6. Honesty | **7/10** | Version and recording caveats are unusually specific: the opening clip's expanded note names v0.5.0, its date and commit, the offline provider and synthetic answers; later captions distinguish older recordings and time cuts. The $2.81 figure has a working source with a matching historical measurement, and installation text warns that stable releases can lag this development README. The main weakness is presentation: the visible “Proof” row puts a real-binary clip beside a live-cost claim while the fact that the clip uses synthetic answers is initially folded away. |

**Mean: (4 + 5 + 7 + 6 + 7 + 7) / 6 = 6.0/10.**

## Findings — most serious first

### 1. Hurts — the first screen spends its attention budget before explaining the product

**Screenshots:** [desktop-first.png](/var/tmp/readme-review-r1/desktop-first.png), [phone-scroll-000.png](/var/tmp/readme-review-r1/phone-scroll-000.png), [phone-scroll-001.png](/var/tmp/readme-review-r1/phone-scroll-001.png).

**Where:** Banner through the beta notice, before TL;DR.

**What is wrong:** The logo is attractive, but the banner, badge stack and long notice precede the plain product explanation and installation action. On the phone, even the slogan is only arriving at the bottom of the first viewport. A stranger sees that this is a colourful AI project before learning the concrete job it does or how to try it.

**Change:** Put one plain sentence immediately below a smaller banner: several AI models debate and attack plans in a terminal, then turn the result into a PRD. Follow immediately with the three short beats and the one-line install; place the clip after the install. Keep the beta, platform and spending information in a compact visible summary, with its existing full text retained in a disclosure; move secondary badges below the primary introduction.

### 2. Hurts — the architecture showpiece is unreadable at its default phone scale

**Screenshots:** [phone-architecture-start.png](/var/tmp/readme-review-r1/phone-architecture-start.png), [phone-contest-flow.png](/var/tmp/readme-review-r1/phone-contest-flow.png), [desktop-scroll-009.png](/var/tmp/readme-review-r1/desktop-scroll-009.png).

**Where:** Architecture → The big picture and The life of a contest.

**What is wrong:** The phone big picture squeezes multi-line node labels into very small type. The contest sequence's participants and arrow annotations are smaller still, while a large empty region remains beneath the scaled diagram. On desktop the big picture is readable in pieces, but its 2118-pixel iframe cannot be grasped as one overview; on phone the iframe retains that height despite the smaller drawing.

**Why it matters:** This is the section the brief specifically asks to make a showpiece. A diagram that requires zooming or remembering screens of disconnected fragments cannot provide an immediate mental model.

**Change:** Lead with a compact diagram containing five or six short-labelled system boundaries. Keep the detailed crate graph and contest sequence in clearly labelled folds, preserve the existing explanatory tables, and provide a prominent full-size diagram link. Use a compact sequence or separate short phases for the mobile-readable view; remove the surplus vertical allocation so the next explanation follows the drawing.

### 3. Hurts — the visible proof statement omits the clip's most important qualification

**Screenshots:** [desktop-tldr.png](/var/tmp/readme-review-r1/desktop-tldr.png), [phone-tldr.png](/var/tmp/readme-review-r1/phone-tldr.png), [expanded-0.png](/var/tmp/readme-review-r1/expanded-0.png), [phone-proof-provenance.png](/var/tmp/readme-review-r1/phone-proof-provenance.png).

**Where:** TL;DR → Proof and “About this recording”.

**What is wrong:** “Real v0.5.0 binary” and “run end to end” are accurate descriptions of the application workflow, but the visible row does not say that the responses and verdict come from an offline fixture. The adjacent live $2.81 number can suggest that the clip demonstrates that measured live debate. Opening the disclosure resolves the ambiguity completely, so this is a disclosure-placement problem, not evidence that the number or recording was fabricated.

**Change:** Add a visible caption before the clip: “v0.5.0 workflow recording, 2026-11-29; offline fixture with synthetic responses.” Explicitly label the $2.81 result as a separate historical live measurement, ideally with its two-run sample size. Keep the detailed provenance and transcript folded. A separately labelled live clip could strengthen the proof later without discarding this useful workflow recording.

### 4. Hurts — phone navigation hides the lookup routes

**Screenshots:** [phone-contents.png](/var/tmp/readme-review-r1/phone-contents.png), [phone-scroll-004.png](/var/tmp/readme-review-r1/phone-scroll-004.png).

**Where:** Where to go.

**What is wrong:** The four-column contents table has approximately 452 pixels of content inside a 339-pixel table viewport. Most of “Look up”, including Reference manual and Troubleshooting, is offscreen until the reader scrolls horizontally. The sideways-scroll explanation appears in the following section, after this navigation table.

**Why it matters:** On a document this long, recovery and reference links must be easy to discover. These links work when activated, but a phone reader has to discover a second scrolling direction to find them.

**Change:** Use a two-column Topic / Links table with four grouped rows, or four compact labelled lists. Keep every existing destination and verify each at 420 pixels. Reserve horizontally scrolling tables for actual reference data.

### 5. Hurts — Architecture follows a full onboarding chapter, not the quick install

**Screenshots:** [desktop-scroll-004.png](/var/tmp/readme-review-r1/desktop-scroll-004.png), [desktop-scroll-005.png](/var/tmp/readme-review-r1/desktop-scroll-005.png), [desktop-scroll-006.png](/var/tmp/readme-review-r1/desktop-scroll-006.png), [desktop-scroll-008.png](/var/tmp/readme-review-r1/desktop-scroll-008.png).

**Where:** Quick start → Install → key setup → doctor → first commands → Architecture.

**What is wrong:** Architecture is correctly adjacent to Quick start at the major-section level, but the quick install and the architecture are separated by platform key scripts, an existing-key replacement script, doctor guidance and first commands. The initial desktop layout places Architecture around document y=6352, well after both the TL;DR installer and the Install subsection. That weakens the requested early showpiece placement.

**Change:** Make the opening install block the quick install, put the compact Architecture section directly after it, then present “Finish setup” with key, doctor and first-message instructions. Retain every platform block and alternative installation method under the appropriate visible heading or disclosure.

### 6. Hurts — optional mechanics still form long unfolded prose walls

**Screenshots:** [desktop-guided-prose.png](/var/tmp/readme-review-r1/desktop-guided-prose.png), [phone-guided-prose.png](/var/tmp/readme-review-r1/phone-guided-prose.png), [phone-scroll-043.png](/var/tmp/readme-review-r1/phone-scroll-043.png), [phone-scroll-044.png](/var/tmp/readme-review-r1/phone-scroll-044.png), [phone-scroll-045.png](/var/tmp/readme-review-r1/phone-scroll-045.png).

**Where:** Guided setup and model selection; Tournament's mechanics before “Tournament in full”.

**What is wrong:** Guided setup packs selection keys, free/paid states, pricing, judge requirements, failure handling and reopening behaviour into one long paragraph. Tournament leaves lengthy timeout, budget, accepted-plan and override explanations outside its existing full-detail fold. The information is useful, but a phone reader encounters several screens of prose to locate one action.

**Change:** Add a short Action / Key / Result table for setup, followed by a Status / Next action table for failures. Keep the normal Tournament path visible and put its scheduling, reservation and override mechanics inside the existing full-detail section or a dedicated fold. Preserve all facts and wording that carries a constraint; restructure instead of deleting.

## What worked and should remain

The three-beat introduction is a useful structure once reached. Mode-by-job navigation, visible headings outside disclosures, detailed recording captions, sourced historical costs, explicit stable/development version guidance and the word-labelled emoji headings all improve the document. Keep the working anchor structure: all 24 authored contents destinations passed at both tested widths.

## Could not judge

- Whether all runtime and architecture claims match current v0.8.0 code. This was a rendered-page design review; no product build, provider call, installation or runtime test was performed.
- Whether the redesign preserved every fact from an earlier README. This would require a separate baseline comparison; no completeness claim is made here.
- The underlying cost ledgers or provider receipts. The rendered source supports the rounded number, but its measurement was not independently rerun.
- Every GIF's complete loop, all 55 disclosure elements, every external link, or every combination of nested expanded sections. The complete default page was scrolled at both widths; nine selected disclosures were expanded and the 24 authored contents links were tested at each width.
- Physical-phone behaviour, screen readers, dark mode and browsers other than desktop Chrome. The narrow check reproduces a 420-pixel CSS viewport, not a physical touch device.

Next action: address the six findings, preserve the factual content, and repeat this two-width rendered review. Verification for this report: complete desktop and phone scrolls; nine disclosure checks; 48/48 visible contents-link landings; matching rendered cost source; no README edit or build.

verified
