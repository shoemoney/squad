# Human USD formatting inventory

Baseline audit at frozen head `3ba9f3101` (2026-12-04). The producer tables below describe that historical baseline; the implementation and final sweep sections supersede their former formatting details. The current picker sample uses Nearest, and the test-only scan helper uses the shared formatter.

## Product rule and shared home

One human formatter, with explicit `Up`, `Down`, `Nearest` display rounding:

- Zero and amounts at/above one cent: two decimal dollar digits after role-aware cent rounding.
- Positive amounts below one cent: two significant digits in ordinary decimal notation, never `$0.00`; e.g. `$0.0034`, `$0.000012`. Apply the same rounding direction at that finer display quantum. A carry across one cent becomes normal `$0.01`.
- Quotes, reservations, upper bounds and configured/raised ceilings: Up. Remaining/left/available funds: Down. Likely estimates and reported actual charges: Nearest.
- Unknown/nonfinite inputs keep the caller's existing unavailable/unknown words; never turn them into a zero price.
- This is display rounding only. Admission comparisons, reservation conversion, ledger integers, provider prices, frozen bindings, JSON/MCP numbers and logs retain their existing values.

Recommended shared module: `crates/squad-protocol/src/human_money.rs`, exported from protocol `lib.rs`. Every affected crate (`squad-store`, `squad-core`, `squad-tui`, `squad-cli`) already depends on protocol. Putting it in core creates a store→core cycle; putting it in store would require TUI's new production store dependency. Protocol already owns `human.rs`, so a small pure presentation helper is consistent with the existing graph. No new crate/dependency is necessary.

Suggested API: one canonical formatter with explicit rounding, plus integer-microdollar and f64 entry points into the same rendering algorithm. Preserve integer precision for ledger input; do not make stored microdollars round-trip through f64. Do not force sub-microdollar f64 estimates through ledger conversion (that could erase a positive quote). Return an optional/result value for invalid input so existing caller vocabulary survives. Do not create separate TUI/CLI implementations.

Boundary checks: 0; 0.0034; 0.000012; 0.003456 in all three modes; a value immediately below a cent carrying to a cent; ordinary 0.34/1.25/18.84; 3.5246 Up→3.53; exact-cent floating inputs; huge finite values and tiny positives. Geometry/receipts must measure the actual formatted strings, retaining all current no-split/no-hidden-approval rules.

## TUI producers

Paths below are relative to `crates/squad-tui/src`. Roles describe fresh display text, not mutations of stored quotes.

| File / function / current line | Human surface and semantic role |
|---|---|
| `widgets/preflight.rs` `PreflightView::text_with`, 359 | Native quote: estimated→Nearest, reservation→Up, session remaining→Down; currently fixed6. |
| `widgets/preflight.rs` `approval_reason`, 102 | Confirmation-limit ceiling→Up; currently raw `{limit}`. |
| `app.rs` `App::acknowledge(FollowupQuote)`, 916/921 | Saved-result follow-up title: likely→Nearest, at most→Up, session remaining→Down; currently fixed6. |
| `app.rs` same branch, 967 | Paid option's `at most` price→Up; currently fixed6. |
| `app.rs` same branch, 975 | Confirmation-limit ceiling→Up; currently raw `{}`. |
| `paid_disclosure.rs` `render_followup`, 320 | Displayed quote's likely→Nearest, reservation→Up, remaining→Down; currently fixed6. Must agree with App's menu copy. |
| `guided_chain_review.rs` `render`, 300/304 | Whole path reserve→Up; available session funds→Down. |
| `guided_chain_review.rs` `render`, 312 | First tournament likely→Nearest, at most→Up. |
| `guided_chain_review.rs` `render`, 325 | Whole path worst case→Up, available funds→Down. |
| `guided_chain_review.rs` `render`, 384 | **Both** first-pass bound and all-attempt bound→Up. Preserve the restored upper-bound meaning; do not treat the first-pass bound as likely. |
| `widgets/help.rs` `HelpState::from_app`, 274 | Paid review help: expected→Nearest, upper bound→Up, session remaining→Down; currently fixed6. This is newly expanded ownership only if root authorizes that file. |
| `widgets/budget.rs` `money`, `usd`, 91–101; `DailySpendView::labels`; `render_effect` | Current duplicate micro formatter: positive sub-cent fixed6, everything else truncates to cents. Calls need roles: actual→Nearest, pending→Up, max→Up, remaining→Down. Includes normal, compact and refusal widget strings. |
| `session.rs` `DailySpendView::label`, 44–64 | Room/too-small accounting projection calls budget::usd uniformly; must supply separate actual/pending/max/remaining roles. Only this function is owned; no `Session::reduce`/data changes. |
| `fx/meter.rs` `money`, `Spend::labels`, `Meter::render`, 42/62/166/182 | Second duplicate formatter truncates every amount, including positive sub-cent to zero. Actual→Nearest, max→Up, pending→Up. Animation-only cells may remain graphics, but stable human financial text uses the shared helper. |
| `widgets/participants.rs` `ParticipantView::lines`, 197 | Reported session member cost→Nearest; currently fixed6. |
| `widgets/participants.rs` `compact_rows`, 287 | Same reported member cost→Nearest; currently fixed3. |
| `recovery/ordinary.rs` `accounting`, 118 | Known billed charge for failed work→Nearest; currently fixed6, unknown remains `unknown`. |
| `now_what.rs` `App::choose_now_what`, 2426 | Cached remaining-funds line→Down; currently fixed2. This source is another owner's area unless root expands ownership. |
| `wizard.rs` `reply_price_hint`, 27–32 | Sample reply quote→Up; currently switches `under $0.001` / fixed3. Called by selected member detail and `paid_reply_total`; all use shared helper after change. |
| `wizard.rs` `Picker::help`, 674; `render_themed_with_judge`, 1191 | Sample reply price range, both endpoints displayed quotes→Up; currently fixed5. |
| `wizard.rs` `paid_reply_total`, ~1435 | Aggregated ticked reply quote goes through reply_price_hint→Up. Do not change the aggregate numeric price or roster class. |
| `free_quota.rs` `content`, `render` | Passes through the core-produced paid continuation quote; no independent numeric formatter. Its `money_width` only measures tokens. Update producer, retain its visibility/resize guards. |
| `now_what.rs` `price_preview`, `price_for_targets`, `mode_price_preview`, 277–340 | No current numeric formatting: return `free`, `priced when you start`, or `quote at start`. Do not accidentally introduce unapproved provider/estimate work here. |

