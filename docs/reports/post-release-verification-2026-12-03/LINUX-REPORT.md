# Linux post-release rehearsal

Release acceptance: **unverified**. Every completed beta run remains red; no beta failure is waived. The verifier’s synthetic verdict baseline and seeded-failure checks pass.

All product runs use published `v0.9.0-beta.1`, a clean container, a non-root verifier user, fresh product HOME, factory PATH, and the default Docker bridge. No live provider calls or caller credentials were used. No service changes, custom networks, tag creation or release publication were performed.

## Completed matrix

| Image | Method | Suite | Status | Exit | Counts | Seconds |
| --- | --- | --- | --- | --- | --- | --- |
| ubuntu:24.04 | installer | cli | FAIL | 1 | {"FAIL": 254, "NOT_APPLICABLE": 2, "PASS": 105} | 191.543 |
| ubuntu:24.04 | installer | tui | FAIL | 1 | {"FAIL": 40, "GAP": 3, "NEEDS_DEV_BUILD": 697, "PASS": 21} | 151.145 |
| ubuntu:24.04 | installer | mcp-data | FAIL | 1 | {"FAIL": 68, "NEEDS_DEV_BUILD": 2, "NOT_APPLICABLE": 2, "PASS": 400} | 1657.574 |
| ubuntu:24.04 | archive | cli | FAIL | 1 | {"FAIL": 254, "NOT_APPLICABLE": 2, "PASS": 105} | 227.976 |
| ubuntu:24.04 | archive | tui | FAIL | 1 | {"FAIL": 40, "GAP": 3, "NEEDS_DEV_BUILD": 697, "PASS": 21} | 145.649 |
| ubuntu:24.04 | archive | mcp-data | FAIL | 1 | {"FAIL": 68, "NEEDS_DEV_BUILD": 2, "NOT_APPLICABLE": 2, "PASS": 400} | 1620.708 |
| debian:stable-slim | installer | cli | FAIL | 1 | {"FAIL": 254, "NOT_APPLICABLE": 2, "PASS": 105} | 192.655 |
| debian:stable-slim | installer | tui | FAIL | 1 | {"FAIL": 49, "GAP": 3, "NEEDS_DEV_BUILD": 697, "PASS": 12} | 149.095 |
| debian:stable-slim | installer | mcp-data | FAIL | 1 | {"FAIL": 68, "NEEDS_DEV_BUILD": 2, "NOT_APPLICABLE": 2, "PASS": 400} | 1653.61 |
| debian:stable-slim | archive | cli | FAIL | 1 | {"FAIL": 254, "NOT_APPLICABLE": 2, "PASS": 105} | 227.801 |
| debian:stable-slim | archive | tui | FAIL | 1 | {"FAIL": 49, "GAP": 3, "NEEDS_DEV_BUILD": 697, "PASS": 12} | 139.788 |
| debian:stable-slim | archive | mcp-data | FAIL | 1 | {"FAIL": 72, "NEEDS_DEV_BUILD": 2, "NOT_APPLICABLE": 2, "PASS": 396} | 1667.131 |
| fedora:latest | installer | cli | FAIL | 1 | {"FAIL": 254, "NOT_APPLICABLE": 2, "PASS": 105} | 186.282 |
| fedora:latest | installer | tui | FAIL | 1 | {"FAIL": 40, "GAP": 3, "NEEDS_DEV_BUILD": 697, "PASS": 21} | 147.49 |
| fedora:latest | installer | mcp-data | FAIL | 1 | {"FAIL": 70, "NEEDS_DEV_BUILD": 2, "NOT_APPLICABLE": 2, "PASS": 398} | 1522.548 |
| fedora:latest | archive | cli | FAIL | 1 | {"FAIL": 254, "NOT_APPLICABLE": 2, "PASS": 105} | 223.433 |
| fedora:latest | archive | tui | FAIL | 1 | {"FAIL": 40, "GAP": 3, "NEEDS_DEV_BUILD": 697, "PASS": 21} | 144.395 |
| fedora:latest | archive | mcp-data | FAIL | 1 | {"FAIL": 71, "NEEDS_DEV_BUILD": 2, "NOT_APPLICABLE": 2, "PASS": 397} | 1564.342 |

## Installation and lifecycle

