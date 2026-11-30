# Squad UX round 5 — visual polish and consistency

Reviewed v0.6.0 candidate `a71341157e03e607f5e414b2144ac48af3bfea3a` on dev2, 2026-11-30 UTC. Report and evidence only; no product changes. [Environment and build](round-5-evidence/look/environment.txt), [exact command/key log](round-5-evidence/look/keys.log).

## Scores

**Visual polish: 7/10.** New users get a compact, actionable [empty state](round-5-evidence/look/q-dark80--empty.png); daily users get clear reply ownership, stable [140×42 alignment](round-5-evidence/look/q-dark140--replies.png), and genuinely usable [long-answer paging at 80×24](round-5-evidence/look/long-fixed80--long-pageup.png). An eight needs stronger ANSI-16 label contrast and a better screen-reader reading order: findings 1–2 affect identifying and navigating content, despite the strong ordinary layout.

**Consistency: 8/10.** Help and the command palette use recognizable boxed lists across the [light compact view](round-5-evidence/look/q-light80--help.png) and [dark wide view](round-5-evidence/look/q-dark140--palette.png); Models and Diagnostics both accept `q` and return to the same scrolled transcript ([Models return](round-5-evidence/look/long-fixed80--models-q.txt), [Diagnostics return](round-5-evidence/look/long-fixed80--diagnostics-q.txt)). Nine needs consistent action names, capitalization and closing instructions: findings 3–4 are small individually but remain visible every day, and native special-key parity is only partially qualified.

## Findings, most serious first

### 1. Screen-reader navigation exposes a two-column picture as one text stream

**Severity: confuses; accessibility barrier. No unrecoverable wall demonstrated.** Started Orca in a private D-Bus session, attached GNOME Terminal to the offline room, and opened the palette and help. AT-SPI exposes one `terminal` text object rather than separate roster, transcript, composer, menu choices or selected option; its row order interleaves roster status with answer text. The captured screen starts with a room UUID and budget before the useful content, and background room text remains in the help screen's text stream.

Expected an efficient way to identify the active region, navigate answers independently of the roster, and read the selected overlay action. A blind user can access terminal text, but must interpret the screen geometry; a low-vision user relying on speech gets less structure than the visible borders suggest. This is an observed terminal accessibility limitation, not a claim that terminal applications must expose browser-style widgets, nor proof that a blind user cannot complete a task.

Evidence: [palette accessibility tree and text](round-5-evidence/look/orca-palette-atspi.txt), [help accessibility tree and text](round-5-evidence/look/orca-help-atspi.txt), [actual GNOME Terminal help screenshot](round-5-evidence/look/dark140--orca-help.png), [Orca initialization/events/speech log](round-5-evidence/look/orca-debug.txt). Speech initialized and emitted output; intelligibility and task completion were not assessed by a listener.

### 2. ANSI-16 blue member labels are noticeably weaker than surrounding text

**Severity: confuses for low vision; otherwise cosmetic. No wall.** Ran a twelve-member room with `TERM=xterm`, no COLORTERM, dark terminal background, then asked everyone a question. The ANSI-16 member7 label/header uses a saturated blue which is harder to read than the neutral body and other member names; bold is not enough to equalize perceived readability at 11 pt.

Expected every member name to remain comfortably readable with the stock terminal palette, with color adding identity rather than reducing legibility. In this xterm screenshot a full-color blue pixel `(92,92,255)` against `(16,20,24)` measures **3.90:1**; this is a local pixel measurement, not a whole-theme certification or a claim about every user's configurable ANSI palette.

Evidence: [ANSI-16 screenshot](round-5-evidence/look/q-16140--replies.png), [captured indexed color assignments](round-5-evidence/look/q-16140--replies.ansi), [pixel measurements](round-5-evidence/look/contrast.txt). Compare the clearer [truecolor dark labels](round-5-evidence/look/q-dark140--replies.png) and [light labels](round-5-evidence/look/q-light140--replies.png).

### 3. Palette uses duplicate and mismatched names for the same destinations

**Severity: cosmetic. No wall.** Opened Ctrl+P and compared its first page with the destinations. It lists `Help` and `help` as separate entries for F1 and `?`, and calls F12 `Debug` while the destination heading says `Diagnostics`.

Expected one consistent name per destination, with alternate bindings grouped together. The duplicated help entries waste scarce compact-list space, and Debug/Diagnostics makes a user briefly decide whether these are different tools.

Evidence: [palette text](round-5-evidence/look/q-dark80--palette.txt), [palette screenshot](round-5-evidence/look/q-dark80--palette.png), [Diagnostics destination](round-5-evidence/look/long-fixed80--diagnostics.png).

### 4. Overlay closing instructions do not teach their shared behavior consistently

**Severity: cosmetic. No wall.** Opened F8 Models, F12 Diagnostics and F1 Help, then closed them. Models advertises `F8 Close`, Diagnostics `Esc Close`, and Help `Esc / ? / F1 close`; Models and Diagnostics also accept `q`, but do not show it. Capitalization differs too.

Expected consistent wording and a shared advertised Escape route, supplemented by each overlay's toggle binding. The actual `q` close behavior is consistent for Models and Diagnostics; the problem is the visible contract, not a demonstrated trap or lost draft.

Evidence: [Models](round-5-evidence/look/long-fixed80--models.txt), [Diagnostics](round-5-evidence/look/long-fixed80--diagnostics.txt), [Help](round-5-evidence/look/q-dark80--help.txt), [Models after q](round-5-evidence/look/long-fixed80--models-q.txt), [Diagnostics after q](round-5-evidence/look/long-fixed80--diagnostics-q.txt).