R6 pending scope patch `/tmp/room-limit-scope-r6.patch` currently calls budget::money without roles. Rebase that patch onto the shared helper: prefix/scope/free/reached wording and protected geometry stay, but its amount strings must use actual Nearest / reservation Up / max Up / remaining Down. Its prepared tests live in stash `27e508de^3`. Those tests contain old exact-six tiny-price literals; rebase them to the new product examples/role expectations, and recheck the80-column compact row with the actual new formatted widths. In particular, padding a one-significant-digit microdollar to two significant digits would add a character per field; do not assume the old78-cell row length still holds.

## CLI human producers

Paths relative to `crates/squad-cli/src`.

| File / function / current line | Human surface and semantic role |
|---|---|
| `output.rs` `Output::preflight`, 217 | **Only the non-JSON branch**: expected→Nearest, reserved→Up, remaining→Down. Current fixed2 can erase sub-cent money. `json!(preflight)` remains unchanged. |
| `diagnostics.rs` `accounting`, 8/15 | Doctor accounting: actual→Nearest, reserved→Up, effective max→Up; currently fixed2. Known zero remains $0.00. |
| `doctor.rs` `run`, 110 | Human `daily max USD` currently raw `{}`→ceiling Up. **Do not** alter `environment_lines` / raw environment-copy values around486: those are executable/configuration values, not rounded money labels. |
| `send.rs` `execute`, 521 | Non-JSON known usage total→Nearest, currently fixed6. JSON `knownCostUsd` stays raw. |
| `send.rs` `reservation_diagnostic`, 641 | Known already-spent amount→Nearest, currently fixed6; main required/left/max refusal delegates to store `daily_max_text`. |
| `plan.rs` `run_until`, 85 | Non-JSON chain known usage total→Nearest, currently fixed6. |
| `catalog.rs` `prove_with_progress`, 342 | Proof authorization ceiling (`max_usd` bounded by session limit)→Up; currently fixed6. Preserve numeric decrement/comparison policy. |
| `catalog.rs` `prove_with_progress`, 444 | Recorded proof usage total→Nearest, currently fixed6. Generated catalog JSON merge patch remains unchanged. |
| `wizard/scan_plan.rs` `ScanPlan::consent`, 115–122 | Paid scan at-most quote→Up; displayed configured budget ceiling→Up. Current cent ceiling is presentation-only local `bound`; route through shared helper without changing `bound_usd` authorization. |
| `wizard.rs` `paid_scan_estimate`, 2456–2483 | **cfg(test)-only legacy helper**, not a production screen. Fixed2, manual cent ceiling. Update test-only text only if retained tests require shared vocabulary; do not mistake it for live scan consent. |
| `sessions.rs` `Navigation::list`, 1548 | TUI Session picker's recorded total cost→Nearest; currently manually prints integer microdollars with fixed6. Session JSON `cost_micros` stays exact. |
| `onboarding.rs` static Sonar notice, 159 | Literal per-request fee $0.018 and per-million token rates $3/$15; not a dynamic formatter. If all numeric human prices are canonicalized, use shared helper for these display constants, leaving policy/rates untouched. |

