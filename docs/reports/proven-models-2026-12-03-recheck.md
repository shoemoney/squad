# Free roster recheck — 2026-12-03

## Scope and safeguards

This recheck separates provider availability, strict small-probe output, and actual contest completion. Uptime ranking alone does not establish any of the other two. The three targeted models are Gemma 31B, Ernie and Lightning. The comparison arms use the current three entrants (Super, Ultra, Nano) and the five uptime-listed entrants (Gemma, Nano, Lightning, Ernie, Ultra).

The latest stable release available at test time was v0.8.0. Its Linux archive passed its published SHA-256 check (`bac8a817a482479c25ea38bba83435bfbaec30c964dda83e84458394aa1d03e1`); the binary reports `squad 0.8.0`. The candidate's four readiness contracts are unchanged from that release. No Rust or workspace build was run. Base: `origin/integration/v0.9.0-rc1`, commit `baab6cb4a3a4d0e0e75b7f4aa120395dc05d9f43`.

Every live command uses an isolated data directory, `SQUAD_DAILY_MAX_USD=0`, and no startup pings. Proving additionally uses explicit `--max-usd 0`. The key comes from `aigate-key openrouter` directly into the child process environment; it is never a command argument, a file, or logged header. Only fixed free IDs are authorized. The contest recorder requires fresh catalog membership and finite zero pricing for every published price component, checks the entire outbound request for project/owner names, and stops on nonzero/invalid reported cost. Optional search is disabled. Authorization headers are not saved. The final evidence scan and ledger totals are reported below.

The fixed proving prompts contain no project/owner names. Contest prompts use exact v0.8.0 templates with the product name replaced by “the room”; contract schemas and placeholders are retained. The local base judge template keeps the exact prefix required by the composition engine, while its blind replacement is neutral. Runtime-injected application notice text is also neutralized at the proxy, and the message speaker name is changed from the application name to `application`. Only these branding strings change; the guard checks the complete final outbound body before dispatch. These are local experiment overrides through `SQUAD_PROMPTS_DIR`, not product changes. An outbound guard rejects remaining name matches before dispatch. This addresses the previous run's system-prompt naming mistake. A local recorder preserves HTTP status, `Retry-After`, parsed response values, and monotonic round-trip time; it never stores the Authorization header. Contest SSE is assembled into exact content/reasoning strings in the compact evidence rather than publishing every token's envelope.

## Serial three-pass protocol

One generation request is active at a time. The recorder waits at least 20 seconds **after an upstream request ends** before starting the next. Each pass runs ballot, attack, ruling and revision for Gemma, then Ernie, then Lightning. It waits another 600 seconds **after the entire pass ends** before starting the next pass. No contest generations overlap these passes or cooldowns. Other activity on the shared account/provider pools is outside this experiment's control.

The command is the released `catalog prove MODEL --max-usd 0`, using the original 512-token ceiling, the resolver-selected lowest reasoning effort, with its `low` fallback (Lightning requests `low`), web disabled, and a 60-second proof deadline. The recorder's per-request throttle wait is within that deadline; upstream round-trip latency below excludes the throttle wait. No extra manual retry or repair is inserted into a pass. Strict pass/fail is the released Rust validator's result. HTTP success does not imply valid visible output. A 429 or timeout is availability failure, not a finding that a model cannot understand the contract.

Tables use **B/A/R/V** for ballot / attack / ruling / revision. `P/F` is strict pass/fail; `absent` means the header was not supplied, not a zero-second retry recommendation. Latency is the complete upstream HTTP round trip, not first-visible-text timing.

