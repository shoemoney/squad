# Remaining display strings: ownership handoff

Round4 ownership supersedes the widgets/help.rs and navigation handoffs below.
Those selectors and paid-help words are now fixed in ../tui-paid-approval-r4/;
the remaining Core, CLI, help-module and legacy-menu producers stay outside scope.

Source inspection on 2026-12-04, after `86486ab22`. The earlier fix-check report
reviewed words revision `012a3fe3`; this list rechecks the current producers.
Only this document was authored for this handoff. No source changes, builds,
provider requests, credential reads or real `.env` reads were performed.

The paid preflight, guided review, received follow-up quote, normal setup picker
and key-screen fixes are present. Below are **proposed replacements**, not claims
that the owning lanes have implemented or tested them. Room `Today`/budget-meter
wording, `Session::reduce`, retired chooser behavior and settled billing/export
formatting belong to the other assigned owners and are excluded here.

Retained Core producer wording can already be translated by the paid display
lane. Producer handoffs below do not identify those owned display phrases as
unfixed; the parent report tracks the preflight/follow-up projection changes.

## Compatibility and precision

Keep `SQUAD_DAILY_MAX_USD`, `DAILY_MAX_REACHED`, `RaiseDailyLimit`,
`DAILY_LIMIT_OVERRIDE`, schema/property names and stored ledger names compatible.
A provider's **account daily free-request quota** remains account-wide; its daily
wording must not be renamed to the session spending limit.

Use this existing, exact scope sentence wherever `{scope}` appears below:

> Applies to this session only; resets each local calendar day. New sessions have separate ledgers.

The public constant is
`squad_store::accounting::SESSION_LIMIT_SCOPE`
(`crates/squad-store/src/accounting.rs:193`). Existing public formatters are
`daily_max_text(max_micros, spent_and_required)` at line 196 and
`preview_refusal(estimated, reserved_micros, max, spent)` at line 211. They retain
positive microdollar refusal amounts. The internal `refusal_usd` at line 185 is
**private**, not a callable Core/CLI formatter.

Reuse those public refusal functions when the caller already has the required
raw ledger inputs. Otherwise the six-decimal templates below use the available
authoritative quote fields directly. Changing only `:.2` to `:.6` while keeping
`(remaining * 100.).floor() / 100.` would still print a positive microdollar as
`$0.000000`. Remove cent rounding from **display arguments**, not from admission,
reservation, fitting, proposed-limit or accounting calculations. Do not recover
lost digits by parsing previously rounded prose.

Existing caller keys, selected/recommended options and Back actions must remain
consistent with these strings. Copy replacements alone do not establish that a
recovery screen satisfies the labelled-choice rule; the owner must exercise its
actual decision list at 80×24 and 120×36.

## F1/F7: Core recovery and warnings

Each quoted template is the exact proposed display text. `{scope}` is bound to
the existing constant above; named numeric placeholders below identify their raw
arguments, not new APIs.

