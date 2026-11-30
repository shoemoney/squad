# MCP costs, ordinary questions, sessions and resumed results

Checked on 2026-11-30 against `integration/v0.6.0` base `a713411`, using only
local synthetic providers. No existing `.env` files or real provider credentials were inspected.
Baseline reproductions used the clean integration checkout's built binaries at
that exact commit, plus `scripts/offline-room.sh --run` and its provider example.
The branch's integration tests drive a real JSON-RPC stdio MCP client.

## Findings and changes

| Report | Reproduced on this base? | Cause and disposition | Regression |
| --- | --- | --- | --- |
| Inflated estimates and reservations | Yes | The planner already shrinks rounds correctly. It prices all entrant slots at the most expensive eligible model, treats bounded bytes as tokens, assumes maximum outputs/reasoning, and reserves all repairs/replays. Runtime wrappers also fail to forward existing prompt-size estimates. Forecast the actual roster and learned token use; keep a separate upper bound; reserve a buffered initial pool and fund each full bounded attempt before it starts. | `expected_cost` unit tests, offline four/seven-member MCP tournaments under a $1 cap, refusal diagnostics, and rolling accounting tests. |
| No ordinary MCP question | Yes | Only tournament starts are exposed. Add `squad_ask` with durable previews and receipts, normal room replies, shared lifecycle tools, per-member results and targeted cancellation. No judge or elimination. | Ordinary-question MCP tests cover confirmation policy, chosen/all members, literal control characters, restart/retries/conflicts, expiry, replies, tight-budget refusal, and cancellation while another question completes. |
| MCP needs an existing session | No | The base already uses `sessions::select_or_create` for MCP. Preserve it and document it. | `offline_empty_directory_tournament_estimates_and_resumed_details` starts the subprocess with no data directory or session helper, reads its roster and completes work. |
| Resumed tournament answers inaccessible | No | The base restores tournament events and provides F7 details in the terminal card. A resumed MCP tournament exposes every answer and judge critique after F7; scrolling is available. Preserve that path and document F7, PageUp/PageDown, End and exact exports. | The same offline test restores saved events into `Session`, expands details, and checks every original entrant answer and critique and the displayed F7 key. Existing all-mode terminal-state tests cover the other modes. |

No startup screen, wizard, model picker or TUI render source was changed.

## Measured offline arithmetic

These are **synthetic fixture prices**, not a recalculation of the incident's
$4.05 estimate, $28.42 reservation or $0.67 paid charge. No paid run or historical
paid store was available or used. Four entrants are `member0`–`member3`; the full
seven-seat fixture roster is `member0`–`member5` plus Perplexity. The prompt is
`Propose a service` with an initially empty session.

| Entrants | Normal answers + judge calls | Old estimate | Old reservation / new worst case | New cold expected cost | New initial reservation | Synthetic charge |
| --- | --- | --- | --- | --- | --- | --- |
| 4 | 9 + 3 = 12 | $0.408907 | $3.323376 | $0.102235 | $0.153353 | $0.000540 |
| 7 | 27 + 6 = 33 | $5.294949 | $36.788508 | $0.544017 | $0.816026 | $0.001485 |

For `k` entrants, answers total `k + (k−1) + … + 2`, and judges total `k−1`.
Each answer has two attempts and each judge three, with one possible replay:

- Four: `9 × 4 + 3 × 6 = 54` permitted attempts. The old frozen maximum shares
  are $0.047137 for an answer and $0.090358 for a judge, so
  `36 × $0.047137 + 18 × $0.090358 = $3.323376`.
- Seven: `27 × 4 + 6 × 6 = 144` permitted attempts. Maximum shares are
  $0.299955 and $0.122038, so
  `108 × $0.299955 + 36 × $0.122038 = $36.788508`.

The old normal-pass estimate is also reproducible from the frozen bounds.
Entrant input bounds are `5409 + 9472 × (round−1)` bytes; judge inputs are
`47094 − 10560 × (round−1)` for four entrants and
`78774 − 10560 × (round−1)` for seven. The old estimator charges each byte
as one token. Member output allowance is 6,144 tokens, and the tournament
judge allowance is 12,288. Fixture members/judge cost $1 per million input and
$2 per million output tokens. Perplexity costs $3/$15 per million plus $0.018
search fee, and the old planner prices every seven-roster entrant slot at that
rate. Multiplying each round by its entrant count gives:

- Four old estimate: `$0.225577 answers + $0.183330 judges = $0.408907`.
- Seven old estimate: `$4.833249 answers + $0.461700 judges = $5.294949`.

The new expected answer/judge contributions per round are:

