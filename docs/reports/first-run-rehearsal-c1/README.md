# First-run rehearsal on c1d41a628

Tested source: **c1d41a628747342522c37f8ba848c43489e10df2**. Release binary:
`squad 0.9.0-beta.1`, Linux x86_64, dev4, 2026-12-04 UTC. Product code was not
changed. Evidence branch: `test/v1.0.0-first-run-rehearsal-c1`.

## Regressions and defects first

This section compares with **round six** of
`git show origin/test/v1.0.0-first-run-live:docs/reports/v1.0.0-first-run-live.md`,
which used frozen source `5a142ea132ef8b8f0106d3bab159529102ca98fe`.
Earlier rounds in that report failed; its final free round passed.

**Blocking observed regression: A did not save a final PRD.** Finalization tried
Ernie → Ultra → Nano → Super twice each (eight completed transport requests),
but every finalization work ended `JUDGE_INVALID_MODE_OUTPUT`: “This member
could not supply a usable build specification.” The app reached FAILED /
`judge_failed` before the host reset. It saved only a clearly labelled partial
PRD. The baseline saved a final PRD. See [last flushed failure screen](A-80x24/last-recovered-screen.txt),
paired `resumed-failure-recovery-default` captures, [runtime audit](A-80x24/runtime-audit.json),
and the [partial artifact](A-80x24/saved/design-a-local-first-1-partial-prd.md).
The audit does not establish the precise rejected field; malformed JSON, quota
refusal and token cutoff are not inferred from the generic validation error.

1. **Nancy latency nearly doubles; repairs are opaque in the viewport.** Current
   Nancy uses 28 model requests and **1105.107s**, versus **562.3s** before.
   Ultra's first revision failed after 180s and its second completed; the screen
   stayed `revising · step 4` and reset its timer without naming the failure in
   the main viewport. It eventually saved, disclosing excluded Super/Ultra replies
   and 12 remaining reasons. The earlier run also disclosed unusable replies, so
   exclusions alone are not newly introduced. See A's `nancy-progress-*` and paired
   `nancy-saved-default-write-prd` captures and [runtime audit](A-80x24/runtime-audit.json).
2. **Worse observed attack outcome and latency.** This run retains eight findings,
   including two explicitly unruled. The prior free run reported four retained
   findings without unruled entries. Current attack request interval is 217.4s,
   versus 145.9s before. See A's paired `attack-saved-default-patch` captures and
   [runtime audit](A-80x24/runtime-audit.json). Live model variability and repairs
   prevent attributing this difference to a particular source change.
3. **Worse observed Survey effort and latency.** B uses 13 generations and 320.875s,
   versus 11 and 205.4s before, with three report attempts rather than one. It
   discloses three unresolved claims, versus zero before. This still satisfies
   participation completion. The baseline's exact B question is absent from its
   committed report and exists only in external Mac evidence; this run uses an
   equivalent priority question, quoted below. This is an observed difference,
   not a controlled prompt-identical performance regression.
4. **Survey export defects, newly evidenced here.** The
   [saved Survey](B-80x24/saved/for-a-one-person-off-1.md) has 35 empty
   `Settling question:` labels, unresolved `Reference 30/31/32` labels with no
   mapping to its 24 claims, and intermediate `Survey state: reporting` and
   `Survey state: complete` lines. These defects are also visible in the paired
   `saved-survey-reader` captures. Its 3,299 words bury the requested concise
   recommendation under overlapping claim bands. The baseline export is not
   available in this repository, so new introduction is unproven.
5. **Small stranger-copy gaps.** The picker does not explain the practical
   difference between `proven`, `ready`, `Strict ballot JSON and labels passed`,
   and `full catalog proof incomplete (contest-chain evidence only)`.
   [A picker](A-80x24/005-picker-default-roster.txt) still clearly offers Save,
   Retry and Back. At 80 columns, the background-colour notice truncates its
   consequence after `so…`; it offers F7 details and Esc close. Neither blocks
   progress.

## Verdicts

| Scenario | Verdict | Model requests | Time / result |
|---|---|---:|---|
| A0, no key and exit | **PASS**, both widths | 0 | 5.487s / 9.437s; exit zero, no credential saved |
| A, Enter-only full chain | **FAIL** | 95 | 43m36.901s from launch to last saved-failure frame; partial PRD only |
| B, typed key/restart/Survey | **PASS** | 29 = 16 setup + 13 Survey | 503.403s including restart/read/capture time; Survey request interval 320.875s |

