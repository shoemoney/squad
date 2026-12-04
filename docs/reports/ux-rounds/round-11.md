# Squad — independent terminal UX review, round 11

Reviewed 2026-12-03 on wick. **Overall: 9.2/10** across the assessed areas. One material plain-mode limitation and four smaller consistency/polish findings remain. No S1 finding was established.

## Candidate and method

- Starting/reviewed commit: `3d8b4ab8b98ab48f4da1af97d73ec608bf083a9a`. No application changes were made for this review.
- Single completed release build: `CARGO_TARGET_DIR="$HOME/squad-targets/round-11" cargo build --release --locked -p squad-cli --features review-state --bin squad --example mock_openrouter -j 10`.
- Squad binary SHA-256: `60abd7032cf66d2315ed57b62928f2a9a6fb54e3bce50a1a8c807e15f0fe5763`. The archived copy is `/Users/shoemoney/squad-review-round-11/squad`; the same bytes were used throughout. `review-state` supplies structural navigation telemetry; screen appearance and saved documents supply the findings.
- Fixture executable SHA-256: `0fa647d52aadeec23c5aa0736ec87180ad92885bae6d5e9120e860bbfbb887b3`. Providers were synthetic loopback fixtures. Every run used clean child configuration, `--env-file /dev/null` (or an owned synthetic setup settings file), disposable data, and an explicit `SQUAD_DATA_DIR`. No real provider calls, account keys or real `.env` files were used.
- Real Terminal.app 2.15 windows, Menlo-Regular 12, macOS 27.2.1, 1920×1080 display, scale 1. Native window PNGs were captured with `screencapture -l`; no rasterised PTY image is presented as a screenshot. Raw casts/text are supplementary navigation records, not the basis for visual judgment.
- Sizes: 80×24, 120×36 and 60×15. Themes: dark, light, Dracula and `NO_COLOR=1`. Full all-mode runs used dark at both working sizes; the other themes exercised the shared guided/start/result/reader surfaces. Tiny windows expose the supported resize warning, rather than the full app.
- Window geometry changed during some early captures. Those runs/frames are retained, not counted as proof at the requested size. Mode journeys were repeated with geometry checks at each capture, and failed key-matrix launches were replaced. A shadow-margin change can enlarge a native PNG without changing its cell geometry.
- All 74 help-index entries were opened and their paged content visually read. All 19 modes reached a saved result and reader at both working sizes. Readback deliberately used the labelled continuation that leaves readings open; Debug used the labelled unknown-observation continuation. These are saved outcomes, not claims that the underlying questions were resolved.
- Six complete saved documents were read end to end: the five 80×24 chaos-chain files (tournament, attack, patch, Nancy, PRD) and the headless `headless-prd.md`. Fixture answer relevance/quality was not treated as a product defect.

The full archive is **`/Users/shoemoney/squad-review-round-11`**. The selected evidence lives in `round-11-evidence/`; uncopied capture links point into that full local archive. [Capture index](round-11-evidence/capture-index.csv) and [manifest](round-11-evidence/manifest.json) retain paths, dimensions, themes, hashes and structural capture context. The original seven native-launch failures and their replacements remain in [run coverage](round-11-evidence/run-coverage.json); they are tooling limits, not seven product defects.

## Scores

Scores apply to the observed coverage below. Unreached combinations and assistive-technology behavior are not inferred from them.

| Area | /10 | Justification |
|---|---:|---|
| First-run clarity | 10 | Key entry, free/paid distinction, roster selection and missing-key recovery make the next action explicit; nothing material left in the observed first run. |
| In-app help | 9 | Context help preserves the originating screen and every index topic is readable; unused repair headings remain (F5). |
| No dead ends | 10 | Completed journeys, reader exits, cancel paths and resumed sessions all offered a way forward or back; nothing material left in those paths. |
| Failure recovery | 10 | Rejected keys, empty/unavailable rosters, budget refusal, malformed replies and save errors expose useful repairs and retain work; nothing material left in the completed recovery paths. |
| Visual polish against references | 9 | Strong selection, restrained borders and readable light/mono states compare well; the wrong completed-mode breadcrumb weakens orientation (F3). |
| Keyboard consistency | 9 | Local hints generally match behavior, but Enter advances follow-up approval and cancels normal preflight (F2). |
| Readability of results and saved files | 9 | Readers lead with the result and preserve open risks; saved files still carry terminal navigation and empty sections (F4). |
| Speed for a repeat user | 9 | Direct mode commands and compact result actions are quick, but a learned Enter sequence can cancel the initial cost preview (F2). |
| Accessibility and plain mode | 8 | Light and NO_COLOR selection remain visible; plain mode cannot perform the interactive menu/reader journey (F1). |
| **Arithmetic mean** | **9.2** | **(10 + 9 + 10 + 10 + 9 + 9 + 9 + 9 + 8) / 9 = 9.222…, rounded to one decimal.** |

## Ranked findings

### F1 — S2 — Plain mode has no interactive journey

**Screen:** bare `squad --plain` entry point.

**Fresh reproduction:** make a fresh temporary data directory and run the archived binary with `--env-file /dev/null --data-dir <fresh> --plain` in a terminal. No provider is required for this observation.

**Observed:** “Plain mode has no interactive menus yet,” followed by separate `send`, `run plan`, `modes` and help commands. There is no labelled linear start menu or retained-result reader. The separate headless plan command does successfully save a PRD.

**Expected:** a user choosing plain presentation can follow the same interactive decisions and read their result linearly. The available headless commands are useful alternatives, but do not provide that interactive journey.

**Evidence:** [capture](round-11-evidence/file-views/plain.png) · [exact stdout](round-11-evidence/extra/headless/plain.stdout) · [successful headless PRD](round-11-evidence/extra/headless/private/results/headless-prd.md). The PNG displays the saved CLI output in a real Terminal window; shell/viewer decoration is not Squad styling.

### F2 — S3 — Enter has opposite defaults on two cost-approval surfaces