| Round | Four: answers | Four: judge | Seven: answers | Seven: judge |
| --- | --- | --- | --- | --- |
| 1 | $0.017700 | $0.017918 | $0.071649000 | $0.025838 |
| 2 | $0.020379 | $0.015278 | $0.079680857 | $0.023198 |
| 3 | $0.018322 | $0.012638 | $0.081623571 | $0.020558 |
| 4 | — | — | $0.077477143 | $0.017918 |
| 5 | — | — | $0.067241571 | $0.015278 |
| 6 | — | — | $0.050916857 | $0.012638 |
| Sum | $0.056401 | $0.045834 | $0.428589 | $0.115428 |

Thus expected totals are `$0.056401 + $0.045834 = $0.102235` and
`$0.428589 + $0.115428 = $0.544017`. Each round distributes its remaining
entrant slots equally over the original roster before scores are known;
it does not multiply every slot by Perplexity's higher price. Fixed fees remain
included. `settings.expectedSteps` preserves the exact unrounded contributions.

Initial reserve is `min(worst case, max(ceil(expected × 1.5 to micro-dollars),
largest frozen attempt))`:

- Four: `min(3.323376, max(ceil(0.102235 × 1.5), 0.090358)) = $0.153353`.
- Seven: `min(36.788508, max(ceil(0.544017 × 1.5), 0.299955)) = $0.816026`.

The 50% cushion covers modest forecast error without reserving every retry in
advance. It is not the safety guarantee: the complete reservation required
before each provider start supplies that guarantee.

The planner uses four bytes per expected input token and one quarter of the
visible plus supported reasoning allowance for cold output. Up to 32 completed
first attempts from this session's tournaments, for the same model and work
kind, are blended with three cold prior observations. Historical tokens are
repriced at the current catalog. A deterministic calibration test changes a
$0.000154 cold call to $0.000040 after observations, without changing its hard
reservation bounds. The real fixture regression also verifies a lower forecast
on the next run. The fixture's tiny fixed usage counters and fixed synthetic
charge are not evidence of real-world forecasting accuracy.

## Why the smaller reservation protects the daily limit

A forecast never authorizes unreserved provider spending. Before every provider
start, the serialized ledger prices the assembled prompt and complete allowed
output/reasoning, including request/search fees, and assigns that amount to the
attempt. If the pool is too small, the same transaction admits and funds the
difference, checking spent money plus every outstanding room reservation against
the current cap. A failed admission rolls back before the provider starts.
Retries and replays face the same gate. A tournament can stop at the cap after
partial work, instead of being rejected because its entire hypothetical retry
budget would not fit up front.

Runtime member wrappers now forward the existing assembled-prompt estimate.
Tournament judges estimate their frozen, blinded request, including repair
content. Tournament and ordinary-question history bounds count UTF-8 bytes,
rather than SQLite's character count, matching the dispatch estimator. Their fixed high reasoning allowance is used for planning and dispatch
even when the configured judge binding has lower effort. Other tournament
transition and scoring logic is unchanged.

Unknown started calls keep their shares across cancellation, day rollover,
restart and room clear. Late/duplicate settlement is idempotent. Regression
coverage verifies successful top-ups, failed top-up rollback, a lowered cap,
independent billing days, unknown holds after clear, and final settlement.
Existing dispatch tests cover concurrent starts against the same room budget.

Budget refusals preserve the canonical daily-max prefix and spent/required
reservation details, then add expected cost, reservation, limit and remedies: fewer or
cheaper members, shorter prompt/history, wait until tomorrow, or change
`SQUAD_DAILY_MAX_USD`. MCP preserves that diagnostic instead of replacing it with
a generic sentence. Confirmation never bypasses the cap.

## MCP schemas and semantics

New `squad_ask` uses the existing start schema, structurally unchanged for
`squad_tournament_start`:

```json
{
  "type": "object",
  "required": ["prompt"],
  "additionalProperties": false,
  "properties": {
    "prompt": {"type": "string"},
    "participants": {"type": ["array", "null"], "items": {"type": "string"}},
    "request_id": {"type": ["string", "null"]},
    "confirm": {"type": "boolean", "default": false}
  }
}
```

Omitted participants means all members; a question needs at least one, a
tournament at least three. The prompt is escaped as literal text. `request_id`
is validated as a UUID. The ordinary-question and tournament request namespaces
are separate. Conflicting retries return `IDEMPOTENCY_CONFLICT`.

Shared schemas remain `{run_id: string, confirm: boolean}` for confirmation,
`{run_id: string}` for status/result/cancel and `{}` for list/roster. Unknown
properties are rejected. Errors retain `{code, message, fix}`.

Question results include `kind: "question"`, status, participants, expected cost,
worst case, current reservation, work/usage counts, errors, and
`replies: [{member, status, reply, error}]`; unavailable replies remain nullable.
No judge is called. Preview/receipt storage and ordinary dispatch use the same
room writer. Pending questions hold no money; ordinary dispatch reserves every
permitted call before provider start. Their `reservedUsd` is the current hold;
tournament `reservedUsd` remains the initial plan hold and `worstCaseUsd` is a
separate full-plan bound. Room-wide current holds are in roster `dailySpend`.

