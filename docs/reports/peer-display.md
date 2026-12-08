# Peer tournament display repair

Branch: `fix/v0.7.0-peer-display`, based on the v0.7.0 candidate. Merged `origin/docs/peer-tournament-gif` first (fast-forward to `f6f1ff18`), inspected the original MP4 frames before editing, then replayed its `peer-showcase` scenario offline. No provider calls were made outside the loopback fixture.

## What changed

| Item | Before | After |
|---|---|---|
| 1. Who is voting | Every entrant's ballot appeared as `Judging · @judge · fixture/memberN`, permanently awaiting a ruling. | The tournament says `PEER VOTING`. Its round block names the anonymous voter being awaited. F7 shows each voter's accepted, unavailable or awaiting status. Numbers follow original entrant order, including eliminated entrants; critiques use that same numbering. The export deliberately attributes ballots for audit. |
| 2. Progress density | Five generic case cards per round repeated the full prompt and displaced the contest. | One block per round updates `N/5 ballots received` in place. The full prompt appears once in the tournament. Ballot status and entry/critique detail are behind the existing F7 toggle. Peer case suppression is scoped to the owning tournament; ordinary judge cases keep their existing renderer. |
| 3. Scores and counts | A three-decimal score and ballot count appeared in both the entry label and its aggregate critique prefix. `4 ballots` beside `5 actual voters` looked inconsistent. | Each entry gets one aggregate score, normally one decimal. Precision expands only if rounding would conceal distinct scores. The round explains that five entrants voted, each entry received four scores, and nobody scored itself. It states mean/median once. Failed ballots and judge fallback/tie commentary remain visible. |
| 4. Grouping and elimination | All answers were listed first, followed by scores and unseparated critiques, without round labels on entries. | Each group has a bold round/entry/score heading, its answer, then its critiques, with a blank separator. The round ends with `Eliminated: @name · lowest mean` or the committed tie/fallback decision. The completed card uses styled widget rows so spacing and emphasis survive F7 and paging. |
| 5. Final verdict | `Champion: @fable · peers · mean` supplied neither scores nor opponent. | The result says `Champion: @fable 9.0/10 over @claude 8.0/10 · entrants voted`. The pinned narrow bar omits repeated `/10` suffixes so the participation wording still fits at 80 columns. Final placements remain in details. |
| 6. Accounting notice | The fixed four-row notice region clipped the recovery explanation after the provider timing hints. | Notice height follows wrapped line count, bounded to preserve usable transcript space. The entire accounting explanation is visible at both tested sizes. The accounting investigation found no unsettled peer or fallback call; details below. |

No changes were made to `tournament_jury.rs`, the orchestrator, `event_loop.rs`, the store, startup screen or wizard. Existing single-judge tournament snapshot files did not change. The tournament widget snapshots and reducer snapshots passed unchanged during targeted verification.

## Native rendered captures

These are actual xterm windows on `DISPLAY=:1`, attached to a private `tmux -L peer-display` server with its status line off. Each terminal window was opened for this task, addressed by its exact X window ID, captured, then closed. The app had exactly 80×24 or 140×42 cells. Light used a white terminal background; mono used `NO_COLOR=1`. The `.txt` beside each PNG is the matching tmux pane capture.

The runs use the same deterministic fixture but are independently timed: captures compare the same presentation stage, not an identical event timestamp. The recording shows the intermediate ballot increments continuously.