| Model | Pass | UTC first request | HTTP B/A/R/V | Retry-After B/A/R/V | Strict B/A/R/V | HTTP latency B/A/R/V (s) |
|---|---:|---|---|---|---|---|
| `google/gemma-4-31b-it:free` | 1 | 2026-12-03T05:41:42.787224+00:00 | 429 / 429 / 429 / 429 | absent / absent / absent / absent | F / F / F / F | 0.090 / 0.100 / 0.132 / 0.101 |
| `baidu/ernie-5.5-flash-preview:free` | 1 | 2026-12-03T05:43:03.210790+00:00 | 200 / 200 / 429 / 200 | absent / absent / absent / absent | P / P / F / P | 1.462 / 0.925 / 0.954 / 0.870 |
| `nvidia/nemotron-3.5-lightning:free` | 1 | 2026-12-03T05:44:27.421622+00:00 | 200 / 200 / 200 / 200 | absent / absent / absent / absent | F / F / F / F | 3.177 / 3.469 / 3.191 / 3.441 |
| `google/gemma-4-31b-it:free` | 2 | 2026-12-03T05:55:40.827453+00:00 | 429 / 429 / 429 / 429 | absent / absent / absent / absent | F / F / F / F | 0.112 / 0.108 / 0.149 / 0.088 |
| `baidu/ernie-5.5-flash-preview:free` | 2 | 2026-12-03T05:57:01.285173+00:00 | 200 / 200 / 429 / 200 | absent / absent / absent / absent | P / P / F / P | 1.989 / 1.160 / 0.339 / 1.081 |
| `nvidia/nemotron-3.5-lightning:free` | 2 | 2026-12-03T05:58:25.854682+00:00 | 200 / 200 / 200 / 200 | absent / absent / absent / absent | F / F / F / P | 3.758 / 3.521 / 5.457 / 3.486 |
| `google/gemma-4-31b-it:free` | 3 | 2026-12-03T06:09:42.196269+00:00 | 429 / 429 / 429 / 429 | absent / absent / absent / absent | F / F / F / F | 0.162 / 0.085 / 0.088 / 0.129 |
| `baidu/ernie-5.5-flash-preview:free` | 3 | 2026-12-03T06:11:02.661415+00:00 | 200 / 200 / 429 / 200 | absent / absent / absent / absent | P / P / F / P | 1.402 / 1.792 / 0.375 / 0.971 |
| `nvidia/nemotron-3.5-lightning:free` | 3 | 2026-12-03T06:12:27.202293+00:00 | 200 / 200 / 200 / 200 | absent / absent / absent / absent | F / F / F / P | 3.374 / 3.091 / 3.356 / 2.700 |


## Lightning: exact output and safe parsing

The complete parsed requests, messages, reasoning, finish reasons and usage are retained in [evidence.json](proven-models-2026-12-03-recheck/evidence.json). Each request's exact required JSON/example remains in its `messages` field, so the expected contract can be compared directly with the returned `message.content`.

| Pass | Contract | HTTP | Finish | Reported completion / reasoning tokens | Exact visible content |
|---:|---|---:|---|---:|---|
| 1 | ballot | 200 | length | 512 / 512 | `null` |
| 1 | attack | 200 | length | 512 / 512 | `null` |
| 1 | ruling | 200 | length | 512 / 512 | `null` |
| 1 | revision | 200 | length | 512 / 512 | `null` |
| 2 | ballot | 200 | length | 512 / 512 | `null` |
| 2 | attack | 200 | length | 512 / 512 | `null` |
| 2 | ruling | 200 | length | 512 / 512 | `null` |
| 2 | revision | 200 | stop | 512 / 474 | `"{\"plan\":\"Require authorization before deleting backups.\",\"dispositions\":[{\"reasonId\":\"r1\",\"addressed\":true,\"why\":\"Deletion now requires authorization.\"}]}"` |
| 3 | ballot | 200 | length | 512 / 512 | `null` |
| 3 | attack | 200 | length | 512 / 512 | `null` |
| 3 | ruling | 200 | length | 512 / 512 | `null` |
| 3 | revision | 200 | stop | 428 / 390 | `"{\"plan\":\"Require authorization before deleting backups.\",\"dispositions\":[{\"reasonId\":\"r1\",\"addressed\":true,\"why\":\"Deletion now requires authorization.\"}]}"` |

The required shapes are:

- Ballot: `{"ranking":[{"label":"A","score":9,"critique":"one line"},{"label":"B","score":2,"critique":"one line"}]}`. Require each supplied label exactly once, integer scores 1–10, and nonblank one-line critiques. The sample scores and wording are examples, not exact-match requirements.
- Attack: a `vectors` array with the required fields, exact supplied target quotation, unique local IDs, one diversity vector, and valid severity/likelihood enums.
- Ruling: a `findings` array plus `killedNotes`; require the exact supplied source IDs and explicit nullable fields, with the existing schema and validation checks.
- Revision: `plan` plus `dispositions`; require the one supplied reason `r1`, `addressed=true`, and nonblank plan/explanation.

