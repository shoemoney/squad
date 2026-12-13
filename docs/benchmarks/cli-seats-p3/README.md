# CLI seats: Phase 3 full-pipeline measurement

The default roster has **3 complete pairs**, rather than the plan's 10. This is a
recorded Phase 3 deviation: further Muse-led default pairs would have cost
about $12 of OpenRouter baseline spend for a result already measured (lower
quality), so that spend was deferred. The **≥10 default-roster pairs** run in
Phase 4 with the Claude Code Squad Leader, after its admission proofs. The
measured quality finding stands: OpenRouter scored higher than Muse;
Muse-routed Squad is near $0 OpenRouter but lower quality on these tasks.

Ten historical two-writer pairs and three new default five-writer pairs are reported separately. Every arm runs writers, combine, Blow it up attacks and ruling. A retained v1 counts as a completed pipeline, not as a successful rewrite or a passing document. This measures OpenRouter bills; subscription fees, plan quota and elapsed time are not assigned dollar values. Quality is scored independently and reported alongside billing. Scope: these synthetic flag/counter tasks use small saved source packs; the results apply to those tasks and selected rosters.

**Default-roster aggregate saving: 70.17%**, below the 80–95% target. The idea arm is mixed after the real capacity choice. Small-roster aggregate saving is 100.00%.

A is all OpenRouter. B routes the selected members and Squad Leader to Muse. A B arm labelled **mixed** instead routes the Squad Leader and ruling to OpenRouter after the real capacity choice; that paid spend remains in B. The runner requires an explicit roster, records its full nick/model list, uses each pair’s own saved task and source pack, alternates first arms, and waits strictly over one hour from the first arm’s last packed call (or end for an idea without a pack).

## Small roster: two writers plus default Squad Leader

| Pair | Mode | First | Washout seconds | A bill | B bill | Saving | B route |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| [1](r3-pair-1.json) | idea | A | 3601.801 | $1.401480 | $0.000000 | 100.00% | Muse |
| [2](r3-pair-2.json) | feature | B | 3602.780 | $0.798755 | $0.000000 | 100.00% | Muse |
| [3](r3-pair-3.json) | review | A | 5372.226 | $0.522231 | $0.000000 | 100.00% | Muse |
| [4](r3-pair-4.json) | idea | B | 3784.406 | $1.446061 | $0.000000 | 100.00% | Muse |
| [5](r3-pair-5.json) | feature | A | 4588.930 | $0.849131 | $0.000000 | 100.00% | Muse |
| [6](r3-pair-6.json) | review | B | 3604.610 | $0.441862 | $0.000000 | 100.00% | Muse |
| [7](r3-pair-7.json) | idea | A | 3653.499 | $1.400411 | $0.000000 | 100.00% | Muse |
| [8](r3-pair-8.json) | feature | B | 3681.813 | $0.778929 | $0.000000 | 100.00% | Muse |
| [9](r3-pair-9.json) | review | A | 3771.621 | $0.503989 | $0.000000 | 100.00% | Muse |
| [10](r3-pair-10.json) | idea | B | 3712.677 | $1.508612 | $0.000000 | 100.00% | Muse |

Complete-run saving: median **100.00%**, range **100.00–100.00%**; aggregate `1 − sum(B)/sum(A)` = **100.00%**. B final documents passing required sections: **8/10**. A/B totals: **$9.651461/$0.000000**.

## Default roster: five writers plus default Squad Leader

| Pair | Mode | First | Washout seconds | A bill | B bill | Saving | B route |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| [11](r3-pair-11.json) | idea | A | 3603.222 | $2.667605 | $1.460299 | 45.26% | mixed |
| [12](r3-pair-12.json) | feature | B | 3825.021 | $1.293136 | $0.000000 | 100.00% | Muse |
| [13](r3-pair-13.json) | review | A | 4831.089 | $0.934551 | $0.000000 | 100.00% | Muse |

Complete-run saving: median **100.00%**, range **45.26–100.00%**; aggregate `1 − sum(B)/sum(A)` = **70.17%**. B final documents passing required sections: **3/3**. A/B totals: **$4.895292/$1.460299**.

