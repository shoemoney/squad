# Runtime retirement follow-up

## Integration boundary still outstanding

The requested interactive room choice is not complete. Core now detects retirement
before model resolution, alias probes, health checks and cached ping reuse. Saved
settings, restored session configuration and skipped checks reach this same gate.
It returns ErrorCode::MODEL_UNAVAILABLE with the stable MODEL_RETIRED marker,
reason, and labelled replacement/keep/cancel options, without swapping an ID or
changing prices. Keep is offered only when the current provider inventory lists it.

The startup screen owns input while the resolution future runs:
crates/squad-cli/src/adapter.rs:619 calls RoomHandle::open_with_progress inside
squad_tui::startup::wait. Reading stdin from core would race that input owner.
The approved resolution-function and proof-command edits cannot wire a selectable
menu into that screen. Its recovery adapter (and likely its startup recovery UI)
needs a narrow additional integration: carry the retirement decision back to core,
with keep permitted for this open only, and replacement explicitly chosen. This
was not worked around with a process-global override, environment setting, saved
consent, terminal input race or silent model swap. Until that UI is connected,
interactive rooms with retired bindings stop with the options as text; they cannot
execute the keep/replacement choices through the room startup screen.

## Implemented within the granted boundary

- One generated built-in retirement-reason map, covering every hidden exact ID.
- The same message and pure decision validator are shared by core and proof.
- The plain-terminal explicit proof command offers replacement (default), keep
  for this invocation only when listed, or cancel. Replacement rows disclose
  FREE/PAID-or-unknown and raw provider pricing; the ordinary paid proof budget gate still applies.
- Noninteractive proof returns the same retirement text before ledger/probe work.
- Bulk free/cheap discovery excludes retired IDs; explicit selection requires choice.
- No catalog qualification or live model calls were introduced.

## Tests first

The three room-route tests failed first: saved/restored selections reached ping
without retirement text; skipped checks admitted the retired selection. The
explicit proof regression failed first with four fixture proof calls and an OK
result. Red logs are retained. All fixture traffic is loopback, with POST admission
forbidden in the retirement tests. Pure decision tests cover cancel, keep only
when listed, explicit paid replacement, invalid replacement and headless disclosure.
The restored-selection test models the configuration passed into core after
session restoration; it does not exercise the CLI session picker itself.

## Files changed by this work (excluding the requested batch merge)

- crates/squad-agents/src/catalog/mod.rs
- crates/squad-agents/src/catalog/retirement.rs
- crates/squad-agents/src/catalog/builtin-retired.json
- crates/squad-agents/tests/retirement_choices.rs
- crates/squad-core/src/room.rs (resolution gate only)
- crates/squad-core/tests/retired_catalog.rs
- crates/squad-cli/src/catalog.rs (proof command only)
- crates/squad-cli/tests/retired_proof.rs
- scripts/audit-model-catalog.py
- scripts/test-catalog-audit.py
- this report and its validation logs

## Validation

- Full agents suite and doc-tests passed after the final caption change.
- Full CLI unit/integration suite passed with TMPDIR=/private/tmp; CLI doc-tests passed.
- Full core suite and doc-tests passed with RUST_TEST_THREADS=4 and default timeout multiplier 1.
- The tournament test that timed out in the contended run passed in isolation at its original deadline in 2.72 seconds.
- cargo fmt --all --check passed.
- cargo clippy --workspace --all-targets -- -D warnings passed.
- Python audit tests (5) and comparison tests (11) passed.
- No new model, qualification, price-class substitution or live model call was made.

Validation logs retain both initial failures and final passes. Remaining commands
after the CI-first instruction checked actual CI runner executables and ran at
nice -n 15, with NO_COLOR, COLORTERM, SQUAD_THEME and COLORFGBG unset. The initial
shared-host timeout was not fixed by changing assertions or increasing deadlines.
The pricing caption uses raw provider pricing, since components can use different
billing units; unknown pricing is conservatively labelled PAID/unknown.

Resolution commit: 599f51d85. Proof-command commit: c92060875. The requested batch
merge is fadc579b0 (origin/wip/batch-next at 4b6730e4b); the only conflict was the
changelog, resolved by preserving both sets of entries. The full test run initially
stopped at an unchanged E2E-runner assertion comparing /var/folders with its
resolved /private/var/folders path. The rerun uses TMPDIR=/private/tmp; no owner
file or assertion was changed to bypass it.

## Required next integration

Keep an exact-ID permit set local to the interactive Runtime open loop, never in
SquadConfig, environment, session metadata, or a process-global cache. The startup
input owner must receive the gate notice, render the three actions, and return the
chosen action. Core must accept that per-open permit only after rechecking current
provider inventory; an absent or unverified ID cannot be kept. Replacement must
update only the explicitly chosen binding and pass ordinary resolution/readiness
and price admission. The existing pure retirement::decide validator can validate
the action against that current inventory. Opening a fresh process or another run
must prompt again. No such room permit transport or menu wiring is claimed in this
patch: it requires edits at the adapter/startup boundary beyond the granted functions.

The canonical-temp full run passed the agents and CLI suites, including the new
proof regression. Core reached tournament_workflows with all retirement route
tests passing, then peer_tied_judge_unavailable_uses_roster_and_records_rule
exceeded its 15-second harness deadline (30 sibling tests passed). The final
observed judge work was still running its retry sequence. The test and its fixture
are unmodified. The focused default-deadline retry and complete core rerun with
RUST_TEST_THREADS=4 subsequently passed, followed by formatting and workspace Clippy. Each command has a preflight
Cargo/nextest process check; no other worker or service is stopped.

After the CI-first instruction, every remaining Cargo command requires an idle
CI runner and runs at nice -n 15. The core rerun keeps the default timeout
multiplier of 1; inter-test concurrency is reduced to four. No timeout assertion
is relaxed.

Additional documentation changes: CHANGELOG.md and the parent catalog audit report.

The private internal-disk build directory was deleted after all checks completed.


## Integration follow-up: resolved alias identities

Independent source review found that checking only configured strings allowed a
listed retired concrete target through a cached or newly probed alias. The
integration follow-up checks resolved member and judge identities before ping or
runtime launch. It retains the retired identity in the refusal, does not replace
or discard a seat, and names `squad setup` as the replacement command.

Two neutral offline regressions cover a fresh durable alias-cache entry and a
new alias discovery response. Both require no subsequent generation calls and
no runtime launch; the discovery case permits only its single alias request.
The known interactive room-choice transport remains a separate assigned handoff.

Source formatting and changed-source whitespace checks passed. Builds and tests
are pending the integration gate and the core owner's reserved shared-lock turn;
no runtime result is claimed by this follow-up commit.