`models.rs` lists FREE/PAID labels from pricing metadata but does not render dollar amounts. Catalog model list is also FREE/proven text; live prices are in the proof/scan/reply paths above.

## Core/store human text producers reaching both clients

These are human `Text`, error/recovery labels, system notices and readable exports. Changing formatting must not alter their numeric metadata or recompute ledger admission. Saved historical text/authority is never rewritten in place.

| Path / function / current line | Role and use |
|---|---|
| `squad-store/src/accounting.rs` `refusal_usd`, 185; `daily_max_text`, 196 | Existing shared refusal: required→Up; left→Down; configured max→Up. Current helper correctly preserves normal two decimals but fixed6 for tiny values. Replace duplicate algorithm with protocol formatter. |
| Same file `admit`, ~133–177 | Refusal passes required/remaining/max through refusal_usd with ceil/floor/round; use shared roles, retain all checks. |
| Same file `preview_refusal`, 211–218 | Expected→Nearest, reservation→Up, limit→Up; currently fixed6. |
| Same file `held_budget_text`, 220–227; `preview_refusal_with_held` | Held reservation→Up; available now→Down; currently fixed6. |
| `squad-core/src/router/budget_recovery.rs` `followup_budget_recovery`, 79/92/119 | Required quote→Up, left→Down, configured/suggested max→Up; currently manual ceil/floor and fixed2. |
| `squad-core/src/router/prd_recovery.rs` `prd_recovery`, 286/306/356/376 | PRD maxima/required quote and suggested raised limit→Up; available funds→Down; currently fixed2. |
| `squad-core/src/router/tournaments.rs` `prepare`, 550/572 | Fitting roster forecast→Nearest; reservation→Up; shorter-plan forecast→Nearest; currently fixed4. |
| `squad-core/src/router/bounds.rs` `Priced::cap_warning`, 687 | Likely→Nearest, uncapped maximum→Up, **remaining-budget cap→Down** because it is available capacity. Current fixed2. |
| `squad-core/src/router/free_quota.rs` `paid`, 308 | Retained-contest full-call-bound quote→Up; currently fixed6. This is the TUI quota-pause price source. Keep quote ID/mapping/raw micros/fingerprint intact. |
| `squad-core/src/router/mod.rs` `process_request`, 615 | New limit override notice→Up; currently fixed2. The `DAILY_LIMIT_OVERRIDE:{day}:{limit}` code is machine metadata and must remain exact. |
| `squad-core/src/orchestrator/driver.rs` `freeze_plan`, 529 | Request/search fixed fee per call→Up; currently fixed6 in human warning. Preserve frozen model fees and plan prices. |
| `squad-core/src/export/tournament.rs` `render`, 62 | Readable setup/planned calls: estimated→Nearest, reserved→Up; currently fixed4. |
| `squad-core/src/export/result.rs` `compose`, 2554–2561 | Readable saved result Cost→Nearest; currently fixed2 for ≥$1, fixed4 below. Raw ResultMeta cost unchanged. |
| `squad-core/src/router/bass_ackwards_prd.rs` `full_document`, 1796 | Readable PRD-stage provider-reported cost→Nearest; currently fixed6. Keep reconciled `cost_micros`, attempt usage and source metadata exact. |
| `squad-core/src/export/negotiate.rs` nested `section::prose`, 26 | **Domain negotiation price limit, not provider spend**: currently fixed2 with a dollar sign. It is a human USD amount; shared presentation is suitable, with Up if it is an upper monetary limit. Do not touch offer validation or generic non-money numbers. |

## Explicit exclusions and contract boundaries

