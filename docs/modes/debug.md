# 🐛 Debug

Narrow a differential using tests you run and outcomes you report. Only recorded human outcomes eliminate hypotheses.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You can perform a proposed inspection and return an observation. | [Probe](probe.md): You need a diagnostic tree without an interactive outcome loop. |

## ⌨️ Command and input

Address at least three members and describe the failure. Optional inspection limits follow `--`. `$DEBUG_ROUNDS` bounds the loop.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
@all $debug DNS resolution fails
````

For the fixture, answer the displayed test with `/answer O1 resolver returned no address`; repeat only if another test is requested.

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
ProposeTests["Propose tests"]
SelectSafeTest["Select safe test"]
HumanOutcome["Human outcome"]
Hypotheses --> Merge --> ProposeTests --> SelectSafeTest --> HumanOutcome --> Eliminate --> More{Continue loop?}
More -->|Yes| ProposeTests
More -->|No| Report
```

The judge chooses a supplied safe discriminating test, never executes it. Application code compares your outcome with committed predictions. Unknown or other outcomes eliminate nothing. A patch can be suggested only when one live hypothesis remains with a consistent recorded result.

## 🙋 Human pauses

> 🚧 The account-quota pause row is intended release behavior pending the quota lane, not verified current behavior. See the [shared product gate](README.md#-quota-and-session-controls).

Empty-composer Enter takes the displayed default. Typing an answer is an explicit choice; silence supplies none.

| ⏸️ Pause | 🎛️ Options | 👉 Preselected |
| --- | --- | --- |
| Cost confirmation, when required | Ordinary expert review: Enter/Esc/`n` cancels and `y` approves. Guided checked review can preselect Run; Enter approves that displayed plan. Neither action raises the daily cap. Read the [price controls](../pricing-and-limits.md#price-controls). | Cancel in ordinary review; the highlighted Run only in checked guided review. |
| Selected test | `/answer O1 <what you saw>` uses a listed outcome; `/answer other <observation>` records an unexpected result; `/answer unknown` or `/continue` records unknown. `/stop` ends the run. | Continue with an unknown test result. |
| Account free quota exhausted, when encountered | Wait and resume later, review a paid-switch quote, or quit while retaining the session. See the [shared quota controls](README.md#-quota-and-session-controls). | Wait and resume later; Enter exits with the session saved. |

`/stop` ends active work. Human review steps have no automatic timeout answer.

## 💾 Saved result and evidence

Live and eliminated hypotheses, anchored/unanchored quotes, proposed and selected tests, predictions, human observations, elimination history and an advisory report.

Accepted events and work stay in the session database. In the terminal UI, `/save debug.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export debug` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

Initial diagnosis fans out. Each loop adds member test proposals and judge selection, with a final report. Human waiting makes no model request and has no automatic answer. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

Too few usable hypothesis tables fails the run. Failed proposals are skipped. If no safe discriminating test exists, the report explains that limit. Exhausted judging retains accepted diagnostic evidence. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

Squad executes no test, restart or patch. Isolated is not confirmed. Unanchored quotes cannot count as evidence. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/debugging.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/debugging_workflows.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
