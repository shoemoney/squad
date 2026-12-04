> 📚 Historical record (2026-11-30); describes the project as it was then. For current guidance see [the living documentation](../../README.md).

# Rejected gate todo-cycle: exact candidate report

**Status:** The independent dev3 source review and offline gate **ACCEPT** `add8d693a76e816a36179da2dbea0f360cc238a4` on `origin/fix/rejected-gate-integration`. This is an exact-candidate result. It does not establish a main merge, release, successful soak, or production throughput.

## Provenance and gate

| Item | Result |
|---|---|
| Rejected starting point | `96e5ace22b562240d91ca88814fc1ca32b85b810`: 2,298 passed, 11 failed, 11 skipped |
| Repair base | `6429556ae4de743c989e415ae4856dbf259fecee` |
| Verified candidate head | `add8d693a76e816a36179da2dbea0f360cc238a4` |
| Frozen ancestors | `fd99720dc55bace59159e8110446742ccf39836f`, `499b2a25c5832943b0e2ed44904660cedc5f25a2`, `36745de271bbfc1ecb875be4ea4e6f41f9641ad9`; `git merge-base --is-ancestor` exited 0 for each |

The reviewer fetched the exact head and verified an isolated source archive on dev3. No live providers or real credentials were used. The full gate ran serial tests, with no retries or reruns and no new skips:

| Command | Exit | Result |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | Pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | Pass |
| `cargo nextest run --workspace --locked --test-threads 1` | 0 | 2,311 passed, 0 failed, 11 skipped; one slow test |
| `cargo test --workspace --doc --locked` | 0 | 0 doctests across seven crates |

All eleven tests that failed at `96e5ace` passed in this full run. The Nextest summary was `2311 tests run: 2311 passed (1 slow), 11 skipped` in 1,775.682 seconds.

## Accepted fixes and limits

| Area | What changed | Evidence and boundary |
|---|---|---|
| PRD | Construct the same ordered identity regexes once per JSON traversal, instead of at each recursive prose leaf inside the SQLite writer transaction. Sequential replacements, token expansion, Unicode/case and structural-key exclusions are preserved. | New nested-prose regression plus workflow, export and recovery tests pass. Controlled 50% CPU pressure changed sparse revision from an original 90-second guard failure to a 10.621-second pass. |
| Forecast | Reuse operation-scoped identity patterns per traversal or bundle; initialize the identity-free numeric-withholding regex once with `LazyLock`. Pattern text, redaction order and structural exemptions are preserved. | Recovery and captured-request privacy checks pass. Controlled 20% CPU pressure changed an original eight-second shutdown-guard failure to a 44.669-second full test pass. |
| PTY hangup | After two visible `Recovered` replies, wait for their durable work rows to become `completed` before Ctrl+C. Original completion, integrity, restoration and WAL assertions remain. | Candidate passes. Latest unmodified baseline controls also passed; the original failed-row symptom did not reproduce there. |
| Terminal and Preflight | Wait for competing terminal restoration to finish before signal exit; align Preflight measurement with the bordered render width, three overhead rows and fifth Search label. | Owner terminal changes match `8c310374` source lines; SIGINT, competing-restoration and geometry regressions pass. |
| Crosscheck | Batch the synthetic SSE fixture into 64-character events, retaining complete payload, usage, finish markers, workflow assertions and deadlines. | Fixture repair accepted. It removes incidental high-event-count stress and is not a production throughput test. |

The focused implementer run passed 35 selected tests; its 168 skipped entries were unselected tests from the filter, not newly ignored cases. The independent full gate above is the acceptance evidence.

## Historical evidence and cleanup

The original soak remains **FAILED** and was not rerun. The `96e5ace` gate remains historically failed. After the green gate, the reviewer found one leftover owned debug/squad process in the archive, verified its executable path, then terminated it with TERM followed by KILL. The process origin was not diagnosed; no claim of universally clean subprocess teardown follows from this run.

Reports and raw logs: independent review at `/var/tmp/squad-add8-review-8p0sd8h3/evidence/` and implementer diagnostics at `/var/tmp/squad-cycle-l5V5QH/evidence/remaining/` on dev3. The [integration investigation](rejected-96e5ace-integration.md) records the rejected baseline and current repair outcome.
