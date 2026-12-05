# Demo readiness

## Published-binary preparation update

The [release-binary fix report](../reports/v1.0.0-demo-release-binary.md) supersedes
the preparation requirements below: installed v0.9.0-beta.1, Python 3 and tmux
now suffice. No Cargo example or development state channel is needed. The Python
loopback fixture and rendered-screen driver prepare and verify all five
checkpoint launchers at 120×36 and 100×30; offline preflight needs no real key.
The [walkthrough](walkthrough.md) starts with the two-command real-model path,
then the deterministic offline alternative and current filming cautions.
Historical gate/capture receipts below describe their original source snapshots.

## Remaining risks, highest severity first

| Severity | Risk on this path | Recording decision / recovery |
|---|---|---|
| **High** | Provider latency, free-model availability and real answer quality cannot be guaranteed. No real provider calls were made for this work. | Bound the optional live start to eight seconds. Cut to completed results with the explicit source/time-skip labels in the script. Run owner-only `preflight.sh --live` off camera. |
| **High** | A real member failure cannot be scheduled reliably. An offline failure must not be presented as a real outage. | Use the rotating-failure fixture, visibly labelled as synthetic. Patch really fails and another model really takes over inside the app; only provider responses and prices are canned. F7 retains the recorded replacement. |
| **Medium — validation** | The required full workspace gate completed on the earlier integration snapshot with 13 failing targets. All 13 pass after the integration refresh, but the complete aggregate was not rerun after that merge and the final metadata polish. | Treat final whole-workspace verification as incomplete. The demo has focused regressions and actual two-size captures; run the final release gate before release sign-off. |
| **Medium** | Large output reservations trigger context recovery before the paid fixture tournament and PRD. A naive extra Enter can cancel a separate Y/N cost card. | Script the highlighted shorter-plan/summary choices, and label the skipped work. Use **y** only on an explicit Y/N cost approval. No cap increases on camera. |
| **Medium** | PRD generation may use partial input coverage; the fixture finishes with unresolved Nancy findings and a failed DoD check. | Keep those warnings in view. Say the workflow completed, then review the artifact; do not claim the plan passed all checks. |
| **Medium** | Startup still needs model metadata even with `--no-ping`; a disconnected fixture restart fails. | Generated offline launchers start a fresh owned Python loopback provider and stop it on exit. Preserve this checkout, the preparation directory, installed binary, Python 3 and saved files. |
| **Medium** | Daily limits are session-ledger admission controls, not a paid per-run provider hard cap. Probe spend bypasses Squad's ledger. | Preflight requires the exact session leaf, subtracts reservations, checks unknown calls and today's saved override. Live preparation permits free-priced models only; tiny paid probes have a separate conservative bound below $0.05. |
| **Medium** | PTY captures cannot establish native font rendering, emoji widths, terminal shortcuts or recording crop quality. | Rehearse the exact owner's terminal at 120×36; 100×30 is also captured. No native screenshot/accessibility certification is claimed. |
| **Medium** | The chaos fixture’s long Nancy revision contains repetitive synthetic prose and many failure reasons. | Use the saved chain menus and PRD reader for the main take; cut immediately after Nancy admission instead of presenting its streaming body as model quality. |
| **Low** | Sub-cent totals can round to $0.00 on the budget strip. | Show the saved tournament/Nancy Run details for the more precise per-run amount; identify fixture prices as synthetic. Pending and unknown are not actual zero spend. |
| **Low** | Leaving the PRD reader can offer expert mode. | **n** keeps guidance. It is in the script; it is not a stuck run. |
| **Low** | The installer follows the published stable channel, which differs from the rehearsed v0.9.0-beta.1. | Record the candidate version slate; show the install line without executing it during the take. |

## Delivered and checked

