# Round 4: Perplexity default member

Worker branch: `ux/r4-p-perplexity`. All provider traffic in validation used the
loopback offline fixture. No real Perplexity call was made, no paid call was
made, and no real credential or `.env` was read.

## Roster and count changes

- `squad-protocol/src/config.rs`: seventh default `PERPLEXITY`, concrete slug
  `perplexity/sonar-pro-search`; exported the default list for the scripted TUI.
- `squad-agents/src/registry.rs`: seventh `perplexity` entry. Judge selection
  remains independent and defaults to Fable; `@judge` never joins the roster.
- `.env.example`, CLI `env-help.md`, doctor expectation and protocol example
  contract: `SQUAD_MODEL_PERPLEXITY`. Doctor and models enumerate the configured
  roster dynamically, so their implementation needs no separate hardcoded seat.
  Existing explicit environment rosters keep their configured membership; the
  README explains the one new line to add. No real `.env` was changed.
- TUI `session.rs`: FakeRoom derives its roster/slugs from protocol defaults
  and supplies seven scripted replies. Theme-render and composition fixtures
  use seven members; session-shell expectations include the added reply.
- TUI `ui.rs`: **one string only**, replacing “six minds, one room” with “many
  minds, one room”. No changes to production `composed.rs` or `app.rs`.
- Offline provider: six existing fixture members plus `perplexity`, its catalog
  pricing and restricted supported parameters, ordinary citations/search results,
  prompt-based structured-step dispatch, and actual-nick debate judge responses.
- README roster/vendor list, current Foundations/agent/product/hardening PRD
  contracts, default-model milestone contract, decision D56 and banner wording.
  Tournament's seven-seat example is 27 entry calls plus six judges. Historical
  measurements, old clips/reports, deliberately six-seat tests, and the six
  Census lens names remain historical or explicitly sized examples.

## Pricing and settlement

`squad-agents::resolver` already retains the raw catalog pricing object, so the
extra fee fields reach storage unchanged. `CatalogPrices` in
`squad-store::accounting` is shared by ordinary dispatch,
contest bounds and debate model freezing. It parses prompt and completion prices
and adds catalog `request` once per provider attempt plus `web_search` assuming
**one search per reply**. Retries/repairs reserve the fixed fees again. Every
first-attempt estimate and confirmation threshold therefore includes the fees.
The debate preflight explicitly discloses the assumption when fixed fees apply.

Listed malformed/null/negative/nonfinite fees fail with `COST_UNKNOWN`. A model
advertising `web_search_options` without a usable search price also fails closed.
Absent optional fees on a model without that search capability mean no listed
fee, preserving existing catalog behavior for other members.

Regression evidence:

- `catalog_fixed_fees_fail_closed_and_actual_receipt_settles_search_cost`:
  100 input + 200 output tokens at $3/$15 per million plus $0.002/request and
  $0.018/search estimates $0.0233; an actual $0.0413 receipt settles **$0.0413**,
  clears the reservation and leaves zero unknown calls. Settlement already used
  the provider's total; no token-only settlement recomputation was introduced.
- `planned_calls_and_repair_shares_include_fixed_fees`: three calls with two
  attempts and $0.020 fixed cost estimate $0.060 and reserve $0.120; missing
  search price is refused.
- `fixed_search_and_request_fees_cross_threshold_and_reserve_every_attempt`:
  two Perplexity turns add $0.040 to the estimate and $0.080 to reservations,
  crossing a threshold that the token-only plan would auto-confirm below.
- `fixed_fees_reserve_each_attempt_and_missing_search_price_refuses_start`:
  ordinary work refuses $0.039999 headroom, accepts $0.040000 for two $0.020
  attempts, and refuses missing/malformed search prices before provider start.

## Citations and contest capabilities

The transport previously ignored unknown SSE response fields. It now emits
unknown top-level extension fields as metadata, and the shared attempt runner
persists them in durable `usage.record.providerMetadata`. This includes
`citations`, `search_results`, and future extension fields. Known choices and
reasoning remain on their existing paths; private reasoning is not copied into
metadata. Ordinary replies append HTTP(S) citation URLs as a short `Sources`
list. Other work kinds, including Debate turns, retain citations in usage metadata
without changing their validated answer text. Structured replies keep metadata
separate from the JSON answer, preserving validation and repair semantics. Surfacing those citations in structured reports
would require passing the retained per-attempt metadata into each report/export
projection; that is not part of this change.

