# Reference screenshots: lazygit and helix

Captured 2026-11-29 on dev1 on a private Xvfb display (2560x1440x24, no window manager), so no other desktop activity could reach the terminals. Terminals: kitty 0.45.0 and xterm, DejaVu Sans Mono 11 pt in both. Dark = bg #16161e / fg #c8c8d0. Light = white / #1c1c1c (kitty) or white / black (xterm).

Versions: lazygit 0.66.3 (release binary, git 2.53.0), helix 25.07.1 (release binary + its runtime dir). Neither was on PATH, so the official Linux release binaries were downloaded into the session scratchpad (no builds).

Helix themes: dark shots use `default`, light shots use `onelight` (set through a config file, not typed). Helix has no language server here, so its status area shows "Language server exited" in some shots.

Known xterm caveat: xterm has no truecolor, so helix `onelight` in xterm renders with wrong colours (black gutter and black popup background on a white terminal). That is how it really draws there.

States: lazygit `main` = main view, repo with 12 commits, 3 branches, modified/staged/untracked files. `help` = keybindings menu (`?`). `confirm` = "Drop commit" confirmation popup (Commits panel, `d`, not confirmed). helix `edit` = demo.rs (131 lines of Rust), cursor on line 60. `picker` = command palette (`Space ?`). `spacemenu` = `Space` popup.

## Files

| file | app | state | terminal | theme | size |
|---|---|---|---|---|---|
| helix-edit-kitty-dark-140x42.png | helix | edit | kitty | dark | 140x42 |
| helix-edit-kitty-dark-80x24.png | helix | edit | kitty | dark | 80x24 |
| helix-edit-kitty-light-140x42.png | helix | edit | kitty | light | 140x42 |
| helix-edit-kitty-light-80x24.png | helix | edit | kitty | light | 80x24 |
| helix-edit-xterm-dark-140x42.png | helix | edit | xterm | dark | 140x42 |
| helix-edit-xterm-dark-80x24.png | helix | edit | xterm | dark | 80x24 |
| helix-edit-xterm-light-140x42.png | helix | edit | xterm | light | 140x42 |
| helix-edit-xterm-light-80x24.png | helix | edit | xterm | light | 80x24 |
| helix-picker-kitty-dark-140x42.png | helix | picker | kitty | dark | 140x42 |
| helix-picker-kitty-dark-80x24.png | helix | picker | kitty | dark | 80x24 |
| helix-picker-kitty-light-140x42.png | helix | picker | kitty | light | 140x42 |
| helix-picker-kitty-light-80x24.png | helix | picker | kitty | light | 80x24 |
| helix-picker-xterm-dark-140x42.png | helix | picker | xterm | dark | 140x42 |
| helix-picker-xterm-dark-80x24.png | helix | picker | xterm | dark | 80x24 |
| helix-picker-xterm-light-140x42.png | helix | picker | xterm | light | 140x42 |
| helix-picker-xterm-light-80x24.png | helix | picker | xterm | light | 80x24 |
| helix-spacemenu-kitty-dark-140x42.png | helix | spacemenu | kitty | dark | 140x42 |
| helix-spacemenu-kitty-dark-80x24.png | helix | spacemenu | kitty | dark | 80x24 |
| helix-spacemenu-kitty-light-140x42.png | helix | spacemenu | kitty | light | 140x42 |
| helix-spacemenu-kitty-light-80x24.png | helix | spacemenu | kitty | light | 80x24 |
| helix-spacemenu-xterm-dark-140x42.png | helix | spacemenu | xterm | dark | 140x42 |
| helix-spacemenu-xterm-dark-80x24.png | helix | spacemenu | xterm | dark | 80x24 |
| helix-spacemenu-xterm-light-140x42.png | helix | spacemenu | xterm | light | 140x42 |
| helix-spacemenu-xterm-light-80x24.png | helix | spacemenu | xterm | light | 80x24 |
| lazygit-confirm-kitty-dark-140x42.png | lazygit | confirm | kitty | dark | 140x42 |
| lazygit-confirm-kitty-dark-80x24.png | lazygit | confirm | kitty | dark | 80x24 |
| lazygit-confirm-kitty-light-140x42.png | lazygit | confirm | kitty | light | 140x42 |
| lazygit-confirm-kitty-light-80x24.png | lazygit | confirm | kitty | light | 80x24 |
| lazygit-confirm-xterm-dark-140x42.png | lazygit | confirm | xterm | dark | 140x42 |
| lazygit-confirm-xterm-dark-80x24.png | lazygit | confirm | xterm | dark | 80x24 |
| lazygit-confirm-xterm-light-140x42.png | lazygit | confirm | xterm | light | 140x42 |
| lazygit-confirm-xterm-light-80x24.png | lazygit | confirm | xterm | light | 80x24 |
| lazygit-help-kitty-dark-140x42.png | lazygit | help | kitty | dark | 140x42 |
| lazygit-help-kitty-dark-80x24.png | lazygit | help | kitty | dark | 80x24 |
| lazygit-help-kitty-light-140x42.png | lazygit | help | kitty | light | 140x42 |
| lazygit-help-kitty-light-80x24.png | lazygit | help | kitty | light | 80x24 |
| lazygit-help-xterm-dark-140x42.png | lazygit | help | xterm | dark | 140x42 |
| lazygit-help-xterm-dark-80x24.png | lazygit | help | xterm | dark | 80x24 |
| lazygit-help-xterm-light-140x42.png | lazygit | help | xterm | light | 140x42 |
| lazygit-help-xterm-light-80x24.png | lazygit | help | xterm | light | 80x24 |
| lazygit-main-kitty-dark-140x42.png | lazygit | main | kitty | dark | 140x42 |
| lazygit-main-kitty-dark-80x24.png | lazygit | main | kitty | dark | 80x24 |
| lazygit-main-kitty-light-140x42.png | lazygit | main | kitty | light | 140x42 |
| lazygit-main-kitty-light-80x24.png | lazygit | main | kitty | light | 80x24 |
| lazygit-main-xterm-dark-140x42.png | lazygit | main | xterm | dark | 140x42 |
| lazygit-main-xterm-dark-80x24.png | lazygit | main | xterm | dark | 80x24 |
| lazygit-main-xterm-light-140x42.png | lazygit | main | xterm | light | 140x42 |
| lazygit-main-xterm-light-80x24.png | lazygit | main | xterm | light | 80x24 |

