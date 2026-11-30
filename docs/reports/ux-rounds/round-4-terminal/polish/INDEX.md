# Visual polish: before and after, screen by screen

Every image is a real window capture (`import -window`) of the real `squad` binary running against the offline fixture on DISPLAY=:1. `before/` is the v0.5.0 binary, `after/` is this branch, same script (`tools/polish.sh`), same fixture, same sizes. Where a row says a screen was not touched, the pair is still included so a regression would show.

Colours: kitty runs truecolor (COLORTERM=truecolor, set by kitty), xterm runs `TERM=xterm` so the app picks its 16-colour mapping. Dark/light is the terminal's own background (`-bg black` / `-bg white`); the app chose its theme itself from the terminal's OSC 11 reply (SQUAD_THEME unset).

## kitty, truecolor, dark, 80x24

| Screen | What changed | Before | After |
|---|---|---|---|
| **01-first-run** First run, empty room | Start here is a rounded, quiet-bordered panel as tall as its content (it used to be a square black box filling the transcript); its labels are quiet. | ![before](before/kitty-dark-80x24--01-first-run.png) | ![after](after/kitty-dark-80x24--01-first-run.png) |
| **03-thinking** Six members thinking, 1.8 s after Enter | Roster status and the composer placeholder are a real grey on light (faint attribute removed); nothing else moved. | ![before](before/kitty-dark-80x24--03-thinking.png) | ![after](after/kitty-dark-80x24--03-thinking.png) |
| **03b-answers-arriving** Answers arriving | As above. | ![before](before/kitty-dark-80x24--03b-answers-arriving.png) | ![after](after/kitty-dark-80x24--03b-answers-arriving.png) |
| **04-idle-after-replies** Idle room with six replies | As above; the roster's second line is readable on a white terminal. | ![before](before/kitty-dark-80x24--04-idle-after-replies.png) | ![after](after/kitty-dark-80x24--04-idle-after-replies.png) |
| **04b-transcript-focused** Transcript focused (palette, Focus) | Heavy bar down the gutter beside the transcript marks the focused pane; the composer label goes quiet. Before: only the label changed. | ![before](before/kitty-dark-80x24--04b-transcript-focused.png) | ![after](after/kitty-dark-80x24--04b-transcript-focused.png) |
| **05-models** Models panel (Model details) | Rounded quiet frame, padded title, quiet help line. | ![before](before/kitty-dark-80x24--05-models.png) | ![after](after/kitty-dark-80x24--05-models.png) |
| **06-debug** Debug panel (Diagnostics) | Same frame; quiet legend line. Before: bare text with no frame. | ![before](before/kitty-dark-80x24--06-debug.png) | ![after](after/kitty-dark-80x24--06-debug.png) |
| **07-preflight-confirm** Preflight confirm | Same frame; headline in bold accent; keys on their own accent line; the repeated Y/N status line underneath is gone. | ![before](before/kitty-dark-80x24--07-preflight-confirm.png) | ![after](after/kitty-dark-80x24--07-preflight-confirm.png) |
| **08-debate-mid-round** Debate mid-round | Quiet text on light; the rest is owned by the transcript worker. | ![before](before/kitty-dark-80x24--08-debate-mid-round.png) | ![after](after/kitty-dark-80x24--08-debate-mid-round.png) |
| **09-debate-finished** Debate finished (verdict card) | Frame in the quiet rule colour, the winner's line the one bold line, section labels in the accent at normal weight, score row at normal weight. | ![before](before/kitty-dark-80x24--09-debate-finished.png) | ![after](after/kitty-dark-80x24--09-debate-finished.png) |
| **10-contest-finished** Finished contest with the outcome bar | Quiet text on light. The outcome bar keeps its existing one-bold-row design (pinned by a test). | ![before](before/kitty-dark-80x24--10-contest-finished.png) | ![after](after/kitty-dark-80x24--10-contest-finished.png) |
| **11-too-small** Too small (50x14 or 450x252 px) | Bold verdict line, plain instruction, quiet way out; the quiet line used to skip the light-theme pass and fade to 1.6:1. | ![before](before/kitty-dark-80x24--11-too-small.png) | ![after](after/kitty-dark-80x24--11-too-small.png) |
| **12-failure-card** Failure card (HTTP 500) | Not touched: the failure cards belong to the transcript worker. Quiet text on light is the only change. | ![before](before/kitty-dark-80x24--12-failure-card.png) | ![after](after/kitty-dark-80x24--12-failure-card.png) |

