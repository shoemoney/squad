# Local candidate verification

**Overall: FAIL**

Tag: `v1.0.0`; method: `archive`; platform: `Linux-7.0.0-43-generic-x86_64-with-glibc2.43`.

## Checks

| Check | Status | Detail |
| --- | --- | --- |

**WARNING: REHEARSAL OVERRIDES ACTIVE: --artifacts-dir, --source-ref; NOT PUBLISHED RELEASE PROOF**

| execution | FAIL | cli inventory absent from dd0a3a8dfc5350f76be61c70a7c38be6418afce9; integrate the owner suite or supply --suite-ref cli=REVIEWED_SHA |
| uninstall | PASS | exit 0; retained config/data: []; unexpected: [] |

## Suites

| Suite | Status | Counts | Skipped |
| --- | --- | --- | --- |
| cli | FAIL | {"NOT_RUN": 1} | 1 |
| tui | FAIL | {"NOT_RUN": 1} | 1 |
| mcp-data | FAIL | {"NOT_RUN": 1} | 1 |

Tooling, checkout SHAs, exact failing row IDs and reasons are in `summary.json`.
Install output: `install.log`; smoke output: `smoke-*.log`; suite output: `suite-*.log`.
Raw suite JSON is retained alongside the normalized report. No known failure is waived.

## Limitations


## cli nonpassing rows

- `harness-cli-inventory`: **NOT_RUN** — Source inventory unavailable; suite not executed

## tui nonpassing rows

- `harness-tui-inventory`: **NOT_RUN** — Source inventory unavailable; suite not executed

## mcp-data nonpassing rows

- `harness-mcp-data-inventory`: **NOT_RUN** — Source inventory unavailable; suite not executed
