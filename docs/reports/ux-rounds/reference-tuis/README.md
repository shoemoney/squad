# Reference TUIs

Matched screenshots of six well-regarded terminal apps, taken at the same cell sizes, font and background as Squad's own evidence captures, so a reviewer can compare Squad against them side by side. Each PNG has a `.txt` beside it with the pane text (what `tmux capture-pane -p` saw), handy for grep.

## Versions

| App | Version | Installed as | Path |
|---|---|---|---|
| lazygit | 0.66.3 (build 2026-11-07) | GitHub release tarball, linux x86_64 | `~/.local/bin/lazygit` |
| gitui | 0.28.1 | GitHub release tarball | `~/.local/bin/gitui` |
| helix (`hx`) | 25.07.1 (a05c151b) | GitHub release tarball; runtime in `~/.config/helix/runtime` | `~/.local/bin/hx` |
| k9s | v0.51.0 (commit 558caafe) | GitHub release tarball | `~/.local/bin/k9s` |
| btop | 1.4.6 | apt `btop 1.4.6-2` (already present) | `/usr/bin/btop` |
| yazi | 26.9.1 (8dd895c 2026-09-01) | prebuilt binary (already present) | `~/.local/bin/yazi` |

Nothing was built from source. Default configuration everywhere, except lazygit (startup popups and update check off, auto-fetch off) and a private `HOME` per capture.

## Capture method

Same pipeline as `scripts/onramp-evidence.py` (branch `integration/v0.8.0-merged`): a **real xterm window on `DISPLAY=:1`** running a private tmux server, grabbed with ImageMagick. Not a text renderer.

- Terminal: `xterm -geometry <cols>x<rows>+0+0 -fa "DejaVu Sans Mono" -fs 10 -bg '#10141c' -fg '#e5e9f0'` (xterm 407), `TERM=xterm-256color`, `COLORTERM=truecolor`, `LANG=C.UTF-8`.
- Sizes: **80x24** and **140x42** (the tmux pane is checked to equal the requested size before every run).
- Driver: `tmux -L <private> new-session -x W -y H`, keys via `tmux send-keys`, state settled when two consecutive `capture-pane` reads match, then `import -display :1 -window <xterm id> out.png`.
- Driver code is in [`capture/`](capture/) (`cap.py`, `run_git.py` for lazygit and gitui, `run_other.py` for the rest). Re-run with `python3 capture/run_git.py lazygit`, `python3 capture/run_other.py yazi 80x24`, and so on.
- Content: lazygit and gitui run inside a throwaway repo (4 commits, 2 branches, one staged, one unstaged, one untracked file). helix opens a 45-line Rust file. yazi runs in a folder of mixed files and folders. btop shows this machine as it is. Throwaway repos and folders were deleted afterwards.
- Font note: DejaVu Sans Mono has no Nerd Font glyphs, so yazi file icons show as empty boxes. Same font as Squad's captures, so it is a fair comparison for everything else.
- helix uses its own default theme (purple background); it paints its own background over the xterm colour. btop and k9s paint black.

## Grid

Each cell links 80x24 / 140x42. A dash means the app has no such screen (see the notes under each app).

