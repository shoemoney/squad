# Changelog and README truth review

- **613 non-merge commits** walked since the last beta; **130 merges** checked, **87 house-rule violations** (README/changelog not both changed against first parent).
- **24 grouped changelog omissions/drift findings:** **13** missing or insufficiently explicit in trunk; **11** additional newer-trunk details missing from the docs draft. **3 compatibility classification issues**. **0 confirmed fabricated or wholly reverted feature claims** in the proposed sections.
- **60 grouped README claim checks:** **52 TRUE**, **3 FALSE**, **5 CANNOT TELL**. FALSE groups: bare theme command, absolute billed-spend guarantee, current usable-model count.
- **1 beta upgrade note present and accurate for schema 27**; **3 schema-bearing docs need updating for pending schema 28**, plus the README-linked release summary and trunk changelog on merge.
- **7 workspace crates still inherit 0.9.0-beta.1**; **6 internal dependency requirements still beta**; CLI --version follows that beta package. Installer is dynamic and Homebrew is a template, not a pinned 1.0.0 formula.
- **0 prohibited AI author/co-author credits found**; **61 Mermaid diagrams read** (**9 README**), **0 definite static syntax defects found**. No rendering/build/test execution.

Snapshot and limits: read-only review on the ARM board; no cargo, builds, application execution, dependency installs, repository edits or pushes. Files in this review folder are extracted reading copies. `T` means release trunk `d3577a5e9319f14142c50640df45f8a8131453fe`; `D` means docs branch `def2d3239071031b6057ee14d1f44744acf4ca48`; `B` means beta tag `v0.9.0-beta.1` at `a8dfd63161d32c83c863bd0e2d572dc7130d5efc`. File:line references use the named tree, not the clone's default checkout. Short commit IDs below are unambiguous in this clone. Reviewed all of T:CHANGELOG.md:7–144 and D:CHANGELOG.md:7–149 (the proposed 1.0 material is still headed **Unreleased**), and all 637 lines of D:README.md. No current-head test pass or rendered Mermaid result is claimed.

## Release-sensitive omissions, worst first

The first thirteen items are absent or insufficiently explicit in **trunk's** 1.0 section. The docs draft fixes items 1–9 to varying degrees. Preserve those additions when merging, while also retaining the newer trunk entries listed afterward.

1. **Forward-only saved-data upgrade 26→27.** T:CHANGELOG.md:94–103 describes lifecycle features without the schema transition or downgrade consequence. `06caf0650` adds T:crates/squad-store/src/schema.rs:5,178–182 and migrations/0027_session_lifecycle.sql:1. B's schema is 26 and rejects newer versions. D:CHANGELOG.md:89 and D:docs/release/notes-v1.0.0.md:95–100 correctly add the missing warning. This is the highest-priority release note.
2. **Default judge changes from the Fable default to free Ernie when unset.** `f8daacf70`; T:crates/squad-protocol/src/config.rs:869 and roster.rs:10 versus B:crates/squad-protocol/src/config.rs:869. T:CHANGELOG.md:27–38 omits it; D:23 adds it. Do not confuse the beta's curated free-judge recommendation with its actual unset-config judge default.
3. **Four implicit default models change from live aliases to concrete pinned IDs.** Same `f8daacf70`; T:crates/squad-protocol/src/config.rs:417–424 pins Claude Opus 5.5, Fable 5.2, GPT 6.2 Sol and Grok 4.7. B used `~...latest` aliases. Saved/explicit selections win. T:CHANGELOG.md:27 omits it; D:24 repairs it. This changes cost/model behavior and should be under Changed.
4. **New paid presets and default Mid-price.** Same `f8daacf70`; T:crates/squad-tui/src/wizard.rs:363–367,446–484,802. Cheap/Mid/Premium choose three distinct proven models by relative price rank, can overlap, and fail closed if fewer than three qualify. T:CHANGELOG.md:27–38 does not introduce them; D:25 and README:97,387–393 do.
5. **New writer-version metadata and downgrade advisory.** `af7d0be75` introduces it, `3d8b4ab8b` hardens linked/FIFO metadata access, and `ec31c1f7c` defers writes until selection succeeds; T:crates/squad-cli/src/writer_version.rs:5,85–128; main.rs:490,528,633. T:CHANGELOG.md:94 omits the marker; D:90 adds it. Marker is advisory and cannot make schema 27 beta-readable; unchanged package versions currently prevent it distinguishing two beta-labelled builds.
6. **`catalog prove` no longer accepts an empty selection; malformed/negative/nonfinite budgets become usage errors.** `bed4617ef` introduces the required selection group and budget parser; `a016fe2b8` and `9900764aa` complete CLI contracts; T:crates/squad-cli/src/args.rs:985–1018 requires --free, --cheap or IDs and parses finite nonnegative --max-usd. T:CHANGELOG.md:114–115 only says generic consistent flags; D:113 makes the script-affecting change explicit.
7. **JSON help/version contract changes.** `521aa1893`, `a016fe2b8`, `4333a3b73`; T:crates/squad-cli/src/args.rs:622–643 returns schema-versioned records with type help/version and text under --json. T:CHANGELOG.md:114 only mentions build identity, not this compatibility change. D:114 repairs it. Existing plain-text parsers need an upgrade note.
8. **Private OAuth CA trust via SSL_CERT_FILE, with fail-closed invalid/empty bundle handling.** `d7391b963` introduced the private-issuer fixture/support; `82f8a0b8b` closes the empty-bundle case and `0dbbcb7ae` explains refusals. T:crates/squad-cli/src/mcp/http/oauth.rs:70–80. T:CHANGELOG.md:105–108 omits this; D:105 adds it.
9. **Outbound OpenRouter application attribution.** `a92f826e9`; T:crates/squad-agents/src/openrouter.rs:563–571 and catalog/mod.rs:263–271 send repository referer and Squad title, including public model GETs, not repository-hint GETs. T:CHANGELOG.md:127 only mentions cooldowns/structured replies/redaction. D:125 adds the observable header/privacy behavior.
10. **Reservations move across local midnight without charging started work to the wrong day.** `ae9abe1c9`; T:crates/squad-store/src/accounting.rs:268–286,534,615–618. Neither changelog explains the new-day quota continuation behavior. Existing broad budget bullets do not tell users why a paused run can be admitted/refused after midnight.
11. **Invalid TOKIO_WORKER_THREADS is rejected as configuration failure rather than panicking during startup.** `79f8fc845`; T:crates/squad-cli/src/async_runtime.rs:10–26 and main.rs:113–121. Missing from both 1.0 summaries. Mention only as operator-facing configuration behavior, not a changed worker default: the default remains min(available CPUs,4).
12. **Historical migrations preserve user indexes, views and triggers.** `378b67b81`, `dcfd7cbd3`; T:crates/squad-store/src/schema.rs:33–54,127–168. Neither changelog's generic replay-integrity bullet covers historical rebuilds destroying local schema objects. Relevant to older-than-beta upgrades, not a new beta schema transition.
13. **Resume argument normalization survives a tournament-entry token flag.** `267c234a6`; T:crates/squad-cli/src/args.rs:196–219 adds --tournament-entry-tokens to flags that consume a value, preventing that value from being mistaken for a command/message/resume ID; :365–367 gives the 256..8192 setting. Neither changelog explicitly notes this resume failure repair. Do not describe it as a new 8192 default or new removed flag.

### Eleven newer-trunk details missing from the docs draft

These are already represented in T's changelog, so they are **docs-branch drift**, not additional omissions from T. A merge must combine both versions rather than replace T's section with D's older text.

14. **Account-wide free daily-quota pause, local reset time and headless exit 7.** `377b7021b`, `8a94299c4`, `23a61440d`; T:CHANGELOG.md:50; T:crates/squad-cli/src/send.rs:419–422, crates/squad-core/src/router/free_quota.rs. D:38–52 omits the externally visible stop/retry/exit behavior; README:548–556 also omits it.
15. **Wait/Quit/idle Ctrl+C retain quota-paused queued work for resume.** `7c16464e7`, `9a07f79b9`; T:CHANGELOG.md:44; T:crates/squad-tui/src/recovery.rs and crates/squad-core/src/router/free_quota.rs. D's generic restart/cancel lines 58–64 do not describe this exception to ordinary cancellation.
16. **One-use paid quota continuation quote bound to exact contest/material/mapping/amount.** `1b636c1a5`, `838be23c8`, `23a61440d`; T:CHANGELOG.md:49; crates/squad-core/src/router/free_quota.rs and stage_approval.rs. D:51–52 only explains normal follow-up quotes, not quota continuation authorization.
17. **Provider request price ceilings frozen per funded attempt, exact decimal rate conversion, retained across repeated starts/catalog changes.** `ea4e9a271`, `200f0a003`, `997d9e039`, `90be3b49c`; T:CHANGELOG.md:46–48; crates/squad-core/src/router/executor.rs:610–654, crates/squad-agents/src/agents/mod.rs:110. D:49's budget/reply-size wording loses provider-routing semantics.
18. **Paid AND free model proof requests carry catalog ceilings.** `d34745241`, `9a07f79b9`; T:CHANGELOG.md:42; crates/squad-agents/src/agents/mod.rs and CLI catalog.rs probe path. D:44 only says to stop after an unexpected charge, omitting the request-side price guard.
19. **Costs reconciled once per attempt with microdollar rounding.** `359a3843b`, `50cddf778`; T:CHANGELOG.md:47; store/accounting.rs:704–723 and T:crates/squad-tui/src/save_peer.rs:3–22. D:19/43 broadly mentions costs but omits duplicate-attempt reconciliation and precision.
20. **Catalog retirement and updated metadata/prices/capabilities/provider/expiry audit.** `d7fd59235`; T:CHANGELOG.md:16–18; catalog.json hidden flags; agents/src/catalog/builtin-models.json. D has no Model catalog section. README's current count is consequently misleading (truth table below).
21. **Tournament identity masking preserves substantive numeric/software-version evidence, including old identity maps.** `84fc643eb`; T:CHANGELOG.md:13; crates/squad-core/src/orchestrator/tournament.rs:24–46. Entire Judging evidence section missing from D.
22. **Blow it up ruling status/schema alignment and unchallenged-vs-whole-report-fallback distinction.** `080f66611`; T:CHANGELOG.md:14; crates/squad-core/prompts/blow_it_up.rule.md:9–18. Also missing from D, affects interpretation of findings.
23. **Census phase-qualified totals and missing reviews; Crosscheck expired native work publishes terminal state and ends legacy headless runs.** `fbc4a4b0f`, `460d09a7f`, `ef3a4bc9d`, `c9ad66f70`; T:CHANGELOG.md:82–83; crates/squad-core/src/export/census.rs:75–80, router/crosscheck.rs:756–774. D:73/77 does not preserve these details.
24. **Four checked participants for Probe/Negotiate recovery (judge separate), fourth-ready selection/no-fourth explanation.** `b0f4cdd0d`, `23a61440d`; T:CHANGELOG.md:84; TUI guided.rs:754–759 and protocol parser errors.rs:137,247. D:82 only says offer model selection, leaving the minimum implicit.

## Unsupported, stale or misclassified changelog statements

- **No fabricated feature or wholly reverted feature found** in the complete 1.0 sections. The source/commit mapping below accounts for their feature groups. Many short “Fixed” lines are summaries of several commits; not every implementation or test commit deserves its own public bullet.
- **Compatibility heading issue 1:** T:CHANGELOG.md:50 files a new observable quota pause/exit-7 contract solely as Fixed under Money. Preserve the fix but add a Changed/CLI compatibility entry listing exit 7, no free-member retry cycling and resume behavior. `377b7021b`, `8a94299c4`; send.rs:419–422. D currently deletes the whole entry rather than classifying it.
- **Compatibility heading issue 2:** T:CHANGELOG.md:75 and D:68–69 file default human-vs-machine output entirely as Fixed. `62c7814e8`, `a016fe2b8`, `290dee398`, `1f2556f06` change observable stdout for export/catalog proof/plan. Tell scripts explicitly to use --json; D:69 is useful but still labels it Fixed. This is a script compatibility concern even if the change repairs the intended beta contract.
- **Compatibility heading issue 3:** T:CHANGELOG.md:100 presents session lifecycle as Added without the forward-only schema change. The associated upgrade belongs under Changed/Breaking as D:89 does. `06caf0650`, schema.rs:5,178. The new command itself is additive; the saved-data upgrade is not.
- **Do not reinstate the superseded Patch retry rule:** `54c558500` stopped after an automatic alternate; `67615e494` and `4271e025b` later exhaust all untried eligible physical bindings without cycling. T:66 and D:56 describe the final behavior correctly. No “one alternate only” claim remains in those sections.
- **Do not reinstate the superseded Linux shared-archive CI experiment:** `5b41ddccf` shared archives; `a37f93bf9` keeps native partitions after measured transfer costs. T:142 and D:147 say partitions, which is consistent with final CI. They do not promise an unqualified speedup.
- **Scope wording worth tightening:** T:52 says capped follow-up preserves Back default; the expert/ordinary path at now_what.rs:2399 does. Guided capped review can offer Run selected (README:400, D:media index:41). Say “ordinary expert Back default” to prevent readers generalizing it to every guided quote. D:41 already says ordinary cost confirmation.
- **There is still no actual 1.0.0 release heading.** T:7 and D:7 remain Unreleased. Appropriate for qualification; must become a dated [1.0.0] entry in the release change (along with the README, per house rule). Do not call this an already published 1.0 changelog.

