# Non-screen panic hardening

Scope: squad-protocol, squad-store, squad-agents, squad-core, and non-screen squad-cli code. The audit started at `feac70b5`; integration `011a8eb0`, `aa4b02e0`, `03885b3e`, `409a17cc` `32708bc0`, `6e26f70d` and `a2440dda` were merged before the workspace gates. Screen code and the wizard were left to their owners.

## Status

The scoped candidate audit is complete. The original Clippy inventory contains 1,720 candidates: **1,463 owned cases classified safe, 245 rewritten owned expressions, and 12 excluded screen-owner expressions**. Rewritten expressions are not independent vulnerability counts. See [the original inventory](no-panics-inventory.json) for per-site invariants and locations.

At final product-source snapshot `f9876758` (integration `a2440dda`), the broader reproducible AST inventory contains **3,929 current expressions: 3,920 reviewed safe, nine excluded screen lifecycle expressions, zero pending, and zero parse errors**. It covers arithmetic, casts, byte/string slicing, bounds methods, binaries/examples and opaque macro bodies beyond the original four Clippy diagnostics. Every current expression has a recorded source invariant in [the source inventory](no-panics-source-inventory.json); per-file hashes identify the exact reviewed source. Counts from the two inventories overlap and must not be added together.

The claim is limited to the owned source paths and input-driven panic classes reviewed here. It does not certify dependencies, excluded screen paths, resource exhaustion, or arbitrary future callers of compatibility APIs. The production guards and boundary/replay regressions make the reviewed invariants enforceable; the scanner is a review aid, not a formal proof.

## Implemented

- Reject invalid or exhausted event/history positions before writes, cache the last admitted commit cursor, reject malformed stored work, state and setup contracts, and report inconsistent Tune candidate/score/rotation data.
- Replace poisoned-lock panics in room, router, worker, rate-limit, resolution and MCP state with lock recovery. A paused room runtime returns an unavailable error.
- Return router thread/runtime creation failures as typed store errors. Reject overflowing saved deadlines with an explicit recovery message, and turn unrepresentable provider Retry-After wakeups into typed deadline failures.
- Use checked daily ledger adjustments, including reservation releases, startup probe settlement and clearing. Reject negative stored usage costs; saturate aggregate counters and call-count bounds. Reject configuration money outside the micro-dollar representation.
- Validate Rank dimensions, endpoints and complete win totals before fitting; check report dimensions before rendering. Preserve existing `design`/`fit`/`aggregate` callers through compatibility helpers while runtime admission/tallying uses `try_design`/`try_fit`/`try_aggregate`.
- Reject malformed mutable JSON provenance containers, missing frozen prompts/models, and malformed Decide/Forge replay references. The known Tune failover jobs-array check was already present at the starting revision; the replacement metadata object now has a shape check too.
- Validate numbered human answers at UTF-8 boundaries, apply choice batches atomically, and check saved note counts.
- Reject malformed PRD proposal arrays, missing rotation participants, empty readback milestone sets and exhausted saved key counters. Forge tallies now reject malformed ballot dimensions/mappings and missing tie seeds before division, scoring and winner selection. Trace provider/blind projections reject scalar or malformed saved containers before mutation. Check Tune/PRD persisted reservation products and totals, pricing call counts and context-size sums. Reject nonpositive saved catalog contexts.
- Preserve raw export evidence when damaged/reordered headings cannot form a valid range. Use a typed MCP error for malformed saved Forge warning arrays. Supply visible fallback diagnostics when a provider omits its message.
- Bound model-derived nickname suffix searches with an ASCII prefix and guaranteed suffix headroom; long/numeric model names cannot create an endless invalid-name search.
- Decode fallback history projections as object maps and reject missing Census input limits/overflowing saved call counts. Check streamed chunk indices and saturate message-size estimates. Reject unsupported typed catalog versions and missing/unknown export scopes with typed errors.
- Fall back to withholding an entire passage when an oversized configured identity pattern exceeds regex limits. Preserve UTF-8 boundaries when restoring quotes. Handle non-Unicode OS arguments without calling the panicking `env::args` iterator.

- Validate saved Crosscheck lens permutations and checked grid versions, Rank tally dimensions/indices/total judgments and retained ballot references, Decide score-proposal objects, and missing Grill/Forecast roster references. Reject damaged event commit-group arithmetic before replay paging or row loading.
- Saturate public mode count helpers and report counters; check saved PRD/Census version increments and Negotiate table numbers. Use checked micro-dollar conversions for saved tournament reservations and integer Census admission comparisons. Reject unrepresentable probe durations before constructing timers, and check Crosscheck/watchdog timestamp extremes.
- Reject non-Unicode MCP report paths before any provider work or JSON serialization, avoiding json!'s panic on Path serialization failure. Existing export repair help now covers this diagnostic.

