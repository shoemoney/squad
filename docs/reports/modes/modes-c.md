# Modes C review

## Shared defects handed off — UI acceptance fails

The shared files below were not manually edited by this review; the integration merge brought in their owner’s changes as documented below. A journey PASS means execution, file operations and fresh-process resume passed; it does not waive these presentation defects. Capture names identify numbered frames inside each linked `screens.txt`.

| ID | Screen and capture | Cause | Suggested fix |
|---|---|---|---|
| H1 | Probe, Crosscheck, Readback and Tune result menus; [Probe](modes-c-evidence/current/probe-happy-80x24/screens.txt), `result-menu` | `crates/squad-tui/src/now_what.rs::rebuild_now_what` selects Blow it up, shows a Tournament breadcrumb and reports zero findings for an investigation that did not assess plan findings. Debug and Trace already select Read. | Select Read for these six modes, use their actual workflow and omit irrelevant finding counts. |
| H2 | All result readers; [Trace](modes-c-evidence/current/trace-happy-80x24/screens.txt), `read-page` | Shared `now_what` reader / Markdown renderer displays the saved `<details>` provenance appendix literally, including UUIDs, HTML and historical audit material. | Stop the ordinary reader at the appendix and offer a separate evidence action. Keep the complete export. |
| H3 | Running Wait, then empty-command refusal; [Debug](modes-c-evidence/current-wait/debug-cancel-80x24/screens.txt), `wait-default`, `cancel-work`, `result` (all six modes, both sizes) | Shared `session.rs` advertises `▶ Wait`; empty Enter goes through command submission. Ctrl+C cancels work, but the refusal can remain over the settled menu. | Make empty Enter keep waiting. Dismiss the refusal on cancellation or restore the settled surface; Esc currently reveals it. |
| H4 | Wrong-format admission; [Trace](modes-c-evidence/current-wrong/trace-wrong-80x24/screens.txt), `wrong-explanation`, and [Tune](modes-c-evidence/current-wrong/tune-wrong-80x24/screens.txt); recovery menus at 80 columns | Shared `ui.rs::compact_notice` truncates guided notices character by character and cuts “Choose ot…” / “Choose other particip…” mid-word; earlier recovery-menu cost clipping is also retained in the original captures. Recovery suggests changing participants when the missing material is the issue. | Wrap the full format explanation and offer Edit material as the selected action. Preserve the existing retained input, which these runs verify. |
| H5 | Every `documents/squad-export.md`, e.g. [Trace export](modes-c-evidence/current/trace-happy-80x24/documents/squad-export.md) | Shared `squad-core/src/export/result.rs::export_note` prepends an HTML comment before the title. | Put the document title first and explain the complete audit export below it. |
| H6 | [Probe saved result](modes-c-evidence/current/probe-happy-80x24/documents/a-machine-rattles-af-1.md), main decision tree and reader | Shared `export/result.rs::probe` copies the audit tree without resolving explanation/check UUIDs against frozen material. `clean` abbreviates UUIDs but they are still opaque. The mode's live view now resolves names. | Build the shareable tree from typed report + material, preserving identity when names repeat; retain raw IDs only in explicit evidence. |
| H7 | Crosscheck grid headers; [Crosscheck](modes-c-evidence/current/crosscheck-happy-80x24/screens.txt), running/result reader; source coupling in `composed.rs:795` | The mode widget prints cell UUIDs, and shared `crates/squad-tui/src/composed.rs` discovers click targets by parsing the first 36 screen characters as `CellId`. Shared `/accept` parsing also requires UUIDs. Removing those headers in only the mode view would silently break hit targets/acceptance. | Pass typed row geometry from the renderer, display descriptive cell labels, and support selecting cells for acceptance without copying UUIDs. Coordinate this change with the shared controller/parser owner. |
| H8 | Tune input hint; [Tune](modes-c-evidence/current/tune-happy-80x24/screens.txt), `mode-input` / `material` | Shared `guided.rs::input_hint` says `PROMPT <prompt>` although the parser takes the literal prompt followed by a standalone `--` line and task. | Remove the apparent `PROMPT` keyword requirement and match the corrected mode help example. |
| H9 | Crosscheck goal-only newcomer input; [wrong-input journey](modes-c-evidence/current-wrong/crosscheck-wrong-80x24/screens.txt), `wrong-explanation` | Shared guided admission treats all unsplit text as a plan and infers a goal. A newcomer typing only their goal gets an audit of that sentence with no confirmation of the interpretation. This is a supported parser path, not a rejected format. | Label Plan and Goal separately in admission and preview the inferred goal before starting. The mode help now explicitly explains plan-first order and the no-separator fallback. |
| H10 | [Tune reader](modes-c-evidence/current/tune-happy-80x24/screens.txt), `read-result`; also the corresponding `pty-frames.txt.gz` | Shared `markdown.rs::parse_styled_blocks` / `render_events` deliberately adds a literal triple-backtick language label to fenced code. Tune’s valid diff therefore displays ` ```diff ` as raw Markdown. | Render a plain “Diff” or language label and retain the diff body/copy contents without Markdown fence syntax. |
| H11 | Debug and Readback human pauses; [Debug pause](modes-c-evidence/current/debug-happy-80x24/screens.txt), `result` / `pending-mode-help`; [Readback pause](modes-c-evidence/current-open/readback-happy-80x24/screens.txt), `result` | Shared pending-human presentation and composer routing (`session.rs` / `widgets/help.rs`) list outcomes/readings but provide no selected action or empty-Enter behavior. The mode views supply evidence; these choices are rendered by the shared controller. | Offer a selected action to enter an observation or review the first unresolved item, with keys and an explicit way to continue unresolved; do not silently invent a physical observation. |
| H12 | The same pending F1 pages, `pending-mode-help` | Shared `widgets/help.rs` human-review help says “Ctrl+C exits the room”; actual Ctrl+C cancels active work and keeps the room, as all cancellation journeys verify. | Match the demonstrated lifecycle: “Ctrl+C cancels work; idle Ctrl+C quits”, retaining `/stop`. |
| H13 | [Converged Readback document](modes-c-evidence/current/readback-happy-80x24/documents/the-service-retains-1.md), `read-result` in the corresponding screens | Shared `export/result.rs::readback` requires `doc.preamble`; a converged report has no open-item preamble, so it falls back to the generic whole-report document. The result repeats READBACK and includes round/interpretation history in the main document. | Parse the typed Readback report (or its result below the heading), keeping final spec/convergence in the main document and history in the evidence appendix. Preserve the existing recap-first terminal contract. |

Opaque scheduling/contest UUIDs are defects above; short outcome, hypothesis and evidence/test-case labels (`O1`, `H1`, `C1`, `S1`, `T1`) are intentional evidence references and are retained. They remain visible in the complete audit export.

## Scope and method

Reused `scripts/review-kit/v2/modes_a.py`, its state-aware driver, recorder, packer and loopback provider rather than introducing a new terminal harness. Read both sibling reports first. The adapted [driver](../../../scripts/review-kit/v2/modes_c.py) selects the Break menu and these six modes, follows Debug's human test and Readback's reading choices, checks inactive terminal contests, asserts a clean exit, and verifies fresh resume starts no provider work. No session database is seeded or edited.

All application/provider runs use a private loopback-only network namespace, disposable HOME/data and `--env-file /dev/null`. No real provider calls are possible through that namespace. One concrete member, `fixture/member0`, receives repeated HTTP 429 or valid SSE containing invalid structured content; healthy peers retain their contracts. Cancellation waits until a delayed fixture request is in flight, then sends Ctrl+C. It verifies stopped work and the surviving room before quit/resume. This covers initial-phase cancellation, not every later engine phase.

Each primary journey records guided input F1, material, default participant selection, progress, result/recovery menu, result F1 and the mode's reference topic, result default, all reader pages, `/save`, `/export`, clean idle quit and fresh `-r` resume. The default result action is opened only to its next screen and backed out. Enter accepts actual preselected choices. Debug's test needs a typed `/answer O1 …`; Readback has no preselected interpretation and receives `1a 2a 3a`. The absence of a default on those human-input surfaces is visible in the captures rather than treated as an automatic choice.

Additional journeys cover wrong newcomer input for Trace, Tune and Crosscheck at both sizes; F1 at Debug/Readback's human pause; Readback completion with unanswered items retained; and Enter on Wait before cancellation in every mode. The initial Wait supplement used a separately logged Esc to dismiss the refusal after Ctrl+C; [recovery.jsonl](modes-c-evidence/wait/recovery.jsonl) records each dispatch. The retained driver now performs that same labelled recovery automatically. It does not disguise the refusal as a pass.

The initial 70 journeys all passed execution assertions: 48 primary, six wrong-input, four human-pause/open-item and twelve Wait/cancel journeys. Primary contests are 36 COMPLETE and 12 STOPPED, all inactive after fresh resume. Primary Read is available in 42 cases; early Probe/Crosscheck/Tune cancellation has no completed document and correctly offers no Read result. `/save` refuses those six cases while `/export` retains the stopped work. Across those initial suites there are 58 readers and 186 written documents.

`screens.txt` contains numbered transition captures. `pty-frames.txt.gz` replays every changed recorded PTY output frame, including transients between polling samples. Casts, key events, state telemetry, provider status summaries, terminal contest audits and actual written documents are retained. This is terminal-text review, not a pixel/latency certification. Disposable databases, HOME/config and provider startup environment logs are excluded. The reused packer needed a small [adapter](../../../scripts/review-kit/v2/pack_modes_c.py) for this system pyte version’s orphan wide-character stubs: they replay as blank cells. Two tests cover orphan stubs and ordinary wide glyphs. No application rendering or authoritative tmux capture is changed.

The initial 70-journey validation retains 4,992 numbered captures and 7,225 changed PTY frames across final suites. The frame scan finds zero raw JSON objects. Eight raw Markdown fence labels are Tune’s shared H10; 1,993 UUID occurrences remain in shared reader provenance/Crosscheck surfaces (H2/H7), not a claim of identifier-free UX. See [validation.txt](modes-c-evidence/validation.txt).

Original 48-journey matrix source: `ad2f8f99` (full pin and binary/provider hashes in [manifest](modes-c-evidence/final/manifest.json)). The pause supplement records the later driver-only source `651c1ba1`; Rust code and binaries are identical. Earlier diagnostic captures are separate and are not counted as final acceptance proof: the first Readback sample did not match the fixture quotation, and early driver experiments mishandled an already-completed reading pause. Final assertions reject those mistakes, including missing exports and unrelated extra contests.

## debug

D1: terminal/report reason tokens are readable. D2: help describes failure, standalone separator, investigation limits and `/answer O1` / `unknown`. Healthy and degraded runs isolate the fixture DNS cause after an explicitly recorded observation; cancellation retains a labelled partial report. The healthy result default is Read.

Handed off: H1 breadcrumb/counts, H2–H5, H11–H12.

| Journey | 80×24 | 120×36 | Contract result | Mode-local fixes | Shared handoffs |
|---|---|---|---|---|---|
| happy | [PASS: COMPLETE](modes-c-evidence/current/debug-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/debug-happy-120x36/screens.txt) | PASS execution; FAIL shared UX | D1, D2 | H1–H5, H11–H12 |
| rate | [PASS: COMPLETE](modes-c-evidence/current/debug-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/debug-rate-120x36/screens.txt) | PASS execution; FAIL shared UX | D1, D2 | H1–H5, H11–H12 |
| format | [PASS: COMPLETE](modes-c-evidence/current/debug-format-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/debug-format-120x36/screens.txt) | PASS execution; FAIL shared UX | D1, D2 | H1–H5, H11–H12 |
| cancel | [PASS: STOPPED](modes-c-evidence/current/debug-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-c-evidence/current/debug-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX | D1, D2 | H1–H5, H11–H12 |

Human-pause F1 and test-observation submission: [80×24](modes-c-evidence/current/debug-happy-80x24/screens.txt), [120×36](modes-c-evidence/current/debug-happy-120x36/screens.txt).

Enter-on-Wait + cancellation: [80×24](modes-c-evidence/current-wait/debug-cancel-80x24/screens.txt), [120×36](modes-c-evidence/current-wait/debug-cancel-120x36/screens.txt). Execution passes after dismissing H3.

## trace

T1: ordinary human report and view reason tokens are readable; the complete audit preserves its established wire reason field. T2: help explains question, standalone `--`, source text, additional sources and claim/quotation verification. Missing-source input is refused and restored unchanged before a corrected run. The healthy result default is Read.

Handed off: H1 breadcrumb/counts, H2–H5.

| Journey | 80×24 | 120×36 | Contract result | Mode-local fixes | Shared handoffs |
|---|---|---|---|---|---|
| happy | [PASS: COMPLETE](modes-c-evidence/current/trace-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/trace-happy-120x36/screens.txt) | PASS execution; FAIL shared UX | T1, T2 | H1–H5 |
| rate | [PASS: COMPLETE](modes-c-evidence/current/trace-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/trace-rate-120x36/screens.txt) | PASS execution; FAIL shared UX | T1, T2 | H1–H5 |
| format | [PASS: COMPLETE](modes-c-evidence/current/trace-format-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/trace-format-120x36/screens.txt) | PASS execution; FAIL shared UX | T1, T2 | H1–H5 |
| cancel | [PASS: STOPPED](modes-c-evidence/current/trace-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-c-evidence/current/trace-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX | T1, T2 | H1–H5 |
| wrong | [PASS: COMPLETE](modes-c-evidence/current-wrong/trace-wrong-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current-wrong/trace-wrong-120x36/screens.txt) | PASS retention + corrected completion; FAIL clipped repair hint | T1, T2 | H1–H5 |

Enter-on-Wait + cancellation: [80×24](modes-c-evidence/current-wait/trace-cancel-80x24/screens.txt), [120×36](modes-c-evidence/current-wait/trace-cancel-120x36/screens.txt). Execution passes after dismissing H3.

## probe

P1: live predictions, frozen items, decision-tree leaves, dropped checks and inseparable groups resolve UUIDs to numbered explanation/check names. Stable numbering distinguishes equal names; identity still drives lookup. Skipped work uses a count. Existing full audit export stays intact. P2: help explains observation, safety limits and that no physical check runs automatically. The fixture honestly reports that predictions cannot distinguish the explanations; no check is claimed as executed.

Handed off: H1–H3, H5–H6.

| Journey | 80×24 | 120×36 | Contract result | Mode-local fixes | Shared handoffs |
|---|---|---|---|---|---|
| happy | [PASS: COMPLETE](modes-c-evidence/current/probe-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/probe-happy-120x36/screens.txt) | PASS execution; FAIL shared UX | P1, P2 | H1–H3, H5–H6 |
| rate | [PASS: COMPLETE](modes-c-evidence/current/probe-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/probe-rate-120x36/screens.txt) | PASS execution; FAIL shared UX | P1, P2 | H1–H3, H5–H6 |
| format | [PASS: COMPLETE](modes-c-evidence/current/probe-format-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/probe-format-120x36/screens.txt) | PASS execution; FAIL shared UX | P1, P2 | H1–H3, H5–H6 |
| cancel | [PASS: STOPPED](modes-c-evidence/current/probe-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-c-evidence/current/probe-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX | P1, P2 | H1–H3, H5–H6 |

Enter-on-Wait + cancellation: [80×24](modes-c-evidence/current-wait/probe-cancel-80x24/screens.txt), [120×36](modes-c-evidence/current-wait/probe-cancel-120x36/screens.txt). Execution passes after dismissing H3.

## crosscheck

C1: help gives plan-first, standalone `--`, then goal/constraints, and explicitly explains inferred-goal behavior without a separator. The goal-only newcomer case is accepted as a plan and recorded as such rather than called a format refusal. All offline paths already reach completion.

Handed off: H1–H5, H7, H9.

| Journey | 80×24 | 120×36 | Contract result | Mode-local fixes | Shared handoffs |
|---|---|---|---|---|---|
| happy | [PASS: COMPLETE](modes-c-evidence/current/crosscheck-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/crosscheck-happy-120x36/screens.txt) | PASS execution; FAIL shared UX | C1 | H1–H5, H7, H9 |
| rate | [PASS: COMPLETE](modes-c-evidence/current/crosscheck-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/crosscheck-rate-120x36/screens.txt) | PASS execution; FAIL shared UX | C1 | H1–H5, H7, H9 |
| format | [PASS: COMPLETE](modes-c-evidence/current/crosscheck-format-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/crosscheck-format-120x36/screens.txt) | PASS execution; FAIL shared UX | C1 | H1–H5, H7, H9 |
| cancel | [PASS: STOPPED](modes-c-evidence/current/crosscheck-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-c-evidence/current/crosscheck-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX | C1 | H1–H5, H7, H9 |
| wrong | [PASS: COMPLETE](modes-c-evidence/current-wrong/crosscheck-wrong-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current-wrong/crosscheck-wrong-120x36/screens.txt) | PASS supported plan-only execution; FAIL interpretation confirmation | C1 | H1–H5, H7, H9 |

Enter-on-Wait + cancellation: [80×24](modes-c-evidence/current-wait/crosscheck-cancel-80x24/screens.txt), [120×36](modes-c-evidence/current-wait/crosscheck-cancel-120x36/screens.txt). Execution passes after dismissing H3.

## readback

R1: transcript and audit output retain their recap-first contract; the saved document starts with its title and retains the open questions. The original title move was rolled back at the internal report boundary, and a regression test now checks the actual saved artifact. The unchanged `golden_readback` and `readback_reports_complete_with_open_questions` contracts pass. R2: report/view reasons are readable. R3: help explains specification input, `1a 2b`, custom meanings and repeated readback. R4: the offline rewrite preserves backup/retry choices instead of rewriting every chosen passage as record retention; custom readings are preserved. Primary journeys choose three readings and converge. The pause supplement leaves all three open and checks the finished document and fresh resume.

Handed off: H1–H5, H11–H13.

| Journey | 80×24 | 120×36 | Contract result | Mode-local fixes | Shared handoffs |
|---|---|---|---|---|---|
| happy | [PASS: COMPLETE](modes-c-evidence/current/readback-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/readback-happy-120x36/screens.txt) | PASS execution; FAIL shared UX | R1–R4 | H1–H5, H11–H13 |
| rate | [PASS: COMPLETE](modes-c-evidence/current/readback-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/readback-rate-120x36/screens.txt) | PASS execution; FAIL shared UX | R1–R4 | H1–H5, H11–H13 |
| format | [PASS: COMPLETE](modes-c-evidence/current/readback-format-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/readback-format-120x36/screens.txt) | PASS execution; FAIL shared UX | R1–R4 | H1–H5, H11–H13 |
| cancel | [PASS: STOPPED](modes-c-evidence/current/readback-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-c-evidence/current/readback-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX | R1–R4 | H1–H5, H11–H13 |

Human-pause F1 and open-item completion: [80×24](modes-c-evidence/current-open/readback-happy-80x24/screens.txt), [120×36](modes-c-evidence/current-open/readback-happy-120x36/screens.txt).

Enter-on-Wait + cancellation: [80×24](modes-c-evidence/current-wait/readback-cancel-80x24/screens.txt), [120×36](modes-c-evidence/current-wait/readback-cancel-120x36/screens.txt). Execution passes after dismissing H3.

## tune

U1: the report uses readable reason text without backtick-wrapped wire tokens. Engine-generated failure lines also explain the reason without wire tokens or double punctuation, and retain the explicit unverified-champion caveat. U2: help explains literal prompt, standalone `--`, task, variants and held-out verification. The wrong-input run preserves the typed prompt, supplies the missing task and completes. The fixture improves held-out scores from 0.50 to 1.00; this is synthetic fixture evidence, not a measured model improvement.

Handed off: H1–H5, H8, H10.

| Journey | 80×24 | 120×36 | Contract result | Mode-local fixes | Shared handoffs |
|---|---|---|---|---|---|
| happy | [PASS: COMPLETE](modes-c-evidence/current/tune-happy-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/tune-happy-120x36/screens.txt) | PASS execution; FAIL shared UX | U1, U2 | H1–H5, H8, H10 |
| rate | [PASS: COMPLETE](modes-c-evidence/current/tune-rate-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/tune-rate-120x36/screens.txt) | PASS execution; FAIL shared UX | U1, U2 | H1–H5, H8, H10 |
| format | [PASS: COMPLETE](modes-c-evidence/current/tune-format-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current/tune-format-120x36/screens.txt) | PASS execution; FAIL shared UX | U1, U2 | H1–H5, H8, H10 |
| cancel | [PASS: STOPPED](modes-c-evidence/current/tune-cancel-80x24/screens.txt) | [PASS: STOPPED](modes-c-evidence/current/tune-cancel-120x36/screens.txt) | PASS execution; FAIL shared UX | U1, U2 | H1–H5, H8, H10 |
| wrong | [PASS: COMPLETE](modes-c-evidence/current-wrong/tune-wrong-80x24/screens.txt) | [PASS: COMPLETE](modes-c-evidence/current-wrong/tune-wrong-120x36/screens.txt) | PASS retention + corrected completion; FAIL clipped repair hint | U1, U2 | H1–H5, H8, H10 |

Enter-on-Wait + cancellation: [80×24](modes-c-evidence/current-wait/tune-cancel-80x24/screens.txt), [120×36](modes-c-evidence/current-wait/tune-cancel-120x36/screens.txt). Execution passes after dismissing H3.

## Integration recheck

Integration advanced during the first gate's test phase. That owned gate was interrupted (SIGINT, not a completed gate), its log retained, and `origin/integration/v0.9.0-rc1` at `011a8eb0` was merged as `bb4bb4cb`. No shared source was manually edited. The gate was restarted on that merged source. It caught a Readback save-compatibility regression from the title move: the shared parser expected the open-item preamble before the audit heading. That run was stopped, the mode-local audit adapter was corrected, and the original golden assertion was retained. The next complete run caught four compatibility regressions, described below. All four mode-local corrections passed focused rechecks; the final gate runs after those corrections.

The rebuilt merged binary passed another 30 journeys at both sizes: all twelve healthy paths (including F1 at Debug/Readback pauses), six wrong-input paths and twelve Enter-on-Wait/cancel/resume paths. Each retains exactly one inactive contest of the requested mode, a saved export, title-first result documents where available and no stream calls on fresh resume. The merged Wait runs use the driver's recorded Esc recovery, with no external key dispatch. Total recorded acceptance/recheck journeys: **100/100 execution PASS**. Shared UI acceptance remains FAIL; the clipped wrong-input notice, raw diff label, provenance reader, defaults and human-review help defects are still present after the merge.

| Mode | Healthy, both sizes | Enter-on-Wait/cancel/resume, both sizes | Wrong-input recheck |
|---|---|---|---|
| debug | PASS: [80x24](modes-c-evidence/merged-happy/debug-happy-80x24/screens.txt) / [120x36](modes-c-evidence/merged-happy/debug-happy-120x36/screens.txt) | PASS after H3: [80x24](modes-c-evidence/merged-wait/debug-cancel-80x24/screens.txt) / [120x36](modes-c-evidence/merged-wait/debug-cancel-120x36/screens.txt) | Not a structured-input refusal case |
| trace | PASS: [80x24](modes-c-evidence/merged-happy/trace-happy-80x24/screens.txt) / [120x36](modes-c-evidence/merged-happy/trace-happy-120x36/screens.txt) | PASS after H3: [80x24](modes-c-evidence/merged-wait/trace-cancel-80x24/screens.txt) / [120x36](modes-c-evidence/merged-wait/trace-cancel-120x36/screens.txt) | [80x24](modes-c-evidence/merged-wrong/trace-wrong-80x24/screens.txt) / [120x36](modes-c-evidence/merged-wrong/trace-wrong-120x36/screens.txt) |
| probe | PASS: [80x24](modes-c-evidence/merged-happy/probe-happy-80x24/screens.txt) / [120x36](modes-c-evidence/merged-happy/probe-happy-120x36/screens.txt) | PASS after H3: [80x24](modes-c-evidence/merged-wait/probe-cancel-80x24/screens.txt) / [120x36](modes-c-evidence/merged-wait/probe-cancel-120x36/screens.txt) | Not a structured-input refusal case |
| crosscheck | PASS: [80x24](modes-c-evidence/merged-happy/crosscheck-happy-80x24/screens.txt) / [120x36](modes-c-evidence/merged-happy/crosscheck-happy-120x36/screens.txt) | PASS after H3: [80x24](modes-c-evidence/merged-wait/crosscheck-cancel-80x24/screens.txt) / [120x36](modes-c-evidence/merged-wait/crosscheck-cancel-120x36/screens.txt) | [80x24](modes-c-evidence/merged-wrong/crosscheck-wrong-80x24/screens.txt) / [120x36](modes-c-evidence/merged-wrong/crosscheck-wrong-120x36/screens.txt) |
| readback | PASS: [80x24](modes-c-evidence/merged-happy/readback-happy-80x24/screens.txt) / [120x36](modes-c-evidence/merged-happy/readback-happy-120x36/screens.txt) | PASS after H3: [80x24](modes-c-evidence/merged-wait/readback-cancel-80x24/screens.txt) / [120x36](modes-c-evidence/merged-wait/readback-cancel-120x36/screens.txt) | Not a structured-input refusal case |
| tune | PASS: [80x24](modes-c-evidence/merged-happy/tune-happy-80x24/screens.txt) / [120x36](modes-c-evidence/merged-happy/tune-happy-120x36/screens.txt) | PASS after H3: [80x24](modes-c-evidence/merged-wait/tune-cancel-80x24/screens.txt) / [120x36](modes-c-evidence/merged-wait/tune-cancel-120x36/screens.txt) | [80x24](modes-c-evidence/merged-wrong/tune-wrong-80x24/screens.txt) / [120x36](modes-c-evidence/merged-wrong/tune-wrong-120x36/screens.txt) |

Across all 100 acceptance/recheck journeys there are 64 complete and 36 stopped contests, 82 full/partial reader results, 264 written documents, 7,172 numbered captures and 10,328 changed PTY frames. All contests are inactive after resume.

The source pins and binary/provider/driver hashes are recorded in each merged suite’s manifest. The original 70-journey evidence retains its original pins and captures. The Readback/Tune tables above point to the final overrides described below.

## Earlier mode corrections and rechecks

The Readback audit compatibility correction and Tune failure-line fix are pinned at `77172000`. Both complete eight-case matrices were rerun (two geometries × healthy / one-member rate limit / one-member bad format / cancellation), plus two Readback open-item/help/save/resume journeys. All **18/18 final mode rechecks passed**. The Readback and Tune primary tables above link these latest captures; other modes’ code did not change. The final open-item document is compact, starts with its title and explicitly retains three unanswered questions.

One 80-column Readback cancellation attempt stopped at the harness’s exit assertion, which sampled `pane_dead_status` immediately after quit telemetry without waiting for process termination. That failed observation is retained in [exit-observation-before](modes-c-evidence/exit-observation-before/readback-cancel-80x24/screens.txt), not counted as acceptance. The driver now waits for the actual dead pane before requiring exit status zero; a regression test proves quit telemetry alone is insufficient. The exact journey passed when rerun, including a recorded exit status `0` and fresh resume. [Override metadata](modes-c-evidence/postfix/overrides.json) identifies that driver-only retry; all other final captures retain their original driver pin. No application test or exit-code assertion was relaxed.

Historical accepted journeys/rechecks before the canonical final replay: **118/118 execution PASS**, with 78 complete and 40 stopped contests, 98 full/partial readers, 314 written documents, 8,631 numbered captures and 12,519 changed PTY frames. The accepted frame scans contain no raw JSON objects. Earlier diagnostic runs, the failed exit observation and the two interrupted gates are excluded from that acceptance count and retained separately.

## Compatibility gate corrections

A completed diagnostic gate on `77172000` passed format/Clippy and ran 405 test targets: 3,113 passed, four failed. The four original assertions were retained and now pass focused checks:

- Trace’s `assembly_exhaustion_preserves_the_locked_ledger_and_export` requires the complete audit’s `Result: judge_failed` field. Ordinary human reports still explain the reason; only detailed audit output retains the wire field.
- `checked_in_audit_covers_the_runtime_help_inventory` counted the new Tune formatting helper as a terminal-state writer. The formatter and its test now live in Tune’s exporter, rather than its state router. The checked-in help inventory is unchanged; `audit.py --check` matches 737 sites to 687 approved contracts.
- `readback_reports_complete_with_open_questions` requires the recap to lead the transcript. That internal layout is restored. The title-first assertion now checks the actual saved-document API, where the title belongs.
- `probe_check_precedes_its_result_rows` requires an identifiable check row before outcome rows. The view retains that lowercase check label while resolving the UUID to a numbered name; both mode-owned snapshots retain all evidence.

The final replay also presses the reader’s selected Enter action after paging, rather than using Esc to leave it. The earlier recordings retain their original key dispatches.

## Canonical final replay

After all four compatibility corrections, integration `da4339c2` (including Mode B) was merged as `9b0b2ad6` before the final gate. The six per-mode journey tables and top handoff links now point to this source’s final replay. Private executable copies keep application/provider hashes fixed while Cargo builds the gate; every final suite’s manifest matches those immutable copies.

**68/68 final journeys passed execution:** 48 primary journeys, six newcomer-input cases, two Readback open-item/help cases and twelve Enter-on-Wait/cancel/resume probes. Every case records actual process exit status `0`, preserves exactly one inactive contest of the requested mode and starts no provider stream on fresh resume. All available readers were paged to the bottom and left with their selected Enter action. Ordinary preselected menu/admission choices also use Enter. The twelve Wait probes retain the refusal and the labelled Esc recovery (H3), rather than treating empty Enter as working.

The final suite contains 44 complete and 24 stopped contests, 56 full/partial readers, 180 written documents, 4,841 numbered captures and 6,830 changed PTY frames. Frame scans found no raw JSON objects.

These final captures supersede the earlier mode-table links; all 118 earlier successful execution checks, six initial diagnostic cases, one failed exit observation and gate diagnostics remain separately pinned. This distinguishes functional journey checks from UI acceptance, which still fails the shared handoffs above.

## Fix tests and validation

- Report reasons: existing Debug/Trace/Readback/Tune export tests gained explicit readable-text and no-wire-token assertions. Three new live-view tests cover settled reasons. Audit evidence and winning prompt bytes remain asserted.
- Readback title: `open_items_follow_the_document_title` checks title-first saved artifacts from both report variants while retaining the open question/specification and recap-first transcript/audit contract. The unchanged CLI `golden_readback` and TUI `readback_reports_complete_with_open_questions` checks pass.
- Probe: both existing viewport snapshots now require numbered explanation/check names rather than UUIDs; their full evidence remains visible. Added assertions require explanation text and reject raw cell UUIDs. Duplicate “Read indicator” checks have distinct numbered labels in both snapshots. All six Probe tests pass.
- Help: `structured_mode_help_explains_material_and_next_steps` checks the separator, Debug observations, Readback choices/custom meanings, physical-test caveat and Crosscheck example. Passed.
- Offline Readback: `rewrites_preserve_each_selected_meaning` checks retention, backup and retry meanings plus a custom human reading. Passed through the CLI example test target.
- Tune failure lines: `failure_explains_the_stop_without_claiming_verified_scores` checks judge failure, unavailable holdout and insufficient cases, without changing success results or stored reason identities. Passed.
- Focused exports: 8 passed. Debug/Readback/Trace views: 12 passed. Review-kit Python utilities, replay and exit-observation tests: 13 passed. The final Tune workflow suite passed all 13 tests. No existing assertion was removed or relaxed; the two Probe snapshots record the intentional presentation change.

## Reproduce

Use the assigned private target directory, build once with `squad-tui/review-state`, then run the driver with the CLI and mock provider from that build. The provider already has completion contracts for all six modes; no real-provider fallback was added.

```sh
CARGO_TARGET_DIR="$HOME/squad-targets/modes-c" CARGO_BUILD_JOBS=8 \
  cargo build -p squad-cli --features squad-tui/review-state --bin squad --example mock_openrouter
