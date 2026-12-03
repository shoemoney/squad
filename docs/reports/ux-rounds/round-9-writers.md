# Round 9 — saved result writers

The body now contains the outcome, reasoning, rejected choices, supporting evidence and next actions. Saved results open with a short outcome summary; technical provenance is one final plain Markdown **Run details** section. Complete exports retain their audit records under the same heading.

The baseline was captured at `0ca28531` using the local offline provider. The fixtures and guard cover every mode with healthy participation and with one member returning HTTP 503. Debate loses member1; the other modes lose member5. No external provider was called. Nancy’s before excerpt is the shared composer’s pre-change footer; the other before excerpts are captured saved files.

The guard runs both against newly generated offline output and against 38 recorded exports in [the core fixture directory](../../../crates/squad-core/tests/fixtures/results/README.md). It checks title/summary, opaque identities, reason codes, HTML, table display width and the final details boundary. Saved details have a 32-line limit in the recorded-fixture test.

## Before / after by mode

### Survey

Before:

```markdown
# Survey: Why test software?

## Result

6 members on the survey roster. COMPLETE · all required survey participation accepted. Claim map: 1 consensus · 0 contested · 1 lone insight · 0 lone dissents. Strongest consensus: “Testing catches regressions.”
```

After:

```markdown
# Survey: Why test software?

6 members on the survey roster. COMPLETE · all required survey
participation accepted. Claim map: 1 consensus · 0 contested · 1 lone
insight · 0 lone dissents.

```

### Debate

Before:

```markdown
# Debate: Compare designs @judge

## Result

member0 won the debate, ruled by fixture/judge. Reason: Tie breaker.
```

After:

```markdown
# Debate: Compare designs @judge

member0 won the debate, ruled by fixture/judge. Reason: Tie breaker.
Read the result and its supporting evidence below.

## Full result
```

### Tournament

Before:

```markdown
# Tournament: Propose a service

## Result

member3 won the tournament after 5 elimination rounds (5 accepted rankings, including replays). Champion's final answer: SOURCE_fixture/member3
```

After:

```markdown
# Tournament: Propose a service

member2 won the tournament after 5 elimination rounds (5 accepted
rankings, including replays). Champion's final answer:
SOURCE_fixture/member2

```

### Grill

Before:

```markdown
<details>
<summary>Evidence and provenance</summary>
```

After:

```markdown
## Supporting evidence

### @member1 · question 1

How does mechanism 0 work?
```

### Census

Before:

```markdown
CENSUS · pass 2 · plan version 1. Found 1; estimated 0.0 to 0.0 still unfound.
```

After:

```markdown
CENSUS · pass 2 · plan version 1. Found 1 gap; estimated 0.0 to 0.0 gaps
```

### Crosscheck

Before:

```markdown
# Crosscheck: Maintain service.

## Result

153 gaps ruled on the grid; the audit was clean.
```

After:

```markdown
# Crosscheck: Maintain service.

153 gaps ruled on the grid; the audit was clean.
Read the result and its supporting evidence below.

## Full result
```

### Probe

Before:

```markdown
Remaining possibilities: 132f46ad, 53c649b4, b45304d0

Reopen diagnostic brief; predictions cannot distinguish explanations

```

After:

```markdown
Remaining possibilities: Loose connector, An unstable sensor, Dry bearing

Reopen diagnostic brief; predictions cannot distinguish explanations

```

### Forge

Before:

```markdown
| Author | Mean score | First places | Flaw voters |
|---|---:|---:|---:|
| @member1 | 0.700000 | 2 | 0 |
```

After:

```markdown
| Author   | Mean points | First places | Flaw voters |
| -------- | ----------: | -----------: | ----------: |
| @member4 | 0.70        | 3            | 0           |
```

### Forecast

Before:

```markdown
# Forecast: Will the project launch by 2027-12-31?

## Result

Will the project launch by 2027-12-31? Pooled probability: 55.0%. Spread of the room: 55.0%–55.0%; individual range: 55%–55%.
```

After:

```markdown
# Forecast: Will the project launch by 2027-12-31?

Will the project launch by 2027-12-31? Pooled probability: 55.0%. Spread
of the room: 55.0%–55.0%; individual range: 55%–55%.

## Full result
```

