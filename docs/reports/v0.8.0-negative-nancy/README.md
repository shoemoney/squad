# Negative Nancy (M1)

Grammar: `@all $negative_nancy <plan or path> [--rounds N] [--author nick] [-- focus]`.
N is 1–5, default 3. `@nick $negative_nancy` uses that member's latest reply;
`@nick $negative_nancy <plan>` names the author. A contest champion takes priority
when available in the source's provenance. Each half uses N attack rounds, separated
by one complete rewrite. The whole run takes `2*N*members + 1` ordinary calls, with
two reserved attempts per call. There is no judge call.

Attack allowance: 700 prose words / 2,048 visible tokens, at most six reasons;
each title is at most 64 UTF-8 bytes and its evidence at most 160 UTF-8 bytes.
Provider steps receive one bounded digest per reason; the report retains all occurrences. Revision allowance: 6,000
words / 8,192 visible tokens. Frozen inputs contain the plan, original question
when the source contest is available, focus, prior reasons and the current revision;
they do not contain room conversation history. A round sees only committed prior
rounds, so concurrent replies cannot change another member's reference IDs. The shared tournament router grants
the one completed-answer reminder and bounded rate-limit wait credit.

Prompts:

- `crates/squad-core/prompts/negative_nancy.attack.md`
- `crates/squad-core/prompts/negative_nancy.revision.md`

The menu worker can read `ContestState::NegativeNancy(state).finished` on Complete:

- `NancyFinished.saved_result_path: Option<String>`: the actual saved report, absent
  if publication failed. Saved inputs use `<stem>-nancy.md` beside the source;
  pasted inputs use the session's results directory.
- `NancyFinished.revised_plan: String`: the full rewritten plan.
- `NancyFinished.surviving_reasons: Vec<RankedReason>`: every surviving or new reason,
  with stable IDs, severity, distinct member counts, repeated-reason counts and
  member/round/evidence occurrences. Each occurrence includes `after_revision`,
  and its round number is 1–N within that half.

`NegativeNancyReport` additionally preserves author dispositions, all ranked reasons,
labelled off-task replies and plain-word forfeits. Reports mark an initial reason
fixed only when the author addressed it and it was not raised after revision. This
is an author claim followed by an attack pass, not independent verification.

The result captures come from Ratatui's real app render at 80x24 and 140x42, with
row wrapping checked through the registered composed transcript. Long reports use
the existing transcript scrolling and F7 details controls. See `result-80x24.txt`
and `result-140x42.txt`.

The offline demo recipe is `docs/demo/new/negative_nancy.tape`. It has not been
rendered to video. No paid or external model calls are used by this milestone's tests.

The compact saved-report line preserves UUID directory and file names verbatim,
including when the path wraps at 80 columns. Missing saved-plan paths are rejected
before reservation or provider work.

Verification uses the required default parallel test mode, with six build jobs:

```sh
CARGO_BUILD_JOBS=6 env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The focused final-source regressions pass: 13 core workflow tests and three TUI
rendering tests. The workspace totals are recorded in `gate-summary.txt`.

Naming follow-up: `$why_it_fails` runs the same mode as `$negative_nancy`, with
identical options and admission. Both spellings appear in `$` completion. Help,
palette descriptions and README tables use the owner's plain description beside
the nickname. Results use “Reasons this will fail” and “What the revision fixed”.

`negative_nancy::DESCRIPTION` is the shared exact listing text for the menu worker.
The alias is registered in the command vocabulary and palette; it does not add a
second contest kind or export scope. Help example tests compare registered verb
identity, so aliases must resolve to the documented mode and still parse normally.