### Commit support for the full proposed section (not just the findings)

Ranges below cover every bullet of D's 1.0 section; T's extra sections are covered by findings 14–24. Ranges are inclusive and may contain blank lines/headings.

| D:CHANGELOG.md lines | Supporting non-merge commits / source area |
| --- | --- |
| 13–19 | 90e370ad4, 2d34ab859, de349d204, 5343ca92a, 9e5a4cfca, d2096e409; core PRD scope/repair/final assembly and TUI stage-cost reconciliation |
| 23–25 | f8daacf70; protocol/config.rs:418–424,869; TUI/wizard.rs:446,802 |
| 27–36 | ee86c2464, 17a2f7a18, f8daacf70, fe683c345, c293a7ff8, 7721911c0, 53fb4dbc5, 5e9cf42fa; CLI wizard/startup/ping |
| 40–52 | 43740573f, ee86c2464, eaa9a53bd, b29c6c186, 006831f80, 5044bf5c9, 290dee398, 1f2556f06, 8c5ddbf12, 116a65859, 8c5017683, 1691ffe81, ceaf7ef36, 531087593; accounting/admission/stage approvals |
| 56–64 | 67615e494, 4271e025b, bec3ead9c, d88a6a21f, 8b17340ed, f8daacf70, 8c5017683, cf20f4504, cc90c0395; failover/followup PRD route |
| 68–73 | 62c7814e8, 8c6861ad1, 5703dd4c6, a2ff81a75, c5ec4b02e, 48fad8ba5, 975870a8d, 97366c44d; CLI presentation/export and core writers |
| 77–85 | c3c917e12, c9ad66f70, 48fad8ba5, 5d2e620de, b0f4cdd0d, 97366c44d, 59b9a604b, 8254729ae; mode runtime/input/output |
| 89–90 | 06caf0650 (schema), af7d0be75, 3d8b4ab8b, ec31c1f7c (writer metadata); schema.rs:5,178 and CLI/writer_version.rs:85 |
| 92–101 | a2289a0b2, e9b6029c7, 6adb949ba, 06caf0650, 738226bc2, cd5f9dd72, 710f8907c, 6998ce217, 3d5753d50; session discovery/retirement/locking |
| 105–109 | d7391b963, 82f8a0b8b, 0dbbcb7ae, 7bd73d61a, 77c709c02; MCP HTTP/OAuth, environment and cleanup |
| 113–121 | a016fe2b8, 4333a3b73, 521aa1893, 932cbe244, 79f3459fc, a2786a79e, f27bdd904, 6b73db085; CLI parsing/build identity/installer |
| 125–137 | a92f826e9, c6898d100, a641112ba, 66b127673, 0a67285bf, 78cb7768a, 60e1d54e2, 7259f5c22, 519fe4f4d, 5ec6e9515, 1608f675c, b34f4d76b, acf691aab, 75db6a63b, 249f793c3, d3d7291fa, 0cd092046, 2b2745874; transport/store/render/input |
| 141–143 | 94591e8ed, be6141738, 552d38c13, 4dadc9a96, d6c2f767e, 430cf75ec, e11060a03, 3d78464c2; documentation/media/installed verification |
| 147–149 | 4f43005f1, a37f93bf9, 4fc91de6a, 83fd281f2, 12827a638, 6adb949ba, 7b0dc76f1; CI inventories and coherent-frame/source-bound evidence |

## README claim ledger

Every command/flag/key/path/number/platform occurrence is represented below; repeated occurrences are grouped. TRUE means consistent with source or explicitly dated repository receipt, not a new execution pass. CANNOT TELL is deliberately used for external publication/provider policies, future commitments and human qualification state. No quantitative speed claim occurs in this README. Screen image width/media-query numbers are presentation attributes. The cost bars are illustrative: exact dollars, not character counts, are the quantitative claims.