## kitty, truecolor, light, 80x24

| Screen | What changed | Before | After |
|---|---|---|---|
| **01-first-run** First run, empty room | Start here is a rounded, quiet-bordered panel as tall as its content (it used to be a square black box filling the transcript); its labels are quiet. | ![before](before/kitty-light-80x24--01-first-run.png) | ![after](after/kitty-light-80x24--01-first-run.png) |
| **03-thinking** Six members thinking, 1.8 s after Enter | Roster status and the composer placeholder are a real grey on light (faint attribute removed); nothing else moved. | ![before](before/kitty-light-80x24--03-thinking.png) | ![after](after/kitty-light-80x24--03-thinking.png) |
| **03b-answers-arriving** Answers arriving | As above. | ![before](before/kitty-light-80x24--03b-answers-arriving.png) | ![after](after/kitty-light-80x24--03b-answers-arriving.png) |
| **04-idle-after-replies** Idle room with six replies | As above; the roster's second line is readable on a white terminal. | ![before](before/kitty-light-80x24--04-idle-after-replies.png) | ![after](after/kitty-light-80x24--04-idle-after-replies.png) |
| **04b-transcript-focused** Transcript focused (palette, Focus) | Heavy bar down the gutter beside the transcript marks the focused pane; the composer label goes quiet. Before: only the label changed. | ![before](before/kitty-light-80x24--04b-transcript-focused.png) | ![after](after/kitty-light-80x24--04b-transcript-focused.png) |
| **05-models** Models panel (Model details) | Rounded quiet frame, padded title, quiet help line. | ![before](before/kitty-light-80x24--05-models.png) | ![after](after/kitty-light-80x24--05-models.png) |
| **06-debug** Debug panel (Diagnostics) | Same frame; quiet legend line. Before: bare text with no frame. | ![before](before/kitty-light-80x24--06-debug.png) | ![after](after/kitty-light-80x24--06-debug.png) |
| **07-preflight-confirm** Preflight confirm | Same frame; headline in bold accent; keys on their own accent line; the repeated Y/N status line underneath is gone. | ![before](before/kitty-light-80x24--07-preflight-confirm.png) | ![after](after/kitty-light-80x24--07-preflight-confirm.png) |
| **08-debate-mid-round** Debate mid-round | Quiet text on light; the rest is owned by the transcript worker. | ![before](before/kitty-light-80x24--08-debate-mid-round.png) | ![after](after/kitty-light-80x24--08-debate-mid-round.png) |
| **09-debate-finished** Debate finished (verdict card) | Frame in the quiet rule colour, the winner's line the one bold line, section labels in the accent at normal weight, score row at normal weight. | ![before](before/kitty-light-80x24--09-debate-finished.png) | ![after](after/kitty-light-80x24--09-debate-finished.png) |
| **10-contest-finished** Finished contest with the outcome bar | Quiet text on light. The outcome bar keeps its existing one-bold-row design (pinned by a test). | ![before](before/kitty-light-80x24--10-contest-finished.png) | ![after](after/kitty-light-80x24--10-contest-finished.png) |
| **11-too-small** Too small (50x14 or 450x252 px) | Bold verdict line, plain instruction, quiet way out; the quiet line used to skip the light-theme pass and fade to 1.6:1. | ![before](before/kitty-light-80x24--11-too-small.png) | ![after](after/kitty-light-80x24--11-too-small.png) |
| **12-failure-card** Failure card (HTTP 500) | Not touched: the failure cards belong to the transcript worker. Quiet text on light is the only change. | ![before](before/kitty-light-80x24--12-failure-card.png) | ![after](after/kitty-light-80x24--12-failure-card.png) |

## kitty, truecolor, dark, 140x42

