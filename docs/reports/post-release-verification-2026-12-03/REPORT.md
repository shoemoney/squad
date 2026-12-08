# Post-release verification rehearsal

Overall: **unverified**. Linux matrix evidence and owner requests are in the [Linux rehearsal report](LINUX-REPORT.md). No live provider calls, tags, publication, or system service changes.

The complete pre-restart fixture-backed runs and the later independent post-suite hash runs are retained separately. All runs exit nonzero; beta failures are not waived.

| Run | CLI | TUI | MCP/data |
| --- | --- | --- | --- |
| installer-rehearsed | FAIL {"FAIL": 258, "NOT_APPLICABLE": 2, "PASS": 101} | FAIL {"FAIL": 74, "GAP": 5, "NEEDS_DEV_BUILD": 670} | FAIL {"FAIL": 67, "GAP": 4, "NOT_APPLICABLE": 1, "PASS": 397, "XFAIL": 2} |
| archive-rehearsed | FAIL {"FAIL": 255, "NOT_APPLICABLE": 2, "PASS": 104} | FAIL {"FAIL": 74, "GAP": 5, "NEEDS_DEV_BUILD": 670} | FAIL {"FAIL": 69, "GAP": 3, "NOT_APPLICABLE": 1, "PASS": 396, "XFAIL": 2} |
| homebrew-rehearsed | FAIL {"FAIL": 172, "NEEDS_DEV_BUILD": 187, "NOT_APPLICABLE": 2} | FAIL {"FAIL": 74, "GAP": 5, "NEEDS_DEV_BUILD": 670} | FAIL {"FAIL": 1, "NOT_RUN": 470} |
| installer-pinned | FAIL {"FAIL": 359, "NOT_APPLICABLE": 2} | FAIL {"FAIL": 74, "GAP": 5, "NEEDS_DEV_BUILD": 672} | FAIL {"FAIL": 1, "NOT_RUN": 471} |
| archive-pinned | FAIL {"FAIL": 359, "NOT_APPLICABLE": 2} | FAIL {"FAIL": 74, "GAP": 5, "NEEDS_DEV_BUILD": 672} | FAIL {"FAIL": 1, "NOT_RUN": 471} |
| homebrew-pinned | FAIL {"FAIL": 359, "NOT_APPLICABLE": 2} | FAIL {"FAIL": 74, "GAP": 5, "NEEDS_DEV_BUILD": 672} | FAIL {"FAIL": 1, "NOT_RUN": 471} |
| linux-rehearsal-unavailable | FAIL {"NOT_RUN": 1} | FAIL {"NOT_RUN": 1} | FAIL {"NOT_RUN": 1} |

All three methods passed independent archive checksum, installed-byte comparison, exact semantic version, help, expected missing-key doctor, first-screen/menu quit, and uninstall. The beta installer/archive also completed an offline tournament and saved private Markdown. Homebrew tested v0.8.0 in a disposable nondefault prefix, not the shared host Cellar.

The pinned runs independently rehashed the same installed file after CLI, TUI and MCP; all hashes matched the initial value. The public installer was downloaded from current main for each installer run. Raw JSON is gzip-compressed; summary.json and REPORT.md are directly readable.

## Specific beta failures and limits

The original installer CLI run had 101 PASS / 258 FAIL; archive had 104 PASS / 255 FAIL. The difference is an intermittent grill journey returning in QUESTIONING rather than a terminal state. Missing beta completions, man, compiled version provenance, tournament resume arguments, catalog output/runtime handling, and local settings responses have their exact assertion text mapped to row IDs in each REPORT.md. Nothing is exempted wholesale because the beta is old.

Original MCP runs passed 397 and 396 rows respectively; migration schema comparisons, newer-schema diagnostics and other contracts failed explicitly. Each FAIL/XFAIL/GAP and its assertion is retained. The current MCP runner instead stops at its newly required helper receipt, leaving inventory rows explicitly NOT_RUN. Those rows are unverified, not beta defects.

Released archives contain no mock provider or Rust test companions. TUI review-state journeys require candidate-only development hooks (670 original / 672 refreshed rows); 74 other rows lack the prebuilt PTY kit and 5 are coverage GAPs. A development candidate must never replace the installed binary. The mock provider alone is test tooling, not a replacement candidate.

## Exact owner requests

- CLI owner: make installed-artifact helper/provenance preflight failures distinct from every feature assertion; retain original test results when acceptance fails. Publish a versioned helper bundle/receipt and document how its source SHA matches the release/suite checkout. The refreshed run reports all 359 owned applicable rows FAIL despite individual passing tests; see its raw tests and acceptance metadata.
- MCP/data owner: provide the output of scripts/e2e/prepare-mcp-data.py: mock_openrouter, squad-mcp-companion, and squad-e2e-tools.json with sourceFingerprint, sourceCommit, and artifact hashes for the exact suite revision. Always enumerate inventory NOT_RUN rows after prerequisite failure. The refreshed failure is FileNotFoundError for squad-e2e-tools.json; do not classify that as a beta product failure.
- TUI owner: provide a prebuilt PTY kit that honors SQUAD_E2E_BINARY throughout, implement the 5 GAP rows listed in results, and provide screen-driven released-artifact assertions for journeys currently requiring SQUAD_REVIEW_STATE. Keep remaining development-only rows explicit.

The verifier accepts SQUAD_VERIFY_FIXTURE, SQUAD_VERIFY_TOOLS_MANIFEST, SQUAD_VERIFY_MCP_TESTS, and SQUAD_VERIFY_PTY_HARNESS as explicit absolute tooling paths, copies and hashes them, and forwards only those owned copies. It never discovers a companion by modification time. At the macOS milestone, container forwarding supported only the fixture. The Linux milestone adds explicit forwarding for all four supplied tools; see the [Linux report](LINUX-REPORT.md).

## Release-day and Linux commands

See [the runbook](../../release/POST-RELEASE-VERIFICATION.md) for tooling setup and failure decisions (withdraw unsafe artifacts, patch supported defects, document explicit candidate-only limitations). After preparing the reviewed helper bundle:

```bash
/bin/bash scripts/release/verify-release.sh v1.0.0 --method installer --report .release-evidence/1.0.0-installer
/bin/bash scripts/release/verify-release.sh v1.0.0 --method archive --report .release-evidence/1.0.0-archive
/bin/bash scripts/release/verify-release.sh v1.0.0 --method homebrew --report .release-evidence/1.0.0-homebrew
# Linux coordinator: same tooling setup; native glibc x86_64 host
/bin/bash scripts/release/verify-release.sh v0.9.0-beta.1 --method installer --report .release-evidence/beta-linux-installer
/bin/bash scripts/release/verify-release.sh v0.9.0-beta.1 --method archive --report .release-evidence/beta-linux-archive
```

During the macOS milestone, Docker was unavailable and no Linux execution was claimed. The [Linux supplement](LINUX-REPORT.md) now records native x86_64 container execution; beta release acceptance remains unverified. The script does not start Docker. Eight network-free contract checks and ShellCheck passed with macOS Bash 3.2. The mutation regression proves candidate replacement stops execution before the next suite.

Implementation milestone: 9e7254bef (plus preceding commits on test/v1.0.0-post-release-verify). Report evidence is committed separately.

unverified