| Image | Method | Checks | Verdict / exit | Wall seconds | Evidence |
| --- | --- | --- | --- | --- | --- |
| ubuntu:24.04 | installer | All 13 PASS | FAIL / 1 | 2176.514 | [linux-rechecked-ubuntu-installer](linux-rechecked-ubuntu-installer/REPORT.md) |
| ubuntu:24.04 | archive | All 13 PASS | FAIL / 1 | 2168.246 | [linux-rechecked-ubuntu-archive](linux-rechecked-ubuntu-archive/REPORT.md) |
| debian:stable-slim | installer | All 13 PASS | FAIL / 1 | 2220.048 | [linux-rechecked-debian-installer](linux-rechecked-debian-installer/REPORT.md) |
| debian:stable-slim | archive | All 13 PASS | FAIL / 1 | 2200.608 | [linux-rechecked-debian-archive](linux-rechecked-debian-archive/REPORT.md) |
| fedora:latest | installer | All 13 PASS | FAIL / 1 | 2023.913 | [linux-rechecked-fedora-installer](linux-rechecked-fedora-installer/REPORT.md) |
| fedora:latest | archive | All 13 PASS | FAIL / 1 | 2114.253 | [linux-rechecked-fedora-archive](linux-rechecked-fedora-archive/REPORT.md) |

Wall time includes package installation, source checkout, verification, suites, uninstall and copying evidence. Per-suite timing excludes container setup. Exact distro contents and execution UID are recorded in each summary; immutable image digests are in [linux-images.json](linux-images.json).

Raw results, per-row assertion reasons, test command observations, helper identities and source-file receipts are retained under each evidence link. Earlier Markdown reports were rerendered to display gap_reason; changed originals remain as REPORT.original.md and normalized JSON bytes are unchanged. Raw JSON is gzip-compressed; normalized summaries are plain JSON. No omitted row becomes a green skip.

## Source revisions

| Run | Release tag commit | CLI | TUI | MCP/data |
| --- | --- | --- | --- | --- |
| linux-rechecked-ubuntu-installer | a8dfd63161d32c83c863bd0e2d572dc7130d5efc | 8b6e94cdc292bffdf944b79c833dbe211cb275b5 | f869e8c6f55d8ec763f86945240c235d1b1497e9 | e858e089d965dd1a3000fc82449c757dd9969cfd |
| linux-rechecked-ubuntu-archive | a8dfd63161d32c83c863bd0e2d572dc7130d5efc | 8b6e94cdc292bffdf944b79c833dbe211cb275b5 | f869e8c6f55d8ec763f86945240c235d1b1497e9 | e858e089d965dd1a3000fc82449c757dd9969cfd |
| linux-rechecked-debian-installer | a8dfd63161d32c83c863bd0e2d572dc7130d5efc | 8b6e94cdc292bffdf944b79c833dbe211cb275b5 | f869e8c6f55d8ec763f86945240c235d1b1497e9 | e858e089d965dd1a3000fc82449c757dd9969cfd |
| linux-rechecked-debian-archive | a8dfd63161d32c83c863bd0e2d572dc7130d5efc | 8b6e94cdc292bffdf944b79c833dbe211cb275b5 | f869e8c6f55d8ec763f86945240c235d1b1497e9 | e858e089d965dd1a3000fc82449c757dd9969cfd |
| linux-rechecked-fedora-installer | a8dfd63161d32c83c863bd0e2d572dc7130d5efc | 8b6e94cdc292bffdf944b79c833dbe211cb275b5 | f869e8c6f55d8ec763f86945240c235d1b1497e9 | e858e089d965dd1a3000fc82449c757dd9969cfd |
| linux-rechecked-fedora-archive | a8dfd63161d32c83c863bd0e2d572dc7130d5efc | 8b6e94cdc292bffdf944b79c833dbe211cb275b5 | f869e8c6f55d8ec763f86945240c235d1b1497e9 | e858e089d965dd1a3000fc82449c757dd9969cfd |

The beta predates embedded build provenance. `release_tag_commit` is the fetched Git tag association, passed explicitly as caller-supplied provenance; it does not claim reproducible-build or embedded-commit evidence. Independent published archive checksums and installed-file hashes pin the actual tested bytes.

## Seeded failures

These are synthetic inputs, not product acceptance. The final source revision runs the real install/checksum/suite subprocess/inventory/hash/uninstall/report/exit-code paths inside Fedora; earlier Ubuntu proofs are also retained. Only download/source/smoke inputs are synthetic. A green control proves that the injected fault, rather than preexisting beta failures, causes each red verdict.