- Check SQLite unsigned counter bindings and signed lease fences/epochs, human-answer prior versions, backward replay high-water arithmetic, ranking ordinals and storage byte products. Compute execution-deadline validity before updating a claim. Reject negative/oversized stored token limits rather than truncating them to executor u32 values. CLI JSON export validates path encoding before writing, with terminal rendering unchanged.

- Check frozen executor JSON limits/rounds before narrowing them, reject zero saved Negotiate rehearsal rounds, and check ordinal calculation. Saturate Survey count APIs, Census report counts and Tune length budgets; reject exhausted saved Grill rebuild versions. Bound diagnostic clock milliseconds to JSON's unsigned integer range.

- Bound successful non-streaming provider JSON to 16 MiB before parsing; reject non-object roots, invalid UTF-8 and malformed JSON. Oversized Content-Length and streamed-body overflow return a typed provider error with a clear size diagnostic; the extra byte is rejected before appending it.

- Decode saved numeric fields without wrong-type defaults or narrowing casts; validate Tune setup limits and rotation on load. Saturate Negotiate release counts, reject missing cost/jury/member bindings, check forecast sample conversion, and preserve character boundaries in abbreviated saved session IDs.

- Check saved catalog timestamps against signed SQLite and Chrono ranges before any catalog replacement, and reject unrepresentable dollar diagnostics instead of saturating float casts. Preserve the original actionable refusal when diagnostic amounts are damaged.

- Reject unrepresentable saved human-answer versions before replay and provide a fallible restoration API; retain the screen-compatible fail-closed wrapper. Check epochs at commit/dispatch/recovery boundaries, bound executable attempts by kind, and reject negative saved score/model counters.
- Validate live Debate/Tournament versions and progress, and limit saved Debugging/Grill counters before increments. Read-only legacy room projections retain bounded partial evidence while live loaders validate the full contract. Widen Grill answer labels, use numeric fallback labels for excess Readback readings, and widen Grill word-share products.
- Create protocol and CLI session UUIDv7 identities through a clock-bounded constructor with poisoned-lock recovery. Probe receipt settlement and started-call counters now use the checked daily ledger; debate preflight admission compares checked integer micro-dollars.

- Saturate 235 arithmetic expressions in 17 mode budget-bound builders, use saturating bound sums and Tune reservation call products, and refuse contradictory Census continuation counts before writes. Reject out-of-range saved room variables and zero-round Debugging test phases.
- Share the bounded JSON reader with online doctor diagnostics and test malformed/oversized endpoint responses through the CLI binary without credential echo.
- Replace owned direct Chrono `now` calls with a conversion that handles clocks before the Unix epoch. Writer admission and durable commits reject unsupported calendars with a typed configuration error; infallible event/diagnostic APIs use an explicit epoch fallback. Unix local-day conversion now uses a fallible timezone parser with a 1 MiB file cap; invalid TZif offsets cannot reach Chrono's infallible offset conversion. Writer admission rejects unusable timezone settings, and doctor reports `Clock: FAIL`. Windows retains its OS timezone conversion.

- Bound saved Tune run generations, total candidates, champions and finalists; reject contradictory scoring candidate relationships before alphabet-label arithmetic.

- Validate saved PRD setup word limits, participants, exact rotation, models and prompt references before replay; saturate per-source word allowances during allocation. Admission uses the same setup contract.

- Check session-recency timestamp increments before metadata writes, reject invalid/overflowing retained usage totals with `COST_UNKNOWN`, saturate unknown-cost display counts, and check rate-limit wait extensions before updating monotonic deadlines.

- Decode saved Census lens assignments as checked, roster-bounded indexes; reject malformed map shapes and types. Frozen debate model contexts now share the signed/positive row validator, and history bounds use saturating additions.

- Runtime BlowItUp challenge tallying is fallible: reject too many voters, duplicate voter identities, invalid ballot cardinality/evidence and repeated vector votes before aggregation. Checked count narrowing and saturating majority arithmetic preserve the existing exact-half rules; the infallible fixture compatibility helper fails closed.

- Reuse the UTF-8 byte-based history bound in debate admission; tournament prompt word limits now retain their full u32 configuration range instead of narrowing to u16.

- Check model-readiness cache timestamp reads/writes against the calendar range and use checked age subtraction. Damaged cache rows return an actionable error; the screen-compatible cached-readiness projection fails closed.