| D:README lines | Claim (all repeated occurrences grouped) | Verdict | Evidence / qualification |
| --- | --- | --- | --- |
| 6–9 | Badges: prerelease; latest 0.9.0-beta.1; 1.0.0 in qualification; Apache-2.0 | **TRUE** | Tag order ends at v0.9.0-beta.1; T:Cargo.toml:6 remains beta; D:docs/release/notes-v1.0.0.md:3 calls it unreleased; LICENSE:1. Badge URLs decode latest-0.9.0--beta.1, 1.0.0-in%20qualification, license-Apache--2.0. No hidden test-count badge. |
| 7,19,33,47,64,76–85,562–568 | Published beta, latest stable v0.8.0, current Homebrew tap has no beta formula | **CANNOT TELL** | Git tags support version order but do not prove GitHub Release publication, latest redirect or external tap contents. T:install.sh:249 resolves releases/latest dynamically. No installer or brew was executed. |
| 19,406–415 | Cheap receipt $0.293141 including $0.064445 setup; stages $0.022682/$0.018665/$0.003427/$0.085815/$0.098107; rounded headline $0.29 | **TRUE** | 225c05835:docs/reports/v1.0.0-first-run-live.md:98–118 records exactly these historical amounts; arithmetic sums to $0.293141. Historical receipt, not a current tariff. |
| 417–426 | Mid receipt $0.859450 including $0.064547 setup; stages $0.087156/$0.061356/$0.009166/$0.292955/$0.344270 | **TRUE** | 225c05835:docs/reports/v1.0.0-first-run-live.md:272–291; arithmetic sums to $0.859450. Excludes discarded setup $0.067105, as the report distinguishes. |
| 31 | Rust/Ratatui, OpenRouter calls and local SQLite | **TRUE** | T:Cargo.toml:1; crates/squad-tui/Cargo.toml:26; crates/squad-agents/src/openrouter.rs:537; crates/squad-store/src/schema.rs:9. Production provider; synthetic fixtures are labelled separately. |
| 31 | 30+ catalog, 11 free/23 paid specifically at c1d41a628 | **TRUE** | c1d41a628:catalog.json has 34 hint rows, 11 :free IDs and 23 other IDs. This is a historical metadata count; see FALSE current shipping claim below. |
| 31 | 4,000+ tests; 4,050 passing specifically at 2380d62ae0 | **TRUE** | D:docs/reports/v1.0.0-first-run-and-attack-recovery.md:4,64 records 4,050 passes and 17 ignored entries across 432 summaries at that commit. Source receipt checked; no tests rerun, and no claim about current-head pass count. |
| 22,57,81–85 | curl installer URL, pipe-to-bash and download-to-install.sh forms; --version v0.9.0-beta.1 and --dir "$HOME/.local/bin/squad-beta" | **TRUE** | T:install.sh:56–102 parses --version/--dir; :430 preserves explicit tags; :474–491 unpacks and installs squad. Commands are syntactically consistent. Success/download availability is not established here. |
| 58,64 | PATH ~/.local/bin; Checksum verified.; installed binary path | **TRUE** | T:install.sh:61,311,472,491. Actual output expands HOME to an absolute path; README uses ~ as shorthand. |
| 51,542 | Shipped targets macOS ARM64 and GNU Linux x86_64, glibc 2.35+; no prebuilt Intel Mac/Windows/Linux ARM64/musl | **TRUE** | T:install.sh:163–202, Cargo.toml distribution targets; .github/workflows/release.yml target matrix. This verifies configured artifacts, not execution on those platforms. |
| 52,544 | Bash/curl/CA certificates/tar, xz unless tar handles it, SHA-256 utility; no awk; prerequisite checks before archive download | **TRUE** | T:install.sh:109–160,424–426,460–464; tar liblzma exemption :130–134. Source prerequisites Git/C compiler follow Rust native dependencies; no build attempted. |
| 53,555 | Minimum terminal 80×24 | **TRUE** | T:crates/squad-tui/src/layout.rs:4–5; screens.rs:79. |
| 54,226,385,615 | Free models work without a card; current provider availability/rate policies | **CANNOT TELL** | Provider account/card policy is external. T:crates/squad-protocol/src/config.rs validates a key and agents call OpenRouter; this code cannot prove no-card eligibility. |
| 59,64,500 | --version prints package version plus source commit/build date/target on candidate | **TRUE** | T:crates/squad-cli/src/args.rs:9; build.rs:47–54. Package is still 0.9.0-beta.1, not 1.0.0; stable v0.8 output is a separate published-build claim. |
| 60–70,95–114,504–505,565,567 | setup, auto setup for missing/invalid key, implicit default roster consent, masked key, only finish/explicit save persists it; --env-file path | **TRUE** | T:crates/squad-cli/src/main.rs:391–434; args.rs:52–54,269–273; wizard.rs; crates/squad-tui/src/startup.rs. f8daacf70, fe683c345, c293a7ff8, 7721911c0. Writable destination and key checks may add steps to the simplified diagram. |
| 72,88–89,336 | Bare squad creates new session; -r newest; -r UUID or unique prefix of at least eight; sessions lists IDs | **TRUE** | T:crates/squad-cli/src/args.rs:49–51,309–317; sessions.rs selection/lookup; main.rs session allocation. 6998ce217, 3d5753d50, 06caf0650. Explicit resume avoids creating a new room. |
| 72 | Build a plan / Break something / Just chat; Tournament workflow and next Enter actions | **TRUE** | T:crates/squad-tui/src/guided.rs; now_what.rs:1470–1641; guided_chain_review.rs:76. Admission can require explicit choices; README also describes checks/recovery. |
| 72 | /save [path], result file name, finished PRD -prd.md | **TRUE** | T:crates/squad-protocol/src/parser/parser.rs:725,924; crates/squad-core/src/router/bass_ackwards_prd.rs:1266; runtime/bass_ackwards_prd.rs:137; crates/squad-tui/src/save.rs. |
| 72 | Linux ~/.local/share/squad and macOS ~/Library/Application Support/squad | **TRUE** | T:crates/squad-protocol/src/config.rs:378–409,548–558. Defaults only; --data-dir, SQUAD_DATA_DIR and XDG overrides apply (upgrade note lists these). |
| 78,542,544,627 | Pinned source Rust 1.99.1 | **TRUE** | T:rust-toolchain.toml:2 pins 1.99.1; Cargo.toml:10 declares rust-version 1.99. Pin and minimum are distinct; no compilation tested. |
| 97,387–393,566 | Cheap/Mid/Premium, Mid default, three distinct proven paid models, relative rank and possible overlap | **TRUE** | T:crates/squad-tui/src/wizard.rs:363–367,446–484,494,582,802; f8daacf70. Fewer than three eligible models means no preset, with custom/retry choices. |
| 98,125–149,153–156,194,203–209,564 | Tournament → Blow it up → Patch → Negative Nancy → PRD; early PRD/More actions and checked recovery | **TRUE** | T:crates/squad-core/src/router/guided_chain.rs:59–270; crates/squad-tui/src/now_what.rs:1470–1641; followup_recovery.rs. This is available guidance, not a guarantee every model run succeeds. |
| 169–193,219–220,271–272 | Tournament independent entries, blind peer scoring, lowest eliminated, champion; judge option | **TRUE** | T:crates/squad-core/src/orchestrator/tournament.rs:50; router/tournaments.rs; protocol/src/parser/types.rs:672. Peer ballots exclude their own entry; configured judge/ties are explicit exceptions to the simplified prose. |
| 228,303 | Trace uses supplied packet, not web research | **TRUE** | T:crates/squad-core/src/router/trace.rs; agents/src/openrouter.rs request plugins disable web; mode prompt contracts. |
| 31,40,232,256–262,265,587 | 19 modes; groups 4 compete/5 challenge/6 build/4 check | **TRUE** | T:crates/squad-protocol/src/parser/types.rs:645–680 registers exactly 19 distinct modes plus why_it_fails alias. README category membership sums 4+5+6+4=19; grouping is editorial. |
| 271–274 | Commands $debate, $tournament, $survey, $rank and their descriptions | **TRUE** | T:crates/squad-protocol/src/parser/types.rs:672–680; crates/squad-core/src/router/{debates,tournaments,survey,rank}.rs and orchestrator equivalents. Optional Debate judge, pair comparisons and cycles are implemented. |
| 280–284 | Commands $grill, $census, $crosscheck, $blow_it_up, $negative_nancy; $why_it_fails alias | **TRUE** | T:crates/squad-protocol/src/parser/types.rs:651–654,672–680; corresponding core router/orchestrator modules. Census human revision and Nancy rewrite/second attack are native stages. |
| 290–295 | Commands $forge, $probe, $decide, $forecast, $negotiate, $bass_ackwards_prd and stated outputs | **TRUE** | T:crates/squad-protocol/src/parser/types.rs:672–680; corresponding core router/orchestrator modules. Forecast freezes event/date; Negotiate saves hypothetical playbook, not a binding agreement. |
| 301–304 | Commands $readback, $debug, $trace, $tune and stated human/supplied-evidence workflows | **TRUE** | T:crates/squad-protocol/src/parser/types.rs:672–680; crates/squad-core/src/router/{readback,debug,trace,tune}.rs. No local test runner or web research is implied. |
| 327 | d toggles technical details in result reader | **TRUE** | T:crates/squad-tui/src/help/bindings.rs:525–531; now_what.rs reader handler. |
| 341,525 | F1 context help | **TRUE** | T:crates/squad-tui/src/help/bindings.rs:178; app.rs help precedence; startup.rs:1128; theme/picker.rs:143; session_picker.rs:117. Static inspection, not every-screen runtime verification. |
| 354,517 | Bare squad theme lists or creates themes | **FALSE** | T:crates/squad-cli/src/args.rs:261–267 requires a ThemeCommand; :965–980 defines list/new. Use squad theme list or squad theme new NAME. The table can label a command family, but the explicit sentence says the bare invocation works. |
| 356 | /theme, Up/Down preview, Enter keep/save, Esc restore | **TRUE** | T:crates/squad-tui/src/theme/picker.rs:149–202. Save can fail and then only applies in the current room; that failure is explained by the app. |
| 364,382,440 | Likely/maximum quote for paid chain stages; whole-chain review; capped partial result if affordable likely work exceeds reservation | **TRUE** | T:crates/squad-core/src/router/guided_chain.rs; stage_approval.rs; crates/squad-tui/src/guided_chain_review.rs:76–98; followup_prices.rs; now_what.rs:2386–2441. 8c5ddbf12, 1691ffe81, 1b636c1a5. |
| 371,378 | Never over limit / spending never passes the limit, literally including final provider bills | **FALSE** | T:crates/squad-store/src/accounting.rs:133–160 enforces admission and reservations, but :704–723 adds the actual reported charge without clamping to the reservation/cap. Provider max-price routing (crates/squad-core/src/router/executor.rs:610–654) constrains requests, not arbitrary provider billing. Say admission stays within the cap; unknown/delayed/incorrect bills remain accountable. |
| 383,532 | Ordinary expert confirmation defaults Back; Y/--yes approves; approval does not raise daily cap; guided Enter follows selected checked action | **TRUE** | T:crates/squad-tui/src/now_what.rs:2390–2400 initializes Back for ordinary follow-up; guided handling is separate. crates/squad-core/src/router/preflight.rs and store/accounting.rs:133 enforce cap; CLI args.rs:383–385 declares yes. |
| 384,467 | Paid replacements retain price class/call bound; free replacement stays free; completed work retained | **TRUE** | T:crates/squad-core/src/router/failover.rs:158–207,486; 07b1c433c, 67615e494, 8c5017683; approval changes are explicit choices. |
| 196,385 | Free models cost nothing as an unconditional billing promise | **CANNOT TELL** | Zero catalog prices authorize free work; code nevertheless handles unexpected free-model charges (006831f80 and catalog proof stopping). Provider billing cannot be guaranteed by this repository. Prefer catalog-priced free, subject to reported provider charges. |
| 400 | Fixture prices $0.50 cap, likely $0.07, uncapped maximum $0.89 and Run selected; Back free | **TRUE** | D:docs/media/v1.0.0/index.md:41 records the capped screen, explicit synthetic scope and that the recording stops before approval. Historical fixture values, not real prices or a current default cap. |
| 437–438 | SQUAD_DEBATE_CONFIRM_USD=2; SQUAD_DAILY_MAX_USD=150 | **TRUE** | T:crates/squad-protocol/src/constants.rs:162,165; config.rs:788–803 parses overrides. Threshold applies to expected cost; daily ledger is per session. |
| 196,224,438–440,488 | Daily admission limit and reservations scoped to a session; unresolved receipts may hold funds | **TRUE** | T:crates/squad-store/src/accounting.rs:43,133,571,731; each session has its own DB (CLI sessions.rs); MCP uses the same room. External account-wide free quota is a separate newer limit, not described in README. |
| 446,458,467 | Selective failover, same role/input, peer ballot assigned voter and Tune frozen executor; may end failed/partial | **TRUE** | T:crates/squad-core/src/router/failover.rs:30–52,65–75,158–219. Automatic recovery is selective, as later prose qualifies the short headline. Account-free-quota pause bypasses ordinary replacement; explicit continuation is separately authorized. |
| 446,465 | Old failover recording does not name replacement inside saved reader; qualification fix wording | **TRUE** | D:docs/media/v1.0.0/index.md:43 explicitly records that limitation. This is a statement about the recording, not proof that current trunk still has the defect. |
| 472,488 | squad mcp; stdio/authenticated Streamable HTTP; five direct reviews and explicit paid max_usd; self-confirm separate opt-in | **TRUE** | T:crates/squad-cli/src/args.rs:274–281,333–361; mcp/mod.rs:195–274; mcp/backend/modes.rs:386–578. HTTP auth paths implemented under mcp/http/. |
| 490–492 | 13 tools in fixture discovery | **TRUE** | T:crates/squad-cli/src/mcp/mod.rs:195–369 contains 13 #[tool] registrations; D:docs/media/v1.0.0/index.md:39 records actual fixture handshake. Five direct tools are a subset. |
| 504–516,518 | Command inventory squad/setup/modes/run/send/mcp/export/catalog/models/sessions/completions/man/doctor/help | **TRUE** | T:crates/squad-cli/src/args.rs:237–331,983–1040,1056–1086. run and export are command groups requiring arguments (run plan GOAL, export SCOPE); catalogue/models/sessions inspect; completions takes a shell; help is generated by Clap. Family labels are not all complete invocations. |
| 513 | sessions list/rename/delete | **TRUE** | T:crates/squad-cli/src/args.rs:1056–1086; sessions.rs lifecycle implementations; 06caf0650, 8e4ee5311, 738226bc2. Rename/delete need explicit ID, and delete confirms. |
| 514–515 | completions bash/zsh/fish; man roff | **TRUE** | T:crates/squad-cli/src/args.rs:237–250; main.rs:125–154 uses clap_complete/clap_mangen. 521aa1893, a016fe2b8. |
| 526–527 | Ctrl+P palette; Ctrl+G guided/expert | **TRUE** | T:crates/squad-tui/src/help/bindings.rs:150–163; app.rs action dispatch. |
| 528–530 | Ctrl+C cancels while working and exits idle; Esc returns | **TRUE** | T:crates/squad-tui/src/help/bindings.rs:180–209; app.rs quit and escape handlers. Draft confirmations and quota-paused resume preservation qualify exit/cancel; generic key table is intentionally short. |
| 532 | squad send quoted @all message --yes --json | **TRUE** | T:crates/squad-cli/src/args.rs:364–399; global --json :15–17; send.rs submit/output; store/accounting.rs admission. No shell interpolation in the example’s single quotes. |
| 536 | Command inventory source c1d41a628 | **TRUE** | The listed command families exist in both c1d41a628 and T args.rs. This is a dated inventory check, not a current-head binary test. |
| 550–556 | setup for key errors; cheaper/reduced work for DAILY_MAX_REACHED; refresh COST_UNKNOWN; close locked session; context recovery; modes/send/MCP in plain mode | **TRUE** | T:crates/squad-cli/src/onboarding.rs; core/src/contest_failure.rs; crates/squad-core/src/router/prd_recovery.rs; CLI sessions locks; protocol ErrorCode and CLI diagnostic handlers. Reducing work may still be insufficient, so these are recovery options, not guaranteed fixes. |
| 542,578,589–592 | Linux ARM64/musl in 2.0, numbered plain mode next, future seat/media/web/sign-in plans | **CANNOT TELL** | D:ROADMAP.md states these intentions; no current implementation proves future delivery. README correctly says planned/no promise. No release timing or speed guarantee is made. |
| 587 | 19 modes/guided chain/failover/tool server existed in beta | **TRUE** | B:crates/squad-protocol/src/parser/types.rs; B:crates/squad-tui/src/guided.rs; B:crates/squad-core/src/router/failover.rs; B:crates/squad-cli/src/mcp/mod.rs. Public publication itself is not proved by Git tags. |
| 588,598,616 | Qualification incomplete; recordings predate release trunk; human screen-reader/native terminal verification unfinished | **CANNOT TELL** | Source reports expressly retain these limitations. Reading cannot prove current human-verification completion. Treat them as limits, not successful platform certification. |
| 13,25,118–121,153–163,185–189,313–317,323–325,334–345,352–354,397–400,462–465,490–500,612 | Recording filenames, version labels and synthetic scope | **TRUE** | All referenced docs/media paths exist in D; D:docs/media/v1.0.0/index.md:3–43 supplies version/build/fixture provenance and limitations. Git tree existence and provenance were checked; image pixels and playback were not re-reviewed here. CSS height/width/media-query values 78/380/700 are author-selected attributes, not product performance claims. |
| 617 | Catalog ships 34 OpenRouter models, 11 free/23 paid, as a current usable roster | **FALSE** | T:catalog.json still has 34 metadata rows but 10 hidden (24 unhidden hints). T:crates/squad-agents/src/catalog/builtin-models.json has 20 endpoint rows (9 zero-priced/11 paid), one hidden by hints; catalog/mod.rs:440–470 filters hidden/nonfree/non-tool discovery. Runtime catalog is merged/fetched, not 34 selectable shipping models. d7fd59235 retired missing models. |
| 4,13,117,152,185,396,461 | Banner six illustrative seats; HTML height 78, width 380, max-width 700px close-up selection | **TRUE** | D:docs/media/banner.svg:3 expressly describes six illustrative seats; README attributes are 78/380/700. They are display choices, not roster size or app limits. Seven implicit default model IDs in config.rs:417 do not make an illustrative six-seat banner false. |
| 623 | Apache-2.0 license | **TRUE** | D:LICENSE:1 and T:Cargo.toml workspace license. Badge encodes Apache--2.0 correctly. |

## Upgrade note and pending schema 28

**Yes, beta upgrade notes exist.** D:README.md:45 links D:docs/release/notes-v1.0.0.md:95–102. They name schema **26→27**, say beta cannot reopen the upgraded DB, require closing every process and copying the whole effective data root, distinguish legacy squad.db.pre-sessions from a complete backup, and describe rollback by restoring the complete copy (losing subsequent changes unless exported separately). D:docs/data-compatibility.md:3–25 correctly distinguishes schema-26 beta/stable compatibility from the candidate's schema 27 at :52–58. T:crates/squad-store/src/schema.rs:5,28–31,178–182 supports this. No automatic full-directory recovery backup exists in the inspected schema-27 code.

**Schema 28 is pending, supplied in the review brief, not present in either frozen source snapshot.** No commit ID, recovery-copy filename or restoration guarantee can honestly be assigned to that in-flight work. When it lands, update all of:

- D:CHANGELOG.md:89: change the target to 28 and name/qualify the automatic recovery copy.
- D:docs/release/notes-v1.0.0.md:98: 26→28, purpose/location/scope/retention of the recovery copy; distinguish it from a full-root backup. :100 must say schema 28 and give verified restoration/downgrade steps. Keep :97's manual full-directory backup recommendation unless the new code truly replaces that need.
- D:docs/data-compatibility.md:52,54: schema-27/no-automatic-copy wording will become stale. Path table :34–43 must include the actual recovery-copy path once established.
- D:README.md:45: link remains useful, but any inline upgrade synopsis added for 1.0 must name 28. The current README itself does not assert a schema number, so do not invent a stale README “27” hit.
- T:CHANGELOG.md:94: retain the docs upgrade entry and update it together with README on the schema-28 merge. Also amend release notes/compatibility examples and tests from the actual implementing commit; an automatic DB copy is not automatically a promise of complete application rollback.

## Version-string inventory

