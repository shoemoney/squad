# Historical integration log

This preserves intermediate decisions and results. They are superseded by [the current RC report](report.md); intermediate gates are not final-union verification.

# v0.8.0 release candidate

The candidate joins the guided, status, engine, MCP, TUI review, proven-models and eligible rendering work on `integration/v0.8.0-rc1`. The corrected pre-polish Rust source is `2ad6324d99f11d88f4d4ae760d382fcdc21ca855`, version 0.8.0 dated 2026-12-02. Validation is in progress. No main push, force push, tag or release publication was performed.

## Integration

| Branch | Merge | Conflicts and resolution | Focused check |
|---|---|---|---|
| `integration/v0.8.0-merged` | `f6bf3892` | None | TUI result tests passed; all TUI targets compiled |
| `fix/v0.8.0-round6` | `d2931c12` | CHANGELOG retains both entries; now_what keeps cause-specific recovery and limits room-card controls; session combines the newer scoped execution implementation with the presence-only fallback and terminal-clock suppression | now_what 32, round6_status 4, terminal_states 28 passed |
| `fix/v0.8.0-attack-engine` | `e4e45aad` | None | Four offline attack-chain tests passed |
| `fix/v0.8.0-attack-engine` refresh (`f18806a8`) | `b99d6bdd` | Fixture inventory named the same five scenarios in a different order; keep every name and exact count 35. Owning mode recovery runs before the watchdog, preserving admitted retries | 11 attack workflows, 1 all-work-kind watchdog, 13 recovery and 4 attack-chain tests passed |
| `fix/v0.8.0-attack-engine` final report (`058593bf`) | `c24bfa97` | None; documentation only, Rust tree remains byte-for-byte identical to the verified source | Existing full Cargo and CI gates remain applicable |
| `tools/review-kit` | `8cf8f934` | None | Shellcheck passed; docs/scripts only |
| `docs/reference-tuis` | `3c79dc2c` | None | Docs only; unchanged compiled tree |

Each passing merge was pushed. Round-six and attack-engine tests had two old `Working` clock assertions; they now assert `openai: this attempt` and preserve the original terminal suppression and offline-gap checks. No timeout, behavior assertion or test was removed.

## Release fixes

- Deterministic result errors select model repair for missing judges/context limits and key repair for rejected credentials. The unchanged Retry row explicitly says unavailable with its reason in guided and expert forms; its letter key cannot start another attempt.
- Save recovery requires a failed save job or failed chain persistence. A failed contest with already-saved material does not create a Save recovery row.
- The shared menu leaves the numeric column blank from row ten onward, aligning the letter keys in grouped, icon and plain menus.
- Active provider work receives working/stop guidance, even if billing has unknown costs. Accounting-only wait guidance appears after execution ends.
- Findings still recommend Patch; a completed patch recommends Nancy; clean Nancy recommends the PRD. The existing path regression covers these choices.
- Workspace package and internal dependency versions are 0.8.0; member crates inherit the workspace version. Lockfile external package versions remain unchanged.
- CHANGELOG has one dated 0.8.0 section with the corrected lead first. README adds the release overview, pending RC roadmap row, install pins, keyboard and CLI flags, and direct MCP review table. Historical recording captions retain their actual versions.

The draft was checked against guided start and MCP mode code: three start choices, five direct review tools alongside the legacy tools, and default three rounds only for Nancy and Grill. Leave is labelled Back to the room in current code, so the draft's proposed friendly leave quotation was corrected. Release-facing README and changelog contain no em dashes.

The setup check exposed a stale final command when `CARGO_TARGET_DIR` was overridden. Setup now prints the actual absolute binary path with shell quoting. The real-doctor script parses and launches the displayed command with `--version`; both setup checks and shellcheck passed again after Nextest, including launching the displayed path. This shell-only correction does not change the Rust source tested at `b99d6bdd`.

## Validation

Manual inspection of the first sixteen native final screens found that HTTP 429 still fell through to a generic judge failure, despite the transport error retaining status 429. The summary now names rate limiting and directs waiting for retry-after before retrying or choosing another model. The restored-transport regression covers both HTTP 429 and typed RATE_LIMITED. The before screen is in `before-429/`; complete initial recordings remain at `/data/review-kit/initial-c24bfa97-captures`. Final gates and captures are repeated on this correction. The passing gates below predate that final cause correction and are retained with `-before-429` names until replaced by final results.

The first full gate recorded 2,808 passed, 2 failed and 15 ignored (exit 101). It found the fixture inventory test still expecting 30 scenarios after the attack branch added five. Its exact count is updated to 35, and all five new names are asserted explicitly. The guided menu golden files also required the requested blank numeric column above nine; their only changes replace `-.` with aligned spaces. The initial failed log is retained; it is not passing evidence.

The corrected pre-polish exact full gate passed on Rust source `2ad6324d` with exit 0: formatting, all-target workspace Clippy with warnings denied, and Cargo test summaries of **2,842 passed, 0 failed, 15 ignored** (388 summaries). This represents **2,840 distinct tests** plus two supervised child summaries, one each in WAL connection lifecycle and event-loop shell. The three setup scripts and shellcheck each exited 0. Final serial Nextest is deferred until the remaining release merges land.

The first serial Nextest process on the final union was interrupted with signal 143 after 249 passes and no reported failures. Its raw log is under `validation/interrupted-final-nextest/`; it is not a passing gate. The exact requested command was restarted in its own runner session, without changing Rust or retrying any failed assertion.

Earlier passing Cargo and Nextest logs are retained with `-before-429` names as historical evidence only. Commands, raw logs, source provenance, JSON totals and persisted exits are under `validation/`.


## Merge-first steering

