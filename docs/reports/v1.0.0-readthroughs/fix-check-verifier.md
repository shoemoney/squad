# Independent release-verifier check

**Not sound: PASS does not establish the stated release contract.**

Reviewed commit `68a3cb306154da683da72a6629a3d9a60ff43245`, its stat and implementation/test/documentation diff, the full verifier and shell entrypoints, adjacent Python tests, owner classification/projection/identity code, section 3 of the macOS rehearsal and the dual-binary follow-up. The fetched task branch is `259521c649c77410c46ec63d472ab42e9a16e175`; the verifier, verifier tests and original rehearsal report have no subsequent diff from the reviewed commit. This is an independent source review, not a new release execution. No Cargo, builds, product execution, repository edits or pushes were performed. Small Python probes exercised verifier pure functions and the MCP owner's inventory projection with in-memory inputs. Repository remains clean.

Below, a suite-level passing counterexample becomes an overall PASS when the other suites/checks pass. The existing recorded rehearsal itself remains FAIL; I am not asserting that it passed.

## 1. Runtime results decide development eligibility

Locations: `scripts/release/verify_release.py:370-399`, `:156-176`; `scripts/e2e/tui.py:409-458`; `scripts/e2e/dev_proofs.py:10-12`; `scripts/e2e/delete_proofs.py:201-216`.

There is no independently reviewed, source-pinned per-row execution-class manifest. `development_rows` selects every result whose status is exactly `NEEDS_DEV_BUILD`. It does not consult owner inventory eligibility or validate the explanation. The explanation check in `normalize` is ineffective for this purpose: merge replaces the status before final normalization.

Exact pure-function inputs:

```json
shipping = {"features":{"user-behaviour":{"status":"NEEDS_DEV_BUILD","detail":"assertion failed: wrong user output"}}}
development = {"features":{"user-behaviour":{"status":"PASS"}}}
selected = ["user-behaviour"]
```

`normalize(merge_development(shipping, development, selected, Path('/development/squad'), 'devhash', '1'*40), selected)` returns PASS, counts `{"PASS":1}`. No missing-hook explanation is required. The development suite must separately attest its selected binary path/hash and exit zero; neither check establishes eligibility.

An actual `FAIL` result is **not automatically retried** and cannot be overwritten by an unsolicited development PASS. The new test correctly proves that narrower property. But a runner can label the same failure `NEEDS_DEV_BUILD`, and this bypasses that protection. The stock TUI runner makes its decision before executing the journey using the binary's `SQUAD_REVIEW_STATE` literal and a journey-name rule. MCP uses `NeedsDevBuild` exceptions, including absence of an interposition observer. These are runtime capability decisions, not inventory classifications. Merely writing `NEEDS_DEV_BUILD` in a Markdown row does not itself select development execution; there is no such metadata parser.

Smallest fix: freeze an explicit owner-reviewed list of development-only assertion IDs, required hooks and reasons before executing either binary. Reject runtime development requests outside that list, and keep shipping failure terminal. Changes to execution class must be visible reviewed manifest changes, not consequences of failed assertions.

## 2. Development PASS does not require a shipping observation of user behaviour

Locations: the same merge/selection functions; `scripts/e2e/tui.py:452-458`; real retained example `docs/reports/v1.0.0-release-rehearsal-macos/evidence/dual-six/summary.json:34110`.

Exact existing example: `tui-theme-dark` has development `PASS` and nested shipping `NEEDS_DEV_BUILD`; the shipping theme journey never calls its function. The row describes “Apply dark and render screen”, a user-visible behaviour, not solely an internal telemetry assertion. Final normalization accepts that row. The report's 61 shipping TUI rows and generic first-screen smoke are not an enforced mapping covering all 707 development rows.

Counterexample input is the JSON in finding 1 with ID `tui-theme-dark`, legitimate detail `review-state channel absent`, development status PASS, and no shipping counterpart assertion. A bug in code/configuration exercised only without `review-state`, or hook-dependent timing/state, need never be observed. Matching commits does not make different feature builds behaviourally equivalent. The code actually contains behaviour-changing hooks: `tasks.rs:108-112` replaces the real task future with a permanently pending one, and `mcp/backend/modes.rs:116-128` adds a race barrier. These support useful deep proofs, but cannot alone prove ordinary user behaviour.

Smallest fix: separate user-visible contracts from development-only introspection assertions. Require a declared, passing shipping counterpart for each user-visible contract; retain the deep development proof as additional evidence. For themes, add a shipping PTY render assertion without structured-state hooks. Do not infer equivalence from source SHA equality. This is an enforcement gap, not a claim that a particular current hook is malicious.

## 3. Shipping source identity is optional on the actual tag-day path

Locations: `scripts/release/verify_release.py:468-477`, `:298-301`, `:374`, `:825-832`; `scripts/e2e/artifact_identity.py:35-43`.

