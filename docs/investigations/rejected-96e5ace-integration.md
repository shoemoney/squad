# Rejected 96e5ace integration repair

Base: 96e5ace22b562240d91ca88814fc1ca32b85b810. Independent dev3 gate remains REJECT: 2298 passed, 11 failed, 11 skipped. No full tests or builds were run on dev1 for this repair.

## Concrete corrections

- Terminal SIGINT restoration: competing cleanup can own RESTORING while the signal path exits. Incorporates terminal-only changes from owner commit 8c310374d978a60b792e64c30c3f90ec1b334a4d. restore_now waits for restoration ownership to clear before returning to a process-exit caller. Includes the owner's competing-restoration unit regression. Unrelated v0.7 report/changelog changes excluded.
- Preflight geometry: measurement used width minus four while rendering uses the bordered inner width (width minus two), and reserved four rows instead of two borders plus one controls row. Measure at the rendering width and reserve three rows. Search fee text added a fifth table field but the label array still had four entries; add Search before Breakdown. Assertions and monetary figures remain intact.

## Outstanding failures requiring remote diagnosis

- CLI hangup recovery: persisted interrupted jobs are initially unfinished but both become failed on restart. Root cause is not established; inspect resumed attempt errors and fixture request consumption before changing runtime recovery.
- PRD save golden: stalls at MUST_HAVES; sparse revision: revise remains queued at attempt zero. Recovery controls stop at 21/21 and 27/27. These are durable dispatch/progression observations, not evidence that a longer timeout is appropriate.
- Crosscheck extraction/replay: rule work remains running; repair case has cell work running. Need provider captures, runtime task outcome and lease/accounting evidence from targeted reproductions.
- Forecast recovery: crash fixture shutdown exceeds eight seconds. Need worker cancellation/task stacks to distinguish provider cancellation, router backpressure and shutdown accounting.

Inspected finished remote fixes: fix/hangup-spin ends at dfeb53df with inherited lease cleanup da44fd9d; fix/ci-barrier-replay ends at 9580e3cc (already ancestral); fix/pty-regeneration-timeout ends at dbce864e (already ancestral). dfeb53df depends on newer terminal exit infrastructure absent from this head and was not incorporated. No timeout increase, skip or retry added.

## Validation pending

Remote targeted checks: terminal_restoration::sigint_restores_the_terminal_and_exits_130, process_exit_waits_for_the_competing_restoration_to_finish, preflight_is_an_aligned_table_that_never_cuts_a_figure_in_half. Then reproduce remaining failures with request/task diagnostics, repair them, and repeat the independent full gate. This branch is an incomplete repair candidate and must not merge or release.
