# Claude Code 2.1.346 qualification fixtures

Linux inherited-plan-token mode is admitted. Stored-login copy and macOS remain
unadmitted. The native binary pin and original sanitized captures are retained;
the sole executable admission record is `src/cli_seats/admission/claude-2.1.346.json`.
Tests read that production record. Linux inherited-token dispatch requires the
r6 doctor gate: a successful, unique “none configured for this organization”
diagnostic before dispatch. Binary confirmation alone uses tokenless --version.
Sanitized native evidence lives on dev3 under
`/data/cache/cli-seats/evidence-p4/r6/` and `r7/`; historical D7 captures are
under `r3/`. No credential files are retained.
See `docs/benchmarks/cli-seats-p4/README.md` for all six D7 proofs and resources.

`help.txt`, `auth-help.txt`, `pin.json`, `logged-out.txt`, `plan-status.json`
and `*-init.json` are sanitized native facts. `benign-stream.jsonl` retains the
actual single-turn terminal count, partial text deltas and repeated terminal
answer, so the parser test checks that only deltas contribute text. API usage
list-price fields are estimates, not paid OpenRouter charges.

The previous r2 exclusion of all advertised agents was too strict. The pinned
built-in types (`claude`, `Explore`, `general-purpose`, `Plan`) are inert without
the absent Agent/Task tool. Admission requires every other execution inventory
empty, no custom agent, no tool-use block and one turn. Native r2 and r3 hostile
prompts meet that rule; r3 additionally proves config isolation with positive
controls, real Squad cancellation/write confinement and native Linux system
refusal. Native stored-login refresh and macOS qualification are not claimed.

Never `--bare`. Tokens come from aigate selection into a private seat environment,
never arguments, settings, credential files or retained logs. No real Claude
login or Keychain entry was changed.

`full-stream.jsonl` is a single sanitized native invocation; its provenance is
recorded in `full-stream-source.md`. r4 adds remote-policy key-only
evidence, post-fetch Safety checks and stricter admission; see docs/cli-seats.md.

`isolated-system-stream.jsonl` replays a complete native isolated thinking stream
with the observed benign pre-init UI invalidation event. Its source note explicitly
records the composition and native hashes. Regression coverage admits only the
observed inert system fields and refuses both hook subtypes and unseen names.
