> 📚 Documentation audit record (2026-12-03); describes the project as it was then. For current guidance see [CI](ci.md), [the demo walkthrough](demo/walkthrough.md) and [the release checklist](release-checklist.md).

# 📚 Remaining Markdown release audit

Scope: the tracked output of `git ls-files '*.md'`, excluding the ownership list supplied for this pass. The inventory below includes the explicit parser-notes exception. All edits are Markdown within that scope. No workspace build, Rust suite, provider call, image recording, tag or main-branch push was performed.

## 🧾 Inventory and classification

The original filtered inventory contained 94 files. `crates/squad-protocol/src/parser/PARSER.md` is the additional explicitly assigned exception: repository searches found no `PARSER.md` reference or `include_str!` inclusion, so it was safe to edit as documentation. Other Markdown under crate `src/` and `prompts/` stayed excluded.

| File | Kind | Record date / treatment |
|---|---|---|
| [`PRD.md`](../PRD.md) | dated record | 2026-11-24; historical banner |
| [`blog/2026-11-24-three-reviews-said-no.md`](../blog/2026-11-24-three-reviews-said-no.md) | dated record | 2026-11-24; historical banner |
| [`blog/2026-11-25-the-bottleneck-moved.md`](../blog/2026-11-25-the-bottleneck-moved.md) | dated record | 2026-11-25; historical banner |
| [`crates/squad-cli/INTEGRATION.md`](../crates/squad-cli/INTEGRATION.md) | living | Source-backed guide or fixture index |
| [`crates/squad-core/tests/fixtures/live_modes/README.md`](../crates/squad-core/tests/fixtures/live_modes/README.md) | living | Source-backed guide or fixture index |
| [`crates/squad-core/tests/fixtures/results/README.md`](../crates/squad-core/tests/fixtures/results/README.md) | living | Source-backed guide or fixture index |
| [`crates/squad-core/tests/fixtures/results/bass_ackwards_prd.failed.md`](../crates/squad-core/tests/fixtures/results/bass_ackwards_prd.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/bass_ackwards_prd.healthy.md`](../crates/squad-core/tests/fixtures/results/bass_ackwards_prd.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/blow_it_up.failed.md`](../crates/squad-core/tests/fixtures/results/blow_it_up.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/blow_it_up.healthy.md`](../crates/squad-core/tests/fixtures/results/blow_it_up.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/census.failed.md`](../crates/squad-core/tests/fixtures/results/census.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/census.healthy.md`](../crates/squad-core/tests/fixtures/results/census.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/crosscheck.failed.md`](../crates/squad-core/tests/fixtures/results/crosscheck.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/crosscheck.healthy.md`](../crates/squad-core/tests/fixtures/results/crosscheck.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/debate.failed.md`](../crates/squad-core/tests/fixtures/results/debate.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/debate.healthy.md`](../crates/squad-core/tests/fixtures/results/debate.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/debug.failed.md`](../crates/squad-core/tests/fixtures/results/debug.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/debug.healthy.md`](../crates/squad-core/tests/fixtures/results/debug.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/decide.failed.md`](../crates/squad-core/tests/fixtures/results/decide.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/decide.healthy.md`](../crates/squad-core/tests/fixtures/results/decide.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/forecast.failed.md`](../crates/squad-core/tests/fixtures/results/forecast.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/forecast.healthy.md`](../crates/squad-core/tests/fixtures/results/forecast.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/forge.failed.md`](../crates/squad-core/tests/fixtures/results/forge.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/forge.healthy.md`](../crates/squad-core/tests/fixtures/results/forge.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/grill.failed.md`](../crates/squad-core/tests/fixtures/results/grill.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/grill.healthy.md`](../crates/squad-core/tests/fixtures/results/grill.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/negative_nancy.failed.md`](../crates/squad-core/tests/fixtures/results/negative_nancy.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/negative_nancy.healthy.md`](../crates/squad-core/tests/fixtures/results/negative_nancy.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/negotiate.failed.md`](../crates/squad-core/tests/fixtures/results/negotiate.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/negotiate.healthy.md`](../crates/squad-core/tests/fixtures/results/negotiate.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/probe.failed.md`](../crates/squad-core/tests/fixtures/results/probe.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/probe.healthy.md`](../crates/squad-core/tests/fixtures/results/probe.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/rank.failed.md`](../crates/squad-core/tests/fixtures/results/rank.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/rank.healthy.md`](../crates/squad-core/tests/fixtures/results/rank.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/readback.failed.md`](../crates/squad-core/tests/fixtures/results/readback.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/readback.healthy.md`](../crates/squad-core/tests/fixtures/results/readback.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/survey.failed.md`](../crates/squad-core/tests/fixtures/results/survey.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/survey.healthy.md`](../crates/squad-core/tests/fixtures/results/survey.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/tournament.failed.md`](../crates/squad-core/tests/fixtures/results/tournament.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/tournament.healthy.md`](../crates/squad-core/tests/fixtures/results/tournament.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/trace.failed.md`](../crates/squad-core/tests/fixtures/results/trace.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/trace.healthy.md`](../crates/squad-core/tests/fixtures/results/trace.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/tune.failed.md`](../crates/squad-core/tests/fixtures/results/tune.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/tune.healthy.md`](../crates/squad-core/tests/fixtures/results/tune.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-protocol/CONTRACT.md`](../crates/squad-protocol/CONTRACT.md) | living | Source-backed guide or fixture index |
| [`crates/squad-tui/README.md`](../crates/squad-tui/README.md) | living | Source-backed guide or fixture index |
| [`crates/squad-tui/docs/design-review-2026-11-25.md`](../crates/squad-tui/docs/design-review-2026-11-25.md) | dated record | 2026-11-25; historical banner |
| [`crates/squad-tui/docs/design-review-r3-2026-11-25.md`](../crates/squad-tui/docs/design-review-r3-2026-11-25.md) | dated record | 2026-11-25; historical banner |
| [`crates/squad-tui/tests/fixtures/demo-c/README.md`](../crates/squad-tui/tests/fixtures/demo-c/README.md) | living | Source-backed guide or fixture index |
| [`crates/squad-tui/tests/text_safety_report.md`](../crates/squad-tui/tests/text_safety_report.md) | dated record | 2026-12-02; historical banner |
| [`docs/ci-wait-audit.md`](ci-wait-audit.md) | dated record | 2026-11-30; historical banner |
| [`docs/ci.md`](ci.md) | living | Source-backed guide or fixture index |
| [`docs/crosscheck-implementation.md`](crosscheck-implementation.md) | dated record | 2026-11-25; historical banner |
| [`docs/demo.md`](demo.md) | living | Source-backed guide or fixture index |
| [`docs/demo/captures/README.md`](demo/captures/README.md) | dated record | 2026-12-02; historical banner |
| [`docs/demo/captures/chain-100x30/index.md`](demo/captures/chain-100x30/index.md) | dated record | 2026-12-02; historical banner |
| [`docs/demo/captures/chain-120x36/index.md`](demo/captures/chain-120x36/index.md) | dated record | 2026-12-02; historical banner |
| [`docs/demo/captures/setup-100x30/index.md`](demo/captures/setup-100x30/index.md) | dated record | 2026-12-02; historical banner |
| [`docs/demo/captures/setup-120x36/index.md`](demo/captures/setup-120x36/index.md) | dated record | 2026-12-02; historical banner |
| [`docs/demo/report.md`](demo/report.md) | living | Source-backed guide or fixture index |
| [`docs/demo/walkthrough.md`](demo/walkthrough.md) | living | Source-backed guide or fixture index |
| [`docs/grill-implementation-status.md`](grill-implementation-status.md) | dated record | 2026-11-25; historical banner |
| [`docs/investigations/barrier-replay-race.md`](investigations/barrier-replay-race.md) | dated record | 2026-11-30; historical banner |
| [`docs/investigations/rejected-96e5ace-integration.md`](investigations/rejected-96e5ace-integration.md) | dated record | 2026-11-30; historical banner |
| [`docs/investigations/rejected-gate-todo-cycle.md`](investigations/rejected-gate-todo-cycle.md) | dated record | 2026-11-30; historical banner |
| [`docs/live-smoke-2026-11-25.md`](live-smoke-2026-11-25.md) | dated record | 2026-11-25; historical banner |
| [`docs/live-smoke-2026-11-26-v0.2.0.md`](live-smoke-2026-11-26-v0.2.0.md) | dated record | 2026-11-26; historical banner |
| [`docs/live-smoke-2026-11-27-debug.md`](live-smoke-2026-11-27-debug.md) | dated record | 2026-11-27; historical banner |
| [`docs/live-smoke-2026-11-27-v0.2.0.md`](live-smoke-2026-11-27-v0.2.0.md) | dated record | 2026-11-27; historical banner |
| [`docs/media/v0.8.0/README-swap.md`](media/v0.8.0/README-swap.md) | dated record | 2026-12-02; historical banner |
| [`docs/media/v0.8.0/captions.md`](media/v0.8.0/captions.md) | dated record | 2026-12-02; historical banner |
| [`docs/media/v0.8.0/recording-pipeline.md`](media/v0.8.0/recording-pipeline.md) | dated record | 2026-12-02; historical banner |
| [`docs/media/v0.9.0/evidence/chain/saved-report.md`](media/v0.9.0/evidence/chain/saved-report.md) | dated record | 2026-12-03; historical banner |
| [`docs/media/v0.9.0/index.md`](media/v0.9.0/index.md) | dated record | 2026-12-03; historical banner |
| [`docs/media/v0.9.0/recording-pipeline.md`](media/v0.9.0/recording-pipeline.md) | dated record | 2026-12-02; historical banner |
| [`docs/milestones/M0.md`](milestones/M0.md) | dated record | 2026-11-26; historical banner |
| [`docs/milestones/M3.md`](milestones/M3.md) | dated record | 2026-11-26; historical banner |
| [`docs/performance.md`](performance.md) | living | Source-backed guide or fixture index |
| [`docs/plans/after-v1-todo.md`](plans/after-v1-todo.md) | dated record | 2026-12-01; historical banner |
| [`docs/plans/v0.7.0-on-ramp.md`](plans/v0.7.0-on-ramp.md) | dated record | 2026-11-30; historical banner |
| [`docs/plans/v0.8.0-guided.md`](plans/v0.8.0-guided.md) | dated record | 2026-12-01; historical banner |
| [`docs/plans/v0.8.0-mcp-research.md`](plans/v0.8.0-mcp-research.md) | dated record | 2026-07-28; historical banner |
| [`docs/prompt-pack.md`](prompt-pack.md) | living | Source-backed guide or fixture index |
| [`docs/release-checklist.md`](release-checklist.md) | living | Source-backed guide or fixture index |
| [`docs/review-kit/README.md`](review-kit/README.md) | dated record | 2026-12-02; historical banner |
| [`docs/review-kit/contrast.md`](review-kit/contrast.md) | dated record | 2026-12-01; historical banner |
| [`docs/review-kit/findings.md`](review-kit/findings.md) | dated record | 2026-12-01; historical banner |
| [`docs/review-kit/fixtures/result-32k.md`](review-kit/fixtures/result-32k.md) | dated record | 2026-12-01 (last committed fixture revision); bytes preserved |
| [`docs/review-kit/fixtures/result-64k.md`](review-kit/fixtures/result-64k.md) | dated record | 2026-12-01 (last committed fixture revision); bytes preserved |
| [`docs/review-kit/fixtures/result-74k.md`](review-kit/fixtures/result-74k.md) | dated record | 2026-12-01 (last committed fixture revision); bytes preserved |
| [`docs/review-kit/v2/README.md`](review-kit/v2/README.md) | dated record | 2026-12-02; historical banner |
| [`docs/review-kit/v3/report.md`](review-kit/v3/report.md) | dated record | 2026-12-02; historical banner |
| [`docs/review-kit/v3/sample-index.md`](review-kit/v3/sample-index.md) | dated record | 2026-12-02; historical banner |
| [`scripts/no-panics-audit/README.md`](../scripts/no-panics-audit/README.md) | living | Source-backed guide or fixture index |
| [`crates/squad-protocol/src/parser/PARSER.md`](../crates/squad-protocol/src/parser/PARSER.md) | living | Source-backed guide or fixture index |