**Screen:** ordinary preflight confirmation versus guided follow-up approval.

**Fresh reproduction:** use the offline launcher below with scenario `happy` and `--cost-threshold 0.000001`. At the start choose `c`, submit `@all $tournament Design a reliable bounded queue`, wait for Preflight, then press Enter. For comparison, repeat without the threshold override, complete the tournament and press Enter on Blow it up to see the follow-up approval.

**Observed:** normal preflight selects Cancel and explicitly says “Enter/Esc cancel; Y approves.” Enter cancels and restores the request. The follow-up approval preselects Run and says “Enter starts paid work.” Both labels accurately describe their actions; the inconsistency is with the product's Enter-always-forward standard and with the learned guided sequence.

**Expected:** the Enter-forward contract has one consistent meaning across approval screens, or the product standard explicitly admits this exception. No undisclosed charge or loss of the draft was observed.

**Evidence:** [preflight](round-11-evidence/extra/cancel-cost/004-cost-choice.png) · [after Enter](round-11-evidence/extra/cancel-cost/006-after-cancel.png) · [follow-up approval](round-11-evidence/decisions/admission/006-admission-choice.png).

### F3 — S3 — A completed Grill is labelled Tournament in the chain breadcrumb

**Screen:** Grill saved-result action menu; also seen after Debate and Forge.

**Fresh reproduction:** launch `happy` at 120×36, choose `c`, submit `@all $grill Persist jobs and retry with fencing tokens`, then press Enter at the suggested lead selection. Wait for the saved result.

**Observed:** the header correctly says “grill · Complete,” while the progress line begins `[Tournament] → Blow it up → Patch → Negative Nancy → PRD`. The user did not run Tournament in this fresh session.

**Expected:** the breadcrumb describes the mode actually completed, so it can orient the user without contradicting the result header.

**Evidence:** [capture](round-11-evidence/recheck/grill/011-end.png).

### F4 — S3 — Saved documents retain live-terminal instructions and empty sections

**Screen/file:** saved attack/Nancy target snapshots and the headless PRD appendix.

**Fresh reproduction:** launch `chaos-chain`, press Enter for Build a plan and Tournament, type `Design a synthetic bounded queue`, then continue using Enter through participants, start, attack, patch, Nancy, PRD and its reader. Open the saved `*-blown-up.md`. Separately run the headless plan command below with a fresh `happy` fixture and read its PRD to the end.

**Observed:** the attack file contains “Saved plan · Enter or F7 to view” immediately before its inline saved plan and an empty `Scope:` label. The headless PRD retains empty “Single-source done items,” “Changes after review” and “Last must-haves” sections. The substantive result and open risks are still present.

**Expected:** a standalone Markdown document reads as a document, with useful file navigation and explicit “None” or omitted unused sections, rather than controls that only work in the live app.

**Evidence:** [target snapshot](round-11-evidence/file-views/saved-target.png) · [appendix](round-11-evidence/file-views/empty-headings.png) · [complete attack file](round-11-evidence/suite/80x24/chaos-chain/private/results/design-a-synthetic-b-1-blown-up.md) · [complete headless file](round-11-evidence/extra/headless/private/results/headless-prd.md).

### F5 — S3 — Help displays empty repair sections

**Screen:** help index → Missing API key; also visible on Sessions, Terminal too small and several widget topics.

**Fresh reproduction:** launch `happy`, choose `c`, press F1, Tab for the index, `/` to filter, type `Missing API key`, then Enter to open that topic.

**Observed:** “If this went wrong” is immediately followed by “Related topics,” with no content between them. The initial paragraph does give a key/configuration repair, so this is a template/polish issue, not an inaccessible recovery route.

**Expected:** each displayed section contains an answer, or unused headings are omitted.

**Evidence:** [capture](round-11-evidence/help-topics/30-page-00.png).

## Reproduction and saved-file record

The archived binary and fixture are retained after Cargo target cleanup. The launcher opens an owned native Terminal window with a clean synthetic environment and a new data directory; it does not build or use a real account. Run it from the repository checkout:

```sh
review_run=$(mktemp -d /tmp/squad-round11-repro.XXXXXX)
uv run --with pyte==0.8.2 --with pillow==12.3.0 python \
  docs/reports/ux-rounds/round-11-evidence/launch_fixture.py \
  --repo "$PWD" --output "$review_run/case" \
  --scenario happy --columns 80 --rows 24 --theme dark
```

Use `--columns 120 --rows 36` for F3, `--scenario chaos-chain` for F4, and `--cost-threshold 0.000001` for F2. To reproduce key entry/setup use `--scenario wizard-free --setup` and enter only the synthetic string `fixture-key`. Every invocation chooses a new output directory.

Headless was executed with the same loopback fixture environment and fresh data as `squad --env-file /dev/null --data-dir <fresh> --no-ping run plan 'Design a reliable bounded queue' -o <fresh>/headless-prd.md`. The retained stdout, stderr and exit receipt are in the evidence package. It exited 0 and wrote the complete PRD.

| Complete file read end to end | Evidence |
|---|---|
| design-a-synthetic-b-1-blown-up.md | [saved file](round-11-evidence/suite/80x24/chaos-chain/private/results/design-a-synthetic-b-1-blown-up.md) |
| design-a-synthetic-b-1-nancy.md | [saved file](round-11-evidence/suite/80x24/chaos-chain/private/results/design-a-synthetic-b-1-nancy.md) |
| design-a-synthetic-b-1-patched.md | [saved file](round-11-evidence/suite/80x24/chaos-chain/private/results/design-a-synthetic-b-1-patched.md) |
| design-a-synthetic-b-1-prd.md | [saved file](round-11-evidence/suite/80x24/chaos-chain/private/results/design-a-synthetic-b-1-prd.md) |
| design-a-synthetic-b-1.md | [saved file](round-11-evidence/suite/80x24/chaos-chain/private/results/design-a-synthetic-b-1.md) |
| headless-prd.md | [saved file](round-11-evidence/extra/headless/private/results/headless-prd.md) |

