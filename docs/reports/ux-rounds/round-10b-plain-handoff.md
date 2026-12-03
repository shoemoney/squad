# Round 10b plain-output ownership handoff

Status: blocked by the instruction not to edit a result writer.

Inspected `origin/docs/ux-round-10:docs/reports/ux-rounds/round-10.md`, F9 and the accessibility score (7/10). Started `fix/v0.9.0-r10b-plain` from current integration, `50f98d5ee`. No production or test files were changed.

Current integration already repairs the reviewed default-send event flood. `send.rs` dispatches ordinary human events through `Output::human_event_with_context`; usage records are suppressed and a dollar summary is printed. This was introduced after the reviewed build, including `a97defcfa` and subsequent human-presentation refinements. The new task's stricter contract still requires changes.

## Required writer changes

`crates/squad-cli/src/output.rs` is the CLI result writer: it owns stdout/stderr, serializes machine records, and renders human results. The instruction says: “If a file you need is squad-tui drawing code or a result writer, do not edit it; say what is needed.” It was left untouched.

Its owner needs to address these concrete paths:

- `Output::human_pending` prints `AWAITING_HUMAN`, contrary to the no-SCREAMING-code human contract. Replace this with a plain-language pause and actionable human instructions without identifiers.
- `Output::preflight` prints pretty-serialized settings JSON in human mode. Render only public, readable settings and dollar estimates.
- `Output::ack` exposes an internal cursor in human output. Keep the receipt data in JSON and give humans a short acknowledgement/progress message on stderr.
- `Output::event_with_round` still implements the raw human diagnostic event writer. `send.rs` explicitly selects it when `--verbose` is passed without `--json`. Under the requested contract, verbosity must not switch stdout to machine/internal records; route additional human progress to stderr instead.
- Human pending instructions use `squad_tui::widgets::human_step::lines`. Any required change to that TUI-owned helper needs its owner, or a separate approved CLI presentation interface.

The existing `human_usage_hides_records_but_json_and_verbose_retain_them` test in `crates/squad-cli/tests/send.rs` explicitly expects IDs, provider metadata and usage event fields in non-JSON verbose stdout. Preserve the JSON assertions and replace the verbose expectations with the new human contract; do not merely suppress or ignore the test.

## Remaining sweep and evidence

After writer ownership is resolved, exercise every headless command and every headless mode against loopback fixtures with separate stdout/stderr captures. Include default, explicit plain, TERM=dumb, NO_COLOR, piped and PTY invocations. Assert no application-generated JSON, UUIDs or screaming codes in human output, and full-stream parsing for JSON output. Keep user/model-authored literal text distinct from application-generated diagnostics when choosing fixtures.

Session listing and export also need explicit coverage: `sessions.rs` renders session identifiers, while export deliberately transports saved artifacts. A writer owner must reconcile their public human representations with the requested no-identifiers contract without silently changing the saved artifacts or JSON schemas.

Run the plain guidance's question, chain, modes and help examples through the final real binary, retain both streams, and paste those actual outputs into the owned example document. Existing historical example documents were not represented as fresh executions.

No runtime examples, provider calls or builds were run for this handoff. The full workspace gate was not run: implementation is blocked before the required writer changes. No test was weakened, no TUI drawing/result writer was edited, and no service was stopped. The branch contains this reviewable handoff only.
