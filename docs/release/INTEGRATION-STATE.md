# Integration state — 2026-12-04 00:57 UTC

## Current orders and candidate

- **1.0 is not ready.** Work only on `release-1.0.0`; never push main, force-push or tag. Frozen beta integration remains `a8dfd63161d32c83c863bd0e2d572dc7130d5efc`.
- Pushed exact checkpoint **`39e923cf2413f2e461ff7d0994402e1e896447d2`** after its full gate and four scripts. **Latest coordinator policy replaces the CI hold:** intermediate exact-local-green pushes may supersede running CI; completed green CI is required for the final candidate and explicitly named checkpoints. Any completed red is a stop: read the failing step and repair it immediately. Prior fbb CI47234208795 was still running at this push; do not count it as a complete receipt or invent a new actual-head run before it exists.
- Exact39 gate passed: **4,742 reported passes / zero failed / 17 ignored**,442 harness summaries,25m12s; format and strict workspace all-target Clippy pass. Setup, real doctor, Homebrew and CI-glob ShellCheck0.12 all exit0. Earlier fbb gate4592/0/17 also remains retained. Counts are reported harness totals, not a unique-test census.
- Qualified first-run input `e97894622` is merged locally as **`52d8419af6b8e274ca44a183614d97b7634167c0`**. Worker exact source2380d62ae over2475 passed4050/0/17; production equals live-tested5a142ea132. Parent focus passes **542/0/0 across15 targets**, including all81 native PTYs. Both property/setup modules, complete session and first-run PTY bodies, parent session containment and original deadlines remain. Static integration review found no actionable defect. **The exact39 full gate now verifies this union.**
- First-run live report-only commits876a016ac and225c05835 are cherry-picked as79517635d andaaa7a38fe. Cheap and Mid chains completed on5a; this is not final-head live proof. Mid5b total0.926555USD, task cumulative4.254749, reserved/unknown0. Retained PRD editorial/dependency defects belong to quality/saved-documents lanes.
- New live acceptance report5ec820da3 is cherry-picked docs-only as5fc40529c. On the same frozen5a binary, paid Mid and all three after-reset free stranger scenarios passed: bare launch, full Enter-only free chain to saved PRD, and typed-key private persistence/restart reuse. Free round cost0; task cumulative4.254749USD, reserved/unknown0. This is first-run acceptance, not final-head/all19-mode proof. Saved-document semantic/dependency limits remain explicit.
- Current order: **first-run, then qualify/merge flake-hunt, then other feature/suite lanes, consolidated final docs last**. Sole known Tournament timeout still does not qualify a lane. No hard-limit or assertion weakening.
- **Hx3 is cancelled/offline; nothing there counts as a receipt.** No relay or additional gate slot. Dev3 uses one Cargo owner under `/data/cache/targets/squad-dev3-cargo.lock`, target`/data/cache/targets/rc09`, eight jobs. No real provider calls/spending/credential reads here.

## Authoritative pending queue

Rows below supersede older historical status further down this file. Merge only exact qualified final heads; fetch periodically.

