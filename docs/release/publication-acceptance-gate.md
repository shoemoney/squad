# Binary-bound publication acceptance

The source inventory is generated before compilation. Each platform build now runs scripts/release/bind_artifacts.py after cargo-dist creates its archive. It reads the archive's actual executable, measures its SHA-256 and native --version output in an isolated environment, verifies tag/source/target identity, and places artifact.sha256, artifact.version and artifact.target inside cli-inventory.json. Binary bytes and member layout stay unchanged. The archive and its SHA-256 sidecar are regenerated; any matching archive/sidecar digest fields in the local dist manifest are updated before upload. Only the job's selected native targets are bound, so a downloaded foreign archive is never executed on the wrong platform.

The verifier independently regenerates the clean tagged source inventory and compares that part of the pin. It also runs the extracted executable's --version and requires the pin's artifact fields to match the observed version, target and binary digest. Missing binding, copied pin with different bytes, changed version/target, or changed source/policy metadata refuses. Installed bytes must still match the independently extracted reference. This binds the bytes accepted and published; it is not a comprehensive reproducible-build or build-environment attestation.

## Strict pre-publication mode

CI uses the real tag plus its local candidate artifacts:

```bash
bash scripts/release/verify-release.sh "$RELEASE_TAG" --publication-candidate --artifacts-dir target/distrib --method installer --report release-acceptance/native
```

This mode resolves/fetches the actual tag. It forbids --source-ref, --suite-ref and all SQUAD_VERIFY_* tool overrides; it runs the existing full acceptance checks and requires embedded identity equality. Its successful verdict is CANDIDATE_PASS, with publication_candidate=true, rehearsal=false and no relaxations. The ordinary --artifacts-dir/--source-ref rehearsal still produces REHEARSAL_PASS and cannot authorize publication. Published-tag verification remains the ordinary verifier command without either local mode.

The acceptance matrix runs natively on Apple Silicon macOS and Linux x86_64 with no provider credentials. Helper/development builds use nice 15, three Cargo jobs and a per-job temporary target directory cleaned afterward. The Mac prerequisite check does not install or modify Homebrew. Reports and full evidence are retained even on failure; failed/skipped jobs cannot satisfy the host dependency.

## Publication boundary

Planning now uses dist plan, which performs no release creation. The host job depends on successful acceptance of both platforms. Before any dist host create/upload/release or gh release create operation, scripts/release/check_acceptance.py requires exactly two current-run platform summaries and checks:

- strict CANDIDATE_PASS mode, actual tag/commit, no rehearsal or relaxation;
- the exact expected workflow run ID and attempt, not a prior run or host-only rerun;
- exact current archive and executable digests, measured version, and binary-bound source pin;
- all mandatory acceptance checks, all three owner suites, zero runner errors, exact policy denominator and at least one product PASS per suite;
- no failed, skipped, XFAIL or NOT_RUN observations, including supplementary development observations; approved N/A requires its exact tagged platform reason;
- correct shipping/development source identity and a passing shipping counterpart where development execution is approved.

The checker uses explicit runtime requirements, so Python optimization cannot remove these checks. GitHub downloads only acceptance-summary-* artifacts from the same workflow run. Missing, duplicate-platform, stale/different-byte or malformed proofs refuse publication. Full evidence artifacts are not mistaken for summaries.

The exact native parser inventory test is also required to execute and pass once before packaging: Cargo success with zero matching tests is rejected. New generator/parser/binding/publication-check commands do not inherit GH_TOKEN.

## Shipping observations and retry privacy

A selected shipping status other than PASS or the explicitly approved NEEDS_DEV_BUILD deferral stays terminal. SKIP, SKIPPED, NOT_RUN, XFAIL, GAP and FAIL cannot become a development PASS. The selected development observation is retained separately, including its own failures; product counts and supplemental counts remain separate.

Retry redaction handles option=value forms, known credential prefixes/JWTs wherever wrapped, bare long opaque values, named credential assignments and dynamic URLs (including opaque URL path components). Both Bash EOF recovery and the POSIX-shell guard are tested with five fake credential forms; fixed-string search across captured logs finds zero token matches. Redacted values must be re-entered locally, and temporary environment settings are still named without their values.

## Validation and outstanding execution

Red regressions were run before fixes: three release tests failed (selected shipping skip, unbound source pin, ungated publication); wrapped-token retry failed separately. An additional red test caught loss of a selected development failure when shipping had skipped.

Green: **50 release Python tests**, **83 installer contracts** plus three HTTP recovery probes, **8 stock-machine checks**, ShellCheck, Bash syntax, help checks, Ruby YAML parsing and git diff --check. [Own test evidence](../reports/v1.0.0-publication-gate/).