| App | main | help / keys | confirmation | error | menu / palette | empty |
|---|---|---|---|---|---|---|
| **lazygit** | [80x24](lazygit/80x24-main.png) / [140x42](lazygit/140x42-main.png) | [80x24](lazygit/80x24-help.png) / [140x42](lazygit/140x42-help.png) | [80x24](lazygit/80x24-confirm.png) / [140x42](lazygit/140x42-confirm.png) | [80x24](lazygit/80x24-error.png) / [140x42](lazygit/140x42-error.png) | [80x24](lazygit/80x24-menu.png) / [140x42](lazygit/140x42-menu.png) | [80x24](lazygit/80x24-empty.png) / [140x42](lazygit/140x42-empty.png) |
| **gitui** | [80x24](gitui/80x24-main.png) / [140x42](gitui/140x42-main.png) | [80x24](gitui/80x24-help.png) / [140x42](gitui/140x42-help.png) | [80x24](gitui/80x24-confirm.png) / [140x42](gitui/140x42-confirm.png) | [80x24](gitui/80x24-error.png) / [140x42](gitui/140x42-error.png) | [80x24](gitui/80x24-menu.png) / [140x42](gitui/140x42-menu.png) | [80x24](gitui/80x24-empty.png) / [140x42](gitui/140x42-empty.png) |
| **btop** | [80x24](btop/80x24-main.png) / [140x42](btop/140x42-main.png) | [80x24](btop/80x24-help.png) / [140x42](btop/140x42-help.png) | [80x24](btop/80x24-confirm.png) / [140x42](btop/140x42-confirm.png) | - | [80x24](btop/80x24-menu.png) / [140x42](btop/140x42-menu.png) | [80x24](btop/80x24-empty.png) / [140x42](btop/140x42-empty.png) |
| **helix** | [80x24](helix/80x24-main.png) / [140x42](helix/140x42-main.png) | [80x24](helix/80x24-help.png) / [140x42](helix/140x42-help.png) | [80x24](helix/80x24-picker.png) / [140x42](helix/140x42-picker.png) | [80x24](helix/80x24-error.png) / [140x42](helix/140x42-error.png) | [80x24](helix/80x24-menu.png) / [140x42](helix/140x42-menu.png) | [80x24](helix/80x24-empty.png) / [140x42](helix/140x42-empty.png) |
| **yazi** | [80x24](yazi/80x24-main.png) / [140x42](yazi/140x42-main.png) | [80x24](yazi/80x24-help.png) / [140x42](yazi/140x42-help.png) | [80x24](yazi/80x24-confirm.png) / [140x42](yazi/140x42-confirm.png) | [80x24](yazi/80x24-overwrite.png) / [140x42](yazi/140x42-overwrite.png) | [80x24](yazi/80x24-menu.png) / [140x42](yazi/140x42-menu.png) | [80x24](yazi/80x24-empty.png) / [140x42](yazi/140x42-empty.png) |
| **k9s** | [80x24](k9s/80x24-main.png) / [140x42](k9s/140x42-main.png) | [80x24](k9s/80x24-help.png) / [140x42](k9s/140x42-help.png) | [80x24](k9s/80x24-confirm.png) / [140x42](k9s/140x42-confirm.png) | [80x24](k9s/80x24-error.png) / [140x42](k9s/140x42-error.png) | [80x24](k9s/80x24-menu.png) / [140x42](k9s/140x42-menu.png) | - |

Substitutions: helix has no yes/no dialog, so its "confirmation" cell is the file picker (the closest modal). yazi has no error screen I could provoke honestly, so its "error" cell is the overwrite-file confirmation. btop has no error screen. lazygit also has an input-dialog capture (`80x24-input.png`, the upstream prompt shown before the failing push). Every image:

- **lazygit**: [main](lazygit/80x24-main.png) ([140](lazygit/140x42-main.png)), [help (?)](lazygit/80x24-help.png) ([140](lazygit/140x42-help.png)), [confirm (discard)](lazygit/80x24-confirm.png) ([140](lazygit/140x42-confirm.png)), [error (push)](lazygit/80x24-error.png) ([140](lazygit/140x42-error.png)), [menu (reset)](lazygit/80x24-menu.png) ([140](lazygit/140x42-menu.png)), [empty (clean repo)](lazygit/80x24-empty.png) ([140](lazygit/140x42-empty.png)), [input dialog](lazygit/80x24-input.png) ([140](lazygit/140x42-input.png))
- **gitui**: [main](gitui/80x24-main.png) ([140](gitui/140x42-main.png)), [help (h)](gitui/80x24-help.png) ([140](gitui/140x42-help.png)), [confirm (reset)](gitui/80x24-confirm.png) ([140](gitui/140x42-confirm.png)), [error (push)](gitui/80x24-error.png) ([140](gitui/140x42-error.png)), [menu (branches)](gitui/80x24-menu.png) ([140](gitui/140x42-menu.png)), [empty (clean repo)](gitui/80x24-empty.png) ([140](gitui/140x42-empty.png))
- **btop**: [main](btop/80x24-main.png) ([140](btop/140x42-main.png)), [help (F1)](btop/80x24-help.png) ([140](btop/140x42-help.png)), [confirm (kill)](btop/80x24-confirm.png) ([140](btop/140x42-confirm.png)), [menu (Esc)](btop/80x24-menu.png) ([140](btop/140x42-menu.png)), [empty (filter)](btop/80x24-empty.png) ([140](btop/140x42-empty.png))
- **helix**: [main](helix/80x24-main.png) ([140](helix/140x42-main.png)), [help (Space menu)](helix/80x24-help.png) ([140](helix/140x42-help.png)), [file picker](helix/80x24-picker.png) ([140](helix/140x42-picker.png)), [palette (Space ?)](helix/80x24-menu.png) ([140](helix/140x42-menu.png)), [error (:q dirty)](helix/80x24-error.png) ([140](helix/140x42-error.png)), [empty (no file)](helix/80x24-empty.png) ([140](helix/140x42-empty.png))
- **yazi**: [main](yazi/80x24-main.png) ([140](yazi/140x42-main.png)), [help (F1)](yazi/80x24-help.png) ([140](yazi/140x42-help.png)), [confirm (trash)](yazi/80x24-confirm.png) ([140](yazi/140x42-confirm.png)), [confirm (overwrite)](yazi/80x24-overwrite.png) ([140](yazi/140x42-overwrite.png)), [menu (g)](yazi/80x24-menu.png) ([140](yazi/140x42-menu.png)), [empty dir](yazi/80x24-empty.png) ([140](yazi/140x42-empty.png))
- **k9s**: [main (no cluster)](k9s/80x24-main.png) ([140](k9s/140x42-main.png)), [help (?)](k9s/80x24-help.png) ([140](k9s/140x42-help.png)), [confirm (delete)](k9s/80x24-confirm.png) ([140](k9s/140x42-confirm.png)), [error (:pods)](k9s/80x24-error.png) ([140](k9s/140x42-error.png)), [palette (:)](k9s/80x24-menu.png) ([140](k9s/140x42-menu.png))