## Visual conventions observed (facts only)

### lazygit
- Layout: left column of stacked panels (Status, Files, Local branches, Commits, Stash), right column of Unstaged/Staged changes (or Log/Patch for the selected item), Command log at bottom right. At 80x24 the right column splits into two narrow diff panes and left panel contents are truncated at the border.
- Focus: the focused panel's border and title are bright green and bold; unfocused borders and titles are default foreground. The focused panel's counter (e.g. "1 of 9") is green bold, unfocused ones are plain.
- Border style: single-line box-drawing with rounded corners.
- Title placement: embedded in the top border, left-aligned, prefixed with the panel number in brackets ("[2]-Files"). Sibling tabs follow the title separated by " - " ("Files - Worktrees - Submodules"); the active tab is green, others plain.
- Counters: "n of m" is embedded in the bottom border, right-aligned.
- Key hints: one status line at the very bottom of the screen, "Label: <key> | Label: key | ...", labels in blue/violet; its content changes with the focused panel and the open popup (e.g. "Confirm: <enter> | Close/Cancel: <esc>"). "Donate" (magenta, underlined), "Ask Question" (yellow, underlined) and the version sit at the right end of that line. The `?` menu lists keys grouped by section.
- Selection: the selected row is a full-width solid background bar (blue/violet in the focused panel, grey in a panel that is not focused).
- Colour and bold: git semantics carry colour (green staged/added, red unstaged/modified, cyan hunk headers, yellow commit refs). Bold is used for diff file headers, the focused panel title, HEAD/branch refs and popup titles.
- Padding: panel text starts directly after the left border with no inner padding.
- Popups: the confirmation/error popup is a small green-bordered box centred horizontally, about a third of the way down, with its title ("Drop commit", "Error") embedded in the top border in green bold; the screen behind it stays drawn unchanged. The keybindings menu is a larger green-bordered box covering most of the width and part of the height, with "(Type to filter)" embedded in the top border at the right, section headings and key names in cyan, a highlighted selected row, and an "n of m" counter in the bottom border.

### helix
- Layout: full-screen buffer, line-number gutter at the left (dim, current line number bright/bold), one-row status line near the bottom, one message row below it.
- Focus: single buffer, so focus is the block cursor and the bright current line number; the status line shows the mode label ("NOR", "INS") at its left. In the picker the input line shows a pink block cursor.
- Border style: popups and the picker use a single-line box with square corners.
- Title placement: the space-menu popup has its title ("Space") embedded in the top border at the left and a closing hint ("<space>") embedded in the bottom border at the right. The picker has no title: a prompt line with the match count ("394/394") right-aligned, then a horizontal rule.
- Key hints: shown in the space-menu popup as a two-column list (key, description). The command palette lists name, bindings and doc columns under a header row.
- Selection: in the palette the selected row has a ">" marker at its left and brighter text (onelight adds a grey bar and red text); in the buffer the selection is the block cursor ("1 sel" in the status line).
- Colour and bold: syntax colours in the buffer (keywords, types, functions, punctuation distinct); UI chrome is low contrast (dim gutter, muted popup text); bold is used sparingly (current line number, selected palette row, some keywords in the light theme).
- Padding: the picker has a blank row under its input line and a list indented about 2 cells from the border; space-menu keys are indented about 2 cells with about 3 cells between key and description.
- Popups: the picker is centred over the buffer (about 90% width, most of the height) with buffer lines visible above and below; the space-menu is anchored bottom-right above the status line, covering the right part of the buffer, with the rest of the buffer still drawn. The popup background is a slightly different fill from the buffer in the dark theme.
