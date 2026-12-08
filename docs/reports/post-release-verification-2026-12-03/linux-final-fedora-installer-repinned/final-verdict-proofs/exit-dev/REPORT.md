# Published Squad verification

**Overall: FAIL**

Tag: `v0.9.0-beta.1`; method: `archive`; platform: `Linux-7.0.0-43-generic-x86_64-with-glibc2.44`.

## Checks

| Check | Status | Detail |
| --- | --- | --- |
| sources | PASS | synthetic inventories and runners |
| checksum | PASS | 9480e5636ea07a6d9f5067f3d6214cc22662fd40ab4835974810b5a30ca9a99a |
| install | PASS | installed bytes match independently verified release archive |
| version | PASS | squad 0.9.0-beta.1 |
| synthetic-smoke | PASS | synthetic candidate; no product smoke claimed |
| synthetic-offline | PASS | synthetic fixture; no provider or product coverage claimed |
| binary-integrity-cli | PASS | 5d0f8ddbeeb8732d181d014e4a33b591a044bc4c10310deed62128eadfc0ebaf |
| binary-integrity-tui | PASS | 5d0f8ddbeeb8732d181d014e4a33b591a044bc4c10310deed62128eadfc0ebaf |
| binary-integrity-mcp-data | PASS | 5d0f8ddbeeb8732d181d014e4a33b591a044bc4c10310deed62128eadfc0ebaf |
| uninstall | PASS | exit 0; retained config/data: []; unexpected: [] |

## Suites

| Suite | Status | Counts | Skipped |
| --- | --- | --- | --- |
| cli | FAIL | {"NEEDS_DEV_BUILD": 2} | 0 |
| tui | PASS | {"PASS": 2} | 0 |
| mcp-data | PASS | {"PASS": 2} | 0 |

Tooling, checkout SHAs, exact failing row IDs and reasons are in `summary.json`.
Install output: `install.log`; smoke output: `smoke-*.log`; suite output: `suite-*.log`.
Raw suite JSON is retained alongside the normalized report. No known failure is waived.

## Limitations

- Offline provider fixture supplied as test tooling; candidate bytes are never rebuilt. No companion MCP/PTY Rust test executable is supplied implicitly.

## cli nonpassing rows

- `one`: **NEEDS_DEV_BUILD** — review-state hook absent
- `two`: **NEEDS_DEV_BUILD** — review-state hook absent

## tui nonpassing rows


## mcp-data nonpassing rows