## What could not be captured, and why

- **k9s with a real cluster.** `kubectl get nodes` fails (no kubeconfig, nothing on localhost:8080). I captured k9s with a throwaway kubeconfig pointing at `https://127.0.0.1:6443`, where nothing listens. k9s v0.51.0 does not show a "cannot connect" screen in that case: it opens on the contexts list with Context/Cluster/User/K8s Rev/CPU/MEM all `n/a`, and a `:pods` command gives the "Ruroh? `pods` command not found" dialog. That is the no-cluster behaviour; no pod, namespace or log views exist in these shots.
- **helix** has no yes/no confirmation. Its guard is a refusal message (`:q` with unsaved changes).
- **gitui** has no command palette; the branch popup stands in for the menu slot.
- **btop** quit and signal flows: only the kill dialog is shown, never confirmed (no process was signalled).

## Observations to check against Squad

Row counts are at 80x24 and count rows that are always on screen whatever the content, excluding the frame lines of content panels unless noted.

### lazygit 0.66.3
1. **Selection:** the focused row is a full-width solid blue bar (`Discard all changes` in the menu, the file in the list). In an unfocused panel the selected row is a grey bar, so you can see where the cursor sleeps without it shouting.
2. **Key hints:** one bottom row, context-sensitive (`Stage: <space> | Commit: c | Stash: s | Discard: d | ...`), ending in `Keybindings: ?` and a version tag. In dialogs the row changes to `Execute: <enter> | Close/Cancel: <esc>`. Full list under `?`.
3. **Permanent chrome at 80x24:** 1 row (the hint bar). Panel borders are extra but carry titles (`[2]-Files`) and counters (`1 of 5`), so they earn their rows.
4. **Defaults in a confirmation:** it is a menu, not y/n. The **first item is preselected, and it is the most destructive** (`x Discard all changes`), with `Cancel` last. A grey explanatory box under the menu says exactly what the highlighted choice will do. Each item has a one-letter shortcut shown on the left.
5. **Errors:** a boxed `Error` dialog with the raw git stderr (`fatal: 'origin' does not appear to be a git repository ...`). Footer: `Confirm: <enter> | Close/Cancel: <esc>`. No suggested fix; the message is the tool's own.
6. **Empty state:** the diff pane says `No changed files` and the file list is blank; no hint about what to do next.
7. **Input dialog:** pre-fills a plausible answer (`origin main`) and shows a suggestions list you reach with Tab.
8. **Width handling:** at 80x24 the side panels truncate to ~25 columns and titles collapse (`Local branches - Re`), but the layout never reflows into a different structure.

### gitui 0.28.1
1. **Selection:** a solid blue bar on the focused panel's row; the other panel dims its borders and text (focus is shown by contrast, not just by a bar).
2. **Key hints:** one bottom row of `Label [key]` pairs (`Stage All [a] Stage [⏎] Reset [⇧D] ...`), trimmed to fit, ending `more [.]`. `.` expands the row to four lines with every command; `h` opens a scrollable `Help: all commands` popup. Popups replace the row (`Confirm [⏎] Close [⎋]`).
3. **Permanent chrome at 80x24:** 3 rows: tab bar (`Status [1] | Log [2] | ...`), a rule line, the hint row.
4. **Defaults in a confirmation:** `Reset: confirm file reset?` is a bare box. There is no Yes/No and no highlighted default: Enter confirms, Esc cancels, as the footer says. The default is only discoverable from the footer.
5. **Errors:** a red-titled `Error` popup: `push failed: git error:unsupported URL protocol; class=Net (12)`. Footer is only `Close [⎋]`. Raw libgit2 wording, no next step.
6. **Empty state:** both change lists are just blank boxes; nothing says "clean".
7. **Popup sizing:** popups are wider than their content at 80 columns and cover the panels behind them.
8. **Diff pane:** the right pane shows the diff of the selected file without being asked.

