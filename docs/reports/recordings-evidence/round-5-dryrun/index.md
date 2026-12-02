# Round 5-dryrun · opaque spotlights

All clips: Squad v0.8.0, offline fixture, 2026-12-02. [Build](build.json). No real key or paid calls.

| Clip | GIF bytes | MP4 bytes | Seconds | FPS | Evidence |
|---|---:|---:|---:|---:|---|
| [hero](media/hero.gif) | 5,798,474 | 2,378,646 | 20.3 | 10 | [contact](hero/contact.png), [measure](hero/measure.json), [timeline](hero/timeline.json), [scan](hero/credential-scan.json) |
| [guided-start](media/guided-start.gif) | 6,543,947 | 2,664,562 | 26.0 | 10 | [contact](guided-start/contact.png), [measure](guided-start/measure.json), [timeline](guided-start/timeline.json), [scan](guided-start/credential-scan.json) |
| [chain](media/chain.gif) | 6,841,141 | 2,976,017 | 22.1 | 10 | [contact](chain/contact.png), [measure](chain/measure.json), [timeline](chain/timeline.json), [scan](chain/credential-scan.json) |
| [themes](media/themes.gif) | 1,642,349 | 686,095 | 15.1 | 10 | [contact](themes/contact.png), [measure](themes/measure.json), [timeline](themes/timeline.json), [scan](themes/credential-scan.json) |
| [expert](media/expert.gif) | 2,714,574 | 1,290,269 | 11.7 | 10 | [contact](expert/contact.png), [measure](expert/measure.json), [timeline](expert/timeline.json), [scan](expert/credential-scan.json) |
| [first-run](media/first-run.gif) | 4,991,501 | 1,931,082 | 18.2 | 10 | [contact](first-run/contact.png), [measure](first-run/measure.json), [timeline](first-run/timeline.json), [scan](first-run/credential-scan.json) |
| [failure](media/failure.gif) | 2,446,793 | 996,044 | 10.9 | 10 | [contact](failure/contact.png), [measure](failure/measure.json), [timeline](failure/timeline.json), [scan](failure/credential-scan.json) |
| [mcp](media/mcp.gif) | 2,838,757 | 1,097,023 | 16.6 | 10 | [contact](mcp/contact.png), [measure](mcp/measure.json), [timeline](mcp/timeline.json), [scan](mcp/credential-scan.json) |

Opaque cards over live dimmed/blurred context; 0.4 s ease; unscaled fixture/version caption. Theme-name insets preserve whole-room brightness. Every cut is labelled, with no speed changes. [Crop gate](checks/crop-check.json), [hold gate](checks/hold-check.json). Visual review is mandatory.

## Visual review and phone checks

Dry run only, not for review or README publication. [All 68 inspected image hashes](visual-review.json): eight contacts, 23 every-frame strips and 37 phone renders. Cards stay opaque; context remains visible. Contact inspection caught and corrected unsettled PRD scrolling, an overfull MCP progress card, a suppressed b badge, and colliding hero caption labels. The [resolved edit finding](checks/layout-findings.json) preserves the PRD before frame.

| Clip | Readable at 420 px |
|---|---|
| hero | Contrasting entry lines, scores, ELIMINATED, champion and Now what? |
| guided-start | Build a plan, Tournament, typed question, member names and the finished plan |
| chain | Stale-worker finding, lease-token fix, PRD title, Overview and Definition of done |
| themes | The three palette names; whole-room colours stay bright |
| expert | Complete shortcut letters, the attack cause and Ctrl+G badges |
| first-run | Free scan: $0.00, FREE/ready rows, both contrasting answers |
| failure | Rejection cause, labelled options and repaired FREE/ready roster |
| mcp | rounds: 2, progress stages, both findings and saved report filename |

[Response to all 18 review findings](reviewer-response.md). [Product issues still visible in this rehearsal](product-bugs.md): literal Markdown, missing attacker provenance, theme picker overlapping a status hint, and stale rejection wording while editing. These are not framed away. The final build must verify the fixes in actual frames.

[Ancestry checks](checks/candidate-ancestry.json) confirmed polish-g, chain-c and chain-d integrated at fba392fe before the final build; no timeout fallback is needed. This rehearsal retains its earlier binary and candidate hashes in build.json.

The one-command resume completed with exit 0: [pipeline log](pipeline.log). Crop gate: 123 images, zero failures; hold gate: 26 cards, zero failures; [credential matches: zero](checks/credential-scan.json). [Gate boundary tests](checks/hold-gate-self-test.json). All edited MP4s and GIF sampling use 10 fps.
