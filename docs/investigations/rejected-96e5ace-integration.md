> 📚 Historical record (2026-11-30); describes the project as it was then. For current guidance see [the living documentation](../../README.md).

# Rejected 96e5ace integration: repair outcome

The independent dev3 gate for `96e5ace22b562240d91ca88814fc1ca32b85b810` **failed**: 2,298 passed, 11 failed, 11 skipped. That historical result and the original failed soak remain failed. The later candidate `add8d693a76e816a36179da2dbea0f360cc238a4` passed a separate full offline gate on dev3; see [the todo-cycle report](rejected-gate-todo-cycle.md). This is acceptance of that exact candidate for the requested gate, not a release, main merge, new soak result, or production-throughput finding.

## Repair path

| Area | Accepted candidate change | Verified limit |
|---|---|---|
| Terminal SIGINT | Incorporates the terminal-only restoration completion fix from owner `8c310374d978a60b792e64c30c3f90ec1b334a4d`; process exit waits for a competing RESTORING owner. | The new wait and real SIGINT restoration regressions pass. A blocked restoration has no established bounded exit. |
| Preflight | Measures at the bordered inner width, reserves two borders plus one controls row, and labels the fifth field Search. | The existing geometry assertion passes. |
| PRD and Forecast | Reuses the same identity regex sequence within each redaction traversal instead of compiling it for every prose leaf; Forecast also initializes its constant numeric-withholding regex once. | Workflow, privacy and recovery checks pass. No arbitrary CPU-starvation guarantee. |
| CLI hangup recovery | Waits for durable completed work before sending Ctrl+C, after visible recovered replies. | Candidate passes; latest baseline controls did not reproduce the old failed-row symptom, so causality for that symptom is unproven. |
| Crosscheck | Batches the synthetic SSE payload into 64-character events, retaining the complete payload and assertions. | Fixture repair only; high-event-count production throughput is unproven. |

The earlier `6429556a` investigation state had the terminal and Preflight corrections but still listed hangup, PRD, Crosscheck and Forecast failures as outstanding. The subsequent candidate addresses those test failures and passes the independent full gate. The original failure counts above are retained as historical evidence.

## Candidate boundary

The exact candidate contains the three frozen ancestors `fd99720dc55bace59159e8110446742ccf39836f`, `499b2a25c5832943b0e2ed44904660cedc5f25a2`, and `36745de271bbfc1ecb875be4ea4e6f41f9641ad9`. The independent dev3 review found no blocking source objection and verified all eleven previously failing tests passed. No soak was rerun. One leftover owned test process was terminated after the gate; its origin was not diagnosed. See the linked report for gate commands, counts and evidence locations.