| Location | Snapshot value and assessment |
| --- | --- |
| T and D:Cargo.toml:6 | **0.9.0-beta.1**, still beta. Workspace package version is not 1.0.0. |
| T and D:Cargo.toml:23–28 | Six internal dependency requirements still **0.9.0-beta.1**. Must move together with the workspace version for release. |
| crates/squad-{agents,cli,core,protocol,store,test-support,tui}/Cargo.toml:4 | All seven use version.workspace=true, hence beta. Their rust-version.workspace entries are compiler minimums, not app versions. |
| T:crates/squad-cli/src/args.rs:9; build.rs:47–54 | --version is derived from CARGO_PKG_VERSION, so source builds print **squad 0.9.0-beta.1 (commit …; built …; target …)**. No hardcoded 1.0.0 override. JSON version returns this text through args.rs:635. |
| T and D:install.sh:18,58–80,249,430–436 | No stale hardcoded application version: empty default SQUAD_VERSION chooses GitHub latest stable; explicit tag accepted. Both installer help texts use a TAG placeholder rather than hardcoding beta or 1.0.0. Installer does not itself “become 1.0.0” merely because this branch is release trunk. |
| T and D:dist/homebrew/squad.rb:1,6,11,18 | **@VERSION@/@TAG@ template**, not an installable pinned 1.0.0 formula. render.py fills it using release metadata. External shoemoney/tap state is CANNOT TELL from this repo. |
| D:README.md:6–8,33,47,82,315,562,612 | Explicit prerelease/beta and v0.8.0 stable instructions remain. Correct for an unreleased candidate; update current-release language at publication. Preserve historical archive/recording labels. |
| D:docs/release/notes-v1.0.0.md:1–3 | **1.0.0 draft**, explicitly says rehearsal builds report 1.0.0 but importing their docs does not bump this branch. No contradiction with current beta manifest. |
| D:docs/media/v1.0.0/index.md:3–15; README:612 | 1.0 candidate recordings were built with a binary reporting **0.9.0-beta.1**. Correctly disclosed; refresh if claiming released 1.0 behavior. Directory name is not a build-version receipt. |
| D:docs/install.md; docs/homebrew.md; docs/getting-started.md | Distinguish stable v0.8.0, tagged beta and source candidate. These are channel-specific versions, not accidental mixed crate versions. |
| scripts/no-panics-audit/Cargo.toml:3 | **0.1.0** is the independent audit helper's own package version; not the shipped Squad version. |

No version bump or release was performed. A release change must also replace Unreleased with [1.0.0]/date and synchronize current README/badges, generated CLI/man/completion artifacts and published tap after the real artifact/version gate. Historical receipts should retain their original numbers.

## AI authorship and Mermaid

**AI author/co-author credits: zero found.** Searched the docs-branch tree and changelog for Co-authored-by, co-author/author attribution, written/generated/assisted-by wording combined with Codex, Claude, ChatGPT, Copilot, Cursor, OpenAI and Gemini. The sole short candidate in docs is D:docs/prd/03-command-grammar-and-parser.md:829 (“q1 authored by gemini”), which describes a room-message fixture, not authorship of Squad or its docs. D:CHANGELOG.md:1006 names Codex/ChatGPT as MCP clients, likewise not authorship. TUI test widget_case.rs:16 sets Actor::Member("claude"), also not a credit. No prohibited credit hit to remove.

**Mermaid: 61 fenced diagrams read across the docs branch**, including 9 in README, all docs/ diagrams and root/crate/script documentation diagrams. Inventory and full extracted blocks: mermaid-blocks.txt in this review folder. All diagram starts are recognized flowchart, sequenceDiagram or mindmap; fence/bracket pairs are balanced on manual inspection. The one sequence diagram D:docs/mcp.md:471 names Client, Server, Core and Provider; no participant named Box. No unknown diagram keyword, unbalanced shape bracket or reserved Box participant found. Repeated node declarations that change square shapes to decisions (for example docs/modes/debate.md:35–37 and bass_ackwards_prd.md:38–42) are legal node redefinitions, not unmatched brackets. Static syntax review only; no browser/renderer/dependencies were run.

## House-rule audit

Compared each of the 130 merge commits in B..T against its **first parent**; 87 fail to change both README.md and CHANGELOG.md in that merge result. A later docs cleanup cannot retroactively satisfy “same change.” This test measures file changes, not whether their prose was sufficient. Examples: ef3a1084a changes neither; 8b5c6473c changes changelog but not README; 2d71d967f misses README; ad9611f6d misses changelog. Full list follows the history inventory. No release tag newer than the beta exists in the fetched tag order, so this audit does not invent a completed 1.0 release change.

## Complete non-merge history inventory, grouped by area

All 613 entries from `git log --no-merges v0.9.0-beta.1..origin/release-1.0.0` are retained below (subject grouping; commits often span areas). This includes documentation, tests and CI rather than counting them all as omitted user features. The findings and support table above distinguish observable behavior from verification-only work.

### Tests and retained qualification evidence (267)