| Current source | Exact proposed text | Authoritative display inputs / constraint |
|---|---|---|
| `crates/squad-core/src/router/budget_recovery.rs:79` | `This step may cost up to ${required:.6}; ${remaining:.6} is left of this session limit of ${limit:.6}. {scope} Choose a fitting option below, raise the session limit, or go back.` | `required = quote.reserved_usd`, `remaining = quote.remaining_usd`, `limit = self.daily_max as f64 / 1e6`; replace the current display-only ceil/floor arguments at lines 80–81. Reuse `daily_max_text` instead only if the caller retains the exact spent/held and required microdollars. |
| `crates/squad-core/src/router/budget_recovery.rs:92` | `Run with {} (at most ${maximum:.6})` | Keep the existing participant list; `maximum = estimate.reserved_usd`, without the cent ceiling at line 99. |
| `crates/squad-core/src/router/budget_recovery.rs:119` | `Raise the session limit to ${limit:.6}` | `limit = suggested as f64 / 1e6`; keep the existing suggested-limit calculation and recovery draft. |
| `crates/squad-core/src/router/budget_recovery.rs:260` | `Exceeds the remaining session funds` | Reason text only. |
| `crates/squad-core/src/router/prd_recovery.rs:286` | `PRD maximum ${maximum:.6} exceeds the available session funds of ${remaining:.6}` | Raw `price.reserved_usd`, `price.remaining_usd`; remove display-only ceil/floor at lines 287–288. |
| `crates/squad-core/src/router/prd_recovery.rs:306` | `{label} (maximum ${maximum:.6})` | `maximum = price.reserved_usd`; remove the display-only cent ceiling at line 307. |
| `crates/squad-core/src/router/prd_recovery.rs:356` | `Raise the session limit to ${limit:.6} and review the PRD again` | `limit = raised as f64 / 1e6`; keep the existing raise calculation and action. |
| `crates/squad-core/src/router/prd_recovery.rs:376` | `This PRD requires up to ${required:.6}; ${remaining:.6} is available in this session. {scope} Choose a checked way to produce the PRD; complete originals remain saved.` | Raw `quote.reserved_usd`, `quote.remaining_usd`; remove display-only ceil/floor at lines 377–378. |
| `crates/squad-core/src/router/prd_recovery.rs:381` | `The full PRD does not fit the selected models. Each summary and smaller-stage option below was checked against its actual material, members, judge and remaining session funds. Complete originals remain saved.` | The no-price branch must not manufacture a numeric quote. |
| `crates/squad-core/src/router/mod.rs:613` | `Choose a higher session limit, or go back` | Keep `INVALID_COMMAND` and the `limit <= current` condition. |
| `crates/squad-core/src/router/mod.rs:615` | `This session limit is now ${limit:.6}. {scope} Choose the step again to continue, or go back.` | `limit = limit_micros as f64 / 1e6` using the branch's existing `limit` local. Keep the notice code and persisted override. |
| `crates/squad-core/src/router/bounds.rs:687` | `Likely ${likely:.6}; uncapped maximum ${maximum:.6}.\nThe remaining session funds set a hard remaining-budget cap of ${cap:.6}.\nCalls stop at the cap; the saved result may be partial; the session limit is unchanged. {scope}` | Existing raw `self.estimated_usd`, `self.uncapped_reserved_micros.unwrap_or(self.reserved_micros) as f64 / 1e6`, and `cap as f64 / 1e6`. Keep the existing cap calculation and approval-binding policy. Owned follow-up display projection supplies session terminology without changing retained authority text; this producer still needs raw-value precision rather than downstream reconstruction of rounded amounts. |
| `crates/squad-core/src/router/tournaments.rs:550` | `Run with {} fitting entrants (forecast ${forecast:.6}, reserve ${reserve:.6})` | Keep survivor count; existing raw `forecast` and `reserve as f64 / 1e6`. |
| `crates/squad-core/src/router/tournaments.rs:572` | `Shorter plans for all {} entrants ({} tokens, about {} words; forecast ${forecast:.6})` | Keep entrants/tokens/word count and the raw forecast; no change to shorter-plan selection. |
| `crates/squad-core/src/router/tournaments.rs:623` | `Expected cost is a forecast. Reservations grow before bounded calls; the tournament can stop at the session limit. Room history is frozen when you submit the brief.` | Producer-only handoff. Owned preflight projection supplies session wording while retaining the stored original; this is not an outstanding paid-display wording claim. |
| `crates/squad-protocol/src/human.rs:15` | `This step would exceed the session limit. {scope}` | Keep the wire token `daily_max_reached`; only its human explanation changes. |
| `crates/squad-core/src/ping.rs:377`, `:704`, `:726`, `:754`, `:840` | `Invalid session limit. Check SQUAD_DAILY_MAX_USD, then retry or go back.` | Replace the `Invalid daily limit` / `Invalid daily budget` display strings only. Keep `CONFIG_INVALID` and amount validation. |

## F1/F7: TUI help and legacy result menus

| Current source | Exact proposed text / binding |
|---|---|
| `crates/squad-tui/src/now_what.rs:2387` | `The session limit still applies. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.` |
| `crates/squad-tui/src/now_what.rs:2426` | `Session remaining: ${remaining:.6}.` Bind `remaining` to the existing `remaining.max(0.0)`; do not add a cent floor. This is the legacy unquoted menu path; the received authoritative-quote callback already has corrected copy. |
| `crates/squad-tui/src/help/mod.rs:209` | `Raise SQUAD_DAILY_MAX_USD in configuration and restart, or wait for the next local calendar day. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.` |
| `crates/squad-tui/src/help/recovery.rs:171` | `The selected configuration exceeds the remaining session funds. Choose a fitting option below, reduce the request, or wait for the next local calendar day. Approval cannot bypass the session limit. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.` |
| `crates/squad-tui/src/help/recovery.rs:213` | `The session limit stopped this run. Keep partial evidence; wait for the next local calendar day or change the configured session limit before starting again. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.` |

