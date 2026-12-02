# Help audit result

The sections below preserve the first-pass baseline. The second-pass source inventory currently contains **667 states/source sites** and **633 reviewed semantic contracts**. It adds live detail/setup/MCP repairs, validation/catalog/scan waiting help, visible refusal defaults and exact return navigation. The source scanner checks the reviewed contract list during `help_coverage`; new discovered states cannot be silently regenerated into coverage. A theme-picker F1 gap remains in excluded owner code, so this is **not yet zero gaps**. See the current [handoff status](needs-widget-change.md). Integration was refreshed through `991a3a27` (merge `bc749ce9`). Merged focused tests pass: 66 help, 28 dead-end, 35 result-menu, 22 palette tests and both physical help PTY tests. Ten refreshed 80×24 frames in `pass2-captures/` were inspected. The final workspace gate remains pending.

## First-pass baseline

## Inventory and coverage

The source-derived table contains **644 states/source sites**, not that many mutually exclusive screens. Repeated failures in different source locations remain separate rows. It includes 62 registered help surfaces, 204 phases across all nineteen modes, four selection phases, 70 protocol refusals, 25 recovery states, 37 detail statuses, 41 setup error sites, 84 terminal assignments, 43 terminal-reason helper calls and 74 MCP error sites.

Using a conservative metric that counts generic phase/outcome help and unrouted reference topics as missing specific help, **569 sites were missing specific help before; 185 still need a route or more specific help after**. The remaining categories are: {'surface': 5, 'detail': 37, 'setup': 41, 'terminal': 28, 'mcp': 74}. This is not a claim of zero gaps. Dynamic terminal reasons are open strings, so their possible runtime values cannot be exhaustively enumerated from protocol enums.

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

[needs-widget-change.md](needs-widget-change.md) gives exact text and positions for nine handoffs: guided/event-loop restoration, result restoration, theme picker, setup key, model picker, setup failures, too-small fallback, reason-specific details and headless MCP repairs. Only help, its renderer, the three named test suites, the changelog and audit/help docs were edited.

The test suite cannot yet claim that every possible widget state has a specific F1 route: several originating widgets do not call the help system or discard their state first. Those failures are recorded, not hidden by a passing registry test. Likewise, registered-key tests and real binding dispatch tests are not a proof that every prose key mention works in every possible combination of overlays. The full release bar remains open until the listed owner changes and native-terminal verification land.
