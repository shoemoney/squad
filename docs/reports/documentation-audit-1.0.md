> 📚 Documentation audit record (2026-12-03); describes the project as it was then. For current guidance see [CI](../ci.md), [the demo walkthrough](../demo/walkthrough.md) and [the release checklist](../release-checklist.md).

# 📚 Remaining Markdown release audit

Scope: the tracked output of `git ls-files '*.md'`, excluding the ownership list supplied for this pass. The inventory below includes the explicit parser-notes exception. All edits are Markdown within that scope. No workspace build, Rust suite, provider call, image recording, tag or main-branch push was performed.

## 🧾 Inventory and classification

The original filtered inventory contained 94 files. `crates/squad-protocol/src/parser/PARSER.md` is the additional explicitly assigned exception: repository searches found no `PARSER.md` reference or `include_str!` inclusion, so it was safe to edit as documentation. Other Markdown under crate `src/` and `prompts/` stayed excluded.

| File | Kind | Record date / treatment |
|---|---|---|
| [`PRD.md`](../../PRD.md) | dated record | 2026-11-24; historical banner |
| [`blog/2026-11-24-three-reviews-said-no.md`](../../blog/2026-11-24-three-reviews-said-no.md) | dated record | 2026-11-24; historical banner |
| [`blog/2026-11-25-the-bottleneck-moved.md`](../../blog/2026-11-25-the-bottleneck-moved.md) | dated record | 2026-11-25; historical banner |
| [`crates/squad-cli/INTEGRATION.md`](../../crates/squad-cli/INTEGRATION.md) | living | Source-backed guide or fixture index |
| [`crates/squad-core/tests/fixtures/live_modes/README.md`](../../crates/squad-core/tests/fixtures/live_modes/README.md) | living | Source-backed guide or fixture index |
| [`crates/squad-core/tests/fixtures/results/README.md`](../../crates/squad-core/tests/fixtures/results/README.md) | living | Source-backed guide or fixture index |
| [`crates/squad-core/tests/fixtures/results/bass_ackwards_prd.failed.md`](../../crates/squad-core/tests/fixtures/results/bass_ackwards_prd.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/bass_ackwards_prd.healthy.md`](../../crates/squad-core/tests/fixtures/results/bass_ackwards_prd.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/blow_it_up.failed.md`](../../crates/squad-core/tests/fixtures/results/blow_it_up.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/blow_it_up.healthy.md`](../../crates/squad-core/tests/fixtures/results/blow_it_up.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/census.failed.md`](../../crates/squad-core/tests/fixtures/results/census.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/census.healthy.md`](../../crates/squad-core/tests/fixtures/results/census.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/crosscheck.failed.md`](../../crates/squad-core/tests/fixtures/results/crosscheck.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/crosscheck.healthy.md`](../../crates/squad-core/tests/fixtures/results/crosscheck.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/debate.failed.md`](../../crates/squad-core/tests/fixtures/results/debate.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/debate.healthy.md`](../../crates/squad-core/tests/fixtures/results/debate.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/debug.failed.md`](../../crates/squad-core/tests/fixtures/results/debug.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/debug.healthy.md`](../../crates/squad-core/tests/fixtures/results/debug.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/decide.failed.md`](../../crates/squad-core/tests/fixtures/results/decide.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/decide.healthy.md`](../../crates/squad-core/tests/fixtures/results/decide.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/forecast.failed.md`](../../crates/squad-core/tests/fixtures/results/forecast.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/forecast.healthy.md`](../../crates/squad-core/tests/fixtures/results/forecast.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/forge.failed.md`](../../crates/squad-core/tests/fixtures/results/forge.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/forge.healthy.md`](../../crates/squad-core/tests/fixtures/results/forge.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/grill.failed.md`](../../crates/squad-core/tests/fixtures/results/grill.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/grill.healthy.md`](../../crates/squad-core/tests/fixtures/results/grill.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/negative_nancy.failed.md`](../../crates/squad-core/tests/fixtures/results/negative_nancy.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/negative_nancy.healthy.md`](../../crates/squad-core/tests/fixtures/results/negative_nancy.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/negotiate.failed.md`](../../crates/squad-core/tests/fixtures/results/negotiate.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/negotiate.healthy.md`](../../crates/squad-core/tests/fixtures/results/negotiate.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/probe.failed.md`](../../crates/squad-core/tests/fixtures/results/probe.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/probe.healthy.md`](../../crates/squad-core/tests/fixtures/results/probe.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/rank.failed.md`](../../crates/squad-core/tests/fixtures/results/rank.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/rank.healthy.md`](../../crates/squad-core/tests/fixtures/results/rank.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/readback.failed.md`](../../crates/squad-core/tests/fixtures/results/readback.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/readback.healthy.md`](../../crates/squad-core/tests/fixtures/results/readback.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/survey.failed.md`](../../crates/squad-core/tests/fixtures/results/survey.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/survey.healthy.md`](../../crates/squad-core/tests/fixtures/results/survey.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/tournament.failed.md`](../../crates/squad-core/tests/fixtures/results/tournament.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/tournament.healthy.md`](../../crates/squad-core/tests/fixtures/results/tournament.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/trace.failed.md`](../../crates/squad-core/tests/fixtures/results/trace.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/trace.healthy.md`](../../crates/squad-core/tests/fixtures/results/trace.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/tune.failed.md`](../../crates/squad-core/tests/fixtures/results/tune.failed.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-core/tests/fixtures/results/tune.healthy.md`](../../crates/squad-core/tests/fixtures/results/tune.healthy.md) | dated record | 2026-12-02 (last committed fixture revision); bytes preserved |
| [`crates/squad-protocol/CONTRACT.md`](../../crates/squad-protocol/CONTRACT.md) | living | Source-backed guide or fixture index |
| [`crates/squad-tui/README.md`](../../crates/squad-tui/README.md) | living | Source-backed guide or fixture index |
| [`crates/squad-tui/docs/design-review-2026-11-25.md`](../../crates/squad-tui/docs/design-review-2026-11-25.md) | dated record | 2026-11-25; historical banner |
| [`crates/squad-tui/docs/design-review-r3-2026-11-25.md`](../../crates/squad-tui/docs/design-review-r3-2026-11-25.md) | dated record | 2026-11-25; historical banner |
| [`crates/squad-tui/tests/fixtures/demo-c/README.md`](../../crates/squad-tui/tests/fixtures/demo-c/README.md) | living | Source-backed guide or fixture index |
| [`crates/squad-tui/tests/text_safety_report.md`](../../crates/squad-tui/tests/text_safety_report.md) | dated record | 2026-12-02; historical banner |
| [`docs/ci-wait-audit.md`](../ci-wait-audit.md) | dated record | 2026-11-30; historical banner |
| [`docs/ci.md`](../ci.md) | living | Source-backed guide or fixture index |
| [`docs/crosscheck-implementation.md`](../crosscheck-implementation.md) | dated record | 2026-11-25; historical banner |
| [`docs/demo.md`](../demo.md) | living | Source-backed guide or fixture index |
| [`docs/demo/captures/README.md`](../demo/captures/README.md) | dated record | 2026-12-02; historical banner |
| [`docs/demo/captures/chain-100x30/index.md`](../demo/captures/chain-100x30/index.md) | dated record | 2026-12-02; historical banner |
| [`docs/demo/captures/chain-120x36/index.md`](../demo/captures/chain-120x36/index.md) | dated record | 2026-12-02; historical banner |
| [`docs/demo/captures/setup-100x30/index.md`](../demo/captures/setup-100x30/index.md) | dated record | 2026-12-02; historical banner |
| [`docs/demo/captures/setup-120x36/index.md`](../demo/captures/setup-120x36/index.md) | dated record | 2026-12-02; historical banner |
| [`docs/demo/report.md`](../demo/report.md) | living | Source-backed guide or fixture index |
| [`docs/demo/walkthrough.md`](../demo/walkthrough.md) | living | Source-backed guide or fixture index |
| [`docs/grill-implementation-status.md`](../grill-implementation-status.md) | dated record | 2026-11-25; historical banner |
| [`docs/investigations/barrier-replay-race.md`](../investigations/barrier-replay-race.md) | dated record | 2026-11-30; historical banner |
| [`docs/investigations/rejected-96e5ace-integration.md`](../investigations/rejected-96e5ace-integration.md) | dated record | 2026-11-30; historical banner |
| [`docs/investigations/rejected-gate-todo-cycle.md`](../investigations/rejected-gate-todo-cycle.md) | dated record | 2026-11-30; historical banner |
| [`docs/live-smoke-2026-11-25.md`](../live-smoke-2026-11-25.md) | dated record | 2026-11-25; historical banner |
| [`docs/live-smoke-2026-11-26-v0.2.0.md`](../live-smoke-2026-11-26-v0.2.0.md) | dated record | 2026-11-26; historical banner |
| [`docs/live-smoke-2026-11-27-debug.md`](../live-smoke-2026-11-27-debug.md) | dated record | 2026-11-27; historical banner |
| [`docs/live-smoke-2026-11-27-v0.2.0.md`](../live-smoke-2026-11-27-v0.2.0.md) | dated record | 2026-11-27; historical banner |
| [`docs/media/v0.8.0/README-swap.md`](../media/v0.8.0/README-swap.md) | dated record | 2026-12-02; historical banner |
| [`docs/media/v0.8.0/captions.md`](../media/v0.8.0/captions.md) | dated record | 2026-12-02; historical banner |
| [`docs/media/v0.8.0/recording-pipeline.md`](../media/v0.8.0/recording-pipeline.md) | dated record | 2026-12-02; historical banner |
| [`docs/media/v0.9.0/evidence/chain/saved-report.md`](../media/v0.9.0/evidence/chain/saved-report.md) | dated record | 2026-12-03; historical banner |
| [`docs/media/v0.9.0/index.md`](../media/v0.9.0/index.md) | dated record | 2026-12-03; historical banner |
| [`docs/media/v0.9.0/recording-pipeline.md`](../media/v0.9.0/recording-pipeline.md) | dated record | 2026-12-02; historical banner |
| [`docs/milestones/M0.md`](../milestones/M0.md) | dated record | 2026-11-26; historical banner |
| [`docs/milestones/M3.md`](../milestones/M3.md) | dated record | 2026-11-26; historical banner |
| [`docs/performance.md`](../performance.md) | living | Source-backed guide or fixture index |
| [`docs/plans/after-v1-todo.md`](../plans/after-v1-todo.md) | dated record | 2026-12-01; historical banner |
| [`docs/plans/v0.7.0-on-ramp.md`](../plans/v0.7.0-on-ramp.md) | dated record | 2026-11-30; historical banner |
| [`docs/plans/v0.8.0-guided.md`](../plans/v0.8.0-guided.md) | dated record | 2026-12-01; historical banner |
| [`docs/plans/v0.8.0-mcp-research.md`](../plans/v0.8.0-mcp-research.md) | dated record | 2026-07-28; historical banner |
| [`docs/prompt-pack.md`](../prompt-pack.md) | living | Source-backed guide or fixture index |
| [`docs/release-checklist.md`](../release-checklist.md) | living | Source-backed guide or fixture index |
| [`docs/review-kit/README.md`](../review-kit/README.md) | dated record | 2026-12-02; historical banner |
| [`docs/review-kit/contrast.md`](../review-kit/contrast.md) | dated record | 2026-12-01; historical banner |
| [`docs/review-kit/findings.md`](../review-kit/findings.md) | dated record | 2026-12-01; historical banner |
| [`docs/review-kit/fixtures/result-32k.md`](../review-kit/fixtures/result-32k.md) | dated record | 2026-12-01 (last committed fixture revision); bytes preserved |
| [`docs/review-kit/fixtures/result-64k.md`](../review-kit/fixtures/result-64k.md) | dated record | 2026-12-01 (last committed fixture revision); bytes preserved |
| [`docs/review-kit/fixtures/result-74k.md`](../review-kit/fixtures/result-74k.md) | dated record | 2026-12-01 (last committed fixture revision); bytes preserved |
| [`docs/review-kit/v2/README.md`](../review-kit/v2/README.md) | dated record | 2026-12-02; historical banner |
| [`docs/review-kit/v3/report.md`](../review-kit/v3/report.md) | dated record | 2026-12-02; historical banner |
| [`docs/review-kit/v3/sample-index.md`](../review-kit/v3/sample-index.md) | dated record | 2026-12-02; historical banner |
| [`scripts/no-panics-audit/README.md`](../../scripts/no-panics-audit/README.md) | living | Source-backed guide or fixture index |
| [`crates/squad-protocol/src/parser/PARSER.md`](../../crates/squad-protocol/src/parser/PARSER.md) | living | Source-backed guide or fixture index |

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

## 🔗 Follow-up link repair and report relocation (2026-12-03)

This follow-up supersedes the earlier link-readiness summary above. The audit has moved from the docs root into `docs/reports/`; its own relative links have been rebased.

The pre-edit whole-repository scan found 224 broken local destinations: 15 required ROADMAP forward links and 209 missing artifact links in other owners' files. Eligibility was checked after fetching origin, using `git log v0.9.0-beta.1..<branch> -- <file>` for every remote branch with a nonempty `v0.9.0-beta.1..<branch>` commit range. This conservative check includes divergent remote ranges, rather than assuming an old branch is inactive.

| File | Decision | Evidence |
|---|---|---|
| `docs/reports/v0.6.0-review/README.md` | Repaired five broken links only | No touching commit in any checked range; the exact before/after soak artifacts and comparison were not retained in the repository |
| `docs/reports/v0.8.0-chain-c/report.md` | Repaired three broken links only | No touching commit in any checked range; none of the named log files exists in the repository |
| `docs/reports/ux-rounds/round-11.md` | Untouched | Commit `718abfbb1` appears after the tag in active ranges, including `origin/docs/ux-round-11` and the current release documentation branches |
| `docs/reports/ux-rounds/round-3.md` | Untouched | Commit `1be690950` appears in `v0.9.0-beta.1..origin/ux/round-3-review` |
| `crates/squad-core/tests/fixtures/results/README.md:3` | Audit reference cannot be retargeted in this follow-up | The follow-up explicitly forbids touching anything under `crates/`; its destination is now `../../../../../docs/reports/documentation-audit-1.0.md` |

Only eligible broken links were changed: each became its original label followed by `(not kept in the repository)`. No other prose in those reports changed. Tracked-path searches found no retained matching runs; unrelated files named `summary.json` or `timeline.tsv` were not substituted as evidence.

The eight repaired destinations were:

- 🔗 `docs/reports/v0.6.0-review/README.md:49`: `/tmp/squad-review-soak-before/summary.json`
- 🔗 `docs/reports/v0.6.0-review/README.md:49`: `/tmp/squad-review-soak-after/summary.json`
- 🔗 `docs/reports/v0.6.0-review/README.md:49`: `/tmp/squad-review-soak-before/timeline.tsv`
- 🔗 `docs/reports/v0.6.0-review/README.md:49`: `/tmp/squad-review-soak-after/timeline.tsv`
- 🔗 `docs/reports/v0.6.0-review/README.md:49`: `/tmp/squad-review-soak-comparison.html`
- 🔗 `docs/reports/v0.8.0-chain-c/report.md:68`: `/tmp/chain-c-full-gate.log`
- 🔗 `docs/reports/v0.8.0-chain-c/report.md:69`: `/tmp/chain-c-final-focused.log`
- 🔗 `docs/reports/v0.8.0-chain-c/report.md:70`: `/tmp/chain-c-onramp-isolated.log`

The remaining blocked artifact links retain the exact file/line/destination inventory in the earlier table. Their source line numbers are unchanged because both blocked files were left untouched. The moved audit's former destination is the additional unresolved crate-index link identified above. Required root ROADMAP links remain unchanged for branch integration.

### 🧾 Remote history snapshot

The following remote refs had nonempty ranges beyond `v0.9.0-beta.1` and were all checked for each of the four affected report files. Absence of a file-touching commit was required before editing.

| Remote ref | Checked head |
|---|---|
| `origin` | `f87199d2139f98fbac1eb714faa3940de77b7be3` |
| `origin/automation/model-catalog` | `4ade8a689f5d4a04f8e73fb4485e423040a2895b` |
| `origin/chore/v1.0.0-release-mechanics` | `508984c581bcd545adf98ca88307ca16a9210e85` |
| `origin/ci/v1.0.0-faster` | `40756c8f12ca9637532a406c46a9552ef793b6b2` |
| `origin/docs/cook-polish-speed` | `a368fc6eca887ee7dcab86794fb8178c3ce188ef` |
| `origin/docs/first-run-gif` | `a1f80d21b3e7a5dc26f29c427630c22789f38a32` |
| `origin/docs/onramp-plan` | `3e03beddfb24b0060d7575d6453d1b5ab5a1d0ad` |
| `origin/docs/onramp-review-r1` | `a1fa9d68cc32602f5db5ec23c9f44e3579cc1624` |
| `origin/docs/plain-mode-review` | `79889dd0568c44eb6be1b0ba0e2354f62ea0e18e` |
| `origin/docs/ux-round-11` | `718abfbb12c9119a0dd6baaa997d07ca4c07be3d` |
| `origin/docs/ux-round-11b` | `185411d78e2ddd4bbb04505a169c395e47a209d5` |
| `origin/docs/ux-round-5-briefs` | `1ee6962c74b540c27a46f75417ae00aa2cfbe7ee` |
| `origin/docs/ux-round-5-find` | `365dea0d673eb7122268b6bdb4d03e7ee627d294` |
| `origin/docs/ux-round-5-journey` | `36c06db335a96df92ef51c9d4a897e533ed92a56` |
| `origin/docs/ux-round-5-look` | `84e18e9b09d1e30c4bc3babcba85331f9771f811` |
| `origin/docs/ux-round-5-recover` | `b12ab19ae673f96cd440c45d073dc913f75d8cd9` |
| `origin/docs/ux-round-5-summary` | `0fcc1df1246494c8a420ce7dbf94dd5f3f0fe531` |
| `origin/docs/v0.8.0-plan` | `078321401413acbf94bdb173bca27ff730d2bcdd` |
| `origin/docs/v0.9.0-demo-walkthrough` | `f93ebb61a6ba9dc2ee835ddfade31991f2679f2d` |
| `origin/docs/v0.9.0-recordings` | `8a18af804c296965abe0e218604e8e1684f5e889` |
| `origin/docs/v1.0.0-final-changelog-audit` | `29caca3cc5b3ed915756d110077d161c5297b29a` |
| `origin/docs/v1.0.0-final-media` | `dd44bcc0d54b8a650c83f9e82ff09ae3a2c1e1dd` |
| `origin/docs/v1.0.0-final-modes` | `8f13bf50244fed65488aef726163f4359aad916a` |
| `origin/docs/v1.0.0-final-readme` | `2b55da834d7d130fe4e7162550376ace73fe4224` |
| `origin/docs/v1.0.0-final-reference` | `1616405b205255e02f8d3059a36ecaff3c644445` |
| `origin/docs/v1.0.0-final-rest` | `203820879e1d43a6f92ec2d930d8d91a3d668eb0` |
| `origin/docs/v1.0.0-final-start` | `c9ac0382a68ab6155b3c26d832078934003e1959` |
| `origin/docs/v1.0.0-readme` | `30cbeb187dbbfa288a8b3a5c5a2b8c848248ddcb` |
| `origin/docs/v1.0.0-updatedocs` | `8ba177fc8385bc8303488eb76a98dedd646c89f6` |
| `origin/feat/quit-and-dump` | `eb25c28e1588a062e779a12e7ebcb0d4a79ac1fd` |
| `origin/feat/v1.0.0-cli-surface` | `932cbe244af5d8958eb1874cdba0cf772249abdd` |
| `origin/feat/v1.0.0-session-rename-delete` | `6c073cf96f78dba471eb6b464284955e9f5556c0` |
| `origin/feat/v1.0.x-linux-arm64` | `95e065f2715fc83685a89dac459f71e7866f494e` |
| `origin/feat/v1.0.x-plain-interactive` | `9df6ef4df48ed0a73c439bd7f189bbab88f0fcfc` |
| `origin/fix/installer-stock-macos-xz` | `6a8ba05de30e5dd3c3159acafd5e5d3a477f9eec` |
| `origin/fix/tui-completed-contests` | `3d22021accdec70fca1ad465e446b81b767259b5` |
| `origin/fix/v0.7.0-review-b-setup` | `2ef5efe74201c56e2d3343f75f2c11d4d7ff9df9` |
| `origin/fix/v0.8.0-polish-d` | `9190913fbb707b620324b5a9b55ac18adda6794f` |
| `origin/fix/v0.8.0-polish-g` | `9b3323f1a6790410d85cb14ee1ce06a4f0c457f2` |
| `origin/fix/v0.9.0-chain-h` | `95cf1ccbcef30ed158978ead137e03cb792368d4` |
| `origin/fix/v0.9.0-installer-acceptance` | `6b73db0854593b9c298d008ccf170e7145beacee` |
| `origin/fix/v0.9.0-no-panics` | `7744e0efb60bae40c7c89c4544c5ed3b1a0aa4d8` |
| `origin/fix/v0.9.0-r10b-flow` | `428b3b5795d43e63ab6a56019618cdce93e51d92` |
| `origin/fix/v0.9.0-r10b-plain` | `f356c6b7fba4aacbeb63c5d784ba41407f199d27` |
| `origin/fix/v0.9.0-r9-writers` | `65bd89df598a343a46570712939f8b0eb53a5fb5` |
| `origin/fix/v1.0.0-demo-release-binary` | `ff0f473620c01f0193487cf63902977ea61d1500` |
| `origin/fix/v1.0.0-first-run-and-attack-recovery` | `e97894622d3b7c52f4189d4a4d683333ac8d1da0` |
| `origin/fix/v1.0.0-live-modes` | `8f616cc614b32969181bdfa7139f2538c29e0e0a` |
| `origin/fix/v1.0.0-live-modes-r2` | `c5db7e0b3994a49beb4663ad2396a2803f68cbc7` |
| `origin/fix/v1.0.0-openrouter-fit` | `43abae8c307ed09a73dd2f288c4403925f060dc4` |
| `origin/fix/v1.0.0-openrouter-fit-r2` | `85f7fcd6d4c7f9ddfe17a04ef375b569ea039bbd` |
| `origin/fix/v1.0.0-prd-quality` | `5343ca92a05421308abf485951cdba5b4266dcbb` |
| `origin/fix/v1.0.0-saved-documents` | `3f77f264d9ae34be740e9b3350d66f62931cd333` |
| `origin/fix/v1.0.0-stock-machine` | `79f3459fccd76980edb96f45f633f9c583de7fb7` |
| `origin/fix/v1.0.0-stock-machine-demo` | `ee8ed45c4e4022992eabddf6af49cdd702907e54` |
| `origin/fix/v1.0.0-tui-expected-failures` | `83e8a65b891eea50640c4c37e76a0b7154e5d4b5` |
| `origin/fix/v1.0.0-tui-last-gaps` | `d913aa811b288a0d5fbd7ae7a082ba2d86857130` |
| `origin/integration-ci-speed` | `73db9b7e74f5f946e0c21a534c84f025689de62c` |
| `origin/integration/v0.7.0-ci` | `339f7216c9f27065a20dafd03066a88e4a5e3424` |
| `origin/integration/v0.8.0-rc1` | `e7988fe09ffc3eacdb0bfbcc94991aae2716806b` |
| `origin/mac-gates` | `0ec229177cdd394df1d2068b236e4828e84dad39` |
| `origin/main` | `f87199d2139f98fbac1eb714faa3940de77b7be3` |
| `origin/perf-research-fx` | `ca6f886aebcc73de8e2ba0103c11be23029d138a` |
| `origin/perf/v1.0.0` | `0f0111c803240f3d72998055ceb5cbbf66c95cd3` |
| `origin/release-1.0.0` | `fbb574f5f91cff68e6a4467a8c462c9611e15ae9` |
| `origin/review/guided-r1-codex` | `8d4a27fc9d7420a26b197864ce442e866f47d947` |
| `origin/review/onramp-r1-codex` | `7853d1711e22ee41389afbe4ae6ed53b819e5222` |
| `origin/review/onramp-r2-codex` | `cc4b221dfe6d72ec9a1e277bc17a61c05e907f1d` |
| `origin/review/onramp-r3-codex` | `5f1c386caa11bd44ca68f60861224c4c9400ff0c` |
| `origin/review/onramp-r4-codex` | `a558388dbd259189fdf9fb1550a6d0fc55043806` |
| `origin/review/polish-r1-codex` | `483a3ecb041a736efc9a154e3c160abd1ceeea4d` |
| `origin/review/readme-r1` | `bfbc3c2409be4b9c2224233a3569b354f3f8716c` |
| `origin/review/readme-r2` | `1c71edc7ea47e9329abeaf63e8600edf997459cc` |
| `origin/review/recordings-r1-codex` | `bfc4b9545c4eae1d0a78b78dc079e3b487fe52b2` |
| `origin/review/recordings-r2-codex` | `eab65e0f621207eaf060cbe86c0fe6d404a7c796` |
| `origin/review/recordings-r3-codex` | `6dbfdde03310dd80860fe2d814be86d1ea86ccd4` |
| `origin/review/recordings-r4-codex` | `d67bb9a09ee372eb3dc989214283e5c3d1d8b9fc` |
| `origin/review/recordings-r5-codex` | `0f42d9e6ebb52ba7123396df7ae485f234326e05` |
| `origin/review/recordings-r6-codex` | `7e773e88adbe0ec266cde8fec9b7f64de03d306e` |
| `origin/review/recordings-r7-codex` | `7d301c2b0a818d42fcad105e873293bd1641cf60` |
| `origin/review/v1.0.0-code` | `d3506f40f220a61525ebae5d7909a0aca5ec9a3e` |
| `origin/review/v1.0.0-readme-render` | `60769359bbf36ca206ca47bc17c7d1c250ee41d5` |
| `origin/test/shoe-tournament-harness` | `036b451c5710a89d6ecbcaf1ce201c89f66c5a74` |
| `origin/test/v0.7.0-real-free-run` | `338fa223b633615a0aa33dbc0763c2463a277b68` |
| `origin/test/v0.9.0-beta-acceptance-linux` | `0b3dedf97b6e8b4d04634a47d69271a27cd146cd` |
| `origin/test/v0.9.0-beta-acceptance-macos` | `80855a11cdf184e1f7bc3c5a9aa1d7dfc55816b6` |
| `origin/test/v1.0.0-e2e-inventory-cli` | `3802b57b40d6693b3e97e182872f0efac46eb11d` |
| `origin/test/v1.0.0-e2e-mcp-data` | `a6a38393ce8defde8326a872a050da65455dee56` |
| `origin/test/v1.0.0-e2e-tui` | `ce054d43cb3030b9e2bb3cd3c3418dcdee04008b` |
| `origin/test/v1.0.0-e2e-tui-a` | `b6e6b875c96e498b9c31267517d0db823ce49937` |
| `origin/test/v1.0.0-e2e-tui-b` | `4d6e34d18c28a3c5727b56c04fbb2b5e82976d21` |
| `origin/test/v1.0.0-e2e-tui-c` | `8e37c389fc157e5785268da298a087dc554ddc0d` |
| `origin/test/v1.0.0-first-run-live` | `225c05835325ea6de2e8cb61719d1f119e887099` |
| `origin/test/v1.0.0-flake-hunt` | `d5c7bcbad268c69c53b8a4fccf2bf80159dc4f31` |
| `origin/test/v1.0.0-live-modes-rerun` | `3f15198c4ab9cf1d722fd9027976bb8e20436c90` |
| `origin/test/v1.0.0-newcomer` | `3ae1d118e4004c042546a4072a896f884cdabcae` |
| `origin/test/v1.0.0-post-release-verify` | `a0b95ed8d653a230f16e0e3e82022276db38c743` |
| `origin/test/v1.0.0-post-release-verify-linux` | `bca7550ed4c9dceae3b585ae9a8a2fe55c8c03a9` |
| `origin/test/v1.0.0-property-tests` | `1badf85c6a8f41c2396cda3fb97e2b4b1b8a20de` |
| `origin/todo/2026-11-28-ci-speed` | `73db9b7e74f5f946e0c21a534c84f025689de62c` |
| `origin/ux/onramp-r3-fixes` | `a7cc48f683ffe5434e01ad1be96ec0ce766ddaf7` |
| `origin/ux/r1-briefs` | `ec1e62edb29067378ed793f1de2cba69be2a93da` |
| `origin/ux/round-1-review` | `9aeb8944c24bfc993a4d20bcc8016513e2930bf8` |
| `origin/ux/round-2-review` | `206bf48e6b2c60691de38c1d359b2615915932cb` |
| `origin/ux/round-3-review` | `1be690950351fcbf9a2058cbf584f7ab6629c1d6` |

### ✅ Follow-up verification

Final whole-repository CommonMark destination and heading-anchor check: **217 broken destinations**, down from **224**. Eight artifact links were repaired; moving the report exposed the one crate-index reference that the explicit crate-edit prohibition prevents fixing. The remaining destinations are 201 artifact links in the two history-blocked reports, 15 expected ROADMAP forward links, and that one crate-index reference. No missing heading anchors were found.

The scan still covers 1,215 tracked Markdown files. The relocation added no Mermaid blocks. `git diff --check` and the narrow-edit comparison passed. No builds, test suites, provider calls or media recordings ran in this follow-up.

Whole-repository link readiness remains unverified; the named scan itself completed successfully.