Additional width-only onboarding: 16 model requests; 139.664s, clean exit before
Tournament dispatch. Post-reset A resume/startup retry: 5 model requests. **Total
145 model requests**, plus metadata/receipt HTTP calls bounded separately below.
The original A failure is not converted into a pass by later resumed inspection.

## Method and provenance

One release build: `cargo build --release -p squad-cli -j 8`, dedicated target,
2m24s, after checking dev4's memory (26 GiB available) and disk (1.7 TiB free).
The only existing scratch Squad binary embedded `27ff8333`, so it was rejected.
[Binary provenance](binary.json) records the exact commit and SHA-256;
[build log](build.log) records successful compilation.

Each initial scenario used an empty HOME and working directory, PATH
`/usr/bin:/bin`, `TERM=xterm-256color`, `LANG=C.UTF-8`, and the ordinary binary.
Only A and the additional large-width onboarding check inherited the key.
B used explicit `setup`, an empty key field, and one private paste; its restart
used no environment key. No provider URL, model, judge, configuration-file,
data-directory, budget, no-ping, fixture, or catalog overrides were supplied.
The app's own default daily budget was $150; that displayed ceiling was never
used to authorize paid work.

[Driver](driver.py) owns private tmux servers and captures the real application's
screen, with no application instrumentation or code changes. `actions.jsonl`
records all app inputs, replacing the typed key with a private-input marker.
`frames-*.jsonl.gz` holds chronological screen observations; numbered `.txt`
files capture decision points. PNGs are labelled rasterizations of real tmux
text, not native desktop screenshots. [Paired capture helper](capture_pair.py)
resizes the same live PTY to 120×36 and back to 80×24 without sending app keys.
This tests both geometries within one chain rather than purchasing duplicate
model runs. Fresh `A-onboarding-120x36` covers the earlier large-width wizard and
Tournament-input screens and stops before starting a second Tournament.

Initial harness-only attempts are retained under `harness-*`: a missing raster
font and a pyte decoder that left stale text after a transition. Those attempts
were discarded, all their homes removed, and all functional cases repeated with
tmux capture. They made no provider requests. Decoder remnants are not product
defects. The final driver uses tmux directly.

The remote release head was observed at `8db7fb8b…` during testing. It changes CI,
scripts and reports only; its complete `crates` tree and Cargo files are identical
to the tested pin. [Source-equivalence evidence](remote-source-equivalence.json)
records both hashes and all changed paths. The binary was not rebuilt or silently
substituted.

## A0 — no key, first launch, clean exit

**PASS at 80×24 and 120×36.** Empty key field; the screen explains that one
OpenRouter key works for free and paid models, creating a key is free, and gives
the key URL. Its footer says `Esc Quit setup options`. Esc opens a numbered menu
with Continue setup preselected and `q Quit setup`. q exits with status zero.
No key was entered, no credential file or database was created, no provider
request was made. Exit times: 5.487s and 9.437s, including driver interaction.
See [80-column evidence](A0-80x24/) and [120-column evidence](A0-120x36/).

This is stricter than the precedent's A0, which inherited an already-masked key
and completed free setup before exiting. No no-key/free-provider completion is
claimed: the app clearly requires an OpenRouter account key.

## A — free Enter-only guided chain: FAIL at finalization

Original brief, verbatim from the earlier acceptance report:

> Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

The default scan selected Super/Ultra/Nano and separate free Ernie judge.
Enter accepted that roster, Build a plan, Tournament, and everyone. Ultra won
after two accepted elimination rankings. Enter selected Blow it up, its free
confirmation, Patch, its free confirmation, then Negative Nancy and its single
free confirmation. No manual repair, price-class change, or model change was
made. The action ledger is the authority for subsequent steps.

Patch saves a 1,288-word revised plan. Nancy saves a 1,782-word revision,
explicitly excluding unusable Super and Ultra replies and keeping 12 open
reasons plus one earlier finding. Enter selects Write the PRD; one confirmation
quotes the 1,782-word revised plan, 13 surviving findings and 26 fixed, free.
No manual retry, rematch, prompt reconstruction, restart or roster repair occurs
in the original uninterrupted attempt. PRD later fails after all four free
finalization authors exhaust their two attempts. The subsequent host-reset
inspection is separate, described below.

