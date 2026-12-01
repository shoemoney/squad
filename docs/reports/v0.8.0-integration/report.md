The `integration/v0.8.0` branch combines the approved plan, result menus, guided startup, expert preferences, Negative Nancy, bounded presentation memory/runtime workers, and rc3's third first-run pass. The tested and captured source is `e5d132cfcfc59dbc78d8d393c630084d2c0753d8`. The integration remains unreleased; Squad main and tags were untouched.

| Gate | Source | Reported passes | Failed | Ignored |
| --- | --- | ---: | ---: | ---: |
| Plan + result menus + startup/expert + rc3 | `41276b3e` | 2,633 | 0 | 14 |
| Initial guided integration, including Nancy | `56d03027` | 2,668 | 0 | 14 |
| Including bounded memory and runtime workers | `e5d132cf` | 2,671 | 0 | 15 |

All three gates used the default parallel test runner, `CARGO_BUILD_JOBS=6`, and cleared `NO_COLOR`, `COLORTERM`, `SQUAD_THEME`, `COLORFGBG` and `RUST_TEST_THREADS`. Snapshot updating was disabled for the gates. Development/test debug symbols and incremental compilation were disabled to limit build resources; Cargo network access was disabled. The required command was:

```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast
```

Both setup scripts and `shellcheck setup.sh install.sh scripts/*.sh` passed on the final source. Totals are raw Cargo summary counts; the existing WAL child repeats one reported pass. The initial guided integration added no ignores or deadline overrides. The memory follow-up adds one manual timing test, explicitly exercised in release mode below. Long gates ran in private tmux sessions with explicit exit-code files after a foreground run received SIGTERM; no interrupted run was counted as a passing gate.

The integration uses one `widgets/menu.rs` renderer and key handler for startup choices, mode lists, the expert offer and contest-end choices. Input steps retain the shared editor. Price previews use the same calculation in mode lists, input/participant steps and result actions. They are rough catalog previews; authoritative admission, reservation and daily-cap checks still run normally. Free rooms say free. Unknown-price labels and descriptions fit the 80-column layout.

`App::guided_menus_enabled()` is the single effective setting read by both startup and result menus. Saved preferences, CLI overrides, Ctrl+G and the palette all feed it. The result menu's separate expert boolean was removed. F1 captures the menu help topic before dismissal; normal commands and the palette retain the draft and saved result.

Leaving a result returns to the start menu in guided mode or the prompt in expert mode. A last presence update can lag committed completion: guided returns wait until the room is idle, show prompt/exit controls while waiting, and preserve retained drafts. New input cancels that deferred return. A background save cannot close the returned start menu. The expert offer waits until the result menu is dismissed, and declining it returns to the start menu.

Nancy is registered in both the Break door and result menu, including its `$why_it_fails` alias from follow-up `5b5a37f9`. Completion retains both spellings; doors list nineteen canonical modes once. The offline PTY walks start → Build a plan → tournament → Now what? → Blow It Up → Now what? → Negative Nancy → leave, in both guided and expert modes. It checks the third-contest offer and the return destination. The result-menu workflow also runs Nancy after a seeded private conversation and asserts that no follow-up provider request contains the earlier private turn. Nancy follow-ups receive the current plan; Patch uses `NancyFinished.revised_plan` and only surviving reasons. With no surviving reasons, Patch is absent.

The final schema is 25. The two feature branches independently wrote schema 24, so the migration distinguishes the Nancy layout from the follow-up layout. It retains both new work kinds and fresh-context ownership checks, restores the existing work indexes/triggers, and checks foreign keys before commit. Immutable fixtures from each v24 branch prove upgrades with queued work and a custom index/trigger. The existing populated-v23 regression remains intact. Cross-member, cross-request and wrong-contest contexts remain rejected; repeated migration is idempotent.

The plan, result-menu, startup/expert and Nancy branches were merged in the requested order. The first green stage was pushed before Nancy was merged. Rc3 `732358bd` is included, and its complete evidence driver was retained. Conflicts were resolved as follows:

- Result-menu terminal-state tests retained the timeout/recovery tests and appended the new end-menu tests.
- Startup overlaps in app/module wiring retained both controllers and routed their decisions through the shared component. Both evidence paths were kept; rc3's full matrix runs in every size/theme.
- Nancy's changelog/README content was retained under one unreleased section. Its mode entry was added to the purpose-sorted inventory, preserving Grill and removing the duplicate Readback insertion. Both appended help/dead-end test sets were retained.
- The schema-version conflict became the v25 union described above, rather than dropping either v24 change.