- Check signed human-request version increments before writes; saved human-step JSON must agree with its durable contest, step, kind and positive version columns. Answer CAS versions use checked SQLite conversion.

## Source review notes

The broader review distinguishes widened arithmetic and bounded ordinals from persisted counters, prices and byte positions. Examples: replay state versions are validated against signed SQLite limits before u64 successors; fixed rosters/round limits bound alphabet labels and mode ordinals; retry counters are private and capped before shifts; UTF-8 offsets come from matched substrings, char/grapheme iterators or checked ranges. Mutable JSON indexing was reviewed separately from total read-only JSON indexing.

Saved Decide labels/options now reject zero/out-of-roster ranks and empty or malformed option lists before rotation. Question-selection replay checks the round domain before narrowing. Survey admission shares the UTF-8 byte history counter; Negotiate call bounds saturate narrowing conversions. Scanner macro fragments can conservatively mistake generic closing tokens for shift arithmetic; these false positives have explicit classifications. No source candidate remains pending.

## Guards

Non-test crate roots deny `clippy::unwrap_used`, `clippy::panic`, `clippy::todo` and `clippy::unimplemented` in the five owned crates and the CLI binary. Existing safe unwraps have function-scoped explanations. The wizard module and vendored font renderer are exempt because they are screen code outside this audit. No TUI lint policy was changed.

The whole non-test squad-store crate also denies `clippy::expect_used` and `clippy::indexing_slicing`. Stored JSON uses getters, mutable objects are checked, and slice patterns/iterators replace unchecked indexing. Human-answer, PRD orchestration and provider SSE modules additionally deny both lints. These latter two lints are not denied throughout every other owned crate; their remaining sites have individual classifications in the inventories. Broadening those two guards further is optional follow-up.

## Validation

- The first full gate against `89df369b` completed with 3,587 passed tests, one failed and 14 ignored. The failure was `squad-store::debugging::mode_snapshot_cascades_with_room_content`: the new snapshot reader unnecessarily required a complete live roster. The reader now validates the round limit needed by its counters while the live setup loader retains full roster/model/prompt validation. The existing failing test was left unchanged; all four Debugging storage tests and 12 malformed-row tests pass. Added cases prove partial historical evidence is readable, live admission still rejects that roster, and 0/7/255/256/u64::MAX/string/null round limits are rejected.
- Integration `a2440dda` merged through `bf888477`, retaining both PRD recovery and the setup/clock guards. The new recovery error fallback propagates unexpected variants instead of invoking `unreachable!`; JSON mutations and selected-option access are fallible, and limit rounding is saturating. Workspace Clippy and all eight PRD route tests passed. Forty newly introduced source candidates received individual classifications; saved-reference normalization is depth-bounded and the typed PRD source lookup is a single hop.
- Protected screen paths still match integration exactly. The updated help audit passes: 747 source sites match 694 approved contracts.

The final required gate **passed** against product source `f9876758` (gate revision `09f410cb`, integration `a2440dda`): formatting, workspace Clippy with `--all-targets -- -D warnings`, and the complete workspace test run all exited successfully. The test summaries report **3,628 passed, zero failed and 14 existing ignored tests** across 411 summaries. The run used `CARGO_BUILD_JOBS=8`, `RUST_TEST_THREADS=8`, the assigned target directory, and all four specified colour/theme variables unset. No assertion, deadline or test multiplier was weakened here. See [the validation receipt](no-panics-gate.json) for the exact command, revisions and log digest.

The source-file hashes still match the reviewed inventory. TUI, wizard, CLI drawing and banner paths match integration exactly. The assigned `$HOME/squad-targets/no-panics` directory was deleted after the last build; no service was stopped and no real provider call was made.

- The final source fixes passed workspace Clippy, both new saved-option/round decoder table tests, all five Decide workflows, three budget-boundary tests and all 16 Survey workflows. Invalid options include scalar/missing/wrong-type/empty arrays; label cases include zero, repeated prefixes, out-of-roster and integer extremes. Round cases include 0, 21, 255, 256, 257, u32::MAX, u64::MAX and wrong types. Existing assertions and deadlines remain unchanged.

- Human-version checks passed workspace Clippy, all 12 malformed-row tests, the signed version-boundary regression and all 16 PRD, seven Debugging and 12 Readback workflows. Corrupted maximum versions return a useful error before any event or state write.

- Store-wide guards passed workspace Clippy and all 11 store unit tests. The affected malformed-row, reader, visibility and event-page targets passed, as did ping unit tests and both readiness onramp tests. New cache tests cover signed timestamp extremes and verify rejected saves leave the saved value unchanged.