| A stage | Model requests | Request interval | Earlier interval | Price → recorded cost |
|---|---:|---:|---:|---|
| Setup/readiness | 17 | 16.410s | 16.6s | $0.00 → $0.00 |
| Tournament | 7 | 115.647s | 128.7s | free → $0.00 |
| Blow it up | 10 | 217.425s | 145.9s | free → $0.00 |
| Patch | 2 | 103.217s | 90.0s | free → $0.00 |
| Negative Nancy | 28 | 1105.107s | 562.3s | free → $0.00 |
| PRD, failed | 31 | 929.026s | 480.8s, saved final | free → $0.00 |

![Observed stage-time comparison](stage-time-comparison.png)

These intervals span first request start to final receipt end for each stage;
they include automatic retries/repairs and exclude operator time between stages.
They are live observations, not isolated performance benchmarks. A and B overlap
at Tournament/Attack; the width-only setup overlaps Nancy.

## B — typed key, persistence, restart, saved free Survey

**PASS.** The empty key field and masked filled field are captured. Enter
validates, chooses the default free scan and accepts Super/Ultra/Nano, with Super
as free judge after Ernie is rate-limited. The app saves
`~/.config/squad/.env`; metadata-only checks show **0600**, UID **1000**, matching
the current user. [Metadata](B-80x24/credential-saved-metadata.json) records that
contents were not read. Restart uses the same HOME with no environment key and
no second paste, and opens the free start menu without a key prompt.

Enter Build a plan, the offered `i Survey` shortcut, type this question, then
Enter everyone:

> For a one-person offline task tracker, which should v1 prioritize: fast task entry, recurring tasks, or collaboration? Give a concise recommendation with reasons and tradeoffs.

It automatically saves `work/for-a-one-person-off-1.md`; Enter on the selected
Read the result opens the reader. Enter returns to the room; Ctrl+C exits zero.
The answer recommends fast entry first, recurrence later, and no collaboration.
All required Survey participation is accepted; 24 unique claims, 21 classified,
three unresolved are clearly disclosed. Completion describes participation,
not universal agreement or correctness. Its output defects are listed above.

Setup/readiness: **16 requests, 15.892s**. Survey: **13 requests, 320.875s**.
Initial launch to final clean exit including manual capture/restart/read time:
**503.403s**. No user retry, paid consent or second key paste was needed.
The three report attempts completed at transport level; transport completion
does not mean their structured output was all accepted on first attempt.

## Prices, requests and credentials

Setup explicitly selects `Free scan: $0.00` and labels the alternative paid scan
optional/billed, bounded at $0.54 for 11 model-role checks. The paid option was
never selected. The picker labels paid entries `not checked`; the room says
`Free models: no charge`. Every guided stage confirmation says
`Free with free models`, remaining $150.00, daily limit applies. Patch additionally
discloses its bounded alternate-author allowance. Every recorded requested model
is a concrete `:free` ID. No paid continuation was accepted.

The generation count includes every setup ping, ballot/readiness probe, repair,
failed request, judge request and all guided work across all owned scenarios.
A conservative early guard is set at 160 recorded model attempts, leaving
40 slots below the hard 200 for metadata and in-flight work. OpenRouter metadata
GETs are not represented in the model ledger. Source inspection identifies four
on an ordinary successful fresh setup/open (key validation, public model list,
scan snapshot, room resolution) and one on saved-key room restart. Metadata
retry/receipt GETs cannot be reconstructed exactly from final generation rows;
generation counts below are observed, metadata counts are explicitly inferred.
The additional [all-HTTP bound](request-bound.json) and [guard](request_bound.py)
include **at most 33 metadata GETs** across three fresh setup/opens, B restart,
post-reset A resume and its one startup retry, accounting for up to three tries
per resolver catalog acquisition. The normal successful-path count is 15.
A single delayed-cost receipt has a seven-GET conservative allowance. Thus
**145 + 33 + 7 = at most 185 OpenRouter HTTP requests**, below the hard cap of
200. No request guard fired. Actual wire HTTP count is not claimed exact.
Receipt GETs are bounded from the interval between ended-without-cost events and
the first known-cost event, at most one per five-second accounting tick plus
three immediate/boundary/shutdown slots. The guard stops at an upper bound of
190, leaving room below 200 for concurrent work. This is a source-derived
conservative upper bound, not a claimed measured wire-request total.

