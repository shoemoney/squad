# Round 4, package E: terminal presentation qualification

What was checked on a real display, what it showed, what was fixed, and what could not be checked.
Everything here was produced on dev2 (Linux, Xorg dummy + XFCE on `DISPLAY=:1`, kitty 0.45.0, xterm 407,
xclip 0.13, ImageMagick `import`, xdotool, util-linux `script`) against the offline fixture
(`docs/offline-fixture.md`), never a live provider. **macOS and Windows were not tested.**

Layout:

| Folder | Contents |
|---|---|
| `bytes/` | raw output streams captured through a pty (`*.raw`) and `AUDIT.txt`, the colour-escape audit of each |
| `shots/` | window screenshots from the first pass: `v0.5.0-*` are the unmodified v0.5.0 binary, the rest are the interaction runs on this branch |
| `facts/` | one text file per interaction run (clipboard, mouse, multi-line draft), plus `contrast-measurements.txt` |
| `polish/` | before/after screenshots of 13 screens in 7 terminal configurations; start at [`polish/INDEX.md`](polish/INDEX.md) |
| `tools/` | the scripts that produced all of it (`capture_bytes.sh`, `sgr_audit.py`, `shoot.sh`, `polish.sh`, `interact.sh`, `room.sh`, `contrast.py`, `make_index.py`) |

## 1. Raw bytes: no RGB below truecolor, slots 0-15 only for 16 colours

`tools/capture_bytes.sh` runs the real room in a pty under `script` (`env -i`, so only the named variables exist),
types a Survey, quits, and keeps the stream. `tools/sgr_audit.py` parses every SGR and OSC sequence. Branch head.

| Capture | Environment | RGB sequences | Colour slots used | OSC 11 query sent | Result |
|---|---|---|---|---|---|
| [`xterm-nocolorterm.raw`](bytes/xterm-nocolorterm.raw) | `TERM=xterm`, COLORTERM unset | 0 | 2, 3, 5, 6, 12, 13 (all 0-15) | yes | **pass** |
| [`xterm-light-env.raw`](bytes/xterm-light-env.raw) | `TERM=xterm SQUAD_THEME=light` | 0 | 1, 4, 5, 8 (all 0-15) | no (theme forced) | **pass** |
| [`xterm-colorfgbg-light.raw`](bytes/xterm-colorfgbg-light.raw) | `TERM=xterm COLORFGBG=0;15` | 0 | 1, 4, 5, 8 | yes | **pass** |
| [`xterm256.raw`](bytes/xterm256.raw) | `TERM=xterm-256color` | 0 | 36, 69, 141, 173, 189, 205, 221 (cube) | yes | **pass** |
| [`truecolor.raw`](bytes/truecolor.raw) | `COLORTERM=truecolor` | 139 | n/a | yes | **pass** (RGB expected) |
| [`no-color-1.raw`](bytes/no-color-1.raw) | `NO_COLOR=1`, truecolor terminal | 0 | none: no colour sequence at all, no OSC | no | **pass** |
| [`no-color-empty.raw`](bytes/no-color-empty.raw) | `NO_COLOR=` (empty) | 172 | n/a | yes | **pass**: empty value does not disable colour |

The dark 16-colour capture uses slot 12 (bright blue) where v0.5.0 used slot 4: see defect 2 below.
The light captures contain no SGR 2 (faint) at all, the dark ones do: see defect 1.
`bytes/real-squad-SIG*.raw` and `baseline-v0.5.0-SIGTERM.raw` are the signal captures of section 5.

## 2. Direct screenshots: terminal by theme by result

