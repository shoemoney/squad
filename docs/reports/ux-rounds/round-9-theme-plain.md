# Round 9: theme portability and plain entry

Dark and Light now use the same contrast-aware palette mapping as the 16 editor themes. Every public Theme style sets both foreground and background. Truecolor black/white endpoints use RGB values, including reader headings, so Terminal's default and bold colors do not supply their color. The final frame pass resolves cached Markdown, syntax and widget styles onto the active palette. Layout, Markdown structure and saved result writers are unchanged.

Mono and NO_COLOR deliberately inherit both terminal colors together. That is the only default-color allowance: the user's monochrome terminal pair is preserved, with weight, slant and textual markers conveying state. It cannot receive a numerical contrast guarantee without knowing the user's terminal colors. Selected rows retain `>` in guided and expert menus across all 19 themes and NO_COLOR; both menu styles use the shared contrast-checked selection pair. Reverse remains the pre-composition row-selection signal, with an explicit inverse pair, and final composition emits the selected pair.

The new semantic-style guard covers all 19 themes at truecolor, indexed-256, ANSI-16 and NO_COLOR. It checks every semantic foreground/background pair, all 12 member slots and the user author. Body and secondary text require 4.5:1; bold labels and borders require at least 3:1. Ordinary semantic text is held to 4.5:1 even where bold would allow 3:1. Every colored style must have two non-default channels; Mono must have exactly the inherited pair. Existing emitted-palette repair already keeps the editor themes above their thresholds, including after quantization. The original themes now share that repair.

Plain startup now begins “Plain mode has no interactive menus yet.” Explicit `--plain`, `SQUAD_PLAIN=1` and TERM=dumb return the same guidance before opening configuration, storage or a provider. It gives separate, copyable one-line commands for asking a question, running the chain to a PRD, listing modes and help. Each line is shorter than 80 columns. `squad modes` is an offline parser-inventory listing, available before setup, with normal quiet/JSON support. A missing TTY remains a separate diagnostic.

A line-based guided flow was not added. The existing headless plan runner authorizes its chain at invocation and handles budget limits automatically; the guided TUI exposes individual admission, repair and recovery decisions through its App state machine. A command-launch chooser would not reproduce that guided flow. Preserving those decisions requires a plain interaction adapter for that state machine, beyond a minimal startup wrapper. The limitation is stated before the command examples.

## Before and after evidence

Built and exercised natively on reek (Apple Silicon macOS), one Cargo build at a time, with `CARGO_BUILD_JOBS=8` and the dedicated `$HOME/squad-targets/r9-theme` directory. The review-state binary used only the kit's local synthetic provider, private HOME/data, `env -i` and `--env-file /dev/null`. No real provider requests or user configuration were used.

Native screenshot preflight returned false for Screen Recording. The bounded Terminal Automation attempt and its UUID-owned-window cleanup both timed out after 15 seconds. Therefore these are the permitted review-kit **ANSI/text captures**, not screenshots or raster substitutes. Native Terminal profile colors, bold rasterization and window cleanup could not be verified. Dark/light capture directories identify the requested profile/environment; `terminal.json` explicitly records `profile_verified: false`. No service or unowned Terminal window was stopped.

The captured 80×24 matrix contains Dark, Light and Mono under requested dark/light profiles, plus explicit plain and TERM=dumb entry. The fallback does not apply a native profile. Start, F1 help, result decisions and the saved-file reader are retained. Both before/after runs reached those structural review-state IDs and passed terminal restoration checks. Captures show the existing reader structure, including its remaining HTML appendix; this patch only repairs styling.

- Light reader: [before](round-9-theme-plain-evidence/before/light-on-dark/009-reader.txt), [before ANSI](round-9-theme-plain-evidence/before/light-on-dark/009-reader.ansi), [after](round-9-theme-plain-evidence/after/light-on-dark/009-reader.txt), [after ANSI](round-9-theme-plain-evidence/after/light-on-dark/009-reader.ansi).
- Light start: [before](round-9-theme-plain-evidence/before/light-on-dark/001-start.ansi), [after](round-9-theme-plain-evidence/after/light-on-dark/001-start.ansi). Help: [before](round-9-theme-plain-evidence/before/light-on-dark/002-help.ansi), [after](round-9-theme-plain-evidence/after/light-on-dark/002-help.ansi).
- Mono selection: [before](round-9-theme-plain-evidence/before/mono-on-dark/007-decision.txt), [after](round-9-theme-plain-evidence/after/mono-on-dark/007-decision.txt).
- Explicit plain: [before](round-9-theme-plain-evidence/before/plain/001-output.txt), [after](round-9-theme-plain-evidence/after/plain/001-output.txt). TERM=dumb: [before](round-9-theme-plain-evidence/before/dumb/001-output.txt), [after](round-9-theme-plain-evidence/after/dumb/001-output.txt).
- [Binary/source manifest](round-9-theme-plain-evidence/manifest.json) and [ANSI audit](round-9-theme-plain-evidence/ansi-audit.json).

The ANSI audit covers 48 frames. Every colored after frame has zero inherited foreground/background channels on alphanumeric text, and every explicit text pair meets 4.5:1. In the Light start/help/reader captures, inherited text-cell counts fall from 344/654/577 to zero. Bold reader headings change from default/default to explicit `#000000` on `#ffffff`. This verifies the emitted pair, not native font rendering. ANSI-16 still uses the terminal's configured 16-color slots; its numerical contrast audit uses the standard ANSI table. Truecolor and indexed-256 palettes avoid those profile-owned slots.

Reproduce the focused captures with:

```sh
uv run --with pyte==0.8.2 --with pillow python \
  scripts/review-kit/r9-theme-plain.py /path/to/squad /new/output
```

The synthetic provider must be beside the binary at `examples/mock_openrouter`. The script uses `mac_capture.py` to retain native PNGs when permission is available, otherwise records the ANSI/text fallback. Plain captures hold their owned shell after exit so tmux's dead-pane notice does not hide the first line.

## Validation

The focused style checks pass, including the original setup selection-bar test. Existing presentation assertions retain their intent with stronger explicit-pair checks: eliminated Debug rows use the semantic quiet RGB swatch while live rows do not; colored Dark text uses RGB pairs with at least 4.5:1 contrast and no terminal faint; the tiny-screen default paints the selected pair across its entire row while retaining its marker, centering and bold assertions. Mono retains its faint and paired-inheritance assertions. Snapshot diffs were read before regeneration; Mono/NO_COLOR rendered snapshots are unchanged.

Merged the moving `origin/integration/v0.9.0-rc1` at `32708bc09c08b7e795672f448b638e2a476ed84e` before the final gate. The final gate source is `cfc73c89b2514fb666fa3053d4a1e085c9aa1253`, including integration's executor retry/cancellation repair. Earlier retry/accounting failures on the older base pass after that merge.

**Final workspace gate: passed, exit 0.** [Gate summary](round-9-theme-plain-evidence/workspace-gate.json), [complete log](round-9-theme-plain-evidence/workspace-gate.log), and [focused style checks](round-9-theme-plain-evidence/focused-style-checks.log). `CARGO_BUILD_JOBS=8` and `RUST_TEST_THREADS=4` bound simultaneous builds/fixtures. No test cases or deadlines were relaxed. The exact invocation is:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c \
  'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The final capture binary was built with `--features review-state` at `92debe6a` (only verification/reporting changes after the gate source). `file` confirms Mach-O arm64. The dedicated Cargo target directory and temporary binary copies were removed after verification; see [cleanup](round-9-theme-plain-evidence/cleanup.json). Native profile verification remains unverified for the permission reasons above.
