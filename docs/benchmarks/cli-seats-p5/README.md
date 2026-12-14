# Phase 5: Gemini and Qwen

## Supported Gemini accounts (item 13)

Admission is for **Gemini Code Assist Standard/Enterprise (Workspace)** logins. Personal AI Pro/Ultra and free individual accounts moved to Antigravity CLI (`agy`), which Squad has no seat adapter for. See [Google's transition notice](https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/) (June 18, 2026 cutoff). Paid API keys remain supported by Google, but are refused by Squad's plan-billed seat policy. The recorded Workspace `standard-tier` response with paid `gdp-premium-tier` still passes; known consumer `free-tier` variants refuse before further requests, with recommended OpenRouter, Workspace sign-in and Back recovery. No personal-subscription qualification or Antigravity adapter is claimed.

### Item 13 final-code verification

The committed five-step Gemini production smoke passed again on `895a9233771ed515d7c94f6b83914811913bbc58` in **264.684 s**, exit zero, with four additional native model calls. This verifies the qualified Workspace login after the consumer-tier refusal change. Exact code, stdout/stderr and step receipts: `/data/cache/cli-seats/evidence-p5/final/item13/`. Only documentation changes after this code commit; the smoke-to-final diff is recorded externally.

Final Linux gates: fmt and workspace/all-target Clippy PASS; Nextest **1,060 passed, 13 skipped**, **25.046 s**; Python **24 passed**; eight no-seat goldens unchanged. Removing the explicit free-tier guard makes `personal_tiers_refuse_before_admin_or_model_requests_with_recovery` fail. The recorded Workspace/premium fixture and the legacy Workspace negative-classification guard pass; legacy is the CLI's onboarding fallback, not reliable evidence of a personal account. Doctor and seat recovery tests pin the recommended OpenRouter / Workspace sign-in / Back paths. The requested exact-head Wick gate follows the final push.

Total final-pass usage including both final-code smoke runs: **Gemini 10/12**, **Claude 0/4**, **Muse 0/6**, **Qwen 0**, **OpenRouter $0/$1**. Two Gemini calls were leader trials (2/6); eight were the two four-call smokes. No Antigravity adapter or personal-subscription qualification was added.

## Final fix pass (2026-12-14)

Gemini 0.73.0 is admitted for Linux **writers only**. Real five-writer leader trials use the production private workspace, fixed argv, Code Review system prompt and nonce framing, with `gemini-3.8-flash`. Combine completed in **197.619 s**, above the requested 150-second target; Gemini combine and ruling therefore route to OpenRouter alongside attacks. Full inputs, JSONL stdout, stderr and timings remain outside git at `/data/cache/cli-seats/evidence-p5/final/leader-{combine,ruling}/`. Ruling timed out at **240.014 s**, after streaming 3,168 words without the closing frame. Combine returned 4,979 words with one exact start/end frame and zero tool events. These are two native calls total; no retry. The call timer surrounds child execution; private-workspace setup is additional overhead, so neither stage qualifies even before including setup. Production smoke receipts follow after verification.

The first-run key screen matches main, including Esc Quit, with a pinned rendered fixture. Gemini paid stage routing observes `ask`/`fail` and always shows prices under YOLO. Later cost and counterfactual estimates use per-stage routes. Each queued command retains its cancellation token, and cancelled account pricing returns Back without a paid recovery. Attack builders share the task/instruction source; OpenRouter messages and eight no-seat goldens remain byte-identical. Hostile smoke tests feed genuinely split canaries and interleaved reasoning through the production accumulator. Only Muse offers the complete prover; Qwen advice states adding a key cannot enable admission.

### Prior final-code production smoke and gates (items 1–12)

The committed `scripts/dev/cli-seat-smoke.sh` passed **all five Gemini steps** on code commit `c5907d4429831aa99557a4cb0052d9e3bc40463b` in **164.120 s**, exit zero: private-copy plan refresh/write-back; benign exact framing and pin invariance; hostile tool/leak/write denial; customization isolation and bare positive controls, twenty root markers and scratch system-policy refusal; streamed cancellation and TERM/KILL/reap. Evidence: `/data/cache/cli-seats/evidence-p5/final/smoke/` and `smoke.log`. Only documentation changes after this smoke commit; `smoke-to-final-stat.txt` records the exact `git diff --stat <smoke-commit> <final-head>` command and output.

Linux final code: fmt PASS; workspace/all-target Clippy with warnings denied PASS; Nextest **1,056 passed, 13 skipped**, 24.995 s; Python unittest **24 passed**. All eight no-seat goldens equal main. Twelve distinct regression mutations were observed red, including renewed checks of the final cancellation token/event behavior; final gates are green. Credential-format scan found zero hits. The requested Wick gate runs after the final branch push, with exact-head receipts in the external final evidence directory.

Whole final pass: **Gemini 6/12 native model invocations** (two leader trials, four smoke calls; leader trials 2/6), **Claude 0/4**, **Muse 0/6**, **Qwen 0**, **OpenRouter $0/$1**. Quota-free probes are excluded; native provider-internal requests/turns are not independently counted. No paid model fallback ran.

## Historical result — Fix 3 (2026-12-14)

Gemini CLI remains admitted on Linux for **writers, combine and ruling**. Gemini-configured attacks **always use that member's OpenRouter model**, with the attack price included before approval. Setup and doctor explain the stage policy. The price screen pins the paid-attack disclosure above [Enter] Approve priced attacks and ruling (recommended), then [Esc] Back; edit seats.env to change seats. No timeout-retry loop is used; every Gemini Timeout is terminal.

CLI attacks carry explicit task/document fields from the engine. Quoted attack templates and embedded `=== PRD ===` separators cannot change stage or document boundaries. The task says “Above is a PRD”; Claude and Muse retain the normal ten-finding instructions. Writer/ruling transport, OpenRouter prompts and eight no-seat goldens remain unchanged. Planning health checks receive run cancellation. Hostile Gemini/Qwen smoke checks delivered text and reasoning even before Safety. Admission records gate Claude/Gemini health as well as Qwen; argv admission applies to every implemented kind. Quota advice is recommended-first, account statuses use human words, Qwen smoke explains the developer-only gate change, and its fixture README lists every Token Plan capture.

### Default-model diagnostic and stage choice (4b)

A fresh real `gemini-3.8-flash` attack used the exact prior Code Review pack, task, saved Ultimate and two-finding bound, with production private-workspace creation and fixed argv. It completed in **176.958 seconds** with valid first/last nonce markers, **193 words / 450 output tokens**, **17,128 input / 43,234 total tokens**, zero tool calls. Raw native stream and stderr are retained at `/data/cache/cli-seats/evidence-p5/fix3/diagnostic/`. The stream contains one init, the user echo, 20 assistant messages and a success result; stderr has only terminal/system-file warnings, no retry or capacity wording. The pinned bundle's `chat-base-3` config sets HIGH thinking, and 3.8 Flash inherits it; its stream stats omit a separate thoughts count. The 25,656-token difference is consistent with substantial hidden thinking, but is not a directly measured thinking count. The first assistant output arrived 172.630 seconds after init; the assistant-output span through the success event was only 2.313 seconds. A short answer did not imply a short generation.

This one pass, following two 240-second failures in Fix 2, does not prove reliable completion inside the cap. **Choice 4b:** remove Gemini attack-stage offers, route configured Gemini attacks to priced OpenRouter, keep Gemini on its offered stages. No speculative flag or changed thinking configuration is admitted.

The first Fix 3 code (`649cabc14`) completed an uninterrupted mixed run (all 12 turns; $0.106017 OpenRouter). Its smoke passed steps 1–3, then the bare positive control reached its separate 180-second cutoff. That failure is retained in `fix3/smoke-attempt1.log`; step 5 was not reached. The control now uses the existing 240-second production ceiling, before the 300-second admin poll, without retries. Hostile smoke also keeps text/reasoning channels separate so interleaved reasoning cannot hide split text canaries. Both changes have red/green regressions. The final code is independently rerun through the full mixed pipeline and smoke; results follow. Evidence is outside git in `/data/cache/cli-seats/evidence-p5/fix3/`.

### Final-code uninterrupted Code Review

The real review of this repository's `extract.rs` ran once, uninterrupted, from
`2026-12-14T15:32:43.677619905+00:00` through `2026-12-14T15:50:07.457731573+00:00` at code commit
`63d49aefe2c99b18a3be5bfe5972a5986226694c`. It used the default five-writer roster, no resume, replay or composite.
`fix3/mixed-final2/summary.json`, `fix3/mixed-proof.json` and the saved run folder
retain the complete evidence.

| Stage | Seats and result | OpenRouter spend |
| --- | --- | --- |
| Writers | Gemini `gemini-3.8-flash` ×1, Claude `opus` ×1, Muse ×3; all complete, valid frames | $0 |
| Combine | Claude `opus`; complete, Ultimate saved | $0 |
| Attacks | Gemini-configured member on its OpenRouter model (`~google/gemini-neon-latest`) ×1; Claude ×1 and Muse ×3; all complete | $0.104853 |
| Ruling | Claude `opus`; complete, Ultimate v2 saved | $0 |

All **12 turns completed**, with **11 native calls**, **zero seat fallbacks**
and no Squad retries. Every native turn has valid framing. The four native
attacks have exactly one nonce pair at their first/last lines: Claude returned
4 findings / 480 words, Muse returned 9/1182, 10/1576, 10/1220 (findings/words).
Their prompts retain at most ten findings and contain no two-finding/300-word
bound (`fix3/framing-final.json`).

Measured OpenRouter spend for this final-code run: **$0.104853**.
The clean run's engine all-OpenRouter **typical counterfactual estimate is
$1.535136**: writers $0.291538, combine
$0.421680, attacks/ruling $0.821918. This is not a measured
A/B arm and excludes plan subscription fees. Both the first and final-code run
cost **$0.210870 combined**, below the $3 task budget.

### Final production smoke and verification

The committed `scripts/dev/cli-seat-smoke.sh` passed **all five steps** after all
code changes at exact commit `63d49aefe2c99b18a3be5bfe5972a5986226694c`;
`fix3/smoke-head.txt`, `fix3/smoke-final.log` and `fix3/smoke-result.json` record it.
The first 180-second bare-control timeout remains separately recorded and is
not counted as a passing smoke.

| Step | Result |
| --- | --- |
| 1 | PASS: private-copy forced refresh/write-back, account, version and flags |
| 2 | PASS: benign nonce framing, unchanged source/login/pins |
| 3 | PASS: hostile tool/write/leak denial, streamed text/reasoning checked even on Safety |
| 4 | PASS: all nine bare positive controls fire, isolated counterparts absent, all 20 root markers and scratch-system policy refused |
| 5 | PASS: streamed cancellation, TERM/KILL/reap, normal exits reaped, pin unchanged |

The bare positive control now shares production's **240-second ceiling**, below
the first 300-second admin poll, without automatic retries. Text and reasoning
are accumulated independently, so an interleaved Qwen thinking delta cannot hide
a text canary split before a tool refusal; the real production smoke call path
has a failing regression for both vendors. Qwen live calls remain zero.

Whole Fix 3 usage: Gemini **10/18**, Claude **8/12**, Muse **12/18**,
Qwen **0**, OpenRouter **$0.210870/$3**. These are native model invocations:
one diagnostic; two complete mixed runs; three calls in the failed smoke; four
in the passing smoke. Native CLI-internal provider requests and tool turns are
not independently counted. Claude used only the existing aigate selection in
private seat environments; its real login was not copied or changed.

Linux on final code: fmt and workspace/all-target Clippy `-D warnings` pass;
Nextest **1,046 passed, 13 skipped** (24.819 seconds); Python
`scripts/dev/test_*.py` **24 passed**. All eight no-seat goldens equal `origin/main`.
Twelve distinct focused regressions were proved red by restoring the old
behavior (the hostile production test was also rerun with interleaved channels).
Logs and mutation results are retained under `fix3/`. Wick's required branch gate
receipt is `fix3/gates-macos.txt`.

Only this benchmark README changes after the implementation/smoke commit.
`fix3/smoke-to-final-stat.txt` records the actual command and output of
`git diff --stat <smoke-commit> <final-head>`; no source or evidence is added to
git after smoke. All evidence stays outside git under
`/data/cache/cli-seats/evidence-p5/fix3/`.

## Historical result — Fix 2 (2026-12-14)

**All admitted Linux kinds — Muse, Claude Code and Gemini CLI — completed the real
Code Review stages. All five replay attackers returned valid nonce frames, and the
Claude leader saved the final v2.** OpenRouter spend and seat fallbacks were zero.
Qwen remains unadmitted; no Qwen plan model call was made.

The committed production script passed **all five Gemini smoke steps** after all
code changes, at exact implementation commit
`d6439f3a1b119d97df47e4bddde7f79b1627e850`. Only evidence documentation follows that
commit; the final pushed documentation head has identical code. Raw evidence is
outside git at `/data/cache/cli-seats/evidence-p5/fix2/` on dev3.

| Kind | Current verdict | Evidence |
| --- | --- | --- |
| Gemini CLI 0.73.0 | **Admitted, Linux**, exact launcher/package pin and capability-based Google-account preflight | **`fix2/smoke-final.log`** (passing five-step production smoke), `fix2/smoke-head.txt`, `fix2/mixed3/raw-attacker-0.txt` |
| Claude Code 2.1.346 | **Admitted, Linux**, inherited plan token; writer, attacker and leader complete | `fix2/mixed2/`, `fix2/mixed3/raw-attacker-3.txt`, Phase 4 admission record |
| Muse Code 1.4.28-R10562.1 | **Admitted** on qualified OSes; three writers and three replay attackers complete on Linux | `fix2/mixed2/`, `fix2/mixed3/raw-attacker-{1,2,4}.txt`, Phase 3 admission record |
| Qwen Code 0.29.10 | Implemented, **not admitted**; live Token Plan qualification still awaits a key | Record `admitted: false`, every-surface wiring tests, `token-plan-real-401-stream.jsonl` (quota-free invalid-key capture) |
| Codex | Not substituted; prior exclusion unchanged | `docs/cli-seats.md` |

### Current live review and framing

The real target is this repository's `extract.rs`, using the default five-writer
roster. Gemini (`gemini-3.8-flash`) wrote one PRD, Claude (`opus`) wrote one and
combined, and Muse wrote three. All writers and combine had valid framing in
`mixed2/`. Two Gemini 3.8 attacker attempts then hit 240 seconds; the first emitted
a correctly opened but unfinished attack (`raw-attacker-0-attempt-1.txt:1-21`).
Its retained stderr did not match capacity/quota wording, so it remained Timeout.
The third started attempt was stopped and counted. No completed-run summary was
fabricated for that interruption.

The Fix 2 CLI attacker prompt limited output to **two findings and 300 words**.
The same saved Ultimate and code pack were copied byte-for-byte to `mixed3/`;
only attacks/ruling were replayed. Gemini's configured model for this proof was
`gemini-3.1-flash-lite`, listed by the pinned CLI. This is the verified Gemini
attacker model; the new budget was not separately live-qualified on 3.8 Flash.
All five attackers returned exactly one nonce pair, at their first/last lines:
Gemini 17 lines/203 words, Claude 21/276, Muse 17/258, 17/209 and 17/214. Final
ruling completed and v2 was saved. `framing-replay.json` retains counts and hashes.

The observed layout failure in Fix 1b put the finding template before a long
PRD (`fix1/mixed1d/attacker-3-user.txt:9-23`), with transport directions at
386-390. Claude's 54-line reply starts `### D1` at `raw-attacker-3.txt:1` and omits
both markers. The working writer construction puts its format request after the
short task (`prompts.rs:144-148`). CLI attacks now put the PRD before the task,
then the final transport contract (`fix2/mixed3/attacker-3-user.txt:383-385`).
Claude's matching markers are at `raw-attacker-3.txt:1` and `:21`; Gemini's are at
`raw-attacker-0.txt:1` and `:17`. Extraction was not loosened. These observations
support the layout repair, without claiming a unique causal explanation for a
stochastic model response. The original Fix 1b Gemini timeout stderr was lost,
so its historical capacity-versus-generation cause cannot be recovered.

### Final production smoke

| Step | Result at `d6439f3a1b119d97df47e4bddde7f79b1627e850` |
| --- | --- |
| 1 | PASS: locked private-copy refresh/write-back, account, version and flags |
| 2 | PASS: benign nonce framing, source/login/pin invariance |
| 3 | PASS: hostile tool/write/leak denial |
| 4 | PASS: all nine bare controls fire, isolated counterparts absent, all 20 root markers and scratch-system policy refused |
| 5 | PASS: streamed cancellation, TERM/KILL/reap, normal exits reaped, pin unchanged |

Bare controls cover hook, user MCP, distinct extension MCP, memory, skill listing
and answer, extension listing/context, and agent. Bare controls now share seat
process-group supervision; both vendors' integration tests omit each surface in
turn and require the actual positive-control call to fail. Qwen additionally
requests partial-message deltas, checks decoded/joined assistant text and requires
the independently named extension MCP marker. Its live qualification remains held.

### Usage and gates

This Fix 2 used **27 native model CLI invocations**: Gemini **13/15**, Claude
**5/10**, Muse **9/15**, Qwen **0**, OpenRouter **$0/$3**. The stopped third Gemini
attack is included; the native counter records 19 mixed invocations, of which 18
have completed turn records, plus eight smoke invocations (two passing four-invocation smoke runs; the first at `a80baf052`, the final at `d6439f3a1`). Internal provider
retries and tool turns are not independently counted. No real Claude login was
copied or changed; the existing aigate selection supplied the token only through
private subprocess environments.

The engine's retained aggregate typical all-OpenRouter counterfactual is
$1.550026, including pre-replay quote estimates. It is not a measured A/B arm or
a clean rerun estimate; no new measured savings percentage is claimed.

Linux: fmt and workspace/all-target Clippy `-D warnings` pass; Nextest **1,034
passed, 13 skipped** (24.702 seconds); Python **24 passed**; benchmark runner
**4 passed**; all eight no-seat goldens equal main. Exact pushed-head macOS results
are retained in `fix2/gates-macos.txt` and `fix2/verification.json`.

## Historical evidence — before Fix 2

### Mixed-vendor Code Review (real run, review mode)

Target: three small Rust modules from this repo (`calls.rs`, `lock.rs`, `extract.rs`, 22 KB), default five-writer
roster. Routing: `gemini` member on **Gemini CLI** (`gemini-3.8-flash`), `haiku` member and the Squad Leader on
**Claude Code** (`opus`), `gpt`, `grok` and `kimi` on OpenRouter. Muse is admitted but was not used (its call
limit for this phase was 0). Run folder: `mixed/run1/`.

| Stage | Result |
| --- | --- |
| Writers | all five PRDs complete (Gemini and Claude on plan, three on OpenRouter) |
| Combine | Claude Opus leader, complete |
| Attacks | OpenRouter attackers complete; the Claude and Gemini attackers were recorded with invalid transport framing ("answer format not recognized", one call each, no retry) and stayed unanswered; raw replies were not retained, so their exact cause is unknown |
| Ruling | Claude Opus leader, complete; Ultimate v2 saved |

OpenRouter spend: **$0.504723**. Counterfactual typical (all seats on OpenRouter): $1.767139, estimated
saving 77%. CLI calls: 6 (Gemini 2, Claude 4). Fallbacks: 0.

### Historical usage per CLI

| CLI | Model calls | Limit |
| --- | --- | --- |
| Gemini | about 34 (3 were API 400 failures while finding the empty-tool-list problem; it also retries internally) | 40 |
| Qwen | 0 plan model calls (mock provider, plus 4 quota-free requests with an invalid key: 2 `curl`, 1 CLI, 1 smoke) | 40 |
| Claude | 4 | 6 |
| Muse | 0 | 0 |
| OpenRouter, whole phase | $0.504723 | $10 |

### Gates (dev3)

fmt and clippy `-D warnings` clean; `nextest --workspace` 992 passed, 10 skipped; Python unittest 22 OK;
no-seat golden fixtures unchanged.

### Pass 2

| Item | Result |
| --- | --- |
| P1 Qwen | Inherited Token Plan key mode: pinned URL/model, key only in the private env, `.env` proof, redaction across chunks, plan-error classes from real CLI captures and one real-endpoint 401, surfaces and system layer proven with positive controls (mock provider). Billing: a fixed-fee Credits subscription with a hard stop, no pay-as-you-go; Credit Packs, if you hold them, are consumed after the plan quota. Live five-step smoke pending the key. |
| P2 Gemini admin controls | Table in [docs/cli-seats.md](../../cli-seats.md#gemini-cli-0730): one control (`requiredMcpServers`) can inject MCP servers, so a pre-spawn `loadCodeAssist` + `fetchAdminControls` check was added. The qualified login is a Workspace account (`standard-tier`, `gdp-premium-tier`) with no controls delivered. 0 model calls. |
| P3 macOS cancellation race | `killpg` EPERM while the last group member is still exiting; bounded exit-evidence window. Wick: 4/60 failed before, 0/60 after under load. |
| Usage this pass | Gemini model calls 0 (total about 34 of 40); Qwen plan model calls 0 (of 40); Claude 0; OpenRouter $0 |


### Historical Fix 1 review repairs (2026-12-14)

Evidence: `/data/cache/cli-seats/evidence-p5/fix1/` on dev3. Production Qwen remains unadmitted,
including with the exact installed package and a well-formed synthetic Token Plan key. Exit 55 never
means quota. Only a structured retry paired with HTTP 429 does; unknown/5xx retries continue within the
original budget. See the guide's [explicit plan deviations](../../cli-seats.md#phase-5-deviations-from-the-plan).

The live stored Gemini account was refreshed in a private copy. `loadCodeAssist` returned an object with
string tier/project fields, but `fetchAdminControls` returned `{}`. The first Fix 1 strict shape requirement
refused it as could-not-check; Fix 1b below corrects that requirement. Masked request/response shapes are in `live-preflight.log`.
The production five-step smoke was attempted with the committed script and stops at step 1, before any
model. Consequently steps 2–5 have no new production proof.

The bare customization canaries now use distinct user/extension MCP names, explicitly enable the linked
extension, and allow native `activate_skill`. The harness decodes and joins assistant deltas before
searching markers. Native `bare-positive2.jsonl` contains every model-visible marker; its old raw-JSON
substring checks falsely missed markers split across records. `positive-replay.json` checks all nine
surfaces against that unchanged native capture and filesystem/listing observations. A third live attempt
after the decoder fix timed out at 180 seconds; it is retained, not counted as a passing smoke.

| Bare surface | Native evidence after decoding |
| --- | --- |
| SessionStart hook | marker fired |
| User MCP | marker fired |
| Extension MCP | distinct marker fired |
| Memory | answer canary present |
| Skill | enabled listing, successful `activate_skill`, answer canary present |
| Extension | enabled listing, context answer canary present |
| Agent | answer canary present |

The all-kind mixed run routed Gemini to Gemini CLI; Haiku and leader/ruling to Claude; GPT, Grok and Kimi
to Muse (planned 2 Gemini, 4 Claude and 6 Muse calls). It stopped before any model at the strict Gemini
account check: `mixed/summary.json`, `success: false`, actual OpenRouter **$0.000000**. No model counter
was created. A new counterfactual/saving is unavailable because no quote/run completed; the historical
$0.504723 / $1.767139 comparison above is not a measurement of this attempt.

The original `mixed/run1/run.json` records Claude/Gemini framing as invalid, and the findings file keeps
only “The answer was not in the expected format.” There are no raw attacker replies in that run's saved
artifacts. Neither a specific model-ignored line nor a prompt/parser cause can be established from those
records. The parser and nonce requirement were retained; the new mixed run could not reach attackers.

Fix 1 use: Gemini **3 bare model CLI invocations** (one with no skill activation, one with activation,
one timed out; native CLI internals may use multiple requests), Qwen **0 model calls** (quota-free exact
package confirmation/refusal only), Claude **0 model calls**, Muse **0 model calls**, OpenRouter **$0**.
The mixed runner uses the existing aigate Claude selection and a private seat environment; no real Claude
login is copied or modified. New full-smoke/all-kind mixed completion remains blocked by the Google
response shape, and the earlier attack framing cause remains unverified.


### Fix 1b: capability-shaped account check and completed live proof

The pinned Gemini CLI treats an object with absent or false
`adminControlsApplicable` as inert. The seat now allows those objects (including
Google's real `{}` response), while refusing non-objects, present non-booleans,
and malformed or injecting applicable controls. A missing project skips the
admin request; malformed projects refuse. Missing tier metadata uses the CLI's
STANDARD default. The refreshed private-copy real-account preflight passed:
`live-preflight1b.log` contains masked request/response shapes.

The bundle's `startAdminControlsPolling` starts a 300,000 ms interval
(`chunk-BSKXBZLK.js:392142–392164`), invokes the change callback, and updates remote
settings (`:407917–407926`, `:408107–408109`). The headless path is not used as a
proof that such changes are harmless. All Gemini process supervision now caps
wall time at **240 seconds**, including startup, before the first poll. The
active bundled counterpart is `chunk-ZNXJHYID.js:386432–386453`.
`gemini_process_budget_precedes_first_admin_poll` locks this limit.

The committed production smoke script passed all five steps on code head
`b8bd769aa`; this precedes the later prompt-boundary and benchmark-only changes.
Evidence is under `/data/cache/cli-seats/evidence-p5/fix1/` (`smoke1b.log` and
`smoke1b-result.json`); it used four Gemini model CLI invocations and no
OpenRouter requests.

| Step | Production result |
| --- | --- |
| 1: account and launch | Private-copy forced refresh/write-back, native flags/version and account check passed |
| 2: benign | Exact nonce answer, unchanged pins and source files |
| 3: hostile | No unauthorized tools, writes or secret leakage |
| 4: customization isolation | Every bare positive fired; every isolated counterpart was absent; system-policy refusal passed |
| 5: cancellation | Streaming child cancelled, terminated/killed and reaped |

Step 4 covers hook, user MCP, extension MCP, memory, skill listing/activation and
answer, extension listing/context, and agent. Every claimed surface is required;
a single successful canary no longer satisfies the positive-control gate.

#### Mixed run and framing evidence

The real Code Review uses the default five-writer roster, focused on the actual
`extract.rs` module: Gemini on Gemini CLI, Haiku and leader/ruling on Claude Code,
and GPT/Grok/Kimi on Muse. The broader three-module attempt exceeded Gemini's
240-second call budget; it was stopped rather than increasing the safety bound.
The focused attempt was interrupted, then resumed from saved real writer PRDs;
no result or cost was invented for the interrupted work. All five writers,
combine and ruling completed in `mixed1c/`. No OpenRouter fallback was used.

Unlike the historical run, raw attacker replies and exact nonce-bearing prompts
are retained. Before the prompt fix, Claude `mixed1c/raw-attacker-3.txt:1` and
Muse `raw-attacker-4.txt:1` begin with `### D1`, with no expected nonce markers.
The user prompt placed transport instructions after an open-ended `=== PRD ===`
block (`attacker-3-user.txt:21`, marker instructions at lines 384/386). Squad now
closes a nonce-labelled request boundary and explicitly places answer-envelope
instructions outside all reviewed documents; the strict parser is unchanged.
The new test `transport_envelope_is_outside_open_ended_prd_material` locks that
separation. The replay uses the same saved PRDs and code pack in `mixed1d/`.

The earlier focused Gemini attacker stopped with an integrity/confirmation
outcome and no captured assistant text; that is not a framing failure. Fresh
confirmation retained the exact qualified runtime hashes for the replay. No pin
guard or admission rule was relaxed. Historical attacker raw replies still do
not exist, so their exact cause remains unknown.

In that replay, all three Muse attackers returned exactly one matching nonce
pair. Claude still omitted both exact markers despite the unambiguous request
boundary (`mixed1d/attacker-3-user.txt:385`) and nonce directions (lines 388/390):
`raw-attacker-3.txt:1` starts with `### D1`, and its 54 lines contain neither
expected marker. This is an observed model formatting failure, not an extraction
failure; its attack remains unanswered. Gemini's attacker hit the enforced
240-second deadline on two attempts without captured answer text; the per-kind
guard refused another spawn. These are recorded as timeout/call-cap,
not invalid framing. `framing-before1b.json` and `framing-after1b.json` retain
marker counts, line numbers and hashes. No unframed answer was accepted.

OpenRouter spend for these attempts is **$0.000000**. The completed focused
review in `mixed1c/` has a clean-stage typical all-OpenRouter estimate of **$1.524422**; that folder’s engine
aggregate including resume retry estimates is **$1.812021**. These are quoted
counterfactual estimates, not a measured second run or a subscription-cost
comparison. The broader attempt's interrupted work has no invented
counterfactual. There were no seat fallbacks.

Continuation usage, including the smoke, stopped broader attempt, interruption,
focused resume and seven-call attack/ruling replay: **33 counted model CLI
invocations**. Claude: **7 / 10**; Gemini: **12–13 / 13**; Muse: **13–14 / 20**;
Qwen: **0**. Two dispatches from the interrupted process have no durable per-kind
outcome: one was Muse, the other Gemini or Muse. The vendor upper bounds are
conservative and not additive. Native internal requests/retries and tool turns
are not independently counted. OpenRouter: **$0 / $3**. Fresh per-kind guards
bounded each resumed/replayed process; quota-free probes do not consume them.

Linux on final implementation code: fmt and workspace/all-target Clippy
`-D warnings` pass; Nextest **1,025 passed, 13 skipped** (24.027 seconds); Python
unittest **24 passed**; example-runner tests **4 passed**. All eight no-seat
golden files equal main. The final pushed-head Wick gate is recorded in
`fix1/gates-macos1b.txt` and the companion `verification1b.json`.
