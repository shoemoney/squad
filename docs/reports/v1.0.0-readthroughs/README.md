# Independent read-throughs, 2026-12-04

Reading-only reviews by separate reviewers who did not write the code. Nothing was built or run; every
finding is a reading of the source and needs a failing test before it is called fixed.

| File | Scope |
|---|---|
| `batch19-A.md` | Batch 19 (`wip/batch-19-frozen`, 97b1a2184): provider requests, prices, routing |
| `batch19-B.md` | Batch 19: quota pause, resume, ledger (squad-core) |
| `batch19-C.md` | Batch 19: terminal app keys and screens while work is paused or queued |
| `batch19-D.md` | Batch 19: CLI changes and the end-to-end inventory |
| `catalog-check.md` | `fix/v1.0.0-catalog-refresh` (d7fd59235) against the provider's live public list |
| `release-docs-check.md` | Changelog "Unreleased" and the 1.0 notes draft against the code |
| `free-pass-mitigations.md` | The 35 open rows of the free-model defect ledger: what the product can catch or label |

Second wave, same day:

| File | Scope |
|---|---|
| `spend-limit-map.md` | Every path that can send a paid request, traced to its admission check |
| `small-terminals.md` | Layout and resize behaviour outside the two tested terminal sizes |
| `store-robustness.md` | Crash, full disk, two copies, deletion, upgrade and paths in the store |
| `saved-docs-and-flow.md` | `fix/v1.0.0-saved-documents` and `fix/v1.0.0-integration-r10b-reconcile` |
| `install-paths.md` | Installer and uninstaller, situation by situation |
| `flake-hunt-audit.md` | `test/v1.0.0-flake-hunt`: summary and handoff list (the per-test table is kept by the coordinator) |

Third wave: checks of the fixes themselves, and four more areas.

| File | Scope |
|---|---|
| `fix-check-prices.md` | `fix/v1.0.0-price-ceiling-all-requests` (a5abb6a21) against findings A1, A2 and the reset edge |
| `fix-check-quota-core.md` | `fix/v1.0.0-quota-resume-core` against B1 to B6 |
| `fix-check-spend.md` | `fix/v1.0.0-spend-admission` against S1, S3, S5, S7 and the zero-settlement finding |
| `fix-check-tui.md` | `fix/v1.0.0-tui-blind-c-f6` and `fix/v1.0.0-tui-blind-c-words` against F1, F6 to F9 and the Enter rule |
| `plain-mode-review.md` | Post-1.0 plain mode (`feat/v1.0.x-plain-interactive-r2`, ec97a30ee), all 35 scenarios |
| `cli-contract-audit.md` | `fix/v1.0.0-cli-contract-reconcile`: which side was changed for each of the 100 verifier rows |
| `free-chain-budget.md` | Request and time budget of the guided chain on free models |
| `upgrade-path.md` | Upgrade from the beta: migration, recovery copy, the way back |

Fourth wave: `fix-check-spend-2.md` (second read of spend admission, 6411ce4b2), `fix-check-installer.md` (259521c64), `fix-check-verifier.md` (the development-build rule, 68a3cb306), `help-truth.md` (1,120 in-app help claims against key dispatch on 4e592970e).

## Fifth wave (2026-12-04, 10:00 UTC)

