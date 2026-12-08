# CLI inventory and process evidence

Trunk reconciliation: this branch now includes `39e923cf2413f2e461ff7d0994402e1e896447d2`.
Both sides' tests are retained. The 825-row master inventory and source lock
were regenerated on the merged sources; all 385 supported CLI IDs retain a
process mapping, with zero expected failures and zero CLI GAP rows. Archived
process observations below predate this merge and cannot be collected as proof
of the merged candidate. The completion receipt reports its fresh standard gate
and process run separately, without rewriting historical evidence.

Fixed defect **CLI-SESSION-JSON-001**: listing after deleting the last session
leaked empty-list progress into JSON and quiet output. Empty listings now keep
both channels clean; JSON still reports damaged-store IDs, paths and recovery.
The unchanged native missing-store assertion and the strengthened process case
both pass; `scripts/e2e/suite.py::session_delete` checks the exact result.

The complete release is **not yet proven by this lane**. The fail-closed aggregate
returns exit 1 for 438 supported non-CLI rows without accepted owner evidence.
The TUI driver does not attest use of an explicit external fixture and needs its
current test hooks; the MCP/data runner is absent in this checkout. These remain
visible prerequisite failures, never PASS or unexplained XFAIL. The sibling
inventories retain their own evidence and gaps:
[terminal UI](features-tui.md) and [MCP/data](features-mcp-data.md).

## Counts and candidate-bound proof

The code-derived [master inventory](FEATURES.md) has **825 rows**: **387 CLI**,
**345 TUI**, **93 MCP/data**. All **385 supported CLI rows** are proven by
**47 process cases**. The two Windows path variables are **NOT_APPLICABLE**:
Windows is not a supported platform. There are no CLI GAP rows; the other
438 rows are DELEGATED until accepted owner evidence arrives.

[Compact results](cli-results.json) and [complete process evidence](cli-process-evidence.json.gz)
record the candidate SHA-256, captured version, source commit and command hashes.
The runner captures identity before execution, runs a private copy, verifies both
original and copy at case boundaries, and invalidates earlier PASS results if
identity changes. The collector refuses mixed candidate hashes, missing commits,
changed binaries and stale assertion code. It does not assign a new hash to old
observations at collection time. Exact candidate identity is in the JSON header.

Session rename/delete journeys exercise schema 26 migration, full and unique
short selectors, Unicode name validation, ambiguous/missing/retired IDs, real
terminal confirmation, JSON refusal, `--yes`, `--with-files`, busy locks,
tombstones, spend retention and external export preservation.

All 19 modes reach saved results, including their prescribed human continuations.
The planning chain saves byte-checked PRDs. JSON output is parsed, output channels
and exact exit categories are asserted, and saved messages/work tie quiet sends
and replies to the actual request. Commit-only deferred work is proven queued at
attempt zero; a later one-shot dispatch deliberately leaves that earlier work
queued, matching the lifecycle contract. Bus tests tie request IDs to committed
events and verify both included bodies and default redaction. Doctor success and
failure rows assert their specific labels, messages, fixes and saved data.

Each process uses isolated HOME/data/work directories, synthetic credentials and
an owned loopback fixture. No real provider is called. The optimized candidate
is selected with the same `SQUAD_BIN` interface used for installed artifacts.
A CLI-only aggregate still exits 1 because its remaining supported rows are
DELEGATED; the scoped CLI collector returns 0 for its own complete evidence.

## Frozen verdict inputs and collection

Each fresh run writes a manifest before its first case and embeds it in the
result. It pins **675 files**, the exact **825-row registry**, all **385 CLI
feature-to-case mappings**, platform exclusions, fixture bytes, external owner
runner files (including configured absences), and candidate hash/version. The
files include the complete driver package, `observations.py`, registry derivation
sources, `coverage.json`, the collector, and fixture source/data. Local imports
read source rather than shared bytecode caches. The run checks the contract
again before publishing; changed inputs invalidate earlier PASS observations.

The collector verifies that full contract against the current files, then uses
only the registry and mappings frozen in the run. It cannot attach an old PASS
case to a new feature. Focused runs can combine only when their full contracts
and candidate identities match. The two new seeded process checks edit a helper
assertion and add a registry feature mapped to an already passing case; both
refuse collection and write no accepted output. Fixture changes and late-created
runner overrides are rejected too. The previous real 45-PASS record was also
refused because it has no manifest; it is historical evidence, never upgraded
into a current result. Fresh current/beta runs replaced those old observations.

The manifest records test-checkout `git status --porcelain` emptiness. This
runner accepts a provided artifact and never builds it, so its manifest states
`candidateBuild.performedByRunner: false` and `sourceCleanliness: not attested`.
**An installed release binary is identified by hash and version only.** Its
embedded or supplied commit is informational and does not prove a clean build.
The separate local build record reports a clean checkout before and after the
build at `eb6517dabc5b96d4a0caa86f805e089546e6de12`; the final native gate records
its own pre/post cleanliness and exact commit. No clean-source claim is inferred
from an installed binary's embedded commit.

## Review findings and seeded rejection proofs

All **18 runner contract tests** pass in `scripts/e2e/test_runner.py`, also invoked
by the native workspace test `squad-cli/tests/e2e_inventory.rs`.