- UTF-8/word-limit checks passed workspace Clippy, the Unicode/member-scoped history bound test, all 23 debate-router tests, all three budget-boundary tests, seven tournament deadline tests and 11 jury tests. Word-limit boundaries include u16::MAX, its successor and u32::MAX.

- Challenge replay checks passed workspace Clippy, all four BlowItUp tally tests (including corrupted identities/vector votes/counts) and all 12 BlowItUp workflows. Existing majority and workflow assertions were retained.

- The saved lens/context checkpoint passed workspace Clippy, three saved-count/snapshot tests, both Census continuation/map decoder tests, 12 Census workflows, four contest-engine tests and 23 debate-router tests.

- Integration `32708bc0` merged cleanly through `b7090f29`; formatting, workspace Clippy and all six worker tests passed. Protected screen paths remain unchanged relative to integration.
- Admission roster caps passed Clippy, all 11 Forge and five Decide workflows. One tournament case exceeded its unchanged 15-second deadline during the initial 30-case run; it passed alone in 3.91 seconds. The timezone resolver now caches parsing for one second, removing per-clock-read file parsing while retaining immediate TZ-value changes and correct timestamp/DST projection. All four clock/cache tests and the complete 30-case tournament suite then passed with the same eight test threads and deadlines.


- The session/usage checkpoint passed workspace Clippy, all 32 agent library tests, all 19 session tests and all three cost diagnostic unit tests. Saved recency tests exercise i64::MAX-1 and i64::MAX without changing existing session behavior below the boundary.

- The PRD setup checkpoint passed workspace Clippy, all ten malformed-row tests and all 16 PRD workflows, including reopen/checkpoint and saved-file cases.

- The remaining budget additions/version-conversion checkpoint passed workspace Clippy, all core library tests, overflowing budget bounds, Decide/Grill/Readback workflows and export tests. Readback report counts now clamp instead of narrowing, and repeated blank export lines use a boolean rather than an incrementing counter.

- The timezone/replay checkpoint passed workspace Clippy, all three clock/timezone boundary tests, all nine malformed-row tests, all 13 Tune workflows and all 15 doctor tests. A generated TZif file reproduced the original panic before the fix; the CLI regression now returns a clear error without panic.

- The clock/budget checkpoint passed formatting, workspace Clippy, clock boundary tests, Debugging tallies/replay tests, overflowing Survey/Negotiate budget tests, and all 14 CLI doctor tests. Census continuation and saved-variable checks passed in the preceding focused run.

- The replay/epoch/clock/projection checkpoint passed workspace Clippy, all protocol library tests and Grill contracts, store unit/malformed-row/event replay tests, all 71 core unit tests, and export/Readback/Debugging/Grill prompt/workflow/room-state/clear/tournament deadline/export/jury/workflow suites. The read-only room projection test remains unchanged and passes with partial historical evidence.

- After merging integration `409a17cc`, the required gate passed formatting and workspace Clippy. It was interrupted during test compilation to make the final timestamp/diagnostic fixes; it is not a completed test receipt. Those fixes passed workspace Clippy, both CLI dollar diagnostic tests and the catalog timestamp boundary test. That checkpoint was superseded by the final gate recorded above.

- The saved-count batch passed workspace Clippy, all protocol library tests, store malformed-row tests, cost forecast unit tests, seven CLI error tests, and Tune/Forge/Forecast/Negotiate/Readback/Rank/Decide/Nancy/BlowItUp workflows. A later focused pass covered Census workflows, tournament jury and Negotiate release-count boundaries.

- The non-streaming JSON bounds passed workspace Clippy, all agent library tests, all core library tests with eight runner threads, and all 13 CLI doctor tests. New transport tests cover empty/truncated/scalar/array/invalid-UTF-8 responses, an oversized body and the exact byte boundary.

- After merging integration `03885b3e` through `94503b6d`, workspace Clippy, agent library tests, protocol Grill/Survey/Census and malformed-data tests, and core Grill/Survey workflows passed. The new Negotiate state/ordinal checks passed all 15 workflow tests.
- Default test parallelism caused several Tune cases to exceed their existing 15-second deadlines. An isolated happy-path case passed in 1.56 seconds; an own-process sample showed substantial SQLite allocator-mutex waiting during the concurrent run. Limiting the test runner to eight threads passed all 13 Tune cases with the same deadlines/assertions and their internal concurrency intact. Other services were not stopped. The final gate retains this shared-host runner limit.