The required review-engine, review-MCP, review-TUI and proven-models branches were merged in order and pushed after focused checks: 15, 19, 48 and 32 passes respectively. Their merge commits are `71120df2`, `5c9dfe09`, `0dfa377d` and `9ae9e6a2`. Changelog conflicts retain every entry beneath the release lead. The proven-model module conflict retains both modules; its admission overlay renders before the final untrusted-cell sanitization.

The green render-path branch was included at `e8ad6381` after its published full gate (2,814/0/15, exit 0). Three focused render/security checks passed after merging. Markdown retains the sanitization function plus the borrowed-painter equality test. `polish-d` at `99bb3edc` had no published gate report at its turn; event-loop at `d1294432` still reported its full gate being rerun. Both are skipped under the explicit green-gate condition; see `optional-merge-decisions.json`.

No scenario or guided capture walk ran during this merge wave. The next full gate, serial CI run and regenerated captures target the final union. The interrupted 55e3 gate is retained under `validation/superseded-55e3/` with exit 143 and is not passing evidence.

The large fixture audit also caught quota-forfeited answers in the first walk. The corrected fixture preserves the production 32 KiB entry limit, uses bounded valid plans and valid one-line ranking critiques, then checks the actual saved report is at least the named 74 KiB before follow-ups. It records accepted entry sizes, saved report bytes and zero forfeitures in `large-result-proof.json`; it does not claim a single 74 KiB tournament entry fits the 32 KiB limit.


## Serial CI recovery finding

The final-union serial CI run found the Grill deadline test reporting zero timeout-labelled passes instead of one. Generic lease recovery could clear an expired started attempt before the owning Grill driver recorded its cause. Lease recovery now stores the timeout cause first for expired started Grill work. The existing regression deterministically runs generic recovery in the same transaction as backdating the deadline; its original exact timeout count, retries, late-answer rejection, final state and accounting assertions remain intact. The regression and all 16 Grill workflows plus five store attempt-recovery tests passed.

The failed serial attempt was stopped for this correction after 1,078 passes; its summary counts two failures, including the test interrupted by the stop. The actual assertion failure and interrupted run remain under `validation/grill-race-before-fix/`. The pre-correction passing Cargo gate and script checks are retained under `validation/before-grill-recovery/`. Final verification is repeated on the correction before captures.


## Remaining release merges

New steering received at 07:59 UTC on 2026-12-02 replaces the earlier optional-skip decision: finish the current corrected Cargo gate and script checks, push that result, then merge polish-D immediately with focused checks. Event-loop, polish-E and the README flare branch follow in that order; v0.9 help-everywhere is excluded. Event-loop/polish-E have a 09:29 UTC cutoff. The final full gate, serial CI command, scenario walk and guided captures follow the resulting union once. Any snapshot conflict is resolved by regeneration and diff review, never by hand-merging golden files. Earlier optional decisions remain historical evidence of the previous merge condition.

The corrected pre-polish full gate and all four script/shell checks completed with exit 0 on `2ad6324d`. Raw Cargo totals remain 2,842/0/15, representing 2,840 distinct tests. The strengthened Grill race test passed in that sweep.

Polish-D merged without conflicts at `2a81bafc`, pinning its updated head `56bc8c06`. The 16 focused TUI suites passed 207 tests, including the RC recovery tests and final sanitization boundary. Snapshot regeneration produced no differences; no golden file was hand-merged. CLI PTY, protocol saved-followup and core export checks also passed (see `validation/polish-d-followups.log`).


New steering adds chain-A and chain-B after run-08 failed to reach a saved PRD on either real-model tier. Both must be merged before the final gate. The 09:29 UTC cutoff now applies only to event-loop. Ready branches are merged as they land with focused checks and a push. While waiting, the RC binaries were retained outside Cargo output and `cargo clean` removed 19,090 files / 274.7 GiB with exit 0. Dev2 has no build running. The eventual final capture binaries will be rebuilt from the final union.

The README layout branch merged at `c67b39db` (head `6b8118d1`). Its one conflict moved the guided/start-free sections; the reviewed layout is retained and all 13 newer semantic edits are reapplied, including readiness, upgrade and cause-repair details. Static release-claim checks passed. The capture helper now checks the current one-row expert key strip and records the labelled `? more` list. Its predicate accepts all six current expert golden screens; the final native walk remains pending.

Polish-E merged at `2573b204`, pinning `1f85c55e`. Its only conflict was CHANGELOG; both polish entries remain below the corrected lead. Nine focused suites passed 118 tests with zero failures/ignored: reader, PRD/export/save contracts, polish-D compatibility, plan-chain recovery and untrusted rendering. Later worker corrections remain eligible before the final gate.

Chain-B merged without Git conflicts at `a8928f63` (head `78441820`). Focused testing found one semantic collision with polish-E: `compact_report` shortened a path that Chain-B correctly required intact. A width-aware presentation helper now performs the shortening only while composing the transcript; full report locators remain unchanged. The exact-path assertion is preserved and adds width/filename checks. The corrected 12-suite focus passed 140/0/0, including judging cards, resume menus, footer truth, widgets, plan chains, deterministic repair and polish-E. The initial failing log is retained with exit 101.

The early chain-A push merged at `2b6ab966` (head `5f285989`), with a changelog-only conflict retaining both chain entries. It repairs oversized tournament answers once and rejects exhausted oversized entries instead of publishing completed placeholders. Focused member/tournament/export/deadline and encoded-bound tests passed 80/0/0. Reservation/role-failover/model-recovery follow-up work is still pending; this early merge does not trigger the final gate.

Chain-B update `fb0536a3` merged without conflicts at `22c485d8`. It exercises displayed hints, retains resume reminders across menu rebuilds and retires settled status rows. Nine affected suites passed 118/0/0, including unchanged path preservation and widget snapshots.