## Coverage and comparison

The `q-` captures are the controlled matrix: dark, light, mono and ANSI-16, each at **80×24, 100×30 and 140×42**, each with empty room, help, palette and twelve-member replies. Every capture has PNG, plain text, ANSI text and a `-size.txt` recording the actual pane dimensions. For example: [dark 80](round-5-evidence/look/q-dark80--replies.png), [light 100](round-5-evidence/look/q-light100--replies.png), [mono 140](round-5-evidence/look/q-mono140--replies.png), [16-color 80](round-5-evidence/look/q-1680--replies.png). The initial captures without `q-` were exploratory and are not the matrix evidence.

Hierarchy, spacing and borders generally hold: labels stay with answers; member names and “complete” remain meaningful without color; hidden roster members have an explicit count. Mono uses reverse video for the focused input label, and the enlarged **18 pt, 80×24** light terminal keeps the input, hidden-member count and footer visible ([mono](round-5-evidence/look/q-mono80--replies.png), [enlarged font](round-5-evidence/look/large-font--replies.png), [font/window metadata](round-5-evidence/look/large-font-window.json)). Increasing font size while preserving the cell count requires a larger pixel window; this does not prove that an already-small laptop window will fit the same content.

Long 2.9 KB fixture replies retain lists, indentation and quote hierarchy when paged at 80 columns; a long identifier wraps across four composer lines, and the roster yields space rather than covering input ([paged reply](round-5-evidence/look/long-fixed80--long-pageup.png), [Unicode/long draft](round-5-evidence/look/long-fixed80--unicode-draft.png), [draft text](round-5-evidence/look/long-fixed80--unicode-draft.txt)). The draft's recipient summary truncates at the right edge, but the typed `@all` remains visible. Survey's compact completion bar puts the result and save/export actions above the input ([completed Survey](round-5-evidence/look/survey80--report.png)). These are sampled states, not all eighteen modes.

Compared in actual 100×30 xterm windows with [lazygit's help](round-5-evidence/look/ref-lazygit-final--menu.png), [Helix's Space menu](round-5-evidence/look/ref-helix-final--menu.png), and [btop](round-5-evidence/look/ref-btop--main.png). Squad's fixed footer, local help and restrained borders belong in that family; lazygit's explicit key/action columns and Helix's grouped menu make the duplicate Squad palette names stand out. Btop presents substantially more simultaneous data but groups it into labeled panels; Squad appropriately leaves more space around prose. The [k9s capture](round-5-evidence/look/ref-k9s--main.png) reached the startup banner only, so no equivalent live-cluster comparison is claimed.

## What could not be assessed

- **Complete native key parity.** The final real-window `xdotool windowactivate … key Ctrl+P` did open [the palette](round-5-evidence/look/native--palette.png); the same injected F1 did not visibly open help ([capture](round-5-evidence/look/native--f1.png), [successful injector return](round-5-evidence/look/native-f1-injection.txt)). That injection discrepancy remains unresolved. Controlled matrix actions used logged tmux `send-keys` into the real app while attached to real xterm windows. These establish rendered states and application routing, not physical-key parity across terminals.
- **Wide-character/complex-emoji appearance.** CJK and Hangul remain in [the pane text](round-5-evidence/look/long-fixed80--unicode-draft.txt), but this font/terminal combination shows missing-glyph boxes; the complex woman-technologist sequence is not represented faithfully in the rendered capture. The [literal UTF-8 paste is logged](round-5-evidence/look/keys.log). This does not establish whether the complex cluster loss belongs to the app, tmux or terminal, and no product corruption claim is made.
- **Crosscheck's populated grid.** F5 displayed its prerequisite notice after the attempted room submission failed; [the actual error](round-5-evidence/look/crosscheck80--result.txt) and [grid notice](round-5-evidence/look/crosscheck80--grid.txt) are retained. `grid-*` captures are unavailable-grid notices, not populated grids.
- **Orca listening quality, independent blind-user completion, physical display perception, native macOS/Windows, every contest overlay, animation smoothness and sustained performance.** The retained evidence is X11 screenshots, terminal cells and Orca/AT-SPI logs on this host, not those qualifications ([environment](round-5-evidence/look/environment.txt), [Orca log](round-5-evidence/look/orca-debug.txt)).

## Tools needed

Installed the initially missing `btop` and `python3-pyatspi` with `sudo -n apt-get install -y btop python3-pyatspi`; dependencies included `libatk-adaptor`. Orca, speech-dispatcher, xterm, GNOME Terminal, xdotool and ImageMagick were already present ([tool/setup record](round-5-evidence/look/environment.txt)).

For a better next pass: install `fonts-noto-cjk` and `fonts-noto-color-emoji`, use a terminal with verified fallback/shaping, and repeat the same UTF-8 draft directly and through tmux. Provide a listener with the GNOME Terminal/Orca session and audio output for an actual blind-user task study; provide a disposable Kubernetes context for k9s, and a native keyboard session to resolve F1 injection. These are specific remaining capabilities, not reasons to block the report.

## Outside my part

Crosscheck submission displayed “Storage operation failed” with the draft preserved; lifecycle/storage review should investigate ([80×24 evidence](round-5-evidence/look/crosscheck80--result.txt)).

## Verification and cleanup

One four-job debug build after a memory check; no full suite, release build, paid provider, `.env` read or product edit. Review windows, private fixture rooms and provider processes were closed; `cargo clean` removed this worktree's build output. Evidence links and matrix dimensions were checked before committing to `docs/ux-round-5-look`.