The first default idea attempt stopped before combine: 173,465 bytes and 61,897 estimated tokens exceeded the 60,000-token Muse cap. The fresh full attempt used the conservative 16,000-token idea writer allowance, selected the real up-front “Squad Leader and ruling on OpenRouter” recommendation, and retained all five Muse writers and attackers. Its mixed bill includes the original $0.010531 writer-format repair; both attempt folders and every turn remain counted.

The current preflight uses the largest B-arm writer in all thirteen committed
r3 records: 8,283 idea words (pair 11), 5,098 feature words (pair 5), and
3,773 review words (pair 13). Six characters per word plus 5%, rounded up to
100 characters, gives 52,200 / 32,200 / 23,800 characters **per writer**.
Design is uncalibrated and uses the largest calibrated allowance (52,200).
The same 4,096-token Muse answer reserve applies before writers and at actual
combine dispatch. Three idea writers fit the empty-pack estimate; four or five
do not. Five-writer feature and review estimates still fit with their saved
measured source packs. Actual prompts remain checked, including the recorded
five-writer refusal at 61,897 tokens. Historical records above retain the
original 16,000-token allowance and 120,337-token estimate.

## Independent quality judgments on plan-billed CLIs

Writers and the effective final Ultimate are scored in separate calls. Each comparison runs both X/Y orders, with seeded randomized first labels independently for each pair, stage and judge. The committed judge script includes only that stage’s artifacts and the pair’s own task/source; intermediate combines and duplicate exported finals are excluded. Winners are derived from scores after mapping labels back to A/B, rather than trusting inconsistent winner prose.

| Judge CLI / version | Company | Model | Billing |
| --- | --- | --- | --- |
| `gemini` / 0.73.0 | Google | `gemini-3.8-flash` | Plan quota, $0 OpenRouter |
| `codex` / codex-cli 0.177.4 | OpenAI | `gpt-6.1-sol` | Plan quota, $0 OpenRouter |

Gemini uses read-only plan mode, `--skip-trust` and an input file inside the call folder. Codex uses a read-only sandbox, ChatGPT login, low reasoning and stdin input. API billing keys are removed from both child environments. CLI versions, exact commands, label mappings, artifact hashes, usage, scores and any failure/fallback are retained per call. Failed CLI comparisons alone may use their recorded cheap OpenRouter fallback. The first eighty OpenRouter judging calls preceded the steering to plan-billed judges; their $0.199284 is preserved as superseded spend, and their scores are excluded. The old joint writer/Ultimate judgments in r2 are also superseded. Native writer bundles are explicitly delimited independent alternatives, graded individually and averaged; forty earlier native writer comparisons without that instruction are retained as superseded $0 plan-quota attempts. Ultimate judgments were already separate and were retained.

| Pair | Writer mean A/B | Ultimate mean A/B | Gemini order agreement W/U | Codex order agreement W/U | Judge agreement W/U | Stable consensus winner W/U |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 8.825/8.100 | 8.500/7.775 | no/no | yes/yes | yes/yes | none/none |
| 2 | 8.775/8.050 | 8.800/7.925 | no/no | yes/yes | no/yes | none/none |
| 3 | 8.725/6.600 | 8.500/5.750 | yes/yes | yes/yes | yes/yes | A/A |
| 4 | 8.925/8.200 | 8.275/8.300 | yes/no | yes/no | yes/no | A/none |
| 5 | 8.950/6.850 | 7.900/7.975 | yes/yes | yes/yes | yes/no | A/disagree |
| 6 | 7.425/7.450 | 7.500/7.750 | yes/yes | yes/yes | no/no | disagree/disagree |
| 7 | 8.725/8.075 | 8.500/7.200 | no/no | yes/yes | yes/yes | none/none |
| 8 | 9.125/8.000 | 9.400/8.500 | yes/yes | yes/yes | yes/yes | A/A |
| 9 | 8.800/7.375 | 7.975/9.075 | yes/yes | yes/no | yes/no | A/none |
| 10 | 8.850/8.050 | 8.850/7.200 | no/yes | yes/yes | yes/yes | none/A |
| 11 | 8.400/7.500 | 8.725/7.275 | yes/yes | yes/yes | yes/yes | A/A |
| 12 | 8.700/7.850 | 8.925/7.350 | yes/yes | yes/yes | yes/yes | A/A |
| 13 | 8.125/6.225 | 8.125/5.625 | yes/yes | yes/yes | yes/yes | A/A |