The wider parallel TUI run exposed an existing clipboard launch race: another fork can briefly inherit a writer to a just-created executable. `copy_with` now retries only `ExecutableFileBusy` within its existing copy deadline. A held-writer regression proves eventual launch; the original hanging-tool timeout and elapsed-time assertions are unchanged.

Changed expectations reflect the combined behavior: latest schema 25, nineteen modes, Nancy present in both entry points, shared menu/price layouts, and result leave returning to guidance instead of quitting the process. The event-loop proof navigates the automatically opened result menu before channel EOF, and asserts the resulting selection. The PTY waits for Nancy's terminal heading rather than matching its option label. The workflow's idle wait includes presence queues, with its existing timeout unchanged. No assertion was removed to make a failure pass.

The merged driver reached **402/402 cases**, producing **408 PNGs including six frame strips**. All records name the tested source. Every new 80×24 screen was visually inspected in dark, light and mono, including both doors, input, participants, offer, tournament/attack/Nancy result menus and expert forms. Controls, selection and exits remain visible; no remaining clipping was found. The driver also checked mono ANSI colours, synthetic-key exclusion and owned-process cleanup. Provider traffic was loopback fixture traffic; no real or paid provider calls were made.

[Complete evidence index](../onramp-evidence/index.md) · [Capture manifest](../onramp-evidence/index.json) · [Cleanup proof](../onramp-evidence/cleanup.json) · [Verification record](verification.json) · [Visual review record](visual-review.json).

The following are unedited 80×24 terminal text captures. Other themes and the wide captures are linked from the index.

Start menu: [full capture](../onramp-evidence/80x24-dark-21-guided-start.txt).

```text
 SQUAD · FREE: ernie, super, ultra, lightning, gemma, particle, flint, +2 more
Free models: no charge
╭ Start here ──────────────────────────────────────────────────────────────────╮
│ What are you here to do?                                                     │
│                                                                              │
│ > 1. [p] Build a plan                                                        │
│     Start something new and make it good                                     │
│   2. [b] Break something                                                     │
│     Test, attack or improve what already exists                              │
│   3. [c] Just chat                                                           │
│     Open the room                                                            │
│                                                                              │
│ Enter chooses · Esc opens plain chat · Ctrl+C exits                          │
│ $ / @ / Ctrl+P / F1: normal prompt · Ctrl+G: expert/guided                   │
│                                                                              │
│                                                                              │
│                                                                              │
│                                                                              │
│                                                                              │
│                                                                              │
╰──────────────────────────────────────────────────────────────────────────────╯
─ Input · To squad · quotes 0 ──────────────────────────────────────────────────
> @all your question…  ·  F1 help
INPUT · Ctrl+F search · F6 focus · F1 help · Ctrl+C quit · Ctrl+P commands
```

Break door: [full capture](../onramp-evidence/80x24-dark-21-guided-break.txt).

```text
 SQUAD · FREE: ernie, super, ultra, lightning, gemma, particle, flint, +2 more
Free models: no charge
╭ Start here ──────────────────────────────────────────────────────────────────╮
│ Break something                                                              │
│                                                                              │
│ > 1. [a] blow it up · free: Attack a plan and rank its holes                 │
│   2. [b] negative nancy · free: Attack, rewrite, then attack again           │
│   3. [c] grill · free: Cross-examine one model's plan                        │
│   4. [d] debug · free: Narrow a failure with tests you run                   │
│   5. [e] trace · free: Check claims against source text                      │
│   6. [f] probe · free: Investigate evidence and hypotheses                   │
│   7. [g] crosscheck · free: Audit a plan for gaps and risks                  │
│   8. [h] readback · free: Find ambiguity in a specification                  │
│   9. [i] tune · free: Improve a prompt against test cases                    │
│   -. [q] Back                                                                │
│                                                                              │
│ 0/[q] Back · Esc back · Enter chooses · Ctrl+C exits                         │
│ $ / @ / Ctrl+P / F1: normal prompt · Ctrl+G: expert/guided                   │
│                                                                              │
│                                                                              │
╰──────────────────────────────────────────────────────────────────────────────╯
─ Input · To squad · quotes 0 ──────────────────────────────────────────────────
> Propose a service
INPUT · Ctrl+F search · F6 focus · F1 help · Ctrl+C quit · Ctrl+P commands
```

Now what? after a tournament: [full capture](../onramp-evidence/80x24-dark-23-guided-tournament-result.txt).

