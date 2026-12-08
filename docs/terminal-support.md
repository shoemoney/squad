# Terminal and platform support

What Squad v0.5.0 is known to do in which terminal, and what nobody has checked yet. Last
reviewed **2026-11-29** against **v0.5.0**. Anything not marked **Verified** is a
guess about how the terminal will behave, not a promise.

## What exists

| Build | Status |
|---|---|
| Linux x64 (`x86_64-unknown-linux-gnu`) | Published binary, Homebrew, build from source |
| macOS Apple silicon (`aarch64-apple-darwin`) | Published binary, Homebrew, build from source |
| Windows, Linux arm64, macOS Intel | **No build.** `./setup.sh` stops with a clear message |

Squad draws in the alternate screen and needs a real terminal on stdin and stdout. It exits with
`Squad requires a terminal` when either is a pipe. `TERM` must be set and must not be `dumb`.

## How to read the matrix

| Mark | Meaning |
|---|---|
| **Verified** | Someone (or an automated test) saw it work, and the *how* and *when* are in the notes below the matrix |
| **Expected** | Squad's code handles it and the terminal normally supports it, but nobody has run it there |
| **Unverified** | No evidence either way, or the terminal is known to vary |
| **No** | Not available (no build, no such feature) |

"Verified" is scoped to the exact terminal and platform in that row. A kitty result on Linux says
nothing about kitty on macOS.

## Matrix: terminal by platform by feature

Rows are where Squad runs. Columns are what Squad needs from the terminal. Details for each
feature follow the matrix.

| Terminal · platform | 80×24 minimum | Colour depth | Theme auto-detect | Mouse | Clipboard (Ctrl+Y) | Kitty keyboard protocol · Shift+Enter | Bracketed paste | Resize |
|---|---|---|---|---|---|---|---|---|
| **kitty** · Linux x64 (direct, no tmux) | Unverified¹ | **Verified** truecolor² | **Verified**³ | **Verified** wheel; click⁴ | Unverified⁵ | **Verified** Shift+Enter inserts a newline⁶ | Unverified⁷ | Unverified⁸ |
| **xterm** · Linux x64 (direct) | **Verified** 80×24⁹ | **Verified** 16-colour via `TERM=xterm`, and 256 / 16 / mono screenshots¹⁰ | **Verified** by PTY test; screenshot of a white xterm³ | Unverified | Unverified⁵ | **Verified** no kitty protocol: Shift+Enter is plain Enter, use Ctrl+J or Alt+Enter¹¹ | Unverified⁷ | Unverified⁸ |
| **tmux** · Linux x64 (inside either of the above) | **Verified** 80×24, 100×30, 140×42, 60×18 and back¹² | **Verified** `TERM=xterm` launched inside tmux sends only 16-colour slots; tmux's usual `TERM` also maps to 16 colours (from the code)¹³ | Unverified (tmux may not pass the OSC 11 reply) | **Verified** synthetic SGR click and wheel only¹⁴ | Unverified⁵ | Unverified (tmux needs `extended-keys`; Ctrl+J works regardless) | **Verified** (`paste-buffer -p`)⁷ | **Verified**⁸ |
| Automated PTY tests · Linux x64 | **Verified** too-small screen and recovery¹⁵ | **Verified** `NO_COLOR` and default colour¹⁵ | **Verified** silent terminal, white background, explicit theme¹⁵ | n/a | n/a | n/a | Restored on exit¹⁵ | n/a |
| Other Linux terminals (GNOME Terminal, Konsole, foot, Alacritty, WezTerm, Ghostty, urxvt, Linux console) | Expected | Expected | Expected where the terminal answers OSC 11; otherwise dark | Expected | Unverified⁵ | Expected on kitty-protocol terminals (kitty, foot, WezTerm, Ghostty, Alacritty); otherwise Ctrl+J / Alt+Enter | Expected | Expected |
| macOS arm64: **Terminal.app** | Unverified | Unverified (256-colour only, no truecolor) | Unverified | Unverified | Unverified | Unverified (no kitty protocol: Ctrl+J / Alt+Enter) | Unverified | Unverified |
| macOS arm64: iTerm2, kitty, WezTerm, Ghostty, Alacritty | Unverified | Unverified | Unverified | Unverified | Unverified | Unverified | Unverified | Unverified |
| **Windows** (Windows Terminal, conhost, WSL) | **No build.** WSL runs the Linux binary: Unverified | | | | | | | |
| Over **SSH** (any terminal) | Expected | Expected | Expected | Expected | Unverified⁵ | Unverified | Expected | Expected |
| **Screen readers** (VoiceOver, Orca, NVDA) | Unverified: no listener has used Squad. Nothing is claimed | | | | | | | |

