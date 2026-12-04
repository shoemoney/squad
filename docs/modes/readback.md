# 📖 Readback

Have independent readers say what they would build, then resolve behavior-changing ambiguity with your choices.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You need to make intended behavior explicit before implementation. | [Trace](trace.md): You need to check claims against source evidence rather than choose a spec’s meaning. |

## ⌨️ Command and input

Address at least three members and paste the spec. A single-member shortcut selects that member’s latest eligible answer for the room to read. `$READBACK_ROUNDS` bounds rereading.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
@all $readback The service retains records. The operator deletes backups. The client retries requests.
````

For the fixture’s ambiguity pause, `/continue` keeps unanswered entries open. A supplied choice can instead authorize a rewrite.

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
IndependentReadings["Independent readings"]
DivergenceLedger["Divergence ledger"]
HumanChoices["Human choices"]
IndependentReadings --> DivergenceLedger --> HumanChoices --> Rewrite --> Reread --> Report
```

Only divergences that change observable behavior belong in the ledger. You choose listed readings or write your own. The rewrite must reconstruct the new spec from exactly the chosen passages; unresolved and unrelated text stays byte-identical. Fresh readers then test convergence.

## 🙋 Human pauses

> 🚧 The account-quota pause row is intended release behavior pending the quota lane, not verified current behavior. See the [shared product gate](README.md#-quota-and-session-controls).

Empty-composer Enter takes the displayed default. Typing an answer is an explicit choice; silence supplies none.

| ⏸️ Pause | 🎛️ Options | 👉 Preselected |
| --- | --- | --- |
| Cost confirmation, when required | Ordinary expert review: Enter/Esc/`n` cancels and `y` approves. Guided checked review can preselect Run; Enter approves that displayed plan. Neither action raises the daily cap. Read the [price controls](../pricing-and-limits.md#price-controls). | Cancel in ordinary review; the highlighted Run only in checked guided review. |
| Ambiguity ledger | Choose tokens such as `1b 2a`, use `/answer 1: your reading`, or `/continue` with unanswered entries open. `/stop` ends the run. | Continue with unanswered readings open. |
| Account free quota exhausted, when encountered | Wait and resume later, review a paid-switch quote, or quit while retaining the session. See the [shared quota controls](README.md#-quota-and-session-controls). | Wait and resume later; Enter exits with the session saved. |

`/stop` ends active work. Human review steps have no automatic timeout answer.

## 💾 Saved result and evidence

Final accepted spec, independent readings, ambiguity ledger, human choices, exact change log, unresolved entries, convergence and skipped work.

Accepted events and work stay in the session database. In the terminal UI, `/save readback.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export readback` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

Each pass collects independent interpretations and judge comparison. A chosen rewrite adds judging; unchanged or converged paths release work they do not need. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

Too few usable readings fails the run. Invalid ledger or rewrite output is rejected; exhausted rewriting preserves the last good spec. Missing readers and unresolved choices remain explicit. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

Readers can converge on the wrong intent. Overlapping passages cannot be independently rewritten in the same step, and unanswered ambiguity stays open. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/readback.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/readback_workflows.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