This audit itself is a new dated record, outside the original inventory.

### 🧪 Fixture banner exception

The exported Markdown under `crates/squad-core/tests/fixtures/results/` is executable test input. `crates/squad-core/tests/result_readability.rs` loads these files, and `tests/support/result_readability.rs` requires the opening `# ` title and outcome paragraph and rejects raw HTML. A top banner would violate those invariants. The size-named `docs/review-kit/fixtures/result-*.md` files are also workload payloads. All remain byte-for-byte intact. Dates and historical classification are recorded above and the containing indexes carry context instead of altering test input. This is the sole exception to putting a banner on each dated file.

## 🔎 Corrected and removed claims

| Page | Claims changed or removed | Evidence and reason |
|---|---|---|
| `docs/ci.md` | Replaced the single Linux/single Mac description with both pools. Removed the claim that tag pushes run CI. Added `integration/**`. Documented the actual job split and separate catalog, performance, release and tap workflows. | Actions runners API returned both Linux names and both Mac names online on 2026-12-03. Workflow `runs-on`, triggers, `needs`, steps and environment were read directly. |
| `docs/ci.md` | Removed the deployed image-digest claim, UID/cache details, two-runner speed-proposal history, old startup-failure narrative and individual latency anecdotes from the current guide. Kept provisioning links, current cleanup, thread settings and timeout behavior. | Provisioning scripts configure original named runners, not the entire live pool. Current workflow and Nextest configuration are authoritative; old investigation detail remains in the dated wait audit. |
| `docs/demo/walkthrough.md` | Removed the assertion that Enter always cancels a separate cost card. Added the selected-Confirm guided review, selected-Cancel ordinary review, and core auto-confirmed distinction. | `app.rs` sets `guided_initial_review` / matching follow-up review; `widgets/preflight.rs` renders the selected-confirm controls. |
| `docs/demo/walkthrough.md` | Replaced the beta-specific six-minute beat sheet, exact timing budget, forced eight-second cut, stale installer-version assertion, published-beta F8 limitation, and fixed live spend instructions with a current chain and explicit price review. | `guided.rs`, `now_what.rs`, `plan_chain.rs`, `followup_prices.rs`, demo preparation and preflight scripts. Filming timings and old published-binary limitations do not describe current code. |
| `docs/demo/walkthrough.md` | Removed the contradictory development-state-channel requirement while retaining installed-binary offline preparation, two viewports, new-output restriction and checkpoint launchers. | `prepare.py`, `release_driver.py`, `preflight.py` and passing script contracts. The shell wrappers require Python 3.9 or newer. |
| `docs/demo.md` | Removed v0.5.0 footage described as current, exact GIF sizes/durations, hero keystroke timing, old live model roster/spend totals, failed-mode tables, old confirmation scenarios and successive historical addenda presented as current instructions. | These were observations from earlier releases. The replacement points to versioned media records and the source-backed current walkthrough. No old image was re-recorded. |
| `docs/demo/report.md` | Removed old aggregate test counts, 13-target failure narrative, old branch reconciliation details, exact frame counts, session IDs and spend estimates as current readiness assertions. | Historical integration and release-binary reports retain their receipts. The current page distinguishes implementation evidence, recording limitations and release sign-off. |
| `crates/squad-protocol/CONTRACT.md` | Removed M1-only payload, transition, mode and table counts; “six unbuilt modes”; debate-only admission; unfinished Grill; absent runtime/readers; parser integration deferrals; user_version 1 as a complete schema description; appended migration-by-migration completion narratives. | `src/lib.rs`, `contest.rs`, enabled mode constants, capabilities, work and envelopes expose the implemented surface. `ContestKind::is_built()` includes Grill and the newer enabled modes. Store migrations are maintained separately. |
| `crates/squad-protocol/CONTRACT.md` | Removed copied wire-field/nullability enumerations, validator internals, retry/token limits and a dated decode benchmark claim from the overview. | Current source modules and boundary validators now have direct links. The overview avoids presenting a selective milestone-era list as the entire current contract. No new performance measurement was made. |
| `crates/squad-protocol/src/parser/PARSER.md` | Removed exact fixture/grammar/export counts, copied variable defaults, milestone-only Census limitations, appended grammar decisions and old verification claims. | Public exports, `context.rs`, AST types, authoritative validation, request mapping and existing focused test files were inspected. The current guide describes the boundary and links the owning code. |
| `crates/squad-cli/INTEGRATION.md` | Removed stub binding instructions, incomplete typed-export claims, “no census_passes” claim, deferred doctor/config assertions, milestone row accounting and old workspace-test totals. | `main.rs`, `lifecycle.rs`, `adapter.rs`, `room_api.rs`, `send.rs` and `tests/real_room.rs` contain the bound runtime. A current integration map replaces contradictory handoff prose. |
| `crates/squad-tui/README.md` | Removed dated benchmark tables, machine-specific frame/stream figures, copied effect-catalogue inventories, snapshot counts/names, old verification receipts and milestone audit commands as current claims. | `src/lib.rs`, manifests, current modules, tests and benches establish the replacement contributor map. Performance measurements now belong to dated evidence linked from the performance guide. |
| `docs/prompt-pack.md` | Removed milestone checkboxes/IDs, exact template and composition counts, copied per-mode word/attempt/token budget tables, old “M1 validators only” wording, and mode-by-mode integration completion claims. | `manifest.json`, `embedded.rs`, `load.rs`, `render.rs`, input mappings, protocol capabilities/constants and agents context define the current pack. Loader behavior was checked directly rather than inferred from previous prose. |
| `docs/performance.md` | Removed all inherited benchmark numbers and pass/fail receipts from the living guide, including old soak runs, RSS samples, dirty-card timings, replay numbers, hardware comparisons and “now resolved” regression claims. | They measured earlier binaries and mixed multiple dates/machines/commands. The replacement makes no branch-wide speed claim and links the existing dated release performance record. Current benchmark declarations and the manual workflow were checked. |
| `docs/release-checklist.md` | Removed previously checked release boxes, old artifact hashes/install receipts, fixed CLI/mode counts, old reported defects and test totals, dated screenshot certification, old publish decision and old repository-visibility receipt. | Those receipts cannot approve a new candidate. The checklist now requires candidate-specific CI, install, save/export/resume, documentation, media and owner-decision evidence. Release workflow and note/updater scripts were read. |
| Fixture indexes | Added heading/list styling and historical fixture context; retained captured-data descriptions. | Result fixtures are loaded by the readability test; live-mode captures are loaded by `live_mode_regressions.rs`; Session C projections are retained under the demo fixture folder. |
| `scripts/no-panics-audit/README.md` | Reduced the example build-job setting from 8 to 4 and styled the title. | Source confirms the isolated scanner workspace, exclusions, opaque-macro candidates and parse-error reporting. No scanner build ran. |
| All dated prose records | Added one dated historical banner and a living replacement link; bodies otherwise retained apart from broken-link repairs below. | Dates come from filenames/content, or the recorded Git revision date when no date was present. Old claims are preserved as history. |