### Decide

Before:

```markdown
Winner: Build (o1). robust · margin 3.0000 · 6 members rank the leader first
```

After:

```markdown
Winner: Build. robust · margin 3.00 points · 6 members rank the leader
first
```

### Negotiate

Before:

```markdown
  - their modelled limit: 100
```

After:

```markdown
  - their modelled limit: $100.00
```

### Blow it up

Before:

```markdown
### high / likely · Unauthenticated arbitrary requests · score 9
```

After:

```markdown
### high / likely · Unauthenticated arbitrary requests · risk score 9 points
```

### Negative Nancy

Before:

```markdown
## Appendix: evidence and provenance

<details>
<summary>Evidence and provenance</summary>
```

After:

```markdown
## Run details

### How this was produced

```

### Rank

Before:

```markdown
1. Repair data loss (score 1.940600671; 6–0)
   clear gap (92.2% implied win chance)
```

After:

```markdown
1. Repair data loss (score 0.00 points; 3 wins, 3 losses)
   close gap (50.0% implied win chance)
```

### Readback

Before:

```markdown
# Readback: The service retains records. The operator deletes backups. The client retries requests.

## Result

Complete with 3 open items. 3 open questions to settle before building from this spec.
```

After:

```markdown
# Readback: The service retains records. The operator deletes backups. The client retries requests.

Complete with 3 open items. 3 open questions to settle before building
from this spec.

## Full result
```

### Debug

Before:

```markdown
| ID | Cause | Status | Consistent results | Failed prediction |
| --- | --- | --- | --- | --- |
| H1 | DNS failure | live | 1 |  |
| H2 | Server unavailable | eliminated | 0 | round 1 predicted O2, observed O1 |
```

After:

```markdown
- **ID:** Hypothesis 1
- **Cause:** DNS failure
- **Status:** live
- **Consistent results:** 1
- **Failed prediction:**
```

### Trace

Before:

```markdown
Trace complete: 1 claim checked against the source packet. Records are retained for thirty days. [C1]
```

After:

```markdown
retained for thirty days. [Claim 1]
```

### Tune

Before:

```markdown
# Tune: PROMPT answer clearly

## Result

Tuned: 0.50 to 1.00 on held-out cases.
```

After:

```markdown
# Tune: PROMPT answer clearly

Tuned: 0.50 to 1.00 on held-out cases.
Read the result and its supporting evidence below.

## Full result
```

### Bass ackwards PRD

Before:

```markdown
- D1 — Public page is reachable (verified by: HTTP request; support: 6)
```

After:

```markdown
- Done item 1 — Public page is reachable (verified by: HTTP request; support: 6 members)
```

## Degraded participation

Every failed-member fixture opens with the member’s name, a plain description of the failure, and its effect. For example, Tournament now opens:

```markdown
member5 could not complete a reply; that reply did not contribute to the
result. member0 won the tournament after 5 elimination rounds (5
accepted rankings, including replays). Champion's final answer:
SOURCE_fixture/member5
```

The exporter records failure facts for mode-specific writers as well as transcript writers. The save composer deduplicates them, removes repeated skipped-step notices, and retains counts and the accepted result. Rate limits and unusable replies have separate plain-language descriptions.

Complete source plans and copyable code survive export/save round trips. Provider rejections retain the provider’s name and concise reason without a diagnostic dump; missing survey votes remain explicit. The large-result fixture still enforces its 32 KB threshold, complete 5,000-word plans, selected-artifact requests and privacy checks. A recorded malformed-export seed guards the Forge section boundary.

## Validation

The offline live writer sweep passed for all 19 healthy and 19 failed-member runs. The exact full workspace gate passed with exit code **0** on `4a17868929288980f8bb6e58b512b6f2c587181e`, after merging integration through `a2440ddadd09730029e3b8ddd881074ebb2904ce`.

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The gate used eight build jobs, eight test threads and the dedicated `r9-writers` target directory. Formatting, clippy with warnings denied, every workspace test and documentation tests passed. See the [validation receipt](round-9-writers-gate.json) and [compressed full log](round-9-writers-gate.log.gz). Snapshots were accepted only after reading their diffs. No external provider calls were made.
