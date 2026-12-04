# 🧊 Grill

⚠️ Status: the TUI example completes; a headless fixture send returned before its selected Grill run finished.

Cross-examine one member’s plan, then have that leader rebuild the full plan from the accepted questions and answers.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You already have a lead plan and want sustained questioning. | [Blow it up](blow_it_up.md): You need independent attack findings and challenge tallies. |

## ⌨️ Command and input

`@all $grill <question>` collects candidate plans and asks you to choose a leader. `@member0 $grill` uses that member’s eligible saved plan and the other room members as grillers. Without a new question, explicit extra member mentions choose grillers; multiple members plus a new question use candidate collection. `@judge` is rejected.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
@all $grill Build a database service
````

For the fixture’s leader pick, submit `@member0`.

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
PickLeader["Pick leader"]
LeaderAnswers["Leader answers"]
FinalPlan["Final plan"]
Collect --> PickLeader --> Questions --> LeaderAnswers --> Rebuild --> More{More rounds?}
More -->|Yes| Questions
More -->|No| FinalPlan
```

Grillers take turns through assigned angles and can return PASS. The leader answers the current turn, then rebuilds after the round. The order rotates across rounds. `$GRILL_ROUNDS` bounds the run. Only a round of voluntary passes earns the survival outcome; failures do not count as passes.

## 🙋 Human pauses

> 🚧 The account-quota pause row is intended release behavior pending the quota lane, not verified current behavior. See the [shared product gate](README.md#-quota-and-session-controls).

Empty-composer Enter takes the displayed default. Typing an answer is an explicit choice; silence supplies none.

| ⏸️ Pause | 🎛️ Options | 👉 Preselected |
| --- | --- | --- |
| Cost confirmation, when required | Ordinary expert review: Enter/Esc/`n` cancels and `y` approves. Guided checked review can preselect Run; Enter approves that displayed plan. Neither action raises the daily cap. Read the [price controls](../pricing-and-limits.md#price-controls). | Cancel in ordinary review; the highlighted Run only in checked guided review. |
| Leader selection, for question-first starts | Type one eligible `@member`, or `/stop`. | First eligible member on empty-composer Enter. |
| Account free quota exhausted, when encountered | Wait and resume later, review a paid-switch quote, or quit while retaining the session. See the [shared quota controls](README.md#-quota-and-session-controls). | Wait and resume later; Enter exits with the session saved. |

`/stop` ends active work. Human review steps have no automatic timeout answer.

## 💾 Saved result and evidence

Last accepted complete plan and a question-and-answer appendix with proposed plan changes and missing answers.

Accepted events and work stay in the session database. In the terminal UI, `/save grill.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export grill` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

Candidate collection adds ordinary replies. Each question turn can require a leader answer, followed by an end-of-round rebuild. Passes skip unnecessary work; no judge is used. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

A failed griller is skipped without a voluntary PASS. Leader exhaustion during answering or rebuilding fails the run and preserves the last accepted plan. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

In the seven-seat offline fixture, a headless send printed completion while Grill was still active. Check the retained contest state or resume in the TUI instead of treating that message as a terminal result. The leader can misunderstand an objection. A survived label means the grillers passed, not that the plan was tested. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/grill.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/grill_workflows.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
