# Help audit result

Current beta work: [round-seven repair report](beta-round7.md). It supersedes the second-pass endpoint below: all nineteen input screens now open their mode answers; status has its own topic; setup controls have a physical PTY contract; source discovery includes unregistered App dialogs. The inventory is now **733 source sites / 684 contracts**. Theme close dispatch and palette F1 await the keys lane; mandatory contracts remain enabled.

The second-pass source inventory contains **717 states/source sites** and **683 reviewed semantic contracts**. The first-pass missing-specific-help count fell from **569 to 185**; the expanded inventory now has **one known generic F1 route**, the excluded theme picker. This is not zero gaps. Source discovery rejects unreviewed states, and the mandatory runtime audit fails on that remaining route.

Corrections include actual menu choices/costs/defaults, separate follow-up confirmation and readiness answers, complete narrow setup controls, safe example insertion, preserved asynchronous results and exact return navigation. The original nineteen mode starters still run through offline fixtures. Prices remain historical observations from `docs/costs.md`, with unmeasured totals identified.

The final merged workspace gate at `7683c781` passed format and Clippy: **2,928 tests passed, 3 failed, 14 ignored**, across 391 root harness summaries. Two picker layout assertions exposed an integration conflict; their repair preserves every control and the expected visible model row. The third failure enforces the excluded theme-picker handoff, without a waiver. The earlier gate's ten failures and subsequent repairs are preserved separately. See [verification](verification.md), the [merged gate receipt](pass2-merged-gate.json), and [exact owner changes](needs-widget-change.md).

Ten refreshed 80×24 help frames plus readiness help were inspected in `pass2-captures/`. Physical PTY text evidence is in `pass2-pty/`; these are not native Linux X11 screenshots. Integration is included through `aea48401`; focused repair and cleanup receipts are in the verification report.

## First-pass baseline

## Inventory and coverage

The source-derived table contains **644 states/source sites**, not that many mutually exclusive screens. Repeated failures in different source locations remain separate rows. It includes 62 registered help surfaces, 204 phases across all nineteen modes, four selection phases, 70 protocol refusals, 25 recovery states, 37 detail statuses, 41 setup error sites, 84 terminal assignments, 43 terminal-reason helper calls and 74 MCP error sites.

Using a conservative metric that counts generic phase/outcome help and unrouted reference topics as missing specific help, **569 sites were missing specific help before; the first pass left 185 needing a route or more specific help**. The remaining categories are: {'surface': 5, 'detail': 37, 'setup': 41, 'terminal': 28, 'mcp': 74}. This is not a claim of zero gaps. Dynamic terminal reasons are open strings, so their possible runtime values cannot be exhaustively enumerated from protocol enums.

The implementation covers all 204 declared mode phases with exhaustive matches, all four selection phases, all 70 protocol refusal codes and the literal terminal reasons found at the audited assignments/helper calls. Existing outcome and error payload routing still matters: HTTP authentication/rate limits, cancelled work, missing judges and running work retain their contextual recovery. The audit distinguishes registered content from actual widget F1 hooks.

## Corrections

- Confirmation: teach the preselected Cancel; Enter, Esc, n and q cancel. Literal y approves; approval does not override the cap.
- Doctor: remove the false claim that plain `squad doctor` performs a reachability probe. Explain offline checks, read-only `--online` checks and `/ping` separately.
- Ping: identify the 15-minute cache as the configurable default. Replace the unsupported one-minute retry claim with the provider retry time.
- Setup key: explain that o opens the key page only when the entry is empty; during entry it is text.
- Error keys: remove t and transcript arrows from the error composer's local-key list. Explain focusing a failed ordinary reply before retrying it.
- Mode pages: replace the repeated generic lifecycle sentence with the purpose, a neighboring alternative and what happens next for every mode.
- User-facing labels: replace concatenated BlowItUp/BassAckwardsPrd titles and raw phase spellings with readable words. Command examples retain their required parser spelling.
- Prices: cite exact historical observations from `docs/costs.md`; state when a total was not measured. Free-model totals and Negative Nancy paid totals are not invented. Current approval uses the live preview.
- Guided help: distinguish start, Build modes, Break modes, material, participants, expert offer and result menu before the event loop discards the menu.
- Reader: put the context answer first in the index; add related topics and Backspace history that retains the original page, dynamic notice, query and scroll position. Keep examples as drafts.
- Terminal results: add repairs for budget exhaustion, expired approval, unusable judging, insufficient evidence, unruled attacks and unavailable held-out evaluation.