| Screen | What changed | Before | After |
|---|---|---|---|
| **01-first-run** First run, empty room | Start here is a rounded, quiet-bordered panel as tall as its content (it used to be a square black box filling the transcript); its labels are quiet. | ![before](before/kitty-dark-140x42--01-first-run.png) | ![after](after/kitty-dark-140x42--01-first-run.png) |
| **03-thinking** Six members thinking, 1.8 s after Enter | Roster status and the composer placeholder are a real grey on light (faint attribute removed); nothing else moved. | ![before](before/kitty-dark-140x42--03-thinking.png) | ![after](after/kitty-dark-140x42--03-thinking.png) |
| **03b-answers-arriving** Answers arriving | As above. | ![before](before/kitty-dark-140x42--03b-answers-arriving.png) | ![after](after/kitty-dark-140x42--03b-answers-arriving.png) |
| **04-idle-after-replies** Idle room with six replies | As above; the roster's second line is readable on a white terminal. | ![before](before/kitty-dark-140x42--04-idle-after-replies.png) | ![after](after/kitty-dark-140x42--04-idle-after-replies.png) |
| **04b-transcript-focused** Transcript focused (palette, Focus) | Heavy bar down the gutter beside the transcript marks the focused pane; the composer label goes quiet. Before: only the label changed. | ![before](before/kitty-dark-140x42--04b-transcript-focused.png) | ![after](after/kitty-dark-140x42--04b-transcript-focused.png) |
| **05-models** Models panel (Model details) | Rounded quiet frame, padded title, quiet help line. | ![before](before/kitty-dark-140x42--05-models.png) | ![after](after/kitty-dark-140x42--05-models.png) |
| **06-debug** Debug panel (Diagnostics) | Same frame; quiet legend line. Before: bare text with no frame. | ![before](before/kitty-dark-140x42--06-debug.png) | ![after](after/kitty-dark-140x42--06-debug.png) |
| **07-preflight-confirm** Preflight confirm | Same frame; headline in bold accent; keys on their own accent line; the repeated Y/N status line underneath is gone. | ![before](before/kitty-dark-140x42--07-preflight-confirm.png) | ![after](after/kitty-dark-140x42--07-preflight-confirm.png) |
| **08-debate-mid-round** Debate mid-round | Quiet text on light; the rest is owned by the transcript worker. | ![before](before/kitty-dark-140x42--08-debate-mid-round.png) | ![after](after/kitty-dark-140x42--08-debate-mid-round.png) |
| **09-debate-finished** Debate finished (verdict card) | Frame in the quiet rule colour, the winner's line the one bold line, section labels in the accent at normal weight, score row at normal weight. | ![before](before/kitty-dark-140x42--09-debate-finished.png) | ![after](after/kitty-dark-140x42--09-debate-finished.png) |
| **10-contest-finished** Finished contest with the outcome bar | Quiet text on light. The outcome bar keeps its existing one-bold-row design (pinned by a test). | ![before](before/kitty-dark-140x42--10-contest-finished.png) | ![after](after/kitty-dark-140x42--10-contest-finished.png) |
| **11-too-small** Too small (50x14 or 450x252 px) | Bold verdict line, plain instruction, quiet way out; the quiet line used to skip the light-theme pass and fade to 1.6:1. | ![before](before/kitty-dark-140x42--11-too-small.png) | ![after](after/kitty-dark-140x42--11-too-small.png) |
| **12-failure-card** Failure card (HTTP 500) | Not touched: the failure cards belong to the transcript worker. Quiet text on light is the only change. | ![before](before/kitty-dark-140x42--12-failure-card.png) | ![after](after/kitty-dark-140x42--12-failure-card.png) |

## kitty, truecolor, light, 140x42

