# 💁 Negative Nancy

Collect reasons a plan will fail, rewrite the whole plan against them, then attack the revision.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You want a sustained failure-only review and a concrete revised plan. | [Blow it up](blow_it_up.md): You need quote-anchored attack/challenge filtering and a ruling. |

## ⌨️ Command and input

Address at least three members and supply a plan. `--rounds` controls attack rounds on each side of the revision; `--author` can select the revision author. Optional scope follows `--`. `$why_it_fails` is an alias.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
@all $negative_nancy --rounds 3 All requests are accepted without authentication.
````

The alias and round/author options apply to this mode, not the shared `$ROUNDS` debate variable.

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
AttackRounds["Attack rounds"]
CollectReasons["Collect reasons"]
WholePlanRevision["Whole plan revision"]
AttackRevision["Attack revision"]
AttackRounds --> CollectReasons --> WholePlanRevision --> AttackRevision --> Report
```

Members add new reasons or sharpen earlier ones. The revision author must disposition every supplied reason and return a complete plan. Later rounds can identify new failures or show that reasons survived. Repetition is tracked without inflating distinct member support.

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

Original and revised plans, author dispositions, reason severity and occurrences, survived/new/fixed classifications, off-task content and failed replies.

Accepted events and work stay in the session database. In the terminal UI, `/save negative_nancy.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export negative_nancy` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

The round setting applies before and after revision, so increasing it adds both waves of critique. A whole-plan revision adds a larger request; author fallback and reminders can add work. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

Failed members are shown as failed replies while siblings continue. An exhausted revision author can fail over; if no author produces a usable revision, the run stops honestly and keeps the critiques. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

An author’s addressed disposition does not prove a repair works. Failure-only critique omits balanced evaluation; it can still miss a real flaw. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/negative_nancy.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/negative_nancy_workflows.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
