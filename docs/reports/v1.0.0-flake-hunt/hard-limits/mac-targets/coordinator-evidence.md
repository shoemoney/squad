# Coordinator Mac timing evidence

Source: `origin/chore/v1.0.0-release-mechanics` at `508984c581bcd545adf98ca88307ca16a9210e85`, `docs/reports/v1.0.0-release-mechanics.md`. Coordinator reports reek, 20 cores, other builds running. The report does not record an explicit libtest thread count. All three caps are 15 seconds. Mac after-results require the pending machine connection; Linux reproduction is recorded separately.

## Gate outcome and baseline comparison

**The exact full gate is not green: exit 101.** It ran from `2026-12-03T20:29:52Z`
to `2026-12-03T20:58:36Z` on scratch `dc11b56886a43e5145983b9c5b857e66bcd5b1a5`.
Formatting and Clippy passed; the corrected generated CLI reference and TUI
inventory tests passed. The remaining failures were 15-second offline-fixture
deadlines in two core integration targets:

| Test | Bumped full gate | Unbumped target replay | Bumped individual replay |
| --- | --- | --- | --- |
| `peer_tied_judge_unavailable_uses_roster_and_records_rule` | Timeout | Same timeout | Pass |
| `invalid_notes_repair_once_and_skipped_member_keeps_quorum` | Timeout | Pass | Pass |
| `one_shot_default_launcher_drives_tune_to_report` | Timeout | Pass | Pass |

The unbumped comparison used mechanics commit `54bc69070`, workspace version
`0.9.0-beta.1`, the same owned target directory, `CARGO_BUILD_JOBS=10`, and the
same four color/theme environment removals:

```bash
cargo test -p squad-core --test tournament_workflows --test tune_workflows --no-fail-fast
```

The Tournament failure therefore reproduces without the version bump. The two
Tune failures did not reproduce in that baseline replay; both passed individually
on the bumped commit as well. All three had also passed in the first bumped
full run. This demonstrates varying timeout results across runs, not a green
full gate. No timeout multiplier, deadline, assertion or test skip was changed.
A source diff confirms the failed core targets and their protocol/store/agent
sources are identical between the unbumped base and bumped scratch commit.
These are not stale version expectations; no product fix is claimed.

