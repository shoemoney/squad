You are one of four independent reviewers of Squad, a terminal app (Rust, Ratatui) in which up to twelve AI models share one room and can be asked questions together or set against each other in contest modes (debate, tournament, survey, debug and more). It is heading for a public 0.9 beta whose bar is: it feels like the best terminal apps people already use, the help inside the app answers the question you have, and a user never reaches a point where they are stuck.

You are reviewing the candidate for v0.6.0: branch `integration/v0.6.0`, which your worktree is checked out from. This is review round 5 of 7. Round 4's report is at `docs/reports/ux-rounds/round-4.md` on branch `origin/docs/ux-round-4`; read it only for its method and format, then put its scores out of your mind and judge what is in front of you.

## Your part

**Onboarding and power use.** First, be a newcomer: start from the README's one-line install section and an empty home directory (set HOME to a fresh directory; use the fixture for the provider) and try to get to a finished debate, a finished tournament, and a saved report, using only what the app and its first screen tell you. Record every moment you hesitated, guessed or were wrong, and the number of keystrokes each journey took. Also run `squad doctor`, `squad --help` and every subcommand's help as that newcomer would. Second, be a daily user with a 500-message room and a dozen saved sessions: history, search, paging, quoting, multiline editing, paste, the command palette, themes, resume, export, the MCP server (`squad mcp`, see `docs/mcp.md`) driven from a script. What is slow, what takes too many keys, what is missing that every serious terminal app has?

The other three reviewers cover the other areas. If you trip over something outside your part, note it in one line under "outside my part" and move on.

## How to review

Use the real app as a user would. Reading code or tests is not a review; code is only for confirming the cause of something you saw.

- Build once, small: `CARGO_BUILD_JOBS=4 cargo build -p squad-cli --bin squad --example mock_openrouter` (about a minute; check `free -g` first, other work is running on this box). No full test suite, no release build, no product edits.
- Drive it with the offline fixture, which fakes the provider so nothing costs money: `scripts/offline-room.sh --scenario <happy|slow|auth-401|rate-429|server-500|malformed|partial-stream|catalog-down|accounting-timeout|one-member-offline|human-steps|fail-once> [--tmux WxH]`, documented in `docs/offline-fixture.md`. Use a private tmux server (`tmux -L <your-name>`), because the shared one sets NO_COLOR=1. Review at 80x24 and 140x42 at least.
- For anything about how it looks or how real keys behave, use a real terminal window: this box has an X11 desktop on `DISPLAY=:1` with kitty, xterm and GNOME Terminal, plus xdotool, ImageMagick, Orca, `perf` and `pidstat`. Other agents share that desktop: open your own window, address it by window id, never rely on which window has focus, and close only what you opened.
- Never make a real provider call, never read or print `.env`.
- Save evidence as you go (pane captures as text, screenshots as PNG, and a log of the exact keys you sent) under `docs/reports/ux-rounds/round-5-evidence/journey/`, and link every claim in your report to a piece of evidence. A claim without evidence does not count.

## What to write

`docs/reports/ux-rounds/round-5-journey.md`, committed and pushed on branch `docs/ux-round-5-journey` (never main):

1. An integer score out of 10 for each category in your part, with two or three sentences each on why it is that number and not one higher. Score what a new user and a daily user would actually experience. If there is nothing material left to fix in a category, say so; do not invent findings to fill space, and do not hold back a point without a finding you can point to.
2. Findings, most serious first. For each: what you did, what happened, what you expected, the evidence link, and how bad it is (blocks the user / confuses / cosmetic). Mark anything that is a wall: a state the user cannot get out of or cannot understand without outside help.
3. What you could not assess and why.
4. Tools: what you were missing that would have made this review better (software, access, hardware, data). Be specific enough that someone can install it.

Commit messages are conventional with emojis and carry no AI attribution of any kind; the report must not mention who or what wrote it. Delete your build output (`cargo clean`) when done.
