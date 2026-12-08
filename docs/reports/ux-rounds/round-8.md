# UX round 8

Overall: **6.2/10**. The happy-path guidance is useful and the narrow layout is deliberate. It does not yet demonstrate the contextual help, safe defaults and independently verified recovery expected of a mature terminal application. This is a provisional product score from the exercised surfaces, not certification of the unexecuted matrix. A 9 would require evidence that a stranger can recover without knowing commands; that evidence is absent.

| Area | /10 | Reason |
|---|---:|---|
| First run | 4 | Key/setup journeys not verified in this review; cannot certify onboarding |
| Guidance | 8 | Clear selected next actions and chain history through saved PRD |
| Help | 5 | Generic guided topic across distinct steps; input treats ? as text |
| Visual polish | 7 | Quiet selection, useful reflow; large empty menu area and dense result lists |
| Failure handling | 4 | Required expanded failure matrix is unimplemented and unverified |
| Keyboard | 7 | Enter chain works; F1 works in sampled guided contexts; paid continuation defaults affirmative |
| Speed as felt | 5 | Small fixture responsive; exact-size application latency not established |
| Reference parity | 6 | Competitive task guidance, weaker context precision and verification |

## Scope and evidence integrity

Reviewed source and branch base: `c15a4fed9f7e012c6a3214879f5ef8ae2ef14894`, matching `origin/integration/v0.9.0-rc1`, version 0.9.0-beta.1. Release workspace build succeeded with `squad-tui/review-state`; native mock provider built separately, sequentially. An initial command used the nonexistent feature `review-kit` and failed before compiling; the documented `review-state` feature succeeded. No application code changed. No earlier round report was read before scoring or afterwards.

Read the review-kit README, v2 checkpoint, fixture inventory and reference README. Used the original loopback Provider, v2 structural state driver/States, recording segments, help-control contract checker, exact transcript generator, contrast script, Python utility tests, native permission preflight, and macOS connect interposer with denied external canary (exit 77). The v2 smoke run also uses the actual driver. See build-manifest.json, provider-build.log, kit-tests.log, exact-fixture.json, contrast.log, native-permission.log, egress-canary.jsonl and each run's states/events/egress journals.

Clean child HOME/config/data, explicit synthetic fixture exports and `--env-file /dev/null` were used. No .env or real key was read or printed; no real provider call was intended or observed. Connect logs have collector handshakes and loopback destinations, but the interposer does not cover connectx/direct syscalls/children comprehensively. This is not proof of complete isolation.

Screen Recording permission was denied. PNGs are explicitly labelled rasterisations of captured ANSI, **not native screenshots**. Text/ANSI are authoritative; rasterisation approximates font, width, colour and glyphs and can displace the top line. Native Retina legibility, scanout flicker and physical input latency cannot be inferred. References are native Linux xterm screenshots at 80x24/140x42; Squad is native macOS PTY output at 80x24/120x36. This is a qualitative comparison, not a matched pixel comparison.

Executed: start/build menus; guided tournament → attack → patch → Nancy → saved PRD with Enter after initial material; dark 80x24, light 120x36 and mono 80x24 tournament results; expert toggle, palette/search/details key probes; theme command and preview; resize to 79x23 and back to 80x24; idle Ctrl+C. All 19 mode input screens and participant steps were reached; with the build and break menus, 40 help origins are tabulated below. The initial dark-80 run contains a flawed input-help probe (Esc changed the origin after literal ?); use main-80 and modes instead. The batch expert/search/details probes also need care: telemetry does not distinguish all overlays, so labels alone are not proof of the intended surface.

**Not done:** good/bad/no-key setup; full read-and-leave continuation; chaos-chain Enter journey; all failure menus; no-judge, one-member, malformed, all-setup-fail, paid-scan approval, save-failure then chosen path, credential repair, cost-threshold admission, post-init error; running resize/cancellation; q/Esc/Ctrl+C in every kind of state; SIGTERM and terminal-mode restoration assertions; TERM=dumb; VoiceOver; reduced-motion comparison; exact 65,536-byte transcript imported into Squad and body/cursor latency. The generated exact fixture is a separate SQLite fixture, not a Squad session. No latency figure is claimed. These omissions materially prevent a complete round-8 verification. They are not passes.

