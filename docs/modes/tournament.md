# 🏆 Tournament

Compete on the same brief through blind elimination and keep a champion’s final answer. Survivors revise their entries using their own private feedback.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You want competing complete answers and a clear final selection. | [Forge](forge.md): You want to combine the strongest parts of several drafts. |

## ⌨️ Command and input

On the Tournament release candidate, bare `$tournament <brief>` selects the first four available members. A tournament requires at least two distinct entrants and a nonempty brief. Use `@all` for everyone or name entrants with `@mentions`. Participants judge by default, with an honorary judge only when needed. Add `@judge` to select single-judge scoring.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
@all $tournament Propose a service
````

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
BlindRanking["Blind ranking"]
Entries --> BlindRanking --> Eliminate --> More{More entrants?}
More -->|Yes| Entries
More -->|No| Champion
```

The lowest ranked entrant leaves after each accepted round. A survivor receives its own rank, score and critique, not competitors’ entries or results. Peer voting keeps eliminated entrants in the jury and excludes each voter’s own entry. The application tallies peer scores; insufficient ballots use a labelled judge fallback.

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

Final placements, champion answer, round rankings, critiques, forfeits and peer-vote evidence when used.

Accepted events and work stay in the session database. In the terminal UI, `/save tournament.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export tournament` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

Each surviving entrant writes again each round. Judging adds a request per round; peer voting adds separate ballots and can require a fallback judge. Replays and repairs add work. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

A failed entry is recorded as a forfeit and ranks behind usable answers. Exhausted judging can replay the round; exhaustion after replay fails the contest and retains the evidence. Peer ties and fallback rules are recorded. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

Blind labels reduce explicit attribution; they do not prove that writing style conceals identity. A champion is a selected answer, not external validation. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/tournament.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/tournament_workflows.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