| Input | Current disposition |
|:--|:--|
| `test/v1.0.0-flake-hunt` d5c7bcbad | **NEXT**. Merged2475 base, but corrected-source standard gate still explicitly pending. Two earlier green complete runs are superseded; five fresh suites pending. Preserve bounded5s index lock, strengthened fixed-cap regressions and all original domains/deadlines. |
| `test/v1.0.0-e2e-tui` ce054d43c | **INTERIM, not final**. Suite owner fixes last seven rows plus early-opening input through `fix/v1.0.0-tui-last-gaps`, folded back into consolidated lane. Take only final consolidated zero-GAP/gated report after flake; never feature/slice branches directly. Parent owns collector complete-helper/mapping/source-lock manifest and frozen-registry rejection repair; changed-plan fingerprint authority must survive. |
| `fix/v1.0.0-live-modes-r2` | Must merge before OpenRouter-fit-r2 if collision. Newest lane contains first-run/trunk/quoted-price ceiling; read fresh full-green report. Earlier de5633915/1/15 was unverified. Preserve immutable one-use quote/epoch/material/binding/amount and midnight accounting. |
| `fix/v1.0.0-openrouter-fit-r2` | New error-classification-only lane: failure/rejection/rate_limit/sse files. Await full-green handoff, merge after live-modes-r2. |
| `fix/v1.0.0-saved-documents` | Await fresh full gate. One shared TUI/headless document builder per mode. Body no UUID/machine labels; only one final Reference line with exact reopen command; JSON/verbose retain machine detail. Preserve authored literals and readable frozen references. |
| `fix/v1.0.0-prd-quality` | Depends on first-run, now merged locally. Owner instructed to merge newest first-run/regate. Prior f4484046/8/15 was unverified; read newest5343/follow-ups, no old gate substitution. |
| `test/v1.0.0-e2e-mcp-data` a2e6b6f55 | Await complete fresh manifest-bound suite/gate handoff after2475. Preserve whole tracked input fingerprints inclSQL/prompts and negative mutation proofs, transport/client separation and delete safety. |
| `test/v1.0.0-e2e-inventory-cli` 8b6e94cdc | Fresh complete-manifest observations exist; final corrected-source gate handoff pending. Preserve precollection mapping/helper hash checks and explicit binary provenance limits. Windows rows N/A. |
| `fix/v0.9.0-r10b-flow` 428b3b579 | Await qualifying full-green handoff. Keep domains/deadlines; do not blindly take hidden broad fixture batching. |
| `ci/v1.0.0-faster` 40756c8f1 | Requires three qualifying full-green runs; only one established. No early push condition met. |
| `chore/v1.0.0-release-mechanics` 508984c58 | Held for green gate including flake fixes or proven-unrelated receipt. Apply `docs/release/rehearsal/ci-bump-version.patch` in same first integration commit (root credential authorized). If refused, hand exact patch to dev2 CI lane and notify. Use bump tool only when qualified. |
| `test/v1.0.0-post-release-verify` a0b95ed8d + `test/v1.0.0-post-release-verify-linux` 96bc467a9 | Take together only after final Linux rehearsal reports; current96bc milestone is synthetic, real six-container matrix was still active. |
| `test/v1.0.0-live-modes-rerun`, first-run-live newer docs | Read exact source/evidence. Free checks resume after00UTC quota reset; final candidate still needs all19 real free modes and paid chain repeat. |
| `docs/plain-mode-review` 79889dd05 | Retain report/evidence at a docs boundary. Originalfb8 independent test24/35; material findings. Interactive plain remains **after1.0 unless fresh independent review of repaired head is clean plus own review**; not a tag hold. |
| `docs/v1.0.0-final` | Coordinator combines six disjoint final-doc lanes, README/ROADMAP included. Merge this single branch **last**, when told ready. Redesigned README wins conflict, then recheck facts against merged code. Keep interim README changes minimal. |

The changelog audit at`origin/docs/v1.0.0-final-changelog-audit:docs/reports/v1.0.0-changelog-audit.md` is fully read and cached. Its current-only text is applied to Unreleased and canonical`docs/release/notes-v1.0.0.md`; pending conditional lines are omitted until their lanes land. Published beta section is restored to its tagged content. Do not claim ARM64/static archives or interactive plain for1.0. The draft is since beta, not0.8; rename/delete is implemented. Reapply omitted outcomes as qualified lanes land, then use the verified bump tool for dated1.0 section/manifests/lock/docs/snapshots.

Final release bar: **all three coverage tables zero GAP and zero unexplained XFAIL on actual final commit; all19 real free modes complete; one paid chain on final head; final Linux/Mac CI green; clean installed artifacts verified**. No tag by root. Two Nancy live retry triggers remain unexercised; do not invent proof.

Cleanup: remove OWN secondary worktree`/data/cache/targets/rc09/first-run-reconcile-fbb574f` and own wiki worktree properly before deleting entire rc09 only when integration ends. Keep other workers' targets/services/filming artifacts. Canonical`/data/wiki` has unrelated work; use own wiki checkout. No services were stopped here.

## Historical integration record (superseded status retained below)

## Release bar and current evidence

The owner's required 1.0 tag bar is: **all three coverage tables have zero GAP and zero unexplained expected failures on the final commit; all 19 modes complete on real free models; one paid chain passes; CI is green; clean installs are verified.** No silent deferrals. The owner merges and tags after receiving the verified final candidate.

- Owner-supplied real free-roster evidence: **16/19 complete**. Census fails immediately; Negotiate and Probe are unadmitted. Several saved-file headlines contradict their bodies. Live-mode fixes are integrated and offline-green; the real rerun is pending. No new live completion is claimed by offline tests.
- CLI: 352 of 354 rows proven. **Two Windows-only rows are NOT_APPLICABLE**, because Windows is unsupported. Apply that classification to the consolidated table when integrating it.
- MCP/data initial report: 438 PASS, 22 XFAIL, eight GAP. Round two is progressing; it must close the migration index defect and proof gaps. Accept only final gated evidence with its binary/source provenance.
- TUI original receipt: 373/677 PASS, 302 GAP, two XFAIL. Parent found a false left-click mapping; the corrected historical classification is **372 PASS / 303 GAP / two XFAIL** until an actual click assertion replaces it. Original receipts retain their hashes; correction is documented explicitly. The final consolidated branch must supply new coverage.
- Two Nancy live retry triggers remain unexercised. No new native-display/accessibility certification or design score is implied by local/CI gates. Docs retain explicit phone-media readability and install-verification limits.

## Integrated stable work

