# 🎛️ Tune

Compare prompt revisions on a frozen evaluation suite and keep the original unless a revision clears the improvement rule.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You have a prompt and a task to evaluate through repeated execution. | [Forge](forge.md): You want a finished deliverable rather than a prompt experiment. |

## ⌨️ Command and input

Address at least three proposers. Put the prompt before `--` and the task after it. An optional final `--` segment names an `@executor`, who is removed from the proposer set. `$TUNE_GENERATIONS` bounds mutation.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly
--
provide helpful concise answers
````

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
ProposeCases["Propose cases"]
FreezeSuite["Freeze suite"]
MutateAndScore["Mutate and score"]
HeldOut["Held out"]
FinalPrompt["Final prompt"]
ProposeCases --> FreezeSuite --> Split --> Baseline --> MutateAndScore --> HeldOut --> FinalPrompt
```

The judge freezes cases and rubric; the application privately splits training and held-out cases. Mutators see the champion and a failure digest, not hidden case text. One frozen executor runs prompt/case pairs. Application code applies promotion and final selection; accepted outputs are reused.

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

Original and final prompts, frozen suite and split, rubric, execution outputs, score sheets, generation history, promotion decisions, held-out comparison and incomplete candidates.

Accepted events and work stay in the session database. In the terminal UI, `/save tune.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export tune` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

Execution multiplies candidate prompts by cases, with scoring requests on top. More generations add mutations and training evaluations; held-out evaluation adds a final comparison. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

Failed mutations are skipped; incomplete candidates cannot win. Failed executor cases are handled consistently across a comparison, and insufficient usable cases fails the run. Exhausted judge stages preserve accepted evidence and disclose failure. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

Generated tests are a small proxy for your task. A held-out win does not establish production quality. The executor is fixed for comparison; account-quota switching requires explicit review. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/tune.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/tune_workflows.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
