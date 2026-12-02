# Squad UX review — round 5 of 7

This round reviews the v0.6.0 candidate, commit `a71341157e03e607f5e414b2144ac48af3bfea3a`, dated 2026-11-30. Four reviewers each covered two categories: discoverability and help accuracy; error recovery and feedback; visual polish and consistency; onboarding and power-user use. Each reviewer's source report is linked from the findings and sections below: [find](round-5-find.md), [recover](round-5-recover.md), [look](round-5-look.md), [journey](round-5-journey.md).

## Scores

Round 4 scores are from the round 4 report. Round 5 scores are exactly as each reviewer gave them; none were adjusted or averaged.

| Category | Round 4 | Round 5 |
|---|---:|---:|
| Discoverability | 8 | 9 |
| Help accuracy | 8 | 8 |
| Error recovery | 8 | 8 |
| Feedback | 8 | 8 |
| Consistency | 8 | 8 |
| Visual polish | 7 | 7 |
| Onboarding | 8 | 8 |
| Power-user | 7 | 8 |

**Overall for round 5: 8/10.** This is the rounded mean of the eight round 5 category scores (64 / 8 = 8.0), stated as that calculation and not as a separate judgment. The lowest category is **Visual polish, at 7/10**.

## Findings

Ordered by severity as each reviewer marked it: the one finding marked a wall comes first, then findings marked "confuses", then "cosmetic". Within each group, the order follows the source reports. Severity wording is as the reviewer wrote it. Totals: 1 wall, 9 confuses, 3 cosmetic (13 findings).

