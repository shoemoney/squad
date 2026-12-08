# Round 4 · macOS terminal test of Squad v0.5.0

**Date:** 2026-11-29 (about 20:05 to 20:30 CST) · **Tester:** worker M on dev3, driving the owner's MacBook over `ssh mbp`
**Binary:** the released `squad-cli-aarch64-apple-darwin.tar.xz` from the v0.5.0 GitHub release, sha256 `4d03797c…114bb` (matches the `.sha256` asset), copied unmodified to the Mac. `squad --version` printed `squad 0.5.0`.
**Mac:** macOS 27.3 (26C5047e), arm64 · Terminal.app 2.15 · Ghostty 1.3.2-main+6711672de (tip build) · tmux next-3.9 (`/opt/homebrew/bin/tmux`, private socket) · cua-driver 0.34.0
**Provider:** the repo's offline `mock_openrouter` (built on dev3), reached from the Mac through a reverse ssh tunnel. Scenarios `happy`, `rate-429` and `slow`. No live provider, no API key.
**Launch line:** `env -i PATH=… HOME=~/squad-qa-r4/home TERM=… <fixture exports> squad --env-file /dev/null --data-dir …`, the same as `scripts/offline-room.sh`. Presentation variables (`SQUAD_THEME`, `NO_COLOR`, `COLORTERM`) were passed only when I set them.

## Read this first: the Mac screen was locked

When I got to the Mac, `CGSSessionScreenIsLocked` was true and the HID idle time was over 80 minutes (it was over 100 minutes by the end). The brief says not to work around a locked screen, so I did not. The consequences:

- **No real key events and no real mouse events could be delivered.** `cua-driver` refuses background input to a window that is not on screen (`off_space_or_ax_unresolved`, and `foreground` is the only suggested route, which I did not take). Every window I opened was `is_on_screen: false`. Screenshots still work, and they show the true rendering of the terminal.
- **Option-as-Alt, Cmd+V, real Shift+Enter, the Fn-row keys, the real mouse wheel, real clicks and native text selection were not tested with real input.** Where I could exercise the same code path another way, I say how in the matrix.
- **Ghostty could not be tested at all.** Launched with `open -a Ghostty` (three times, the last as a fresh `-n` instance with `--command`), it created no window while the screen was locked (`list_windows` for its pid stayed empty). Its AppleScript interface (which has `send key` with modifiers, `input text` and `send mouse …`) hung until it timed out with `-1712`, most likely on a first-use Automation consent prompt that nobody can answer on a locked screen. I did not retry, killed my Ghostty process and left the Automation question alone. The Ghostty column is therefore entirely "Not tested". Please re-run it with the owner at the keyboard; the kitty-keyboard questions (Shift+Enter, Option+Up) are the interesting part and only Ghostty can answer them.

How I drove what I could:

| Method | Used for | What it does and does not prove |
|---|---|---|
| Terminal.app `do script "…" in <my window>` (AppleScript) | typing text and a few control bytes into the TUI in Terminal.app, resizing the window (`number of columns/rows`), switching built-in profiles | Real Terminal.app → pty write path, and real Terminal.app rendering. It is **not** a key event, it always appends a Return (so a bare Esc cannot be sent: `ESC`+`CR` reads as Alt+Enter), and it cannot send an Option or Cmd chord. |
| `tmux -L sqqb` (private socket) attached **inside** my Terminal.app window, driven with `tmux send-keys` | every key and mouse row below marked "tmux" | The app sees the same bytes a terminal would send. Whether a Mac keyboard in Terminal.app sends those bytes is **not** shown. |
| A small Python pty harness on the Mac (`ptyrun.py`) | raw start-up and exit escape sequences, exit status for Ctrl+C / SIGINT / SIGTERM / SIGHUP | Exact, but not a real terminal. |
| `cua-driver get_window_state` | screenshots of the window I opened (window-scoped, so nothing else on the desktop is in them) | |

Light and dark backgrounds in Terminal.app: the system is in dark mode, so the built-in "Basic" profile is dark. For a true white background I used a per-tab override of background, text and bold colour (`set background color of selected tab …`) on my own tab only; no profile or default was changed. For a built-in light profile I also used **Silver Aerogel** (a translucent mid-grey, about `#929292` at 50% opacity). My first white-background mono run had invisible bold text because the tab override had not set the bold colour; that was my harness, not a product defect, and I re-ran it with the bold colour set (shown below).

## Matrix