sudo -n unshare --net -- bash -c '
  ip link set lo up
  exec setpriv --reuid="$1" --regid="$2" --init-groups \
    python3 scripts/review-kit/v2/modes_c.py --binary "$3" --provider "$4" --output "$5" --workers 3
' modes-c "$(id -u)" "$(id -g)" /absolute/path/to/squad /absolute/path/to/mock_openrouter /new/run/directory
python3 scripts/review-kit/v2/pack_modes_c.py /new/run/directory /new/evidence/directory
```

For newcomer input add `--modes trace tune crosscheck --cases wrong`; for pending help/open items add `--modes debug readback --cases happy --pending-help --leave-open`; for Wait probes add `--cases cancel --wait-enter`. Both geometries are the default. Run in a new directory each time.

## Final workspace gate

**PASS (exit 0):** format and Clippy passed; the complete workspace run finished all 406 test targets with **3,121 passed, zero failed and 16 ignored by their existing definitions**. All four earlier compatibility failures pass in this run. No test assertion or timeout was weakened.

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The exact command ran with `CARGO_TARGET_DIR=/home/shoemoney/squad-targets/modes-c` and `CARGO_BUILD_JOBS=8`. Gate source: `9b0b2ad6ef661b052a050d940a24638436731195`, after merging integration `da4339c2`. Later changes are report/evidence only. [Gate metadata](modes-c-evidence/validation/gate-final.json) and [complete compressed log](modes-c-evidence/validation/gate-final.log.gz) retain the result. The two interrupted runs and completed compatibility-failure run are retained separately; none is presented as a passing gate.

The assigned target directory and private review-binary copies were removed after the gate and recordings completed. The branch is pushed. Functional execution and the Rust gate pass; shared UI acceptance remains failed for the handoffs at the top.

unverified