## Ranked findings

1. **Guided help routes to a generic topic (M).** Start, build, input, participants and result all report `guided-menus`. Captures: main-80/002-start-help-question, 006-build-menu-help-F1, 009-tournament-input-help-F1, 012-participants-help-F1, 015-tournament-result-help-F1 (each has .txt/.png). Distinct contextual topics exist in source but these live routes do not use them. A newcomer must translate generic instructions into the present step. Route each origin to its dedicated topic and show its next action and escape path.
2. **Paid continuation is preselected (S).** main-80/017-attack-approval-origin.txt/.png: `> Continue to admission`, up to $1.04, with Back second. Enter-only navigation approves expenditure. Default to Back/Cancel at paid approval; explain when admission starts work. Spending is not destructive deletion, but this is an avoidable commitment default.
3. **Result menu density (M).** batch-dark/013-prd-result.txt/.png: nine follow-ups plus finish, three feedback lines and two footer rows. It communicates the next action well but makes secondary choices compete with reading the saved document. Keep Read primary and group secondary transformations behind More actions.
4. **Help discovery changes in text fields (S).** main-80/008-tournament-input-help-question.txt/.png inserts ?. F1 opens help and preserves the origin. Literal ? is appropriate in text; consistently advertise F1 there and avoid suggesting that ? universally opens help. Supply mode-specific material syntax in that topic.
5. **Excess empty menu space at the minimum (S).** main-80/001-start-origin.txt/.png spends most body rows on blank space inside a large frame. The selection is clear, but context could explain expected inputs/outputs and cost before the user enters another screen. Use a compact content-sized panel or a concise selected-task preview.
6. **Reviewability gap (L, tooling).** scripts/review-kit/v2/scenarios.json explicitly marks ten required fixtures unimplemented. This is not proof of product failure, but blocks the requested recovery judgement and a 9-level recommendation. Implement executable state-driven adapters and success assertions, then rerun rather than extrapolating from the happy path.

## Checklist

Partial includes unverified portions; it must not be interpreted as a passed rule. Capture stems below link to text; adjacent PNG and ANSI share the stem.