Cell key: ✅ Verified working · ❌ Verified broken (see the defect number) · ⚪ Not tested (reason).
"T" = Terminal.app, "G" = Ghostty, "tmux" = tmux 3.9 running **inside** Terminal.app.

| Feature | Terminal.app | Ghostty | tmux inside Terminal.app |
|---|---|---|---|
| First frame, no stray characters in the composer | ✅ ([img](img/terminal-dark-first-frame.png)); roughly 30 launches, composer always empty | ⚪ no window while screen locked | ✅ ([img](img/tmux-first-frame.png)) |
| Too-small screen (`Terminal too small: 60×15. Required: 80×24.`) | ✅ 60×15, 40×10 and 79×23 ([60×15](img/terminal-too-small-60x15.png), [79×23](img/terminal-too-small-79x23.png)); draft and room kept | ⚪ | ⚪ not run |
| Live resize below 80×24 and back, large window | ✅ 100×30 → 60×15 → 40×10 → 79×23 → 100×30 → 200×60, repainted clean each time ([200×60](img/terminal-large-200x60.png)) | ⚪ | ⚪ not run |
| Theme auto-detect, dark background | ✅ Basic (black): dark theme ([img](img/terminal-theme-auto-black.png)) | ⚪ | ✅ dark picked through tmux (first-frame image) |
| Theme auto-detect, light background | ✅ white tab: light theme ([img](img/terminal-theme-auto-white.png)). Silver Aerogel (a translucent mid-grey profile) also picks light, but see defect 6 (no image kept: the profile is translucent) | ⚪ | ⚪ not run |
| `SQUAD_THEME=light` / `dark` / `mono`, `NO_COLOR=1` | ✅ all four honoured on both backgrounds. Forcing `dark` on white leaves `member4` (white) invisible, which is what a forced theme should do ([img](img/terminal-theme-forced-dark-on-white.png)). Mono and NO_COLOR on white are readable once the terminal's bold colour is right ([mono on white](img/terminal-theme-mono-on-white.png), [NO_COLOR on black](img/terminal-no-color-on-black.png)) | ⚪ | ⚪ |
| Option as Alt: Alt+Up / Alt+Down (history), Alt+Enter (newline), Alt+] | ⚪ no real Option key events (locked). Terminal.app does not treat Option as Meta by default, so this likely needs "Use Option as Meta key" in the profile: **unverified** | ⚪ | ✅ for the bytes `ESC[1;3A` / `ESC[1;3B` / `ESC CR` / `ESC ]`: history 2/2 → 1/2 → 2/2, Alt+Enter adds a line, Alt+] then `abc` typed fast gives `abc` (no loss) |
| Cmd+V multi-line paste (bracketed paste) | ⚪ no real Cmd+V. The app turns bracketed paste on (`ESC[?2004h`, pty harness) | ⚪ | ✅ a 3-line bracketed paste (`paste-buffer -p -r`) kept its 3 lines and showed `pasted 3 lines` |
| Shift+Enter | ⚪ real key not sent. Terminal.app does not answer the kitty query `CSI ? u` (probe below), so it cannot enable the kitty path and Shift+Enter is, I expect, a plain Return = submit | ⚪ (the one place kitty could be checked) | ✅ with tmux `extended-keys off`, Shift+Enter is a plain `CR` and **submits** (draft kept, "Add @all or a member name"). Matches the in-app text "newline in the composer (Kitty)" |
| Ctrl+J newline | ⚪ | ⚪ | ✅ `hello`⏎`world` shown as 2 lines (`line 2/2`) |
| Ctrl+P palette | ⚪ (via `do script` the trailing Return fired a palette item, so I did not count it) | ⚪ | ✅ ([img](img/tmux-palette.png)) |
| F1 help | ✅ as the bytes `ESC O P` (xterm F1): help opens and F1 closes it ([img](img/terminal-f1-help.png)) | ⚪ | ✅ |
| Do the F-keys need Fn? | ⚪ physical key, not testable. On a Mac keyboard F1–F12 need Fn unless "Use F1, F2, etc. keys as standard function keys" is on; `?` is the in-app alternative | ⚪ | ⚪ |
| `?` | ⚪ | ⚪ | ✅ in the composer it types `?` (help is `F1`, or `?` from the transcript) |
| Esc | ⚪ cannot send a bare Esc via `do script` | ⚪ | ✅ closes the palette (help was closed with F1) |
| Ctrl+C | ✅ exit code 0 in 0.1 s with every mode restored (pty harness, below); then `-r` ([resume](img/terminal-resume.png)) | ⚪ | ✅ session ended, shell prompt and cursor back ([img](img/tmux-after-quit.png)) |
| Ctrl+Z then `fg` | ⚪ | ⚪ | ✅ Ctrl+Z shows `Suspend is unavailable · use Ctrl+C to quit`; the TUI keeps running, so there is no `fg` to do. By design |
| Ctrl+L | ⚪ | ⚪ | ✅ repaints, no garbage |
| Mouse wheel scroll | ⚪ no real wheel | ⚪ | ✅ SGR wheel bytes (`ESC[<64;…M` / `<65`) scroll the transcript up and back |
| Mouse click to focus / click a reply | ⚪ | ⚪ | ✅ SGR click on a reply selected it (`[ ] member1 · … Space Select · Enter Actions`, footer switches to `TRANSCRIPT`) |
| Native mouse text selection, with and without Option | ⚪ The app turns on mouse modes 1000, 1002, 1003, 1006 and 1015 (any-event tracking), so a plain drag goes to the app, not the terminal. Whether Option-drag selects in Terminal.app was not tested | ⚪ | ⚪ |
| Clipboard: copy a reply, then `pbpaste` | ❌ **defect 2**. Terminal.app ignores OSC 52: a raw OSC 52 write left the clipboard hash unchanged | ⚪ (Ghostty does support OSC 52 write; unverified) | ❌ same: `Ctrl+Y` on a selected reply showed `Copy requested; delivery not confirmed. Use /export if blocked.` and the clipboard did not change ([img](img/tmux-copy-notice.png)) |
| Full debate to the outcome bar | ✅ `@member0 @member1 $debate Compare designs @judge` → verdict box, `debate · Complete · Winner: @member0` ([img](img/terminal-debate-outcome.png)) | ⚪ | ✅ a `$survey` run ended `survey · Complete · Claim map: 1 consensus · 0 contested` |
| `/save` and its file | ✅ `Saved Debate result (87 lines) → …/compare-designs-1.md`, read back: heading, result, scores table ([img](img/terminal-save-notice.png)) | ⚪ | ⚪ |
| `/export room` | ✅ the Export prompt offers `squad-export.md` ([img](img/terminal-export-prompt.png)); Enter wrote a 129-line transcript. Note the command was `/export room` and the file is the whole transcript | ⚪ | ⚪ |
| Quit restores the terminal | ✅ on Ctrl+C and SIGINT: `?1049l`, `?25h`, `?2004l` and all five mouse modes off. ❌ **defect 1** on SIGTERM and SIGHUP | ⚪ | ✅ after Ctrl+C |
| `-r` resume | ✅ `Resumed session … · 11 messages`, outcome bar restored | ⚪ | ⚪ |
| Failure scenario `rate-429` | ✅ clear card per member: `PROVIDER_ERROR (HTTP 429)` plus a next step ([img](img/terminal-rate-429.png)) | ⚪ | ⚪ |
| Scenario `slow` | ✅ six replies completed, no flicker seen in two captures | ⚪ | ⚪ |
| Late reply to the background-colour query | ✅ replies from Terminal.app arrived in time (theme was right every time). ❌ **defect 3** for a reply split by more than 250 ms | ⚪ | ✅ whole replies at +50 ms, +1 s, and an ST-terminated one: composer clean |

