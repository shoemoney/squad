# 🧪 Offline result fixtures

Captured exports are historical test data, retained at their original bytes. Their file dates are recorded in [the documentation audit](../../../../../docs/reports/documentation-audit-1.0.md). The current user guide is [getting started](../../../../../docs/getting-started.md).

These 38 exports and their save metadata were captured from the real room/export
pipeline in `crates/squad-cli/tests/save_artifacts.rs`: all 19 modes with healthy
participation and with one member unavailable. The provider is the local offline
fixture server; no external provider or credential is used.

The failed fixture returns HTTP 503 for `fixture/member0`. The harness assigns
that model to `member5`, or to `member1` for the two-person Debate. Other roles
remain available. The metadata records the actual complete/partial outcome.

To refresh, set `SAVE_DUMP` to a temporary directory and run the `save_artifacts`
test with `--test-threads=1`. Copy `<mode>.md` to `<mode>.healthy.md`,
`<mode>.failed.export.md` to `<mode>.failed.md`, and the corresponding
`<mode>.<state>.meta.json` to `<mode>.<state>.json`. Read the diff before accepting
new fixtures. The live tests apply the same guard before any output is captured;
the core tests also rerender these committed fixtures without a room or server.