```text
🏆 Congratulations! flint is your champion.
Saved to design-an-offline-sh-1.md
Now what?

> 1. [b] Blow it up 💣 · free
    Everyone attacks the plan; keep the holes that survive
  2. [n] Negative Nancy · free
    3 attack rounds, revise, then 3 more
  3. [f] Forge it · free
    Merge the best of every entry into one plan
  4. [d] Turn it into a PRD · free
    Work backwards from the plan to a build spec
  5. [r] Rematch · free
    Same prompt, same models, run it again
  6. [a] Ask the champion · free
    One-on-one chat about the plan
  7. [q] I'm leaving with my winner as is

↑/↓ j/k · number/letter · Enter · Esc leave
$ / @ / F1 / palette: normal prompt; result kept
```

Expert decision lines, from the real 80×24 captures: [startup](../onramp-evidence/80x24-dark-21-guided-expert.txt), [tournament](../onramp-evidence/80x24-dark-23-expert-tournament-result.txt), [Nancy](../onramp-evidence/80x24-dark-23-expert-nancy-result.txt).

```text
ernie · FREE     >[p]lan  [b]reak  [c]hat  ·  $ lists every mode
>[b]low it up  [n]ancy  [f]orge  [d]PRD  [r]ematch  [a]sk  [q]uit
>[b]low it up  [n]ancy  [p]atch  [f]orge  [d]PRD  [r]ematch  [a]sk  [q]uit
```

Grill remains available in the Break door and through `$grill`. It is omitted from the saved-result follow-up menu because its direct entry requires a stored member reply, rather than an arbitrary saved plan. No remaining defect was found in the new captured flows. Release review and live provider recordings remain with the release orchestrator.

After the initial guided verification and evidence work finished, `cargo clean --target-dir target` removed 16,638 files (30.0 GiB) from this worktree. [Cleanup output](cargo-clean.txt).


Memory follow-up (`origin/perf/r6-memory-growth`, final `4a5c5f8a`) was merged after the initial guided handoff. All worker tests and measurement artifacts were retained. Changelog conflicts became three plain v0.8 notes; the CLI conflict preserves emergency exit-session handling while using the bounded runtime helper; the speed harness keeps exact process-name counting and handles no matches. Three catalog/setup runtime constructors introduced since the branch’s v0.6 base now use that same helper. Every CLI runtime constructor therefore shares the default four-worker bound and explicit `TOKIO_WORKER_THREADS` override.

The repeated required default-parallel gate on this source passed **2,671 reported tests, zero failed, 15 ignored**. Both setup scripts and shellcheck passed. The additional ignored test is the worker’s new manual release cold-layout timing check; it was run explicitly, with its existing p99 threshold unchanged. The original memory-growth and old-layout rebuild tests run normally in the full gate. Render oracle tests compare complete terminal cells and row counts, so compacted internal spans do not require accepting visual changes. No snapshot golden was changed by this follow-up.

The merged release build ran the worker’s complete unmodified `scripts/ux-memory.py` driver with six Cargo build jobs and no compilation during measurement. It exited **0**, completed **90 questions / 1,080 replies**, recorded zero failed work, held **nine total process threads**, and rejected swapped room pages. There were no host-pressure or compilation pauses. Growth from reply 600 to 1,080 was **23,400 KiB / 480 replies = 48.75 KiB/reply**, under the unchanged **64 KiB/reply plus 1 MiB allowance**. The uninterrupted five-minute idle window held **109.64 MiB** (298.43 seconds between its first and last samples). Paging, search and repeated resizes ended at **130.98 MiB**. This retains growing canonical history and allocator capacity; it is not a claim of flat RSS while adding messages or across resize churn. App, fixture and private tmux PIDs were all gone afterward.

[Sampled RSS/thread data](memory/samples.tsv), [phase summaries](memory/summary.json), [whole-run log](memory/soak.log), [event counts](memory/event-counts.json), [cleanup proof](memory/cleanup.json), [cold-layout timing](memory/cold-layout.log), [raw full gate](memory/gate.log), and [machine-readable follow-up verification](memory-verification.json). The regenerated evidence retains 402/402 reached cases and 408 PNGs on the new source; all 45 new 80x24 screens were reviewed again in dark, light and mono.

The five cold-layout release repetitions all exited zero, with p99 from **1.052 to 1.163 ms** under the unchanged 8 ms bound. Each recorded zero Cargo/rustc processes.

Rc3 remains at `732358bd` at this stage. The announced context-fit refusal fix and final wording pass have not yet appeared on its remote branch; integration is awaiting those additions. Build cleanup is deferred while further integration work is expected.