Auto theme (no `SQUAD_THEME`, no `COLORFGBG`), so the app chose from the terminal's own OSC 11 reply. Neither terminal sets `COLORFGBG`, so the choice came from the reply
(`tools/osc11_probe.sh`): xterm answers `ESC ] 11 ; rgb:ffff/ffff/ffff BEL` ([white](shots/osc11-probe-xterm-white.png),
[black](shots/osc11-probe-xterm-black.png)), kitty answers `rgb:0000/0000/0000` ending in `ESC \`
([black](shots/osc11-probe-kitty-black.png), [white](shots/osc11-probe-kitty-white.png)), xterm with
`allowColorOps: false` does not answer ([shot](shots/osc11-probe-xterm-silent-white.png)). "Contrast" is measured from the screenshot pixels (`tools/contrast.py`, WCAG ratio, within about 5%).

| Terminal | Background | Theme picked | After this branch | Screenshot (before / after) |
|---|---|---|---|---|
| kitty, truecolor | white | light | **pass**; before: roster status and placeholder 1.62:1, **fail**; after 7.00:1 | [`v0.5.0-kitty-light--C-done`](shots/v0.5.0-kitty-light--C-done.png) / [`kitty-light-80x24--04`](polish/after/kitty-light-80x24--04-idle-after-replies.png) |
| kitty, truecolor | black | dark | **pass** (7.28:1 quiet text) | [`v0.5.0-kitty-dark--C-done`](shots/v0.5.0-kitty-dark--C-done.png) / [`kitty-dark-80x24--04`](polish/after/kitty-dark-80x24--04-idle-after-replies.png) |
| xterm, `TERM=xterm` (16 colours) | white | light | **pass** (blue accent, red/blue/magenta members, no faint) | [`v0.5.0-xterm-light--C-done`](shots/v0.5.0-xterm-light--C-done.png) / [`xterm16-light-80x24--04`](polish/after/xterm16-light-80x24--04-idle-after-replies.png) |
| xterm, `TERM=xterm` (16 colours) | black | dark | **pass**; before: member 4 in blue 2.23:1, **fail**; after bright blue 4.43:1 | [`v0.5.0-xterm-dark--C-done`](shots/v0.5.0-xterm-dark--C-done.png) / [`xterm16-dark-80x24--04`](polish/after/xterm16-dark-80x24--04-idle-after-replies.png) |
| xterm, `TERM=xterm-256color` | white | light | **pass** | [`v0.5.0-xterm256-light--C-done`](shots/v0.5.0-xterm256-light--C-done.png) |
| xterm, `TERM=xterm-256color` | black | dark | **pass** | [`v0.5.0-xterm256-dark--C-done`](shots/v0.5.0-xterm256-dark--C-done.png) |
| kitty, `NO_COLOR=1` | white / black | mono | **pass**: no colour, focus by reverse video, identity by name only | [`kitty-mono-80x24--04`](polish/after/kitty-mono-80x24--04-idle-after-replies.png) (and `v0.5.0-kitty-mono-*`) |
| xterm, `NO_COLOR=1` | white / black | mono | **pass** | `v0.5.0-xterm-mono-light--C-done`, `v0.5.0-xterm-mono-dark--C-done` |
| xterm that **never answers** OSC 11 (`allowColorOps: false`) | white | dark (wrong) | **fail** before: yellow and cyan text on white. After: same palette, but the room says so after 2 s and names `SQUAD_THEME=light` | [`v0.5.0-silent-light--C-done`](shots/v0.5.0-silent-light--C-done.png) / [`after-silent-light--A-start`](shots/after-silent-light--A-start.png) |
| same, black | black | dark | pass, with the same one-time hint | [`after-silent-dark--A-start`](shots/after-silent-dark--A-start.png) |

A terminal that never answers cannot be told apart from one that has not answered yet, so the dark default stays
(it is right for most terminals that stay silent). The hint is the fix: it appears once, 2 s after start, only when
the query was really sent and no reply and no `COLORFGBG` exist, and any key dismisses it.

## 3. What the screenshots and bytes showed, and what changed

| # | Defect | Evidence | Fix | Test (fails before) |
|---|---|---|---|---|
| 1 | Light themes drew quiet text with the terminal's faint attribute: kitty blends it into the background, 1.62:1 for the roster status and 2.49:1 for the placeholder | [`facts/contrast-measurements.txt`](facts/contrast-measurements.txt), `v0.5.0-kitty-light--C-done.png` | `finish_buffer` replaces faint by the real grey (7.0:1) on light, in every tier; the too-small screen now runs the same pass | `light_frames_carry_no_faint_text_and_quiet_text_is_a_real_grey` |
| 2 | 16-colour dark: plain blue (xterm #0000ee) is 2.23:1 on black | `v0.5.0-xterm-dark--C-done.png`, `facts/contrast-measurements.txt` | bright blue in the final pass | `ansi16_dark_never_emits_plain_blue_foreground` |
| 3 | Copy never reached the host clipboard: the app built the OSC 52 request and showed "Copy requested" but nothing wrote it | `xclip -o` empty after Ctrl+Y in kitty (first run) | the event loop writes the request; later a local tool (`xclip`, `wl-copy`, `xsel`, `pbcopy`) | `a_copy_request_is_written_to_the_terminal`, `local_clipboard::*`, `copy_through_the_loop::*` |
| 4 | Nothing marked the focused transcript | `polish/before/*--04b-transcript-focused.png` | heavy bar in the gutter, bold so it shows in mono | `the_focused_pane_is_marked_in_every_theme` |
| 5 | Silent terminal on white: unreadable, no explanation | section 2 | one-time hint | `event_loop::tests::a_silent_terminal_gets_a_theme_hint_once_the_grace_period_passes` |
| 6 | SIGTERM / SIGHUP / SIGQUIT / SIGINT left the screen, mouse tracking and raw mode on | `bytes/baseline-v0.5.0-SIGTERM.raw` has no restore sequence | handled: terminal restored, exit 128+signal, in-flight work left unfinished for the next start to recover (the existing hangup tests require that); also during the startup screen | `terminal_restoration::*` (real PTY) |
| 7 | A split background reply leaked its tail into the composer | owner's tmux repro | the tail is discarded to its terminator, 2 s or a non-reply key | `split_background_reply::*`, `a_split_background_reply_leaves_the_composer_empty` |
| 8 | Composer title kept `history 2/2 ...` after the entry was cleared | owner's report | clearing ends the recall | `composer_history::*` |
| 9 | Square black boxes, titles touching corners, a 28-row empty first-run box, Y/N printed twice | `polish/INDEX.md` | one panel frame; content-height guide; one place asks | `panels_share_one_rounded_quiet_frame_in_every_theme`, `start_here_is_as_tall_as_its_content`, `the_preflight_panel_is_the_only_place_that_asks_for_y_or_n` |

## 4. Mouse, clipboard, multi-line selection, resize

All on the real windows, driven with `xdotool` (XTEST), results in `facts/`.

| Check | Terminal | Result | Evidence |
|---|---|---|---|
| Mouse capture on: plain drag | xterm, kitty | selects nothing natively (the app gets the mouse); Shift+drag selects natively | [`xterm-mouse-on`](facts/xterm-mouse-on.txt), [`kitty-mouse-on`](facts/kitty-mouse-on.txt) |
| `SQUAD_MOUSE=off`: plain drag | xterm, kitty | native selection works, primary selection receives the text | [`xterm-mouse-off`](facts/xterm-mouse-off.txt), [`kitty-mouse-off`](facts/kitty-mouse-off.txt) |
| Synthetic sentinel copied with Ctrl+Y, no SSH | kitty, xterm | **pass**: `SOURCE_fixture/member0` replaced `STALE-CLIPBOARD-MARKER` on the host clipboard through `xclip`; notice "Copied 22 characters to the clipboard (xclip)." | [`kitty-clip-local`](facts/kitty-clip-local.txt), [`xterm-clip-local`](facts/xterm-clip-local.txt), [shot](shots/kitty-clip-local--K-copied.png) |
| Same with `SSH_TTY` set (OSC 52 only) | kitty | **pass** | [`kitty-clip-ssh`](facts/kitty-clip-ssh.txt) |
| Same with `SSH_TTY` set | xterm | **does not arrive**: xterm ignores OSC 52 unless configured; the notice says delivery is not confirmed | [`xterm-clip-ssh`](facts/xterm-clip-ssh.txt) |
| v0.5.0, kitty, no local tool | kitty | OSC 52 was never written (defect 3); the clipboard stayed empty | first-run result, see section 3 |
| Four-line draft, Ctrl+A | xterm light/dark, kitty dark | every selected line is a reverse-video block including the line breaks | [`xterm-light-multiline--E-selected`](shots/xterm-light-multiline--E-selected.png) |
| Shrink to 60x18 and back | xterm light/dark, kitty dark | too-small screen shows spend and the way out; on growing back the draft and the selection are intact and the frame is identical | [`F-small`](shots/xterm-light-multiline--F-small-60x18.png) / [`G-restored`](shots/xterm-light-multiline--G-restored.png) |

Function keys sent through XTEST (F1, F6, F8, F12) never reached the terminals on this display, so panels were
opened through the command palette (Ctrl+P). Real F-key delivery was not verified here.

## 5. Signals, panic and the real binary

`bytes/real-squad-SIG{TERM,HUP,QUIT,INT}.raw` are the real `squad` binary under a pty, signalled from outside:
exit status 143, 129, 131, 130, with `ESC[?1049l`, `ESC[?2004l`, `ESC[?1006l` and `ESC[?25h` in the stream.
`bytes/baseline-v0.5.0-SIGTERM.raw` is v0.5.0 under the same harness: killed by the signal, no restore sequence.
The test suite runs the same checks on a real PTY, including termios being restored and a panic printing its message
after the alternate screen is left.

## 6. Not verified

- **macOS and Windows were not tested.** The macOS clipboard path (`pbcopy`) and Terminal.app's behaviour are
  covered by unit tests with injected environment and a fake tool on `PATH`, not by a Mac.
- Wayland (`wl-copy`) is covered by selection tests only; this display is X11.
- Terminals other than kitty and xterm (GNOME Terminal, Alacritty, WezTerm, iTerm2, tmux, screen) were not run.
- Real F-key delivery through this window manager (see section 4).
- Perceived contrast on a physical display; the numbers are from pixels on the dummy display.
- Screen readers, animation smoothness, sustained sessions.