## Coverage: modes and guided chain

Each mode row starts from a fresh data directory and the start menu, enters the public mode command, handles its labelled human pauses, reaches a saved file and opens its reader. All use dark here. F1 was opened on result and reader surfaces in both mode passes. Saved artifact paths are retained in the manifest/run coverage.

| Mode | 80×24 result | 80×24 reader | 120×36 result | 120×36 reader |
|---|---|---|---|---|
| debate | [capture](round-11-evidence/recheck-80/debate/011-end.png) | [capture](round-11-evidence/recheck-80/debate/015-reader.png) | [capture](round-11-evidence/recheck/debate/011-end.png) | [capture](round-11-evidence/recheck/debate/015-reader.png) |
| tournament | [capture](round-11-evidence/recheck-80/tournament/007-end.png) | [capture](round-11-evidence/recheck-80/tournament/011-reader.png) | [capture](round-11-evidence/recheck/tournament/007-end.png) | [capture](round-11-evidence/recheck/tournament/011-reader.png) |
| grill | [capture](round-11-evidence/recheck-80/grill/011-end.png) | [capture](round-11-evidence/recheck-80/grill/015-reader.png) | [capture](round-11-evidence/recheck/grill/011-end.png) | [capture](round-11-evidence/recheck/grill/015-reader.png) |
| census | [capture](round-11-evidence/recheck-80/census/011-end.png) | [capture](round-11-evidence/recheck-80/census/015-reader.png) | [capture](round-11-evidence/recheck/census/011-end.png) | [capture](round-11-evidence/recheck/census/015-reader.png) |
| crosscheck | [capture](round-11-evidence/recheck-80/crosscheck/007-end.png) | [capture](round-11-evidence/recheck-80/crosscheck/011-reader.png) | [capture](round-11-evidence/recheck/crosscheck/007-end.png) | [capture](round-11-evidence/recheck/crosscheck/011-reader.png) |
| survey | [capture](round-11-evidence/recheck-80/survey/007-end.png) | [capture](round-11-evidence/recheck-80/survey/011-reader.png) | [capture](round-11-evidence/recheck/survey/007-end.png) | [capture](round-11-evidence/recheck/survey/011-reader.png) |
| probe | [capture](round-11-evidence/recheck-80/probe/007-end.png) | [capture](round-11-evidence/recheck-80/probe/011-reader.png) | [capture](round-11-evidence/recheck/probe/007-end.png) | [capture](round-11-evidence/recheck/probe/011-reader.png) |
| forge | [capture](round-11-evidence/recheck-80/forge/007-end.png) | [capture](round-11-evidence/recheck-80/forge/011-reader.png) | [capture](round-11-evidence/recheck/forge/007-end.png) | [capture](round-11-evidence/recheck/forge/011-reader.png) |
| forecast | [capture](round-11-evidence/recheck-80/forecast/007-end.png) | [capture](round-11-evidence/recheck-80/forecast/011-reader.png) | [capture](round-11-evidence/recheck/forecast/007-end.png) | [capture](round-11-evidence/recheck/forecast/011-reader.png) |
| decide | [capture](round-11-evidence/recheck-80/decide/007-end.png) | [capture](round-11-evidence/recheck-80/decide/011-reader.png) | [capture](round-11-evidence/recheck/decide/007-end.png) | [capture](round-11-evidence/recheck/decide/011-reader.png) |
| negotiate | [capture](round-11-evidence/recheck-80/negotiate/007-end.png) | [capture](round-11-evidence/recheck-80/negotiate/011-reader.png) | [capture](round-11-evidence/recheck/negotiate/007-end.png) | [capture](round-11-evidence/recheck/negotiate/011-reader.png) |
| blow_it_up | [capture](round-11-evidence/recheck-80/blow_it_up/007-end.png) | [capture](round-11-evidence/recheck-80/blow_it_up/011-reader.png) | [capture](round-11-evidence/recheck/blow_it_up/007-end.png) | [capture](round-11-evidence/recheck/blow_it_up/011-reader.png) |
| negative_nancy | [capture](round-11-evidence/recheck-80/negative_nancy/007-end.png) | [capture](round-11-evidence/recheck-80/negative_nancy/011-reader.png) | [capture](round-11-evidence/recheck/negative_nancy/007-end.png) | [capture](round-11-evidence/recheck/negative_nancy/011-reader.png) |
| readback | [capture](round-11-evidence/recheck-80/readback/011-end.png) | [capture](round-11-evidence/recheck-80/readback/015-reader.png) | [capture](round-11-evidence/recheck/readback/011-end.png) | [capture](round-11-evidence/recheck/readback/015-reader.png) |
| debug | [capture](round-11-evidence/recheck-80/debug/013-end.png) | [capture](round-11-evidence/recheck-80/debug/017-reader.png) | [capture](round-11-evidence/recheck/debug/013-end.png) | [capture](round-11-evidence/recheck/debug/017-reader.png) |
| trace | [capture](round-11-evidence/recheck-80/trace/007-end.png) | [capture](round-11-evidence/recheck-80/trace/011-reader.png) | [capture](round-11-evidence/recheck/trace/007-end.png) | [capture](round-11-evidence/recheck/trace/011-reader.png) |
| rank | [capture](round-11-evidence/recheck-80/rank/007-end.png) | [capture](round-11-evidence/recheck-80/rank/011-reader.png) | [capture](round-11-evidence/recheck/rank/007-end.png) | [capture](round-11-evidence/recheck/rank/011-reader.png) |
| tune | [capture](round-11-evidence/recheck-80/tune/007-end.png) | [capture](round-11-evidence/recheck-80/tune/011-reader.png) | [capture](round-11-evidence/recheck/tune/007-end.png) | [capture](round-11-evidence/recheck/tune/011-reader.png) |
| bass_ackwards_prd | [capture](round-11-evidence/recheck-80/bass_ackwards_prd/007-end.png) | [capture](round-11-evidence/recheck-80/bass_ackwards_prd/011-reader.png) | [capture](round-11-evidence/recheck/bass_ackwards_prd/007-end.png) | [capture](round-11-evidence/recheck/bass_ackwards_prd/011-reader.png) |

