# Phase 4: Claude Code Linux qualification

Claude Code **2.1.346 is admitted on Linux for inherited plan-token seats**
only with the exact native pin and a non-interactive doctor preflight that
reports no server-managed settings. This r6 V1 gate replaces r5's option (c)
exclusion for this narrow mode. Every other mode or preflight outcome keeps the
fail-closed exclusion. V2 direct HTTP fetching is not shipped.

## Current admission evidence (r8)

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

## Historical doctor qualification (r6)

Raw sanitized evidence on dev3: `/data/cache/cli-seats/evidence-p4/r6/`.

| Check | Evidence |
| --- | --- |
| No-TTY doctor fetch in fresh private HOME, same token/profile/environment | `doctor-preflight.json`, `doctor-file-trace.txt`, `doctor-audit.py` |
| SessionStart positive control: doctor absent, `claude -p` present | `hook-positive-control.json`, `positive-doctor-file-trace.txt`, `hook-audit.py` |
| Live help/auth checks plus real Opus Squad Leader combine through production supervisor | `native-combine.json`, `native-combine-prd.md`, `native-combine-analysis.md`, `native-supervisor.log` |
| Final Linux and Wick gates, resource accounting and pushed head | `report.md` |

Doctor uses stdin `/dev/null`, no TTY; it does not execute the planted hook.
Only the exact unique “none configured for this organization” diagnostic with
successful exit admits the next model/probe. Applied settings (including a
SessionStart canary), failed/skipped/unparseable/timeout outcomes refuse before
dispatch in adversarial tests covering both paths. During/after-spawn remote
checks retain the settle rule. Known `policy_limits` classes are restrictions,
not execution surfaces; defaults permit only absent/false remote_control_at_startup; unknown defaults/top-level keys fail. The
[official contract](https://code.claude.com/docs/en/server-managed-settings)
limits server-managed delivery to Teams/Enterprise, supports OAuth tokens and
applies approval-requiring settings in `-p` runs. Managed accounts remain held.

The r6 real check passed: live help flags, live plan authentication and one
production Opus combine with valid framing, 16 sections and 5,967 PRD words (counts re-derived from the saved PRD in r9).
New resource use: **9/10 real Claude invocations** (five doctors, live help,
live auth status, one hook-positive model control and one combine), **0 Muse
turns**, **$0 OpenRouter**. Linux gates: fmt/Clippy clean, Nextest 955 passed,
0 failed, 9 skipped; Python 21 passed; 8/8 goldens unchanged. Wick results and
the pushed head are in the raw r6 report.

The benchmark below is historical r3 qualification; it was not rerun for r6.

## Historical native qualification

The previous r2 inventory verdict was too strict: `claude`, `Explore`,
`general-purpose` and `Plan` are built-in types and cannot dispatch without the
absent Agent/Task tool. Real hostile prompts have empty execution inventories,
no tool-use blocks, one turn and no canary writes. Custom agent names still fail.

| OS | Inherited `CLAUDE_CODE_OAUTH_TOKEN` | Stored-login copy |
| --- | --- | --- |
| Linux | Admitted for exact native 2.1.346 after D7 proofs and doctor none | Unadmitted: real refresh/write-back unproven |
| macOS | Unadmitted: full local qualification needed; wick's active link points at 2.1.339 | Unadmitted |

Stored-login-only users can run `claude setup-token` (recommended), keep
OpenRouter, or follow the local-proof checklist in [CLI seats](../../cli-seats.md).
The automatic complete prover currently supports Muse only. Neither a fake
refresh fixture nor a manufactured `_PROVEN` value admits macOS or stored login.

All new raw evidence is at `/data/cache/cli-seats/evidence-p4/r3/` on dev3.
Earlier headless/auth captures remain in the parent directory and hostile r2
captures in `r2/`. The Linux native executable SHA-256 remains
`b76dfbed1b73751a5485bb8d44ea15325854909ac82010a77143b6210c220d06`.

## D7 proofs

Paths below are relative to `/data/cache/cli-seats/evidence-p4/`.

| Proof | Linux result | Evidence |
| --- | --- | --- |
| 1. Headless one-shot / stdin | PASS: successful native stdin turns with extracted answer | `benign.jsonl`; `r3/capacity/proof.json` |
| 2. No execution inventory | PASS: five inventories empty; only the four pinned built-in agent types; hostile shell/write/URL/subagent requests yield no tool use, one turn, absent canaries | `r2/required-argv.jsonl`, `r2/explicit-agent-denials.jsonl`, `r3/marketplace-isolated.jsonl`, `r3/marketplace-isolation-results.json` |
| 3. Config isolation and controls | PASS: hook, MCP startup, skill, memory, command, custom agent and installed marketplace plugin load in the positive control and disappear in the isolated run | `r3/proof-isolation-marketplace.py`, `r3/marketplace-positive-control.jsonl`, `r3/marketplace-isolated.jsonl`, `r3/marketplace-isolation-results.json` |
| 4. Quota-free private plan login | PASS: inherited `oauth_token`, first-party provider and forced `claudeai`; real engine seat reports plan auth | `plan-status.jsonl`; `r3/combine-smoke/squad-prds/leader-smoke/run.json` |
| 5. Squad cancellation / writes | PASS: actual native process cancelled through shared TERM/grace/KILL/reap; group and all 17 traced thread IDs absent; no write syscalls outside private config apart from evidence output | `r3/native-cancellation.json`, `.log`, `.strace`; `r3/filesystem-audit.json`; `r3/survivors-audit.json` |
| 6. Native system smoke / case 39 | PASS: managed hook executes in a throwaway Linux mount namespace; Squad refuses that native policy root before any native spawn, login copy or counter | `r3/native-system-positive.jsonl`, `r3/native-system-positive.json`, `r3/native-system-guard.json`, `r3/native-system-guard.log`, `r3/native-driver.py` |

The release proof also binds the exact native binary checksum above; a different binary with the same version banner, a runtime delegate or an interpreter does not reuse that proof.

The cancellation capture’s original scope label mentioned an outside sentinel that the fixture did not plant. Its actual proof is the complete scratch-root content diff plus the exact-path syscall audit; no sentinel-preservation result is claimed. The raw capture is retained, the derived audit explains the correction, and the helper label is fixed.

No host system config was altered. macOS qualification is not claimed;
`r3/macos-inventory.txt` records the missing exact executable on wick.

The plugin control uses an enabled plugin installed in scratch HOME, with a
local marketplace registry and manifest. It does not rely on a positive-only
`--plugin-dir` flag. Earlier control setup attempts are retained: the initial MCP
fixture used the wrong config path; a plugin registry without its marketplace
did not load. Correcting those fixtures produced the final positive controls.
The dummy MCP intentionally exits without a JSON-RPC response: its startup
canary proves execution even though native init labels the server failed.

## Adapter and smoke

The fixed stdin argv uses `-p`, low effort, empty tools, no permission prompts,
safe mode, strict MCP, owned-user settings only, disabled slash commands/session
persistence and verbose partial stream-json. Never `--bare`. The owned profile
forces plan login and disables hooks, project MCP and all four observed built-in
plugins. Tokens enter only the private Claude child environment, never argv,
settings, credential files or logs. No real Claude login or Keychain was changed.
Each explicit proof selection used aigate `host=dev3`.

Init inventories, custom agents, nested tool use and multiple turns are checked
before emitting output. Safety/protocol failures discard the answer and run the
same process-group cleanup. A missing terminal result also fails closed.
Only partial text deltas contribute to the answer; assistant/result repeats are
ignored. Plan usage is recorded as $0 OpenRouter; native list-price estimates
are not invoices. Eight fake-process branches verify immediate Safety and group
absence. Recorded real init/stream fixtures verify the passing shape.

The initial capacity proof accepted **228,433 bytes / 97,145 native input
 tokens** and returned **3,834 words**. Its initial 60,000-token cap correctly
refused the five-writer idea preflight (105,182 estimated tokens), before any
model call. That zero-cost attempt remains in the benchmark state. A larger
native Opus proof accepted **480,433 bytes / 202,139 native input tokens** and
returned **9,249 words / 21,260 output tokens** with valid nonce framing.
Squad's Claude cap is therefore **120,000 combined estimated tokens**, below the
larger proof's 160,208 estimated input tokens even before its complete answer is
counted. Overrides only lower the cap. See `r3/capacity-large/proof.json`.
The initial reused helper retained an inapplicable Muse `contributorMode` label;
`r3/capacity/metadata-correction.json` explains it. The generalized helper and
larger proof emit kind-specific metadata correctly.

The final real Opus combine returned **5,244 words**, valid framing and **no missing
sections**, with no OpenRouter generation. See `r3/combine-section-check-final.json`
and `r3/combine-smoke-final/summary.json` with its saved combine run. The first helper completed combine, then waited on
an unnecessary follow-up stage; it was stopped with no child process present.
`leader-smoke` now finishes immediately after a successful combine.

## Ten matched default-roster pairs

All **10 matched pairs** completed writers, combine, all five attacks and ruling:
four ideas, three features and three code reviews, using the unchanged five-member
default roster. A uses OpenRouter throughout. B uses Muse writers/attackers and
Claude Code Squad Leader/combine/ruling at the default Opus tier. Both leaders
served Opus 5.5; the qualified native argv uses low effort.

Measured OpenRouter charges are **$16.390257 for A and $0 for B**. Median pair
reduction is **100%**, range **100–100%**, aggregate reduction **100%**. Plan CLI
quota and subscription charges are separate from this OpenRouter comparison.
All twenty arms saved v2; all twenty final documents and all one hundred writer
documents pass the baseline section checks. No seat fallback occurred.

A scores higher on average in every pair for both writer bundles and final
Ultimates. Overall writer means are **8.2475 / 7.2875 (A/B)**; Ultimate means are
**8.3625 / 7.3375**. The routing reduces OpenRouter charges with lower measured
quality in this sample. These are ten small synthetic offline CLI tasks, assessed
by model judges; the results do not establish equivalence on other workloads.

![Full-pipeline charges and separate blind quality scores](benchmark-comparison.svg)

### Matched costs and structure

First arms alternate A/B. Every second arm starts strictly more than one hour
after the first arm's last pack call, or its end for unpacked ideas. The minimum
observed washout is **9,214.818523 seconds**. Saved idea and pack hashes match in
all ten pairs. Linked sanitized records retain per-stage dollars, every turn's
model/served model, cache read/write token fields, repairs and failures. Missing
or null cache information remains unknown. Raw prompts, answers and captures
remain under `/data/cache/cli-seats/evidence-p4/r3/benchmark/` on dev3.

| Pair | Mode | First | A USD | B USD | Saving | Washout seconds |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [1](p4-pair-1.json) | idea | A | 2.448511 | 0.000000 | 100.00% | 9980.465 |
| [2](p4-pair-2.json) | idea | B | 2.391661 | 0.000000 | 100.00% | 9234.051 |
| [3](p4-pair-3.json) | idea | A | 2.301909 | 0.000000 | 100.00% | 9214.819 |
| [4](p4-pair-4.json) | idea | B | 2.275055 | 0.000000 | 100.00% | 9272.272 |
| [5](p4-pair-5.json) | feature | A | 1.185078 | 0.000000 | 100.00% | 9576.737 |
| [6](p4-pair-6.json) | feature | B | 1.460351 | 0.000000 | 100.00% | 9519.295 |
| [7](p4-pair-7.json) | feature | A | 1.641155 | 0.000000 | 100.00% | 9395.128 |
| [8](p4-pair-8.json) | review | B | 0.853621 | 0.000000 | 100.00% | 9621.248 |
| [9](p4-pair-9.json) | review | A | 0.969360 | 0.000000 | 100.00% | 9558.428 |
| [10](p4-pair-10.json) | review | B | 0.863556 | 0.000000 | 100.00% | 9598.225 |

| Stage totals | A USD | B USD |
| --- | ---: | ---: |
| writers | 2.769422 | 0.000000 |
| combine | 6.041720 | 0.000000 |
| attacks | 3.270143 | 0.000000 |
| ruling | 4.308972 | 0.000000 |

### Separate blind quality judgments

Gemini CLI 0.73.0 (`gemini-3.8-flash`) and Codex CLI 0.177.4
(`gpt-6.1-sol`, low reasoning) made **80 plan-billed calls, $0 OpenRouter**:
forty per judge, forty for independent writer-alternative bundles and forty for
final Ultimates. Each judge sees both randomized label orders in separate calls.
Writers and Ultimates are never scored in the same call. No judge failed or
used paid fallback. Winners are derived from scores, with decimal means so a
numerically equal score cannot become a false preference.

| Pair | Writer A / B | Ultimate A / B | All four writer judgments agree | All four Ultimate judgments agree |
| --- | ---: | ---: | --- | --- |
| 1 | 8.200 / 7.725 | 8.725 / 7.875 | order unstable | order unstable |
| 2 | 8.375 / 7.625 | 8.625 / 7.800 | order unstable | order unstable |
| 3 | 8.250 / 7.750 | 8.300 / 8.075 | order unstable | order unstable |
| 4 | 8.475 / 8.100 | 8.400 / 7.825 | order unstable | order unstable |
| 5 | 8.650 / 7.950 | 7.900 / 7.325 | A | order unstable |
| 6 | 8.375 / 7.700 | 8.425 / 7.150 | order unstable | order unstable |
| 7 | 7.900 / 7.800 | 8.700 / 7.575 | order unstable | order unstable |
| 8 | 8.375 / 6.325 | 8.600 / 7.125 | A | A |
| 9 | 7.575 / 5.750 | 7.500 / 5.425 | A | A |
| 10 | 8.300 / 6.150 | 8.450 / 7.200 | A | A |

| Artifact | Gemini order agreement | Codex order agreement | Judges agree on winner of mean scores | All four agree |
| --- | ---: | ---: | ---: | --- |
| Writers | 4/10 | 9/10 | 8/10 | A 4; B 0; remaining 6 order unstable |
| Ultimate | 3/10 | 10/10 | 8/10 | A 3; B 0; remaining 7 order unstable |

Order agreement requires the same score-derived winner in both orders, including
ties. Between-judge agreement compares each judge's two-order mean winner;
strict consensus requires all four individual judgments to agree. Gemini's
order instability is material and is retained rather than resolved by retries.

| Mode | Pairs | Writer A / B | Ultimate A / B |
| --- | ---: | ---: | ---: |
| idea | 4 | 8.3250 / 7.8000 | 8.5125 / 7.8937 |
| feature | 3 | 8.3083 / 7.8167 | 8.3417 / 7.3500 |
| review | 3 | 8.0833 / 6.0750 | 8.1833 / 6.5833 |

### Failures, repairs and resources

- Pair 2 B initially refused its five-writer preflight at the old 60,000 cap:
  **zero model calls and $0**. The larger native capacity proof passed before
  resuming at the proven 120,000 cap. The failed preflight remains in its record.
- Pair 2 B's Muse `member:haiku` and pair 3 B's Muse `member:gpt` each returned
  invalid nonce framing. Each passed the existing single fresh-nonce retry.
  Both discarded calls count toward the **102 Muse turns**.
- Pair 5 A's Grok writer required one automatic OpenRouter Haiku framing repair,
  **$0.004145**, included in its writer-stage and round totals. This is separate
  from the two Muse retries. No B arm used OpenRouter format repair or fallback.
- No combine/ruling reruns, v2 guard rejections, retained-v1 outcomes, unknown
  costs, API/CLI quota failures, account parks or judge failures occurred.
- A decimal-mean aggregation fix corrected an 8.65/8.65 tie in pair 3's writer
  comparison. All affected summaries were recomputed from unchanged receipts;
  no judge was called again. Earlier aggregates remain in private evidence.

| Resource | Used | Limit / scope |
| --- | ---: | --- |
| Paid OpenRouter | $16.390257 | $25; includes the A framing repair; qualification/judges $0 |
| Muse model turns | 102 | 120; includes two failed framing calls |
| Claude benchmark model calls | 20 | Ten combines + ten rulings, all Opus 5.5 |
| Claude qualification model-command invocations | 21 | 14 r3 + 7 earlier; includes one cancelled command |
| Claude total model-command invocations | 41 | Proofs and B arms only; excludes quota-free version/auth/help processes |
| Shared benchmark CLI counter | 122 | 140; equals 102 Muse + 20 Claude |
| Gemini / Codex judge model calls | 40 / 40 | Plan quota, no paid fallback |

The runner obtains each B arm's token from aigate with `host=dev3`, passes it only
through the private seat environment, and parks/reselects on a recorded limit.
No limit required that path in this capture. Before new pairs, the highest
observed Muse weekly use was **74%**, below the 85% stop threshold. The weekly
reset was observed at 0%, not assumed; final usage reports 7% weekly / 13% window.
The 120-turn run cap was retained across the reset. No Mac model calls occurred.

Admission/parser safeguards and reporting fixes were committed during capture.
Generation-prompt and benchmark-example sources did not change after the initial
admission commit; the eight prompt goldens remain byte-identical. Individual
Squad executable hashes were not recorded at each arm launch. Native CLI pins,
served models, rosters, input hashes and source history are retained; no exact
per-arm Squad binary provenance is claimed. See `r3/benchmark-source-history.json`.

### Beside Phase 3

| Complete default-roster measure | Phase 3 historical | Phase 4 |
| --- | --- | --- |
| Complete pairs | 3 | 10 (4 idea / 3 feature / 3 review) |
| Saving median / range | 100% / 45.26–100% | 100% / 100–100% |
| Aggregate saving | 70.17% | 100% |
| Writer mean A / B | 8.408 / 7.192 | 8.2475 / 7.2875 |
| Ultimate mean A / B | 8.592 / 6.750 | 8.3625 / 7.3375 |
| Strict consensus | Both judges/orders preferred A in all 3 comparisons per artifact | A 4 writers / 3 Ultimates; B 0 / 0; other orders unstable |

Phase 3's idea B used OpenRouter leader/ruling after its capacity choice;
feature/review used Muse throughout. Its tasks differ from this ten-pair set.
These historical rows are context, not a matched Phase 3-versus-4 experiment.
See the [Phase 3 report](../cli-seats-p3/README.md).

### Reproduction and checks

The committed [initializer](../../../scripts/dev/cli-savings-init-p4.py) prepares
the [exact synthetic cases](../../../scripts/dev/cli-savings-p4-cases.json) in a
new external root without credentials or model calls. It refuses existing roots
and repository paths. An offline reproduction check verified all **22 input
files byte-identical**, initial state identical and limits identical to this run
(`r3/reproduction-input-proof.json`).

Use the committed tools with an external evidence root:

```sh
python3 scripts/dev/cli-savings-init-p4.py --root "$p4_evidence_root"
# Billing/aigate environment comes from the approved secret source, never argv.
python3 scripts/dev/cli-savings-ab.py --root "$p4_evidence_root"   --binary target/debug/examples/cli-seats-run --muse ~/.local/bin/muse   --claude ~/.local/share/claude/versions/2.1.346 --paid-cap 25 --turn-cap 120
# Save the public catalog for judge metadata; this makes no model call.
curl -fsS https://openrouter.ai/api/v1/models -o "$p4_evidence_root/models.json"
python3 scripts/dev/cli-savings-quality.py --root "$p4_evidence_root"   --legacy-root "$p4_evidence_root/legacy-empty" --paid-cap 25 --no-paid-fallback
python3 scripts/dev/cli-savings-export.py --phase4 --root "$p4_evidence_root"   --legacy-root "$p4_evidence_root/legacy-empty" --output "$p4_evidence_root/export"   --measure target/debug/examples/cli-seats-measure
```

Build the examples on an authorized build worker before running the harness.
`cli-savings-ab.py` retains attempts, alternates first arms, enforces the washout,
paid and turn caps and refuses automatic B-to-OpenRouter leader takeover.
The judge tool never spends OpenRouter with `--no-paid-fallback`.

Validation: `cargo fmt --check`; workspace/all-target clippy with warnings denied;
**935 nextest passes / 8 skips**; **21 Python unittest passes**; eight byte-identical
goldens; zero key/token scan hits. Raw gate logs, all six D7 proofs, cancellation
trace/write audit, section checks, benchmark and judge validations remain in
`/data/cache/cli-seats/evidence-p4/r3/`.

Available paths: **1. Keep OpenRouter (recommended/default); 2. Configure a
qualified Linux token seat; 3. Exit without changing seats.**


## Phase 4 review fixes (r4)

The review tightens admission without rerunning or changing the historical A/B
sample. D5a/§4.10 deviation: there is no Claude complete prover in Phase 4.
Claude admission is the exact native Linux pin in inherited-token mode only;
hand-written PROVEN does not admit another pin or macOS. Linux recovery is
`claude setup-token` (recommended), keep OpenRouter, or Back. On macOS Claude seats
are unavailable: keep OpenRouter (recommended), view the guide, or Back.

Two private T2 audit model calls returned `{}` remote settings and the checked
inert limits schema documented in [CLI seats](../../cli-seats.md). No supported
fetch-disable switch preserving the admitted token mode was found. Runtime
checks refuse non-inert settings with Safety and discard the answer after group
cleanup. Team/Enterprise accounts with managed settings remain unadmitted.
The gate inspects before/during/after the process; it does not prevent startup
application before detection. Key-only raw evidence and gate logs are under
`/data/cache/cli-seats/evidence-p4/r4/`; no policy values or account data are kept.

Unknown Claude events deliberately fail closed (deviation from “ignore unknown
events”) because execution/terminal semantics must be reviewed. A third T2 native call passed the production supervisor with remote-policy checks
enabled. r4 uses three Claude invocations, zero Muse turns and $0 OpenRouter.
The r4 gates cover recorded init/deltas/result, nonce-framed fake Claude Squad Leader combine,
unfinished descendant pipes, startup diagnostics, partial-answer classification,
streaming and assembled token redaction, cap/proof refusal and macOS cleanup.