### Terminal.app capability probe (`probe.py` run in my window)

| Query sent | Terminal.app reply |
|---|---|
| OSC 11 `ESC]11;?` | `rgb:ffff/ffff/ffff` on the white tab. Correct, and fast enough for the 100 ms start-up window |
| DA1 `ESC[c` | `ESC[?1;2c` |
| Kitty keyboard `ESC[?u` | none (not supported) |
| XTVERSION `ESC[>q` | none |
| DECRQM 2026 (synchronized output), 2004, 1006, 1049 | none for any of them |
| OSC 52 clipboard query `ESC]52;c;?` | none |

### What the app emits (pty harness)

Start: `?1049h ?2004h ?25l ?1000h ?1002h ?1003h ?1015h ?1006h`, then the `ESC]11;?` query, then the frame. Exit by Ctrl+C or SIGINT: `?2026l ?1006l ?1015l ?1003l ?1002l ?1000l ?2004l ?25h ?1049l`. Exit by SIGTERM or SIGHUP: **nothing** is emitted.

## Ranked defects

### 1. SIGTERM (and SIGHUP) leave the terminal in the TUI state · medium
Not Mac-specific, but this is the first place it was observed.
**Repro:** in Terminal.app start `./run.sh 8765 data-x` (or any `squad`), then from another shell `pkill -TERM squad`. **Result:** the last frame stays on screen with the shell prompt written into it ([img](img/terminal-after-sigterm.png)); the alternate screen, bracketed paste and mouse modes 1000/1002/1003/1006/1015 are never turned off, so moving the mouse in the shell afterwards prints escape junk until `reset`. Pty harness: Ctrl+C and SIGINT emit the full restore sequence; SIGTERM and SIGHUP emit nothing and the process dies from the signal (`raw_status 15` and `1`).
**Why it matters:** `kill`, `pkill`, a supervisor, `tmux kill-pane` and logout all send these. The restore code exists (`terminal.rs`); it is only wired to the Ctrl+C path.