The five-step guided chain was also run at both sizes using only Enter for choices after typing the brief, including rotating member failures. The outcome screens disclose the missing replies, and the PRD reader is the final destination.

| Screen | Size | Theme | Evidence |
|---|---|---|---|
| Tournament | 80x24 | dark | [capture](round-11-evidence/suite/80x24/chaos-chain/008-chain-step-0.png) |
| Blow it up | 80x24 | dark | [capture](round-11-evidence/suite/80x24/chaos-chain/011-chain-step-1.png) |
| Patch | 80x24 | dark | [capture](round-11-evidence/suite/80x24/chaos-chain/014-chain-step-2.png) |
| Negative Nancy | 80x24 | dark | [capture](round-11-evidence/suite/80x24/chaos-chain/017-chain-step-3.png) |
| PRD saved | 80x24 | dark | [capture](round-11-evidence/suite/80x24/chaos-chain/020-chain-step-4.png) |
| PRD reader | 80x24 | dark | [capture](round-11-evidence/suite/80x24/chaos-chain/022-chain-step-5.png) |
| Tournament | 120x36 | dark | [capture](round-11-evidence/suite/120x36/chaos-chain/008-chain-step-0.png) |
| Blow it up | 120x36 | dark | [capture](round-11-evidence/suite/120x36/chaos-chain/011-chain-step-1.png) |
| Patch | 120x36 | dark | [capture](round-11-evidence/suite/120x36/chaos-chain/014-chain-step-2.png) |
| Negative Nancy | 120x36 | dark | [capture](round-11-evidence/suite/120x36/chaos-chain/017-chain-step-3.png) |
| PRD saved | 120x36 | dark | [capture](round-11-evidence/suite/120x36/chaos-chain/020-chain-step-4.png) |
| PRD reader | 120x36 | dark | [capture](round-11-evidence/suite/120x36/chaos-chain/022-chain-step-5.png) |

## Coverage: screen × size × theme

**NR1:** not reached in that theme/size; the setup, failure, detailed help-topic and panel matrices were exercised in dark, while the other palettes exercised the shared guided/start/result/reader path. This is a coverage limit, not an inferred pass. All-mode results in light, Dracula and NO_COLOR are therefore **not assessed**. **NR2:** below 80×24, functional screens are not reached because Squad presents its resize warning.