| Rule | Result | Evidence / limit |
|---|---|---|
| L1 | pass | [batch-dark/026-too-small.txt](round-8-evidence/batch-dark/026-too-small.txt) — Names 80×24 and current 79×23; 027 restores on resize |
| L2 | partial | [batch-light/005-tournament.txt](round-8-evidence/batch-light/005-tournament.txt) — Useful prose minimum encoded in layout.rs; boundary sweep not run |
| L3 | pass | [batch-dark/005-tournament.txt](round-8-evidence/batch-dark/005-tournament.txt) — Compare light 120x36: rail folds at narrow width |
| L4 | partial | [main-80/001-start-origin.txt](round-8-evidence/main-80/001-start-origin.txt) — Single menu border; not every screen verified |
| L5 | partial | [batch-dark/013-prd-result.txt](round-8-evidence/batch-dark/013-prd-result.txt) — Reader offered; full long-value recovery not exercised |
| K1 | partial | [main-80/010-participants-origin.txt](round-8-evidence/main-80/010-participants-origin.txt) — Sampled journeys keyboard driven, not exhaustive |
| K2 | partial | [main-80/009-tournament-input-help-F1.txt](round-8-evidence/main-80/009-tournament-input-help-F1.txt) — Shared bindings exist; contextual routing remains generic |
| K3 | fail | [main-80/015-tournament-result-help-F1.txt](round-8-evidence/main-80/015-tournament-result-help-F1.txt) — Generic guided help rather than complete context |
| K4 | partial | [help-contract.json](round-8-evidence/help-contract.json) — Utility results need close/control-specific interpretation |
| K5 | partial | [main-80/004-build-menu-origin.txt](round-8-evidence/main-80/004-build-menu-origin.txt) — Back works in sampled navigation; complete quit matrix absent |
| K6 | partial | [main-80/007-tournament-input-origin.txt](round-8-evidence/main-80/007-tournament-input-origin.txt) — Text-field/root q matrix unexecuted |
| K7 | partial | [batch-dark/028-quit.txt](round-8-evidence/batch-dark/028-quit.txt) — Idle Ctrl+C exit only; running cancel unverified |
| K8 | partial | [main-80/017-attack-approval-origin.txt](round-8-evidence/main-80/017-attack-approval-origin.txt) — Paid commitment defaults affirmative; destructive dialogs untested |
| K9 | partial | [main-80/001-start-origin.txt](round-8-evidence/main-80/001-start-origin.txt) — One highlighted menu choice; focus restoration partially measured |
| C1 | partial | [batch-dark/013-prd-result.txt](round-8-evidence/batch-dark/013-prd-result.txt) — ANSI palette not exhaustively counted |
| C2 | pass | [batch-dark/013-prd-result.txt](round-8-evidence/batch-dark/013-prd-result.txt) — Findings/fixed/warning states have text |
| C3 | partial | [batch-mono/005-tournament.txt](round-8-evidence/batch-mono/005-tournament.txt) — NO_COLOR exercised; TERM=dumb not run |
| C5 | partial | [batch-light/005-tournament.txt](round-8-evidence/batch-light/005-tournament.txt) — Dark/light raster output and source contrast only |
| S1 | partial | [main-80/001-start-origin.txt](round-8-evidence/main-80/001-start-origin.txt) — Task entry clear; setup/empty failures not run |
| S2 | partial | [batch-dark/006-attack-first-enter.txt](round-8-evidence/batch-dark/006-attack-first-enter.txt) — Approval observed; immediate loading and cancel not timed |
| S3 | partial | [fixture matrix](../../review-kit/v2/README.md) — Expanded error repair journeys not run; no product pass inferred |
| S4 | partial | [batch-dark/013-prd-result.txt](round-8-evidence/batch-dark/013-prd-result.txt) — Saved PRD and findings plausible; failure state truth not audited |
| S5 | partial | [batch-dark/013-prd-result.txt](round-8-evidence/batch-dark/013-prd-result.txt) — Save feedback observed; warning lifetime unverified |
| F2 | partial | [exact-fixture.json](round-8-evidence/exact-fixture.json) — Exact fixture generated, not imported; no real acknowledgement measurement |
| X2 | partial | [batch-dark/028-quit.txt](round-8-evidence/batch-dark/028-quit.txt) — Quit observed; no termios assertion or error/TERM matrix |
| A1 | partial | [build-manifest.json](round-8-evidence/build-manifest.json) — send/export headless commands exist in source; exit-code contract not run |
| A2 | partial | [build-manifest.json](round-8-evidence/build-manifest.json) — FX off for captures; reduced-motion comparison not run |

## Product rule and reference comparison

Observed decision screens have labelled options, a selected item and an exit: start, build, participants, result, follow-up approval and final PRD. Material entry uses an input cursor rather than a selected option. No observed screen is established as a total navigation dead end. The literal universal product rule is not proven: text entry has no menu selection, the minimum-size blocker only offers resize/quit, and setup/failure/chaos outcomes remain untested. The complete list of failures cannot honestly be supplied without those runs.

Compared side by side using a contact sheet of all six 80x24 main/help pairs and the reference README:

| Reference | Squad behind | Level or ahead |
|---|---|---|
| lazygit | Precise contextual footer/help and compact, content-rich panels | Clear task-level next-step guidance; stronger prose than raw git error wording, though Squad failure recovery unverified |
| gitui | Focus contrast and expandable command hints; efficient diff preview | Guided task and chain history more explanatory than blank clean lists |
| btop | Very efficient chrome and information hierarchy | Squad's labelled choices require less prior domain knowledge; btop's dense metrics serve a different task |
| helix | Prefix menus explain exact next keys and command docs | Squad exposes Enter and exit paths immediately; better initial task discovery than blank scratch |
| yazi | Clear preview model and comprehensive scrollable keymap | Narrow single-pane fold preserves prose; explicit next steps stronger than No items |
| k9s | Cancel-first destructive confirmation and structured contextual help | Squad uses less fixed header space and clearer task purpose; k9s reference has no connected cluster |