| Screen | What changed | Before | After |
|---|---|---|---|
| **01-first-run** First run, empty room | Start here is a rounded, quiet-bordered panel as tall as its content (it used to be a square black box filling the transcript); its labels are quiet. | ![before](before/kitty-light-140x42--01-first-run.png) | ![after](after/kitty-light-140x42--01-first-run.png) |
| **03-thinking** Six members thinking, 1.8 s after Enter | Roster status and the composer placeholder are a real grey on light (faint attribute removed); nothing else moved. | ![before](before/kitty-light-140x42--03-thinking.png) | ![after](after/kitty-light-140x42--03-thinking.png) |
| **03b-answers-arriving** Answers arriving | As above. | ![before](before/kitty-light-140x42--03b-answers-arriving.png) | ![after](after/kitty-light-140x42--03b-answers-arriving.png) |
| **04-idle-after-replies** Idle room with six replies | As above; the roster's second line is readable on a white terminal. | ![before](before/kitty-light-140x42--04-idle-after-replies.png) | ![after](after/kitty-light-140x42--04-idle-after-replies.png) |
| **04b-transcript-focused** Transcript focused (palette, Focus) | Heavy bar down the gutter beside the transcript marks the focused pane; the composer label goes quiet. Before: only the label changed. | ![before](before/kitty-light-140x42--04b-transcript-focused.png) | ![after](after/kitty-light-140x42--04b-transcript-focused.png) |
| **05-models** Models panel (Model details) | Rounded quiet frame, padded title, quiet help line. | ![before](before/kitty-light-140x42--05-models.png) | ![after](after/kitty-light-140x42--05-models.png) |
| **06-debug** Debug panel (Diagnostics) | Same frame; quiet legend line. Before: bare text with no frame. | ![before](before/kitty-light-140x42--06-debug.png) | ![after](after/kitty-light-140x42--06-debug.png) |
| **07-preflight-confirm** Preflight confirm | Same frame; headline in bold accent; keys on their own accent line; the repeated Y/N status line underneath is gone. | ![before](before/kitty-light-140x42--07-preflight-confirm.png) | ![after](after/kitty-light-140x42--07-preflight-confirm.png) |
| **08-debate-mid-round** Debate mid-round | Quiet text on light; the rest is owned by the transcript worker. | ![before](before/kitty-light-140x42--08-debate-mid-round.png) | ![after](after/kitty-light-140x42--08-debate-mid-round.png) |
| **09-debate-finished** Debate finished (verdict card) | Frame in the quiet rule colour, the winner's line the one bold line, section labels in the accent at normal weight, score row at normal weight. | ![before](before/kitty-light-140x42--09-debate-finished.png) | ![after](after/kitty-light-140x42--09-debate-finished.png) |
| **10-contest-finished** Finished contest with the outcome bar | Quiet text on light. The outcome bar keeps its existing one-bold-row design (pinned by a test). | ![before](before/kitty-light-140x42--10-contest-finished.png) | ![after](after/kitty-light-140x42--10-contest-finished.png) |
| **11-too-small** Too small (50x14 or 450x252 px) | Bold verdict line, plain instruction, quiet way out; the quiet line used to skip the light-theme pass and fade to 1.6:1. | ![before](before/kitty-light-140x42--11-too-small.png) | ![after](after/kitty-light-140x42--11-too-small.png) |
| **12-failure-card** Failure card (HTTP 500) | Not touched: the failure cards belong to the transcript worker. Quiet text on light is the only change. | ![before](before/kitty-light-140x42--12-failure-card.png) | ![after](after/kitty-light-140x42--12-failure-card.png) |

## xterm (TERM=xterm, 16 colours), dark, 80x24

| Screen | What changed | Before | After |
|---|---|---|---|
| **01-first-run** First run, empty room | Start here is a rounded, quiet-bordered panel as tall as its content (it used to be a square black box filling the transcript); its labels are quiet. | [before](before/xterm16-dark-80x24--01-first-run.png) | [after](after/xterm16-dark-80x24--01-first-run.png) |
| **03-thinking** Six members thinking, 1.8 s after Enter | Roster status and the composer placeholder are a real grey on light (faint attribute removed); nothing else moved. | [before](before/xterm16-dark-80x24--03-thinking.png) | [after](after/xterm16-dark-80x24--03-thinking.png) |
| **03b-answers-arriving** Answers arriving | As above. | [before](before/xterm16-dark-80x24--03b-answers-arriving.png) | [after](after/xterm16-dark-80x24--03b-answers-arriving.png) |
| **04-idle-after-replies** Idle room with six replies | As above; the roster's second line is readable on a white terminal. | [before](before/xterm16-dark-80x24--04-idle-after-replies.png) | [after](after/xterm16-dark-80x24--04-idle-after-replies.png) |
| **04b-transcript-focused** Transcript focused (palette, Focus) | Heavy bar down the gutter beside the transcript marks the focused pane; the composer label goes quiet. Before: only the label changed. | [before](before/xterm16-dark-80x24--04b-transcript-focused.png) | [after](after/xterm16-dark-80x24--04b-transcript-focused.png) |
| **05-models** Models panel (Model details) | Rounded quiet frame, padded title, quiet help line. | [before](before/xterm16-dark-80x24--05-models.png) | [after](after/xterm16-dark-80x24--05-models.png) |
| **06-debug** Debug panel (Diagnostics) | Same frame; quiet legend line. Before: bare text with no frame. | [before](before/xterm16-dark-80x24--06-debug.png) | [after](after/xterm16-dark-80x24--06-debug.png) |
| **07-preflight-confirm** Preflight confirm | Same frame; headline in bold accent; keys on their own accent line; the repeated Y/N status line underneath is gone. | [before](before/xterm16-dark-80x24--07-preflight-confirm.png) | [after](after/xterm16-dark-80x24--07-preflight-confirm.png) |
| **08-debate-mid-round** Debate mid-round | Quiet text on light; the rest is owned by the transcript worker. | [before](before/xterm16-dark-80x24--08-debate-mid-round.png) | [after](after/xterm16-dark-80x24--08-debate-mid-round.png) |
| **09-debate-finished** Debate finished (verdict card) | Frame in the quiet rule colour, the winner's line the one bold line, section labels in the accent at normal weight, score row at normal weight. | [before](before/xterm16-dark-80x24--09-debate-finished.png) | [after](after/xterm16-dark-80x24--09-debate-finished.png) |
| **10-contest-finished** Finished contest with the outcome bar | Quiet text on light. The outcome bar keeps its existing one-bold-row design (pinned by a test). | [before](before/xterm16-dark-80x24--10-contest-finished.png) | [after](after/xterm16-dark-80x24--10-contest-finished.png) |
| **11-too-small** Too small (50x14 or 450x252 px) | Bold verdict line, plain instruction, quiet way out; the quiet line used to skip the light-theme pass and fade to 1.6:1. | [before](before/xterm16-dark-80x24--11-too-small.png) | [after](after/xterm16-dark-80x24--11-too-small.png) |
| **12-failure-card** Failure card (HTTP 500) | Not touched: the failure cards belong to the transcript worker. Quiet text on light is the only change. | [before](before/xterm16-dark-80x24--12-failure-card.png) | [after](after/xterm16-dark-80x24--12-failure-card.png) |