| Screen/state | Size | Dark | Light | Dracula | NO_COLOR=1 |
|---|---|---|---|---|---|
| cancellation | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/repaired-cases/80x24/key-running-Escape/006-key-dispatched.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| cancellation | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-running-Escape/006-key-dispatched.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| contest.running | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/modes/grill/004-submit.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| contest.running | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-running-C-c/004-submit.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| cost.confirmation | 80x24 | [capture](round-11-evidence/extra/cancel-cost/003-submit.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| cost.confirmation | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/malformed/007-admit.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| decision.admission | 80x24 | [capture](round-11-evidence/decisions/admission/005-follow-up.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| decision.admission | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/chaos-chain/009-default-next-0.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| decision.ready | 80x24 | [capture](round-11-evidence/variants/80x24-dark/014-start-contest.png) | [capture](round-11-evidence/variants/80x24-light/014-start-contest.png) | [capture](round-11-evidence/variants/80x24-dracula/014-start-contest.png) | [capture](round-11-evidence/variants/80x24-no-color/014-start-contest.png) |
| decision.ready | 120x36 | [capture](round-11-evidence/variants/120x36-dark/014-start-contest.png) | [capture](round-11-evidence/variants/120x36-light/014-start-contest.png) | [capture](round-11-evidence/variants/120x36-dracula/014-start-contest.png) | [capture](round-11-evidence/variants/120x36-no-color/014-start-contest.png) |
| details.status | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/panels/80x24/014-status.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| details.status | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/panels/120x36/014-status.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| failure.ready | 80x24 | [capture](round-11-evidence/extra/budget/003-submit.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| failure.ready | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/one-member/004-submit.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| models | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/panels/80x24/019-members.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| models | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/panels/120x36/019-members.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| models.details | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/panels/80x24/019-members.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| models.details | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/panels/120x36/019-members.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| palette | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/panels/80x24/029-palette.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| palette | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/panels/120x36/029-palette.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| quit-confirmation | 80x24 | [capture](round-11-evidence/panels/80x24/040-quit-confirmation.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| quit-confirmation | 120x36 | [capture](round-11-evidence/panels/120x36/040-quit-confirmation.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| quit.confirmation | 80x24 | [capture](round-11-evidence/panels/80x24/040-quit-confirmation.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| quit.confirmation | 120x36 | [capture](round-11-evidence/panels/120x36/040-quit-confirmation.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| reader.ready | 80x24 | [capture](round-11-evidence/variants/80x24-dark/018-read.png) | [capture](round-11-evidence/variants/80x24-light/018-read.png) | [capture](round-11-evidence/variants/80x24-dracula/018-read.png) | [capture](round-11-evidence/variants/80x24-no-color/018-read.png) |
| reader.ready | 120x36 | [capture](round-11-evidence/variants/120x36-dark/018-read.png) | [capture](round-11-evidence/variants/120x36-light/018-read.png) | [capture](round-11-evidence/variants/120x36-dracula/018-read.png) | not reached (NR1) |
| room.ready | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/modes/forecast/002-chat.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| room.ready | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/panels/120x36/001-input.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| search | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/panels/80x24/034-search.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| search | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/panels/120x36/034-search.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| setup | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/zero-models/001-input.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| setup | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-key-Escape/001-before-key.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| setup.consent | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-consent-q/002-validate.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| setup.consent | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-consent-q/002-validate.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| setup.key | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/zero-models/001-input.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| setup.key | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-key-Escape/001-before-key.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| setup.picker | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/zero-models/002-input.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| setup.picker | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/setup-good-key/003-check-good.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| setup.quit | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-key-Escape/002-key-dispatched.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| setup.quit | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-key-Escape/002-key-dispatched.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| terminal.small | 80x24 | not reached (NR1) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| terminal.small | 120x36 | not reached (NR1) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| theme | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/panels/80x24/003-submit.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| theme | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/panels/120x36/003-submit.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| theme.picker | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/panels/80x24/003-submit.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| theme.picker | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/panels/120x36/003-submit.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| wizard | 80x24 | [capture](round-11-evidence/variants/80x24-dark/001-start.png) | [capture](round-11-evidence/variants/80x24-light/001-start.png) | [capture](round-11-evidence/variants/80x24-dracula/001-start.png) | [capture](round-11-evidence/variants/80x24-no-color/001-start.png) |
| wizard | 120x36 | [capture](round-11-evidence/variants/120x36-dark/001-start.png) | [capture](round-11-evidence/variants/120x36-light/001-start.png) | [capture](round-11-evidence/variants/120x36-dracula/001-start.png) | [capture](round-11-evidence/variants/120x36-no-color/001-start.png) |
| wizard.expert_offer | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/chaos-chain/023-default-leave-reader.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| wizard.expert_offer | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/chaos-chain/023-default-leave-reader.png) | not reached (NR1) | not reached (NR1) | not reached (NR1) |
| wizard.input | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-dark/007-tournament.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-light/007-tournament.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-dracula/007-tournament.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-no-color/007-tournament.png) |
| wizard.input | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-dark/007-tournament.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-light/007-tournament.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-dracula/007-tournament.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-no-color/007-tournament.png) |
| wizard.modes | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-dark/004-build.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-light/004-build.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-dracula/004-build.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-no-color/004-build.png) |
| wizard.modes | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-dark/004-build.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-light/004-build.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-dracula/004-build.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-no-color/004-build.png) |
| wizard.participants | 80x24 | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-dark/011-participants.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-light/011-participants.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-dracula/011-participants.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/80x24-no-color/011-participants.png) |
| wizard.participants | 120x36 | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-dark/011-participants.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-light/011-participants.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-dracula/011-participants.png) | [capture](/Users/shoemoney/squad-review-round-11/variants/120x36-no-color/011-participants.png) |
| wizard.start | 80x24 | [capture](round-11-evidence/variants/80x24-dark/001-start.png) | [capture](round-11-evidence/variants/80x24-light/001-start.png) | [capture](round-11-evidence/variants/80x24-dracula/001-start.png) | [capture](round-11-evidence/variants/80x24-no-color/001-start.png) |
| wizard.start | 120x36 | [capture](round-11-evidence/variants/120x36-dark/001-start.png) | [capture](round-11-evidence/variants/120x36-light/001-start.png) | [capture](round-11-evidence/variants/120x36-dracula/001-start.png) | [capture](round-11-evidence/variants/120x36-no-color/001-start.png) |
| Terminal too small; F1 attempted | 60×15 | [001-start](round-11-evidence/variants/60x15-dark/001-start.png) · [002-start-F1](round-11-evidence/variants/60x15-dark/002-start-F1.png) | [001-start](round-11-evidence/variants/60x15-light/001-start.png) · [002-start-F1](round-11-evidence/variants/60x15-light/002-start-F1.png) | [001-start](round-11-evidence/variants/60x15-dracula/001-start.png) · [002-start-F1](round-11-evidence/variants/60x15-dracula/002-start-F1.png) | [001-start](round-11-evidence/variants/60x15-no-color/001-start.png) · [002-start-F1](round-11-evidence/variants/60x15-no-color/002-start-F1.png) |

For all functional modes/panels at 60×15: **not reached (NR2)**. Resizing an active tournament 80×24 → 60×15 → 120×36 → 80×24 retained the run/result; the app could finish while the small-size warning was visible.

| Additional interaction | Size | Theme | Evidence |
|---|---|---|---|
| Zero selected models; refusal and recovery | 80x24 | dark | [010-save-empty-roster](round-11-evidence/zero-models/010-save-empty-roster.png) · [011-empty-roster-response](round-11-evidence/zero-models/011-empty-roster-response.png) · [012-empty-roster-F1](round-11-evidence/zero-models/012-empty-roster-F1.png) |
| Zero selected models; selected-one recovery | 80x24 | dark | [capture](round-11-evidence/zero-models/016-recovery.png) |
| Cost preview Enter cancellation | 80x24 | dark | [capture](round-11-evidence/extra/cancel-cost/006-after-cancel.png) |
| Follow-up approval cancellation retains result | 80x24 | dark | [capture](round-11-evidence/decisions/admission/010-result-retained.png) |
| Session picker, prior-session switch and restart/resume | 80x24 | dark | [capture](round-11-evidence/decisions/sessions/008-two-sessions.png) |
| Prior conversation restored | 80x24 | dark | [capture](round-11-evidence/decisions/sessions/013-restored-session.png) |
| Resume restored conversation | 80x24 | dark | [capture](round-11-evidence/decisions/sessions/015-resume.png) |
| Resize while working | 80x24 → 60x15 → 120x36 → 80x24 | dark | [005-resize-60x15](round-11-evidence/extra/resize/005-resize-60x15.png) · [006-resize-120x36](round-11-evidence/extra/resize/006-resize-120x36.png) · [007-resize-80x24](round-11-evidence/extra/resize/007-resize-80x24.png) |

## Coverage: help topics and F1

The unfiltered help index contained 74 entries, including the contextual “What can I do here?” entry and a separate room-composer entry. Every displayed topic and every page was captured and visually read at 80×24 dark. First-page links are below; the capture index lists every retained page. The same 74-topic reading pass at 120×36 or in other themes was **not reached (NR1)**.

