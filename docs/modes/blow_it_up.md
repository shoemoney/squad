# 💣 Blow it up

Attack a supplied plan, challenge the attacks, and retain ranked surviving findings with uncertainty.

[🧭 All modes](README.md) · [💰 Cost figures](../costs.md)

## 🎯 Choose this mode

| ✅ Use it when | 🔀 Choose another mode when |
| --- | --- |
| You want concrete failure paths grounded in the target text. | [Negative Nancy](negative_nancy.md): You want failure-only critique followed by a whole-plan revision and another attack. |

## ⌨️ Command and input

Address at least three members. Supply the target before `--` and optional scope after it. Fence text containing command-like content. A single-member shortcut selects that member’s eligible latest answer and uses the roster.

Launch the isolated [offline fixture](../offline-fixture.md) from the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

Paste this into the room composer:

````text
@all $blow_it_up ```All requests are accepted without authentication.``` -- access abuse
````

This example uses synthetic responses and accounting, with no real provider call. Multiline examples need actual newlines; when pasting through tmux, preserve them with `paste-buffer -p -r`.

## 🔄 Steps

```mermaid
flowchart TD
IndependentAttacks["Independent attacks"]
BlindChallenges["Blind challenges"]
RankedFindings["Ranked findings"]
IndependentAttacks --> BlindChallenges --> Tally --> Ruling --> RankedFindings
```

Attackers supply ordinary and diversity findings with verbatim target quotes. Challenges classify vectors and can add findings. Application tallies determine killed, contested, standing and unchallenged vectors. The judge cannot reinstate killed vectors; ranking uses severity and likelihood with finder support as a tie break.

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

Surviving findings, exploit paths, mitigations when ruled, residual risk, killed vectors and defeating quotes, additions, missing work and provenance.

Accepted events and work stay in the session database. In the terminal UI, `/save blow_it_up.md` writes a shareable Markdown result at that path relative to the current working directory. It includes the result, supporting evidence and run details; partial output is labelled. `/save` without a path chooses a numbered filename. `/export blow_it_up` exports the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`: Enter writes the file, Esc cancels. This is distinct from saving the concise result.

Session rename/delete controls affect the session record. Exports saved elsewhere stay at their chosen paths; see [session management](../session-management.md).

## 💸 Cost and request shape

Attacking and challenging fan out, then a judge rules. Repairs and fallback judging add requests. Accepted partial attacks can remain useful even when quorum fails. The preflight distinguishes estimated spend from reserved money for bounded work and retries. Model prices, input size, output limits and failures affect actual spend. See [costs](../costs.md) for figures.

## 🛟 Failure and recovery

Invalid attacks get a repair opportunity. Insufficient attacks fails with accepted evidence retained. If the original judge exhausts, eligible fallback judging may be attempted; if judging remains unavailable, surviving vectors are explicitly unruled rather than silently cleared. Retries and schema repairs are bounded. Eligible replacement models can be tried before a stage is finally exhausted; Successful sibling work is retained. Consult the saved state and failure explanation before retrying; a partial report is not a completed result. The [account-quota pause](README.md#-quota-and-session-controls) is a separate recovery path.

## 🚧 Limits and known gaps

No exploit is executed. A vote is not reproduction evidence; unchallenged and unruled findings need investigation. For future work, see the root [roadmap](../../ROADMAP.md).

<details>
<summary>🔎 Implementation and regression references</summary>

- 🧩 [Orchestrator](../../crates/squad-core/src/orchestrator/blow_it_up.rs) and [prompt contracts](../../crates/squad-core/prompts/).
- ⌨️ [Command parser](../../crates/squad-protocol/src/parser/parser.rs) and [grammar regression cases](../../crates/squad-protocol/src/parser/examples.json).
- 🧪 [Mode workflows](../../crates/squad-core/tests/blow_it_up_workflows.rs), [offline fixture](../../crates/squad-cli/tests/offline_fixture.rs) and [saved artifact checks](../../crates/squad-cli/tests/save_artifacts.rs).

</details>