| Size/theme | Voting before → after (items 1, 2, 6) | Entry groups before → after (items 3, 4) | Final verdict before → after (item 5) |
|---|---|---|---|
| 80x24 dark | [before](peer-display-evidence/before/80x24-dark-voting.png) → [after](peer-display-evidence/after/80x24-dark-voting.png) | [before](peer-display-evidence/before/80x24-dark-details-page.png) → [after](peer-display-evidence/after/80x24-dark-details.png) | [before](peer-display-evidence/before/80x24-dark-final.png) → [after](peer-display-evidence/after/80x24-dark-final.png) |
| 80x24 light | [before](peer-display-evidence/before/80x24-light-voting.png) → [after](peer-display-evidence/after/80x24-light-voting.png) | [before](peer-display-evidence/before/80x24-light-details-page.png) → [after](peer-display-evidence/after/80x24-light-details.png) | [before](peer-display-evidence/before/80x24-light-final.png) → [after](peer-display-evidence/after/80x24-light-final.png) |
| 80x24 mono | [before](peer-display-evidence/before/80x24-mono-voting.png) → [after](peer-display-evidence/after/80x24-mono-voting.png) | [before](peer-display-evidence/before/80x24-mono-details-page.png) → [after](peer-display-evidence/after/80x24-mono-details.png) | [before](peer-display-evidence/before/80x24-mono-final.png) → [after](peer-display-evidence/after/80x24-mono-final.png) |
| 140x42 dark | [before](peer-display-evidence/before/140x42-dark-voting.png) → [after](peer-display-evidence/after/140x42-dark-voting.png) | [before](peer-display-evidence/before/140x42-dark-details-page.png) → [after](peer-display-evidence/after/140x42-dark-details.png) | [before](peer-display-evidence/before/140x42-dark-final.png) → [after](peer-display-evidence/after/140x42-dark-final.png) |
| 140x42 light | [before](peer-display-evidence/before/140x42-light-voting.png) → [after](peer-display-evidence/after/140x42-light-voting.png) | [before](peer-display-evidence/before/140x42-light-details-page.png) → [after](peer-display-evidence/after/140x42-light-details.png) | [before](peer-display-evidence/before/140x42-light-final.png) → [after](peer-display-evidence/after/140x42-light-final.png) |
| 140x42 mono | [before](peer-display-evidence/before/140x42-mono-voting.png) → [after](peer-display-evidence/after/140x42-mono-voting.png) | [before](peer-display-evidence/before/140x42-mono-details-page.png) → [after](peer-display-evidence/after/140x42-mono-details.png) | [before](peer-display-evidence/before/140x42-mono-final.png) → [after](peer-display-evidence/after/140x42-mono-final.png) |

Additional [wide round evidence](peer-display-evidence/after/140x42-light-details.png) shows @muse's entry, its four critiques, `Eliminated: @muse · lowest mean`, then the next round. The [narrow entry group](peer-display-evidence/after/80x24-dark-details.png) shows the one-decimal score and its critiques staying together. The [narrow accounting notice](peer-display-evidence/after/80x24-dark-voting.png) wraps through its final sentence.

## Accounting finding

The premise of a literally zero-cost fixture was misleading: `peer-showcase` advertises synthetic model prices and returns a final usage cost of **$0.000045 per call**. The room header rounds tiny totals to `$0.00`. It is offline and incurs no real spend.

The original display's run was inspected through its temporary SQLite event store. There were **34 completed tournament attempts: 14 entries and 20 peer ballots, no fallback-judge call**. Every attempt has final usage cost. Tournament total: **$0.00153**. Six startup checks bring the room total to **$0.0018**. During voting, one sequential voter call has started but has not yet supplied final usage, so `1 unknown` is legitimate in-flight accounting. Pending includes remaining reservations for work, retries and optional fallback; it is not money already charged.

The final committed budget at sequence 499 has `reservedUsd=0`, `unknownCalls=0`, `unresolvedAttempts=0`, and `spentUsd=0.0018`. The [accounting evidence](peer-display-evidence/accounting.json) includes per-model call counts, a voter's initial unknown usage event, a final settled voter event, and the final budget. No accounting logic was changed.

## Saved result and export

The real TUI commands `/save <path>` and bare `/export tournament` followed by a destination were exercised, not just the formatting helpers.

