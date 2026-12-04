# 📊 Survey

Turn parallel answers into a claim map with agreement, disagreement, minority insights and reconsidered votes.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You want to see where a group agrees and why it disagrees. | [Debate](debate.md): You want two selected solutions to argue directly. |

## ⌨️ Command and input

Address one or more members and supply a question. With no question text, `$survey` reuses the latest eligible parallel-answer batch for one question.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
@all $survey Why test software?
````

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
ExtractClaims["Extract claims"]
SelectDisputes["Select disputes"]
ClaimMap["Claim map"]
Answers --> ExtractClaims --> Vote --> SelectDisputes --> Revote --> ClaimMap
```

Members vote on anonymous claims without whole answers or origins. Selected claims return with anonymous reasons, without vote counts, for reconsideration. Application code computes tallies, switches and bands. A missing revote retains the earlier vote and is marked as not revoted.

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

Question, source answers, extracted claims, ballots, selected claims, vote changes, consensus and dissent bands, limitations and participation completeness.

Accepted events and work stay in the session database. In the terminal UI, `/save survey.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export survey` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

A new question first collects replies; reuse avoids that collection. Claim extraction and reporting use the judge, with member voting and selected-claim revoting between them. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

Failed members remain missing, never UNSURE by default. No usable answers or exhausted extraction/report judging fails the run. Accepted votes and partial evidence remain available. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

Consensus is a vote pattern, not proof. Members can share training data and blind spots; confidence is not a vote weight. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/survey.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/survey_workflows.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