All earlier beta source lanes, Chain G, late writer/Forge fixes, final round-ten review/evidence and twelve review repairs are in the frozen beta. The original eight code-review fixes are included. Ernie is the free judge with existing entrant fallbacks; no new full proof flags were granted.

| Input | Integration / repairs | Evidence and preservation |
|:--|:--|:--|
| Provider-fit `43abae8c3` | `d33c15c7` + `8e6ade670` | 127 focused passes; retain success JSON/SSE/TextRedactor and post-control credential filtering |
| Code review `d3506f40f` | `973c6628f`, `eb953c879`, `e020f3401` | 196 focused passes; preserve all twelve fixes and complete committed-event fixtures |
| CLI surface `932cbe244` | `00f86bbbd`, `fc5868db5` | Safe JSON argument diagnostics, generated CLI assets and narrow build-revision watches; 52 focused passes |
| Perf `0f0111c80` | `127e5d949`, `ee9016c20` | 126 passes; one new manual benchmark ignore; retain all complete-event-group guards and patched rusqlite 0.41 |
| Newcomer `3ae1d118e` | `07d5c40e8` | 202 passes / 54 PTYs; align 20 Rust and 11 Python predicates without changing other assertions or deadlines |
| Chain H `95cf1ccbc` | `8a067c383`, `2ba7d6187` | 192 repaired focused passes plus 102 earlier core passes; preserve immutable source/failure history and physical-binding exclusions |
| Remaining demo walkthrough `f93ebb61a` | Content reconciled | Every script/asset present, current enhancements retained; corrected d then End; see demo-reconciliation report |
| Contained security follow-ups | `77c709c02` through `018808f97` | 50 final focused passes; helper environment isolation, private MCP token-file instructions, safe lock leaves, UTF-8 reflected-key regression and actual logging FIFO test |
| Plain `f356c6b7f` | `016b41210` | 226 passes; preserve authored export literals, generated-details separation, safe JSON errors and free-cost normalization |
| Consolidated docs `8ba177fc8` | `9d03faef1` + `68ee08194` | 11 README image paths/sizes, six recording hashes and primary links pass; restore six historical v0.8 assets byte-for-byte, retaining beta footage at v0.9 paths |
| TUI infrastructure `61f02660f` | `700cf9f9c` | 53 Rust passes plus editor PTYs at both sizes; exact binding mapping leaves unproved left-click GAP |
| Released-binary demo `ff0f47362` | `3d8b4ab8b` | 201 Rust / 12 Python passes; safe bounded marker reads/locks and startup cleanup; published Linux beta two complete chains / ten launchers, current union one chain / five launchers |
| Live modes `242939d7a` | `75132d8` plus parent writer repairs | Worker exact gate green on `b2807a215`; 160 parent focused checks and strict workspace Clippy pass; no new live model claims |
| Owner's main installer `9b334e4ac` | Main merged and pushed via4f | No awk, early prerequisite checks, correct custom-dir removal; 41 offline / 18 native / one Rust contract pass; separate full matrix 25/0/0 after the original host-only run |

Do not merge `docs/v1.0.0-readme` or recordings separately; they are folded into updatedocs. Preserve historical captions/source versions. The current demo driver accepts both published-beta Continue to admission and current Run this step labels. No assertion or existing deadline was relaxed.

## Pending inputs

Merge only when the worker's final commit/report records its full green gate. Resolve conflicts by keeping each lane's intent; read diffs before snapshot regeneration. Fix small handed-off defects here and identify larger ones explicitly.

- **`fix/v1.0.0-first-run-and-attack-recovery` — blocker:** coordinator-assigned follow-up for retained PRD trees/prompts, failed physical identity without usage, exact roster/judge repair, strict quote/wire authority, retry picker selection and stale review retirement. Partial `8c5017683` is explicitly not final-gated; keep real-session evidence separate from D-shaped offline reconstruction.
- Live modes `242939d7a` is merged locally as `75132d8`: worker full gate passed on `b2807a215`, documentation-only changes followed. Parent repaired remaining Survey literal/reference rewriting and colonless Nancy stage labels: 160 focused passes, strict workspace all-target Clippy green on `c5ec4b0`; exact combined gate at `76a3d58` passes 3,900/0/17 plus four required scripts. This does not establish new real-model completion.
- Session management6c073cf96 is locally merged47fdf1a with parent containment repair e9b6029; 232 focused checks pass. Integrated full gate follows; retain accounting and tombstones.
- **`test/v1.0.0-e2e-tui` again:** take only the owner's consolidated final table/branch. Never merge its slice branches independently.
- `test/v1.0.0-e2e-mcp-data` round two — migration-index E2E-DATA-001 and gap closure.
- `test/v1.0.0-e2e-inventory-cli` — provenance/assertion repairs plus two unsupported Windows rows marked N/A.
- Property1badf85c6 is locally merged8b93204, preserving original parser256/Unicode128 defaults and explicit overrides; 1,234 focused checks pass. Integrated full gate follows.
- Flake-hunt `02b9e90a8` is integrated locally as `41ff906`, with restored original total deadlines and bounded session-index locking. All 152 focused checks pass; exact combined gate at `76a3d58` passes 3,900/0/17 plus four required scripts. Worker green is beta-based `59ebbab86`; later `52d01395d` is not final-revalidated and is held.
- `fix/v0.9.0-r10b-flow` — no exact final green receipt found yet.
- `ci/v1.0.0-faster` — three actual full green runs required before early integration/push. Verify complete job/step inventory, not a report label.
- Installer acceptance is integrated locally from the owner's main commit `9b334e4ac`, not its feature branch. Focus: 41 offline contracts / 18 native acceptance cases / one Rust README-installer contract pass, plus setup/Homebrew/ShellCheck. The original host-only run retains seven skips; a separate full matrix now passes 25/0/0, including clean Debian/Ubuntu/Fedora curl/wget installs and Alpine refusal.