| Report | Subject | Head read |
|---|---|---|
| fix-check-f6.md | deleting a session, four outcomes | c01baa749 |
| fix-check-catalog.md | retired models and the alias gate | ecea80077 and 0b82ff6c0 |
| fix-check-quota-core-2.md | quota pause and resume, B1 to B6 | e08dec5e8 |
| error-messages.md | every failure text a person can see (summary and worst 25) | release-1.0.0 d3577a5e9 |
| mode-consistency.md | 19 modes by 10 behaviours | release-1.0.0 d3577a5e9 |
| ledger-day-boundary.md | spend ledger at day and clock edges | release-1.0.0 and spend-admission |
| changelog-readme-truth.md | changelog and README against 613 commits | release-1.0.0 and docs/v1.0.0-final-sync |
| keys-and-colour.md | key map, colour independence, Esc, paste | release-1.0.0 d3577a5e9 |
| fix-check-paid-stall.md | the paid tournament that never ended | 33b0bed8e |
| fix-check-schema-28.md | saved-data version 28 and the recovery copy | f7eb65bc2 |
| fix-check-verifier-2.md | release verifier holes and installer follow-ups | dd0a3a8df |
| fix-check-help-truth.md | help and footers after the truth fixes | c4ec8280b |
| fix-check-words.md | stale price panel and guided-review Enter | 4672a994e |
| fix-check-f6-2.md | delete, restore and finish, second round | 6bf3d567d |
| fix-check-billing-notices.md | billing notices and the Today figure | c75e9c425 |
| fix-check-error-messages.md | error-message fix lane | 2170d6686 |
| fix-check-prd.md | free chain PRD stage recovery | 66dbe2a1d |
| fix-check-question-first.md | whole-job quote before question-first Debate and Grill | ffa0be01a |
| fix-check-words-2.md | no phantom pending price review, second read | e3aad6341 |
| fix-check-spend-3.md | spend admission at its stable head, third read | 4dea8f7b1 |
| fix-check-store.md | store robustness after its fixes | d33a38fc8 |
| fix-check-docs.md | changelog, README and upgrade notes after the truth pass | a04fb758b |
| fix-check-help-truth-2.md | in-app help and footers, second read | 47eaffe59 |
| fix-check-words-3.md | words branch since its cleared head, before main | 028d79cd2 |
| pre-main-batch-24.md | guided flow repair and fixture fix, before main | 0dd4b95f5 |
| fix-check-r2-keys.md | held Enter and price review ownership, recovery help | 0716b09ee |
| fix-check-f6-3.md | session delete and restore, third read | e0e18b288 |
| fix-check-upgrade-notice.md | once-only upgrade notice | c0fc5b751 |
| fix-check-quota-core-3.md | allowance pause and resume, third read, refusal fallback | 03d60fd0f |
| fix-check-paid-stall-2.md | paid tournament stall, second read | 9f26de0df |
| paid-start-inventory.md | whole trunk: every place paid work can start (109 sites) and its limit check | 0dd4b95f5 |
| fix-check-quota-held.md | held-allowance screen in the terminal app | 72775ba91 |
| fix-check-batch-25.md | two test-only repairs; is the limit per day or per session | d247ee181 |
| fix-check-spend-4.md | spend rules, fourth read | 01dafbb77 |
| way-out-defects.md | whole trunk: screens where a person must guess (43 fixable rows, distilled from an 802-state audit) | 0dd4b95f5 |
| fix-check-batch-25-2.md | the integrator's test adaptations for the words branch and its failure matrix | ae7875af5 |
| fix-check-one-admission.md | the one shared admission function, before others build on it | 7f43930d4 |
| fix-check-words-4.md | three regression repairs on the words branch | bdf2d5713 |
| fix-check-core-unit.md | allowance pause/resume and paid tournament as one unit | 076f0a728 |
| fix-check-one-admission-2.md | the shared admission function after its capability revision | f94df055d |
| fix-check-plain-mode.md | plain terminal mode (post-1.0 lane) | 5d3e43531 |
| fix-check-saved-documents.md | saved documents | e090b6961 |
| fix-check-f6-4.md | session delete and restore, fourth read | d554061f5 |
| fix-check-store-2.md | store after its fixes, second read | 17965ca38 |
| fix-check-never-guess.md | screens where a person had to guess | ebaefb6a2 |
| fix-check-help-truth-3.md | in-app help, third read | 0b48db51b |
| fix-check-small-lanes.md | free-model quality edits, PRD prerequisite check, flow follow-ups, speed fix | 12ed21110, 129626c87, 2a5036e56, 93d1083ce |
| fix-check-catalog-2.md | model catalog and retired models, second read | b3e6e16af |
| fix-check-core-unit-2.md | quota pause/resume and paid-tournament core unit, second read | 63199e255 |
| fix-check-words-5.md | terminal money words checkpoint: shared formatter, replaced seats | 9ceb72473 |
| fix-check-held-work-core.md | held free-allowance work in core: per-job paid quote, cancel, facts for the screen | 63199e255..26bc366b5 |
| fix-check-never-guess-2.md | terminal app "never guess" lane, second read | 51516d880 |
| fix-check-small-lanes-2.md | free-chain PRD finalization and free-model quality edits, second read | c5bffd3db, 4c575571b |
| review-journal-contents.md | what the terminal review journal can write, before it ships in the release build | 0dd4b95f5 |
| fix-check-docs-2.md | README, changelog and upgrade notes, second read | 81152d37f |
| fix-check-help-truth-4.md | in-app help, fourth read | 0b48db51b..5cd03e2cb |
| fix-check-one-admission-3.md | shared admission function, second revision | ce3f072c6 |
| fix-check-never-guess-3.md | terminal app "never guess" lane, third read (delta) | 51516d880..7cac09580 |
| fix-check-markdown-zero-width.md | zero-width characters in wrapped Markdown rows | 84e200624 |
| fix-check-store-3.md | store crate delta, third read | a263ffe40 |
| fix-check-help-truth-5.md | in-app help, final delta | 5cd03e2cb..8650ad4fb |
| fix-check-words-6.md | terminal money words: checkpoint to approval-key fix | 9ceb72473..766c61277 |
| fix-check-words-7.md | terminal money words: repairs after the sixth read | 766c61277..f301f2e91 |
| fix-check-f6-5.md | deleting the only session: kill tests, landing, keys | d554061f5..c6f5482b9 (own commits) |
| fix-check-words-8.md | terminal money words: frozen candidate | f301f2e91..3abe094ad |
| fix-check-core-unit-3.md | core unit after its full run: 80 reclassified tests, private proof, allowance names | 26bc366b5..e0fcb039e |
| fix-check-one-admission-4.md | shared admission function, third revision | ce3f072c6..676486e66 |
| fix-check-words-9.md | terminal money words: modified Enter guard and repair-row navigation | 3abe094ad..b7a87a690 |
| pre-main-batch-25.md | combined branch before main: merges, integrator test changes, release notes | 920c14846 |
| fix-check-plain-mode-2.md | plain terminal mode (post-1.0 lane), second read | 5d3e43531..357caa1df |
| fix-check-docs-3.md | README, changelog and upgrade notes, third read | 81152d37f..08067a147 |
| fix-check-f6-6.md | deleting the only session: modified keys | c6f5482b9..c7c85b67c (own commits) |
| fix-check-linux-tests.md | Linux artifact and installer test branches | 61b162084, 13907609e |
| fix-check-never-guess-4.md | setup wizard on the shared admission function | 7cac09580..19f912656 |
| fix-check-words-10.md | terminal money words: saved-repair Enter and visible-layer guard | b7a87a690..d4a22c4e6 (own commits) |
| fix-check-core-unit-4.md | core unit: admission merge, counts, PRD sizing, privacy | e0fcb039e..2dd15b7d7 |
| fix-check-free-quality-3.md | free-model quality edits, third read | 4c575571b..aa6bf7b04 |
| fix-check-f6-7.md | deleting the only session: unprinted keys removed | c7c85b67c..316a8f055 |
| fix-check-linux-tests-2.md | clean Linux release checks branch | 809fbf196 |
| fix-check-one-admission-5.md | shared admission function: native physical-send bridge | 676486e66..3c97f8a9d |
| fix-check-f6-8.md | deleting the only session: rejected input inert, controls match help (lighter Kimi read) | 316a8f055..354aa9e57 |
| fix-check-words-11.md | terminal money words: one repair policy function and its table | d4a22c4e6..dea82c253 |
| fix-check-core-unit-5.md | core unit: held-only paid quotes, seven rewritten tests | 2dd15b7d7..50e0f335d |
| fix-check-linux-release-checks-2.md | Linux release checks, second pass: change first | bdd0e3fc1 |
| claim-shards/ | docs claim check, shards 2-8: 1,175 true, 252 false, 829 cannot tell | release-1.0.0 |
| fix-check-tournament-peers-default.md | Tournament: participants judging by default (Kimi read) | a739bdad5 |
| fix-check-one-admission-6.md | shared admission: run ceiling, three outcomes, recovery rows | dc55f0280..635fde2d5 |
| fix-check-tournament-live-view.md | Tournament full live exchange view: change first | 5dc65b80c |
| fix-check-one-admission-7.md | shared admission seventh pass: change first, 18 of 29 closed fully | 635fde2d5..c14edcea1 |
| fix-check-free-quality-mitigations.md | free-model quality: prompts, Forecast warning, Tune label (Kimi read): one change-first row | 988f8568d |
| fix-check-one-admission-8.md | shared admission eighth pass: change first, 19 of 29 closed fully | c14edcea1..6accbaaeb |
| fix-check-tournament-live-view-2.md | Tournament live view, log file, default of four: change first | a739bdad5..998f8f1ce |
| fix-check-one-admission-9.md | shared admission ninth pass: change first, 22 of 32 closed fully | 6accbaaeb..85098ff8f |
| fix-check-core-unit-6.md | squad-core bridge wiring sixth pass: change first | 50e0f335d..234870c3d |
| fix-check-linux-release-checks-3.md | Linux release checks third pass: change first | bdd0e3fc1..7906faf82 |
| fix-check-never-guess-5.md | terminal never-guess fifth pass: change first | 489af60fa..201db437d |
| fix-check-saved-documents-2.md | saved documents second pass: change first | a010afe59 |
| fix-check-catalog-3.md | model catalog third pass: change first | 92ba22ccb..7d9fa0a5a |
| fix-check-forecast-warning.md | Forecast numeric warning fix (Kimi read): change first | 988f8568d..eb2defb00 |
| fix-check-core-unit-7.md | squad-core bridge wiring seventh pass | 234870c3d..09690bcb4 |
| fix-check-core-unit-8.md | squad-core bridge wiring eighth pass | 09690bcb4..d88f37316 |
| fix-check-core-unit-9.md | core d6424aed7 | Forecast native gate, Crosscheck overbill latch, Ping typed causes still partly open |
| fix-check-never-guess-6.md | never-guess a338d43d3 | High: follow-up Run recommended on estimate, not ceiling; refresh stall; hidden-Question cancel |
| fix-check-never-guess-7.md | never-guess a41ac0dbb | High rows closed; 2 medium (small-screen Ctrl+C quits, refresh interrupt), 1 low |
| fix-check-core-unit-10.md | core 5f14aac5e | Historical Survey auto-consent, Forecast overbill cap, streaming COST_UNKNOWN still open |
| fix-check-saved-documents-3.md | saved docs ac3fdc4db | 4 new: interactive text in saved files, inline-HTML disposition, 429 hidden, empty Readback |
| fix-check-core-unit-11.md | core b0bd6e8e6 | Open: ordinary Debate cap, cross-midnight Start day; rest closed or test-only |
| fix-check-tournament-3.md | tournament 6a1f2df51 | 3 High: estimate Enter gate, log left after delete, archived judge ruling lost |
| fix-check-never-guess-8.md | never-guess 514bfa52c | High: setup accepts paid scan with maximum clipped; 3 medium, 2 low |
| fix-check-core-unit-12.md | core 45b30fdbc | Open: legacy confirmed Debate cap, refusal-cause collapses, raw AccountingFailed |
| fix-check-core-unit-13.md | core d62dc319 | New: upgrade breaks held quota receipt digest; partly: historical Debate late overbill, refusal codes, raw lookup error |
| fix-check-tournament-4A/4B/4C.md | tournament 34d5afe28 (split TUI / core / CLI) | 5 High: unknown-ceiling Enter, judge ruling missing, forfeited finalist can win, quadratic log, MCP cleanup guard |
| fix-check-core-unit-14.md | core 9538c923 | New: daily-limited pool trips approval latch below the approved ceiling; Start refusal causes still collapse |
| fix-check-core-unit-15.md | core 2c7d0577 | Repair OK; new: judge budget refusal can requeue, pre-wire cap refusal mislabeled as overcharge |
| fix-check-core-unit-16.md | core f7a7059bc | New: idless in-band SSE error classified definite, allows paid resend |
| fix-check-saved-documents-4.md | saved docs 67dadb729 | 4 new: raw provider diagnostics, dropped user input, table pipes, Cancel as write failure |
| fix-check-tournament-5.md | tournament 115310b43 | All 5 serious split-review items closed; new: Esc discards entrant edits (High), peer prose as judge, checkpoint paging gaps |
| fix-check-never-guess-9.md | never-guess 0c5f8899b | Review-8 High closed; 1 medium (setup no default at 80x6), 1 low; rows 30-34 need fresh full CLI run |
| fix-check-core-unit-17.md | core 138cbd770 | Paid-retry fix closed; open: prepared Forge peer can send after an unknown-outcome pause; refusal codes; Failure wrapping |
| fix-check-never-guess-10.md | never-guess a786e4179 | Expiry race closed; 1 medium (newer-db recovery diagnostic), 2 low; owner full runs show 47 CLI / 44 TUI failures |
| fix-check-saved-documents-5.md | saved docs 44fc7d31f | 2 new: hidden HTML comment marks finding fixed; room failure summary lacks cause/next step |
| fix-check-tournament-6.md | tournament 6c5707b10 | No High; 3 medium (archive shows checkpoint fragments, discard prompt drops paste/no default, older honorary critiques missing), 1 low |
| fix-check-core-unit-18.md | core 693d2ccd2 | No money/resend gaps left; 2 small: refusal cause lost on cleanup failure, repriced Ping gives no replacement review |
| fix-check-tournament-7.md | tournament b5170ba07 | No High; 2 medium: archive replay quadratic and repeats prefixes; format 5 fragments shown as invented cumulative bodies |
| fix-check-saved-documents-6.md | saved docs abb959d8b | 3 new: room guidance can suggest retrying unknown-outcome paid work; comment-joining creates a Patch disposition; room export drops recorded quota reset |
| fix-check-never-guess-11.md | never guess 9fcb522d5 | 2 low: compact saved-paid consent accepts an unlisted `f` free scan; 20×2 hides the resize cue for the paid option |
| docs-readme-claims-1.md | README e477bc79b vs RC fabfff310 | 55 claim groups verified; ~20 false/unsupported (Tournament defaults and log.md pending the Tournament lane merge; TERM=dumb exit, Mid-price wording, exit status 7, HTTP token precondition, unknown-charge wording) |
| billing-rc-repairs-kimi-1.md | billing RC repairs 39ee22c15..b07a7959b (Kimi) | No weakened assertions in 23 test files; 8 production money/retry/consent changes, all tighten or bounded |
| billing-rc-repairs-sol-1.md | billing RC repairs 39ee22c15..b07a7959b (Sol) | 22/35 test files clean; 16 coverage gaps: conditional consent fixture, unexplained census price rise, lost DAILY_MAX and $3 above-limit cases, 429 failover negative case, marker-scoped resend counter |
| fix-check-tournament-8.md | tournament 1c0b7caec (Kimi) | 1 High: archive open materializes the whole log; 2 medium (panic on corrupt checkpoint, 3-part settled title); 1 low |
| fix-check-saved-documents-7.md | saved docs e36149f56 (Kimi) | No new defects; review 6 findings closed; older partial rows carried |
| fix-check-never-guess-12.md | never guess 4b3d76df0 (Kimi) | 2 low test gaps (30×3 compact cue; explicit `a` rejection) |
| docs-readme-claims-2.md | README 0be5287a4 (Kimi) | All 20 earlier rows fixed; 5 new: tournament.md and mcp.md still say judge default / minimum 3 |
| fix-check-tournament-9.md | tournament e8999f589 (Kimi) | Memory bound fixed but index moved to a temp file: 1 High (disk linear in log size), 2 medium (double read, JSON index) |
| fix-check-never-guess-13.md | never guess 0a97f1ec8 (Kimi) | 3 low test gaps only; lane accepted, gaps on the 1.0.x list |
| docs-readme-claims-3.md | README 09c4d9bb9 (Kimi) | Clean: no false claims, links, images, attribution or secrets |
| billing-rc-repairs-kimi-2.md | billing RC b07a7959b..bad0fc581 (Kimi) | All 7 ordered money-test items closed fully, none vacuous; no weakened assertions; test-only delta |
| fix-check-tournament-10.md | tournament a6000785a (Kimi) | Sparse anchors in place; tail: 100 MB single record re-read per page, patch spans grow with round count (both deferred to 1.0.x: bounded by max output and entrant count), truncation maps to UnexpectedEof (fix now) |
| fix-check-tournament-11.md | tournament 024ea97f6 (Kimi) | All T8/T9/T10 ordered items closed; no new defects; lane ACCEPTED (deferred 1.0.x: huge single record, patch-span growth) |
| fix-check-upgrade-notice-1.md | upgrade notice 14d6c59ff (Kimi) | ACCEPT, no defects |
| fix-check-quota-held-1.md | quota-held 0b06a1187 (Kimi) | CHANGES NEEDED: contest-scoped paid quote hidden when work_id is None (approve without seeing price); held status overwrites billing notices; Today rollover untested in TUI |
| fix-check-catalog-refresh-1.md | catalog refresh d545a9496 (Kimi) | ACCEPT: 3 models match live data; artifact-safe filenames tested |
| fix-check-quota-held-2.md | quota-held d929d9d96 (Kimi) | ACCEPT: contest-scoped quote shown before pay, held line no longer hides notices, Today forwarding tested |
| fix-check-plain-mode-3.md | plain mode 1fb2108ed (Kimi) | ACCEPT: all 32 review-2 findings closed; coordinator note: Tournament approval uses reserved_usd (same root cause as the TUI rematch gap) — align to the worst-case ceiling field when that fix lands |
| fix-check-first-run-wording-1.md | first-run wording da0cb6857 (Kimi) | All 9 items closed; 1 defect: new agents test uses the wrong execution policy and would panic |
| fix-check-headless-plan-1.md | headless run plan 2a31bbd3f (Kimi) | CHANGES: float threshold compare; NOT_READY without stage name; saved error code missing from stderr |
| fix-check-first-run-wording-2.md | first-run wording 319ba984e (Kimi) | ACCEPT: Nancy cutoff test now reaches its assertion |
| fix-check-plain-mode-4.md | plain mode d69d32238 (Kimi + coordinator check) | ACCEPT: every approval default uses the worst-case ceiling + needs-confirmation; $4/$9 test present |
| fix-check-headless-plan-2.md | headless run plan f082b1c01 (Kimi) | ACCEPT: integer threshold, stage-named errors, exact error codes; free-only 429 settlement verified on all five money conditions; first-run PRD chain reproduced |