Judge agreement compares each judge’s winner after averaging its two orders. The stricter stable subset requires both label orders to agree for **each** judge. A stable consensus additionally requires those judges to name the same winner.

| Roster | Stage | Mean A/B | Gemini stable pairs | Codex stable pairs | Judge agreement | Both judges stable | Stable-subset mean A/B | Stable A/B/tie/disagree |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| small | writers | 8.713/7.675 | 6/10 | 10/10 | 8/10 | 6/10 | 8.658/7.412 | 5/0/0/1 |
| small | ultimate | 8.420/7.745 | 6/10 | 8/10 | 6/10 | 5/10 | 8.430/7.435 | 3/0/0/2 |
| default | writers | 8.408/7.192 | 3/3 | 3/3 | 3/3 | 3/3 | 8.408/7.192 | 3/0/0/0 |
| default | ultimate | 8.592/6.750 | 3/3 | 3/3 | 3/3 | 3/3 | 8.592/6.750 | 3/0/0/0 |
| all | writers | 8.642/7.563 | 9/13 | 13/13 | 11/13 | 9/13 | 8.575/7.339 | 8/0/0/1 |
| all | ultimate | 8.460/7.515 | 9/13 | 11/13 | 9/13 | 8/13 | 8.491/7.178 | 6/0/0/2 |

For writers, the agreed-order subset means are A 8.575, B 7.339; stable wins A/B/tie/disagree: 8/0/0/1. **A won more agreed pairs.**


For ultimate, the agreed-order subset means are A 8.491, B 7.178; stable wins A/B/tie/disagree: 6/0/0/2. **A won more agreed pairs.**


## Failures, repairs and retained versions

Every charged or dispatched attempt remains in its pair record. Invalid nonce framing, empty/rejected rewrites and missing required sections are reported rather than discarded.

| Pair/arm | Failure or retained result |
| --- | --- |
| 1/B | `member:gpt`: answer format not recognized; framing invalid; dispatched True at 2026-12-13T15:52:04.416021626+00:00 |
| 1/B | Writer repair 1: retry failed writer once with fresh nonce. Successful writers retained; all prior costs/attempts remain counted. |
| 1/B | v1 kept: No changed section could be applied to v1. |
| 1/B | `an-offline-cli-stores-one-boolean-ultimate.prd.md` missing sections [9, 10]. |
| 4/B | `member:gpt`: answer format not recognized; framing invalid; dispatched True at 2026-12-13T14:54:03.347351330+00:00 |
| 4/B | Writer repair 1: saved failed writer. Successful writers retained; all prior costs/attempts remain counted. |
| 4/B | 2 resumed attempt(s), retained in the record. |
| 6/B | `member:gpt`: answer format not recognized; framing invalid; dispatched True at 2026-12-13T14:58:25.715991900+00:00 |
| 6/B | Writer repair 1: saved failed writer. Successful writers retained; all prior costs/attempts remain counted. |
| 6/B | 1 resumed attempt(s), retained in the record. |
| 8/B | `leader`: answer format not recognized; framing invalid; dispatched True at 2026-12-13T15:02:54.246435+00:00 |
| 8/B | 1 resumed attempt(s), retained in the record. |
| 10/B | v1 kept: v2 is missing section(s) 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13. |
| 10/B | `plan-a-single-user-offline-envelope-ultimate.prd.md` missing sections [9, 10]. |
| 11/B | `member:gemini`: answer format not recognized; framing invalid; dispatched True at 2026-12-13T18:02:02.061363016+00:00 |
| 11/B | `member:grok`: answer format not recognized; framing invalid; dispatched True at 2026-12-13T18:20:53.567502399+00:00 |
| 11/B | `member:grok`: CLI exited unsuccessfully; framing not_checked; dispatched True at 2026-12-13T18:21:38.754270702+00:00 |
| 11/B | `member:grok`: CLI exited unsuccessfully; framing not_checked; dispatched True at 2026-12-13T18:28:12.440024836+00:00 |
| 11/B | Writer repair 0: retry failed writer once with fresh nonce. Successful writers retained; all prior costs/attempts remain counted. |
| 11/B | Writer repair 2: retry failed writer once with fresh nonce. Successful writers retained; all prior costs/attempts remain counted. |
| 11/B | Attempt 1 stopped: Squad Leader: prompt exceeds CLI limits: CLI prompt: 173465 bytes (cap 16777216), about 61897 tokens including answer (limit 60000). Paid $0.010531; all turns and costs remain counted. |
| 11/B | 1 OpenRouter repair-model call(s); billed in the stage totals. The earlier runner did not retain the original missing-section detail. |
| 11/B | 2 distinct full-attempt folders; failed-attempt costs and turns are merged into this arm. |