### New coordinator inputs (received during batch-six gate)

- Main `17e5b92db` is merged locally as `82ce544`: stock Mac tar reads xz archives without an external xz command. Consolidated install documentation and a42-case offline fixture are reconciled.
- `fix/v1.0.0-tui-expected-failures` arrives **only through** consolidated `test/v1.0.0-e2e-tui`; never merge it directly.
- Factory-machine PR8 is integrated from coordinator main `dbf9e380c` as `5407960`, then demo `ee8ed45c4` as `2476ad936`. The latter merge has an identical tree: the correct released-driver/tmux guard was already reconciled. Preserve that driver, not main's obsolete pyte/Pillow preparation path. Factory checks pass45 installer/6 stock-PATH/15 demo tests, CI-glob ShellCheck0.12 plus recorder. Seeded missing-tool control fails exactly as intended. Rust m6_setup/ux_r5_install both pass (two tests, zero failures/ignores). No push while4f CI runs.
- `chore/v1.0.0-release-mechanics`: stable-path rehearsal, notes/checklist and **`scripts/release/bump-version.sh`**. Use its verified bump tool for the final 1.0.0 bump.
- MCP/data round **three** closes seven gaps and adds installed-binary mode. Take the final consolidated gated head.
- `test/v1.0.0-live-modes-rerun`: real free-model 19-mode docs evidence; remaining failures return to the live-mode source lane before tagging.
- Round11 `718abfbb1` is merged locally as `a4ac58f6b`:9.2/10 on assessed native-fixture coverage at3d, five findings, no new real-provider/assistive-technology certification. All357 selected manifest entries match hash/size;277 relative report references exist; report hash matches delivery receipt. Full36.2MB selected evidence retained.
- Round11 F2/F3/F5 and remaining TUI expected failures arrive only through consolidated `test/v1.0.0-e2e-tui`, incorporating `fix/v1.0.0-tui-expected-failures`.
- Round11 F4 standalone document navigation/empty headings: `fix/v1.0.0-saved-documents` for1.0; wait for full-green report.
- Round11 F1 interactive plain mode: **explicitly owner-deferred after1.0**, via `feat/v1.0.x-plain-interactive`, unless green early. Do not hold the1.0 tag for this accepted deferral. Keep the limitation visible.
- Round11b `185411d78` merged locally as `4997ed9c7`:7.7/10 on4f, seven findings, independence explicitly qualified after earlier report exposure. All616 manifest entries match hash/size and245 relative links exist. Preserve both the lower score and protocol qualification; this is not an unqualified independent sign-off. R1 paid follow-up duplicate preflight/internal cancellation draft, R2 Census Enter help, R4 reader/panel help, R5 Nord focus, R6 breadcrumb and R7 resumed path remain for lane reconciliation. R3 plain interactive is the same explicitly deferred capability.
- All three E2E runners add `SQUAD_BIN=<installed binary>` for shipped-artifact checks. Historical beta artifact compatibility does not prove final 1.0 source coverage.
- Hueb is available for development again (28 cores, 96 GB); retain host restore/resource rules.

Leave `feat/v1.0.x-linux-arm64` for after 1.0.0.

MCP/data `6230be228` completed a final red gate: 3,872 passing lines, five failed help/reference/examples/picker/inventory tests across sibling CLI/TUI targets, no core/store/MCP/deadline failure. Its target was removed. Hold it until sibling fixes and a refreshed full-green receipt; the coordinator is settling those on the session lane before MCP re-gating.

## Review handoffs requiring final-head checks

Pinned static reviews are not runtime/readiness acceptance; workers may already be repairing them. Detailed retained findings: `/data/cache/targets/rc09/integration-logs/v1-static-review-handoffs.md`.