1. **Full disk loses the cause and actionable recovery — confuses; diagnostic wall.** On a full disk the failure says only "Storage operation failed", and the contextual help repeats the same generic instruction, so the cause and repair are not named. Freeing space let the submission and restart succeed. ([section](round-5-recover.md#1-full-disk-loses-the-cause-and-actionable-recovery--confuses-diagnostic-wall))
2. **Commands promises an export-scope list that is absent — confuses; not a wall.** The Commands topic says `/export <scope>` is described "see scopes below", but the topic lists no scopes. ([section](round-5-find.md#1-commands-promises-an-export-scope-list-that-is-absent--confuses-not-a-wall))
3. **Help describes a participant-pick pause as progressing work — confuses; not a wall.** Help shown while a participant pick is required says "Work is progressing" rather than waiting for the user's choices. ([section](round-5-find.md#2-help-describes-a-participant-pick-pause-as-progressing-work--confuses-not-a-wall))
4. **Accounting advice sends the user to the wrong panel — confuses; no wall.** The notice says to open F8 for budget details, but F8 opens a per-member details panel that does not explain the held reserve or unknown calls. ([section](round-5-recover.md#2-accounting-advice-sends-the-user-to-the-wrong-panel--confuses-no-wall))
5. **Interrupted networking has activity feedback but no wait horizon — confuses; no wall.** During an interruption the screen shows phase activity but no elapsed time, request deadline, or point at which waiting becomes a retriable failure. ([section](round-5-recover.md#3-interrupted-networking-has-activity-feedback-but-no-wait-horizon--confuses-no-wall))
6. **Screen-reader navigation exposes a two-column picture as one text stream — confuses; accessibility barrier. No unrecoverable wall demonstrated.** Under Orca, the palette and help are exposed as one terminal text object, not as separate roster, transcript, composer or selected-option regions. ([section](round-5-look.md#1-screen-reader-navigation-exposes-a-two-column-picture-as-one-text-stream))
7. **ANSI-16 blue member labels are noticeably weaker than surrounding text — confuses for low vision; otherwise cosmetic. No wall.** With the stock ANSI-16 palette on a dark background, the blue member label measures 3.90:1 in a local pixel sample, harder to read than neutral names. ([section](round-5-look.md#2-ansi-16-blue-member-labels-are-noticeably-weaker-than-surrounding-text))
8. **README install path delivers a different release — confuses; no wall.** The README's one-line installer succeeded but installed v0.5.0, while the candidate README advertises v0.6.0 as released. The reviewer notes this is evidence about the public installer at review time. ([section](round-5-journey.md#1-readme-install-path-delivers-a-different-release--confuses-no-wall))
9. **Palette advertises a mouse-only action as runnable — confuses; no wall.** A palette entry found by searching "session" is labelled as running "Left click", and its detail says "Mouse only", but pressing Enter leaves the palette unchanged without explanation. ([section](round-5-journey.md#2-palette-advertises-a-mouse-only-action-as-runnable--confuses-no-wall))
10. **Session navigation requires leaving the room — confuses / repeated key cost; no wall.** Sessions can be listed from the shell, but the palette offers no session action, so changing rooms means quitting and resuming by ID. ([section](round-5-journey.md#3-session-navigation-requires-leaving-the-room--confuses--repeated-key-cost-no-wall))
11. **Commands mixes prose into the `/help` syntax — cosmetic; not a wall.** The command reference prints `/help Open context help [topic]` under the syntax heading, with the description inside the syntax line. ([section](round-5-find.md#3-commands-mixes-prose-into-the-help-syntax--cosmetic-not-a-wall))
12. **Palette uses duplicate and mismatched names for the same destinations — cosmetic. No wall.** Ctrl+P lists `Help` and `help` separately for F1 and `?`, and calls F12 `Debug` while the destination says `Diagnostics`. ([section](round-5-look.md#3-palette-uses-duplicate-and-mismatched-names-for-the-same-destinations))
13. **Overlay closing instructions do not teach their shared behavior consistently — cosmetic. No wall.** Models shows `F8 Close`, Diagnostics `Esc Close`, and Help `Esc / ? / F1 close`; `q` closes Models and Diagnostics but is not advertised. ([section](round-5-look.md#4-overlay-closing-instructions-do-not-teach-their-shared-behavior-consistently))

## What could not be assessed

Merged from the four reports. Each bullet links to the report that raised it.

- **Physical and native key delivery.** Keys were driven through tmux injection into displayed terminal windows. X11 injection of F1, F6 and F8 did not reliably reach the terminal, so physical F-key delivery and native key parity across terminals were not established. ([find](round-5-find.md#could-not-assess), [recover](round-5-recover.md#method-limits-and-tools), [look](round-5-look.md#what-could-not-be-assessed), [journey](round-5-journey.md#could-not-assess--tools-missing))
- **Platforms and terminals.** macOS and Windows terminals, Kitty's modified-key protocol, native clipboard delivery and mouse gestures were not assessed. ([find](round-5-find.md#could-not-assess), [journey](round-5-journey.md#could-not-assess--tools-missing), [look](round-5-look.md#what-could-not-be-assessed))
- **Accessibility and display.** Orca's speech intelligibility and blind-user task completion were not assessed by a listener. Physical display perception and contrast on real light displays were not measured beyond the pixel sample. ([look](round-5-look.md#what-could-not-be-assessed), [find](round-5-find.md#could-not-assess))
- **Independent users.** Unprimed discovery by a person and independent novice installation and key entry were not assessed. The simulated newcomer was already informed by the brief's mode examples. ([find](round-5-find.md#could-not-assess), [journey](round-5-journey.md#could-not-assess--tools-missing))
- **Mode and feature coverage.** Not every mode reached its successful later stages: PRD hit a fixture panic and Tune a provider error, so their later-stage help was not assessed. Happy-mode intermediate stages were not sampled, and every contest overlay and a populated Crosscheck grid were not seen. Catalog-down startup, fail-once retry, colliding export destinations, all `/set` combinations and every `/accept` and judge variation were not exercised. ([find](round-5-find.md#could-not-assess), [look](round-5-look.md#what-could-not-be-assessed))
- **Recovery edge cases.** Actual internet loss, real credential correction, real billing reconciliation, a permanent outage through the full transport timeout, token-exact crash coverage, and a power failure or out-of-space condition during a result commit were not assessed. Signal tests interrupted work with provider output outstanding but did not prove an arbitrary mid-stream cutoff. ([recover](round-5-recover.md#method-limits-and-tools), [journey](round-5-journey.md#could-not-assess--tools-missing))
- **Remote and provider behavior.** Real key entry, provider quality and latency, paid accounting, and remote HTTP or OAuth MCP were not assessed. The `doctor --online` key-validity check returned 404 on the fixture, so real key validation was not scored. ([journey](round-5-journey.md#could-not-assess--tools-missing), [journey](round-5-journey.md#daily-use-checks-and-cli-help))
- **Performance.** Optimized long-session latency, frame-time percentiles, animation smoothness and sustained performance were not measured; the permitted debug build and short fixture replies do not establish them. ([look](round-5-look.md#what-could-not-be-assessed), [journey](round-5-journey.md#could-not-assess--tools-missing))
- **Wide characters.** CJK and Hangul showed missing-glyph boxes in the capture font, and a complex emoji sequence was not faithfully rendered. Whether the loss belongs to the app, tmux or the terminal was not resolved. ([look](round-5-look.md#what-could-not-be-assessed))
- **Settings.** The settings reference was inspected, not certified by changing every value. ([find](round-5-find.md#could-not-assess))

## Tools requested

De-duplicated from what each reviewer said was missing.

- **Working key injection or a physical keyboard session.** A working X11 input route to the specific terminal, or physical access to the review desktop, with a raw-input probe that first shows the expected F1 and F8 bytes ([find](round-5-find.md#tools-missing)). Reliable per-window F6 injection or a physical-terminal operator ([recover](round-5-recover.md#method-limits-and-tools)). A native keyboard session to resolve the F1 injection discrepancy ([look](round-5-look.md#tools-needed)).
- **A macOS terminal and Kitty.** A terminal matrix including Kitty and a macOS terminal for their distinct key protocols ([find](round-5-find.md#tools-missing)), and a macOS Apple-silicon terminal ([journey](round-5-journey.md#could-not-assess--tools-missing)).
- **Fixture changes.** A fixture that answers the shipped PRD and Tune help examples without a panic or error ([find](round-5-find.md#tools-missing)). A fixture barrier that pauses after the first visible token but before completion ([recover](round-5-recover.md#method-limits-and-tools)). Fixture support for the `doctor --online` key-validity endpoint, which returned 404 ([journey](round-5-journey.md#could-not-assess--tools-missing)).
- **Independent people.** Independent novice participants for discovery ([find](round-5-find.md#tools-missing)) and an independent first-time tester ([journey](round-5-journey.md#could-not-assess--tools-missing)).
- **A listener for the screen-reader study.** A listener with the GNOME Terminal and Orca session and audio output, for a blind-user task study ([look](round-5-look.md#tools-needed)).
- **Fonts and terminal shaping.** `fonts-noto-cjk` and `fonts-noto-color-emoji`, and a terminal with verified fallback and shaping, to repeat the UTF-8 draft directly and through tmux ([look](round-5-look.md#tools-needed)).
- **A disposable Kubernetes context** for k9s, which reached only its startup banner ([look](round-5-look.md#tools-needed)).
- **A separately authorized optimized build** for comparative latency profiling ([journey](round-5-journey.md#could-not-assess--tools-missing)).
- **Already installed during review.** `btop` and `python3-pyatspi` were installed with apt; the look report lists them as the only tools it found missing ([look](round-5-look.md#tools-needed)).

First-run rounds: [On-ramp summary](round-5-onramp.md).