## xterm (TERM=xterm, 16 colours), light, 80x24

| Screen | What changed | Before | After |
|---|---|---|---|
| **01-first-run** First run, empty room | Start here is a rounded, quiet-bordered panel as tall as its content (it used to be a square black box filling the transcript); its labels are quiet. | [before](before/xterm16-light-80x24--01-first-run.png) | [after](after/xterm16-light-80x24--01-first-run.png) |
| **03-thinking** Six members thinking, 1.8 s after Enter | Roster status and the composer placeholder are a real grey on light (faint attribute removed); nothing else moved. | [before](before/xterm16-light-80x24--03-thinking.png) | [after](after/xterm16-light-80x24--03-thinking.png) |
| **03b-answers-arriving** Answers arriving | As above. | [before](before/xterm16-light-80x24--03b-answers-arriving.png) | [after](after/xterm16-light-80x24--03b-answers-arriving.png) |
| **04-idle-after-replies** Idle room with six replies | As above; the roster's second line is readable on a white terminal. | [before](before/xterm16-light-80x24--04-idle-after-replies.png) | [after](after/xterm16-light-80x24--04-idle-after-replies.png) |
| **04b-transcript-focused** Transcript focused (palette, Focus) | Heavy bar down the gutter beside the transcript marks the focused pane; the composer label goes quiet. Before: only the label changed. | [before](before/xterm16-light-80x24--04b-transcript-focused.png) | [after](after/xterm16-light-80x24--04b-transcript-focused.png) |
| **05-models** Models panel (Model details) | Rounded quiet frame, padded title, quiet help line. | [before](before/xterm16-light-80x24--05-models.png) | [after](after/xterm16-light-80x24--05-models.png) |
| **06-debug** Debug panel (Diagnostics) | Same frame; quiet legend line. Before: bare text with no frame. | [before](before/xterm16-light-80x24--06-debug.png) | [after](after/xterm16-light-80x24--06-debug.png) |
| **07-preflight-confirm** Preflight confirm | Same frame; headline in bold accent; keys on their own accent line; the repeated Y/N status line underneath is gone. | [before](before/xterm16-light-80x24--07-preflight-confirm.png) | [after](after/xterm16-light-80x24--07-preflight-confirm.png) |
| **08-debate-mid-round** Debate mid-round | Quiet text on light; the rest is owned by the transcript worker. | [before](before/xterm16-light-80x24--08-debate-mid-round.png) | [after](after/xterm16-light-80x24--08-debate-mid-round.png) |
| **09-debate-finished** Debate finished (verdict card) | Frame in the quiet rule colour, the winner's line the one bold line, section labels in the accent at normal weight, score row at normal weight. | [before](before/xterm16-light-80x24--09-debate-finished.png) | [after](after/xterm16-light-80x24--09-debate-finished.png) |
| **10-contest-finished** Finished contest with the outcome bar | Quiet text on light. The outcome bar keeps its existing one-bold-row design (pinned by a test). | [before](before/xterm16-light-80x24--10-contest-finished.png) | [after](after/xterm16-light-80x24--10-contest-finished.png) |
| **11-too-small** Too small (50x14 or 450x252 px) | Bold verdict line, plain instruction, quiet way out; the quiet line used to skip the light-theme pass and fade to 1.6:1. | [before](before/xterm16-light-80x24--11-too-small.png) | [after](after/xterm16-light-80x24--11-too-small.png) |
| **12-failure-card** Failure card (HTTP 500) | Not touched: the failure cards belong to the transcript worker. Quiet text on light is the only change. | [before](before/xterm16-light-80x24--12-failure-card.png) | [after](after/xterm16-light-80x24--12-failure-card.png) |