The key was obtained only through `aigate-key openrouter`, retained in driver
memory, inherited by A or privately typed into B. No key-bearing command,
private paste buffer, or credential value was written to a created file. The
application's own credential files are the sole exception and are removed
unread with their throwaway homes after metadata/restart checks. No `.env` file
was read or printed.

## Partial PRD inspection

[Attach: partial PRD, not a final result](A-80x24/saved/design-a-local-first-1-partial-prd.md).
It is 3,885 words / 231 lines, with two milestones, seven acceptance checks and
14 tasks. Counts agree and there is no visible cut-off ending. It covers offline
add/list/complete/reopen/edit/search, backup export/import, validation, repair,
concurrency and release work. Its first lines prominently say partial and no
final verdict. A 4/4 structure check does not make the failed stage final.

Release Task 14 depends only on 13; Task 13 depends on 5/8/9. That release path
need not wait for concurrency/retry Tasks 6/7, merge safeguard 10, integrity 11 or
startup validation 12. Open questions retains unexplained F30; the review appendix
retains R1:A1–R1:A4 and other IDs. Run details contains session/contest UUIDs.
Verbatim source headings and content duplicate, with doubled bullet prefixes.
These continue the baseline's dependency/identifier/editorial limitations.
An improvement: historical dispositions are now explicitly labelled historical,
with final tasks governing the build; old claims are no longer presented as
current verified implementation.

## Reset and supplemental recovery

The coordinator reported a dev4 hard reset at about **07:33 UTC**. The last
flushed original A frame already says **Build spec · Failed**; its terminal
failure event and partial-file save completed at **07:32:49 UTC**. Thus the reset
did not cause the product finalization failure. No completed A0/B stage or build
needed repeating. The reset lost the live PTY/driver connections and gzip footers.
[Recovery receipt](gzip-reset-recovery.json) preserves all five original truncated
streams, repacks only complete flushed JSON frames, and invents no frames.

The unchanged binary hash was verified. CLI `--help` advertises `squad -r`;
that resumed the same saved A session at 120×36 with no environment key. Startup
said three members answered and the separate judge was rate-limited, selecting
Retry the check and offering Choose different models / Quit. After cooldown,
one Enter retry succeeded, using one additional judge request. Together the
resume and retry used **five additional free model requests**.

The restored menu said “Resumed: Step failed; your saved plan is kept,” selected
“Write PRD with Super, Ultra, Nano · free,” and preserved the partial file. Enter
opened a free rematch confirmation using the same 1,782-word material. It was
not dispatched: the original PRD consumed 31 requests, while only 15 remained
under the conservative all-HTTP bound. q returned to the saved result and Ctrl+C
exited zero. No second PRD attempt, roster change, paid continuation or cap
increase was used. This inspection demonstrates persisted failure recovery,
not successful PRD completion or a replay of the uninterrupted test.

The new post-reset build rule is recorded in [reset receipt](reset-receipt.json):
one shared Cargo lock, at most 16 jobs, nice priority. This job needed no further
Cargo command and reused its exact verified binary. Original failed-result frame
was flushed at 80×24; both-size failure/confirmation captures after resume are
explicitly supplemental, not fabricated pre-reset 120-column captures.

## Final checks

**145 model attempts; every requested concrete model ends in `:free`.** Every
attempt is settled at zero recorded cost, with spent/reserved/unknown all zero.
[Accounting](accounting.json), [stage metrics](stage-metrics.json), and the
[all-HTTP bound](request-bound.json) retain separate observed and inferred counts.
[Verification receipt](verification.json) and [hash manifest](manifest.json)
record the final checks. Credential-prefix scan: **zero matches**, including
logs, reports, PNGs, decompressed captures and original reset-truncated streams.
No capture contains the driver's key-redaction marker: masked-key proof was not
created by scrubbing a plaintext-key screen.

[Cleanup receipt](cleanup.json) records all throwaway homes/key files removed
unread, owned tmux/driver processes gone, and the dedicated build target and
retained test binary removed. No model service was changed by this job. Product
source and Cargo files are unchanged. No post-reset Cargo command was run.

The requested positive proof is **not established**: A0 and B pass, A fails.
The completed checks verify that observed failure, not a successful final PRD.

unverified
