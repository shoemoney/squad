# 🔮 Forecast

Pool independent forecasts for a dated yes/no event, then expose disagreement and observable signposts.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You have an event with a deadline and a resolution source. | [Decide](decide.md): You need to choose an action rather than estimate an event. |

## ⌨️ Command and input

Address at least three members and ask a dated yes/no question. Optional background follows `--`. The judge is automatic.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
@all $forecast Will the project launch by 2027-12-31?
````

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
FreezeEvent["Freeze event"]
FirstForecasts["First forecasts"]
AnonymousReasons["Anonymous reasons"]
FreezeEvent --> FirstForecasts --> AnonymousReasons --> Revisions --> Aggregate --> Cruxes
```

The judge freezes resolution criteria before estimates. Members revise after seeing anonymous peer reasons with peer probabilities withheld. Application code aggregates accepted final probabilities in log-odds space; the judge explains cruxes and cannot change the headline probability.

## 🙋 Human pauses

> 🚧 The account-quota pause row is intended release behavior pending the quota lane, not verified current behavior. See the [shared product gate](README.md#-quota-and-session-controls).

Empty-composer Enter takes the displayed default. Typing an answer is an explicit choice; silence supplies none.

| ⏸️ Pause | 🎛️ Options | 👉 Preselected |
| --- | --- | --- |
| Cost confirmation, when required | Ordinary expert review: Enter/Esc/`n` cancels and `y` approves. Guided checked review can preselect Run; Enter approves that displayed plan. Neither action raises the daily cap. Read the [price controls](../pricing-and-limits.md#price-controls). | Cancel in ordinary review; the highlighted Run only in checked guided review. |
| Mode workflow | No mode-specific human answer is required. | Runs automatically after admission. |
| Account free quota exhausted, when encountered | Wait and resume later, review a paid-switch quote, or quit while retaining the session. See the [shared quota controls](README.md#-quota-and-session-controls). | Wait and resume later; Enter exits with the session saved. |

`/stop` ends active work. Human review steps have no automatic timeout answer.

## 💾 Saved result and evidence

Frozen event and resolution rules, first and final forecasts, revisions and citations, pooled probability, room spread, cruxes, assumptions and signposts.

Accepted events and work stay in the session database. In the terminal UI, `/save forecast.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export forecast` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

Framing and crux analysis use the judge. Members estimate independently and can revise once. Longer background and peer reasons increase input; failed work and repairs affect spend. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

An unresolvable question stops before member forecasts. Too few accepted forecasts fails aggregation. A missing revision carries the first estimate forward with a not-revised marker; it is not evidence that the member chose to keep its forecast. Judge exhaustion retains accepted evidence and marks failure. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

The spread describes this room, not a statistical confidence interval. No browsing, event resolution or calibration guarantee is supplied by the mode. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/forecast.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/forecast_workflows.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
