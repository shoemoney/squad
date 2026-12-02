# v0.8.0 complete integration

Branch: `integration/v0.8.0-merged`, on dev2. The starting checkout already
contained `2241fae6`, the restored-result/startup priority fix, on top of
`feaedecc`. No edits or pushes target `integration/v0.8.0`, main or tags.

## Merge order and resolutions

1. `origin/main` at `03bae31b` was already an ancestor, through merge
   `a6d24d1c`; the explicit merge therefore reported “Already up to date.”
2. Merge `origin/integration/v0.8.0-features` at `676a336c` with a merge commit.
   Five files had textual conflicts:
   - `CHANGELOG.md`: retain all three newer stored-result/admission entries
     and the feature branch's theme-picker help/exit entry, plus every
     automatically merged theme, MCP and macOS entry.
   - `crates/squad-protocol/src/requests.rs`: keep `FollowupStart` alongside
     `ContestPreview` and `GrillPlanPreview` with their complete fields.
   - `crates/squad-core/src/router/mod.rs`: retain stored-reference resolution,
     canonical parsing and fresh contexts; also preserve MCP's supported-mode
     check, literal-content installation after control-command validation,
     forced cost previews and Grill admission. All three request kinds remain
     generation admissions for storage-capacity checks.
   - `crates/squad-cli/tests/offline_fixture.rs`: the union has 30 scenarios,
     preserving large plans, ping timeout response and MCP free-model fixtures.
   - `crates/squad-cli/tests/support/guided_pty.rs`: wait for the actual persisted
     nonempty saved file as well as the integration branch's visible Saved
     indicator before selecting PRD. Neither timeout nor assertion is relaxed.

README, PTY portability, dead-end/help coverage, palette safety and the capture
harness merged automatically. The canonical PTY keeps newer recovered work
visible and rejects a stale result menu. Palette safety checks all nine choices
in both guided and expert forms. Current documentation counts nineteen modes;
the legacy storage-claim and outcome matrices now include Nancy as the nineteenth.
Historical release statements retain their dated scope.

## Verification

Pending: focused gate, full default-parallel workspace gate, shell fixtures,
serial CI-profile Nextest, and terminal captures. Results will be recorded here
from completed commands with explicit exit records, not inferred from logs.