### 🔗 Owned broken-link repairs

The review-kit v3 report and sample index linked to absent `/tmp/squad-kit3-final-native` screenshots, JSON and index files. These destinations are now explicitly labelled unavailable original artifacts in literal text. No replacement image or receipt was invented.

Required future-feature links continue to target root `ROADMAP.md`. That file is absent on this worker branch and is assigned to another worker. These forward links require the owner's integration; creating or editing the root file is outside this territory.

### 🗑️ Dead-page assessment

No page met both deletion-candidate conditions with sufficient evidence. Unlinked milestone plans, investigations, rejected-integration notes, versioned media instructions and design reviews are retained dated records. Their old instructions are not presented as living guidance. Fixture payloads have executable consumers and remain data. No files were deleted.

### 🖼️ Media requiring a current rehearsal

- 🎞️ `docs/media/v0.8.0/first-run.gif` and `guided-start.gif` are old setup/guided-flow footage, not current UI proof.
- 🎞️ The v0.8.0 chain and v0.9.0 clips retain their source-version captions and cannot establish the current guided price-default behavior.
- 📷 `docs/media/doctor-pass.png` is explicitly described as unsuitable proof of the newer setup wizard by the dated swap plan.
- 🧾 `docs/demo/captures/chain-100x30/061-shell-preflight.txt` and `chain-120x36/062-shell-preflight.txt` still recommend the rehearsed beta version. They are historical text captures.
- 🎥 Native font/crop and present-day provider behavior were not rechecked. No raster was changed or re-recorded.