| Finding | Seeded negative proof |
| --- | --- |
| Verdict-input manifest | `test_collector_refuses_helper_assertion_edited_after_recording`; `test_collector_refuses_new_feature_mapped_to_an_old_passing_case`; `test_manifest_pins_fixture_bytes_and_absent_external_runners` |
| Binary identity | `test_binary_swap_mid_run_fails_and_invalidates_identity`; `test_collector_rejects_mixed_hashes_at_the_same_binary_path` |
| Exact registry acceptance | `test_exact_registry_and_candidate_identity_are_required`; `test_owner_omitting_a_registry_row_is_rejected_in_a_process`; `test_delegated_gaps_and_xfails_never_exit_green`; `test_owner_nonzero_exit_cannot_hide_behind_all_pass_rows` |
| Explicit fixture | `test_ignored_explicit_fixture_fails_loudly`; `test_missing_explicit_fixture_is_not_silently_replaced` |
| Quiet/deferred/bus/exit/doctor observations | `test_quiet_and_deferred_cannot_pass_without_specific_saved_work`; `test_bus_rows_must_prove_request_commits_and_body_policy`; `test_exit_categories_and_doctor_checks_are_specific` |
| Palette origins | `test_palette_origin_mutation_is_rejected` |

The exact required registry must appear once, with the same hash/version/commit.
Every PASS needs executed command observations or candidate-bound journey
observations. Missing, duplicate, extra, DELEGATED, GAP, NEEDS_DEV_BUILD and XFAIL
rows prevent final green. Owners receive identity and canonical required-registry
files. An explicit fixture needs a matching path/hash attestation; ignoring it
fails loudly. Palette actions now point to `squad-tui/src/palette.rs`, rather
than the stale MCP source path. The seeded mutations preserve the intended
assertions and prove rejection; no product test or deadline was weakened.

## Installed beta and portability

The public installer installed and checksum-verified **v0.9.0-beta.1** in a
temporary directory. The pinned installed-binary run attempts all **47 cases**:
**29 PASS, 18 FAIL**. Master totals are **108 PASS, 277 FAIL,
438 NEEDS_DEV_BUILD, 2 NOT_APPLICABLE**. Each failed journey and mapped feature
is listed in [installed-beta.md](installed-beta.md), with complete stdout,
stderr, exit codes, identity and owner failures in
[installed-beta-evidence.json.gz](installed-beta-evidence.json.gz).
A failed mapped row means its journey did not complete the current contract,
rather than claiming each row is a separate beta defect. The old beta has no
embedded commit; its supplied commit is the peeled published release tag and
is explicitly labeled caller-supplied in the report.

Grill completed in this beta run, but its earlier active-result failure remains
in the archive. A timing-dependent pass does not establish that defect is fixed.

The wrapper passes **ShellCheck 0.12.0** and **Bash 3.2.57** parsing/dispatch.
Contract tests place failing `xz`, `gawk`, `gsed`, `timeout` and `sha256sum` stubs
on PATH; none is called. Python handles hashes and timeouts. Native macOS was
not available: these are portability checks, not a native Mac test claim.
See [runner instructions](../../scripts/e2e/README.md) for the owner contract.

## Trunk reconciliation and final gate

The lane merged `origin/release-1.0.0` through
`2475c59818b9b17a1479f9477197ad264800e796`, retaining CLI repairs and incoming
flake-hunt fixes. The qualified session rename/delete head `6c073cf96` and property-test head
`1badf85c6` are also merged. Re-derivation yields 825 master rows; native parser walks
and source guards reject stale commands, arguments, modes, settings and env reads.
No sibling feature document or TUI/PTY assertion was edited by this review.

The four original deadline failures all passed alone, with exact commands and
output retained in [isolation evidence](cli-isolation-evidence.json.gz). The
provider-limit check's quiet pass reached the actual 45,015-token round-one and
73,847-token round-two assertions. Its loaded failure is retained. The flake-hunt
owner's later fixes arrived through trunk; this lane changed no test deadlines.

The earlier gate on `c64f47f04` passed 3,903 tests with zero failures and 17
ignored tests, but predates this manifest repair and is only a checkpoint.
A subsequent gate on `8b6e94cdc` passed formatting, Clippy and about 1,160 tests
without failure before being stopped as superseded to integrate those heads.
The complete gate on `3802b57b4` passed formatting and Clippy, then recorded
4,587 passed, one failed and 17 ignored tests. The unchanged missing-store test
also failed alone: the initial empty-output repair suppressed actionable JSON
diagnostics. The repair separates progress from damaged-store diagnostics; its
original assertion now passes alone and the process suite passes all 47 cases.
The failed gate remains archived in validation metadata.
The new full gate runs after the evidence commit so the completion report can name
its exact tested SHA. It runs the requested format, Clippy and workspace-test
command, with `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=2`, and `uptime` recorded.
Cargo's host runner queues only the three known deadline-sensitive executables
until one-minute load is below 10 **before exec**; arguments, clocks, assertions,
exit codes and results are unchanged, with no retries. The queue is logged.
[Validation metadata](cli-validation.json) records the command and runner hash;
`/tmp/squad-e2e-release-trunk-gate.log` retains the final output. The completion
message supplies the actual final SHA, exit and test counts. Earlier incomplete
or failing gates are historical evidence, not a final green claim.

The own Cargo target and copied/installed candidate directories are removed
after validation. Shared services and other workers' targets are untouched.
