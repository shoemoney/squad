# Round 4 package B: interaction routing

Dev3, Linux, v0.5.0 base; branch `ux/r4-b-interactions`. All provider work used
the synthetic offline fixture; no live OpenRouter calls or credentials.

## Changes

1. Resolve `/export <mode>` to the latest matching UUIDv7 contest before opening
   the destination editor. Failed contests are eligible. Explicit IDs must match
   the requested mode. Missing targets name the mode; destination errors remain
   in the path editor. Tests cover multiple contests, a latest failed contest,
   explicit targeting, missing contests, and a session rebuilt from retained events.
2. Palette search indexes displayed key aliases. `Ctrl+L`, `C-l`, `ctrl l` and
   spacing variants rank the exact binding first. Ctrl+U clears the filter;
   an empty result teaches action/key search and clearing.
3. Composer Enter explicitly displays `unavailable Enter` and its reason.
   The structural guard still prevents paid requests through forged entries.
4. App tracks the last palette-edited text so consecutive palette edits create
   one recovery checkpoint. Direct typing or paste begins a new run. The shared
   input widget is unchanged. Edited recalls and stashed drafts are preserved.
5. Saving a key-replay recovery checkpoint appends its receipt to a new refusal
   notice. A deterministic refused local `/save` case with a stashed draft and
   edited recall proves both texts survive and the refusal remains visible.
6. Positive controls prove direct Enter sets a pending paid request, a forged
   available Shift+Enter with Kitty off cannot do so, and a real Enter after
   that replay can still submit.

## Regression evidence

`cargo test -p squad-tui --test ux_r4_interactions --test palette --test palette_safety`:
30 passed (7 new, 22 palette, 1 exhaustive safety), zero failed. Existing snapshots
are unchanged. Running the initial five new tests against the original product
code exited 101 with assertion failures for export targeting, key search and
history coalescing; the two carried safety/refusal controls already passed.
The final two added regressions cover the Enter row text and edited recall/new-run
boundaries.

## Real TUI walls (80×24, private `tmux -L r4b`)

Built `cargo build -p squad-cli --bin squad --example mock_openrouter`, then used
`scripts/offline-room.sh --run --scenario happy` inside the private server.
NO_COLOR, COLORTERM, SQUAD_THEME and COLORFGBG were unset. Captures are real tmux
cells; they establish behavior/layout, not native display or physical key delivery.

| Wall | Result | Captures |
|---|---|---|
| 1 | PASS | `wall1-missing.txt` names the absent debate without a path editor; `wall1-path.txt`, `wall1-written.txt`, `debate.md` show completed Debate → bare export → written transcript. `wall1-resumed-path.txt`, `wall1-resumed-written.txt`, `debate-resumed.md` repeat after a real `-r <session-id>`. `wall1-collision.txt` retains the editor after collision. |
| 3 | PASS | `wall3-key-search.txt`: C-l finds Ctrl+L alone; `wall3-no-match.txt`: Ctrl+U cleared the previous filter, then an impossible query displays the clearing hint. |
| 4 | PASS | `wall4-unavailable.txt` displays unavailable Enter and its reason; activation in `wall4-refused.txt` keeps the palette open and explains refusal. |
| 5 | PASS | `wall5-edited.txt`, `wall5-recalled.txt`, `wall5-next-history.txt`: type `preserve this draft`; activate Backspace twice and Delete previous word through the palette; Up recalls the original immediately, next Up reaches the preceding export rather than an intermediate edit. |

For the resume check, Python SQLite backup copied the running room's databases;
a temporary launcher used that copy and appended `-r <session-id>`. It otherwise
kept the offline launcher's sanitized environment and synthetic provider.

Only CHANGELOG and this new evidence directory are outside the owned source/test
territory. No other source, test, snapshot, or shared input widget was changed.
A separate wiki update records the durable routing/history lessons.

Native terminal key delivery, macOS/Windows and live providers were not tested.
Failed-contest targeting and exact explicit-ID routing are deterministic tests;
the hand-driven exports used completed debates. Multiple same-mode contests were
also completed in the real room; the final export is captured separately.

## Final workspace gate

Exit **0**, one uninterrupted run on dev3 with NO_COLOR, COLORTERM, SQUAD_THEME
and COLORFGBG unset:

```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast
```

2122 raw Cargo-reported passes, 0 failed, 4 ignored across 339 summaries
(includes nested child-process summaries). The seven new interaction tests and
existing palette suites passed within this gate. No snapshots changed.

`wall1-latest-written.txt` and `debate-2.md` show the second same-mode contest's
topic exported after collision recovery via Tab and Enter.

Final cleanup: `cargo clean` is run after committing and pushing this branch.

Raw captures retain their final blank screen rows; exported Markdown retains
the writer's blank final line. Those evidence-only blank-at-EOF diff warnings
are intentional. Other staged whitespace checks pass.