### btop 1.4.6
1. **Selection:** one reverse-video (maroon) row in the process list; the selection is only live in the process box.
2. **Key hints:** there is no hint bar. Hints live in the bottom border of the focused box (`↑ select ↓ info ↵ terminate kill signals Nice`) and in the top border (`menu`, `preset *`). `F1`, `?` or `h` opens a paged help window (`page 1/3`).
3. **Permanent chrome at 80x24:** 0 rows. Everything is a titled, bordered box; the clock and CPU model sit in border lines.
4. **Defaults in a confirmation:** the kill dialog reads `Send signal: 9 (SIGKILL) / To PID: ... (name)` with `Yes` and `No` buttons side by side and the process named. Which button is focused is shown only by style.
5. **Errors:** none provoked. Filtering to nothing is the nearest thing: the list simply empties and the counter reads `0/0`, with the filter text (`f zzz del`) kept in the box title.
6. **Empty state:** no message at all; header row (`Pid: Program: ...`) over blank space.
7. **Menu:** `Esc` opens a centred main menu: three large ASCII-art buttons (Options, Help, Quit) drawn over the live dashboard.
8. **Narrow terminal:** at 80x24 it shows 6 of the 32 CPU cores (140x42 shows all 32) and shortens the process columns instead of wrapping.

### helix 25.07.1
1. **Selection:** the cursor is a single highlighted cell (selection-first model); the status line shows `1 sel`. Pickers use a `>` marker plus a highlight bar.
2. **Key hints:** none on screen by default. Pressing `Space` (or `g`, `z`, ...) pops a boxed list of that prefix's next keys with a one-line description each, titled by the prefix. `Space ?` opens a fuzzy command palette with each command's keybinding and doc.
3. **Permanent chrome at 80x24:** 2 rows: the status line (mode `NOR`, file, `[+]` when dirty, `1 sel`, `line:col`) and the message line under it.
4. **Defaults in a confirmation:** none exist. `:q` with unsaved changes is refused, not asked.
5. **Errors:** one line on the bottom row, in red: `'quit': 1 unsaved buffer remaining: ["src/main.rs"]`. It names the command, the problem and the file, but gives no hint to use `:q!` or `:w`.
6. **Empty state:** `hx` with no file shows a blank `[scratch]` buffer with `~` filler and no welcome text.
7. **Picker:** `Space f` shows a centred box with a `3/3` count, a `>` input line and the candidate list; no key hints inside it.
8. **Gutter:** line numbers take a fixed 4-column gutter; the diff gutter is separate.

### k9s v0.51.0 (no cluster; see limits above)
1. **Selection:** a full-width bright cyan bar on the row.
2. **Key hints:** a block of `<key> Action` pairs in the header (top, centre), changing with the view (`<ctrl-d> Delete`, `<?> Help`, `<r> Rename`), next to the ASCII logo. `?` opens a multi-column Help table (Resource / General / Navigation).
3. **Permanent chrome at 80x24:** 7 header rows, 1 breadcrumb row at the bottom (`<contexts>`), and the 2 border lines of the table: about 10 of 24 rows.
4. **Defaults in a confirmation:** `Delete context "demo"?` with two buttons, `Cancel` and `OK`. **Cancel is focused by default** and is listed first; the safe choice is the default.
5. **Errors:** a modal with an ASCII cow: `Ruroh? \`pods\` command not found`, one `Dismiss` button. Friendly tone, but no next step such as listing valid commands or `:aliases`.
6. **Empty / disconnected state:** header fields all read `n/a`; the contexts table is the only view. No banner says "not connected".
7. **Command palette:** `:` opens a one-line prompt (`🐶>`) in a box above the table.
8. **Transient notices:** a status line under the breadcrumb shows short toasts (`Viewing contexts...`, `Resource name copied to clipboard...`).

### yazi 26.9.1
1. **Selection:** a solid blue bar on the hovered row in the middle column; marked files get a dashed box around the icon.
2. **Key hints:** none on screen. `F1` (or `~`) opens a full, scrolling keymap table; `g` opens a small which-key popup listing the keys that can follow. The status line shows mode, size, name, permissions, scroll position (`Top`) and `1/10`.
3. **Permanent chrome at 80x24:** 2 rows: the path header and the status line.
4. **Defaults in a confirmation:** `Trash 1 selected file?` lists the path and offers `[Y]es` (highlighted) and `(N)o`. **Yes is the highlighted default**; the overwrite prompt works the same way. Y is capitalised in brackets, N in parentheses.
5. **Errors:** the overwrite prompt is the only refusal-style screen captured: `Will overwrite the following file:` plus the full path. Nothing else is shown.
6. **Empty state:** `No items` centred in the file list.
7. **Layout:** three columns (parent, current, preview) always, even at 80 columns, so each is narrow and names are truncated.
8. **Which-key:** the `g` menu is an overlay anchored to the bottom, two or three keys per row.