Archive binding/publication checks were exercised on synthetic archives and summaries with mocked version probes; no Cargo, real candidate build, real artifact acceptance, CI run, tag, publication, signing or service change occurred. The store N+1 harness now explicitly closes its SQLite writer before freezing bytes, avoiding an open connection at the refusal boundary. The duplicate MCP IDs and outstanding owner execution gaps still block full acceptance correctly.

Workflow changes are committed locally for the authorized workflow-scope push. No ordinary OAuth push of this workflow change was attempted.


## Tagless qualified-source rehearsal

For an explicitly qualified commit that has not been tagged, --publication-candidate
may be paired with --rehearsal-source FULL_SHA and --artifacts-dir. This mode is
always marked rehearsal, prints the controller policy/scripts overlay, and can
produce only REHEARSAL_PASS or FAIL. It cannot authorize publication. The source
pin records the qualified source commit and the separate controller-policy commit;
a normal published/candidate pin comparison rejects that overlay. Suite/tool
source overrides remain forbidden. The qualified source version is preserved.

If that source still has duplicate inventory definitions but its exact unique ID
set matches the independent controller policy, the diagnostic rehearsal records
an inventory FAIL (including every duplicate occurrence), freezes the pre-run
policy denominator and continues collecting all suite observations. The FAIL is
never removed and the final gate cannot pass. Published and strict tagged
publication-candidate mode still stop on duplicate inventories. This continuation
exists to report useful artifact evidence without waiving the duplicate check.


## Local two-platform Homebrew rehearsal

With both bound rehearsal archives in one directory, render the same formula for
macOS ARM64 and Linux x86_64 glibc without publishing a tap:

```sh
python3 dist/homebrew/render.py --rehearsal \
  --artifacts-dir /path/to/rehearsal-artifacts \
  --base-url http://127.0.0.1:49195
```

Serve that directory privately on the stated loopback address on each test host.
Use the resulting `target/homebrew/squad.rb` unchanged in both local taps. The
renderer requires both archives and their binary-bound inventory receipts, checks
both executable hashes and platform identities, and requires one common version and source commit.
The version comes from those receipts, so a controller branch cannot label an
older qualified artifact as a newer release. Missing Linux bytes refuse rendering;
a single-platform rehearsal does not establish the two-platform contract.

Run `ruby -c`, `brew audit --strict`, install, `brew test`, `squad --version` and an
offline command, then uninstall and remove the local tap. Capture `brew list
--versions` and `brew tap` before and after; both diffs must be empty. A
`--rehearsal-target` formula is explicitly limited to its one platform. Neither
rehearsal formula may be published. Production rendering still requires both
release archives and uses the release workspace version.


## Workflow run and attempt binding

The verifier records `workflow_run.id` and `workflow_run.attempt` from the native
acceptance job's `GITHUB_RUN_ID`/`GITHUB_RUN_ATTEMPT`, before constructing the
credential-free product environment. The publisher supplies its trusted current
values as mandatory checker flags `--run-id` and `--run-attempt`. Both must be
positive decimal identifiers. Missing, malformed, older-run and older-attempt
contexts refuse publication even when tag, commit and bytes are identical.
The Python API may obtain expected context from the Actions environment, but
refuses absent context; the command-line publication entrypoint always requires
both flags explicitly. There is no switch to bypass freshness.

A host-only rerun has a new attempt and cannot reuse earlier native summaries.
Rerun native acceptance for the current attempt before retrying publication.
This is context binding inside the trusted Actions/artifact boundary, not a
signature, reproducible-build proof or external transaction guarantee. The review
found no ordinary workflow bypass through skipped acceptance or `always()`;
publication remains behind both native jobs and the exact-byte checker.


## Shipping structural diagnostics

The CLI default `review-state` feature carries opt-in structural diagnostics;
`review-faults` is separate and is never a default release feature. The supplied
artifact privacy check rejects either fault-variable literal in the executable
and drives its default terminal path with both fault variables set. The native
MCP regression admits actual offline work with its fault variable set.

State and frame destinations must be newly created regular 0600 files. Existing
files, final symlinks and special destinations are refused. Each channel has a
64-record nonblocking queue and a 16 MiB byte budget. Writes occur off the UI
thread; queue overflow, write failure and the size boundary disable that channel
with one diagnostic. Disabled channels are cached and checked before snapshot
construction. Frame diagnostic work is excluded from the effects frame-cost
sample. A new process needs a fresh destination; release harnesses retain an old
journal under a distinct name before relaunching.

The journals serialize fixed screen/mode/effect/reason identifiers and numeric or
boolean state. Palette prose and arbitrary mode strings are never copied; setup
key/path lengths are not passed. Transcript focus uses a numeric surrogate for
the generated identity. Palette text assertions use the visible PTY. Source and
runtime tests cover serialization, inert state, private files and byte budgets;
full release rows still require execution on the supplied artifact, not a Cargo
unit-test substitute. Inert here refers to both variables being unset; explicitly
requesting diagnostics adds bounded serialization/queue work and background I/O.
