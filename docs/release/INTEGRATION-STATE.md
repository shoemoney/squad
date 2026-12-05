# Squad 1.0 integration state — 2026-12-04

## Published head

Main and `release-1.0.0` both equal `0dd4b95f5`. Exact local qualification:
4,884 top-level passed, zero failed, 17 ignored; formatting, strict workspace
Clippy and all four same-head scripts passed. Fresh supplied-binary CLI proof:
54 cases and 388 feature rows passed, two Windows rows not applicable, no failed,
unrun or gap CLI rows. Another 447 non-CLI rows belong to their own suites.

Both nine-job platform runs are green:
[trunk 47340246490](https://github.com/shoemoney/squad/actions/runs/47340246490)
and [main 47345822583](https://github.com/shoemoney/squad/actions/runs/47345822583).
The coordinator fast-forwarded main; the integrator never pushes main or tags.
The earlier Linux-shard push hold has cleared. **No new trunk push is authorized
until the coordinator gives the word for the repaired words candidate.**

## Exploratory gate 26 — not a qualification

Pinned source `3ba9f3101513da1ca0816c255b40b4192112bb72` already contains trunk.
Its owner froze source while both pinned gates run. The root service
`squad-batch26-3ba9-pathfixed` runs the exact standard gate to completion:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Formatting and Clippy passed. The full test run completed at14:46:50.569634 UTC:
5,082 passed,4 failed,17 ignored, across482 target blocks. All seven crates and
doctest groups completed. The known long workflows both passed. Do not treat
this red exploratory result as qualification or re-run it unchanged. Gate output and exit receipts survive process
restarts under `/data/cache/targets/rc09/integration-logs/v1-batch26-gate*`.
The first launcher exited 127 before Cargo because its PATH omitted Cargo; that
bootstrap failure is archived separately and is not a product/test failure.

The four observed reds are the two newly exposed PTY expectations, one product
price-format regression and the owner-owned stale golden:

- `patch_cutoff_models_default_preserves_findings_then_nancy_resume_saves_prd`:
  saved-paid consent row now has a deliberate recommended marker.
- `resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop`:
  an unfunded quote correctly selects Back; the test must use displayed explicit Y
  to exercise the core budget refusal.
- `every_followup_mode_distinguishes_authoritative_quote_approval_from_sample_prices`:
  six-decimal whole-cent human prices are a product regression by coordinator
  ruling. Its two-decimal assertion at line 890 is unchanged.
- `guided_complete_prices_and_controls_share_supported_frames`: the owner's
  `guided_full_price_80x24` golden predates the restored upper-bound labels. It
  refreshes with the formatter; root did not regenerate it.

The `m6_setup` and `ux_r5_install` tests passed here. Their dev2 failures are the
stray-musl-loader host condition, separately assigned to the release-scripts
owner as a dual-loader installer defect, not a words regression or timing baseline.

## Words successor and repair branch

The three initial product repairs are present in the exploratory source: stage
bound labels, narrow picker information and superseded Patch recovery. Independent
review found the replacement-seat label still depends on temporary Presence and
vanishes on reopen/resync. The owner fixes that durable projection and the price
formatter after the pinned gates. **Qualification waits for that newer product
head, not merely 3ba9 plus fixture adaptations.**

Human display rule: whole cents use two decimals; ceiling up, remainder down,
estimate nearest. A nonzero sub-cent price shows its first two significant digits
and never $0.00; one micro-dollar remains $0.000001. Machine prices, micro-ledger
values and authority fields retain exact precision.

`origin/wip/batch25-reservation-repair` contains the intent-backed test repairs
and [per-cause matrix](../reports/v1.0.0-batch25-integration/matrix.md). New PTY
adaptations are separate commits `18be8d6d0` (cause 519ae4f88) and `be8d5e1a6`
(cause 1ee7c8516, dispatch affbb73d2/96eea3328). They retain money, identity,
provider, recovery and deadline guards; the owner reruns those two PTY cases on
the successor. Six whole-cent expectation sites and the exact later reconciliation
are inventoried in the matrix. Do not change more code until the formatter lands;
use literal independent expectations, never the product formatter in tests.

Independent review 5cfa14b70 cleared the earlier adaptations while explicitly
establishing no repaired runtime pass. Interrupted gate 25 had 24 observed reds;
29 later core targets and all protocol/store/test-support/TUI tests never ran.
Its target-start ledger is retained. Gate 26 is the first complete attempt to
exercise those groups; do not confuse its progress with gate 25 evidence.

## Focused literal reconciliation and next qualifying candidate

Formatter9499088a3 is on the intermediate words heade4b763f7e. Root repairs
b11ce3eeb and3288fdecc reconcile literal human prices, with strict complete-token
checks, independent native Nancy rounding and no change to machine values.
Focused union2fbd19fa2 passed27 tests: stage7, Survey16 and scoped Tournament4.
This is not a qualifying workspace gate. The inherited Nancy Run default follows
the estimate at the $2 UI threshold; the admission batch must compare the ceiling
and intentionally flip that default to Back. The words formatter leaves it alone.

The next qualifying tree is trunk0dd + the FINAL words head (not yet supplied)
+ root repairs + reviewed `fix/v1.0.0-flow-followups`2a5036e56. That lane restores
the negative human quota assertion and removes an obsolete paragraph from
scripts/e2e/README.md. Reviewd518cde12 section3 found it sound. No gate until the
coordinator supplies final words; no trunk push without its explicit word.

F6d554061f5 is near-ready but held for process-kill tests, trunk merge and owner
finality. Store17965ca38, saved documentse090b6961, never-guessebaefb6a2,
help-truth0b48db51b, error-messages14681fdeb, free-quality12ed21110,
PRD129626c87, release-scripts01c8fec93, flake959544645 and plain5d3e43531
are not ready and must not be prepared. Speed93d1083ce has a favorable static
read, but awaits its owner's second pass and final head. Core and one-admission
remain held as before.

## Required pending money/data stack

- `fix/v1.0.0-spend-admission` is superseded and must not be prepared. Its fourth
  review still found regeneration losing the free choice and older receipts
  undoing later settlements.
- `fix/v1.0.0-one-admission` is the future money head: one shared core function,
  with TUI, CLI and MCP callers. Await reviewed wiring and the cleared combined
  stack; the initial unwired function alone is not a product fix.
- Store recovery-copy and schema-28 dependencies remain required before unified
  paid-stall/quota code. Version 28 also narrows the live Tournament seat index.
- Core paid/quota branches are one unit at `26bc366b5`, verified on both remote
  refs. It includes review-four repairs (Workflow31 and six-package Clippy green)
  and the additive held-work API (core19/protocol2 and five-package consumer
  Clippy green). The report preserves native crash/dispatcher limits; no workspace
  or independent clearance is claimed. Held facts, selected-job quotes and scoped
  cancellation are ready for the terminal caller lane. Unsupported work-scoped
  paid mapping refuses pending one-admission. The unit still contains held Spend4dea;
  wait for reviewed one-admission and Store15d/beta-fixture8b69 inputs.
- Store robustness remains held for export overwrite, crash cleanup and writes
  before newer-format refusal. Do not claim recovery copies or migrations have
  shipped until the stack is merged and qualified.
- Stacked billing notices, held allowance, upgrade notice and retired chooser
  remain with their owners pending checked parent APIs.

## Other pending lanes

| Lane | Remaining requirement |
|---|---|
| Words and wick blind-review r2 | Durable replaced-seat projection, truthful money format, fresh-Press/Enter ownership and complete drawn-price authority. Merge words first, then reconcile wick r2 deliberately. |
| MCP surface | Ownership, modern HTTP read-to-end, expiry cancellation, bounded scrubbed output and supplied-binary tool coverage. Await independent clearance. |
| F6 deletion/recovery | Partial-deletion truth, retry destinations and saved recovery must remain safe. |
| Saved documents | Shared TUI/headless builder, precise costs/attribution, original source retained; body has no raw IDs, one final Reference command reopens the session. |
| Catalog | Hueb owns the branch; root must not push it. Retired setup scans, durable bindings and unpriced paid refresh writes await follow-ups. |
| Free PRD finalization | Preserve rejected material and bound the whole chain; real acceptance after repair. |
| CLI contract and coverage | Real behavior assertions, exact source/helper identity, truthful JSON/quiet/exit policy; no stale PASS reuse. |
| Question-first quote | Check new jobs plus follow-ups and reconcile Router/pick changes with the core unit. |
| Help truth and error messages | Outstanding false/dead claims, boundary bypasses and nested raw errors await owner checks. |
| Installer/release verifier | Shipping observations, policy/source identity, unique rows, exit-status and actual Linux/Mac contracts; dual-loader host defect routed separately. |
| Flake hunt | Pushed receipt-ready test/CI-only scope required for proposal. Current pushed tree includes production files; newer cleanup/receipt not yet accepted. Preserve deadlines. |
| Final docs sync | Merge last, after feature facts settle; schema-28 lines stay pending until shipped. |

Guided r10b and complete CLI proof already in published 0dd do not qualify the
remaining lanes. Main and beta integration remain under coordinator control.
Interactive plain mode and Linux ARM64/musl stay outside 1.0 unless authorized.

## Resource and finish rules

One Cargo command at a time under `/data/cache/targets/squad-dev3-cargo.lock`,
eight build jobs, unchanged test deadlines. The core owner's next reserved turn
starts only after gate 26's matching completion receipt and actual release plus
60 seconds; five usable minutes, with active commands allowed to finish. Root has
no automatic post-gate script phase. Notify the owner before any next root Cargo
and honor its actual release plus cooldown. Do not inspect process argv/env or
credentials. Root uses offline fixtures and makes no live provider calls.

Final candidate needs all required money/data/key/approval findings closed;
zero GAP and zero unexplained expected failures in three coverage tables; all
19 real free modes, paid chain and stranger first run on that exact candidate;
clean Linux/Mac installs; independent reviews; exact gate and all platform CI.
TUI currently retains 11 honest gaps. Two Run13 Nancy retry triggers remain
unexercised unless a later explicit receipt covers them. Use the qualified bump
script for 1.0.0 only at the final candidate. Delete only owned targets/worktrees
at completion, preserving evidence. Never push main, force-push or tag.

Overall release readiness: unverified.