## kitty, NO_COLOR=1 (mono), 80x24

| Screen | What changed | Before | After |
|---|---|---|---|
| **01-first-run** First run, empty room | Start here is a rounded, quiet-bordered panel as tall as its content (it used to be a square black box filling the transcript); its labels are quiet. | ![before](before/kitty-mono-80x24--01-first-run.png) | ![after](after/kitty-mono-80x24--01-first-run.png) |
| **03-thinking** Six members thinking, 1.8 s after Enter | Roster status and the composer placeholder are a real grey on light (faint attribute removed); nothing else moved. | ![before](before/kitty-mono-80x24--03-thinking.png) | ![after](after/kitty-mono-80x24--03-thinking.png) |
| **03b-answers-arriving** Answers arriving | As above. | ![before](before/kitty-mono-80x24--03b-answers-arriving.png) | ![after](after/kitty-mono-80x24--03b-answers-arriving.png) |
| **04-idle-after-replies** Idle room with six replies | As above; the roster's second line is readable on a white terminal. | ![before](before/kitty-mono-80x24--04-idle-after-replies.png) | ![after](after/kitty-mono-80x24--04-idle-after-replies.png) |
| **04b-transcript-focused** Transcript focused (palette, Focus) | Heavy bar down the gutter beside the transcript marks the focused pane; the composer label goes quiet. Before: only the label changed. | ![before](before/kitty-mono-80x24--04b-transcript-focused.png) | ![after](after/kitty-mono-80x24--04b-transcript-focused.png) |
| **05-models** Models panel (Model details) | Rounded quiet frame, padded title, quiet help line. | ![before](before/kitty-mono-80x24--05-models.png) | ![after](after/kitty-mono-80x24--05-models.png) |
| **06-debug** Debug panel (Diagnostics) | Same frame; quiet legend line. Before: bare text with no frame. | ![before](before/kitty-mono-80x24--06-debug.png) | ![after](after/kitty-mono-80x24--06-debug.png) |
| **07-preflight-confirm** Preflight confirm | Same frame; headline in bold accent; keys on their own accent line; the repeated Y/N status line underneath is gone. | ![before](before/kitty-mono-80x24--07-preflight-confirm.png) | ![after](after/kitty-mono-80x24--07-preflight-confirm.png) |
| **08-debate-mid-round** Debate mid-round | Quiet text on light; the rest is owned by the transcript worker. | ![before](before/kitty-mono-80x24--08-debate-mid-round.png) | ![after](after/kitty-mono-80x24--08-debate-mid-round.png) |
| **09-debate-finished** Debate finished (verdict card) | Frame in the quiet rule colour, the winner's line the one bold line, section labels in the accent at normal weight, score row at normal weight. | ![before](before/kitty-mono-80x24--09-debate-finished.png) | ![after](after/kitty-mono-80x24--09-debate-finished.png) |
| **10-contest-finished** Finished contest with the outcome bar | Quiet text on light. The outcome bar keeps its existing one-bold-row design (pinned by a test). | ![before](before/kitty-mono-80x24--10-contest-finished.png) | ![after](after/kitty-mono-80x24--10-contest-finished.png) |
| **11-too-small** Too small (50x14 or 450x252 px) | Bold verdict line, plain instruction, quiet way out; the quiet line used to skip the light-theme pass and fade to 1.6:1. | ![before](before/kitty-mono-80x24--11-too-small.png) | ![after](after/kitty-mono-80x24--11-too-small.png) |
| **12-failure-card** Failure card (HTTP 500) | Not touched: the failure cards belong to the transcript worker. Quiet text on light is the only change. | ![before](before/kitty-mono-80x24--12-failure-card.png) | ![after](after/kitty-mono-80x24--12-failure-card.png) |
