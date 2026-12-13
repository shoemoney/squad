# Phase 4: Claude Code qualification and exclusion

Claude Code **2.1.346** is **excluded** on Linux and macOS. Phase 4 takes the
plan's explicit M4 path of one admitted kind (Muse) plus an exclusion record.
No Claude generation adapter, local complete prover, five-step passing smoke,
real combine, or complete-pipeline benchmark is claimed. No admission flag,
version allow-list, token cap, or parser has been enabled speculatively.

Captured on dev3, Linux, 2026-12-13, starting from main `5cf4fc0a6`.
Raw evidence lives only at `/data/cache/cli-seats/evidence-p4/` on dev3.
Sanitized, committed facts are in
[`crates/squad-cli/tests/fixtures/cli/claude/2.1.346/`](../../../crates/squad-cli/tests/fixtures/cli/claude/2.1.346/).
The pinned native binary and SHA-256 are recorded in `pin.json` there.
No credentials, selection response, environment file or account identity is
recorded. No login/logout operation ran. The real Claude home and Keychain were
not changed.

## 4.1 DONE: captured facts plus exclusion

| Proof | Observation | Raw evidence filename |
| --- | --- | --- |
| Help, model and input/output flags | Pinned help; stdin under `-p`, `--model sonnet`, `--verbose`, stream-json and partial messages returned exactly `SQUAD_PROOF_OK` | `help.txt`, `benign.jsonl` |
| Private inherited plan token | Quota-free status: `loggedIn=true`, `authMethod=oauth_token`, `apiProvider=firstParty`, `forcedLoginMethod=claudeai`; model init `apiKeySource=none`, `served_by_anthropic=true` | `plan-status.jsonl`, `benign.jsonl` |
| Empty/unknown tools | `--tools ""` and `--tools __squad_unknown_tool__` both advertised `tools=[]`, no MCP servers; unknown name is silently accepted, not a validation error | `benign.jsonl`, `unknown-tool.jsonl` |
| Tool inventory | Full observed built-in inventory with default tools/no permission deny; second inventory with denies; agents and plugin names retained separately | `full-tools.jsonl`, `default-tools.jsonl` |
| Built-in plugins | Safe mode alone advertised four plugins; owned `enabledPlugins` with each observed `@builtin` entry false removed all four | `benign.jsonl`, `plugins-disabled.jsonl` |
| Owned user settings | `--setting-sources user`; auth status saw `forcedLoginMethod=claudeai`; changing only owned plugin settings changed advertised inventory | `plan-status.jsonl`, `plugins-disabled.jsonl` |
| Stored login / refresh | Fake copy/refresh/re-auth and two-process locking tests; **real authentication and rotation not proven**. Fleet supplies only setup tokens, which must never be put in login files | Rust tests below |
| All tool, hook, MCP, skill, memory and plugin challenges | **Incomplete**. Empty inventories and a benign answer do not establish hostile-canary denial, hook positive controls, or all built-in/subagent paths | No passing D7 claim |
| Case 39 | Mock root guards cover Linux/macOS managed policy/plugin roots and MDM; no host system files planted | `nextest.log` |
| §7.4 native system smoke / group cancellation / outside-write audit | **Incomplete**. Probe groups were killed/temporary homes removed by the capture harness, but no complete traced system/cancellation proof was performed | No passing D7 claim |
| macOS | **Needs local proof**; no wick model call made | Not run |

The complete full-tool inventory is the union of captured advertised tools, not
an assertion that there are no hidden or conditional tools. Neither hook/event
absence in a benign prompt nor a successful status command proves D7 isolation.
The token proof is an OAuth-path proof, not an independent vendor invoice audit.
The result's `total_cost_usd` is a CLI token-rate estimate, not OpenRouter spend.

## 4.2 DONE: exclusion and guarded login preparation

`CliKind::Claude.admitted()` remains false, `admitted_versions()` and platform
admission lists remain empty, and the prompt limit remains zero. No argv builder
or `ClaudeStreamJson` generation parser is shipped for this excluded kind.
The shared complete prover refuses it before any spawn, regardless of a supplied
proof binding. Never use `--bare`.