## 🔗 Whole-repository link check

The check parsed tracked Markdown with CommonMark, checked relative and root-relative file/directory destinations, image destinations and HTML href/src targets, and checked Markdown heading anchors with duplicate-heading suffixes. Fenced code was not treated as links. External URLs were outside this filesystem-and-anchor check.

The final scan covered 1,215 tracked Markdown files including this audit. All owned missing artifact links were repaired. The remaining owned failures are the required root ROADMAP forward links. The fixture index's audit link resolves to this file. The final check reports 15 required ROADMAP forward links in owned files and 209 missing artifact links in other owners' files.

### 📍 Broken destinations outside this territory

Every row below is an unchanged file, exact line and broken destination observed on this branch. All failures in this group are missing local artifact targets; no missing heading anchor was found. Repeated occurrences on different lines are retained.

| File and line | Broken destination |
|---|---|
| `docs/reports/ux-rounds/round-11.md:172` | `/Users/shoemoney/squad-review-round-11/repaired-cases/80x24/key-running-Escape/006-key-dispatched.png` |
| `docs/reports/ux-rounds/round-11.md:173` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-running-Escape/006-key-dispatched.png` |
| `docs/reports/ux-rounds/round-11.md:174` | `/Users/shoemoney/squad-review-round-11/modes/grill/004-submit.png` |
| `docs/reports/ux-rounds/round-11.md:175` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-running-C-c/004-submit.png` |
| `docs/reports/ux-rounds/round-11.md:177` | `/Users/shoemoney/squad-review-round-11/suite/120x36/malformed/007-admit.png` |
| `docs/reports/ux-rounds/round-11.md:179` | `/Users/shoemoney/squad-review-round-11/suite/120x36/chaos-chain/009-default-next-0.png` |
| `docs/reports/ux-rounds/round-11.md:182` | `/Users/shoemoney/squad-review-round-11/panels/80x24/014-status.png` |
| `docs/reports/ux-rounds/round-11.md:183` | `/Users/shoemoney/squad-review-round-11/panels/120x36/014-status.png` |
| `docs/reports/ux-rounds/round-11.md:185` | `/Users/shoemoney/squad-review-round-11/suite/120x36/one-member/004-submit.png` |
| `docs/reports/ux-rounds/round-11.md:186` | `/Users/shoemoney/squad-review-round-11/panels/80x24/019-members.png` |
| `docs/reports/ux-rounds/round-11.md:187` | `/Users/shoemoney/squad-review-round-11/panels/120x36/019-members.png` |
| `docs/reports/ux-rounds/round-11.md:188` | `/Users/shoemoney/squad-review-round-11/panels/80x24/019-members.png` |
| `docs/reports/ux-rounds/round-11.md:189` | `/Users/shoemoney/squad-review-round-11/panels/120x36/019-members.png` |
| `docs/reports/ux-rounds/round-11.md:190` | `/Users/shoemoney/squad-review-round-11/panels/80x24/029-palette.png` |
| `docs/reports/ux-rounds/round-11.md:191` | `/Users/shoemoney/squad-review-round-11/panels/120x36/029-palette.png` |
| `docs/reports/ux-rounds/round-11.md:198` | `/Users/shoemoney/squad-review-round-11/modes/forecast/002-chat.png` |
| `docs/reports/ux-rounds/round-11.md:199` | `/Users/shoemoney/squad-review-round-11/panels/120x36/001-input.png` |
| `docs/reports/ux-rounds/round-11.md:200` | `/Users/shoemoney/squad-review-round-11/panels/80x24/034-search.png` |
| `docs/reports/ux-rounds/round-11.md:201` | `/Users/shoemoney/squad-review-round-11/panels/120x36/034-search.png` |
| `docs/reports/ux-rounds/round-11.md:202` | `/Users/shoemoney/squad-review-round-11/zero-models/001-input.png` |
| `docs/reports/ux-rounds/round-11.md:203` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-key-Escape/001-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:204` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-consent-q/002-validate.png` |
| `docs/reports/ux-rounds/round-11.md:205` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-consent-q/002-validate.png` |
| `docs/reports/ux-rounds/round-11.md:206` | `/Users/shoemoney/squad-review-round-11/zero-models/001-input.png` |
| `docs/reports/ux-rounds/round-11.md:207` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-key-Escape/001-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:208` | `/Users/shoemoney/squad-review-round-11/zero-models/002-input.png` |
| `docs/reports/ux-rounds/round-11.md:209` | `/Users/shoemoney/squad-review-round-11/suite/120x36/setup-good-key/003-check-good.png` |
| `docs/reports/ux-rounds/round-11.md:210` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-key-Escape/002-key-dispatched.png` |
| `docs/reports/ux-rounds/round-11.md:211` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-key-Escape/002-key-dispatched.png` |
| `docs/reports/ux-rounds/round-11.md:214` | `/Users/shoemoney/squad-review-round-11/panels/80x24/003-submit.png` |
| `docs/reports/ux-rounds/round-11.md:215` | `/Users/shoemoney/squad-review-round-11/panels/120x36/003-submit.png` |
| `docs/reports/ux-rounds/round-11.md:216` | `/Users/shoemoney/squad-review-round-11/panels/80x24/003-submit.png` |
| `docs/reports/ux-rounds/round-11.md:217` | `/Users/shoemoney/squad-review-round-11/panels/120x36/003-submit.png` |
| `docs/reports/ux-rounds/round-11.md:220` | `/Users/shoemoney/squad-review-round-11/suite/80x24/chaos-chain/023-default-leave-reader.png` |
| `docs/reports/ux-rounds/round-11.md:221` | `/Users/shoemoney/squad-review-round-11/suite/120x36/chaos-chain/023-default-leave-reader.png` |
| `docs/reports/ux-rounds/round-11.md:222` | `/Users/shoemoney/squad-review-round-11/variants/80x24-dark/007-tournament.png` |
| `docs/reports/ux-rounds/round-11.md:222` | `/Users/shoemoney/squad-review-round-11/variants/80x24-light/007-tournament.png` |
| `docs/reports/ux-rounds/round-11.md:222` | `/Users/shoemoney/squad-review-round-11/variants/80x24-dracula/007-tournament.png` |
| `docs/reports/ux-rounds/round-11.md:222` | `/Users/shoemoney/squad-review-round-11/variants/80x24-no-color/007-tournament.png` |
| `docs/reports/ux-rounds/round-11.md:223` | `/Users/shoemoney/squad-review-round-11/variants/120x36-dark/007-tournament.png` |
| `docs/reports/ux-rounds/round-11.md:223` | `/Users/shoemoney/squad-review-round-11/variants/120x36-light/007-tournament.png` |
| `docs/reports/ux-rounds/round-11.md:223` | `/Users/shoemoney/squad-review-round-11/variants/120x36-dracula/007-tournament.png` |
| `docs/reports/ux-rounds/round-11.md:223` | `/Users/shoemoney/squad-review-round-11/variants/120x36-no-color/007-tournament.png` |
| `docs/reports/ux-rounds/round-11.md:224` | `/Users/shoemoney/squad-review-round-11/variants/80x24-dark/004-build.png` |
| `docs/reports/ux-rounds/round-11.md:224` | `/Users/shoemoney/squad-review-round-11/variants/80x24-light/004-build.png` |
| `docs/reports/ux-rounds/round-11.md:224` | `/Users/shoemoney/squad-review-round-11/variants/80x24-dracula/004-build.png` |
| `docs/reports/ux-rounds/round-11.md:224` | `/Users/shoemoney/squad-review-round-11/variants/80x24-no-color/004-build.png` |
| `docs/reports/ux-rounds/round-11.md:225` | `/Users/shoemoney/squad-review-round-11/variants/120x36-dark/004-build.png` |
| `docs/reports/ux-rounds/round-11.md:225` | `/Users/shoemoney/squad-review-round-11/variants/120x36-light/004-build.png` |
| `docs/reports/ux-rounds/round-11.md:225` | `/Users/shoemoney/squad-review-round-11/variants/120x36-dracula/004-build.png` |
| `docs/reports/ux-rounds/round-11.md:225` | `/Users/shoemoney/squad-review-round-11/variants/120x36-no-color/004-build.png` |
| `docs/reports/ux-rounds/round-11.md:226` | `/Users/shoemoney/squad-review-round-11/variants/80x24-dark/011-participants.png` |
| `docs/reports/ux-rounds/round-11.md:226` | `/Users/shoemoney/squad-review-round-11/variants/80x24-light/011-participants.png` |
| `docs/reports/ux-rounds/round-11.md:226` | `/Users/shoemoney/squad-review-round-11/variants/80x24-dracula/011-participants.png` |
| `docs/reports/ux-rounds/round-11.md:226` | `/Users/shoemoney/squad-review-round-11/variants/80x24-no-color/011-participants.png` |
| `docs/reports/ux-rounds/round-11.md:227` | `/Users/shoemoney/squad-review-round-11/variants/120x36-dark/011-participants.png` |
| `docs/reports/ux-rounds/round-11.md:227` | `/Users/shoemoney/squad-review-round-11/variants/120x36-light/011-participants.png` |
| `docs/reports/ux-rounds/round-11.md:227` | `/Users/shoemoney/squad-review-round-11/variants/120x36-dracula/011-participants.png` |
| `docs/reports/ux-rounds/round-11.md:227` | `/Users/shoemoney/squad-review-round-11/variants/120x36-no-color/011-participants.png` |
| `docs/reports/ux-rounds/round-11.md:330` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-root-F1/002-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:330` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-root-F1/004-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:331` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-submenu-F1/003-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:331` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-submenu-F1/005-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:332` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-input-F1/004-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:332` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-input-F1/006-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:333` | `/Users/shoemoney/squad-review-round-11/repaired-remaining/80x24/key-participants-F1/006-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:333` | `/Users/shoemoney/squad-review-round-11/repaired-remaining/80x24/key-participants-F1/008-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:334` | `/Users/shoemoney/squad-review-round-11/repaired-cases/80x24/key-running-F1/005-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:334` | `/Users/shoemoney/squad-review-round-11/repaired-cases/80x24/key-running-F1/007-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:335` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-result-F1/006-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:335` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-result-F1/008-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:336` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-reader-F1/007-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:336` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-reader-F1/009-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:337` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-failure-F1/006-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:337` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-failure-F1/008-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:338` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-help-F1/003-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:338` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-help-F1/005-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:339` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-palette-F1/003-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:339` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-palette-F1/005-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:340` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-theme-F1/005-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:340` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-theme-F1/007-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:341` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-key-F1/001-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:341` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-key-F1/003-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:342` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-consent-F1/003-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:342` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-consent-F1/005-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:343` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-picker-F1/004-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:343` | `/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-picker-F1/006-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:344` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-root-F1/002-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:344` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-root-F1/004-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:345` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-submenu-F1/003-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:345` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-submenu-F1/005-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:346` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-input-F1/004-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:346` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-input-F1/006-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:347` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-participants-F1/006-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:347` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-participants-F1/008-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:348` | `/Users/shoemoney/squad-review-round-11/repaired-cases/120x36/key-running-F1/005-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:348` | `/Users/shoemoney/squad-review-round-11/repaired-cases/120x36/key-running-F1/007-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:349` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-result-F1/006-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:349` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-result-F1/008-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:350` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-reader-F1/007-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:350` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-reader-F1/009-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:351` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-failure-F1/006-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:351` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-failure-F1/008-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:352` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-help-F1/003-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:352` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-help-F1/005-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:353` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-palette-F1/003-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:353` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-palette-F1/005-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:354` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-theme-F1/005-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:354` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-theme-F1/007-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:355` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-key-F1/001-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:355` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-key-F1/003-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:356` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-consent-F1/003-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:356` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-consent-F1/005-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:357` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-picker-F1/004-before-key.png` |
| `docs/reports/ux-rounds/round-11.md:357` | `/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-picker-F1/006-after-key.png` |
| `docs/reports/ux-rounds/round-11.md:384` | `/Users/shoemoney/squad-review-round-11/suite/80x24/no-judge/005-no-judge-recovery.png` |
| `docs/reports/ux-rounds/round-11.md:385` | `/Users/shoemoney/squad-review-round-11/suite/80x24/one-member/005-one-member-recovery.png` |
| `docs/reports/ux-rounds/round-11.md:386` | `/Users/shoemoney/squad-review-round-11/suite/80x24/malformed/005-decision.png` |
| `docs/reports/ux-rounds/round-11.md:386` | `/Users/shoemoney/squad-review-round-11/suite/80x24/malformed/009-decision.png` |
| `docs/reports/ux-rounds/round-11.md:387` | `/Users/shoemoney/squad-review-round-11/suite/80x24/setup-all-fail/004-model-picker.png` |
| `docs/reports/ux-rounds/round-11.md:388` | `/Users/shoemoney/squad-review-round-11/suite/80x24/paid-scan/004-paid-consent.png` |
| `docs/reports/ux-rounds/round-11.md:389` | `/Users/shoemoney/squad-review-round-11/suite/80x24/save-repair/005-decision.png` |
| `docs/reports/ux-rounds/round-11.md:390` | `/Users/shoemoney/squad-review-round-11/suite/80x24/save-repair/010-save-recovered.png` |
| `docs/reports/ux-rounds/round-11.md:394` | `/Users/shoemoney/squad-review-round-11/suite/80x24/setup-no-key/003-missing-credential-recovery.png` |
| `docs/reports/ux-rounds/round-11.md:395` | `/Users/shoemoney/squad-review-round-11/suite/80x24/setup-bad-key/004-rejected-credential.png` |
| `docs/reports/ux-rounds/round-11.md:409` | `/Users/shoemoney/squad-review-round-11/faults/partial-stream/005-outcome.png` |
| `docs/reports/ux-rounds/round-11.md:409` | `/Users/shoemoney/squad-review-round-11/faults/partial-stream/006-outcome-F1.png` |
| `docs/reports/ux-rounds/round-11.md:410` | `/Users/shoemoney/squad-review-round-11/faults/judge-429/005-outcome.png` |
| `docs/reports/ux-rounds/round-11.md:410` | `/Users/shoemoney/squad-review-round-11/faults/judge-429/006-outcome-F1.png` |
| `docs/reports/ux-rounds/round-11.md:411` | `/Users/shoemoney/squad-review-round-11/faults/attack-degraded/005-outcome.png` |
| `docs/reports/ux-rounds/round-11.md:411` | `/Users/shoemoney/squad-review-round-11/faults/attack-degraded/006-outcome-F1.png` |
| `docs/reports/ux-rounds/round-11.md:412` | `/Users/shoemoney/squad-review-round-11/faults/attack-unusable/005-outcome.png` |
| `docs/reports/ux-rounds/round-11.md:412` | `/Users/shoemoney/squad-review-round-11/faults/attack-unusable/006-outcome-F1.png` |
| `docs/reports/ux-rounds/round-3.md:32` | `/tmp/squad-ux-round3/journey/first-run.cast` |
| `docs/reports/ux-rounds/round-3.md:32` | `/tmp/squad-ux-round3/journey/sessions.txt` |
| `docs/reports/ux-rounds/round-3.md:32` | `/tmp/squad-ux-round3/journey/resumed.txt` |
| `docs/reports/ux-rounds/round-3.md:74` | `/tmp/squad-ux-round3/journey/debate-title-live.txt` |
| `docs/reports/ux-rounds/round-3.md:99` | `/tmp/squad-ux-round3/compact/readback-finish.txt` |
| `docs/reports/ux-rounds/round-3.md:99` | `/tmp/squad-ux-round3/compact/debug-finish.txt` |
| `docs/reports/ux-rounds/round-3.md:99` | `/tmp/squad-ux-round3/human/bass_ackwards_prd-finish.txt` |
| `docs/reports/ux-rounds/round-3.md:99` | `/tmp/squad-ux-round3/humanbar/completed.txt` |
| `docs/reports/ux-rounds/round-3.md:119` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/session.rs` |
| `docs/reports/ux-rounds/round-3.md:119` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/composed.rs` |
| `docs/reports/ux-rounds/round-3.md:119` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/widgets/contest_status.rs` |
| `docs/reports/ux-rounds/round-3.md:119` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/app.rs` |
| `docs/reports/ux-rounds/round-3.md:125` | `/tmp/squad-ux-round3/sweep120/forecast-progress-help.txt` |
| `docs/reports/ux-rounds/round-3.md:125` | `/tmp/squad-ux-round3/sweep120/survey-progress-help.txt` |
| `docs/reports/ux-rounds/round-3.md:125` | `/tmp/squad-ux-round3/journey/finish-help.txt` |
| `docs/reports/ux-rounds/round-3.md:143` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/app.rs` |
| `docs/reports/ux-rounds/round-3.md:143` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/widgets/help.rs` |
| `docs/reports/ux-rounds/round-3.md:143` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/help/content/errors.rs` |
| `docs/reports/ux-rounds/round-3.md:149` | `/tmp/squad-ux-round3/quote-isolation/quote.txt` |
| `docs/reports/ux-rounds/round-3.md:149` | `/tmp/squad-ux-round3/quote-isolation/typing-after-quote.txt` |
| `docs/reports/ux-rounds/round-3.md:160` | `/tmp/squad-ux-round3/lastkeys/models-q.txt` |
| `docs/reports/ux-rounds/round-3.md:160` | `/tmp/squad-ux-round3/lastkeys/debug-tab.txt` |
| `docs/reports/ux-rounds/round-3.md:166` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/app.rs` |
| `docs/reports/ux-rounds/round-3.md:166` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/actions.rs` |
| `docs/reports/ux-rounds/round-3.md:172` | `/tmp/squad-ux-round3/xterm-comparison-corrected.png` |
| `docs/reports/ux-rounds/round-3.md:178` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/theme.rs` |
| `docs/reports/ux-rounds/round-3.md:178` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/fx/palette.rs` |
| `docs/reports/ux-rounds/round-3.md:178` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/ui.rs` |
| `docs/reports/ux-rounds/round-3.md:184` | `/tmp/squad-ux-round3/one-member-offline/selected.txt` |
| `docs/reports/ux-rounds/round-3.md:184` | `/tmp/squad-ux-round3/auth/reply-focused.txt` |
| `docs/reports/ux-rounds/round-3.md:190` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/app.rs` |
| `docs/reports/ux-rounds/round-3.md:190` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/session.rs` |
| `docs/reports/ux-rounds/round-3.md:190` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/ui.rs` |
| `docs/reports/ux-rounds/round-3.md:196` | `/tmp/squad-ux-round3/human/debug-human-help-0.txt` |
| `docs/reports/ux-rounds/round-3.md:196` | `/tmp/squad-ux-round3/human/readback-human-help-0.txt` |
| `docs/reports/ux-rounds/round-3.md:202` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/widgets/help.rs` |
| `docs/reports/ux-rounds/round-3.md:202` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/help/content/room.rs` |
| `docs/reports/ux-rounds/round-3.md:208` | `/tmp/squad-ux-round3/kitty-newline.png` |
| `docs/reports/ux-rounds/round-3.md:208` | `/tmp/squad-ux-round3/kitty-newline.txt` |
| `docs/reports/ux-rounds/round-3.md:220` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/layout.rs` |
| `docs/reports/ux-rounds/round-3.md:220` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/widgets/input.rs` |
| `docs/reports/ux-rounds/round-3.md:220` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/ui.rs` |
| `docs/reports/ux-rounds/round-3.md:226` | `/tmp/squad-ux-round3/journey/home/which-database-fits-1.md` |
| `docs/reports/ux-rounds/round-3.md:226` | `/tmp/squad-ux-round3/stopped/home/will-the-project-lau-partial-1.md` |
| `docs/reports/ux-rounds/round-3.md:232` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/save.rs` |
| `docs/reports/ux-rounds/round-3.md:232` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-core/src/export/mod.rs` |
| `docs/reports/ux-rounds/round-3.md:238` | `/tmp/squad-ux-round3/compact/rank-finish.txt` |
| `docs/reports/ux-rounds/round-3.md:238` | `/tmp/squad-ux-round3/kitty-rank.png` |
| `docs/reports/ux-rounds/round-3.md:249` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/composed.rs` |
| `docs/reports/ux-rounds/round-3.md:249` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/widgets/contest_status.rs` |
| `docs/reports/ux-rounds/round-3.md:255` | `/tmp/squad-ux-round3/keys/unlisted-C-r.txt` |
| `docs/reports/ux-rounds/round-3.md:255` | `/tmp/squad-ux-round3/kitty-wheel.txt` |
| `docs/reports/ux-rounds/round-3.md:255` | `/tmp/squad-ux-round3/kitty-click.txt` |
| `docs/reports/ux-rounds/round-3.md:261` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/app.rs` |
| `docs/reports/ux-rounds/round-3.md:261` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/help/bindings.rs` |
| `docs/reports/ux-rounds/round-3.md:261` | `/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/input_events.rs` |
| `docs/reports/ux-rounds/round-3.md:310` | `/tmp/squad-ux-round3/retry-safety/double-pending.txt` |
| `docs/reports/ux-rounds/round-3.md:310` | `/tmp/squad-ux-round3/retry-safety/stop-final.txt` |
| `docs/reports/ux-rounds/round-3.md:314` | `/tmp/squad-ux-round3/catalog/pty-output.txt` |
| `docs/reports/ux-rounds/round-3.md:385` | `/tmp/squad-ux-round3/kitty-newline.png` |
| `docs/reports/ux-rounds/round-3.md:386` | `/tmp/squad-ux-round3/kitty-rank.png` |
| `docs/reports/ux-rounds/round-3.md:387` | `/tmp/squad-ux-round3/kitty-truecolor.png` |
| `docs/reports/ux-rounds/round-3.md:387` | `/tmp/squad-ux-round3/kitty-truecolor.ansi` |
| `docs/reports/ux-rounds/round-3.md:388` | `/tmp/squad-ux-round3/xterm-comparison-corrected.png` |
| `docs/reports/ux-rounds/round-3.md:389` | `/tmp/squad-ux-round3/xterm-no-color.png` |
| `docs/reports/ux-rounds/round-3.md:389` | `/tmp/squad-ux-round3/no-color/no-color-complete.txt` |
| `docs/reports/ux-rounds/round-3.md:411` | `/tmp/squad-ux-round3/compact/top-scrolling.txt` |
| `docs/reports/ux-rounds/round-3.md:413` | `/tmp/squad-ux-round3/compact/long-resume.txt` |
| `docs/reports/v0.6.0-review/README.md:49` | `/tmp/squad-review-soak-before/summary.json` |
| `docs/reports/v0.6.0-review/README.md:49` | `/tmp/squad-review-soak-after/summary.json` |
| `docs/reports/v0.6.0-review/README.md:49` | `/tmp/squad-review-soak-before/timeline.tsv` |
| `docs/reports/v0.6.0-review/README.md:49` | `/tmp/squad-review-soak-after/timeline.tsv` |
| `docs/reports/v0.6.0-review/README.md:49` | `/tmp/squad-review-soak-comparison.html` |
| `docs/reports/v0.8.0-chain-c/report.md:68` | `/tmp/chain-c-full-gate.log` |
| `docs/reports/v0.8.0-chain-c/report.md:69` | `/tmp/chain-c-final-focused.log` |
| `docs/reports/v0.8.0-chain-c/report.md:70` | `/tmp/chain-c-onramp-isolated.log` |