These comparisons do not imply reference apps satisfy every checklist rule. Their unsafe confirmation defaults and terse errors are documented in the reference README.

## Help audit

Each row below is an actual captured origin. “Restored” is structural snapshot equality, not proof of exact cursor/scroll restoration: telemetry omits several fields. Text equality is recorded in help-live.json but can vary with timers. ? is deliberately literal in text fields. F1 is the applicable help key there. The supplied help-control utility was run on printed footer controls; its generic changed-plus-restored assertion is unsuitable for close and navigation controls without per-control expectations. No utility pass is promoted to universal compliance.

| State | What screen / keys / next / out | ? / F1 | Restored | Capture |
|---|---|---|---|---|
| build-menu | partial: generic guided instructions | opens / opens | yes | [modes/001-build-menu-origin.txt](round-8-evidence/modes/001-build-menu-origin.txt) |
| tournament-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/004-tournament-input-origin.txt](round-8-evidence/modes/004-tournament-input-origin.txt) |
| tournament-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/007-tournament-participants-origin.txt](round-8-evidence/modes/007-tournament-participants-origin.txt) |
| forge-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/010-forge-input-origin.txt](round-8-evidence/modes/010-forge-input-origin.txt) |
| forge-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/013-forge-participants-origin.txt](round-8-evidence/modes/013-forge-participants-origin.txt) |
| debate-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/016-debate-input-origin.txt](round-8-evidence/modes/016-debate-input-origin.txt) |
| debate-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/019-debate-participants-origin.txt](round-8-evidence/modes/019-debate-participants-origin.txt) |
| decide-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/022-decide-input-origin.txt](round-8-evidence/modes/022-decide-input-origin.txt) |
| decide-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/025-decide-participants-origin.txt](round-8-evidence/modes/025-decide-participants-origin.txt) |
| forecast-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/028-forecast-input-origin.txt](round-8-evidence/modes/028-forecast-input-origin.txt) |
| forecast-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/031-forecast-participants-origin.txt](round-8-evidence/modes/031-forecast-participants-origin.txt) |
| bass_ackwards_prd-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/034-bass_ackwards_prd-input-origin.txt](round-8-evidence/modes/034-bass_ackwards_prd-input-origin.txt) |
| bass_ackwards_prd-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/037-bass_ackwards_prd-participants-origin.txt](round-8-evidence/modes/037-bass_ackwards_prd-participants-origin.txt) |
| negotiate-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/040-negotiate-input-origin.txt](round-8-evidence/modes/040-negotiate-input-origin.txt) |
| negotiate-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/043-negotiate-participants-origin.txt](round-8-evidence/modes/043-negotiate-participants-origin.txt) |
| rank-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/046-rank-input-origin.txt](round-8-evidence/modes/046-rank-input-origin.txt) |
| rank-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/049-rank-participants-origin.txt](round-8-evidence/modes/049-rank-participants-origin.txt) |
| survey-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/052-survey-input-origin.txt](round-8-evidence/modes/052-survey-input-origin.txt) |
| survey-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/055-survey-participants-origin.txt](round-8-evidence/modes/055-survey-participants-origin.txt) |
| census-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/058-census-input-origin.txt](round-8-evidence/modes/058-census-input-origin.txt) |
| census-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/061-census-participants-origin.txt](round-8-evidence/modes/061-census-participants-origin.txt) |
| break-menu | partial: generic guided instructions | opens / opens | yes | [modes/064-break-menu-origin.txt](round-8-evidence/modes/064-break-menu-origin.txt) |
| blow_it_up-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/067-blow_it_up-input-origin.txt](round-8-evidence/modes/067-blow_it_up-input-origin.txt) |
| blow_it_up-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/070-blow_it_up-participants-origin.txt](round-8-evidence/modes/070-blow_it_up-participants-origin.txt) |
| negative_nancy-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/073-negative_nancy-input-origin.txt](round-8-evidence/modes/073-negative_nancy-input-origin.txt) |
| negative_nancy-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/076-negative_nancy-participants-origin.txt](round-8-evidence/modes/076-negative_nancy-participants-origin.txt) |
| grill-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/079-grill-input-origin.txt](round-8-evidence/modes/079-grill-input-origin.txt) |
| grill-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/082-grill-participants-origin.txt](round-8-evidence/modes/082-grill-participants-origin.txt) |
| debug-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/085-debug-input-origin.txt](round-8-evidence/modes/085-debug-input-origin.txt) |
| debug-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/088-debug-participants-origin.txt](round-8-evidence/modes/088-debug-participants-origin.txt) |
| trace-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/091-trace-input-origin.txt](round-8-evidence/modes/091-trace-input-origin.txt) |
| trace-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/094-trace-participants-origin.txt](round-8-evidence/modes/094-trace-participants-origin.txt) |
| probe-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/097-probe-input-origin.txt](round-8-evidence/modes/097-probe-input-origin.txt) |
| probe-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/100-probe-participants-origin.txt](round-8-evidence/modes/100-probe-participants-origin.txt) |
| crosscheck-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/103-crosscheck-input-origin.txt](round-8-evidence/modes/103-crosscheck-input-origin.txt) |
| crosscheck-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/106-crosscheck-participants-origin.txt](round-8-evidence/modes/106-crosscheck-participants-origin.txt) |
| readback-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/109-readback-input-origin.txt](round-8-evidence/modes/109-readback-input-origin.txt) |
| readback-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/112-readback-participants-origin.txt](round-8-evidence/modes/112-readback-participants-origin.txt) |
| tune-input | partial: content requires manual contextual judgement | literal/inert / opens | yes | [modes/115-tune-input-origin.txt](round-8-evidence/modes/115-tune-input-origin.txt) |
| tune-participants | partial: generic guided instructions | literal/inert / opens | yes | [modes/118-tune-participants-origin.txt](round-8-evidence/modes/118-tune-participants-origin.txt) |