For `crates/squad-tui/src/widgets/help.rs:266`, replace the complete format string
with the following exact template. The existing title, participant and three
raw `estimate` arguments remain, in their present order:

```text
Review {} before starting.
Members: {}
Expected cost: ${:.6}; upper bound: ${:.6}; session remaining: ${:.6}.
Inside your confirmation limit, Run is recommended and Enter runs this exact plan. Above it or with no confirmation limit, Back is recommended: Enter / Esc / n / q goes back; Y explicitly approves. Enter never changes the selected price class. The session limit still applies.
Session limit: Applies to this session only; resets each local calendar day. New sessions have separate ledgers.
```

The same builder currently takes the raw vector head at line 244; its owner
should use `app.cost_review()` so a retired plan cannot supply these details.

## F9: judge replacement uses the normal picker's vocabulary

`crates/squad-cli/src/wizard.rs:1759`, `judge_recovery_menu`, directly appends
`Full catalog proof is incomplete; role/readiness evidence only.` It bypasses
the normal picker renderer's translation.

Exact replacement suffix:

```text
 Proven means the full recorded model check passed. A recorded plan contest alone does not complete that check.
```

Those are verbatim sentences already shown by `Picker::help` at
`crates/squad-tui/src/wizard.rs:605`. Keep the existing `!picker.proven` condition;
the row can retain its existing model/check evidence in help. This wording does
not claim the selected judge passed a particular check: `judge_recovery_choices`
at CLI lines 1845–1848 also permits a preferred judge whose result is not
`NotReady`, so the branch cannot truthfully assert every such model passed a
short ranking check or a recorded plan contest.

For results whose original reason actually is the existing ballot success,
the normal renderer's exact wording at TUI line 564 is
`Passed a short ranking check; returned a usable vote for each entry`.
For the recorded-plan-only reason, TUI line 568 is
`Passed the recorded plan contest; the full model check has not finished`.
Apply either only when its corresponding evidence is present, not merely when
`picker.proven` lacks a model.

The stored technical reasons at `crates/squad-core/src/ping.rs:662` and the normal
judge notice producer at CLI `wizard.rs:2614` remain evidence, not a separate
normal-picker display defect: the normal renderer already translates and retains
them in technical help. Do not rewrite historical check records.

## F1/F7: CLI setup, preflight and explanations

| Current source | Exact proposed text / display inputs |
|---|---|
| `crates/squad-cli/src/explain.rs:106` | `wait for pending receipts to settle, or choose models with published prices; raising the session limit does not fix missing prices.` |
| `crates/squad-cli/src/explain.rs:109` | `raise SQUAD_DAILY_MAX_USD, or wait for the next local calendar day; squad doctor shows this session's spend. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.` |
| `crates/squad-cli/src/wizard.rs:2477` | `Paid option only: about ${estimate:.6} at most for {priced} models{missing}. Session limit: ${budget:.6}. {scope}` Raw `estimate`, `budget`; remove only the display cent ceiling at line 2478. |
| `crates/squad-cli/src/wizard.rs:2482` | `Scan price unavailable right now; the session limit bounds it to ${budget:.6}. {scope}` Keep the no-price branch; do not present the limit as an actual scan quote. |
| `crates/squad-cli/src/wizard/scan_plan.rs:117` | `Paid option only: at most ${bound:.6} for {} paid models ({} model-role checks). Includes one ping and up to two ballot/readiness requests per role, with fees. {} unavailable or unpriced roles skipped; no generation calls for them. Session limit: ${budget:.6}; it can stop checks early. {scope}` Bind the displayed `bound` directly to `self.bound_usd.min(budget)`, rather than the display-only cent ceiling at line 115. Keep the actual scan/admission bounds. |
| `crates/squad-cli/src/output.rs:192` | `{kind} preflight: {} model calls; estimate ${:.6}; reserved ${:.6}; session remaining ${:.6}. Session limit: Applies to this session only; resets each local calendar day. New sessions have separate ledgers.` Keep the existing raw estimate/reservation/remaining arguments. |
| `README.md:311` | In the `DAILY_MAX_REACHED` remedy, replace `raising the daily cap` with `raising this session's limit`. Keep the error identifier. The settings paragraph at line 203 already explains separate ledgers. |