The arithmetic/replay batch passed workspace Clippy, all workspace library tests, 305 protocol malformed-data tests, and the focused store/core integration checks except one unchanged 15-second tournament case (`peer_below_quorum_is_labelled_as_judge_fallback`). That case passed independently in 2.70 seconds under its original deadline. No deadline, assertion, retry policy or test multiplier was changed. The subsequent SQLite-counter/token-limit/export-path batch passed workspace Clippy, store unit/replay/lease/visibility checks, the catalog-limit and CLI path unit tests, and that exact tournament recheck.

- 306 protocol integration tests passed, exercising 300 schema-bearing provider/contest structs with empty/truncated JSON, wrong types, invalid UTF-8 and oversized Unicode fields, plus JSON extraction properties and corrupted object containers.
- Targeted core replay tests passed for malformed Rank designs/tallies, missing Tune rotations/scores, oversized identity redaction and Unicode quote restoration.
- Targeted store tests passed for corrupted mode/Tune rows and invalid sequence/history positions.
- Additional unit tests cover ledger overflow/underflow, zero and adjacent micro-dollar admission boundaries, hostile configuration, SSE invalid UTF-8 at every chunk boundary, oversized events and call-count overflow.
- Workspace Clippy with `--all-targets -- -D warnings` passed after the latest Forge/Trace and store/agent changes.
- The independent complete workspace test run finished with one failing target: `squad-tui --test help_coverage`, because the two new MCP diagnostics lacked approved help contracts. Every other target passed. The messages now use the existing export-report repair category, preserving their specific saved-data diagnostics; the two new contracts were added without removing existing contracts or changing any test assertion. The focused `checked_in_audit_covers_the_runtime_help_inventory` test now passes.
- All workspace library tests and the focused protocol, PRD, Forge, Trace, Tune, Forecast, isolation, store visibility/readers and malformed-data tests passed after the latest source changes. The first focused chain stopped only at the help contract assertion just described; its independent recheck passed after routing the diagnostics through the existing repair.
- The exact required gate after merging `aa4b02e0` stopped at `cargo fmt --all --check`: `crates/squad-cli/src/wizard.rs:838` requires formatting. That file belongs to the screen owner and was not changed here. The remainder of the gate was run independently, with the results above.
- Focused regression checks passed for contest watchdog cleanup, raw recovery/fencing, partial Rank exports, all 13 Tune workflow tests under their unchanged deadlines, damaged dispatch rejection, timestamp limits, enormous Retry-After handling and all 30 terminal-state tests.
- Final source-review additions cover export heading reorderings and Unicode, PRD key exhaustion, malformed PRD rotations/proposals, signed reservation products, size/call/context extremes, corrupt Forge warnings, empty diagnostics and hostile model-derived nicknames. The completed focused checks above include these additions.

## Findings for screen owners

The initial non-test library lint inventory observed 459 TUI candidates: 72 unwraps, 94 expects, 3 explicit panic diagnostics and 290 indexing diagnostics. These are candidates, not a claim that every site is reachable. Highest counts were `session.rs` (79), `widgets/preflight.rs` (30), `now_what.rs` (28), `widgets/transcript.rs` (25), `ui_fx.rs` (21), `help/bindings.rs` (20), `theme/data.rs` (18) and `app.rs` (13).

The earlier wizard snapshot had `debate_judge(&picker).expect("valid picker")`; integration has removed that expectation. The current wizard retains `.expect("scan session")` at line 1266. CLI screen lifecycle code also retains startup/session assumptions. These files and drawing paths were not edited. Integration's screen changes were brought in only through the required merge.

An earlier integration introduced the formatter failure at `crates/squad-cli/src/wizard.rs:838` (`observe_setup("setup.scan", ...)` needs multiline formatting). That formatting issue is resolved in the current integration: the latest formatting gate passed. Both committed and working-tree diffs for `squad-tui` and `wizard.rs` against the merged integration revision are empty.

The existing CLI output/drawing module was read without modification. Its generic `Output::record(Value)` assumes an object; current CLI call sites construct objects. No claim is made about arbitrary external callers or future drawing changes.

Screen-owner follow-up: historical read-only snapshots may contain partial tournament rosters or a Grill turn between floor entries. Screen consumers must keep their existing defensive access to these projections; live execution now validates them separately. The existing `restore_pending_human` screen API restores no editable step for damaged evidence; `try_restore_pending_human` exposes the typed diagnostic, and persisted event replay already rejects that evidence before screen consumption.

Screen-owner follow-up: direct Chrono `Utc::now`/`Local::now` calls in TUI/wizard code retain the dependency's pre-epoch-clock panic. Those files were not edited.