## 🧩 Whole-repository Mermaid rendering

Every fenced Mermaid block was extracted to `/var/tmp/squad-doc-audit/` and rendered using `nice -n 15 npx -y @mermaid-js/mermaid-cli@11`. The first browser attempt failed with `net::ERR_ACCESS_DENIED` because Snap Chromium could not open npm's hidden directory. Rendering then used the installed non-Snap Chrome with this configuration:

```json
{"executablePath":"/home/shoemoney/.cache/puppeteer/chrome/linux-158.0.8127.88/chrome-linux64/chrome","headless":"new","args":["--no-sandbox"]}
```

| File | Mermaid fence line | Result |
|---|---|---|
| `PRD.md` | 83 | PASS |
| `README.md` | 75 | PASS |
| `README.md` | 87 | PASS |
| `README.md` | 98 | PASS |
| `README.md` | 322 | PASS |
| `crates/squad-cli/INTEGRATION.md` | 7 | PASS |
| `crates/squad-protocol/CONTRACT.md` | 7 | PASS |
| `crates/squad-protocol/src/parser/PARSER.md` | 7 | PASS |
| `crates/squad-tui/README.md` | 7 | PASS |
| `docs/ci.md` | 20 | PASS |
| `docs/demo.md` | 7 | PASS |
| `docs/demo/walkthrough.md` | 7 | PASS |
| `docs/performance.md` | 7 | PASS |
| `docs/prompt-pack.md` | 7 | PASS |
| `docs/release-checklist.md` | 7 | PASS |

All 15 blocks rendered to SVG. The CI graph, guided demo path and crate layering also rendered to PNG and were visually inspected for complete labels and legible connections. No participant is named `Box`. No broken Mermaid block was found in another owner's files.

## ✅ Checks and remaining integration work

- ✅ `python3 -m unittest discover -s scripts/demo -p 'test_*.py' -v`: 15 script contract checks passed, without provider traffic.
- ✅ Markdown destination and heading-anchor scan completed; outstanding targets are enumerated above.
- ✅ Mermaid CLI 11: every block rendered; three PNGs visually inspected.
- ✅ `git diff --check`: passed.
- ✅ Fixture payloads match their pre-edit Git contents.
- ⏳ Root ROADMAP forward links remain unresolved until the other worker's file is integrated.
- ⏳ Workspace tests, native UI rehearsal and release sign-off were not rerun here.

Documentation checks are verified as named above. Whole-repository link readiness is unverified pending integration and historical artifact handling.