The setup producers above are partly translated by the normal TUI renderer, but
CLI explanations and other callers do not receive that translation. Fixing only
the renderer therefore does not close those source routes.

## F1: MCP descriptions and recovery advice

The following are exact substring replacements; retain the rest of each
long description and all tool names, request fields, schema keys and thresholds.
The line references name the current source description, not generated inventory.

| Current source | Replace | With |
|---|---|---|
| `crates/squad-cli/src/mcp/mod.rs:196`, `:212`, `:228`, `:244`, `:260` | `and the daily cap still applies.` | `and the session limit still applies. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.` |
| `crates/squad-cli/src/mcp/mod.rs:287` | `The normal cost confirmation threshold, --allow-self-confirm policy and hard daily budget apply.` | `The normal cost confirmation threshold, --allow-self-confirm policy and hard session limit apply. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.` |
| `crates/squad-cli/src/mcp/mod.rs:287` | `a run can stop at the daily cap.` | `a run can stop at the session limit.` |
| `crates/squad-cli/src/mcp/mod.rs:300` | `SQUAD_DAILY_MAX_USD (default $150 per day) always applies; there is no per-run hard cap.` | `SQUAD_DAILY_MAX_USD (default $150 per session per local calendar day) always applies; there is no per-run hard cap. Starting a new session starts a separate ledger.` |
| `crates/squad-cli/src/mcp/mod.rs:300` | `work can stop at the daily cap.` | `work can stop at the session limit.` |
| `crates/squad-cli/src/mcp/mod.rs:468` | `Daily cap always applies.` | `The session limit always applies. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.` |
| `crates/squad-cli/src/mcp/types.rs:91` | `Review material with the same contest engine, reports and daily cap as the terminal.` | `Review material with the same contest engine, reports and session limit as the terminal.` |
| `crates/squad-cli/src/mcp/types.rs:104` | `Daily cap also applies.` | `The session limit also applies. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.` |

Complete replacement for `crates/squad-cli/src/mcp/mod.rs:276`:

```text
Read Squad's configured roster, resolved models and current session limit. Uses the same configured session as Squad. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.
```

Complete replacement for `crates/squad-cli/src/mcp/backend/modes.rs:229`:

```text
Use verified free members, reduce rounds, or supply an authorized max_usd covering the quoted bound. The session limit still applies. Applies to this session only; resets each local calendar day. New sessions have separate ledgers.
```

## Separate handoff: stale-vector UI consumers

`App::cost_review()` now exposes the first live exact plan. The following
unowned UI predicates still inspect the raw authoritative vector. Their owners
should use that view for **UI gating**, without deleting stored rows or changing
ledger/admission logic:

| Source / function | Current hook | Proposed UI predicate |
|---|---|---|
| `crates/squad-tui/src/guided.rs:278`, `App::open_start_menu` | raw `preflights.is_empty()` | `self.cost_review().is_none()` |
| `crates/squad-tui/src/guided.rs:318`, `:343`, `App::track_completed_contests` | raw nonempty/empty checks | `self.cost_review().is_some()` / `.is_none()` respectively |
| `crates/squad-tui/src/palette.rs:139`, `Palette::from_app` | Cancel availability from raw emptiness | `app.cost_review().is_none()` |
| `crates/squad-tui/src/palette.rs:444`, `App::palette_insert_blocked` | raw nonempty check | `self.cost_review().is_some()` |
| `crates/squad-tui/src/widgets/help.rs:110`, `HelpState::prompt_available` (used by `sync_prompt`) | raw nonempty check | `app.cost_review().is_some()` |
| `crates/squad-tui/src/widgets/help.rs:244`, `HelpState::from_app` | raw first plan | `app.cost_review()` |
| `crates/squad-tui/src/session_picker.rs:302`, `App::session_picker_event` | navigation refusal from raw nonempty check | Chooser owner should use `self.cost_review().is_some()` for this paid-review condition while retaining its separate active-work checks. |

Do not apply these substitutions to `Session` accounting or replay internals;
those consume authoritative ledger/protocol data rather than a UI projection.

Source references and public formatter visibility were checked directly. No
runtime verification of these proposed unowned replacements was performed.

unverified