| Index entry | Displayed topic | Size | Theme | Capture |
|---|---|---|---|---|
| 01 | ┃ Room composer                                                                ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/01-page-00.png) |
| 02 | ┃ Guided menus and expert mode                                                 ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/02-page-00.png) |
| 03 | ┃ Choose a task                                                                ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/03-page-00.png) |
| 04 | ┃ Choose how to build                                                          ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/04-page-00.png) |
| 05 | ┃ Choose how to review                                                         ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/05-page-00.png) |
| 06 | ┃ Supply the material                                                          ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/06-page-00.png) |
| 07 | ┃ Choose who takes part                                                        ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/07-page-00.png) |
| 08 | ┃ Choose your menu style                                                       ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/08-page-00.png) |
| 09 | ┃ Choose the next step                                                         ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/09-page-00.png) |
| 10 | ┃ Approve the follow-up                                                        ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/10-page-00.png) |
| 11 | ┃ Read the result                                                              ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/11-page-00.png) |
| 12 | ┃ Choose a theme                                                               ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/12-page-00.png) |
| 13 | ┃ Command palette                                                              ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/13-page-00.png) |
| 14 | ┃ Startup checklist                                                            ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/14-page-00.png) |
| 15 | ┃ Model reachability                                                           ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/15-page-00.png) |
| 16 | ┃ Checking the models                                                          ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/16-page-00.png) |
| 17 | ┃ Checking your key                                                            ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/17-page-00.png) |
| 18 | ┃ Reading model information                                                    ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/18-page-00.png) |
| 19 | ┃ Account credits                                                              ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/19-page-00.png) |
| 20 | ┃ OpenRouter key                                                               ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/20-page-00.png) |
| 21 | ┃ Choose models                                                                ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/21-page-00.png) |
| 22 | ┃ Models are not ready for this contest                                        ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/22-page-00.png) |
| 23 | ┃ Approve a model scan                                                         ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/23-page-00.png) |
| 24 | ┃ Room already open                                                            ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/24-page-00.png) |
| 25 | ┃ Case card                                                                    ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/25-page-00.png) |
| 26 | ┃ Census ledger report                                                         ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/26-page-00.png) |
| 27 | ┃ Crosscheck grid report                                                       ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/27-page-00.png) |
| 28 | ┃ Survey claim map report                                                      ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/28-page-00.png) |
| 29 | ┃ Probe matrix and decision tree                                               ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/29-page-00.png) |
| 30 | ┃ Missing API key                                                              ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/30-page-00.png) |
| 31 | ┃ Terminal too small                                                           ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/31-page-00.png) |
| 32 | ┃ Patch in progress                                                            ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/32-page-00.png) |
| 33 | ┃ Commands                                                                     ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/33-page-00.png) |
| 34 | ┃ Settings (/set)                                                              ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/34-page-00.png) |
| 35 | ┃ Status details                                                               ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/35-page-00.png) |
| 36 | ┃ Sessions                                                                     ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/36-page-00.png) |
| 37 | ┃ Transcript                                                                   ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/37-page-00.png) |
| 38 | ┃ Transcript search                                                            ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/38-page-00.png) |
| 39 | ┃ Suggestions                                                                  ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/39-page-00.png) |
| 40 | ┃ Plan confirmation                                                            ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/40-page-00.png) |
| 41 | ┃ Discard unsaved draft?                                                       ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/41-page-00.png) |
| 42 | ┃ Waiting for acknowledgement                                                  ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/42-page-00.png) |
| 43 | ┃ Export destination                                                           ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/43-page-00.png) |
| 44 | ┃ Participant selection                                                        ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/44-page-00.png) |
| 45 | ┃ Room composer                                                                ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/45-page-00.png) |
| 46 | ┃ Cost                                                                         ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/46-page-00.png) |
| 47 | ┃ Diagnostics                                                                  ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/47-page-00.png) |
| 48 | ┃ Crosscheck grid                                                              ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/48-page-00.png) |
| 49 | ┃ Scores and details                                                           ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/49-page-00.png) |
| 50 | ┃ Trace sources                                                                ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/50-page-00.png) |
| 51 | ┃ Verdict and case                                                             ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/51-page-00.png) |
| 52 | ┃ Reports                                                                      ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/52-page-00.png) |
| 53 | ┃ Message actions                                                              ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/53-page-00.png) |
| 54 | ┃ Errors and recovery                                                          ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/54-page-00.png) |
| 55 | ┃ Retry a failed reply                                                         ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/55-page-00.png) |
| 56 | ┃ Debate mode                                                                  ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/56-page-00.png) |
| 57 | ┃ Grill mode                                                                   ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/57-page-00.png) |
| 58 | ┃ Tournament mode                                                              ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/58-page-00.png) |
| 59 | ┃ Census mode                                                                  ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/59-page-00.png) |
| 60 | ┃ Crosscheck mode                                                              ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/60-page-00.png) |
| 61 | ┃ Survey mode                                                                  ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/61-page-00.png) |
| 62 | ┃ Probe mode                                                                   ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/62-page-00.png) |
| 63 | ┃ Forge mode                                                                   ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/63-page-00.png) |
| 64 | ┃ Forecast mode                                                                ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/64-page-00.png) |
| 65 | ┃ Decide mode                                                                  ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/65-page-00.png) |
| 66 | ┃ Negotiate mode                                                               ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/66-page-00.png) |
| 67 | ┃ Blow It Up                                                                   ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/67-page-00.png) |
| 68 | ┃ Negative Nancy                                                               ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/68-page-00.png) |
| 69 | ┃ Readback mode                                                                ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/69-page-00.png) |
| 70 | ┃ Debugging mode                                                               ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/70-page-00.png) |
| 71 | ┃ Trace mode                                                                   ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/71-page-00.png) |
| 72 | ┃ Rank mode                                                                    ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/72-page-00.png) |
| 73 | ┃ Tune mode                                                                    ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/73-page-00.png) |
| 74 | ┃ Write requirements backward                                                  ┃ | 80×24 | dark | [capture](round-11-evidence/help-topics/74-page-00.png) |

The key matrix independently exercised q, Esc, Ctrl+C, ?, and F1 on root, submenu, material input, participants, running work, result, reader, failure, help, palette, theme, setup key, setup consent and setup picker at both sizes. Native launch failures were rerun with controlled geometry. F1 opening/closing is directly visible in these before/after pairs; other key rows record behavior rather than establishing that every key should do the same thing everywhere. Provider completion can advance the underlying run while help is open.

