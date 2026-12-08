# Contest-ready models

Implementation source: `dcfd3d7ce8560d64d736856595675ee39475e108`, branch
`feat/v0.8.0-proven-models`, based on `origin/integration/v0.8.0-rc1`.
All generations in verification used loopback fixtures. No real provider calls or
real credentials were used. No Squad release, main push, force push or tag was made.

## 1. Contest-ready check

After reachability, a bounded two-entry ballot probe validates the production
`TournamentJudgeResponse` schema, exact A/B label permutation, integer scores
from 1 through 10, and nonempty single-line critiques. A strict first answer is
ready. A valid object extracted from surrounding text, or a successful single
repair reminder, is shaky. Unusable output or a transport timeout is not ready.
The transport bounds queueing plus the request; an unchanged transport failure is
not retried.

The endpoint/credential-scoped `model-ping.db` also stores readiness under a
separate catalog/probe-version namespace, keyed by concrete model ID. Each result
contains its version, timestamp, status and reason; all statuses expire after seven
days. Forced checks bypass the cache. The offline tests cover strict, extracted,
repaired, unusable, cached, expired and forced outcomes.

Free probes have zero cost. Paid readiness calls run only inside explicit scans;
ordinary startup reuses paid readiness without introducing another paid call.
The approved paid scan estimate includes both possible readiness calls at their
input/output bounds. Calls reserve and settle through normal startup accounting.
The free and paid picker captures below show the ready/shaky outcomes.

## 2. Catalog proof

`schema_version: 1` remains compatible with old clients, which ignore the additive
`proof_version: 1` and per-model `proven` fields. New clients accept old catalogs;
an unsupported proof version suppresses proof while retaining presentation hints.
Proof contains ballot, attack, ruling and revise booleans plus a YYYY-MM-DD checked
date. Four passes and a valid date are required for the proven label. The daily
catalog updater preserves proof for paid models while their exact IDs still exist.

`catalog prove` runs four independent, strict probes through the configured real
transport: tournament ballot, Blow it up attack, Blow it up ruling, and Negative
Nancy revision. Validation uses the production schema decoders and applicable
semantic checks. No permissive extraction earns full catalog proof. The command
prints a result table and an RFC 7396 JSON merge patch without editing catalog files.
[Captured CLI proof](catalog-prove.txt) shows all four checks and the generated patch
against the offline provider. Paid proof requires `--max-usd`; conservative per-model bounds prevent dispatch when
it cannot fit. The normal accounting store keeps reservations and receipts and
checks the daily limit. Uncertain paid accounting stops further dispatch. Progress
and Ctrl+C cancellation are visible while the command runs.

**Seeded models: none.** No repository evidence located establishes all four
current contracts for one real model. The [live smoke](../../live-smoke-2026-11-25.md)
establishes chat, a scored debate and a degraded survey, not these four contracts.
The [peer-jury report](../peer-jury-evidence/report.txt) explicitly uses synthetic
provider responses and disclaims real model-quality proof. The current demo
recordings are also documented as offline fixtures in [demo.md](../../demo.md).
Those sources cannot justify marking a current free or cheap model proven.

Owner-side commands, using the owner's usual configured provider/key:

```bash
# Zero paid spend; prove the current free inventory.
squad catalog prove --free

# Recommended: includes free models and currently cheap paid models, capped at $0.25.
squad catalog prove --cheap --max-usd 0.25
```

Cheap means the combined catalog text cost of one million input plus one million
output tokens is at most $2. Named models can instead be supplied as positional
IDs with a budget. Review the generated patch, then apply it to both `catalog.json`
and `crates/squad-agents/src/catalog/builtin-catalog.json`. The owner may instead
keep the local readiness results, or leave the catalog unchanged.

## 3. Picker and wizard

Proven or ready models precede shaky and not-ready models. The default ticked
roster is capped at the configured default of seven; explicit selection still
allows twelve. Approved paid scans preselect ready paid models too. The header
counts proven models in the displayed inventory. Shaky rows and the persistent
one-line warning say “may fumble contests; fine for chat”. Not-ready models are
folded under their own heading. `e` expands expert selection; the selected detail
names the reason, and leaving expert mode unticks not-ready models.

With fewer than three ready models, labelled choices offer ready-only, include
shaky, add a paid key, or leave. Ready-only is preselected when possible; otherwise
the available shaky or key recovery is preselected. `Enter` uses the default,
letter keys choose directly, and Esc/q leaves. `e` opens the expert picker even
when every model is not ready. Explicit Retry scan bypasses the cache and waits
for renewed approval before any paid checks.

## 4. Admission

The TUI queue intercepts typed and saved-result contest starts. Tournament,
debate, Blow it up, Negative Nancy, Patch and PRD are covered by tests. A roster
containing cached not-ready members opens a confirmation naming them and explaining
that the contest may stall or end early. Swap is preselected; Run anyway and Cancel
remain visible. Swapping preserves the request and replaces only affected member
identities with distinct ready roster members. If none are available, it opens the
model picker. Chat is not intercepted. Enter, direct keys, Escape and Ctrl+C retain
usable end states.

The minimal integration hooks outside wizard/scan code are App state/queue/event
handling, the UI overlay, and cached readiness initialization in `room_adapter`.
No contest engine, result-menu, status-row or Negative Nancy view code was changed.
The sole MCP-file change initializes the added optional readiness field in an
existing test fixture; its production path is unchanged. The catalog-maintenance
script has the small paid-proof preservation hook described above.

