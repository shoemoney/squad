# Rendered landing-page review — round 2

Verdict: usable onboarding and clear scope; phone-size proof still needs a presentation pass.

Reviewed 2026-12-03 after `READY-round-2`, submission `a0409b4e2ab62813a8ed34df2bd8d104be844950`. Assessment is from fresh rendered GitHub pages and Chrome captures, not Markdown source. No README or docs content was edited.

| Category | /10 | Assessment |
| --- | ---: | --- |
| First-screen clarity | 8 | Desktop shows pain, potential, sourced number, product definition and install command. Phone requires a scroll; little of the recording appears on desktop's first viewport. |
| Proof | 7 | Working synthetic demonstrations with explicit outcomes/provenance; supplied $1.15 measurement is clearly limited to a cost example. Phone recording text is tiny. |
| Visual finish | 8 | Distinctive banner, consistent headings, useful tables and clear vertical diagrams. A small phone diagram overlap remains. |
| Accuracy and honesty | 9 | Beta versus stable behavior, synthetic recordings, variable costs and unverified platforms are explicit. No material contradiction found in the reviewed pages. |
| Install | 9 | Exact installer succeeds, version check works and explicit setup opens key entry. Authenticated steps were outside this check. |

## Ranked findings

1. **Medium — Phone recordings require opening another page to read the actual evidence.** Screenshots: [hero](round-2/390-light-01.jpg), [guided start](round-2/390-dark-05.jpg), [saved result](round-2/390-dark-07.jpg), [setup](round-2/390-light-10.jpg). Every recording loads and plays, and the captions explain its outcome honestly. However, the 1312-pixel-wide recordings render at only **324 CSS pixels** on the phone. Important terminal callouts and result text are not legible at that displayed size. The full-size links help, but the inline visual is still not useful proof for the one-minute visitor. **Suggested change:** use genuinely tighter crops with large text for the hero/champion, saved PRD and setup states; aim for readable labels at 324 pixels wide. A compact annotated still alongside a clearly linked full recording is also suitable. Keep the synthetic-fixture disclosure in nearby page text.

2. **Medium — The complete opening proposition and install action do not fit the phone's first viewport.** Screenshots: [phone opening](round-2/390-light-00.jpg), [following section](round-2/390-light-01.jpg), [desktop opening](round-2/1280-light-00.jpg). At 390×900 the screen ends in the proof paragraph, before the product definition or command. At 1280×900 those are visible, but only the top label of the hero recording is visible. Only banner and badges precede the three beats, satisfying the requested ordering. **Suggested change:** shorten the potential sentence and reduce the opening banner/badge stack so the phone visitor can reach the product definition and install command immediately. Test against GitHub's actual file view, whose controls consume about 400 pixels on phone. Preserve readable body text rather than shrinking the whole introduction.

3. **Low — GitHub's roadmap controls overlap the last phone node.** Screenshots: [light roadmap](round-2/390-light-14.jpg), [dark roadmap](round-2/390-dark-14.jpg). All three diagrams render without errors; the mind map and main vertical workflow have readable labels. The roadmap's “Stable release” node sits under the left pan button at the lower-right edge, clipping the end of the label in dark mode. **Suggested change:** allow more bottom/right clearance in that diagram, shorten the final label, or use the already-readable roadmap table alone. This is a visual polish issue, not an unclear release state.

## Verification

- Used installed **Google Chrome via Playwright**, fresh browser contexts, CSS widths **1280 and 390**, height **900**, both GitHub **light and dark** themes. Looked at all four full-page screenshots and all overlapping section screenshots. Evidence JPEGs are downscaled to 1040/351 pixels wide for the repository; judgments used original dimensions. Offscreen Mermaid iframes appear blank in full-page Chrome captures; scrolled captures show the actual diagrams and are authoritative for their status.
- Banner, five badges and six GIFs all loaded with nonzero natural dimensions. Captures show changing GIF states. Desktop callouts are readable in both themes. All six captions name synthetic offline fixtures and offer full-size recordings.
- GET-checked **47 unique URL targets**, including visible media and the installer URL. **46 reached 200**, initially or on retry. `docs/reports/v0.9.0-beta.1/report.md` returned **429** on both attempts: rate-limited and unresolved, not established broken. No 404 or 5xx observed. [Status log](round-2/url-status.json).
- The contents targets exist in the rendered page; clicking “Why Squad” navigates to its expected hash. The full 19-mode table is collapsed by default with a descriptive label, leaving three useful entry points visible. Mechanism/recovery details are collapsible. [Anchor and disclosure check](round-2/anchor-check.json).
- No desktop table/code overflow. On phone the pricing and platform tables fit; the recovery table exceeds its frame by only two pixels, without a material lost instruction. The installer and PATH lines scroll horizontally (712 versus 280 pixels, and 327 versus 280); copy buttons remain visible. They do not make the page itself overflow.
- Headings consistently use icon plus sentence case. Roadmap contains exactly **one** work item marked “In progress”. Its table clearly separates done, validation and planned stable release.
- Loaded and visually inspected three linked rendered pages: [install](round-2/install-full.jpg), [first run](round-2/getting-started-full.jpg), [live cost source](round-2/live-run-costs-full.jpg). The stable/beta distinction agrees across them. The cost page explicitly states that $1.15 is a supplied measurement without a published receipt or representative live result, and supports cost only. Treating this as a cost example is honest; it is not an effectiveness benchmark.

## Fresh-HOME install

Ran the exact command displayed above the hero:

```sh
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

Temporary HOME: `/var/folders/l0/0t54f2kj3p3gv1710klgvhym0000gn/T/squad-review-home-l2r7x48b`. Environment was cleared of credentials/settings. Installer exited **0**, verified its checksum and installed `squad 0.8.0`. After the documented PATH export, the first command `squad --version` printed `squad 0.8.0` and exited **0**. The next command, `squad setup`, opened **“Squad setup · 1 of 3 · Your OpenRouter key”** in a 120×36 PTY, with the key URL, masked field and private macOS config path. Esc exited **0** and confirmed nothing was saved. [Installer transcript](round-2/install.txt), [first-run result](round-2/first-run-result.txt), [PTY transcript](round-2/first-run.ansi.txt).

The instructions are followable to credential entry without prior knowledge. No key was supplied, so model selection and live provider work are not verified by this check. Real Homebrew, the Terminal app and running services were untouched.

## Comparison

Compared against the rendered READMEs of [junegunn/fzf](https://github.com/junegunn/fzf/blob/master/README.md) and [sharkdp/bat](https://github.com/sharkdp/bat/blob/master/README.md). Squad has distinctive visual branding and a clear pain/potential explanation. Like `bat`, it gives a short product definition and navigable feature/reference material; like `fzf`, it demonstrates a terminal workflow with animation. Its explicit beta and evidence limitations are strong. Desktop looks considered and coherent; the phone-size recordings keep the visual proof from feeling equally finished.