| Origin | Size | Theme | Before F1 | After F1 |
|---|---|---|---|---|
| root | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-root-F1/002-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-root-F1/004-after-key.png) |
| submenu | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-submenu-F1/003-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-submenu-F1/005-after-key.png) |
| input | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-input-F1/004-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-input-F1/006-after-key.png) |
| participants | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/repaired-remaining/80x24/key-participants-F1/006-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/repaired-remaining/80x24/key-participants-F1/008-after-key.png) |
| running | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/repaired-cases/80x24/key-running-F1/005-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/repaired-cases/80x24/key-running-F1/007-after-key.png) |
| result | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-result-F1/006-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-result-F1/008-after-key.png) |
| reader | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-reader-F1/007-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-reader-F1/009-after-key.png) |
| failure | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-failure-F1/006-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-failure-F1/008-after-key.png) |
| help | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-help-F1/003-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-help-F1/005-after-key.png) |
| palette | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-palette-F1/003-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-palette-F1/005-after-key.png) |
| theme | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-theme-F1/005-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-theme-F1/007-after-key.png) |
| setup-key | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-key-F1/001-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-key-F1/003-after-key.png) |
| setup-consent | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-consent-F1/003-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-consent-F1/005-after-key.png) |
| setup-picker | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-picker-F1/004-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/key-setup-picker-F1/006-after-key.png) |
| root | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-root-F1/002-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-root-F1/004-after-key.png) |
| submenu | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-submenu-F1/003-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-submenu-F1/005-after-key.png) |
| input | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-input-F1/004-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-input-F1/006-after-key.png) |
| participants | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-participants-F1/006-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-participants-F1/008-after-key.png) |
| running | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/repaired-cases/120x36/key-running-F1/005-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/repaired-cases/120x36/key-running-F1/007-after-key.png) |
| result | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-result-F1/006-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-result-F1/008-after-key.png) |
| reader | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-reader-F1/007-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-reader-F1/009-after-key.png) |
| failure | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-failure-F1/006-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-failure-F1/008-after-key.png) |
| help | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-help-F1/003-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-help-F1/005-after-key.png) |
| palette | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-palette-F1/003-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-palette-F1/005-after-key.png) |
| theme | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-theme-F1/005-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-theme-F1/007-after-key.png) |
| setup-key | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-key-F1/001-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-key-F1/003-after-key.png) |
| setup-consent | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-consent-F1/003-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-consent-F1/005-after-key.png) |
| setup-picker | 120x36 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-picker-F1/004-before-key.png) | [capture](/Users/shoemoney/squad-review-round-11/suite/120x36/key-setup-picker-F1/006-after-key.png) |

Additional native panel passes opened F1 on session selection, status, model details, diagnostics, transcript search, palette, theme and the unsaved-draft confirmation at both sizes. Enter cancelled the discard confirmation and preserved the draft. Follow-up approval Esc returned to the retained result; normal preflight Enter cancelled and restored its draft; setup scan/key/picker exits were exercised in the matrix.

| Panel/help origin | Size | Theme | Capture |
|---|---|---|---|
| theme | 80x24 | dark | [capture](round-11-evidence/panels/80x24/005-theme-F1.png) |
| sessions | 80x24 | dark | [capture](round-11-evidence/panels/80x24/011-sessions-F1.png) |
| status | 80x24 | dark | [capture](round-11-evidence/panels/80x24/016-status-F1.png) |
| members | 80x24 | dark | [capture](round-11-evidence/panels/80x24/021-members-F1.png) |
| diagnostics | 80x24 | dark | [capture](round-11-evidence/panels/80x24/026-diagnostics-F1.png) |
| palette | 80x24 | dark | [capture](round-11-evidence/panels/80x24/031-palette-F1.png) |
| search | 80x24 | dark | [capture](round-11-evidence/panels/80x24/036-search-F1.png) |
| quit | 80x24 | dark | [capture](round-11-evidence/panels/80x24/041-quit-F1.png) |
| theme | 120x36 | dark | [capture](round-11-evidence/panels/120x36/005-theme-F1.png) |
| sessions | 120x36 | dark | [capture](round-11-evidence/panels/120x36/011-sessions-F1.png) |
| status | 120x36 | dark | [capture](round-11-evidence/panels/120x36/016-status-F1.png) |
| members | 120x36 | dark | [capture](round-11-evidence/panels/120x36/021-members-F1.png) |
| diagnostics | 120x36 | dark | [capture](round-11-evidence/panels/120x36/026-diagnostics-F1.png) |
| palette | 120x36 | dark | [capture](round-11-evidence/panels/120x36/031-palette-F1.png) |
| search | 120x36 | dark | [capture](round-11-evidence/panels/120x36/036-search-F1.png) |
| quit | 120x36 | dark | [capture](round-11-evidence/panels/120x36/041-quit-F1.png) |

## Coverage: failure and recovery