- Machine JSON preflights, `usage.total.knownCostUsd`, session index `cost_micros`, event payload numeric usage, MCP estimates/bounds, catalog pricing, accounting SQL and diagnostic/log numeric fields are not formatting migration targets.
- MCP-only `squad-cli/src/mcp/backend/modes.rs:577` formats bound/max as fixed6 in a protocol diagnostic. The user explicitly says MCP unchanged; retain it. `squad-tui/src/help/mcp.rs:76` is a literal pattern matching that exact diagnostic, not a live human amount renderer; retain matching compatibility.
- `squad-protocol::human::label` is a generic value renderer, not currency-aware. Do not globally turn every number into money.
- `$tournament`, `$name` mode syntax, `${setting}=...` recovery command text, shell/config examples such as `SQUAD_DAILY_MAX_USD=5`, JSONPath `$.field`, and `$0` wording for explicitly free choices are not independent numeric formatters. Preserve executable/configuration values.
- Non-money fixed decimals in verdicts, tune scores, voting margins, percentages, tokens/sec and effect score counters must not be converted.
- Human error/notice strings can flow through persisted events and MCP errors, but this request concerns their fresh human text producers; preserve all numeric machine fields and existing saved authority. No regex rewriting of historical log/event text or arbitrary provider/model output.

## Regression provenance

- `55157294d` (`fix: 👁️ require fully displayed prices before paid approval`) widened native preflight4→6 decimals and guided quotes2→6 during the visibility fix. Its changelog/report says all quote money uses six decimals. That was an over-broad display decision, not required by the no-clipped-price rule.
- `138f7ee28` (`fix: 🧾 name session limits and complete paid quote disclosure`) widened follow-up App/menu and paid_disclosure to fixed6. In App it changed `Likely ${:.2}; at most ${:.2}` to six decimals and removed `(reserved *100).ceil()/100` from the label. This directly explains `stage_admission.rs:890` expecting `Likely $0.34; at most $1.25` while the app emits six decimals.
- `7f846b64a` (`fix: 💵 preserve sub-cent amounts in spending refusals`) introduced store refusal_usd only for **positive sub-cent** values, retaining normal two-decimal conservative rounding. It did not cause the normal-price regression, but its tiny formatting now needs two significant digits per the new ruling.
- Store `preview_refusal` fixed6 text predates this lane (`caebffcae`, MCP cost forecasting); do not attribute every six-decimal string to the recent F7 change.

The valid normal-price red should stay a red until the common formatter is applied. Do not change protected stage-admission/PTy assertions to accept the regression. After both frozen gates finish, add formatter unit tests plus role-aware screen tests at80x24/120x36, update intentional human snapshots, and verify raw machine outputs remain identical.

Implementation checkpoint: all audited TUI/CLI dynamic human amounts and nonrecovery
Core/Store producers now delegate to protocol::human_money. Recovery producers and
truthful held-funds/scope copy are completed in the subsequent truth commits. Raw historical help observations
remain exact data; reference() formats their displayed endpoints. Static free-price
labels use $0.00. Integer ledger inputs stay integers. The legacy session header
recovers its already-integral ledger microdollars before directional formatting;
generic quote formatting does not epsilon-snap an amount across a price boundary.

Retained exclusions: MCP-only diagnostics and their matching help patterns; JSON
number serialization; numeric logs/configuration values; raw historical study data (formatted at display); literal CLI
flag/configuration examples and authored static policy descriptions. None is a
second live numeric formatter. No saved event/log text is rewritten.

## Final truth-copy sweep

Recovery producers now use the same formatter. Core/Store/CLI available-funds
notices subtract active holds before Down display; raw ledger fields and admission
arithmetic are unchanged. Room rendering reuses the guarded integral-microdollar
conversion before shared formatting, preventing a binary-float truncation from
understating a ceiling. No second production human numeric formatter remains in
the terminal app or CLI outside the explicitly retained machine paths above.

Authored static policy prose is retained rather than treated as a numeric
formatter. Two canonical-display suggestions remain with the help text owner:

- `crates/squad-tui/src/help/content/panels.rs:6`: replace the first sentence with
  `FREE models cost $0.00.`; retain the rest of that summary unchanged.
- `crates/squad-tui/src/help/content/panels.rs:15`: exact suggested sentence:
  `Set SQUAD_DAILY_MAX_USD before starting Squad; 0 allows free models only. The default is $150.00 per local day in each session. Other tools using your OpenRouter key are not counted here.`

CLI argument examples/rate descriptions and MCP schema prose retain authored
literals; they perform no numeric formatting. Configuration numbers in flags,
JSON, logs and copied technical examples retain their exact source values.

The cfg(test) `paid_scan_estimate` helper now also uses the shared formatter; its earlier inventory classification is historical, not a retained exclusion. Its missing-catalog one-microdollar case is tested explicitly.
