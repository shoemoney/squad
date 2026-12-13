# Phase 4: Claude Code Linux qualification

Claude Code **2.1.346 is admitted on Linux for inherited plan-token seats**.
The previous r2 inventory verdict was too strict: `claude`, `Explore`,
`general-purpose` and `Plan` are built-in types and cannot dispatch without the
absent Agent/Task tool. Real hostile prompts have empty execution inventories,
no tool-use blocks, one turn and no canary writes. Custom agent names still fail.

| OS | Inherited `CLAUDE_CODE_OAUTH_TOKEN` | Stored-login copy |
| --- | --- | --- |
| Linux | Admitted for 2.1.346 after all six native D7 proofs | Unadmitted: real refresh/write-back unproven |
| macOS | Unadmitted: full local qualification needed; wick has 2.1.339 | Unadmitted |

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

## Conditional benchmark

The Phase 4 benchmark uses ten matched default-roster tasks: four ideas, three
features and three code reviews. A uses OpenRouter throughout; B uses Muse
writers/attackers and Claude Opus Squad Leader/combine/ruling. First arms
alternate. The second arm must start strictly more than one hour after the first
arm's last pack call (or its end for unpacked ideas). Saved input hashes and
per-turn cache token records establish matching inputs and washout.

The committed runner selects a private Claude token for each B arm, stops and
parks its account on a recorded Claude quota failure, and never silently moves
the B leader to OpenRouter. The paid cap is $25 and the Muse budget is 120 turns;
the committed Phase 4 runner counts Claude separately (140 total CLI calls).
new pairs stop above 85% Muse weekly use. Gemini CLI and Codex CLI judge writer
bundles and final Ultimates in separate calls, both label orders. Phase 4 uses
`--no-paid-fallback`, so both judges cost $0 OpenRouter. Failures remain in the
attempt records. Raw benchmark state is under `r3/benchmark/`.

Measurement is in progress; no complete Phase 4 pair or quality result is
claimed by this intermediate record. The final record replaces this paragraph
with measured tables and resource totals.

| Complete default-roster measure | Phase 3 historical | Phase 4 |
| --- | --- | --- |
| Complete pairs | 3 | In progress |
| Saving median / range | 100% / 45.26–100% | Not yet measured |
| Aggregate saving | 70.17% | Not yet measured |
| Writer mean A / B | 8.408 / 7.192 | Not yet judged |
| Ultimate mean A / B | 8.592 / 6.750 | Not yet judged |
| Judge/order agreement | Both judges/orders preferred A in all 3 comparisons per artifact type | Not yet judged |

Phase 3's idea B used OpenRouter leader/ruling after its capacity choice;
feature/review used Muse throughout. Those are historical results from the
[Phase 3 note](../cli-seats-p3/README.md), not Phase 4 measurements.

Available paths: keep OpenRouter (recommended), configure an admitted Linux
Claude token seat, or exit without changing seats.