Perplexity advertises `structured_outputs` but no `response_format`. The wire
builder uses prompt-supplied schemas and local validation/private repair for this
model, as for the existing Anthropic prompt-only path. Member and judge requests
send no `tools`, `tool_choice`, or `stop`. Tune's bare executor has no structured
format/tool requirement. All contest adapters validate their schema locally;
Perplexity uses those existing rejection and repair paths. Offline seven-member
Rank proves the prompt-only structured path, and a debate with `@perplexity`
proves member/judge separation and verdict acceptance. No judge default changed.

## Cost examples

These were **measured ledger means**, not catalog-only projections:

- Ordinary: `(0.1655 + 0.0575 + 0.0447) / 3 = $0.089233…`, rounded to $0.09.
- Debate: `(2.8453 + 2.7778) / 2 = $2.81155`, rounded to $2.81, for exactly
  `@claude @openai`, ten rounds and the default judge.

Seven-member ordinary cost **needs a paid re-measure**. Scaling by 7/6 would
invent token counts and search behavior. The two-debater historical $2.81 example
remains labeled with its actual participants; adding a room seat does not add a
debater. README and `docs/costs.md` distinguish historical six-member evidence
from the new default roster.

## Ownership finding

The reserved `squad-tui/src/fx/palette.rs` still has six named palette slots.
It supports twelve fallback slots, so the seventh member renders, but Perplexity
uses the supplied roster slot rather than a canonical named slot. A widget that
passes a local debater index can therefore show a different Perplexity hue from
the roster. The polish owner should add `perplexity` to `MEMBERS` and review the
six-slot palette-anchor assumptions. This file was explicitly excluded from this
worker's edit territory and was not changed.

## Validation

The scoped TUI suite passed. Regenerated snapshots with `INSTA_UPDATE=always`
and reviewed all 29 existing snapshot diffs: 19 header-only changes and ten
composed views with the seventh roster row; the answer views also gain the
seventh scripted reply and move their bottom-following viewport accordingly.
Two scripted sentences replace stale “six” wording with “the”/“all”. No synthetic
cost numbers changed. Four new snapshots cover Perplexity debate/tug and verdict
at 80×24 and 140×42. All unrelated content differences were reviewed.

Real-app smoke used `scripts/offline-room.sh --run --confirm-usd 0` in private
`tmux -L r4p`, once at 80×24 and once at 140×42. The new optional launcher flag
holds a real preflight; its default stays at 100 synthetic dollars.

| Smoke check | 80×24 | 140×42 |
|---|---|---|
| Seven roster members visible, complete Perplexity nick | PASS | PASS |
| `@all` produces seven completed replies | PASS | PASS |
| `@perplexity` alone adds exactly one reply | PASS | PASS |
| Citation Sources list visible and retained | PASS | PASS |
| Preflight discloses `$0.018000/call`, one search/reply | PASS | PASS |
| Confirmed debate including Perplexity reaches verdict | PASS | PASS |
| Verdict totals/nicks fit; expanded scores align or stack | PASS | PASS |
| Tug bar and transcript identities (widget snapshots) | PASS | PASS |

The held live preflight had four calls (existing solutions, one scored round):
**$0.207216 estimate**, **$0.467368 reservation**. Its Perplexity call contributes
$0.018 to the estimate and $0.036 across its two reserved attempts. Both final
contests were `COMPLETED`, with two completed judge calls and zero failed work.
An initial debate request correctly hit `DEBATE_TOPIC_MISMATCH` after the direct
question changed only Perplexity's latest source topic; asking both debaters the
same question before retrying exercised the intended source reuse path.

Roster nick, transcript header, tug bar and verdict identity/numeric layout need
no production geometry fix at the requested sizes. Existing narrow detail views
scroll vertically. The expanded 80-column view's global footer can truncate its
last command when the “End: back to live” prefix is present; this is outside the
roster feature and is recorded for the polish owner alongside the palette finding.
The production UI change remains the single header string; `app.rs` and
`composed.rs` are untouched.

Plain terminal captures and the exact preflight/state/ledger receipts are in
`round-4-perplexity-evidence/`. Costs in those receipts are synthetic. No real
Perplexity call or seven-member paid cost measurement was made.

Final uninterrupted workspace gate: **exit 0**, **2,223 raw reported passes**,
**zero failures**, **seven existing ignored entries**. The raw total includes the
nested WAL child summary; excluding that duplicate gives 2,222 passes. The
ignored entries are six manual performance/RSS/release measurements and the PTY
subprocess entry point (exercised by its supervisor). No new ignore or weakened
assertion was introduced. Formatting and workspace/all-target Clippy with warnings
denied passed in this same uninterrupted command:

```sh
CARGO_BUILD_JOBS=12 env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The command, totals and every ignored-test reason are recorded in
`round-4-perplexity-evidence/gate-summary.txt`. The full local log is
`/tmp/r4p-gate.log`.
