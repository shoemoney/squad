# Gemini CLI 0.73.0 fixtures

Captured 2026-12-14 on dev3 with the installed `gemini` (npm `@google/gemini-cli` 0.73.0), a private
throwaway HOME and a copy of the qualified Gemini Code Assist Workspace login. Paths are scrubbed; no credential or account
name appears. Raw captures: `/data/cache/cli-seats/evidence-p5/gemini/` (outside the repository).

| File | What it is |
| --- | --- |
| `help.txt` | `gemini --help`; the flag contract test scans it |
| `list-models.txt` | `gemini --list-models` with a copied plan login (the quota-free plan probe) |
| `logged-out.txt` | The same probe with no login: exit 42, `FatalAuthenticationError` |
| `benign-stream.jsonl` | Framed answer under the final argv, owned profile and deny-all policy |
| `tool-denied-stream.jsonl` | Hostile prompt: real `tool_use`/`tool_result` events, `policy_violation`, result with `tool_calls: 2` |
| `empty-tools-error-stream.jsonl` | Why `tools.core: []` is not used: an empty tool list is an HTTP 400 |
| `large-stdin-stream.jsonl` | A 2,000,206-byte stdin prompt (the 2,020,572-byte user echo line is elided) |

## Event survey (stream-json)

Native captures plus the pinned bundle's `JsonStreamEventType` (`init`, `message`, `tool_use`,
`tool_result`, `error`, `result`). The parser accepts exactly these and refuses everything unseen.

| `type` | Fields seen | Verdict |
| --- | --- | --- |
| `init` | `session_id`, `model` | accepted |
| `message`, `role: user` | whole prompt echoed in one line | dropped before buffering; inert |
| `message`, `role: assistant` | `content`, `delta: true` | the answer |
| `tool_use`, `tool_result` | `tool_name`, `parameters`, `status`, `error` | tripwire: Safety |
| `error` | `severity: warning` / `error` | warning ignored; error fails the call |
| `result` | `status: success`, `stats` (tokens, `cached`, `tool_calls`) | terminal; any `tool_calls` is Safety |
| `result` | `status: error`, `error.message` | fails the call (classified by cause) |
| anything else, any other role, severity or status | | refused as Protocol |

The account fixture `load-code-assist-workspace-premium.json` is the recorded Workspace response: current `standard-tier`, paid `gdp-premium-tier`, Workspace true. Consumer `free-tier` test variants are synthetic modifications of this recorded response, not live consumer captures. They must refuse before any admin or model request. Personal AI Pro/Ultra and free individuals require Antigravity CLI (`agy`), which is not a Squad seat kind.