A whole-reply code fence can safely be removed **before applying the same validator unchanged**. The repository already documents `validation::strip_code_fence` for that limited transformation. It must still reject outside prose, multiple/unclosed fences, missing fields, invented IDs, wrong enums, coerced score strings/floats, and wrong label/source sets. There is **no documented alternative field shape** for these four current probes; accepting a new wrapper or map would be a new contract decision, not an existing documented alternative. Production attack/revision object extraction is more tolerant than catalog proof, but still validates the result and rejects cut-off output.

The engine also accepted Lightning’s normal-ceiling attack with six vectors during the five-model workflow; this is real step evidence, separate from the small probes and insufficient for catalog promotion under this job’s gate.

Neither fence removal nor shape normalization can recover `content:null` or a response cut off before visible JSON exists. These captures establish a ceiling/visible-output problem for those attempts, not malformed visible JSON and not a general inability to complete structured work at the normal ceiling. Any future probe-budget/reasoning change should be tested separately; it is not implemented or used to promote these results. Structural validation also does not establish that arbitrary prose is substantively correct.

## Exact defaults and full-chain comparison

Before the measured contest runs, local harness startup attempts made zero provider requests: first the anonymized base judge prefix conflicted with the composition engine, then the guard caught runtime-injected application notice/speaker strings. Those local failures were archived and excluded from model timing/failure counts. The prefix and transport anonymization were corrected before the measured runs.

The configured judge `recursive/flint-v1.0:free` disappeared from the fresh public inventory. The released CLI's exact-default preflight returned exit 3, `CONFIG_INVALID`, and `Unknown OpenRouter model in SQUAD_JUDGE_MODEL: recursive/flint-v1.0:free.` It made **zero generation requests**. This is saved as a real CLI transcript, separately from the earlier offline inventory check.

The first current-roster tournament used the concrete free successor `recursive/flint-v1.1:free`. Its judge failed both 120-second attempts, including the replay, and the router ended the tournament with `JUDGE_INVALID_VERDICT`. All six submitted entrant attempts completed. One upstream capture later ended at `length`, after 324.84 seconds, with no visible verdict. The recorder drained abandoned streams for evidence, so that capture continued beyond the application's deadline; this can retain provider work longer than a direct client cancellation. The other late stream was interrupted when stopping this failed experiment. Both provider generation lookups report cost zero; full output was not recovered for the interrupted stream. This initial failed trial is not a completed chain, and its slow drain is not included in the fallback comparison's application wall time.

The release fixes tournament judge effort at high; setting a lower environment preference does not change that policy. No unimplemented low-effort override is claimed. Instead, the completion comparison uses **Ernie as the same fallback judge in both arms**, chosen because its ballots passed in all three serial passes. The current arm retains exactly Super/Ultra/Nano as entrants and has a separate Ernie judge. The uptime arm retains all five requested entrants; Ernie also judges in a separate blind context. That role overlap is an asymmetry and a limitation for judging quality, while these trials compare operational completion. No claim of model impartiality is made. Flint's disappearance and successor failure remain explicit negative results, and none of these substitutions is labelled the exact default configuration.

Both tournaments use the same neutral personal to-do-app brief, at most 90 requested words, and a 4,096-token entry ceiling. The last accepted champion entry is selected by contest ID, final ranking round/replay and entrant, with completed status. Its exact text and source event ID/sequence are saved, then the text is pasted into the ordinary headless `@all $blow_it_up` command. This is a manual content chain; headless direct quoting of a tournament-entry event is unsupported, so native saved-result chaining is not claimed. No champion means no fabricated attack target.

Contest requests retain normal application concurrency, retries and failovers rather than the proof experiment's serial throttle. Each stage has a 20-minute harness bound, with graceful interrupt and explicit incomplete outcome if reached. Any comparison of wall times must account for the larger roster's extra rounds and calls: absent failures, three entrants require seven tournament calls, whereas five require eighteen. The attack targets are the two different champion plans, so their complexity can also affect attack/ruling time. Trial order, changing provider load, Ernie’s dual role in the five-model arm, and roster size are confounders. These are two live trials, not a statistically reliable model ranking or proof that roster choice alone caused a timing difference.