- `d3577a5e9` test(ci): 🍎 compare real paths so macOS temporary folders match in the installed-runner check
- `1f44e421a` test: 🧪 match retired-model scan counts in both rendered waits
- `acfaa65ab` test: 🧪 preserve scan and chaos coverage after catalog retirement
- `76e1954f4` test: 🧪 preserve committed quota pauses through wait and quit
- `c632b0b7d` test: 🧪 capture missing paid and free probe price ceilings
- `6909d6a1d` test: 🧪 prove quota and setup states through supplied binary
- `c1d41a628` test: 🖼️ retain compact menu footer in reviewed snapshots
- `27ff83336` test: 📋 refresh reviewed session-discovery source lock
- `7b0dc76f1` test: 🧪 wait for complete whole-path review draws
- `cba91e356` test: 🧹 consolidate identical session PTY copies after merge
- `bfbca6297` test(tui): 🧾 publish complete proof and external-volume gate blocker
- `c39d1e3ce` test: 🧪 isolate the price-routing fixture from shared cooldowns
- `66d19f3a3` test(tui): ⏳ observe coherent setup and recovered idle frames
- `1600f1b49` test: 🧪 retain identifiers across terminal soft wraps
- `b9465380e` test: 🧪 preserve wrapped terminal text and isolate copied-session fixtures
- `21608a721` test: 🧪 match the resolved judge diagnostic label
- `a3e62e155` test: 🧪 prove shipped default model and judge identities
- `7fcbaa0a8` test: 🧪 refresh evidence after damaged store diagnostic repair
- `f96eea7f9` test(tui): ⌨️ wait for rendered cost controls before fixture approval
- `d913aa811` test(tui): 🧪 restore qualified session picker PTY contract
- `a6a38393c` test: 🧪 require lifecycle controls and audit OAuth CA repairs
- `c3fa61d8c` test(tui): ✅ assert retry defaults and edited failed-result submission
- `afdf6ea87` test: 🧪 verify price receipts and focused recovery contracts
- `83e8a65b8` test(tui): 🧭 bound transcript focus navigation by all committed records
- `3802b57b4` test: 🧪 record combined session and installed artifact evidence
- `c35b1522b` test: 🧪 prove terminal JSON refusal and short session selectors
- `ce054d43c` test: ✅ record green workspace gate and dedicated target cleanup
- `a2e6b6f55` test: 🛡️ retain receipt removal as a delete safety failure
- `385a67691` test: 🧾 record observed delete safety behavior and real exports
- `6631a977e` test: 🛡️ prove lifecycle confirmation and pending delete safety
- `2380d62ae` test: 🧭 synchronize first-run decisions with structural setup state
- `60f0d00f7` test: 📋 record fresh merged UI proof and qualified session lifecycle
- `9cc0af428` test: 🔀 reconcile the reviewed lifecycle entry-point lock
- `53b3dbfee` test: 🗂️ cover empty session picker and restore its private data root
- `64b57ed4b` test: 🧪 isolate every retained failure on the latest trunk
- `96bc467a9` test: 🧪 record Linux verdict and source identity proofs
- `3e0b468b5` test: 🧾 retain complete source binding and isolation receipts
- `fc9fde7b0` test: 🧪 align explicit-save and numeric Patch quote contracts
- `445649278` test: 🛡️ reproduce session alias and confirmation hazards
- `7caf0a0c3` test: 🧭 prove overlay help priority above reader and debug panels
- `8f617e063` test: 🧾 retain the complete pre-update workspace gate failures
- `07ed764e8` test: 🧷 pin fixture selection and missing runner inputs
- `e79c6eae0` test: 📌 assert release provenance reaches suite processes
- `f869e8c6f` test: 📋 publish complete TUI and installed-beta evidence
- `f1d861147` test: 🧪 isolate controller provenance contract from subprocess mocks
- `92b998bf3` test: 🧪 prove Linux verifier fails closed for seeded faults
- `12827a638` test: 🔒 pin complete verdict manifests and frozen feature mappings
- `e822b5437` test: 🧪 verify picker action preconditions and declare audit hook needs
- `5d442706b` test: 🔎 recheck source binding before publishing the verdict
- `7364d8a12` test: 🧹 close source mutation bootstrap snapshots explicitly
- `83fd281f2` test: 🔗 bind manifests to all tracked compile inputs
- `c7d192ff0` test: 🧪 target an unproven current catalog model for shaky selection
- `b2b34ad32` test: 🔒 refresh inventory after PTY audit correction
- `30eff1a4a` test: 🧭 wait for reader paint and follow expanded transcript focus
- `338427add` test: ✅ close all MCP data proof gaps with strict receipts
- `cef0c415a` test: 📋 print every feature and transport in the final table
- `4842aefb0` test: 📦 record every installed beta coverage result
- `5880c34a1` test: 🧪 prove saved quota resume and Enter-only admission recovery
- `0a1873ed3` test: 🧪 follow the streaming Actions menu through cancellation
- `e3d439574` test: ✅ retire resolved TUI failure expectations after both-size proof
- `d337184e2` test: 🧪 exercise live case recovery and focused card controls
- `e975d8e2d` test: 🧹 distinguish terminal buffers during case cleanup
- `ea5cdbfdf` test: 🧪 require exact negative failures and correct injected clock scale
- `df4ef0140` test: 🧰 prove Cargo discovery under the installer user PATH
- `1b7818d31` test(tui): 🧭 assert real breadcrumb origins in follow-up fixtures
- `bc4eda34c` test(release): 🧪 reject candidate mutation between suites
- `cb8a95a95` test(release): 🔒 pin installed artifact across every suite
- `3f85b8b88` test: 🧪 pin artifacts and falsify async and transport false passes
- `4eab5e0c7` test: 🚫 reject failed owner processes even with passing rows
- `a596f4e58` test: 🔒 bind e2e evidence to immutable artifacts and exact registry
- `0b7131a76` test: 🧭 cover small-roster repair with catalog-selected models
- `6c6817fa1` test: 🔎 assert recovery surfaces and reject substituting PTY kits
- `41e9fc906` test: 🧪 keep paid-context recovery replay adversarial
- `e11060a03` test(release): 🧪 verify published artifacts in isolated homes
- `4f8298ff5` test: ⏳ retain the combined MCP startup response limit
- `c2362d476` test: 🧪 add installed-artifact selection and public beta proof
- `4ca53b735` test: 🧪 require terminal failure before per-mode recovery
- `5edce0b93` test: 📦 record published beta installed-artifact compatibility
- `d7391b963` test: 🧪 add installed binary mode and private OAuth issuer fixture
- `e61339872` test: 📦 drive installed artifacts and report development-hook requirements
- `3402ffac1` test: ⏳ retain the whole mailbox acknowledgement budget
- `3f33fbbc9` test: ⏱️ prove checkpoints cannot extend process deadlines
- `02b9e90a8` test: ✅ record passing release gate and completed flake-hunt cleanup
- `f65c69217` test: 🛑 prove stop confirmation and correct recovery coverage
- `5ff353e9d` test: 🧪 record quiet rechecks and reviewed CLI source lock
- `6c073cf96` test: 🧰 supply offline installer preflight prerequisites
- `b6e6b875c` test: 🧪 publish slice A action evidence and remaining defects
- `a1f2e8829` test: 🧪 verify session flag contracts and durable retirement
- `be859a9e6` test: 🧪 wait for each report page to render
- `cc8bb1458` test: ✅ retain five complete green mixed-condition confirmation suites
- `ad83bd0de` test: 🧪 pace report paging through visible document markers
- `1badf85c6` test: 🧪 review zero-width renderer in trunk TUI inventory
- `00ad27dc4` test: 🔒 refresh the final merged TUI source lock
- `844aa4cc8` test: ✅ retain complete green UTC and midnight shared-guard confirmations
- `958f1c26d` test: 🧪 refresh reviewed TUI source inventory
- `6f63d7fbf` test: 📊 retain correction history and explicit coverage gaps
- `d899e2a1e` test: 🧪 assert human Trace reference labels in workflows
- `b9663f6ac` test: 🔎 separate Crosscheck help from its blocked grid toggle
- `6173914d0` test: ✅ retain complete green shared-guard Tokyo confirmation
- `89f800fb1` test: ⏱️ wait for rendered origins and final exit receipts
- `586df4565` test: 🧪 assert document movement and durable hint effects
- `8186e4e12` test: ↩️ assert commands help restores its origin
- `c5294d9f4` test: ✅ retain complete green shared-guard Honolulu confirmation
- `f75115b0a` test: 🖱️ prove mouse focus and release startup guards
- `9da510a8f` test: 🧪 verify merged trunk property timing and record deadline flake
- `15670a111` test: 🗃️ expect schema 27 after historical Nancy migration
- `3a79c150e` test: 📊 retain workflow progress failures and passing guard regressions
- `ec43f967d` test: 🧪 refresh CLI proofs against release trunk
- `59ebbab86` test(core): ⏱️ synchronize public mode dispatch with committed progress
- `850b6257b` test: 🧪 verify raw export bytes through the machine contract
- `f1b0301f0` test(core): ⏱️ synchronize workflow completion on durable event progress
- `77dfb7e0e` test: 🎯 require exact cancellation and unproven-ready preconditions
- `0a2b5453b` test: 🧪 compare legacy migration version with fresh schema
- `d3fa7c2cf` test: 🕰️ make session prefix ambiguity independent of the clock
- `c6d1470ad` test: 🧪 inventory and drive every session editor control
- `5833cc4c8` test: 🧪 retain offline recovery route as a named failure
- `220cff425` test: 🧪 prove accounting pricing and judge recovery
- `6aff5a04a` test: 🧪 make the status details precondition deterministic
- `06338cbc9` test: 🧪 route all offline singleton planning stages
- `e50e29c74` test: 🧪 reproduce released migration index loss offline
- `ebbb76383` test: 📊 retain seeded-ledger failure and deterministic full E2E validation
- `61329d59d` test: 👁️ prove starter completion and report toggle repainting
- `979360eda` test(core): 🔒 include explicit seed in every ledger invariant check
- `8d8aabf63` test: 🧪 exercise chain corruption and result save repair
- `2461b03be` test: 🧪 integrate slice registrations and recovery evidence
- `8d0c5094c` test: 🧪 prove Trace claim advancement with two offline claims
- `dfc103e19` test: 🧪 capture short setup waits before their catalog deadline
- `3c09a1d05` test: 🧪 verify readiness cancellation leaves no contest rows
- `09a91011b` test: 🧪 require visible scroll movement and live Patch output
- `0c3911480` test: 🔄 refresh source references after the release trunk merge
- `d1b4dfcf3` test: 📊 retain complete calendar failures and passing boundary regressions
- `6d3346c26` test: 📚 reconcile moved source references after release merge
- `3baf1e1ad` test: 🖱️ target transcript wheel events in both layouts
- `1b68082ac` test: 🔁 cover unchanged attack retries and resumed recovery menus
- `7fb8943a9` test: 🔒 record slice driver and mapping fingerprints
- `1087fed62` test: 🧪 assert the focused retry hint and shared report controls
- `a015cdc8f` test: 🧪 preserve fixture SSE headers for merged provider validation
- `25397767d` test: 🧪 assert rendered selection and help state restoration
- `407c054bf` test: 🧪 retain staleness sensitivity after new migrations
- `f2114a233` test: 🧪 stabilize startup markers and validate copied content
- `45b0b925c` test: 🧪 reproduce released first-run and captured attack failures
- `ceff62e02` test: 🧭 verify live origins and retain inaccessible controls as failures
- `1015ce685` test: 🧪 verify lifecycle integration and writer version evidence
- `be0a49993` test: 🧪 share headline guards and cover ambiguous deadline packets
- `1f652cdf2` test: 🧪 support slice evidence while merged inventory awaits regeneration
- `a7445d753` test: 🌗 make calendar balances and settlement barriers deterministic
- `e3f19112e` test: 🧪 retain streaming stop defect and retire unused lock hint
- `51c183380` test: 🧪 validate result followups and explicit failure repair routes
- `6ea84e462` test: 🧪 cover slice C origins and persist row mappings
- `004bfbc61` test: 🧪 stabilize hint readiness and retain unreachable panel failures
- `4281e6fd1` test: 🧪 cover session lifecycle recovery and file retention
- `8e1d3a589` test: 🧪 observe focus and paging without copying user content
- `efdefad3a` test: 🧪 map contextual actions and correct credits back hint
- `64a6a09c8` test: 🧪 exercise readiness and recovery hint actions
- `fcd65b2bc` test: 🧪 cover slice D palette overlays and stage resumes
- `87b4b7f52` test: 🧪 add isolated help and binding journeys for slice C
- `2bd4abc68` test: 🧪 add slice A contextual hint journeys
- `4e4a85f5d` test: 🧪 add slice D mode failure recovery matrix
- `43040b610` test: 🧪 add slice B contextual key journeys and isolated mappings
- `38abab897` test: 🧪 isolate TUI slice mappings and journey registration
- `a9b5b0844` test: ✅ retain complete green slow-filesystem Tokyo confirmation
- `e82cefc85` test: ✅ retain complete UTC and midnight confirmation suites
- `2c705624e` test: ✅ retain first full green confirmation with durable-event guards
- `be804416c` test: 📊 retain full green Patch verification and tighten progress evidence
- `71f801d6c` test: 🔒 exclude lease renewals from workflow progress guards
- `ca3bd103e` test: 📊 retain stressed Patch failures and split-commit race evidence
- `fe66013a0` test: 🧪 isolate the successful JSON credential fixture
- `ad0ebfb9b` test: 🧪 exercise actual FIFO refusal in the logging guard
- `301b6c066` test: 🧪 use a valid alias in credential boundary coverage
- `65536ec73` test: 🔎 capture durable errors when terminal workflows stall
- `2ba7d6187` test: 🧱 commit Patch failure history before the next user retry
- `eb0d3c5ad` test(cli): 🔎 retain work diagnostics for stalled 8192-token chains
- `ee9016c20` test: 🧪 adapt replay tracing to patched SQLite bindings
- `a0bfda586` test: 🌗 retain timezone oracle evidence and deterministic durable-day checks
- `3142d5ab2` test(core): 🌗 verify canonical plan charges against the durable accounting day
- `e223f24a3` test: ✅ retain complete green 16-thread stressed verification
- `edb733058` test(cli): 🔔 await structural request acknowledgements in the canonical PTY audit
- `0ed431702` test(cli): 🔎 require one setup ping per distinct model
- `157ecf4af` test: 🧪 reproduce duplicate startup probes for shared model seats
- `eb953c879` test: 🧱 seed Patch recovery through a real durable commit
- `a3d6fa3f8` test(cli): 🧭 recognize the composer before exercising focus shortcuts
- `abb0bb1a9` test: 🧪 finalize merged binary evidence and release blockers
- `a60e32e66` test: 🧾 retain fixed-build inventory and midnight probe findings
- `75273e1df` test: 🌗 align midnight projections and rendered composer transitions
- `23085a40a` test(core): 🔔 preserve wake synchronization before awaiting ingress acknowledgements
- `a0fce6ff7` test: 🛠️ convert stored unknown counts to projection width
- `0d4b1233e` test: 🛠️ match daily projection count widths
- `cbea5ac49` test: 🛠️ qualify shared room-state accounting assertions
- `2a204756a` test: 🧾 retain all eight complete discovery runs
- `386b74acf` test(core): 🕰️ inject accounting days into budget fixtures
- `96bcd7e35` test(cli): 🔔 synchronize rendered menus and long guided-chain progress
- `bc9493931` test: 🧾 retain complete shuffled slow-filesystem discovery
- `42c9da5ed` test: 🧪 verify reflected credentials before durable storage
- `d04349189` test: 🌗 preserve opening dates and original-day charges across midnight
- `4153420a8` test: 🧪 isolate five-author recovery on a zero-cost roster
- `0af4f23a4` test: 🧪 archive merged release CLI process evidence
- `feda4afd4` test: 🧰 lease the third author with its frozen history checkpoint
- `1f3dcd7e6` test: 🧾 retain stressed Tokyo discovery results
- `e3ba690ac` test: 🧪 replay four failed authors before automatic fifth success
- `0fa29f30f` test: 🔀 derive shuffled scheduling from fresh test inventories
- `104e6b16f` test: 🧪 cover merged export permissions and credential redaction
- `c5a2a8bcf` test: 🧪 retain Patch exhaustion checks across fresh material
- `2c9267318` test: 🧾 retain complete serial run and await committed Survey progress
- `8130089c9` test: 🧪 finalize release evidence and workspace gate results
- `6b0f47faf` test: 🔬 retain clock calibration and distinguish interrupted probes
- `c7feef483` test: 🌗 distinguish current-day projections from lifetime ledger totals
- `bde605eb4` test: 🔔 synchronize recovery and workflow checks on durable progress
- `4d32cdbe9` test: 🕰️ isolate injected clocks and supervise accepted PTY progress
- `885064fa2` test: 🧪 prove doctor provenance and separate visual behavior ownership
- `c6efc7e79` test: 🧪 record MCP data evidence and remaining release blockers
- `49dd2bbad` test: ⚡ use the verified CI release binary in release fixtures
- `849bdfd37` test: 🧪 prove nested reports and freeze binary provenance
- `5073f09c2` test(cli): 🔎 count actual catalog proof requests
- `149daef59` test: 🧪 cover peer results free notices and numbered saves
- `cc8c77cd0` test: 🧪 exercise semantic validators and configuration boundaries
- `61f02660f` test: 🧪 record final TUI gate and remaining release gaps
- `2a2bdd486` test: 🧪 validate wire fields and task retention through real servers
- `92a067147` test: 🧪 publish TUI evidence and reconcile feature coverage
- `517876219` test(core): 🌗 preserve lifetime accounting assertions across midnight
- `6625fadbf` test(core): 🔔 synchronize maximum replay checks on committed progress
- `244f5b151` test: 📊 retain complete Tokyo stress run and midnight clock probe
- `d45180de5` test(cli): 📦 keep raw export verification in the machine contract
- `ff5f3d42a` test(mcp): 🔌 let the HTTP fixture own its ephemeral port from bind
- `c045a4bad` test: 🧬 record binary build revisions independently of report commits
- `148808c75` test(cli): 🧭 verify session selectors through the JSON contract
- `5f2bcc1b0` test: ⚙️ bound concurrent suites and share the owned stress load
- `46027aec7` test: 🛠️ isolate updater fixture environment across Bash versions
- `f48b8dc60` test(core): 📦 batch large context fixture deltas without changing answers
- `1c501e05b` test(mcp): 🔔 await workflow replies instead of transport deadlines
- `75ba171c8` test: 🔀 randomize suite scheduling with retained seeded priorities
- `6ad75e3cf` test(cli): 🧾 capture plain examples and successful catalog proof
- `f0c4b4844` test: 🌏 exercise disk contention and UTC midnight in the matrix
- `028f7b1a9` test: 🧪 exercise cumulative daily admission and retain prerequisite failures
- `c7b807493` test: 🛠️ make orphan scan socket reads blocking on Darwin
- `ee7240e2a` test: 🧪 extend CLI proofs and satisfy completion help contract
- `b5d6227a5` test: 📊 retain first complete 16-thread flake diagnostic
- `154ba6881` test: 🧪 reject stale registries and discover candidate PTY harnesses
- `ef52c2be6` test: 🧪 add mixed ledger properties saved artifacts and inventory mutation guards
- `65f504284` test: 🗂️ separate partial baseline and vary temporary filesystems
- `9900764aa` test(cli): 🧪 enforce human and JSON contracts across headless commands
- `d86fdc24c` test: 🧪 assert typed equality for stored wire round trips
- `5bb6183ef` test: 🔎 compare retained outcomes and document prior race fixes
- `8e4fad9d2` test: 🧪 cover large readers and report release gaps explicitly
- `0d23736e2` test: 🧪 cover migration history exports and model recovery with binary fixtures
- `65c1884a4` test: 🧪 cover stored mode loaders and document boundary inventory
- `0ab9b51b2` test: 📋 finish feature ownership and CLI input coverage
- `1f5e14221` test: 🧪 add reproducible flake stress matrix and retained evidence
- `cbf64c647` test: 🧪 extend wire round trips and add repeatable long campaign
- `74ec34139` test: 🧪 generate parser, renderer and replay boundary cases
- `af3e18ac3` test: 🧪 exercise themes recovery and reusable PTY contracts
- `3dc27ceb4` test: 🧪 add binary MCP and data release harness with feature inventory
- `5f4c60dd4` test: 🧪 reproduce run13 recovery retirement and author gaps
- `4c8a93bee` test: 🧪 derive release inventory and add offline binary runner
- `6bac666f0` test: 🧪 inventory TUI release features and add candidate PTY runner
- `bbc474a61` test(perf): 🧪 sample CPU inside proven eight-attempt overlap windows
- `edff2848c` test(perf): 🧪 follow the offer default back to the guided start
- `d9e9f6291` test(perf): 🧪 acknowledge the final guided offer with Enter
- `f4c2dcaa8` test(perf): 📊 retain CI-aware timing and sampling evidence
- `2d8c8bbf5` test(perf): 🧪 cover admission idle without repeating resume probes
- `85012951b` test(perf): ⚡ add sustained eight-stream probe settings
- `cc37c8ab3` test: 🧪 declare structured capabilities in workflow catalogs
- `b759d3430` test: 🧭 retain the unchanged model drawer title expectation
- `13fd41454` test: 💸 update model panel help title expectation
- `9b4fdad2e` test(perf): ⚡ measure completed guided screen transitions
- `8e26a0218` test(cli): ✅ require the labelled doctor credential failure
- `bed4617ef` test(cli): 📸 snapshot all help and verify offline command examples
- `8e23dc445` test(⚡): add offline reader and event replay measurements