| Seed | Verdict | Exit | Sandbox removed |
| --- | --- | --- | --- |
| baseline | PASS | 0 | True |
| swap | FAIL | 1 | True |
| exit | FAIL | 1 | True |
| exit-dev | FAIL | 1 | True |
| skip | FAIL | 1 | True |
| checksum | FAIL | 1 | True |
| residue | FAIL | 1 | True |

[Exact proofs and normalized failure details](linux-rechecked-fedora-archive/final-verdict-proofs/proofs.json). Swapping the binary also prevents subsequent suite execution. Nonzero exits are tested with both PASS rows and explicit development-only rows. Missing rows become NOT_RUN; checksum failure prevents candidate execution; unexpected uninstall files are enumerated.

## Diagnostic runs

The three earliest installer runs were intentionally interrupted at about 310 seconds after the complete PTY helper became available. A superseded Fedora installer without the beta tag association was also interrupted. All four exited 137, were removed, and claim no complete suite coverage. Three subsequent installer runs completed but MCP stopped at a false helper-fingerprint mismatch: the verifier’s 077 checkout umask changed executable permission bits. Those rows remain 1 FAIL / 471 NOT_RUN, not beta defects. Three archive runs from that epoch were intentionally interrupted after the defect was confirmed. The source-permission proof matches the helper receipt exactly under 022. Only the six linux-rechecked runs populate the completed matrix above; every earlier report and partial log remains retained separately.

## Verifier fixes

- Added explicit Ubuntu 24.04, Debian stable-slim and Fedora latest container selection, distro package setup, named disposable containers and explicit bridge networking.
- Mount only the verifier source directory from the host; forward all four explicitly selected Linux test tools read-only, including the source receipt, MCP companion and PTY harness; never discover a replacement candidate or helper by timestamp.
- Use a child-only 022 source-checkout umask so executable-bit fingerprints match helper receipts; product homes and reports retain private permissions.
- Provision the MCP owner’s published v0.8.0 migration fixture with its reviewed hardcoded checksum and receipt, without requiring gh or authentication.
- Copy report files back with the invoking host UID/GID so private evidence remains readable.
- Treat missing offline test support as FAIL. Treat any nonzero suite exit as FAIL even when every row is classified as needing development hooks.
- Missing/empty inventories retain a failing sentinel. Omitted inventory rows remain NOT_RUN.
- Pass the expected binary hash/version and fetched release-tag commit to runners; retain the distinction between tag association and embedded provenance.
- Record suite time, distro contents, execution UID, container lifecycle, host controller commit and controller file hashes.

## Validation

Nine network-free contract tests pass, ShellCheck passes for both shell entrypoints, and Bash 3.2.57 syntax checks pass. The shell entrypoints are unchanged and use no Bash 4 features. Linux syntax evidence does not replace the existing macOS system-Bash rehearsal. See the [current nine-test log](linux-rechecked-fedora-archive/final-verdict-proofs.log), [ShellCheck container receipt](linux-seeded-final/container.json), and [Bash 3.2 log](linux-bash32.log). The ShellCheck receipt includes an earlier eight-test run; the shell entrypoints are unchanged.

## Product failures and runner-owner requests

See [LINUX-FAILURES.md](LINUX-FAILURES.md) for specific beta assertions, runner support failures and exact owner requests. Every nonpassing row and original reason is retained in each run’s REPORT.md/summary.json. Remaining released-binary versus development-build limitations are in the [runbook](../../release/POST-RELEASE-VERIFICATION.md).

## Resources

See [linux-resources.json](linux-resources.json) for every named container and owned host staging/build directory, including final state. Container removal destroys all contained source worktrees, sandboxes, runner temporary directories, package caches and tooling environments. The host target directory and helper source worktrees are removed after the last run. Evidence directories in this report are intentionally retained.

Implementation milestone: `3998a3891`; migration fixture: `ac511749e`; source permissions: `d1e8c1573`; source pinning: `2f56a5c5a`; provenance contract check: `e79c6eae0`. Use summary.controller_sha256 for the exact copied verifier bytes. summary.controller_sha is the public checkout HEAD, while container.controller_commit identifies the host controller checkout; current launches snapshot it before execution. Early diagnostic launch metadata predates that snapshot fix. Where installer and archive controller hashes differ, the change is only in the later Markdown gap-reason formatter; their executable checks use the same corrected source-permission and migration-fixture logic. The harness-proof milestone is `96bc467a9`; the final evidence commit is reported in the handoff. Compiler output and admission loads are retained under linux-build-logs.

unverified
