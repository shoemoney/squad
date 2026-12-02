# Round 6 status and confirmation fixes

Branch `fix/v0.8.0-round6`. Offline only; no provider calls or real credentials.

- F4: attempt clock labels its scope and published allowance, resets on attempt/status changes and provider attempt limits. Terminal work is excluded from execution even while accounting remains outstanding. Whole-contest elapsed time is no longer mixed with attempt limits. Remaining limitation: phase progress remains in the contest transcript rather than a consolidated vote-count status row.
- F5: recovery sentences are separate Markdown paragraphs. **Open:** deterministic retry default/availability and save-recovery gating are in `now_what.rs`, explicitly excluded from this worker's territory. No result-menu code was changed.
- F6: at most one attempt/progress row and one exceptional notice row; recovery precedes pacing notices, with `+N notices · F7`. Full text and provider diagnostics open with F7. A nine-presence 80×24 layout regression measures at least fourteen transcript rows. Existing outcome rows remain for terminal results.
- F7: paid preflight displays Cancel selected; Enter/Esc cancel, literal Y approves. Stop confirmation displays Enter keep-running as selected; Enter dismisses the stop arm without submitting a draft.

## Failure surface sweep

- Pre-start protocol recovery (`recovery.rs`): core supplies selected available repair options; unavailable choices retain reasons.
- Setup ping/scan failures (`wizard.rs`, `startup.rs`): retry/back/continue/exit controls; no save-result recovery.
- Ordinary failed work (`session.rs`): retry bound to unsuperseded failed ordinary work; contest work is excluded.
- Terminal no-judge card (`widgets/contest_status.rs`): separated wrapped recovery paragraphs.
- Guided failed result (`now_what.rs`): OPEN; unchanged retry is selected for `!good`, and save recovery uses broad `result.error` rather than save-failure identity. Reserved territory. Required integration fix: disable deterministic unchanged retry, select Models, and gate Save on an actual save failure.
- Storage/export errors (`save.rs`, UI): existing repair/retry recovery retained; summary keeps storage cause ahead of accounting.

## Confirmation sweep

- Paid debate/contest admission (`widgets/preflight.rs`, `app.rs`): Cancel selected; Enter/Esc/N cancel; Y approves. Key-dispatch regression covers all four.
- Paid scan consent (`wizard.rs`): existing Free default on Enter; explicit paid key remains required.
- Stop arm (`app.rs`): selected keep-running on Enter, Esc repeats stop within two seconds, Ctrl+C exit.
- Follow-up source/price confirmation (`now_what.rs`): reserved result-menu territory, not changed; requires integration review for the same default rule.

## Validation

Focused tests: **162 passed, 0 failed**, including help_coverage 46, dead_end 22 and palette_safety 14. Outcome tests retain styling and adjacency assertions at the newly recovered rows. The former four-row notice assertion now searches the rendered screen; no recovery requirement was removed.

Captures and full-gate results are recorded below after execution.

Capture driver: `scripts/round6-status-evidence.py` reuses the existing X11/xterm/tmux evidence harness and loopback Rust provider. The disposable settings file forces the paid threshold to zero, so the preflight can be captured without approval. Three paid entrants are selected; no confirmation is approved. Earlier driver attempts selected two entrants or used the default auto-confirm threshold; those fixture mistakes are not product failures.

| Finding | 80×24 evidence | 140×42 evidence |
|---|---|---|
| F4 scoped clock / F6 nine-member room | [dark clock](80x24-dark-attempt-clock.png) | [dark clock](140x42-dark-attempt-clock.png) |
| F6 detailed notices | [F7 dark](80x24-dark-status-details.png) | [F7 dark](140x42-dark-status-details.png) |
| F7 paid default | [dark](80x24-dark-paid-confirmation.png), [mono](80x24-mono-paid-confirmation.png) | [dark](140x42-dark-paid-confirmation.png), [mono](140x42-mono-paid-confirmation.png) |
| F5 still open in reserved menu | [cancelled result](80x24-dark-cancelled-confirmation.png) | [cancelled result](140x42-dark-cancelled-confirmation.png) |

Visual limitation: the first clock frame can precede the provider limit notice; subsequent frames show the published allowance. F7's detailed notice panel wraps but can clip long diagnostics at the bottom; its Esc/q exit remains visible. The accounting notice can still appear during running execution. These captures establish layout and selection, not real provider timing.

The final capture run reached all 16 indexed screens (four unchanged scan-consent screens plus twelve changed state/detail/confirmation/cancelled-result screens). All twelve changed captures were opened and visually inspected at their actual dimensions. Cancel selection is visible in dark and mono at both sizes. Cancelled result captures also prove that no running clock survives that terminal transition, while exposing the still-selected disabled retry in the reserved result menu.

Full-gate follow-up: the canonical PTY audit exposed quote previews overwriting the shortened notice row, hiding “type your follow-up”. Quote preview placement is corrected to the bottom of the transcript, keeping the notice separate. The initial full gate's PTY failure is retained in its log; targeted verification follows after the gate finishes.

## Final gate accounting

The requested full gate ran once: formatting **passed**, workspace all-target Clippy **passed**, workspace tests **failed** with raw Cargo summaries **2,764 passed / 21 failed / 15 ignored**, twelve failing targets. Raw failures include the deadline child duplicate. Follow-up TUI run: **932 passed / 3 failed / 13 ignored**; the three remaining assertions exposed sending/rejection visibility and old stop text. After their corrections, focused TUI recheck: **100 passed / 0 failed**. Canonical CLI PTY audit: **1 passed / 0 failed**, including quote focus, regeneration, export, stop and recovery. Final TUI all-target Clippy also passed. Updated snapshots were inspected; changes recover notice rows, move popup boundaries and preserve the new default controls.

**Not a clean full gate:** a second workspace gate was not run. F4 and F6 are partial against the complete requested status design (vote counts are still in transcript; long F7 diagnostics lack scrolling). F5 deterministic failure defaults/save gating remain reserved territory. F7 paid admission and stop defaults are implemented; follow-up confirmation remains reserved. Integrate the reserved-menu fixes and run the full gate before acceptance.

Final head `a6825562`: **135 focused tests passed / 0 failed**, including help_coverage 46, dead_end 22, palette_safety 14. All sixteen captures regenerated against this binary; all twelve changed-state PNGs opened again and inspected. The summary now retains unknown cost, notice count and Esc; paid Cancel defaults remain visible. Final snapshots and canonical PTY verify the quote/action corrections. The initial full gate was on the earlier implementation, so workspace-wide success on this final head is **unverified**.

Cleanup: `CARGO_TARGET_DIR=/data/cache/targets/round6 cargo clean` succeeded, removing 18,381 files / 193.5 GiB. No other target directory was cleaned. Wiki lint passed; durable status and verification limits were committed and pushed.