- Incoming live-mode Nancy can lose a colonless occurrence stage when evidence equals title. Survey sequential reference replacements can corrupt accepted claim text and code/path literals; resolve typed fields or use a simultaneous literal-aware projection. Recheck final source and add exact regressions if still present.
- Incoming session deletion ignored checkpoint-busy results before moving DB/removing WAL, risking retained accounting. A newer worker commit addresses this; verify with an open read snapshot and later WAL writes. Also refuse linked session/database/archive boundaries before destructive mutation, preserving external bytes/modes. Preserve safe writer metadata and publish it before actual lifecycle mutations, accounting for Sessions' early dispatch; sanitize confirmation prompts through the existing human presenter.
- CLI collector must pin per-run source/binary/fixture/inventory/coverage identities and reject mixed evidence; strengthen exit, quiet-channel, deferred completion and bus-log assertions. Fix the palette source path/missing-token fallback and overbroad doctor mappings.
- MCP companion selection by mtime/exit zero is insufficient provenance; reject stale binaries and make failed fixture/server entry exception-safe. Do not promote partial HTTP proof into PASS. Its unconfirmed scripted delete case needs reconciliation with the explicit-confirmation contract while retaining original durability assertions and adding refusal coverage.
- Flake fixes must retain the original MCP 10s/5s and workflow outer deadlines; renewable progress alone is not a hard cap. Property additions must not reduce existing case defaults or weaken seeds/domains; diagnostic-on-rejection properties are not independent malformed-input rejection proof.
- The original security report's larger issues remain explicit: aggregate stream budgets, core automatic-export control sanitization, whole SQLite/parent-directory race hardening, ordinary-input credential handling, caller-supplied credential-file checks, secret heap lifetime, global HTTP quotas and dependency advisories. Leaf-marker/lock fixes do not establish complete filesystem safety. All twelve code-review fixes are integrated; do not restore old unsafe endpoint files during merges.

## Financial repairs in the pushed checkpoint

An offline regression exposed explicit proof/free-readiness code overwriting reported charges with zero. Before repair, one charged response led to four calls and a zero-cost summary. Preserve explicit receipts in both ledger and summary, infer zero only when free cost is absent, and stop the proof after nonzero or invalid billing. Successful and failed receipts retain 123 synthetic microdollars in the regression; invalid cost remains unknown. All 135 broader focused checks and four final proof-contract tests pass. The exact combined gate at `d45eed774` passes 3,870/0/17 plus formatting, strict Clippy and four scripts. This repair is included in pushed4f; the exact76a combined gate verifies its union.

A further local follow-up settles valid cost-only receipts independently of missing token counters. The binary regression reproduced a summary/ledger mismatch, then passes all five receipt variants; 24 focused checks and strict affected-package Clippy pass. Missing counters remain absent. The exact76a combined gate now covers this follow-up; the earlier D45 receipt alone did not.

## Validation history

| Source | Exact local outcome | Meaning |
|:--|:--|:--|
| Beta `a8dfd631` | 3,734/0/16; four scripts green; all seven CI jobs green | Published beta; Linux CI 3,732/0/16, Mac 3,730/0/14 plus docs |
| Stable `e020f3401` | 3,769/0/16; four scripts green | Earlier CI was superseded, not a successful stable platform receipt |
| `018808f97` | 3,810/1/17 | Reserved-money wording fixed in production by `51fe10bf4`; 104 focused passes |
| `700cf9f9c` | 3,855/5/17 | Two README contracts and three human/full-export test assumptions repaired by `68ee08194`; six focused passes; no audit assertions removed |
| **`3d8b4ab8b`** | **3,869/0/17; four scripts green** | Historical checkpoint; official CI success excluded by coordinator after overloaded/offline runner |
| **Local `76a3d58`** | **3,900/0/17; 424 targets; four required scripts green** | Live modes and bounded flake integration; later pushed as4f with targeted installer/MCP follow-ups |
| Local `d45eed774` | 3,870/0/17; four scripts green | Historical local checkpoint, later included in pushed4f |

Prior completed CI 47141883961 on `2ba7d618`: Linux 3,806/1/17, Mac 3,804/1/15; both failed only the repaired reserved-money wording, all five setup/shell jobs green. It was allowed to finish. No cancelled run is a green receipt. The 17 ignores are 16 prior Linux ignores plus the newly introduced manual perf benchmark, not weakened existing tests.

## Final version, receipts and cleanup

After all required inputs and evidence settle, use the verified release-mechanics bump tool to update seven root manifest strings and seven application lock entries to **1.0.0**; all seven crate manifests inherit the workspace version. Leave the independent no-panics audit tool's 0.1 version and historical proofs/media unchanged. Update current README/status/What's-new, docs, generated CLI/man/completions, assertions/snapshots, demo preflight version handling and a dated 2026-12-03 CHANGELOG section. Validate strict release notes/dist plan. Run the exact final gate and Linux/macOS CI on the actual final head before sending its hash; owner publishes/tags.