On macOS the only thing ever checked is **installation**: on 2026-11-27 an Apple silicon Mac
downloaded the archive, passed the checksum, installed it and ran `squad --version`. Nobody
has driven the room on a Mac terminal.

### Notes: where each cell comes from

1. The 80×24 minimum was exercised on xterm and tmux (notes 9 and 12). It was not separately
   checked inside kitty.
2. A direct kitty launch kept `COLORTERM=truecolor`; its captured ANSI stream held 37 RGB
   foreground sequences (UX review 3, 2026-11-29, v0.4.0, `DISPLAY=:1`, dev3). The committed
   screenshot is `docs/media/themes/kitty-dark.png`.
3. Auto theme asks the terminal for its background colour (OSC 11, short timeout), falls back
   to `COLORFGBG`, then to dark. UX review 3 found that v0.4.0 was dark-only on a white xterm; the
   v0.5.0 light theme answers that, and `crates/squad-cli/tests/pty.rs` checks that a terminal reporting a white background gets
   the light palette, that a silent terminal neither hangs startup nor leaks probe bytes into
   the composer, and that an explicit `SQUAD_THEME` or `NO_COLOR` never asks the terminal.
   The committed screenshot is `docs/media/themes/xterm-light.png`. Perceived contrast on a physical
   light display has not been measured.
4. Direct kitty: wheel scrolled the transcript and the live-follow indicator changed (UX review 3).
   A click in the composer while the transcript had focus did **not** move focus in v0.4.0; the
   UX review 4 found that a synthetic click now transfers focus (that run used tmux, not
   kitty). Mouse capture is on by default; `SQUAD_MOUSE=off` turns it off so the terminal's own
   text selection works.
5. **Clipboard is never confirmed.** `Ctrl+Y` writes an OSC 52 sequence and says
   `Copy requested; delivery not confirmed`. Whether text reaches the system clipboard depends
   on the terminal allowing OSC 52 (many disable it by default, and tmux needs
   `set-clipboard on`). No host clipboard delivery has been tested in any terminal. If it does
   not arrive, `/save` and `/export` write files instead.
6. X11 Shift+Return inserted a newline in direct kitty and moved to the previous match in
   search (UX review 3). Squad asks the terminal whether it speaks the kitty keyboard protocol at
   startup. Only when it does is Shift+Enter distinguishable from Enter.
7. Bracketed paste is switched on at startup and off at exit (checked by the PTY terminal
   restoration test). A multiline Rank block pasted whole with tmux `paste-buffer -p` kept its
   line breaks (UX review 4, tmux only; kitty and xterm were not paste-tested). A paste larger than 32,768 bytes is refused with `Paste refused` and nothing is inserted
   (UX review 4, 1,500,000-byte test).
8. Resize, checked in tmux only: 80×24 ↔ 100×30 ↔ 140×42 ↔ 60×18 and back, draft preserved, below 80×24 the screen
   says `Terminal too small: WxH. Required: 80×24.` (UX review 4, v0.5.0, dev3, 2026-11-29).
9. xterm at exactly 80×24 (UX review 3; the harness first gave Squad 23 rows because tmux's status
   line took one, and the outer terminal was resized to 25 rows).
10. `TERM=xterm` with no `COLORTERM`: the raw byte stream used only 0–15 colour slots and no RGB
    (UX review 4). Screenshots of kitty dark, xterm light, `NO_COLOR=1` and `TERM=xterm-16color` are in
    `docs/media/themes/`. Note that physical contrast on a real display was **not** measured.
11. Without the kitty protocol, Shift+Enter arrives as a plain Enter and **sends the message**.
    Use `Ctrl+J` or `Alt+Enter` for a newline. The palette marks the Shift+Enter newline
    entry unavailable in that case.
12. Private tmux server, status bar off, 2026-11-29, v0.5.0, dev3. Real PTY captures, not
    mock-ups. Also confirmed: Ctrl+L repaints, Ctrl+Z does not suspend (it prints
    `Suspend is unavailable · use Ctrl+C to quit`), Ctrl+C quits from the palette.
13. In tmux, `TERM` is usually `screen`, `tmux` or `tmux-256color`. Squad maps `screen`, `tmux`,
    `xterm`, `linux`, `vt100` and a few other names to **16 colours** unless `COLORTERM` says
    `truecolor`/`24bit`; any other `TERM` gets the 256-colour palette. Set `COLORTERM=truecolor`
    (and tmux `terminal-features` / `Tc`) if you want more.
14. UX review 4 injected SGR mouse events into the PTY. That proves Squad parses them. It does not
    prove that a native terminal's pointer routing and text selection behave.
