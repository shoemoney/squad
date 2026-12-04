# 🍑 Bass Ackwards PRD

Work backward from the finished result to a forward ordered PRD with acceptance tests, dependencies and review evidence.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You know the desired end state and need a buildable specification. | [Forge](forge.md): You want a document without the backward-planning and dependency checks. |

## ⌨️ Command and input

Address at least three members and describe the finished result. Optional current-state context follows `--`. `$PRD_HUMAN_REVIEW=1` enables the final human review; the default skips it.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts
````

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
DefineDone["Define done"]
FreezeDone["Freeze done"]
BackwardTrees["Backward trees"]
MustHaves["Must haves"]
ReviewEnabled["Review enabled"]
HumanReview["Human review"]
CheckAndSave["Check and save"]
DefineDone --> FreezeDone --> BackwardTrees --> Merge --> Review --> Revise --> MustHaves --> Finalize --> ReviewEnabled{Review enabled?}
ReviewEnabled -->|Yes| HumanReview --> CheckAndSave
ReviewEnabled -->|No| CheckAndSave
```

Members propose observable completion tests and backward trees. The application records support, permanent keys and dependency checks. Reviews use gaps, attack and readback lenses; accepted edits preserve unaddressed keyed text. Must-haves add work without silently rewriting existing content.

## 🙋 Human pauses

> 🚧 The account-quota pause row is intended release behavior pending the quota lane, not verified current behavior. See the [shared product gate](README.md#-quota-and-session-controls).

Empty-composer Enter takes the displayed default. Typing an answer is an explicit choice; silence supplies none.

| ⏸️ Pause | 🎛️ Options | 👉 Preselected |
| --- | --- | --- |
| Cost confirmation, when required | Ordinary expert review: Enter/Esc/`n` cancels and `y` approves. Guided checked review can preselect Run; Enter approves that displayed plan. Neither action raises the daily cap. Read the [price controls](../pricing-and-limits.md#price-controls). | Cancel in ordinary review; the highlighted Run only in checked guided review. |
| LAST LOOK, when final review is enabled | `/answer <note>` adds a note; `/continue` accepts the review and proceeds. `/stop` ends the run. | Accept this review and continue. |
| Account free quota exhausted, when encountered | Wait and resume later, review a paid-switch quote, or quit while retaining the session. See the [shared quota controls](README.md#-quota-and-session-controls). | Wait and resume later; Enter exits with the session saved. |

Human notes have an enforced combined limit of 500 words and ten notes. A note is an instruction; impossible application is retained as a conflict. No notes means no extra note-application request.

`/stop` ends active work. Human review steps have no automatic timeout answer.

## 💾 Saved result and evidence

A PRD with definition of done, milestones, phases, line items, dependencies, owner roles, risks, assumptions and validation checks. The report also retains reviews, decisions, human notes and provenance.

The mode also writes its PRD automatically under the session data directory’s `exports/`, using `<title-slug>-<contest-id>-prd.md`. Optional review pauses before that write. An unwritable destination is a save failure, not a missing provider result.

Accepted events and work stay in the session database. In the terminal UI, `/save bass_ackwards_prd.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export bass_ackwards_prd` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

Definition, trees, reviews and must-haves fan out. Judge grouping, merging and accepted revisions add requests. Empty review/addition stages can release unused work; human notes can add an application request. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

Too few usable definition lists or trees fails early. Merge exhaustion can assemble the accepted trees locally with a disclosure. Later revision exhaustion keeps the last good document and failure evidence. A file-write failure preserves the report for recovery. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

Completion tests with insufficient independent support are disclosed as assumptions, not shared agreement. Structural checks do not prove the PRD reaches the desired real-world result. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/bass_ackwards_prd.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/bass_ackwards_prd_workflows.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