## 5. Inspection and documentation

`models` appends readiness to each cached roster row; doctor includes that same
inspection. Neither command sends readiness generations. Missing or expired
readiness is shown as not checked. [Captured models output](models.txt) and [doctor output](doctor.txt) show the readiness
column; the captured doctor reports Overall: PASS. Catalog output marks complete proof. CLI help,
README first-run/models sections, the catalog guide and the 0.8.0 changelog explain
the distinction between proven and ready.

## Captures and inspection

All eight captures were visually inspected. They are exact Ratatui TestBackend
cell captures, rasterized by `render-captures.py`, with synthetic model IDs and
prices. They demonstrate layout and choices, not real provider behavior. Cell JSON
and plain text are saved alongside each PNG.

| State | 80×24 | 140×42 |
|---|---|---|
| Free picker | [PNG](captures/80x24-free-picker.png) · [text](captures/80x24-free-picker.txt) | [PNG](captures/140x42-free-picker.png) · [text](captures/140x42-free-picker.txt) |
| Paid picker | [PNG](captures/80x24-paid-picker.png) · [text](captures/80x24-paid-picker.txt) | [PNG](captures/140x42-paid-picker.png) · [text](captures/140x42-paid-picker.txt) |
| Fewer than three ready | [PNG](captures/80x24-fewer-than-three.png) · [text](captures/80x24-fewer-than-three.txt) | [PNG](captures/140x42-fewer-than-three.png) · [text](captures/140x42-fewer-than-three.txt) |
| Admission confirmation | [PNG](captures/80x24-admission-confirmation.png) · [text](captures/80x24-admission-confirmation.txt) | [PNG](captures/140x42-admission-confirmation.png) · [text](captures/140x42-admission-confirmation.txt) |

Reproduce the captures with `SQUAD_CAPTURE_DIR` set to an output directory while
running `cargo test -p squad-tui --test proven_models`, then run
`python3 docs/reports/v0.8.0-proven-models/render-captures.py`.

## Verification

Focused checks passed: on-ramp 44, CLI catalog 6, models 3, agent catalog 14,
probe schemas 2, admission/picker/capture tests 4, help coverage 46, dead ends 23,
palette safety 14, and Python catalog maintenance 8. The on-ramp accounting test
checks one billed ping plus one billed ballot per model. Full proof checks four
paid receipts and zero remaining reservations/unknown calls. No test was weakened;
the old twelve-member cap assertions remain, with explicit All free selection
after the new seven-member default assertion.

The first workspace test compilation was stopped before tests to correct the
default preselection size. The complete gate runs against the corrected source,
with `CARGO_TARGET_DIR=/data/cache/targets/proven-models`, `CARGO_BUILD_JOBS=8`, one
build at a time:

```bash
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The single completed full sweep ran at `7bebbb05`. It was **not green**: the
output contains 2,816 passes, six raw failure rows and 15 ignored tests across
387 summaries. Those are five unique failed cases in four CLI targets; a
supervised PTY child duplicates one failure row. The runtime reported exit 143
and Cargo ended by naming the four failed targets. See [full sweep](gate-sweep.log).

| Failed check | Correction and recheck |
|---|---|
| Two scan-estimate unit tests | Include both ballot/repair bounds and all five request fees; all 62 CLI library tests pass |
| Offline scenario inventory | Keep the exact count at 39 and assert the four new names; inventory guard passes |
| CLI argument help | Add help for all four prove arguments; all 10 onboarding tests pass |
| Paid-scan PTY | Assert seven default ticks while retaining the twelve-member ceiling and deadline; paid-consent/default test passes |

The [post-correction checks](focused-checks.log) pass **178 tests, zero failures,
zero ignored**, including agent proof compatibility, four admission/capture tests,
help coverage 46, dead ends 23 and palette safety 14. They also rerun formatting
and workspace all-target Clippy with warnings denied, both successful. The example
scenario-list test passes against all 39 explicit names. No deadlines, tolerances,
maximum-selection checks or money-safety assertions were relaxed.

The final [retry regression](retry-check.log) passes separately: Retry scan makes
fresh readiness calls, waits for renewed paid consent, then opens the seven-model
free roster without a workaround. Formatting and CLI all-target Clippy pass on that
last change. [Catalog maintenance](catalog-maintenance.log) passes eight Python
tests. The actual CLI captures were regenerated from the final built binary, the
fixture stopped, and its temporary data removed.

Final review also covers a busy queue not opening an admission prompt, clearing
underlying controls from the confirmation, a visible expert path for an entirely
not-ready inventory, proof taking precedence over shaky ordering without overriding
a current not-ready result, and future proof shapes preserving ordinary hints.
These have focused regression assertions.

No second complete workspace sweep was run, honoring the requested one-sweep limit.
The final-head full workspace gate is therefore not claimed as a clean run; the
failed cases and affected feature paths have successful focused rechecks.

`cargo clean` completed successfully against the dedicated target directory,
removing **16,833 files / 150.2 GiB**. The target directory is absent afterward.
See [cleanup log](cleanup.log).

Next paths: review the branch and captures (recommended); run owner-side proof
with the commands above; or keep the catalog unchanged and continue using local
readiness. Live model proof remains deliberately unrun.

verified