Logs: `/data/cache/targets/rc09/integration-logs`. Wiki checkpoint: `/data/cache/targets/rc09/wiki-checkpoint`, branch `docs/squad-v090-beta-integration`. Canonical `/data/wiki` has unrelated index/log conflicts: do not touch them. Archive immutable gzip receipts with explicit source/scope, update the compiled page/index/log, lint and push. Remove the clean wiki worktree properly before deleting the entire rc09 target after all release integration work finishes. Preserve the owner's filming artifacts outside that target.

Batch-six extra lint scope: an accidental all-tracked-shell invocation includes
historical docs/demo, media fixture and round-four capture helpers and exits 1
(SC2086/SC2012/SC1091/SC2155/SC2164/SC2016/SC2015). The unchanged historical
scripts remain explicit follow-up; the exact required CI shell glob passes under
0.12.0. Both receipts are retained. This does not change the 3,900/0 Rust gate.

## Latest first-run live evidence

Docs-only report commits7d7b06d2a and513e1ed4b are retained as b32727387 and
bfdcea1dd. Their report blob is identical to the source branch; **cc90c0395 code
is not an integration ancestor**. The report branch carried that code in its
ancestry, so a whole-branch merge was deliberately not used.

The initial b43/dev-null failures remain historical. The coordinator withdrew
that artificial null-file requirement. Corrected ordinary first-run tests on
cc90 show consent and picker/count fixes passing. A real paid Cheap roster,
chosen through setup in a fresh HOME, completed all five stages with Enter-only
choices for **0.293141USD**, reserved0, unknown0. One Nancy confirmation, no
attack evidence-format rejection. This satisfies one paid chain **on cc90 only**;
repeat it on the actual final candidate. Raw evidence is retained on dev3 at
/data/Projects/Squad-test-runs/first-run-live-cc90c0395/.

Free A/B remain quota-blocked until00:00UTC. On cc90, a validated typed key still
cannot be saved when no free model is usable; setup must handle that state rather
than dead-end. The lane also receives numeric Patch pricing and the destination-
writability proof before any check. Require updated full gate and applicable live
acceptance; old cc90 receipts do not validate its successor.

New `fix/v1.0.0-prd-quality` depends on the first-run branch: integrate it only
after that lane. It must cover the whole requested build, enforce declared
producer/consumer task dependencies, and label cost consistently with its ledger
scope. The completed cc90 PRD fails that strict quality check; native COMPLETE
alone is not document acceptance. Retain all historical spends/source labels.

`fix/v1.0.0-live-modes-r2` now owns quota pause/resume and Negotiate/Probe recovery
proof. Reconcile the existing parameter-routing patch through a final gated
union; old8426f1442 is not independently eligible. A paid19-mode pass is running
on dev2 with8USD cap; free19-mode testing resumes after reset. Root makes no
provider calls or additional spending.

## Active CI infrastructure incident

CI47193513601 Debian doctor setup failed at20:26:10 UTC resolving
static.rust-lang.org. Full dummy-credential setup passed. The coordinator confirms
journal evidence: the ARM64 lane launched a second dockerd in the host network
namespace at19:58:13 and20:25:53; docker0 vanished at19:58:15 and20:25:53.
The bridge was rebuilt at20:30, both Linux runners are online, and that lane is
forbidden from starting another daemon there. The CI worker removes leftovers
when idle. Do not change product code to hide this failure.

Let this full run finish, then rerun only Debian's failed job and count that
rerun, per explicit coordinator instruction. If either Rust job has a network-
shaped failure in the20:25–20:30 interval, rerun that affected job too and state
it in the receipt. Preserve initial failure and rerun scopes. Normal remote push
hold remains on4f until this run/rerun settles.

## Latest document and live-mode decisions

The coordinator assigned the four captured writer examples to saved-documents,
including copied evidence. **TUI Save and headless Save must share one builder
per mode**, with a comparison on the same fixture session.

Updated owner contract overrides the old multi-line provenance layout: **no UUIDs
or machine labels in document bodies**. One clearly separated final **Reference**
line contains the exact command reopening the session (and its necessary ID),
with no other machine-shaped detail. Run details shrinks to that line, not deletion.
Full machine detail stays available only through explicit JSON or verbose output.
Old multi-line Run details expectations are updated with that reason in the lane's
commit; do not restore the superseded layout during conflict resolution.

Live modes round two owns parameter-routing, quota exhaustion and the four-
participant recovery proof. Hold8426f1442 until its full green gate. A paid19-mode
pass runs on dev2 under an8USD cap; free testing resumes after00:00UTC reset.
These are coordinator-owned live runs, not permission for root provider calls.
The frozen first-run lane receives a successor commit proving destination
writability before any check. Require its updated full gate plus live acceptance
before merging; do not mistake oldcc receipts for the successor's gate.

