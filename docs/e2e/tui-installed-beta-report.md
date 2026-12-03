# Published beta installed-artifact check

The public installer downloaded and checksum-verified **v0.9.0-beta.1** for
Apple Silicon into `/tmp/squad-installed-beta1-proof/bin/squad`. No development
binary was substituted. The installer itself was downloaded from the public
main-branch URL; its SHA-256 and the installed artifact hash are recorded in
[tui-installed-beta-results.json](tui-installed-beta-results.json).

| Table | PASS | FAIL | Needs dev build | GAP | Total |
|---|---:|---:|---:|---:|---:|
| Journeys | 10 | 6 | 376 | 0 | 392 |
| Feature rows | 21 | 40 | 697 | 3 | 761 |

Complete invocation: **46.401 seconds, exit 1**. All registered journeys are
accounted for. Review-state is absent from the published binary, so 376 journeys
that assert that channel are explicitly NEEDS_DEV_BUILD. Four of the 20 native
PTY contracts also require that channel; the remaining 16 executed against the
installed file. Ten passed, including setup, navigation, terminal restoration,
interruption and hangup recovery. No hook-dependent assertion was weakened. The newer canonical audit also uses review telemetry and is explicitly counted as needing a dev build.

Six current contracts fail against this older beta:

| Contract | Observed beta difference |
|---|---|
| Enter-only free chain | Stops matching the current next-step contract at the older “For: Attack the plan” quote screen. |
| Enter-only paid small-context chain | Same older attack-quote flow; the current quote/context-repair wait does not match. |
| Resumed PRD budget/model repair | Current next-paid-chain quote contract does not match the beta's attack-quote screen. |
| Guided/expert short PRD path | Current PRD confirmation contract does not match the beta's “For: Write PRD” quote screen. |
| Malformed writer marker | Startup leaves an additional directory (5 rather than 4), predating the new startup guard. |
| Session rename/delete | The picker has no current session-action footer; this beta predates the new controls. |

These are retained FAIL results, not expected passes. The first four are visible
flow/contract differences; this run does not prove that the beta cannot finish a
chain when driven according to its older interface. Exact assertions and rendered
screens remain in `/tmp/squad-tui-beta-installed-release-final/pty-*.log`. The development
candidate is checked separately against the same current contracts.

The run used the existing prebuilt native PTY kit with SQUAD_E2E_BINARY pointing
to the installed artifact, private test stores and loopback fixture providers.
There were no real provider calls. The installer did not modify shell startup
files. [tui-runner.md](tui-runner.md) documents the portable macOS/Linux invocation;
this receipt proves macOS execution only.

unverified