- `/save`: [before](peer-display-evidence/artifacts/before-save.md) / [after](peer-display-evidence/artifacts/after-save.md). The result paragraph names the final scores, runner-up and entrant voting. Metadata says **Voting: Entrants (peer voting)**, rather than naming the last voter's model as a judge. Cost still deduplicates usage by attempt.
- `/export tournament`: [before](peer-display-evidence/artifacts/before-export.md) / [after](peer-display-evidence/artifacts/after-export.md). Each accepted round has one participation explanation and grouped scored entries with attributed critiques. Individual ballot scores and blind labels are retained under those entries. Duplicate per-ballot tables are omitted once the accepted ranking includes that evidence; incomplete rounds still export their received ballots. Fallback/tie judge commentary remains attached to the entry. The final section includes both finalists' scores.

## Verification and recording

New presentation regressions cover public-ballot progress, scoped peer case suppression, close-score precision, grouped critiques, a readable elimination, the scored final verdict, save/export text, failed ballots and fallback-judge critique retention. The existing `help_coverage`, `dead_end`, `palette_safety`, tournament, widget, paging and save checks were exercised during development. No `.snap` files were modified.

The preliminary full gate at `5a0a1bdc` exited 101 after 787.35 seconds: 2,445 raw Cargo passes, three raw failures (two distinct tests; the PTY parent and child each print its failure), and 12 ignores. The peer MCP test still asserted the removed `Blind label`/`Critique` table headings. Its expectations were corrected to check grouped participation, retained fallback critique and one-decimal scores; the accepted-ballot export regression also checks that the voter, blind label and individual score remain present.

The other failure is outside this change: `wizard_free_path_and_room_picker_work_at_both_sizes` times out at `pty.rs:1303` after pressing `q` in the room model picker. The same test was run against the preserved **pre-change candidate binary**, and failed in the same picker-cancel step (exit 101). See the [baseline reproduction](peer-display-evidence/wizard-baseline.log) and [initial gate summary](peer-display-evidence/initial-gate.json). Wizard, picker, event-loop and store files remain untouched. This is reported as an existing failure, not silently waived or counted as a green gate.

The final-head gate command is:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

It runs serially on dev3 after the final files are committed, with `CARGO_BUILD_JOBS=8` and debug symbols disabled for the build/test profiles. Its exact head, exit code and totals are supplied in the final handback; the complete local log is `/var/tmp/peer-display-gate.log`. This document is finalized before that run so no source or tracked file changes after the gate. `cargo clean` and owned-process cleanup follow it.

The existing `docs/demo/record-peer-tournament.sh` produces the replacement [full MP4](../media/full/tournament-peers.mp4), [full GIF](../media/full/tournament-peers.gif) and [README GIF](../media/tournament-peers.gif). Its tape now pages through grouped evidence; the caption detector follows peer progress headings instead of deleted judge cards. The final clip's duration, sizes and reviewed key frames are recorded below before the gate.

| Replacement file | Duration | Bytes | Dimensions |
|---|---:|---:|---|
| `docs/media/full/tournament-peers.mp4` | 70.72 s | 4,239,203 | 1200×844 |
| `docs/media/full/tournament-peers.gif` | 70.75 s | 9,248,143 | 1200×844 |
| `docs/media/tournament-peers.gif` | 70.76 s | 4,741,965 | 960×675 |

Reviewed the final MP4's [votes arriving at 13 s](peer-display-evidence/clip/votes-arriving.png), [round result at 17 s](peer-display-evidence/clip/round-result.png), [elimination at 25 s](peer-display-evidence/clip/elimination.png), [final verdict at 38 s](peer-display-evidence/clip/final-verdict.png), [grouped critiques at 49 s](peer-display-evidence/clip/entry-critiques.png), and [final detailed result at 68.72 s](peer-display-evidence/clip/final-detail.png). The last frame includes both final entries, scores, critiques, the elimination reason, champion and placements. The encoder's frame-by-frame OCR check passed without forbidden account, host, home-path or key text.

All 18 owned native fixture sessions and their providers were stopped after capture, and all opened xterm windows were closed. No room binary remained running. The final build cleanup is performed after the gate.