The earlier schema-1 [pair 1](pair-1.json) and [pair 2](pair-2.json) are incomplete attempts under the old 8,192-token/$5 limits and are excluded. Their manually annotated quality summaries, requested-model map and savings annotations are frozen archival fields, not outputs of the new exporter. Missing original starts remain null; they cannot support washout/completion claims. The ten r2 pair files are also retained with superseded quality for provenance; all ten are reproduced byte for byte with `--historical`. Twelve older misselected writer judgments and twenty joint-stage judgments remain billed in the historical round’s $9.814586. The failed 65k long-answer capacity proof remains failed length evidence; eight historical capacity calls are counted in that historical total of 74 Muse turns. No capacity-proof calls were added this round.

Cache reads/writes are retained per call; null means unreported, not zero. B calls never reuse a baseline’s fresh pack cache. A kept v1 is the effective final sent to the separate Ultimate judge. Section checks are Squad’s own mode-specific checks, not merely word counts.

## Reproduction and gates

Raw evidence, prompts, PRDs, catalog, request/response bodies, per-call bills and checks are exclusively in `/data/cache/cli-seats/evidence-p3-r3/`; historical inputs remain in `evidence-p3-r2`. Credentials enter through environment variables, never arguments or evidence files. Nobody logged in or out. The committed scripts are the actual runner, exporter and judge used for this report.

```sh
python3 scripts/dev/cli-savings-ab.py --root /data/cache/cli-seats/evidence-p3-r3 --binary "$PWD/target/release/examples/cli-seats-run" --muse /home/shoemoney/.local/bin/muse
python3 scripts/dev/cli-savings-quality.py --root /data/cache/cli-seats/evidence-p3-r3 --legacy-root /data/cache/cli-seats/evidence-p3-r2
python3 scripts/dev/cli-savings-export.py --root /data/cache/cli-seats/evidence-p3-r3 --legacy-root /data/cache/cli-seats/evidence-p3-r2 --output /data/cache/cli-seats/evidence-p3-r3/reexport --measure "$PWD/target/release/examples/cli-seats-measure"
```

The runner skips already-recorded arms, and the judge reuses saved receipts; these commands do not rerun completed provider work. Compare each reexported `r3-pair-*.json` with the committed file. `reproduction.json` records all thirteen identical hashes; `historical-reproduction.json` records all ten identical r2 files. To reproduce r2, add `--historical` and select a separate output directory. Raw artifact paths and local timing vary in a new paid run, so a new run is a new measurement rather than a byte-identical replay. Exporting the saved inputs is deterministic.

This round paid **$6.554875 of $15**: pipeline bills $6.355591, superseded pre-steering judging $0.199284, and current CLI-judge fallbacks $0.000000 (0 calls). Primary judging retained 104 comparisons. Muse used **43/60 turns**. Weekly usage was checked before each new pair and stayed at or below 85%.

Validation: `cargo fmt --check`, strict workspace/all-target Clippy, workspace Nextest and seventeen Python tests pass. Eight no-seat goldens are byte-identical to origin/main. Evidence and diff scans contain zero live-key hits. Logs, code hashes and final gate counts are in the external evidence directory. Native macOS and hosted CI were not run.