Weakest ten: tournament material, decide material, rank material, forecast material, trace material, debug material, tune material, participant selection, follow-up approval and PRD result. The first seven require mode-specific syntax/expectations; generic menu help cannot supply it. Participants need eligibility and judge rules. Approval needs explicit commitment/cancel semantics. Result help needs reading/save/follow-up distinctions. Where a mode origin was not reached, this is a source-informed concern rather than a live observation; consult the table for execution.

## Tools I needed and did not have

1. A live setup-state adapter with IDs for key entry, validation, scan, paid consent, picker and repair; current telemetry starts too late for those phases.
2. Executable implementations of all ten v2 fixture entries, including rotating member failure per chain step, credential replacement, denied save then a chosen writable path, and post-init fault injection.
3. Help control expectations by action: scrolling changes body, close returns to origin, search changes filter, index changes selection. Include editor cursor and scroll in non-sensitive structural snapshots.
4. Import the exact fixture through Squad's event schema; measure relevant body/cursor acknowledgement without timer noise. Keep the original 65,536-byte BLOB hash in the result.
5. Native Screen Recording permission and an independently verified terminal/cell geometry adapter. Current denied permission prevents native capture; the fallback cannot verify flicker or Retina rendering.
6. A macOS egress collector covering connectx/direct syscalls and children, with positive/negative canaries and fail-closed startup.
7. A PTY lifecycle runner recording termios and alternate-screen/cursor state before and after normal/error/Ctrl+C/SIGTERM exits.

## What would make this a 9+

Wire exact context help to every reachable screen; make paid and destructive commitments safe by default; keep the primary result action visually dominant. Complete the missing fixture adapters and demonstrate recovery to success without commands or lost place. Run the exact transcript latency, full exit matrix, native capture, light/mono/dumb-terminal and accessibility checks. Then repeat the independent review at both sizes. The present captures justify a useful guided prototype with promising polish, not mature-app parity.

unverified