### Documentation, media and reports (122)

- `4b6730e4b` docs: 📋 refresh PTY source references after catalog fixture updates
- `2e6b93c18` docs: 📋 record quota review blockers and corrected candidate
- `97b1a2184` docs: 📋 freeze combined quota routing and coverage scope
- `50a9a00e5` docs: 📋 record terminal fixes and reserved lane handoffs
- `df0d4ada6` docs: ✅ seal free-pass defect evidence and handoffs
- `fd1c4d31a` docs: 📋 reconcile free-pass defects against release lanes
- `dc36568d0` docs: 📋 freeze expanded release batch and source-bound qualification
- `ba8ba62ef` docs: 🧾 preserve deferred recovery checkpoints
- `e5e180144` docs: 📋 freeze source-bound MCP and data qualification evidence
- `c09afb3f1` docs: 📋 freeze qualified terminal and verifier batch scope
- `fca2d4c47` docs: ✅ record crate gate after release trunk merge
- `48cdeeafa` docs(tui): ✅ refresh completed inventory and retain gate diagnostics
- `5111c4e53` docs: 📋 preserve current CI and staged flake reconciliation
- `8022cc408` docs: 📋 retain source-bound proofs and precise help handoff
- `469bbece6` docs: ✅ retain first-run union gate and live acceptance scope
- `5fc40529c` docs: 🧪 verify free first run and full chain after quota reset
- `89b6ca4af` docs(tui): 🧾 record final-head gate and macOS focus comparisons
- `39e923cf2` docs: ✅ record first-run union and reconcile stable release notes
- `aaa7a38fe` docs: 🧪 verify full Mid chain and inspect final PRD
- `79517635d` docs: 🧪 report frozen-head quota consent and paid chain checks
- `85f7fcd6d` docs: 🔍 confirm free endpoint schema capability mismatch
- `d9fd64f63` docs: ✅ record scoped OpenRouter fixes and offline verification
- `b4763cecc` docs: 🔎 publish round-two OpenRouter contract findings
- `e97894622` docs: ✅ retain the verified first-run recovery gate
- `bca7550ed` docs: 🐧 record complete Linux release verification matrix
- `fbb574f5f` docs: ✅ record property and session integration checks
- `de5637f1c` docs: 🧪 record final live-mode gate evidence
- `f448506b1` docs: 🧾 record PRD quality evidence and gate boundaries
- `8b6e94cdc` docs: 🧾 archive fresh manifest-bound CLI and beta evidence
- `e889ed6b9` docs: 🧾 explain frozen manifests and artifact provenance limits
- `43bd0a43c` docs: 📌 pin the current batch push hold
- `2475c5981` docs: ✅ preserve the green platform CI boundary
- `b3d8305eb` docs: 📋 retain platform and live acceptance boundaries
- `981152a77` docs: 🧪 report paid storage and recovery acceptance
- `e858e089d` docs: 🟡 mark source binding receipts pending revalidation
- `2ee287734` docs: ✅ record the batch seven integration gate
- `4be62036c` docs: 🧾 record installer and scratch merge evidence
- `7ea024af0` docs: 🚦 pin mechanics gate and CI wiring requirements
- `d2b519739` docs: 🧪 scope paid live acceptance and PRD quality dependencies
- `bfdcea1dd` docs: 🧪 report frozen-source live acceptance
- `b32727387` docs: 🧪 report live first-run acceptance
- `5e2ceec48` docs: ✅ record factory Rust setup and installer contracts
- `2e65d5b90` docs: 🧾 record factory reconciliation and qualified review evidence
- `a0b95ed8d` docs(release): 📋 preserve artifact rehearsal results and owner blockers
- `c64f47f04` docs: 🧾 record pinned release evidence and seeded rejection proofs
- `e257fc980` docs: 🍎 record reconciled factory machine checks
- `185411d78` docs: 🧭 add round 11b terminal UX review
- `6569b10e0` docs: 📜 pin the final document provenance contract
- `8f616cc61` docs: 📝 record incomplete recovery work and disk-full gate
- `eab231e76` docs: 🚦 record confirmed CI infrastructure recovery and first-run gates
- `0e3179d42` docs: 🧪 record quota-blocked live-mode rerun
- `afca98b26` docs: 🔎 identify recurring runner bridge deletion trigger
- `9dd737410` docs: 📊 refresh exact release-suite CI baseline
- `3b5ce3452` docs: 📋 route round eleven findings and retain its scope
- `1af54dee7` docs: 🛠️ record Linux runner bridge recovery and trunk result
- `edb39b470` docs: 🧭 reconcile current and historical validation scope
- `a595088bb` docs: 🧾 expose the remaining slice D release blockers
- `eb256b5fa` docs: 📌 hold the new CI checkpoint and record installer checks
- `718abfbb1` docs: 🧭 add round 11 terminal UX review
- `5d0fdd0ee` docs: ✅ record the 3900-test checkpoint and new release inputs
- `6a8ba05de` docs(install): 📝 say that xz is a Linux-only prerequisite
- `76a3d58ed` docs: ✅ record bounded flake integration checks
- `2b27dca6f` docs: ✅ record integrated live mode checks
- `f4748142c` docs: ✅ preserve exact hosted PR coverage proof
- `242939d7a` docs: ✅ record passing live-mode release gate and cleanup
- `55d3650dc` docs: 📋 retain the first-run blocker and final MCP gate handoff
- `4d6e34d18` docs: 🧾 record slice B evidence and isolated gate failures
- `b2807a215` docs: 📝 record merged-trunk verification corrections
- `6230be228` docs: 📋 record final MCP data gate and remaining handoffs
- `1495e9b98` docs: 🧾 record the local gate and complete installer matrix
- `552d38c13` docs: 📚 regenerate merged CLI help and completion assets
- `8e37c389f` docs: 🧾 record slice C evidence and remaining release blockers
- `c2eada7cd` docs: 💰 keep reserved money explicit in cost help
- `c55ef3b18` docs: 📋 reconcile the active stable checkpoint and remaining release bar
- `7e5811ccf` docs: 📖 refresh session command examples and help snapshots
- `d3cbd87ff` docs: 📋 record round two data and MCP evidence
- `fb988bc33` docs: 🧭 reflect merged follow-up admission label
- `ab4cc8d05` docs: 📚 publish session management commands and shell help
- `ff0f47362` docs: record passing full gate and final release-binary proof
- `018808f97` docs: 🧾 record contained security verification before the union gate
- `55c08b7ed` docs: 🧾 distinguish planned archive checks from executed steps
- `6c2ee11c0` docs: 🧾 separate measured CI decisions from pending qualification
- `b08565038` docs: add published-binary checkpoint and usage evidence
- `46885a619` docs: 🧾 retain exact baseline and CI transfer measurements
- `9d2f30690` docs: 🐛 document startup cache race and retain deterministic regressions
- `5c5af840d` docs: 📋 classify every observed flake and retain focused validation
- `95cf1ccbc` docs: 🧾 record verified chain H recovery and cleanup receipts
- `7bd255b53` docs: 🧾 record CLI release coverage and unresolved gate failures
- `f356c6b7f` docs(cli): ✅ record the verified plain output gate
- `ed8823bd5` docs: 🐛 record confirmed product defects and deterministic fixes
- `3f62751e8` docs(ci): 🧾 make the three-run execution proof reproducible
- `ceb3588f0` docs: 📝 record property campaign results and gate timeout
- `8ba177fc8` docs: 🏁 close three-round review with explicit presentation limits
- `4b9d1b5fc` docs(ci): 🧾 record hosted shell fixture correction
- `14c3b615b` docs: 📍 point environment inventory at configuration definitions
- `aaaed1e50` docs(ci): 📖 distinguish historical and current speed experiments
- `81f9150ed` docs(ci): 📊 preserve failed candidate timings and execution diagnostics
- `bf289af4a` docs: 📱 tighten opening and reuse readable evidence crops
- `fe93ac751` docs(ci): 🧾 record Darwin fixture race and masked test failure
- `9c8e9f826` docs: 🧾 record observed MCP and provider fixture failures
- `a0409b4e2` docs: 📱 repair stable onboarding and simplify phone layout
- `9f06af034` docs: ✅ complete fresh verification and ready rendered review round one
- `5c3be4e9a` docs(ci): 📊 add executed-test proof collection and scheduling details
- `9d062e9bc` docs: ✅ verify current beta journeys and keyboard controls
- `45f4f3373` docs: ✅ preserve refreshed diagram and install evidence
- `be6141738` docs: 🎬 refresh beta landing page and workflow diagrams
- `58b512842` docs(cli): 🧾 identify plain-output writer ownership blockers
- `0f0111c80` docs(perf): 📊 publish verified release measurements and limits
- `43abae8c3` docs: 📋 record final provider gate and baseline handoffs
- `3ae1d118e` docs: 🧪 finalize newcomer evidence and unresolved gate failures
- `8a18af804` docs: ✅ finish takeover recording and verify all release media
- `430cf75ec` docs: ⌨️ refresh Enter-only chain through saved PRD
- `d6c2f767e` docs: 🏆 refresh hero and saved-result reader from release build
- `d3506f40f` docs: 📝 finish v1.0.0 code review report
- `4dadc9a96` docs: 🎥 publish current start menu and masked setup clips
- `30cbeb187` docs: ✅ record offline and fresh-home installation evidence
- `75a012aa4` docs: 📦 capture isolated newcomer install receipts
- `e81033614` docs: 🔍 add recording provenance and frame verification
- `94591e8ed` docs: 🧭 focus landing page on verified setup and guided workflow
- `847a7e586` docs: 🎬 prepare v0.9 offline recording recipes
- `2bbd5cbf6` docs: 🧭 record initial newcomer README findings
- `d190921bc` docs: 📝 start v1.0.0 independent code review

### CI, release mechanics and developer tooling (28)

- `8db7fb8bb` ci: 🍎 run shipping Mac setup after self-hosted shards
- `4fc91de6a` ci: ⚡ adopt trunk partitions and bound runner resources
- `f87199d21` fix(ci): 🧰 check for cargo after the nextest helper has put CARGO_HOME on PATH
- `508984c58` chore(release): 🔧 rehearse 1.0.0 mechanics and record gate limits
- `00808ea82` fix(ci): 🧰 find the toolchain setup just installed before declaring cargo missing
- `9e7254bef` feat(release): 🧰 accept explicitly pinned companion evidence
- `1eea5e1a3` fix(release): 🛡️ preserve suite exceptions during integrity checks
- `40756c8f1` ci: 🔍 lint runner health scripts on every platform
- `869419340` chore: 🩺 monitor CI bridge health without restarting jobs
- `30dc1c670` fix(ci): 🧪 preserve temporary locators and bound context fixture framing
- `015be34d8` ci: 🧰 bound hosted PR build footprint without reducing tests
- `c9e0f609e` fix(ci): 🧹 reap fixture descendants before detaching scratch
- `a37f93bf9` ci: ⚡ keep native partitions after measured archive transfer cost
- `64d4ee3b8` fix(ci): 🐚 reject missing tap credentials on Bash 3.2
- `87b69248a` ci: ⚡ budget three Mac fixture workers for the measured suite
- `524feec48` fix(ci): 🧪 accept baseline skips and pin ShellCheck across platforms
- `36a28a22a` ci: 🧾 preserve rerun artifacts and require fresh proof attempts
- `942216e33` ci: ⚡ isolate fixture scratch storage and preserve lifecycle budgets
- `5b41ddccf` ci: ⚡ share Linux test archives and build release fixtures once
- `0fc584696` fix(ci): 🧹 defer cancelled build cleanup until the next job
- `5b986caf1` ci: 📊 collect serial integration execution evidence
- `3874892ba` ci: 🗄️ retain profile transition caches within available disk
- `61fd0e4f2` fix(ci): 🧾 parse padded nextest summary durations
- `6673e4c81` ci: 🧹 run non-partitioned Rust checks once per operating system
- `24874f2d8` ci: ⚡ reduce debug build output and free runners for test partitions
- `6753e2d3d` fix(ci): 🛠️ resolve Cargo on native installer cleanup paths
- `0dfd65bc2` ci: 🧪 preserve test exit status and add comparable serial measurement
- `4f43005f1` ci: ⚡ measure two-way test partitions and retain bounded build caches

### Performance (7)

- `e5a65bc72` perf: ⚡ cache fixed export projection patterns
- `353bcaf40` fix(perf): 🐛 convert task CPU ticks with the Mach timebase
- `acf691aab` perf(tui): ⚡ skip repeated adjacent color hashes
- `b34f4d76b` perf(tui): ⚡ reflow cold history without warming syntax caches
- `1608f675c` perf(tui): ⚡ avoid rebuilding evicted layouts on stable resizes
- `5ec6e9515` perf(tui): ⚡ skip Unicode segmentation for ASCII and batch review writes
- `519fe4f4d` perf(store): ⚡ decode replay ranges without per-event queries