## Verification

Focused tests and the full workspace gate are recorded in `verification.md` when execution finishes. Tests exercise every mode starter and the Nancy alias through the existing loopback provider fixture to a successful terminal state, including participant and human continuations; no real provider is used.

Ten 80×24 text framebuffer captures are in `captures/`. They use the existing Ratatui TestBackend renderer. Each frame was read: first-screen purpose/action and close/index/search controls are visible, and overflow has a scroll position. The human-review capture uses a concrete pending question. These are not native-terminal screenshots; the repository's native harness depends on Linux X11.

## Remaining owner work

Eight original handoffs are implemented; [needs-widget-change.md](needs-widget-change.md) records the remaining theme-picker route, dispatch and rendering changes. The room header/expert strip, theme picker, result reader implementation and saved-file writers remain owned by their assigned workers. Help adapters preserve reader scroll without modifying the reader widget.

## Second-pass accuracy corrections

- Keep guided/result choices, prompt material, masked key entry, checked models and reader scroll across help. Help search/paste cannot approve work or rescan models.
- Distinguish key validation, catalog/price reads, model scans, paid-scan consent, account-credit information and admission waits. Completed asynchronous work leaves help open until the user closes it.
- Show the real selected participant count, eligible names, picker feedback, focused member readiness, failure cause and unknown-price restriction.
- Match serialized `reasonCode` and `rebuttalStatus` fields. Explain the selected trace claim rather than a different focused message or another claim.
- Preserve dynamic terminal causes and show save/export recovery rather than dropping unrecognized reasons.
- Give every unscoped refusal a selected safe option, visible exit and cause repair. Fix a clipped exit label at 80 columns. A display-only fallback never offers Submit.
- Attach specific setup and MCP repairs to actual CLI/wire output. Correct unknown-cost guidance: increasing the cap does not supply missing prices. Replace unsupported one-minute retry claims with the provider retry time.
- Compare both spelled and canonical project roots for MCP file review on macOS; private-path checks still apply to both spellings and symlink targets.
- Retire the setup-terminal-restore diagnostic removed by integration's terminal handoff. Use integration's buffered terminal backend for help during catalog reads.
- Keep the original nineteen-mode cost observations, bounds, aliases and parser examples under executable checks; no new provider prices or unmeasured free/paid totals were invented.

Coverage history: the first-pass audit recorded 569 missing specific answers before and 185 afterward. The expanded second-pass inventory has one known remaining generic route, the explicitly excluded theme picker. Dynamic runtime causes remain open strings; they are handled by preserving the cause and offering repair/exit rather than pretending their possible text is a closed enum.

- Result continuation: distinguish admission from direct approval; name the live selected option, estimate and unavailable reasons. Do not teach `n` as a follow-up confirmation key.
- Readiness guard: explain the affected members and causes, preserve its selected option across F1, render help above it, and reject modified shortcut keys.
- Starter examples: insert only when a room prompt can receive them. Setup and pending choices keep their drafts and remain in place.
- Narrow setup: wrap every complete key/label pair instead of dropping default/exit controls.
- MCP: include error mapping, missing-value and structured-error constructors, transport/token/configuration causes, and checked task/file limits.
- Recovery: preserve the export path editor's controls and pin a complete exit/help footer above long diagnostics.
