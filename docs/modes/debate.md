# 🥊 Debate

Put two members’ solutions into a bounded argument, with optional round scoring and a final verdict.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You need to expose the strongest objections between competing solutions. | [Tournament](tournament.md): You want a larger field to compete until one answer remains. |

## ⌨️ Command and input

Address exactly two members for a direct debate; append `@judge` for scoring and a verdict. With no selected saved solutions, the engine obtains opening answers. `@all $debate <question>` collects answers first and asks you to pick two.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
@member0 @member1 $debate Compare designs @judge
````

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
RoundScores["Round scores"]
ScoredRounds["Scored rounds"]
Opening --> Arguments --> RoundScores{Judge requested?}
RoundScores -->|Yes| ScoredRounds --> Verdict
RoundScores -->|No| Finish
```

Numbered rounds exchange both committed turns at the barrier. The final round includes closing arguments. Question-first Debate reuses the picked ordinary answers instead of generating another opening. `$ROUNDS` controls the numbered rounds. Round score totals are points, not rounds won.

## 🙋 Human pauses

> 🚧 The account-quota pause row is intended release behavior pending the quota lane, not verified current behavior. See the [shared product gate](README.md#-quota-and-session-controls).

Empty-composer Enter takes the displayed default. Typing an answer is an explicit choice; silence supplies none.

| ⏸️ Pause | 🎛️ Options | 👉 Preselected |
| --- | --- | --- |
| Cost confirmation, when required | Ordinary expert review: Enter/Esc/`n` cancels and `y` approves. Guided checked review can preselect Run; Enter approves that displayed plan. Neither action raises the daily cap. Read the [price controls](../pricing-and-limits.md#price-controls). | Cancel in ordinary review; the highlighted Run only in checked guided review. |
| Candidate selection, for question-first starts | Type two eligible `@members`, or `/stop`. | First two eligible members on empty-composer Enter. |
| Account free quota exhausted, when encountered | Wait and resume later, review a paid-switch quote, or quit while retaining the session. See the [shared quota controls](README.md#-quota-and-session-controls). | Wait and resume later; Enter exits with the session saved. |

`/stop` ends active work. Human review steps have no automatic timeout answer.

## 💾 Saved result and evidence

Topic, selected solutions or openings, turns, forfeits, round judgments and final verdict when requested.

Accepted events and work stay in the session database. In the terminal UI, `/save debate.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export debate` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

Both debaters generate turns in each round. Optional judging adds round assessments and a final verdict; collecting candidates is separate work. Longer debates carry more transcript into later requests. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

Exhausted member turns become explicit forfeits. An exhausted round judge leaves the round unscored; exhausted final judging produces a judge failure rather than an invented winner. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

An unjudged debate has no final judge verdict. Argument and scores do not establish factual correctness. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/rounds.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/m5_debate_audit.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
