# Published Squad verification

**Overall: FAIL**

Tag: `v0.9.0-beta.1`; method: `installer`; platform: `linux/amd64 Docker`.

## Checks

| Check | Status | Detail |
| --- | --- | --- |
| container | FAIL | container setup exited 137 |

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

- Container setup failed before product verification.

## cli nonpassing rows

- `harness-cli-inventory`: **NOT_RUN** — Container setup failed before suite execution

## tui nonpassing rows

- `harness-tui-inventory`: **NOT_RUN** — Container setup failed before suite execution

## mcp-data nonpassing rows

- `harness-mcp-data-inventory`: **NOT_RUN** — Container setup failed before suite execution
