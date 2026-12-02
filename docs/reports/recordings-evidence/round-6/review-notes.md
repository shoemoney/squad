## Evidence and editing

[All 11 reviewer responses](reviewer-response.md). [Product issues](product-bugs.md). Each full-size frame, phone render and strip comes from the tape’s own named steps; timeline.json records source anchors, crop rectangles, raw intervals and output intervals. The original full-size captures are retained. All model responses are loopback fixtures and every frame carries the offline-fixture/version caption.

Spotlight cards are opaque throughout the 0.4 s eases; the real terminal context stays visible at 30% brightness with a light blur. Short excerpts have natural heights, without empty card padding. The guided setup comparisons combine whole raster panels from distinct, explicitly named source steps; no text is generated, retyped or reflowed in the editor. The question excerpt is the exact submitted question as rendered in the real result title. No playback speed changes or freeze frames: each output excerpt advances through consecutive raw frames at 10 fps. Omitted navigation and excess holds are CUT-labelled; intervals overlapping model waits are TIME CUT-labelled.

Guided-start and chain use 81 columns × 25 rows, 1320 × 1120 source frames and more line spacing. Other takes retain the established roughly 80-column grid and 1320 × 900 source frames. This gives complete source glyphs a clear bottom margin. Source crop checking measures actual high-contrast glyph pixels against flat terminal backgrounds; published cards and phone renders also receive OCR margin checks. Two-character right margins and two-pixel source bottom margins remain enforced. Uniform terminal rules/cursors are distinguished from text; masked fields receive the same geometric symbol check. Tests cover complete short text, selected/light backgrounds and clipped right/bottom glyphs. No clip has a crop exemption.

Each timeline names its payoff. Hero uses champion/next steps; guided-start uses the named champion/plan; chain uses the saved PRD title/Overview; themes uses the light preview; expert uses the shortcut strip; first-run uses contrasting answers; failure uses the clear rejection cause and labelled repair instruction, followed by replacement and repaired roster; MCP uses its two findings and saved filename. All begin at full card size before 60% of the actual clip length. The kept light room is held 2.5 s after its picker closes.

## Phone-width inspection

| Clip | Key lines checked at 420 px |
|---|---|
| hero | Contrasting queue lines, scores, ELIMINATED, champion, Blow it up and Write the PRD |
| guided-start | Build a plan, tournament, exact question, participants, Champion: claude and plan excerpt |
| chain | Double commit, Fence writes with a lease token, attributed fixed risk, PRD title, Overview and Definition of done criterion |
| themes | All three palette names and the kept light room |
| expert | Complete shortcut strip, attack cause and expanded guided Patch action |
| first-run | Free scan: $0.00, working free model and contrasting storage answers |
| failure | Rejection/repair instruction, masked paste with prior-key explanation and working free model |
| mcp | rounds=2 command, stage progress, both findings, model agreement and saved filename |

Exact inspected image hashes are recorded in [visual-review.json](visual-review.json). The fresh onboarding profile does not prove historical proven-model ordering. All eight requested stories were recorded; no live or paid behavior is claimed.

## Final checks

The complete one-command run exited 0; see [pipeline.log](pipeline.log) and [pipeline-exit.json](pipeline-exit.json). All 74 contact/strip/phone images were opened and reviewed, with final hashes in visual-review.json. All 27 cards pass the word/hold gate, all 106 image checks pass the crop gate, and all eight credential scans report zero matches. Every published media triple matches the evidence copy. The dedicated release target was removed with cargo clean; see [cleanup.json](cleanup.json). README.md was left unchanged by this recording pass.
