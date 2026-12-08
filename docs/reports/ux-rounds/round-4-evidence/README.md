# Round 4 capture index

The authoritative interpretation and linked captures are in [the report](../round-4.md).
`actions.jsonl` contains timestamped exact literal input, named tmux keys, paste
payloads (the giant payload has an exact generator), resize events and capture names.
`drive.py` contains helpers used interactively; the action log is the actual execution
transcript, not a claim that the helper file alone replays the entire review.

All rooms use private tmux server `r4`, status off. The launcher was routed through
a temporary executable named tmux containing `exec /usr/bin/tmux -L r4 "$@"`.
Review binaries were built once before launch. Ordinary launches unset NO_COLOR,
COLORTERM and SQUAD_THEME; theme captures explicitly set presentation variables.
Confirmation used a temporary launcher copy with only a fixed repo path and the
synthetic confirmation threshold overridden to zero. This is recorded in the log.
`xterm-exact` bypassed tmux's TERM assignment with an explicit child `env` command;
`xterm-wire.ansi` is raw pipe-pane output, and `colour-check.json` summarizes it.

`.txt` files are capture-pane plain cells. `.ansi` files with the same stem carry
styled cells; these can be normalized by tmux and are not raw terminal recordings.
No terminal screenshot, perceptual contrast certification or animation claim is made.
`database-check.json` is read-only fixture database evidence; `process-sample.json`
is one RSS sample, not a soak series. `artifacts/` contains actual files written
by /save and /export in the fixture's isolated HOME before cleanup.

The log also retains exploratory/harness mistakes for auditability. Only screens
linked or explicitly named by the report support conclusions. In particular:

- Early `main` captures before the `*-valid`/`*-correct` reruns include help left
  open by combined Escape injection and two overlapping review drivers. They do
  not demonstrate failed product commands. The export ID failure was then
  reproduced independently with the correct form ownership.
- `/settings` was a reviewer typo; `/set` is the real command.
- Initial Up/Down retry captures selected the user. Only `eligible-*` captures
  with a failed-member footer show a real retry target.
- `palette-test--backspace-*`/`word-*` searched key labels, found no match, and did
  not execute deletion. `edit--deleted-*`/`history-*` used action-name lookup.
- The first giant paste entered an open palette (`edit--large-paste-refused` is
  an exploratory name, not a refusal). `input--oversize` is the valid composer
  refusal, 1,500,000 bytes against the 32,768-byte limit.
- Initial `ansi16` names do not establish wire depth; use `xterm-wire.ansi`.
- `main--coverage-grid` records F5 but does not demonstrate a separate grid.

No real configuration, API keys or live provider traffic is included. Fixture
values, costs, names and answer content are synthetic. Temporary paths in captures
are historical evidence; the durable copies are this directory's artifacts.