MCP approval requires `--allow-self-confirm` after operator authorization.
Tournament previews can also be approved in the TUI; ordinary-question previews
are approved through MCP. Started question replies appear in the ordinary room
transcript. Expired approvals make no provider calls.

## Integration boundaries and remaining limits

- No `jury` parameter was added or changed. `StartArgs` field types and required
  fields remain unchanged. `squad_ask` has an independent `AskArgs` type, so a
  future tournament-only `jury` field cannot silently extend ordinary questions.
  Tournament changes are limited to cost preparation,
  diagnostic preservation and prompt-size forwarding. Its scoring, accepted
  ranking, elimination and transition code remains unchanged.
- New `QuestionStart`, `QuestionConfirm`, and `QuestionCancel` requests and
  `room_questions` storage support the ordinary-question lifecycle. The ordinary
  enqueue block was extracted without changing its behavior.
- This branch adds migration `0021_room_questions.sql`. The peer-jury branch also
  uses migration 0021; integration must retain both additive migrations and
  renumber the later one. Their changes concern different tables/indexes.
- Other contest modes were not cheap aliases: they have distinct selectors,
  continuation/acceptance steps or human-input contracts. They keep their
  CLI/TUI surfaces.
- Calibration is local to the current session and successful first attempts;
  it does not yet model historical retry probabilities or share observations
  across sessions. Cold estimates remain heuristic. Safety does not rely on
  their accuracy.
- The synthetic fixture does not model actual Perplexity billing in its reported
  charge. Fixed search fees are nevertheless included in price forecasts and
  dispatch reservations. No claim is made about paid-provider forecast error.

## Validation

Focused tests cover all four reports, accounting invariants and migration
preservation. Existing reservation tests still pin the full all-attempt upper
bounds; they now also verify the smaller initial-pool formula and refusal below
that pool, rather than requiring the old upfront reservation policy.

The first full candidate gate on `caebffc` exited 101 with 2,290 raw passes,
six failures and 11 ignores. Its failures exposed three old cost-policy/format
assertions, a feed test that drained after an arbitrary 100 ms rather than
waiting for committed publication, and two 90-second PRD recovery deadlines.
The feed test now uses its existing durable-history catch-up helper and retains
all delta, attempt, identity and ordering checks. The cost checks retain their
upper-bound and no-dispatch assertions alongside the revised policy.

Read-only snapshots during isolated PRD runs showed continued progress through
review, revision, must-haves and finalization when the old deadline fired; the
non-review sweep also passed unmodified in isolation. Only the longer PRD
recovery sweeps receive 180 seconds per execution. Terminal outcomes, immutable
rows, exactly-once completed work and balanced-ledger assertions remain intact.
No production PRD state machine, provider timeout, or spending limit was changed.
The corrected human-review sweep then passed all control/recovery assertions
in 294.97 seconds overall. The 15 reservation/feed/scoped-stop tests, 11 MCP
tests, 36 core unit tests and all-target Clippy also passed. Fresh external MCP
runs reconfirmed the cold figures above after the UTF-8 correction.
 The required final-head gate is run uninterrupted with twelve
build jobs and serial fixture tests:

```bash
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Gate exit code, final totals and head are reported in the delivery message.
Development/test debug information is disabled to reduce disk and memory use.
Only this branch is pushed; no tag or main push is part of this work. Build
artifacts are cleaned after validation.

## Files touched

- `CHANGELOG.md`
- `crates/squad-cli/src/mcp/backend.rs`
- `crates/squad-cli/src/mcp/mod.rs`
- `crates/squad-cli/src/mcp/types.rs`
- `crates/squad-cli/tests/mcp.rs`
- `crates/squad-core/src/room.rs`
- `crates/squad-core/src/router/bounds.rs`
- `crates/squad-core/src/router/expected_cost.rs`
- `crates/squad-core/src/router/mod.rs`
- `crates/squad-core/src/router/questions.rs`
- `crates/squad-core/src/router/stop.rs`
- `crates/squad-core/src/router/tournaments.rs`
- `crates/squad-core/src/runtime/judge.rs`
- `crates/squad-core/src/runtime/member.rs`
- `crates/squad-core/tests/contest_reservations.rs`
- `crates/squad-core/tests/mode_recovery.rs`
- `crates/squad-core/tests/room_feed.rs`
- `crates/squad-core/tests/tournament_scoped_stop.rs`
- `crates/squad-protocol/src/constants.rs`
- `crates/squad-protocol/src/requests.rs`
- `crates/squad-store/migrations/0021_room_questions.sql`
- `crates/squad-store/src/accounting.rs`
- `crates/squad-store/src/clear.rs`
- `crates/squad-store/src/schema.rs`
- `crates/squad-store/tests/daily_spend.rs`
- `crates/squad-store/tests/mode_migrations.rs`
- `docs/mcp.md`
- `docs/reports/r5-mcp-estimates.md`
- `docs/reports/r5-mcp-evidence.json`
