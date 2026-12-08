#!/usr/bin/env python3
"""Write polish/INDEX.md from the before/ and after/ screenshot folders."""
import os

root = os.path.join(os.path.dirname(__file__), "..", "polish")
SCREENS = [
    ("01-first-run", "First run, empty room", "Start here is a rounded, quiet-bordered panel as tall as its content (it used to be a square black box filling the transcript); its labels are quiet."),
    ("03-thinking", "Six members thinking, 1.8 s after Enter", "Roster status and the composer placeholder are a real grey on light (faint attribute removed); nothing else moved."),
    ("03b-answers-arriving", "Answers arriving", "As above."),
    ("04-idle-after-replies", "Idle room with six replies", "As above; the roster's second line is readable on a white terminal."),
    ("04b-transcript-focused", "Transcript focused (palette, Focus)", "Heavy bar down the gutter beside the transcript marks the focused pane; the composer label goes quiet. Before: only the label changed."),
    ("05-models", "Models panel (Model details)", "Rounded quiet frame, padded title, quiet help line."),
    ("06-debug", "Debug panel (Diagnostics)", "Same frame; quiet legend line. Before: bare text with no frame."),
    ("07-preflight-confirm", "Preflight confirm", "Same frame; headline in bold accent; keys on their own accent line; the repeated Y/N status line underneath is gone."),
    ("08-debate-mid-round", "Debate mid-round", "Quiet text on light; the rest is owned by the transcript worker."),
    ("09-debate-finished", "Debate finished (verdict card)", "Frame in the quiet rule colour, the winner's line the one bold line, section labels in the accent at normal weight, score row at normal weight."),
    ("10-contest-finished", "Finished contest with the outcome bar", "Quiet text on light. The outcome bar keeps its existing one-bold-row design (pinned by a test)."),
    ("11-too-small", "Too small (50x14 or 450x252 px)", "Bold verdict line, plain instruction, quiet way out; the quiet line used to skip the light-theme pass and fade to 1.6:1."),
    ("12-failure-card", "Failure card (HTTP 500)", "Not touched: the failure cards belong to the transcript worker. Quiet text on light is the only change."),
]
CONFIGS = [
    ("kitty-dark-80x24", "kitty, truecolor, dark, 80x24", True),
    ("kitty-light-80x24", "kitty, truecolor, light, 80x24", True),
    ("kitty-dark-140x42", "kitty, truecolor, dark, 140x42", True),
    ("kitty-light-140x42", "kitty, truecolor, light, 140x42", True),
    ("xterm16-dark-80x24", "xterm (TERM=xterm, 16 colours), dark, 80x24", False),
    ("xterm16-light-80x24", "xterm (TERM=xterm, 16 colours), light, 80x24", False),
    ("kitty-mono-80x24", "kitty, NO_COLOR=1 (mono), 80x24", True),
]
out = ["# Visual polish: before and after, screen by screen", "",
       "Every image is a real window capture (`import -window`) of the real `squad` binary running against the offline fixture on DISPLAY=:1. "
       "`before/` is the v0.5.0 binary, `after/` is this branch, same script (`tools/polish.sh`), same fixture, same sizes. "
       "Where a row says a screen was not touched, the pair is still included so a regression would show.", "",
       "Colours: kitty runs truecolor (COLORTERM=truecolor, set by kitty), xterm runs `TERM=xterm` so the app picks its 16-colour mapping. "
       "Dark/light is the terminal's own background (`-bg black` / `-bg white`); the app chose its theme itself from the terminal's OSC 11 reply (SQUAD_THEME unset).", ""]
for tag, title, embed in CONFIGS:
    out += [f"## {title}", ""]
    out += ["| Screen | What changed | Before | After |", "|---|---|---|---|"]
    for key, name, change in SCREENS:
        b, a = f"before/{tag}--{key}.png", f"after/{tag}--{key}.png"
        have = os.path.exists(os.path.join(root, b)) and os.path.exists(os.path.join(root, a))
        if not have:
            continue
        cells = (f"![before]({b})", f"![after]({a})") if embed else (f"[before]({b})", f"[after]({a})")
        out.append(f"| **{key}** {name} | {change} | {cells[0]} | {cells[1]} |")
    out.append("")
open(os.path.join(root, "INDEX.md"), "w").write("\n".join(out))
print("wrote", os.path.join(root, "INDEX.md"))