15. `crates/squad-cli/tests/pty.rs` runs the real `squad` binary in a pseudo-terminal against the
    loopback fixture: streamed round trip, Ctrl+C and SIGINT exits, terminal restoration
    (alternate screen, cursor, mouse, paste, raw mode), SIGHUP recovery, the missing-key message,
    the too-small screen at 60×15, and `NO_COLOR`. That is automation against a terminal
    *emulator library*, not a person at a keyboard.

See [Accessibility and scripting](accessibility-and-scripting.md) for the terminal environment contract, ASCII fallback, reduced motion and plain-mode integration status.

## Feature by feature

| Feature | What Squad does | If the terminal cannot |
|---|---|---|
| **Minimum size** | 80 columns × 24 rows. Smaller shows `Terminal too small: WxH. Required: 80×24.`, keeps your draft and room activity, and the palette is unavailable | Resize. `squad doctor` prints the size it sees |
| **Colour depth** | `NO_COLOR` (non-empty) or `SQUAD_THEME=mono` → none. `COLORTERM=truecolor`/`24bit` or a `-direct` `TERM` → 24-bit. `xterm`, `screen`, `tmux`, `linux`, `vt100`… → ANSI-16. Anything else → 256. RGB is never sent below true colour | Set `COLORTERM`, `TERM`, `SQUAD_THEME` or `NO_COLOR` yourself |
| **Mono** | Focus is reversed, quiet text dim, headline bold, links underlined; every member is named in text | |
| **Theme auto-detect** | `SQUAD_THEME=auto` (default): OSC 11 reply, else `COLORFGBG`, else dark. The probe never delays startup | `SQUAD_THEME=light` or `dark` |
| **Mouse** | Capture on by default: wheel scroll, click to focus and select a reply | `SQUAD_MOUSE=off` frees native selection |
| **Clipboard** | `Ctrl+Y` copies the selected or focused messages through OSC 52. Delivery is never confirmed | `/save`, `/export`, or `SQUAD_MOUSE=off` and select with the terminal |
| **Kitty keyboard protocol** | Probed once at startup, then enabled for disambiguated keys | `Ctrl+J` or `Alt+Enter` for a newline. Shift+Enter then submits |
| **Bracketed paste** | On while the room is open. Pastes up to 32,768 bytes; more is refused whole | Type or send a file with `squad send` |
| **Resize** | Redraws at once; below 80×24 shows the resize message; `Ctrl+L` clears and repaints | |
| **Suspend** | Ctrl+Z is deliberately inert. Quit with Ctrl+C and resume with `squad -r` | |
| **Synchronized output** | DEC mode 2026 is used when the terminal reports it, otherwise plain diffed drawing | |
| **Effects** | `SQUAD_FX=full`, `lite`, `off`; `lite` is chosen automatically over SSH | |

## Qualification results from UX review 4 (terminal pass)

> **Pending.** A separate terminal-qualification pass is producing real-terminal evidence (direct kitty and
> xterm light/dark screenshots, raw bytes under `TERM=xterm`, `NO_COLOR` set and empty,
> multiline selection, 60×18 restore, mouse off with native selection, and a copied sentinel
> received by the host clipboard). Its results will live under
> `docs/reports/ux-rounds/round-4-terminal/`.
>
> Until that directory exists in this repository, **none of those results are counted in the
> matrix above.** When it lands, update the cells it settles (clipboard above all) and link the
> files here.

## Where the evidence is

"UX review 3" and "UX review 4" are the numbered reviews of the real app. Review 3 is
[docs/reports/ux-rounds/round-3.md](reports/ux-rounds/round-3.md) (v0.4.0, direct kitty and xterm,
tmux). Review 4 (v0.5.0, tmux and raw byte captures) is published with its own evidence directory
on its own branch and is cited here by what it found, not by link.

## Report a terminal

If something misbehaves in a terminal not marked Verified, run `squad doctor` (it prints the
colour level and size), note `echo $TERM $COLORTERM`, and [open an issue](https://github.com/shoemoney/Squad/issues)
with the terminal's name, version and platform. Screenshots help. Do not paste your `.env`.

### Disconnect polling and macOS coverage

The room's independent exit watcher polls stdin with no requested events. This
relies on a valid, stable terminal descriptor and the OS reporting `POLLHUP`,
`POLLERR` or `POLLNVAL` even with an empty event mask. Ordinary readiness must not
set those flags. A failed poll alone is not evidence of a hangup; transient poll
errors now leave the watcher running. Confirmed terminal loss still has an
independent exit deadline, including when Crossterm is stuck inside its reader.

The macOS CI matrix runs workspace Nextest, including the healthy-idle PTY check,
master closure without a controlling terminal, stdin EOF and shutdown signal
regressions. The Linux review run does not prove macOS terminal-driver behavior;
that requires the macOS CI results. The tests use PTYs rather than every native
terminal emulator.