| Provoked state / recovery | Size | Theme | Capture paths |
|---|---|---|---|
| no-judge | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/no-judge/005-no-judge-recovery.png) |
| one-member | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/one-member/005-one-member-recovery.png) |
| malformed | 80x24 | dark | [005-decision](/Users/shoemoney/squad-review-round-11/suite/80x24/malformed/005-decision.png) · [009-decision](/Users/shoemoney/squad-review-round-11/suite/80x24/malformed/009-decision.png) |
| setup-all-fail | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/setup-all-fail/004-model-picker.png) |
| paid-scan | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/paid-scan/004-paid-consent.png) |
| save-repair | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/save-repair/005-decision.png) |
| save-repair | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/save-repair/010-save-recovered.png) |
| credential-repair | 80x24 | dark | [005-decision](round-11-evidence/suite/80x24/credential-repair/005-decision.png) · [013-decision](round-11-evidence/suite/80x24/credential-repair/013-decision.png) |
| credential-repair | 80x24 | dark | [capture](round-11-evidence/suite/80x24/credential-repair/007-repair-path.png) |
| cost-confirmation | 80x24 | dark | [capture](round-11-evidence/suite/80x24/cost-confirmation/005-real-cost-confirmation.png) |
| setup-no-key | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/setup-no-key/003-missing-credential-recovery.png) |
| setup-bad-key | 80x24 | dark | [capture](/Users/shoemoney/squad-review-round-11/suite/80x24/setup-bad-key/004-rejected-credential.png) |
| no-judge | 120x36 | dark | [capture](round-11-evidence/suite/120x36/no-judge/005-no-judge-recovery.png) |
| one-member | 120x36 | dark | [capture](round-11-evidence/suite/120x36/one-member/005-one-member-recovery.png) |
| malformed | 120x36 | dark | [005-decision](round-11-evidence/suite/120x36/malformed/005-decision.png) · [009-decision](round-11-evidence/suite/120x36/malformed/009-decision.png) |
| setup-all-fail | 120x36 | dark | [capture](round-11-evidence/suite/120x36/setup-all-fail/004-model-picker.png) |
| paid-scan | 120x36 | dark | [capture](round-11-evidence/suite/120x36/paid-scan/004-paid-consent.png) |
| save-repair | 120x36 | dark | [capture](round-11-evidence/suite/120x36/save-repair/005-decision.png) |
| save-repair | 120x36 | dark | [capture](round-11-evidence/suite/120x36/save-repair/010-save-recovered.png) |
| credential-repair | 120x36 | dark | [005-decision](round-11-evidence/suite/120x36/credential-repair/005-decision.png) · [013-decision](round-11-evidence/suite/120x36/credential-repair/013-decision.png) |
| credential-repair | 120x36 | dark | [capture](round-11-evidence/suite/120x36/credential-repair/007-repair-path.png) |
| cost-confirmation | 120x36 | dark | [capture](round-11-evidence/suite/120x36/cost-confirmation/005-real-cost-confirmation.png) |
| setup-no-key | 120x36 | dark | [capture](round-11-evidence/suite/120x36/setup-no-key/003-missing-credential-recovery.png) |
| setup-bad-key | 120x36 | dark | [capture](round-11-evidence/suite/120x36/setup-bad-key/004-rejected-credential.png) |
| Daily budget refusal and help | 80×24 | dark | [004-budget-refused](round-11-evidence/extra/budget/004-budget-refused.png) · [005-budget-F1](round-11-evidence/extra/budget/005-budget-F1.png) |
| Partial provider stream | 80×24 | dark | [005-outcome](/Users/shoemoney/squad-review-round-11/faults/partial-stream/005-outcome.png) · [006-outcome-F1](/Users/shoemoney/squad-review-round-11/faults/partial-stream/006-outcome-F1.png) |
| Judge rate-limit recovery | 80×24 | dark | [005-outcome](/Users/shoemoney/squad-review-round-11/faults/judge-429/005-outcome.png) · [006-outcome-F1](/Users/shoemoney/squad-review-round-11/faults/judge-429/006-outcome-F1.png) |
| Degraded attackers | 80×24 | dark | [005-outcome](/Users/shoemoney/squad-review-round-11/faults/attack-degraded/005-outcome.png) · [006-outcome-F1](/Users/shoemoney/squad-review-round-11/faults/attack-degraded/006-outcome-F1.png) |
| Unusable attackers | 80×24 | dark | [005-outcome](/Users/shoemoney/squad-review-round-11/faults/attack-unusable/005-outcome.png) · [006-outcome-F1](/Users/shoemoney/squad-review-round-11/faults/attack-unusable/006-outcome-F1.png) |

Normal quit, idle Ctrl+C, active interrupt, SIGTERM and the feature-gated post-initialization panic were additionally exercised by owned fixture processes at both sizes, with retained terminal-restoration receipts. These checks do not certify every native terminal or every signal timing. No existing service or local-model process was stopped.

## Reference comparison

Compared visually with the supplied lazygit, gitui and k9s main/help/menu/error captures in `reference-tuis/`. Squad's strong selected row, short task list and visible local key hints hold up well at 80×24; its result reader also uses a comfortable line width at 120×36. Gitui's consistent tab/header naming and lazygit's panel orientation are more coherent than Squad's mislabelled completed-mode breadcrumb (F3). K9s uses space more densely; Squad's larger blank areas are a deliberate guided reading layout and are not, by themselves, a defect. This is a comparison of the supplied captures, not a claim to have operated those applications here.

## Not assessed / limits

- Full Cartesian coverage of every mode, setup/failure surface and help page across all four themes was not performed; NR1 cells identify it. Tiny windows intentionally block those functional screens (NR2).
- Continuous `rate-429`, `server-500` and `accounting-timeout` final recovery did not settle within the added driver's 35-second observation window. Those completion/recovery outcomes are **not assessed**; a driver deadline is not an application hang finding. A `patch-all-429` fixture was launched through Tournament without dispatching Patch, so it does not establish all-patcher failure coverage.
- Real provider behavior, answer correctness, real bills, account balance changes, clipboard delivery and all possible OS/storage faults are not assessed. None was substituted with a guess.
- VoiceOver reading/focus and other live assistive technology are **not assessed**. macOS System Events denied assistive access (`-1719`); native Screen Recording and Terminal automation remained usable. No permission change or service restart was attempted.
- Startup/intermediate states can finish while screenshots/help are being captured. The index preserves the emitted state and frame dimensions; it does not claim an atomic screenshot/state sample or optical response-time measurement.
- The review scores are observations of the retained journeys, not a claim of exhaustive testing or that model agreement proves correctness.

## Delivery verification

The selected PNGs are byte-for-byte copies of the native originals and are individually hashed in the manifest. The complete six-file reading set and successful headless PRD are retained. The final repository diff is restricted to this report/evidence, the archived binary hash remains pinned, recorded owned Terminal windows are closed, and the dedicated Cargo target directory is removed before committing. Final delivery checks are recorded in `round-11-evidence/delivery-checks.json`; the commit is pushed only to `docs/ux-round-11`.
