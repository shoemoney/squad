The recorded guided-run faults are fixed on `integration/v0.8.0`. Follow-ups carry committed event references, so a long saved report cannot exceed the typed-command limit and silently remove actions. The v0.7 release `e8ec0b87` is included, and guided admission refusals return to labelled recovery choices or the originating door.

The verified Rust source is `b66b2240c923f6f7ed6fd25ca82ff81ab72e73a1`. Capture source `b218d392` changes only the evidence driver: labelled navigation to the settings-path screen and explicit confirmation/Saved waits. Its Rust source is identical. This is an unreleased integration stage. The separate theme branch is merged in the following stage.

| Check | Result |
| --- | --- |
| Formatting and Clippy with warnings denied | Passed |
| Default-parallel workspace tests | 2,737 reported passed; 0 failed; 15 ignored |
| `scripts/test-setup.sh` | Exit 0 |
| `scripts/test-setup-doctor.sh` | Exit 0 |
| `shellcheck setup.sh install.sh scripts/*.sh` | Exit 0 |

The exact Rust gate clears `NO_COLOR`, `COLORTERM`, `SQUAD_THEME`, and `COLORFGBG`, then runs `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast`. Six Cargo build jobs are used; `RUST_TEST_THREADS` and snapshot updating are unset. Setup/doctor and binary builds run serially after the gate. Totals sum Cargo summaries, including an existing subprocess repeat. Interrupted attempts and failed preceding gates are not counted as passes. Their failures led to the concrete fixes below.

Follow-up references resolve inside the authoritative engine transaction. Blow it up, Nancy, Grill and PRD load the champion's final accepted plan or the current patched/revised plan plus the original question. Forge loads all entrants' final accepted entries. PRD and Patch also load typed surviving/fixed/accepted findings, what revisions changed and accepted-risk rationales. No earlier room conversation is copied. Human typed commands retain their 32,768-byte limit. Cleared or superseded references are rejected.

Nine normal actions stay visible in every result menu. An unavailable action is dimmed and has a reason; selecting it shows the reason and available recovery choices. A context refusal offers removing the smallest model, a labelled extractive summary, model selection and Back. Confirmation names the source, word count, finding counts and estimated price or free. Ask/Patch context and price checks cover their actual selected recipient. A missing champion does not silently select somebody else.

Start, doors, expert offers, results and refusals use the shared menu and effective guidance preference. Guided Cancel returns to the original door with its material; model selection preserves that origin. Palette/F1 remain visible over refusals. `$` and `@` retain the user's material and generated draft. Opening Write PRD from the palette previews admission; opening it again cannot approve an existing confirmation or start model work.

Every result offers Write the PRD; a saved PRD offers Revise the PRD. Keep going precedes Finish, with meaningful preselection. A private versioned manifest retains each plan's original question, saved file snapshots, current plan, finding dispositions, exact in-flight reference intent and failed save job. Quit/resume preserves the chain without automatically resubmitting a request. Native PRD scripts publish their original goal and selected cohort so standalone PRDs can be revised and rematched too. Starting a new plan creates another chain.

A save-in-progress menu keeps all nine actions visible with explicit waiting reasons. It admits no follow-up until the save finishes, keeps Leave available and clears the waiting notice on success. Real PTYs wait for the positive Saved marker before choosing the next action. No timeout was extended.

The realistic loopback provider workflow creates five final entries of exactly 5,000 words, saves a report larger than 32,768 bytes, verifies all nine options, and starts each runnable follow-up. The wire request stays below 4 KiB. Provider requests prove champion-only input for attacks/PRD, every final entry for Forge, patched-plan and findings for PRD/Patch, and absence of a seeded private conversation. The full and short guided/expert PRD PTYs and chain/resume tests pass in the full gate.

Changed expectations preserve the new behavior: fixture inventory includes large plans; terminal tests choose Retry by action instead of a stale row number; canonical reference identities and actual provider material replace pasted-command checks; all nine choices and disabled reasons are asserted; six expert snapshots add the positive Saved marker. Help registers and dispatches `w` using real saved references. A palette regression retains the menu's context while building its inventory. The settings-path evidence takes the labelled Just chat option before checking every original path component. Existing privacy, file integrity, failure, timeout, terminal outcome and recovery assertions remain.

All provider traffic is against loopback fixtures. No real or paid calls, release tags, main pushes or force pushes were used.

[Full gate and stage exit records](reference-gate/verification.json) · [Full Rust gate log](reference-gate/gate.log).

The complete evidence manifest contains **492/492 reached cases** (82 per viewport/theme), **498 PNGs including six strips**, plus **12/12 refusal** and **12/12 palette** smoke captures. Every new narrow screen was inspected: **75 main captures and 24 smoke captures**. Actual five-model database proofs record 5,000 words per final entry and reports above the unchanged command limit. The palette smoke records zero added provider calls when opening/reopening PRD confirmation.

The evidence pass retains verified narrow baseline cases and reruns every affected result/guided case and the complete wide matrix after correcting the driver's confirmation/readiness races. Rust source remains b66b2240 throughout; each row names its driver commit. All six viewport/theme inventories match exactly. The full driver now reproduces the same 492-case matrix directly. Old failed driver captures were preserved outside the published matrix. No product failure or failed gate was reclassified as passing.

[Full index](../onramp-evidence/index.md) · [Three-theme text captures](menu-captures.md) · [Visual review](visual-review.json) · [Refusal smoke](refusal-smoke/index.md) · [Palette proof](palette-smoke/provider-proof.json).

Known presentation cleanup for the next stage: the underlying composer caret remains visible over some menu footers, and the room's old hint still says 18 modes instead of 19. Options and exits remain visible. The theme/trail/icon merge and these cleanups need their own combined gate.


The earlier integration stages remain included:

| Stage | Verified source | Reported passed | Failed | Ignored |
| --- | --- | ---: | ---: | ---: |
| Startup and result menus before Nancy | 41276b3e | 2,633 | 0 | 14 |
| Nancy and combined guided flow | 56d03027 | 2,668 | 0 | 14 |
| Bounded memory and runtime workers | e5d132cf | 2,671 | 0 | 15 |
| Stored references, native PRD chains and guided recovery | b66b2240 | 2,737 | 0 | 15 |

The original menu/startup/Nancy merges resolved overlapping app wiring onto one menu and one guidance preference. Schema 25 unifies the two independent development schema-24 layouts, restores indexes/triggers and checks foreign keys. Populated immutable fixtures cover both layouts and the prior schema 23. A bounded clipboard executable-busy retry preserves the original timeout; its regression and the existing hanging-tool test pass.

The included memory branch is 4a5c5f8a. Its unmodified driver completed 1,080 replies with nine threads, 48.75 KiB/reply growth after 600 replies, and a five-minute idle stable at 109.64 MiB. History/search/resize ended at 130.98 MiB. Five manual cold-layout release measurements passed p99 1.052–1.163 ms against the unchanged 8 ms limit. [Memory evidence](memory-verification.json).

verified
