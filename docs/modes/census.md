# 📋 Census

Hunt for omissions through different lenses, rate them against the plan, and show what remains uncertain.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You want missing obligations and a chance to revise between passes. | [Crosscheck](crosscheck.md): You need an explicit grid of cases and interactions checked for coverage. |

## ⌨️ Command and input

Address at least three members and paste a plan. A single-member shortcut can select that member’s latest eligible plan and use the room roster. `$CENSUS_PASSES` bounds the passes.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
@all $census Build a database service
````

At the fixture’s between-pass pause, submit `/continue`.

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
HumanPlan["Human plan"]
Hunt --> Merge --> Rate --> Finalize --> Report --> More{Passes remain?}
More -->|Yes| HumanPlan --> Hunt
More -->|No| Complete
```

Independent hunters see their assigned lens and current plan. The judge merges their findings, members rate the anonymous ledger, and the judge finalizes using application-computed dispositions. Missing ratings stay missing. The report separates independent discoveries from later additions.

## 🙋 Human pauses

> 🚧 The account-quota pause row is intended release behavior pending the quota lane, not verified current behavior. See the [shared product gate](README.md#-quota-and-session-controls).

Empty-composer Enter takes the displayed default. Typing an answer is an explicit choice; silence supplies none.

| ⏸️ Pause | 🎛️ Options | 👉 Preselected |
| --- | --- | --- |
| Cost confirmation, when required | Ordinary expert review: Enter/Esc/`n` cancels and `y` approves. Guided checked review can preselect Run; Enter approves that displayed plan. Neither action raises the daily cap. Read the [price controls](../pricing-and-limits.md#price-controls). | Cancel in ordinary review; the highlighted Run only in checked guided review. |
| Between passes | `/continue` keeps the plan; `/continue "Updated plan"` replaces it. An eligible quoted plan can also be used. `/stop` ends the run. | Keep the current plan. |
| Account free quota exhausted, when encountered | Wait and resume later, review a paid-switch quote, or quit while retaining the session. See the [shared quota controls](README.md#-quota-and-session-controls). | Wait and resume later; Enter exits with the session saved. |

`/stop` ends active work. Human review steps have no automatic timeout answer.

## 💾 Saved result and evidence

Gap ledger, consequences, confirmed/covered/trivial/unresolved dispositions, coverage citations, additions, missing work and discovery estimates across plan versions.

Accepted events and work stay in the session database. In the terminal UI, `/save census.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export census` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

Each admitted pass fans out hunting and rating requests and uses judge requests for merge and finalization. A revised plan is priced before the next pass starts. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

Failed hunters or raters are recorded as missing. No usable hunt fails the pass. Exhausted merge or finalization judging fails the run while retaining accepted work. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

The unseen-gap estimate is a heuristic over recorded independent findings. An empty hunt or quiet discovery curve does not prove completeness. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/census.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/census_workflows.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