- [Six-minute beat sheet, 90-second cut and terminal/recovery setup](walkthrough.md).
- [Offline-first preflight](../../scripts/demo/preflight.sh): labelled pass/fail and fixes; no environment-file reads; key presence only; terminal, theme, candidate version, prepared binary/session/PRD and selected session's remaining daily limit. `--live` authorizes exactly two tiny completion requests after checking pricing; raw errors and credentials are suppressed.
- [Session preparation](../../scripts/demo/prepare-session.sh): fresh directories only, private HOME/config/data, explicit `/dev/null` environment file, actual app-driven chain, checkpoints and generated launchers. Existing output is rejected. Optional live preparation is limited to three explicitly selected, catalog-free members and a fourth distinct free judge.
- Small product fix: F7 saved-material and call details retain plain-language automatic-replacement notices, including ordinary Patch work without a contest ID. The existing end-to-end Patch fail-over test now asserts that the notice survives completion and that the saved PRD includes the known session ID instead of “not recorded.”
- Rehearsal fixes: use `squad catalog` for credential-free proven-model discovery; `squad models` requires a resolved room. The driver waits through the transient failed-reply state during automatic Patch replacement and asserts that the replacement is visible in F7. Replacement member names may vary; the narration follows the actual notice.
- [Text evidence and source manifest](captures/README.md): actual candidate/review-state output at 120×36 and 100×30, dark theme. Synthetic responses/prices throughout. Text is captured from tmux's PTY; raster images and private fixture state remain outside Git.

## Validation

The supplied full gate was run to completion with six Cargo jobs in the dedicated target directory. Formatting and Clippy passed; workspace tests exited 101 with 13 failing targets before the integration refresh. After merging `baab6cb4a`, all 13 targets passed on recheck, along with the new Forge summary regression. The final session-metadata/Patch regression and another complete Clippy/format check passed. No second full aggregate run was made. Live probe transport and pricing are tested with mocks. Live preparation is statically checked and uses the existing headless plan command; real provider execution remains unverified. This is deliberate: the owner authorized no provider calls from this task.


- Final offline capture: **139 text frames**, dark theme, 120×36 and 100×30. Both complete chains assert Enter-only dispatch and six durable automatic-replacement notices; each generated checkpoint restores the expected next action. F7 visibly names the Patch replacement in both sizes. The actual saved PRD opens, reaches its last page and retains the session ID.
- Both actual PTY preflights pass offline: synthetic known spend **$0.003510**, pending **$0.000000**, unknown calls **0**. No live probes were executed.
- Eight Python contract tests, Python compilation, Bash syntax, and ShellCheck **0.11.0** pass, including the generated resume launchers.
- [Validation summary](validation/summary.json), [original aggregate log](validation/full-gate-before-refresh.log.gz), [13-target recheck](validation/integration-recheck.log.gz), [final metadata regression](validation/session-metadata-regression.log.gz), and [capture completion](validation/capture-run.log.gz). Committed logs have ANSI control codes removed and credential-like strings redacted; raw originals remain outside Git.

The prepared recording directory and preserved executable paths are in the [capture manifest](captures/manifest.json). Keep those artifacts and this checkout until recording is complete. The dedicated `~/squad-targets/demo` build directory is removed after validation; the preserved recording binaries live separately under `~/squad-demo/`.

The [post-cleanup smoke capture](validation/resume-after-cleanup.txt) and [result](validation/resume-after-cleanup.log.gz) verify an actual restart after the preparer exited and the Cargo target was deleted. Resume uses the persistent base Python interpreter and standard-library fixture management, so it does not depend on uv’s temporary capture environment.

## Release integration reconciliation

The release integrator cherry-picked the final session-metadata, persistent-resume and evidence commits individually, bringing only their required demo scripts/documentation into the newer release union. The old branch was not merged wholesale. The earlier replacement-history prerequisite was ported into the current F7 controllers after an actual rehearsal exposed its absence. The existing Patch chain regression now asserts both visible F7 history and the known saved session.

The current reader deliberately keeps Run details behind `d`; the beat sheet and driver use that control before inspecting session and per-run cost. The 139 committed frames above remain historical evidence from their recorded source, unchanged. A new integrated offline rehearsal passes all prepared checkpoints, explicit reader details and visible Patch replacement history. A separate resume after preparation exits uses the system base interpreter with no pyte installed and no inherited Python dependency paths, opens the completed result with a known session, exits zero and leaves no owned provider. No live requests were used.

Integration checks pass 53 affected Rust tests and ten standard-library Python contracts, including provider startup/timeout cleanup and persistent-interpreter launchers. Python compilation, Bash syntax and ShellCheck 0.12 pass. The previous release head `b3b4f5105` passed the exact full gate at 3,724/0 with 16 existing ignores; its CI was cancelled as superseded when this required demo delta arrived. The exact full gate and fresh Linux/macOS CI are rerun on the reconciled head and reported at handoff. This does not upgrade the original worker’s limited aggregate receipt or claim native recording/accessibility verification.