### Sessions, saved data and migrations (21)

- `50cddf778` fix: 🔎 preserve exact help IDs and session microdollars
- `080f66611` fix: 🧾 align attack ruling statuses with the schema
- `7b1a7cee1` fix: 🛡️ report obstructed session paths before retirement filtering
- `6adb949ba` fix: 🛡️ bind proof to completed frames and protect session retirement
- `eb6517dab` fix: 🩺 preserve actionable damaged session diagnostics in JSON
- `a2da79ed2` fix: 🧹 preserve clean session output and prove lifecycle commands
- `e9b6029c7` fix: 🛡️ refuse linked session stores before retirement
- `ac511749e` fix: 📦 provision checksum-verified legacy migration fixtures
- `fd3550edc` fix: 🚪 retain the session picker exit hint at minimum size
- `8e4ee5311` fix: 🧷 require explicit ids for session management
- `dcfd7cbd3` fix: 🛠️ retain view triggers during migration rebuilds
- `738226bc2` fix: 🔒 prevent stale resumes from reopening deleted sessions
- `675061fe2` fix: 🧾 honor quiet and JSON session command contracts
- `710f8907c` fix: 💾 sync session retirement and show persisted contest mode
- `378b67b81` fix: 🛠️ preserve local schema objects across historical migrations
- `06caf0650` feat: ✏️ add session rename and confirmed deletion
- `ec31c1f7c` fix: defer writer metadata until session selection succeeds
- `3d5753d50` fix(sessions): 🔒 serialize concurrent index selection on the OS lock
- `e811fd96f` style: 🧹 simplify PRD retirement guards for strict lint
- `0a67285bf` fix(store): 🛡️ detect missing whole replay groups
- `66b127673` fix(store): 🛡️ reject incomplete replay commit groups

### Money, quota, pricing and setup (47)

- `7c16464e7` fix: 🛟 preserve queued quota work when waiting or quitting
- `9a07f79b9` fix: 📋 synchronize runtime quota bindings and freeze priced probes
- `d34745241` fix: 💰 bind contest probes to catalog provider price ceilings
- `d7fd59235` fix: 🔄 audit and refresh release model catalog
- `23a61440d` fix: 🧭 reconcile quota controls routing recovery and billed costs
- `fbe5e82de` fix: 🖥️ clarify terminal reading and money displays
- `90be3b49c` fix: 💸 retain price filters on unavailable routes and review complete frames
- `997d9e039` fix: 💰 preserve funded prices across repeated attempt starts
- `ee86c2464` fix(tui): 🧭 clarify setup destinations, contextual keys and capped costs
- `6462917d6` fix: 🕒 preserve typed quota reset facts during setup
- `00df1a096` fix: 🛟 retain account quota readiness through setup recovery
- `377b7021b` fix: ⏳ stop retries on exhausted free daily quota
- `359a3843b` fix: 💵 reconcile saved costs by attempt identity
- `200f0a003` fix: 🔒 freeze provider price ceilings with attempt reservations
- `ea4e9a271` fix: 💰 constrain contest requests to quoted provider prices
- `1b636c1a5` fix: 🔒 bind paid continuation to one-use contest quotes
- `ecb064820` fix: ⚡ keep quota recovery fast and use approved paid fallbacks
- `1691ffe81` fix: 🧮 price rendered Patch prompts and runnable alternates
- `7721911c0` fix: 🔒 save setup keys only by explicit consent
- `116a65859` fix: 🧭 preserve paid rosters through whole-chain review
- `53fb4dbc5` fix: 🔑 retain validated keys through exhausted setup scans
- `8c5ddbf12` fix: 💵 quote every paid chain stage before dispatch
- `ae9abe1c9` fix: 🌙 transfer paid quota reservations across local midnight
- `531087593` fix(tui): 💳 fence stale approvals and keep cost review content visible
- `ae0c5a56c` fix: 💬 show paid quota quotes alongside spending refusals
- `b412c72ee` fix: 🖥️ keep quota recovery output safe and actionable
- `c293a7ff8` fix: 🔐 prove setup destinations before provider checks
- `8a94299c4` fix: ⏸️ preserve quota-paused contests and repair admission rosters
- `ceaf7ef36` fix(tui): 💳 bind follow-up approval to its quoted cost
- `fe683c345` fix: 🧭 require first-run consent and freeze scan targets
- `79f3459fc` fix(install): 🍎 harden stock-machine setup and script diagnostics
- `b29c6c186` fix: 💵 settle reported cost without inventing token counters
- `8c5017683` fix: 🧩 retain PRD trees and cap stage spending safely
- `b6270a150` fix: 💰 preserve precise reserved-money wording in cost help
- `006831f80` fix: 💵 preserve reported charges on catalog-free probes
- `f8daacf70` fix: 🛟 recover first-run setup and grounded attack replies
- `5e9cf42fa` fix: 🧭 select the ready roster when setup chooses use-ready
- `5044bf5c9` fix: 🧮 admit zero-cost Census at exhausted paid caps
- `51fe10bf4` fix: 💰 retain the reserved-money explanation in cost help
- `1f2556f06` fix(cli): 💵 include observed catalog proof costs in human results
- `290dee398` fix(cli): 💵 report the headless planning outcome and cost
- `a641112ba` fix: 🔒 redact failed-frame metadata and align offline catalogs
- `b9acf4cf6` fix: 💰 include budget terminology in spending help search
- `7bf7cf345` fix: 🔎 match the cost help title to the newcomer search
- `4cfbf61f1` fix: 💸 make spending help discoverable by cost and budget
- `00c8382fb` fix: 🧪 align catalog fixtures and harden credential redaction
- `81649560e` fix: 🧭 clarify first-run help and free follow-up wording

### Modes, recovery, output, terminal and provider behavior (121)

- `622f7d4f4` fix: 📋 retain the recommended keep choice in release inventory
- `b5e4136e3` fix: 🧭 clarify debate participant recovery
- `84fc643eb` fix: 🛡️ preserve tournament numbers before judging
- `a2289a0b2` fix: 🧭 retain idle and active controls in resumed compact menus
- `90e370ad4` fix: 🛡️ bound PRD quality repair and reject contradictory scope promotion
- `516f6f590` fix: 📋 preserve readable Census phases and refresh view fixtures
- `625400a2f` fix(tui): 🧭 keep composer editing keys out of the global reference
- `ef3a4bc9d` fix: 📋 keep Census qualifications within the outcome summary
- `43740573f` fix(tui): 💵 retain unchanged-limit assurance in capped review
- `0dbbcb7ae` fix: 🛟 explain private MCP CA refusals
- `d2096e409` fix: 🧩 reconcile imported PRD remedies and release prerequisites
- `460d09a7f` fix: 📋 qualify Census omissions by review phase
- `9e5a4cfca` fix: 🧭 reconcile native PRD remedies and prerequisite prose
- `d71dbf2d3` fix: 🧭 distinguish parameter routing failures from missing models
- `c3c917e12` fix(tui): 🛠️ restore native retries and complete PRD human review
- `fbc4a4b0f` fix: 📋 retain Census count and missing-review qualifications
- `c9ad66f70` fix: 🛟 finish Crosscheck work publication and repair diagnostics
- `838be23c8` fix(tui): 💳 retain correlated admission recovery after quote integration
- `5343ca92a` fix: 🧩 reconcile PRD risks and questions with final tasks
- `3998a3891` fix: 📝 retain runner coverage-gap explanations in reports
- `d1e8c1573` fix: 🐧 preserve source executable bits for helper fingerprints
- `2ee2f3072` fix: 📌 capture controller provenance before container execution
- `cb7cd87aa` fix: 🔒 expose only verifier sources to Linux containers
- `2a508b34a` fix: ✅ recognize structured acceptance tests without keyword echoes
- `2f56a5c5a` fix: 🔗 bind suite source provenance to the published release tag
- `160e0332f` fix: 🔎 record container controller provenance
- `86e9df8c3` fix: 🐧 return Linux container evidence to the invoking user
- `3d78464c2` fix: 🐧 support isolated release verification across Linux distributions
- `b2ad40400` fix(tui): 💳 hide only the already-authorized preflight during admission
- `d3d7291fa` fix(tui): 🪟 preserve overlay help priority above panels
- `a0bf38511` fix(tui): ⏎ limit pause help to running work and name Census revision
- `de349d204` fix: 🧩 keep every captured producer gap in bounded repair feedback
- `3fb6521f7` fix: 🛠️ enable palette stop for focused streaming replies
- `82f8a0b8b` fix: 🔒 reject empty OAuth CA bundles before discovery
- `2d34ab859` fix: 📋 preserve full PRD scope and validate producer dependencies
- `d35fd6839` fix: 🧰 resolve Cargo before checking the nextest prerequisite
- `249f793c3` fix(tui): ↩️ retain the result when follow-up admission is cancelled
- `46fcc5e0a` fix(tui): 💬 keep above-limit help explicit about Y approval
- `6d35e103c` fix(tui): 🎛️ preserve the live reply action menu before stopping
- `0cd092046` fix(tui): 🎨 distinguish selection across all built-in themes
- `6faf8be89` fix(tui): 📚 omit help sections without content
- `2b2745874` fix(tui): 🧭 name the actual completed mode in breadcrumbs
- `70408bfe4` fix(tui): 📖 keep panel and reader help on their own topic
- `df090c971` fix(tui): ⏎ describe the actual human-pause continuation
- `75db6a63b` fix(tui): 🛠️ make case, report, grid and streaming controls reachable
- `8426f1442` fix: 🩹 distinguish parameter routing from missing models
- `cc90c0395` fix: 🛤️ keep exact guided recovery reviews forward
- `ee8ed45c4` fix(demo): 🍎 diagnose stock-machine prerequisites before recording
- `8d47d68a0` fix: 🧭 preserve an open expert offer across refreshes
- `b43acba67` fix: 🧭 preserve recovery controls and reviewed help routes
- `a2786a79e` fix(install): 🍎 stop refusing a stock Mac that has no xz command
- `1664f102f` fix: 📋 keep empty action-panel copy consistent with palette
- `c5ec4b02e` fix: 📝 preserve literal survey report fences
- `c77870e7b` fix: 🧮 retain survey membership summary assembly
- `f1c4b3573` fix: 📜 retain fenced legacy survey evidence
- `a2ff81a75` fix: 📖 preserve survey prose and recorded Nancy stages
- `57e1c3ad9` fix: 📋 allow copy from the message actions panel
- `bab044cf8` fix: 🛤️ finish capped recovery and guided return paths
- `75eb533b7` fix: ⌨️ allow selection changes in message actions
- `59bfd8d8d` fix: 🛠️ honor selection and copy in message actions
- `cf20f4504` fix: 🔗 bind stage approval and retire obsolete recovery prompts
- `79a3953bd` fix(tui): 📐 preserve paragraph breaks in safe menu wrapping
- `975870a8d` fix: 🩹 disclose missing Crosscheck remediation honestly
- `5d2e620de` fix: 🧾 bind human references and freeze forecast as-of dates
- `0209ad27a` fix: 🛠️ explain pending cancellation and stabilize PTY receipts
- `5eebdc055` fix(tui): 🧩 bound selected menu descriptions by cell width
- `e892bd7e2` fix(cli): 🐚 load fixture exports on stock macOS Bash
- `07885cbb0` fix: 📋 unify native reports and audit final evidence bindings
- `cd5f9dd72` fix: 🛡️ retain the ledger when a reader blocks checkpointing
- `5703dd4c6` fix: 🔗 preserve literal links and select Nancy evidence by stage
- `68ee08194` fix: 🧾 preserve export contracts and historical recording archives
- `48fad8ba5` fix: 📝 align live-mode results with accepted evidence and fixed constraints
- `2ef94ee02` fix: 🩹 route live Patch and status details to their contextual help
- `b0f4cdd0d` fix: 🧭 preserve structured input and explain roster admission
- `6b73db085` fix: support macOS installer fixtures and Bash 3.2 token failures
- `8d14a31cf` fix: keep accounting help prose distinct from command tokens
- `bec3ead9c` fix(tui): 🐛 await complete failover commits before settling Patch results
- `77c709c02` fix: 🛡️ contain helper credentials tokens and lock-file access
- `f27bdd904` fix: make release installer portable and preserve removal paths
- `af7d0be75` fix: prepare demos with published binaries and report recorded usage
- `e020f3401` style: 🧹 remove redundant borrows in committed Patch fixture
- `fc5868db5` fix: ⚙️ keep CLI assets current and scope revision watches
- `17a2f7a18` fix(ping): 🔒 share one model check across duplicate member and judge seats
- `8e6ade670` fix: 🛡️ retain both provider credential test modules
- `b7f3309f4` style: 🎨 format mailbox wake synchronization
- `621e5e244` fix(tui): 🧾 retain saved filenames for temporary paths under home
- `bbea5ec38` style: 🧹 collapse the durable Patch binding guard
- `4271e025b` fix: 🪧 explain actual Patch fallback stops without limiting retries
- `67615e494` fix: 🔁 exhaust untried Patch authors without cycling bindings
- `97366c44d` fix(cli): 🎛️ retain Tune prompts without candidate internals
- `267c234a6` fix: 🛠️ preserve resumed messages after the tournament entry limit
- `360dd6be3` style: 🧹 pass idle-room predicates directly to terminal waits
- `79f8fc845` fix: 🛠️ validate runtime worker settings and complete the surface guard
- `360816f6e` fix: 🪧 preserve empty Patch repair guidance on Enter
- `8c6861ad1` fix(cli): 📁 preserve exact saved export filenames in plain output
- `4fb2ca325` fix: 🧭 reject exhausted models in mixed Patch repair selections
- `b3ad51804` fix: 🔁 carry failed Patch bindings into model repair defaults
- `54c558500` fix: 🛠️ stop Patch retries after the automatic alternate fails
- `8b17340ed` fix: 🩹 retire completed PRD recovery and unify recovered summaries
- `7259f5c22` fix: 🐛 respect zero-width Markdown viewports
- `4333a3b73` fix(cli): 🧾 identify machine version responses explicitly
- `60e1d54e2` fix: 🐛 preserve Shift+End composer selection through global dispatch
- `62c7814e8` fix(cli): 🗣️ keep human command results free of protocol records
- `a016fe2b8` fix: 🛠️ complete headless CLI contracts and completion generation
- `c7c4f9fcd` refactor(tui): ♻️ simplify adjacent color cache guard
- `eaa9a53bd` fix: 🧾 preserve billed failures and typed recovery across API paths
- `13942c83d` fix: 🧭 keep help keys explicit and word-count tests accurate
- `932cbe244` fix(cli): 🩹 preserve privacy help and suggest every unknown choice
- `e1969be7d` style(tui): 🧹 keep review timing helpers before tests
- `ab4f3ccc0` fix: 🎛️ explain custom model configuration in picker help
- `03ffae202` fix: 🗣️ use plain language for follow-up approval
- `59b9a604b` fix(tune): 🧭 label recovery paths for damaged lineage
- `6998ce217` fix(cli): 🔄 restore saved bindings on automatic resume
- `a92f826e9` fix: 🛡️ enforce OpenRouter contracts with offline fixtures
- `78cb7768a` fix(cli): 🐛 reject saved resolutions without members
- `07b1c433c` fix(core): 🐛 preserve safe model failover eligibility and limits
- `8254729ae` fix: 🐛 reject cut-off negotiation and preserve safe exports
- `7bd73d61a` fix(mcp): 🛑 close room after cleanup drain timeout
- `d88a6a21f` fix(tui): 🐛 preserve admission and cancellation in saved retries
- `521aa1893` feat(cli): ✨ add completion and manual commands with build identity
- `c6898d100` fix: 🔌 classify OpenRouter failures and honor provider cooldowns