### 2. Copy does not work in Terminal.app · medium (default macOS terminal)
**Repro:** open a reply (click it or F6, ↑/↓, Space), press Ctrl+Y, then `pbpaste`. **Result:** the app says `Copy requested; delivery not confirmed. Use /export if blocked.`, and the clipboard is untouched, because Terminal.app drops OSC 52 (checked on its own with `printf '\033]52;c;…\007'`: the clipboard hash did not move). The message is honest, so nothing misleads, but a user on the stock Mac terminal has no working copy, and mouse reporting being on means a plain drag does not select either (Option-drag was not tested). Suggest a README line, and consider a `pbcopy` fallback when `TERM_PROGRAM=Apple_Terminal`.

### 3. A background-colour reply split by more than 250 ms leaks into the composer · low
**Repro (tmux 3.9, headless):** start squad, then `send-keys -l $'\e]11;rgb:ffff/ff'`, wait 0.6 s, `send-keys -l $'ff/ffff\a'`. **Result:** the composer shows `ff/ffff`. Whole replies at +50 ms, +1 s and an ST-terminated reply were swallowed correctly, and every real Terminal.app reply was fine. This only bites on a slow link (ssh over a bad connection) where a reply straddles the 250 ms hold. The code comment says a reply whose prefix matched is dropped, but the bytes that arrive after the hold expires are not.

### 4. `/save` is `0600`, `/export` is `0644` · low (incidental)
The shareable `/save` file was `-rw-------` and the full-transcript `/export` file was `-rw-r--r--`. The more sensitive file has the looser mode. Not Mac-specific.

### 5. Draft header still says `history 2/2 · Down newer · Esc restore draft` after the draft was cleared and replaced · low, cosmetic
**Repro (tmux):** submit two messages, Alt+Up, Ctrl+A, Backspace, then paste three lines. The title keeps the history label next to `pasted 3 lines`. Not Mac-specific.

### 6. Light theme on a mid-grey background has weak quiet text · low
On Silver Aerogel (a translucent `#929292`-ish profile) the app picks the light theme, but muted text (`idle W0 L0`, `member4`, the placeholder) is grey on grey and hard to read in my capture. The profile is translucent, so the real contrast depends on what is behind the window; treat this as an observation, not a measured failure. A white background is fine ([img](img/terminal-theme-auto-white.png)).

## Not defects, but worth a line in the docs
- Terminal.app has no kitty keyboard protocol, so Shift+Enter submits there (inferred; see matrix). `Ctrl+J` and `Alt+Enter` are the newline keys that work everywhere; the help text already says so for Shift+Enter ("Kitty").
- The F-keys need Fn on a Mac keyboard by default. `?` and the palette (Ctrl+P) are the alternatives.
- Alt chords need "Use Option as Meta key" in Terminal.app (unverified here).

## Still to do on an unlocked Mac
1. **Ghostty, everything**, especially Shift+Enter (kitty), Option+Up/Down, Cmd+V, OSC 52 copy, and the theme probe.
2. Real key and mouse events in Terminal.app: Option as Alt with and without "Use Option as Meta key", Cmd+V, wheel, click, Option-drag selection, Fn-row keys, a bare Esc.
3. Light-background and too-small checks inside tmux.

## Housekeeping
Everything lived in `~/squad-qa-r4/` on the Mac and was deleted afterwards. The old `/opt/homebrew/bin/squad` 0.2.1 was never run. No profile or default of Terminal.app or Ghostty was changed (tab-only colour overrides on my own window), no `.env`, keychain or history file was read, my copy tests never changed the clipboard (hash identical before and after each one; the text was never displayed). At the very end the clipboard hash had changed, which was not me: nothing of mine touched it after the last check, so I assume something else on the Mac wrote to it (for example Universal Clipboard), and I left it alone, and the windows I opened (Terminal.app opens an extra default window when it launches, which I also closed) were closed at the end.