Factory reconciliation also adds the missing ffprobe recorder prerequisite and a
regression proving absence prevents Cargo or VHS execution. Consolidated README
layout is retained, with main's operational recovery guidance in docs/install.md.
Installer and offline-room launcher bytes match main exactly. The coordinator's
bare-PATH real beta install/uninstall passed on Linux and Mac; root's new checks
are separately scoped offline contracts, not fresh native-Mac execution.

## Mechanics integration condition and CI wiring

Hold mechanics508984c58: tool/stable-plan/formula checks are verified, but its
exact scratch gate is red on Tournament peer-tied and two Tune timeouts. Those
failures are assigned to flake-hunt with **no hard-limit changes**. Use the bump
tool only after a green head including the fixes or a proven-unrelated receipt.

When eligible, apply docs/release/rehearsal/ci-bump-version.patch to CI in the
same integration so the tool's fixture/check runs from the first containing
commit. The coordinator explicitly authorizes using root's workflow-capable
credential. If the push is refused, hand exactly that patch to the CI lane on
dev2 and tell the coordinator; do not request new scope or claim CI wiring done.

Main00808ea82 Cargo discovery fix is merged, with reduced-PATH tests for both
installed and genuinely absent Cargo. Root also corrected ci-ensure-nextest's
check-before-PATH ordering in d35fd68; mainf87199d21 now contains the same script
change and merges as27104012b with an identical tree. Retain root's test additions:
stock-machine suite8/0, ShellCheck0.12 clean. These local changes are not pushed
while47193513601 is active.

## Batch-seven completed validation and pending receipts

Exact gate on7ea024af0 passes **3,900/0/17 across424 targets**, formatting and
strict workspace all-target Clippy clean. Setup, real doctor, Homebrew and
ShellCheck0.12 using the exact CI globs all exit0. This covers the factory main,
demo and Cargo-PATH reconciliations above. The receipt is
`docs/reports/v1.0.0-batch7-gate.json`; raw source-pinned logs are retained.
This receipt commit changes documentation only. Remote4f and its CI hold remain
unchanged; Linux Nextest is still running, macOS green3896/0/15 plus doctests.
Archive attempt1 and rerun only the confirmed-infrastructure Debian failure
after the workflow completes.

MCP/data338427add reports469PASS/1XFAIL/2N/A, zeroGAP, but its full gate is
explicitly pending. Read-only review found its source fingerprint omits compiled
SQL migrations and embedded Markdown prompts; reject stale helpers after those
inputs change. This was relayed to its owner through the coordinator. Other
previous artifact, cleanup, transport, OAuth and clock/race fixes are present
statically; runtime integration remains unverified.

Flakec68f82268 has bounded complete-workflow fixtures but still explicitly
requires its final full-green evidence. First-runc293a7ff8 has no updated full
green yet and still needs numeric Patch quotes and no-usable-model key saving.
Keep these source lanes held; no timeout or assertion weakening is authorized.

## Completed platform attempt and latest live report

CI47193513601 attempt1 on4f completed: Linux3898/0/17 in5307.690s plus
doctests; Mac3896/0/15 plus doctests. All other jobs succeeded except the
confirmed-infrastructure Debian DNS failure. Full attempt1 metadata and Linux
log were preserved before rerunning only Debian job144565170972. Its successor
144634631947 is running. Keep the push hold until this rerun settles.

Latest live report ba3dfb590 is cherry-picked **docs only** as981152a77. Its blob
is identical and c293 first-run source is explicitly not an integration ancestor.
Onc293, paid B saves its validated key and completes Survey after retry; Cheap
intentional stop/backtrack/resize recovery saves PRD. Mid completes with t and a
budget resume, so is not an Enter-only pass. Both PRDs cover the requested core
build in these runs but have prose dependency gaps. Free zero-model setup still
fails key persistence and numeric Patch quotes are absent on that tested head.
Round-four spend1.285970USD, task total2.454352USD, pending/unknown0. No root
provider calls. New8c5ddbf12 quote code is not yet final-gated or integrated.

Static review follow-ups were relayed to the lane owners before final gates:
- MCP source fingerprint now includes tracked inputs and SQL/prompt mutation
  checks; newe858e089d honestly marks fresh preparation/suite/gate pending.
- CLIc64f47f04 binds suite.py but not observations.py assertions or run-time
  coverage/inventory mappings. Require complete driver/registry/coverage pins
  and mutation refusal checks before accepting new-contract PASS rows.
- Saved-documentsf992eaa5a still emits Forecast source-reference labels in body
  and exempts them in its validator; generic text cleanup changes authored
  MAX_RETRIES and M1.P2.L3 prose. The final Reference contains only the reopen
  command; other machine labels belong only in explicit JSON/verbose output.
  Limit readable projection to typed writer-owned references.
These are static findings, not reproduced runtime failures; source lanes remain
held for repairs and exact final green receipts.

## Green platform boundary — 2026-12-03 22:10 UTC