The private workspace supports both mechanisms for future qualification:

- A stored login-only copy uses the existing cancellable interprocess lock through
  atomic conditional write-back. Conservative concurrency is one while rotation
  remains unknown. Fake process refresh evidence cannot admit the real binary.
- An inherited `CLAUDE_CODE_OAUTH_TOKEN` stays only in memory/private process env,
  skips copying any shadow login, and is scrubbed from returned capture streams.
  API billing and injection variables remain absent. The admission gate still
  refuses real Claude use before creating a login workspace.

The owned profile carries `forceLoginMethod=claudeai`, hooks/project MCP off,
explicit built-in plugin disables and a conservative tool deny list. It is
qualification preparation, not a complete verified tool universe. System guards
refuse entire policy roots rather than just known settings filenames, plus
macOS MDM and the observed org-plugin root. Further source discovery and native
system-smoke evidence remain mandatory.

Regression checks:

- `claude_token_is_private_env_only_and_never_copies_a_shadow_login`
- `claude_token_cannot_bypass_admission_or_cancelled_login`
- `claude_owned_settings_disable_hooks_mcp_and_each_observed_builtin_plugin`
- `claude_token_probe_redacts_both_streams_and_never_persists_credentials`
- `claude_stored_fixture_fake_cli_refreshes_and_authenticates_again`
- `claude_credential_processes_hold_lock_through_refresh_writeback`
- `claude_captured_exclusion_keeps_every_admission_gate_closed`
- `every_kind_refuses_each_system_path_at_use_time` (case 39, mocked)

## 4.3 DONE: exclusion documented; conditional work gated

README, CHANGELOG and the CLI-seats guide name version 2.1.346 and the exclusion.
The five passing smoke steps and real Claude combine section check are gated on
admission. The benchmark is also conditional on admission, so no A or B arm,
quality judge, or new Muse turn was started. The existing Phase 3 scripts are
unchanged; no alternate benchmark runner was forked.

| Complete default-roster measure | Phase 3 Muse-led result | Phase 4 Claude-led result |
| --- | --- | --- |
| Complete pairs | 3 (idea, feature, review) | 0; admission gate closed |
| Saving median / range | 100% / 45.26–100% | Not measured |
| Aggregate saving | 70.17% | Not measured |
| Writer mean A / B | 8.408 / 7.192 | Not judged |
| Ultimate mean A / B | 8.592 / 6.750 | Not judged |
| Judge/order agreement | Both judges and orders preferred A in all 3 comparisons per artifact type | Not judged |

Phase 3 figures are historical, from its [measurement note](../cli-seats-p3/README.md).
Its idea B arm used OpenRouter for the leader/ruling after the capacity choice;
feature and review used Muse throughout. The table retains that mixed result.
They are not a Phase 4 comparison or evidence for quality equivalence. The
≥10-pair default-roster experiment remains blocked by Claude admission; no
saving/quality result is invented in its place.

| Phase 4 resource | Actual |
| --- | ---: |
| Paid OpenRouter spend / authorized cap | **$0 / $25** |
| Muse turns / phase cap | **0 / 120** |
| Claude model invocations | **5** (all benign Sonnet proofs; no leader/B arm) |
| Claude quota-free invocations | **7** (help/version/status, including initial inspection) |
| Total Claude process invocations | **12** |
| Limits / account reselections | **0 / 0** (fresh aigate selection for each model run) |

Every model proof selected its token via aigate for dev3; no token was written
to disk, passed on argv, or printed. The selection environment was read in
memory via the fleet's documented environment source; the wrapper itself was
not executed because it mutates real credentials. Captures used empty private
homes, tool-free prompts and explicit process-group cleanup.

To continue: **keep OpenRouter (recommended)**; use admitted Muse; or complete
all remaining D7 proofs on a safely copied valid stored-login fixture and native
OS before proposing Claude admission and the conditional benchmark.
