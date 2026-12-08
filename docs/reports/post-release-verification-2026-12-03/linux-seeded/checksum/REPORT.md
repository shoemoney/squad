# Published Squad verification

**Overall: FAIL**

Tag: `v0.9.0-beta.1`; method: `archive`; platform: `Linux-7.0.0-43-generic-x86_64-with-glibc2.39`.

## Checks

| Check | Status | Detail |
| --- | --- | --- |
| sources | PASS | synthetic inventories and runners |
| execution | FAIL | independent SHA-256 mismatch |
| uninstall | PASS | exit 0; retained config/data: []; unexpected: [] |

## Suites

| Suite | Status | Counts | Skipped |
| --- | --- | --- | --- |
| cli | FAIL | {"NOT_RUN": 2} | 2 |
| tui | FAIL | {"NOT_RUN": 2} | 2 |
| mcp-data | FAIL | {"NOT_RUN": 2} | 2 |

Tooling, checkout SHAs, exact failing row IDs and reasons are in `summary.json`.
Install output: `install.log`; smoke output: `smoke-*.log`; suite output: `suite-*.log`.
Raw suite JSON is retained alongside the normalized report. No known failure is waived.

## Limitations


## cli nonpassing rows

- `one`: **NOT_RUN** — 
- `two`: **NOT_RUN** — 

## tui nonpassing rows

- `one`: **NOT_RUN** — 
- `two`: **NOT_RUN** — 

## mcp-data nonpassing rows

- `one`: **NOT_RUN** — 
- `two`: **NOT_RUN** — 