| Profile | Tournament | Attack | Whole chain | Provider HTTP calls / 429s | Repairs / automatic model failovers | Result |
|---|---:|---:|---:|---:|---:|---|
| Exact defaults, Flint v1.0 judge | preflight refused | not started | not runnable | 0 / 0 | 0 / 0 | Missing configured judge; CLI exit 3 |
| Current entrants, Flint v1.1 successor | router failed after 256.12s; one round replay | not started | incomplete | 8 dispatched; 7 complete captures / 0 observed 429s | no valid judge verdict / 0 | Six entrant attempts completed; two judge attempts failed; interrupted late capture |
| Super / Ultra / Nano, **Ernie judge** | **55.47s** | **286.68s** | **342.15s (5m42s)** | **18 / 2** | **2 / 0** | Both stages COMPLETE; 16 ruled findings; no skipped members |
| Gemma / Nano / Lightning / Ernie / Ultra, **Ernie judge** | **309.57s** | **488.40s** | **797.97s (13m18s)** | **60 / 31** | **3 format + 3 failed-member retries / 0** | Both stages COMPLETE; Gemma forfeited/skipped; 13 ruled findings |

The smaller chain used 16 logical durable attempts, all transport-completed, with an Ultra attack repair and a Super challenge repair. Two extra HTTP 429s from Ernie were recovered inside the transport layer; those are real wire calls even though they do not create separate durable logical attempts. No `MODEL_FAILOVER` notice occurred. Its tournament champion was Super; the accepted entry was pasted unchanged into attack.

The five-model chain used 35 logical durable attempts: 29 transport-completed and six Gemma failures. Its 60 wire calls included **24 Gemma 429s and seven Ernie 429s**. Gemma had two durable attempts in each of tournament entry, attack, and challenge; the underlying application transport retried 429s, producing more wire calls. This was the release's automatic behavior, not additional manual retries. Lightning challenge, Nano challenge, and Ernie ruling each had a second format attempt. Lightning’s challenge and Ernie’s ruling were accepted after repair; Nano’s challenge remained rejected and was skipped. The final report has four accepted attacks, three accepted challenges, 13 ruled findings and `unruled=false`; its skipped list contains Gemma attack/challenge and Nano challenge. Nano's challenge therefore must not be described as accepted merely because its HTTP receipts completed. Its champion was Ernie. The tournament CLI exit was 1 because of member failures despite the committed COMPLETE state and champion; the attack CLI exit was 0. This is completed **with omissions**, not five clean participants.

All recorded contest `Retry-After` headers were absent. Ernie's entrant/judge overlap increases its request density in the five-model arm and can contribute to rate limits. Do not attribute all 31 rate-limit responses or the timing difference solely to the uptime-ranked models.


## Demo recommendation and limits

**Recommended live demo profile:** keep **Super, Ultra and Nano** as entrants and explicitly configure **Ernie** as the separate judge. This is the only tested three-entrant profile here that completed the entire tournament-to-attack path. Budget roughly six minutes for this neutral example, not an instant result. Ernie recovered two tournament 429s automatically and produced the final ruling; that is observed recovery, not a promise of future availability. Replace the missing Flint v1.0 binding; do not simply substitute Flint v1.1 and assume it works.

**Named entrant spare: Lightning.** It completed normal tournament entries, its six-vector attack was accepted on the first attempt, and its challenge was accepted after one repair. Use it as an explicitly selected spare at normal contest ceilings, not as a newly catalog-proven model or as the preferred judge. Keep **Super first in the judge fallback list**, followed by Ultra and Nano; these are configured member nicks. The automatic judge-spare path itself was not exercised in these completed trials, so this fallback ordering is a recommendation rather than a verified failover result.

A nonsecret profile for the demonstrated primary roster is:

```dotenv
SQUAD_MODEL_SUPER=nvidia/nemotron-3.5-super-vl:free
SQUAD_MODEL_ULTRA=nvidia/nemotron-3-ultra-550b-a55b:free
SQUAD_MODEL_NANO=nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free
SQUAD_JUDGE_MODEL=baidu/ernie-5.5-flash-preview:free
SQUAD_JUDGE_FALLBACKS=super,ultra,nano
SQUAD_DAILY_MAX_USD=0
SQUAD_PING=off
```