## Merge commits violating the README + changelog same-change rule

| Merge commit | Missing file changes versus first parent | Subject |
| --- | --- | --- |
| `ef3a1084a933` | CHANGELOG.md,README.md | merge: 🔀 preserve quota fixture and supplied binary journeys |
| `8b5c6473ceae` | README.md | merge: 🔀 refresh catalog availability and public drift checks |
| `bb1160e49cc2` | CHANGELOG.md,README.md | merge: 🔀 integrate source-bound command line coverage |
| `2d71d967f9ba` | README.md | merge: 🔀 assemble routed quota and provider recovery batch |
| `bf9a76aa43d8` | README.md | merge: 🔀 preserve numeric tournament evidence and ruling schema |
| `256fd81a2241` | CHANGELOG.md,README.md | merge: 🔀 preserve quota scheduling and precise routing diagnostics |
| `a356c79bc353` | README.md | merge: 🔀 reconcile live mode recovery and funded pricing |
| `a5703b3df648` | CHANGELOG.md,README.md | test: 🧪 integrate complete whole-path review draw qualification |
| `ad9611f6d4af` | CHANGELOG.md | chore: 🔧 integrate version tooling and wire its checks into CI |
| `7150100ee016` | README.md | fix: 🧭 integrate PRD request coverage and declared dependency checks |
| `0979473feb0e` | CHANGELOG.md,README.md | test: ✅ integrate complete MCP and data evidence for union qualification |
| `8c7ce68b9343` | README.md | test: ✅ integrate completed terminal journeys with source-bound proof checks |
| `85206098c135` | CHANGELOG.md,README.md | ci: ⚡ integrate native partitions with fixed deadline and current operations |
| `6b3c266a5043` | README.md | merge: 🌙 integrate nightly UI and release coverage |
| `a0c6c955ddb6` | CHANGELOG.md,README.md | merge: 📦 integrate completed installed-release verification tooling |
| `455431f2bfef` | CHANGELOG.md,README.md | merge: 🎛️ integrate qualified terminal interaction repairs |
| `662820e80ef2` | README.md | merge(release): 🔀 retain current first-run tests and complete TUI proof |
| `3cb05497ae00` | README.md | chore: 🔀 merge release trunk for the PRD quality gate |
| `6267f9b430ea` | README.md | Merge remote-tracking branch 'origin/release-1.0.0' into fix/v1.0.0-openrouter-fit-r2 |
| `bc7400a9cf09` | README.md | merge: 🔀 reconcile latest verified first-run release changes |
| `de01a74a4186` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/fix/v1.0.0-tui-expected-failures' into fix/v1.0.0-tui-last-gaps |
| `4974363df14f` | CHANGELOG.md,README.md | chore: 🔀 merge latest first-run verification |
| `196d4a5d9468` | CHANGELOG.md,README.md | merge(release): 🔀 integrate current release before final TUI evidence |
| `ea28316c83b7` | CHANGELOG.md,README.md | merge(tui): 🔀 reconcile canonical focus audit with product fixes |
| `c5db7e0b3994` | README.md | merge: 🔀 integrate latest release session and property checks |
| `0e4651797eb7` | README.md | merge: 🔀 retain the complete terminal evidence harness |
| `03d419b21e97` | CHANGELOG.md,README.md | chore: 🔀 merge first-run gate expectation fixes |
| `1b7398c8ad99` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-property-tests' into test/v1.0.0-e2e-inventory-cli |
| `2cc43cf3cd64` | README.md | Merge remote-tracking branch 'origin/feat/v1.0.0-session-rename-delete' into test/v1.0.0-e2e-inventory-cli |
| `fb021c4ab8f6` | CHANGELOG.md,README.md | merge: 🧪 integrate the qualified property test lane |
| `b2d134ccc8d6` | CHANGELOG.md,README.md | merge: 🔀 integrate qualified session lifecycle |
| `47fdf1ad489e` | README.md | merge: 🗃️ integrate session rename and retirement controls |
| `44b23ccee671` | CHANGELOG.md,README.md | merge: 🔀 integrate scoped help and authorized cost-review fixes |
| `8b93204b590c` | CHANGELOG.md,README.md | merge: 🧪 integrate generated parser and renderer properties |
| `dbc91fe7d2c9` | README.md | chore: 🔀 merge latest first-run recovery base |
| `6d293849921d` | README.md | merge: 🔀 integrate final TUI recovery and help fixes |
| `27104012bd3a` | CHANGELOG.md,README.md | merge: 🧰 retain matching Cargo discovery fix from main |
| `648346e151fa` | CHANGELOG.md,README.md | merge: 🧰 preserve container Cargo discovery from main |
| `492ba501933b` | README.md | merge: 🔀 integrate reachable case report grid and stream controls |
| `4997ed9c798f` | CHANGELOG.md,README.md | merge: 📝 retain qualified round eleven b review and evidence |
| `2476ad936aa8` | CHANGELOG.md,README.md | merge: 🎬 retain stock machine diagnostics for released demos |
| `1422061c2f1b` | CHANGELOG.md,README.md | merge: 🧪 retain quota-blocked live mode evidence |
| `a4ac58f6b596` | CHANGELOG.md,README.md | merge: 📝 retain round eleven review and native evidence |
| `37b4b978821a` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/feat/v1.0.0-session-rename-delete' into test/v1.0.0-e2e-tui |
| `3d080537264c` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-b' into test/v1.0.0-e2e-tui |
| `50637d45029c` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-a' into test/v1.0.0-e2e-tui |
| `41ff90600fec` | README.md | merge: 🧪 integrate flake fixes while retaining hard deadlines |
| `75132d846214` | README.md | merge: 🧭 reconcile live mode admission and saved results |
| `232bfdb3729b` | CHANGELOG.md,README.md | merge: 🧰 include portable installer and map session controls to proof |
| `38f7a6dea5c7` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/feat/v1.0.0-session-rename-delete' into test/v1.0.0-e2e-tui |
| `9e2bf9b01f59` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-c' into test/v1.0.0-e2e-tui |
| `d291155e22df` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-a' into test/v1.0.0-e2e-tui |
| `831981def70d` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/feat/v1.0.0-session-rename-delete' into test/v1.0.0-e2e-tui |
| `13300fade5e3` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-c' into test/v1.0.0-e2e-tui |
| `9b334e4ac409` | CHANGELOG.md | merge: 🧰 installer without awk, prerequisite checks up front, uninstall hint that keeps --dir (#5) |
| `4e9171393ca0` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/feat/v1.0.0-session-rename-delete' into test/v1.0.0-e2e-tui |
| `aba5425c30c3` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/feat/v1.0.0-session-rename-delete' into test/v1.0.0-e2e-tui |
| `9276aaf17da3` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-b' into test/v1.0.0-e2e-tui |
| `8590103b182b` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/feat/v1.0.0-session-rename-delete' into test/v1.0.0-e2e-tui |
| `97cd7f330910` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-c' into test/v1.0.0-e2e-tui |
| `6e3c1d169374` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/feat/v1.0.0-session-rename-delete' into test/v1.0.0-e2e-tui |
| `594f87d2ebde` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-c' into test/v1.0.0-e2e-tui |
| `926a94ce910d` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-b' into test/v1.0.0-e2e-tui |
| `736e0dea36a8` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-a' into test/v1.0.0-e2e-tui |
| `3d8b4ab8b98a` | CHANGELOG.md,README.md | merge: 🎬 support released-binary demos with safe writer metadata |
| `c77d35c2bd75` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-c' into test/v1.0.0-e2e-tui |
| `056914d6a342` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-b' into test/v1.0.0-e2e-tui |
| `e19c3367ca27` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/test/v1.0.0-e2e-tui-a' into test/v1.0.0-e2e-tui |
| `31667d02af0d` | README.md | chore: 🔀 integrate session lifecycle implementation for verification |
| `aa1b2bd232d6` | CHANGELOG.md,README.md | chore: 🔀 merge released-version marker work |
| `4ff442b369da` | README.md | chore: 🔀 merge 1.0 release trunk |
| `700cf9f9cf5f` | CHANGELOG.md,README.md | merge: 🧪 integrate TUI journeys with accurate binding coverage |
| `016b4121080d` | README.md | merge: 🧾 integrate plain human output with literal-safe exports |
| `d49ecf975b37` | README.md | merge: reconcile current newcomer guidance before final demo gate |
| `8a067c383f74` | README.md | fix: 🔗 integrate durable Chain H recovery without retry caps |
| `07d5c40e8b4a` | CHANGELOG.md,README.md | fix: 🧭 integrate newcomer choices and preserve journey assertions |
| `127e5d949823` | README.md | perf: ⚡ integrate replay and rendering improvements with complete-group guards |
| `8a68538a1b9a` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/main' into fix/v1.0.0-demo-release-binary |
| `1536ee83f468` | README.md | merge: reconcile latest release-1.0.0 before demo gate |
| `00f86bbbdcc6` | README.md | feat: 🧰 integrate CLI discovery with private JSON usage errors |
| `973c6628f60e` | CHANGELOG.md,README.md | fix: 🧭 integrate code review guards and retain replacement capabilities |
| `d33c15c7d3c1` | README.md | feat: 🔌 integrate provider contracts while preserving credential boundaries |
| `6151da061507` | README.md | merge: 🔀 include release integration fixes before CI proof |
| `e2be1e0e5a89` | CHANGELOG.md,README.md | Merge remote-tracking branch 'origin/docs/v0.9.0-recordings' into docs/v1.0.0-updatedocs |
| `d787875b8da1` | CHANGELOG.md | docs: 🧩 merge landing-page refresh into current integration |
| `da8f05d0341f` | CHANGELOG.md,README.md | merge: 🔀 integrate the latest release candidate checks |
| `1dd07a371b89` | CHANGELOG.md,README.md | merge: 🧩 integrate the release base before performance verification |

Review complete: entire proposed 1.0 changelog material and entire docs-branch README read; source-only conclusions and CANNOT TELL limits are explicit. No repository changes or execution tests.