Exact inputs: published mode (`args.artifacts_dir is None`), a correct archive/sidecar and installed byte match, tag commit `A`, shipping version output `squad 1.0.0` (or `squad 1.0.0 (commit unknown; built now)`), development output `squad 1.0.0 (commit A; built now)`, otherwise passing checks/rows. Shipping version validation passes without an embedded identity. The MCP identity helper falls back to resolving the version's local tag, so it does not close the gap. A stale or different-source binary with that semantic version can therefore be associated with A while development tests exercise A. Checksums authenticate the downloaded bytes against their sidecar, not their source commit.

The report assigns A as the shipping row's `source_commit`, `shipping_commit` and `release_tag_commit` despite not reading A from that binary. `release_source_evidence` acknowledges tag association, but cannot make that identity proof valid. Rehearsal is paradoxically stricter: it requires an embedded shipping commit.

Smallest fix: require a well-formed embedded commit on shipping binaries for this release, just as for development binaries, and compare both to the resolved tag commit. Legacy compatibility must not yield a stable release PASS; report unknown identity as unknown and fail.

## 4. Shipping exit code 1 is waived whenever any development row exists

Location: `scripts/release/verify_release.py:660-679`.

Exact inputs: all shipping-capable rows PASS, at least one legitimate `NEEDS_DEV_BUILD` row, shipping runner `rc=1`, development runner `devrc=0`, selected development rows PASS. The normalized suite becomes PASS. The guard evaluates

```python
bool(devrc or (rc and not (needed and rc == 1)))  # False
```

This cannot distinguish the expected missing-hook outcome from an unrelated runner/cleanup/extra-journey failure returning 1. The exit is recorded as 1 but overall PASS still accepts it. Other nonzero codes still fail, and any nonzero development exit still fails. Thus the blanket claim that the pre-existing nonzero-runner negative remains intact is false for this case.

Smallest fix: give “all required shipping observations succeeded, only approved development observations remain” a distinct, explicit runner result/exit contract. Reject generic nonzero failures. Prefer a zero exit with explicit deferred IDs and separately validated completion/fatal-error fields; do not waive code 1 by the presence of one deferred row.

## 5. An editable NOT_APPLICABLE label bypasses execution, even with zero passing rows

Locations: `scripts/e2e/mcp_data.py:2415-2426`; `scripts/release/verify_release.py:129-139`.

Exact real one-line inventory edit: on `docs/e2e/features-mcp-data.md:328`, replace only the last cell of `mcp-output-presence-work-id` with `NOT APPLICABLE - release waiver`. The owner checks that text before checking transport evidence. With HTTP-only evidence from `mcp-http-cancel-spend`, the unchanged row projects to FAIL; the edited row projects to NOT_APPLICABLE. I exercised that exact line through the owner's inventory projection in memory. Final normalization accepts it, with no approved exemption lookup. The inventory file is expressly excluded from the MCP source fingerprint. This edit does not move a row to development; it bypasses execution entirely.

Minimal verifier input `{"features":{"one":{"status":"NOT_APPLICABLE"}}}` with inventory `["one"]` returns PASS with no executed PASS rows. Empty inventory/results correctly FAIL, but nonempty all-inapplicable suites do not. Existing legitimate exemptions need a controlled mechanism; arbitrary explanatory text is not one.

Smallest fix: pin explicitly reviewed exemptions by ID and rationale outside runtime result authority; reject new/changed exemptions and require the expected nonzero executed population. A user-visible contract must not disappear because a report/inventory line calls it inapplicable.

## 6. Duplicate IDs erase failures; inventory fixes the denominator only for that invocation

Locations: `scripts/release/verify_release.py:104-110`, `:179-191`, `:309-315`.

Exact input:

```json
{"features":[{"id":"one","status":"FAIL"},{"id":"one","status":"PASS"}]}
```

With inventory `["one","one"]`, normalization returns PASS, counts `{"PASS":1}`. Dictionary construction overwrites the first observation and set construction collapses the inventory. There is no double-counting inflation; instead a failed observation vanishes. A runner returning 1 also escapes via finding 4 if another valid development row is present. The TUI owner's registry has duplicate guards, but the verifier does not provide the guarantee across all owners/result formats.

For ordinary omission, the code does the right thing: freeze inventory `["a","b"]`, return only passing `a`, and `b` becomes NOT_RUN, FAIL. An early exit/empty output likewise fails. However `["a"]` plus only passing `a` passes: dropping a row from both the selected inventory and its owner output has no externally pinned expected ID set to contradict it. `--suite-ref` accepts any nonempty ref, not a verified reviewed SHA; the CLI parser also lets an owner-cell edit remove a row from the CLI denominator. There is no fixed 1,638/1,640 constant, and a constant alone would not detect replacement IDs.