CI47193513601 is now **SUCCESS** on4f8298ff: Linux3898/0/17 plus doctests,
Mac3896/0/15 plus doctests, all seven jobs green. The authorized Debian-only
infrastructure rerun succeeded as144634631947; attempt1 and attempt2 metadata
and logs are retained separately. No product code changed for that failure.
The hold on the previous run is satisfied. Push the current locally gated
factory/Cargo-PATH batch at this boundary, then hold that exact pushed head
until its CI finishes. No duplicate dispatch. Required final source lanes,
coverage closure and actual-final-head live acceptance remain pending.

New coordinator rules: ARM64verified95e065f27 stays after1.0. Take installed-
release verifiera0b95ed8d together with its Linux rehearsal only when the latter
reports. Mainf87199d21 container jobs are green. A matching test_demo import
error onsquad-ci-macos caused by the now-fixed Homebrew sqlite keg permissions
is an identified infrastructure rerun, not grounds for changing product code.
The numericquote P2s are with the first-run owner before its final freeze.

## Current push hold — 2026-12-03 22:12 UTC

Batch2475c59818b9b17a1479f9477197ad264800e796 is pushed; automatic
CI47214350498 is queued. Do not push again until it finishes. No duplicate
dispatch was used. All source changes are covered by7ea024af0 exact gate;
subsequent commits contain only reports/state/receipts. Beta remains frozen.

Two static numeric Patch quote defects in8c5ddbf12 were relayed and assigned
to the first-run owner before its final freeze: count the fully rendered system
prompt, including repeated supported override placeholders; ignore unused
alternates that cannot support the inherited reasoning/output configuration
when computing a healthy primary's quote. Forecast-only approval is not itself
a defect under the existing paid-chain scope. Preserve all original frozen
material, pricing/failover and one-use contest authority through integration.

## Batch-eight local source and completed focus

Two older final receipts were in completed worker handoffs rather than branch
docs: property1badf85c6 exact4538/0/15 plus fmt/Clippy; session6c073cf96 full
gate exit0 and both rename/delete journeys. Their reek thread IDs/receipt
positions are retained in docs/reports/v1.0.0-batch8-focus.json. These are
worker results, distinct from parent reproduction.

Property merge8b93204 preserves both test-support modules and all old domains
and seeds. The original parser256/Unicode128 budgets now use an explicit-default
helper honoring PROPTEST_CASES; new checks keep32 defaults. Parent focus:
**1234/0/0 across16 targets**, source inventory/negative guards pass.

Session merge47fdf1a preserves root's partial-commit result guard and bounded
locks. Snapshot changes were read; stale xz-only fixture additions were omitted
to preserve main's factory-Mac installer behavior. Seven neutral tests on
4456492 all failed, reproducing directory/database/hard-link aliases, redirected
receipt/archive writes and unsanitized confirmation controls. Repair e9b6029
rejects existing managed aliases before opening the store, creates the receipt
exclusively at0600, archives without replacing a ledger, and sanitizes the
confirmation. The archive link is synced before source unlink; interrupted
two-link retirement stays hidden. Busy-reader retention remains before those
steps. Static review found no blocker within scope; no broad namespace-race
audit is claimed. Parent focus **232/0/0 across12 targets** includes all seven
regressions, lifecycle, migration, CLI surfaces, TUI help/dead ends and both-size
picker PTY. The exact combined workspace gate is next.

Current remote2475 CI47214350498: Mac3896/0/15 plus doctests green; all5 auxiliary
jobs green; Linux still running. **Do not push until it finishes.**

First-runfc9fde7b0 has production identical to live-tested5a but an updated
final gate still had the fresh-key driver failure under repair; keep held.
Round-five live report876a016ac proves Cheap Enter-only saved PRD, all four
quota key-consent paths, numeric prices and paid-class preservation on5a. Mid
was stopped at PRD by the independent8USD ceiling, not a product cap failure.
Stale PRD prose/identifiers remain assigned to quality/document lanes. This
latest docs-only report is not yet cherry-picked while the source is pinned.

Plainfb8c4763c is now conditional for1.0: owner requires independent wick
line-mode review plus root's clean read, and forbids merging before that review.
Root read found numeric1/2/3 text answers consumed as controls, lost draft/mode
on admission cancellation, and destination checks/recovery absent before key
validation. Findings are with its owner; keep this head out, without holding
the tag for unresolved plain mode. TUI expected fixes still arrive only through
consolidated TUI after first-run; one paid-followup approval screen remains open.

MCPccf615902 is running new complete suites/gate after2475 and fingerprint fixes.
CLI8b6e94cdc has fresh manifest-bound evidence but final gate is pending. Linux
verifier96bc467a9 is a synthetic harness-proof milestone; six real container
rehearsals continue. Take its final branch together witha0b95ed8d only after the
Linux handoff. Mainf87199d21 is all-seven-jobs green. ARM64 stays after1.0.