Keep the credential in the process environment, outside that file. The tested headless runs used `--no-ping`; this profile deliberately does not claim that Ernie or Lightning met the strict small-probe gate. **No model qualified for a proof update**, so **catalog flags remain unchanged**. This is an explicit demo recommendation based on the completed normal-ceiling chain, not a recommendation to silently label unqualified models proven in automatic setup. A new catalog-proven separate judge cannot be supplied by these three-model rechecks.

Available demo paths:

1. **Use the demonstrated three-entrant profile (recommended)** with the explicit Ernie judge override and zero-dollar cap; verify the exact demo binary/configuration before going on camera.
2. **Use Lightning as the named manual entrant spare** between contests if one primary entrant is unavailable; preserve the accepted champion plan when changing the roster.
3. **Stop if upstream service is unavailable.** Ctrl+C stops the tested headless run and retains already committed evidence. Use a saved completed run rather than implying a live contest finished when it did not.

Avoid Gemma for this demo: it returned 12/12 serial-probe 429s and all six durable contest attempts failed. Also avoid a five-entrant first demo: it made substantially more calls, encountered omissions, and took more than twice as long in this observation. Neither conclusion requires weakening any JSON schema. The stale-ID CLI refusal also provides no named replacement choices; preconfiguring this explicit profile avoids making the presenter guess at startup.


## Verification and artifacts

- **Protocol audit passed:** 36 exact probe calls, nine model/pass CLI results, zero interval overlap; minimum adjacent completion-to-next-start gap **20.000005s**. End-to-next-pass-start cooldowns were **600.127488s** and **600.118760s**. All 36 used 512 output tokens, nonstreaming transport, `low` reasoning and web disabled. Totals: 21 HTTP 200 and 15 HTTP 429. All captured probe `Retry-After` headers were absent.
- **Qualification audit passed:** strict tables match the released CLI merge patches. Gemma passed 0/12; Ernie 9/12 (all three rulings unavailable); Lightning 2/12 (the two revision replies). No model passed all four in all three passes. Fence removal changes zero observed Lightning outcomes. Catalog files are unchanged.
- **Completion audit passed:** both Ernie-judge chains retain a committed tournament champion, the exact accepted source text/event identity, terminal attack COMPLETE, accepted rulings, and `unruled=false`. The current chain has 16 findings; the five-model chain has 13 with the omissions listed above. No automatic model replacement was recorded. Application-native completion times also support the wall-clock summaries; observer draining did not add a material tail to these completed fallback chains.
- **Free budget audit passed:** aggregate Squad ledger spent **$0.000000**, reserved **$0.000000**. The proof and both completed comparison ledgers have zero unknown calls. The abandoned Flint-successor trial retains **two unresolved free receipts locally**; their separate provider generation lookups both report **$0**. This is not a claim that the application reconciled those two rows. Missing usage on a 429 is not a reported-cost receipt; authorization was limited to catalog-priced free models with the daily cap zero.
- **Capture audit:** 85 completed contest HTTP captures are retained compactly, plus native evidence and provider receipts identifying the one interrupted Flint stream whose complete body was not recovered. Contest capture timestamps and retry counts are available per request. The two completed comparison arms account for 78 of those captures. Intermediate 429 retries inside a logical attempt are included, rather than hidden by ledger aggregation.
- **Privacy/content audit passed:** the saved actual outbound proof/contest requests contain zero project/owner-name matches. The runtime name guard blocked local attempts before dispatch until notice/speaker anonymization was corrected. New saved artifacts and working captures have zero credential-prefix matches; no key value, Authorization header or account user ID is included in the packaged evidence.
- **Scope audit passed:** only this report and its evidence are added; product code and catalog proof flags remain unchanged. No Rust/workspace build ran. Released-binary checksum/version verification, Python harness syntax checks, offline guard tests and raw-data audits passed. Live outcomes above are for v0.8.0, not a compiled verification of a future demo build.


Raw exact probe values, compact contest traffic, native committed events, source identities, per-attempt accounting, and the real default-preflight transcript are in [evidence.json](proven-models-2026-12-03-recheck/evidence.json). Raw working captures remain outside the repository under `/tmp/squad-free-recheck-20261203` on dev2. No product code changed. Catalog proof flags may change only for a model that passes all four original probes in **all three** passes; contest success, parser speculation and inventory membership cannot substitute for that rule.

verified
