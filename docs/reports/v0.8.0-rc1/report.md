# v0.8.0 release candidate

The candidate joins the guided, status, engine and review work on `integration/v0.8.0-rc1`. Release metadata targets 0.8.0 dated 2026-12-02. Validation is in progress; no release, tag or main push is authorized by this report.

## Integration

| Branch | Merge | Conflicts and resolution | Focused check |
|---|---|---|---|
| `integration/v0.8.0-merged` | `f6bf3892` | None | TUI result tests passed; all TUI targets compiled |
| `fix/v0.8.0-round6` | `d2931c12` | CHANGELOG retains both entries; now_what keeps cause-specific recovery and limits room-card controls; session uses the newer scoped execution implementation, which retains terminal-clock suppression | now_what 32, round6_status 4, terminal_states 28 passed |
| `fix/v0.8.0-attack-engine` | `e4e45aad` | None | Four offline attack-chain tests passed |
| `tools/review-kit` | `8cf8f934` | None | Shellcheck passed; docs/scripts only |
| `docs/reference-tuis` | `3c79dc2c` | None | Docs only; unchanged compiled tree |

Each passing merge was pushed. Round-six and attack-engine tests had two old `Working` clock assertions; they now assert `openai: this attempt` and preserve the original terminal suppression and offline-gap checks. No timeout, behavior assertion or test was removed.

## Release fixes

- Deterministic result errors select model repair for missing judges/context limits and key repair for rejected credentials. The unchanged Retry row explicitly says unavailable with its reason in guided and expert forms; its letter key cannot start another attempt.
- Save recovery requires a failed save job or failed chain persistence. A failed contest with already-saved material does not create a Save recovery row.
- The shared menu leaves the numeric column blank from row ten onward, aligning the letter keys in grouped, icon and plain menus.
- Active provider work receives working/stop guidance, even if billing has unknown costs. Accounting-only wait guidance appears after execution ends.
- Findings still recommend Patch; a completed patch recommends Nancy; clean Nancy recommends the PRD. The existing path regression covers these choices.
- Workspace package and internal dependency versions are 0.8.0; member crates inherit the workspace version. Lockfile external package versions remain unchanged.
- CHANGELOG has one dated 0.8.0 section with the corrected lead first. README adds the release overview, pending RC roadmap row, install pins, keyboard and CLI flags, and direct MCP review table. Historical recording captions retain their actual versions.

The draft was checked against guided start and MCP mode code: three start choices, five direct review tools alongside the legacy tools, and default three rounds only for Nancy and Grill. Leave is labelled Back to the room in current code, so the draft's proposed friendly leave quotation was corrected. Release-facing README and changelog contain no em dashes.

## Validation

The first full gate found the fixture inventory test still expecting 30 scenarios after the attack branch added five. Its exact count is updated to 35, and all five new names are asserted explicitly. The guided menu golden files also required the requested blank numeric column above nine; their only changes replace `-.` with aligned spaces. The initial failed log is retained; it is not passing evidence.

Pending final gate and scenario captures. The commands and persisted exits are under `validation/`.