Smallest fix: reject duplicate IDs before conversion; compare exact expected ID sets and execution classes against a reviewed manifest digest/commit. Preserve every unexpected/missing/duplicate observation as failure. Require approved suite revisions rather than treating arbitrary `--suite-ref` values as reviewed.

## Identity checks that do work, and cleanliness limits

Development identity is not merely a path and promise. `development()` creates a detached candidate-commit worktree, checks tracked changes before and after compilation, selects the compiler-reported executable, copies it, checks embedded version/commit, pins its SHA-256, and rechecks hash/version around every development suite. A normally built earlier-commit development executable is rejected before tests. `test_development_commit_must_equal_candidate` genuinely tests another embedded commit and a missing commit. The retained `development-source-negative-real.json` records a real different-commit executable rejected; I read it, without rebuilding it.

`test_dirty_development_source_is_rejected_before_cargo` only stubs the first `git diff` to return nonzero; it does not test a real dirty build. Tracked persistent changes are rejected by the actual checks. There is no binary dirty-tree flag: `crates/squad-cli/build.rs` embeds `git rev-parse HEAD`, not cleanliness. The identity parser even accepts the made-up output `squad 1.0.0 (commit A-dirty; built now)` for A because it matches just the first 40 hex characters. Also `git diff HEAD` excludes untracked/ignored build inputs, and the build inherits caller Cargo/Rust configuration/environment. Therefore do not describe this as a comprehensive clean-build attestation. I did not demonstrate a stale Cargo artifact from another embedded commit passing, nor a full dirty build bypass under the permitted read-only constraints.

Harden by checking complete source status including relevant untracked/ignored inputs, bounding the build environment/configuration, and recording clean provenance. A strict identity parser should reject dirty/unknown identity rather than extract a valid-looking SHA prefix. This is an additional cleanliness limit, not evidence that ordinary tracked dirty changes evade the current checks.

## Negative coverage and switches

- Missing expected row, absent JSON, ordinary empty result, unknown status, XFAIL and unexecuted selected development row still fail. Selected development NOT_APPLICABLE/NEEDS_DEV_BUILD becomes NOT_RUN.
- Bad archive checksum, installed/archive byte mismatch, substituted suite path/hash, before/after binary mutation and unexpected uninstall residue still fail. The source/tests cover these paths. No product or build tests were run in this review.
- Nonzero runner protection is conditional as finding 4 explains. `prove_linux_failures.py` tests exit 7, not the waived exit 1. Its synthetic subclass has not been updated to bypass the newly mandatory real `prepare_tools`, so its old baseline is not a clean current synthetic proof as written. The standard verifier unit file contains no independent exit-1-plus-successful-development regression.
- The three suites are required, inventories are loaded before execution, and missing rows are kept. Exact ID-set and duplicate protection remain finding 6.
- `--artifacts-dir` and full-SHA `--source-ref` must be supplied together. They replace published downloads/tag source with local inputs and can still produce the same overall `PASS`. JSON says `rehearsal:true`, includes `artifact_directory` and local-source evidence; Markdown is titled “Local candidate verification”. It must not be consumed as published release proof. Require `rehearsal:false` in the announcement gate, or use a distinct rehearsal verdict. The flags are explicit, not inherited environment switches, but a copied rehearsal command can leave them on.
- `--suite-ref` can change test sources and the denominator; values and resolved SHAs are recorded, but no approval allowlist is enforced. The special beta tag names also select owner branches automatically.
- Ordinary inherited product diagnostic flags such as `SQUAD_E2E_FILTER` and `SQUAD_E2E_NEGATIVE` are not forwarded by the controller's fresh suite environment. The controller itself sets a recorded MCP filter for development-selected IDs; missing required IDs still fail. `--keep` retains the sandbox; `--live` adds a check. Neither waives acceptance.
- `SQUAD_VERIFY_FIXTURE`, `SQUAD_VERIFY_TOOLS_MANIFEST`, `SQUAD_VERIFY_MCP_TESTS`, and `SQUAD_VERIFY_PTY_HARNESS` override automatically prepared tooling, with copied hashes recorded. MCP validates its helper receipt/source fingerprint; the TUI PTY adapter checks a marker and named-test pass output, not independently pinned source provenance for arbitrary supplied executables. Keep these as explicitly reviewed tooling inputs. Caller `CARGO_TARGET_DIR` and build environment also affect preparation. There is no environment variable that explicitly enables a general “ignore failures” mode.

The smallest release-blocking work is to pin row eligibility/exemptions/IDs, enforce shipping counterparts, require embedded shipping provenance, and remove the generic exit-1 waiver. Add negative tests for the exact inputs above. Separate rehearsal success from the published announcement condition. Existing checksum/uninstall protections should stay in place.
