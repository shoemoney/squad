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


Current native evidence is `/data/cache/cli-seats/evidence-p4/r8/` on dev3:
five-step production smoke and a 16-section, 5,435-word Opus combine (13 real
Claude invocations total, zero Muse turns and $0 OpenRouter). r9 contains offline
fixes and corrected metrics only; it makes no new native execution claim.
Accepted system subtypes are `init`, `status`, `thinking_tokens`, and
`ui_invalidate` only for `event: "ui.render"`, each with validated observed fields.
`hook_*`, unknown subtypes and unknown fields refuse. Init execution inventories
are checked independently. Policy limits allow known `restrictions`,
`compliance_taints` and `monitoring_notice` classes; `defaults` allows only absent
or false `remote_control_at_startup`. Unknown classes or defaults refuse.
Tokenless `--version` confirmation establishes the pin without admission or policy
fetching. Later probes/models require a successful non-interactive doctor
preflight with the unique no-managed-settings diagnostic; unknown results refuse.
A could-not-check outcome can mean a temporary failure or a Team/Enterprise
account with admin-managed settings. The first retry is recommended; after an
inconclusive retry for the same seat in this session, OpenRouter is recommended.
