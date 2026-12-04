# Squad — blind terminal review C

Reviewed December 3, 2026 (captures extend into December 4 UTC). The free guided path reaches a saved, readable PRD. Safe defaults, contextual setup help, preserved drafts and cancellation work well. The most consequential gaps are ambiguous daily-budget scope, help/details opening the wrong context, and result menus encouraging more work before reading the completed result. No application changes were made.

## How I looked

- **Subject:** `27ff83336009aaf4f51fd0df78f2e5a6be8eebb5`, matching `origin/release-1.0.0` at review start. Branch: `review/v1.0.0-tui-blind-c`. The binary identifies itself as `squad 0.9.0-beta.1`, built `2026-12-04T05:32:59Z`, target `x86_64-unknown-linux-gnu`. The README also describes the beta; the release-branch name does not establish a 1.0 binary version.
- **Build:** dev4; `free -g` showed 30 GiB total and 26 GiB available; the filesystem had about 1.7 TiB available. Built the application once with `CARGO_TARGET_DIR=/var/tmp/squad-blind-c-build cargo build --release -p squad-cli` (passed in 2m37s). Subsequently built only the fixture example with the same target directory, `cargo build --release -p squad-cli --example mock_openrouter` (passed in 2m04s). Builds were sequential. The entire disposable build folder was deleted afterward.
- **Real terminal:** xterm 407, DejaVu Sans Mono 12, existing X11 desktop `DISPLAY=:1`, driven and captured through CUA Driver 0.51.0. No browser or desktop session was started. Terminal client sizes were 120×36 (1204×688 pixels) and 80×24 (804×460 pixels); `stty size` confirmed 24×80. Tested dark background `#101418` with `--theme dark` and white background with `--theme light`, at both sizes. Later terminal launches explicitly used `-u8`. Resized during setup, help, model selection, reading and active work.
- **Reading boundary:** read the repository README and app screens/help first. Did not read application implementation, tests, changelog, earlier reviews or report contents. After neither README nor help supplied an executable offline command, inspected fixture startup material in `scripts/` and test-support folders. One bounded lookup also touched the `mock_openrouter` example launcher to locate fixture CLI flags; this is a narrow departure from the requested folder boundary, not an application-code review.
- **Credential isolation:** each app launcher used `env -i`, a new empty `HOME`, and an explicitly empty, owned `--env-file`, preventing project/user credential discovery. Only dummy strings were entered. All provider URLs pointed to loopback. No real key was sought and no real provider was called.
- **Offline route:** initially tried `python3 scripts/demo/provider.py --port 18791`. Its catalog lacks the setup wizard's built-in candidates. Switched to the compiled `mock_openrouter --scenario wizard-paid --members 4 --port 18791 --delay-ms 100`, which supports first-run setup and the guided chain. Later used a loopback-only Python proxy on 18791 with the fixture on 18792: it retained the wizard's `/models` catalog while forwarding other routes to `slow` (15000 ms), `auth-401`, `server-500`, then `wizard-paid`. This kept roster availability stable while testing request failures. Synthetic receipts and prose are not live-provider accuracy evidence.
- **Settings exercised:** default $150 limit initially; free roster Super/Ultra/Nano; paid Cheap/Mid/Premium presets; paid Haiku/Neon/Sol roster; one-round two-member Debate; then `SQUAD_DAILY_MAX_USD=0.0001` and `SQUAD_DEBATE_CONFIRM_USD=0.00001` to test refusal. The protected action did not start when Enter was pressed on the refusal's default.
- **Coverage:** first launch, empty and rejected key, setup help/exit, free scan and model picker, complete free Tournament → Blow it up → Patch → Negative Nancy → PRD chain, PRD reader/details, Debate refusal and successful two-member Debate, command palette, help index/filter, transcript search, mode autocomplete, wrong commands/keys, in-progress cancellation, HTTP 401/500, budget refusal, rename, quit/resume and deletion from another room. Captures are original CUA window PNGs, not reconstructed PTY images.

### Review-environment contamination

Captures 01–33 include preliminary setup and diagnostics. Background CUA input reported `mpx_uinput`; unique launcher commands also produced root-owned app processes on `tty1` against the same disposable home. Root-owned directories caused permission/storage errors ([16](captures/16-fixture-scan-choice.png), [17](captures/17-storage-failure.png), [33](captures/33-free-scan-working.png)). These errors are **excluded from product findings and scores**. The Python fixture's missing-model result ([10](captures/10-free-scan.png)) is also excluded.

Foreground CUA input refused with `foreground_unavailable`, saying no active window could be verified; listing and retrying did not repair it. The duplicate review process was terminated, its console shell temporarily stopped, and the substantive review restarted with empty `home-c` at capture 34. Its session directories remained owned by the reviewing user. After all input, the console input queue was flushed and that shell resumed, verified `Ss+`. All review app/fixture/proxy processes, disposable homes/build output, and six generated root-level Markdown exports were removed. The existing browser was left alone. The suspected console-input mechanism is an environmental inference, not a Squad defect.

## Scores

Scores apply only to the observed surfaces. They do not grade real-model answer quality, live billing or unseen modes.

| Criterion | /10 | Evidence and reason |
|---|---:|---|
| 1. First minute | **7** | The room explains inputs, output and free cost well ([39](captures/39-save-open.png)). Before that, the stranger meets a mandatory key screen without an explanation of the contest or a usable demo entry ([140](captures/140-fresh-key-setup-light.png)); see F8. |
| 2. Never guess | **7** | Guided choices have visible keys, selection and exits, and deletion defaults to Keep ([134](captures/134-delete-other-confirm.png)). The sole-session deletion dead end lacks a create-room route ([129](captures/129-delete-session.png)); failures use recipes instead of selected actions ([115](captures/115-auth-failed-settled.png)). Defaults are generally indicated by selection, not labelled “recommended”; see F3/F6/F10. |
| 3. Money | **7** | Sample token counts, fees and selected-model costs are explicit ([95](captures/95-premium-preset.png)). The cap refuses dispatch and default Enter preserves the draft ([125](captures/125-budget-refusal.png), [127](captures/127-budget-default-enter.png)). “Daily” scope is revealed as per-session in palette help, not the main setup text ([87](captures/87-models-palette.png)); small amounts are rounded to $0.00 in the header; see F1/F7. Live estimate closeness is unscored. |
| 4. Setup words | **8** | Key save timing/path and rejected-key recovery are clear ([141](captures/141-bad-key-check.png), [142](captures/142-bad-key-help.png)); quitting confirms nothing was saved ([144](captures/144-setup-exit.png)). Model selection introduces “Strict ballot JSON,” “full catalog proof incomplete” and “contest-chain evidence” without plain inline explanations ([37](captures/37-free-model-picker.png)); see F9. |
| 5. Help inside the app | **6** | Setup/mode help is useful and preserves state. F1 in Sessions, deletion and transcript search opens underlying task/mode help ([76](captures/76-session-help.png), [83](captures/83-search-help.png), [130](captures/130-delete-help.png)); see F2. Reader help buries reading controls beneath action-menu options ([62](captures/62-reader-help.png)); see F5. |
| 6. Reading results | **7** | Champion and placement are visible ([47](captures/47-voting-choice.png), [82](captures/82-search-match.png)); the PRD has structured headings and navigation at both sizes ([61](captures/61-prd-reader.png), [64](captures/64-reader-large.png)). Completion text refers to invisible evidence “below,” and Debate hides Read the result under More actions while selecting another task ([104](captures/104-debate-finished.png), [109](captures/109-debate-more-actions.png)); see F4. |
| 7. Trouble | **6** | Bad-key setup is plain, cancellation stays in the room, and hard budget refusal is safe ([141](captures/141-bad-key-check.png), [113](captures/113-cancel-active.png), [125](captures/125-budget-refusal.png)). Runtime failures omit explicit charge/save status; F7 opens unrelated saved material, and the three-member Debate refusal suggests adding members ([115](captures/115-auth-failed-settled.png), [116](captures/116-failure-details.png), [99](captures/99-debate-command.png)); see F2/F3. |
| 8. Looks and feel | **8** | Both themes are legible, resizing preserves navigation, and content generally fits 80×24. Repeated small square border glyphs make setup/help look broken in this xterm, and long footer notices truncate ([140](captures/140-fresh-key-setup-light.png), [127](captures/127-budget-default-enter.png)); see F11. No motion-quality score beyond the observed waiting indicator. |
| 9. Fast hands | **8** | Ctrl+P filtering, direct mode commands, reader navigation and cancellation are efficient ([74](captures/74-palette-session-filter.png), [98](captures/98-switch-mode-menu.png), [113](captures/113-cancel-active.png)). “Models” opens F8 details while `/models` inserts a command requiring another Enter; rename/delete retain a footer describing list navigation instead of the active editor/confirmation ([88](captures/88-models-open.png), [90](captures/90-models-insert.png), [77](captures/77-rename-session.png)); see F6/F10. |

## Findings, most serious first

### F1 — “Daily limit” does not disclose its session boundary where it matters

**Screen / experience:** setup says “Daily budget: $150.00.” The room and refusal also use daily language. Only the Models palette description explicitly says the budget is per session, not the whole OpenRouter account. A person could reasonably mistake the setup number for an account-wide daily ceiling. A new room showed a fresh counter after the previous room had reached the deliberately tiny cap. This is a disclosure finding, not proof that the per-session guard can be bypassed.

**Captures:** [35 setup](captures/35-clean-scan-choice.png), [87 scope disclosure](captures/87-models-palette.png), [121 reached limit](captures/121-low-cap-start.png), [132 new room](captures/132-new-room.png).

**Check a fix:** show “per session” alongside the limit in setup, room and approvals; create two rooms on the same day and confirm their accounting boundaries are explained before spending. Preserve the observed safe refusal behavior.

### F2 — Help and details can describe a different screen or event

**Screen / experience:** F1 in Sessions gives “Choose a task”; during deletion from a tournament draft it gives “Tournament mode”; in transcript search it again gives task help. After the HTTP 401 notice advertises F7 details, F7 displays old “Negative Nancy: using the saved plan…” material rather than that failure. A newcomer cannot trust the most visible help key to answer the current question.

**Captures:** [75 picker](captures/75-session-picker.png) → [76 wrong help](captures/76-session-help.png); [82 search](captures/82-search-match.png) → [83 wrong help](captures/83-search-help.png); [129 deletion refusal](captures/129-delete-session.png) → [130 wrong help](captures/130-delete-help.png); [115 failed reply](captures/115-auth-failed-settled.png) → [116 stale details](captures/116-failure-details.png).

**Check a fix:** with a guided menu underneath each overlay, press F1 in Sessions, rename, delete and search. Each topic must name and explain that overlay. Trigger a new provider error, press its advertised F7 action without changing selection, and confirm that exact error/call is shown.

### F3 — Runtime repair advice can be wrong or leave the person assembling a procedure

**Screen / experience:** `$debate` with three selected models says “The command is not supported here,” then “requires exactly two distinct debaters” and “Use /models to add members.” Adding members does not repair this roster. HTTP 401/500 failures instead require “F6, then ↑/↓ to this reply, then t”; there is no selected Retry / Change key / Choose model action. They do not explicitly say whether this failed attempt was charged or whether its input/result was retained. The room's rounded total cannot answer that precisely.

**Captures:** [99 Debate refusal](captures/99-debate-command.png), [101 refusal help](captures/101-debate-refusal-help.png), [115 HTTP 401](captures/115-auth-failed-settled.png), [119 HTTP 500](captures/119-server-error-settled.png).

**Check a fix:** try Debate with one, two and three selected members; advice must fit each case and offer selection of exactly two. For rejected credentials/server errors, expose labelled repair choices, a safe default and exit, plus explicit saved/charged/unknown status consistent with the ledger. Do not claim zero charges without supporting evidence.

### F4 — “Read … below” points to content absent from the completion screen

**Screen / experience:** PRD completion asks me to review structure checks “below,” but shows next actions. Debate says the result and supporting evidence are below, while the visible default is the potentially paid “Write the PRD”; Read the result is hidden under More actions. I had to expand the menu to discover the reader. The reader itself is useful once reached.

**Captures:** [60 PRD completion](captures/60-prd-finished.png), [104 Debate completion](captures/104-debate-finished.png), [109 expanded menu](captures/109-debate-more-actions.png), [110 reader](captures/110-debate-reader.png), [65 actual checks](captures/65-reader-checks.png).

**Check a fix:** finish both modes at both sizes. Any promise of visible evidence must point to an actual visible section or a named Read action. Make reading the completed result readily available before prompting for additional generation.

### F5 — Reader help starts with actions that belong to another view

**Screen / experience:** F1 while reading the PRD begins with a blank “What can I do here?” followed by ten action-menu entries, including generating more work and reading the PRD I am already reading. At 80×24, the explanation of reader movement is pushed to the bottom and local keys require another page.

**Captures:** [62 small help](captures/62-reader-help.png), [63 large help](captures/63-reader-help-large.png).

**Check a fix:** open reader help at 80×24; scrolling, details toggle, position/end indicator and return-to-menu controls should be the first visible instructions. Separate menu-only actions from controls that act in the reader.

### F6 — Deleting the only session gives no usable route to create another

**Screen / experience:** d says “Cannot delete the currently open session. Switch to another session first.” There is only one row, and the picker offers no New session action. I used the README's quit-and-run-bare-`squad` behavior to create another room, then returned and deleted the original. The eventual confirmation is good: Keep is selected and file consequences are explicit.

**Captures:** [129 sole-session dead end](captures/129-delete-session.png), [133 two rooms](captures/133-two-sessions.png), [134 safe confirmation](captures/134-delete-other-confirm.png), [138 deletion success](captures/138-deleted-session.png).

**Check a fix:** start with one saved session, press d, and provide a labelled create/switch/close-and-manage route plus a way back. Complete deletion without requiring undisclosed knowledge from outside the picker.

### F7 — Small monetary amounts disappear behind $0.00 rounding

**Screen / experience:** the paid room header shows $0.00 spent while remaining funds show $149.99; Sessions later exposes $0.0012. With the deliberately sub-cent limit, the header shows a $0.00 limit and `DAILY_MAX_REACHED`; the refusal eventually reveals $0.000100 among six-decimal diagnostics. The hard guard works, but the main numbers obscure why it fired.

**Captures:** [102 rounded header](captures/102-return-draft.png), [128 precise session total](captures/128-sessions-from-draft.png), [121 rounded cap](captures/121-low-cap-start.png), [126 refusal](captures/126-budget-refusal-small.png).

**Check a fix:** use small paid receipts and sub-cent limits. Display enough precision, or “under $0.01,” to distinguish a nonzero amount from zero and explain the refusal with consistent units. Real-provider estimate accuracy remains outside this review.

### F8 — No executable no-key trial is discoverable before the key gate

**Screen / experience:** README repeatedly labels demos synthetic, but supplies no direct offline launch command. CLI help lists no demo/offline entry. The first app screen asks for an OpenRouter key and links key creation. A person cannot try the advertised experience without either a key or developer fixture knowledge; the app's purpose is explained more fully only after setup.

**Captures:** [01 CLI help tail](captures/01-cli-help.png), [140 first-run key gate](captures/140-fresh-key-setup-light.png), [39 later explanation](captures/39-save-open.png). The full README and CLI help were read; the help PNG alone shows only its terminal-visible tail.

**Check a fix:** give a stranger only the README and binary, without credentials. They should discover and run a clearly synthetic demo with a copyable command or visible action, or be plainly told that the supplied demo is developer-only and how to reach it.

### F9 — Model setup uses implementation vocabulary for confidence claims

**Screen / experience:** free selection shows “Strict ballot JSON and labels passed” and says judge proof is “incomplete (contest-chain evidence only).” Help defines proven/ready more usefully, but the inline language asks a newcomer to understand contracts and test evidence to judge their roster. Key-save explanations are much clearer than this part of setup.

**Captures:** [37 picker](captures/37-free-model-picker.png), [38 help](captures/38-model-help.png), [96 paid picker](captures/96-paid-picker-small.png).

**Check a fix:** describe the practical meaning and limits in plain words (“passed a short ranking check,” for example), with technical evidence available separately. Keep pricing, selection and save behavior visible at 80×24.

### F10 — Some shortcuts and footers require learning view-specific exceptions

**Screen / experience:** palette “Models” runs F8 identity/usage details; `/models` inserts text and needs another Enter to choose the team. Rename's inner text says Enter saves, while its bottom footer still says Enter switch / r rename / d delete. Deletion also inherits that list footer. Help filtering for “session” first selects a general guided-menu topic without showing matching text. These are survivable, but slow down keyboard exploration. Most selected defaults also lack an explicit recommendation label required by this rubric.

**Captures:** [87 palette](captures/87-models-palette.png), [88 details](captures/88-models-open.png), [90 inserted command](captures/90-models-insert.png), [77 rename](captures/77-rename-session.png), [136 deletion footer](captures/136-delete-complete.png), [70 help filter](captures/70-help-filter.png).

**Check a fix:** label model details and team selection distinctly; make editor/confirmation footers describe their current keys; prioritize exact topic-title search matches or show why results match. Walk every default and explicitly identify the recommended choice where a recommendation exists.

### F11 — Border glyphs and long notices look uneven in the tested xterm

**Screen / experience:** setup/help borders appear as repeated tiny squares, while other panels draw line segments. This persists with explicit `-u8`; a plain Unicode border probe renders recognizable corners/lines in the same terminal. Long outcome/footer notices truncate, sometimes repeating Esc actions. Text remains usable, and neither theme produced an unreadable main selection. Font/terminal attribution is unresolved; this is an observed compatibility issue, not a diagnosed source bug.

**Captures:** [140 light setup](captures/140-fresh-key-setup-light.png), [112 dark help](captures/112-resize-active.png), [29 terminal probe](captures/29-unicode-probe.png), [127 truncated notice](captures/127-budget-default-enter.png), [115 repeated footer actions](captures/115-auth-failed-settled.png).

**Check a fix:** reproduce in xterm 407 with DejaVu Sans Mono 12, UTF-8, both themes and sizes. Verify borders or a clean fallback, and reserve space for the current notice and exit/control hints without clipping.

## Where I had to guess or use outside knowledge

1. How to run the synthetic experience without a key: required the explicitly permitted fixture fallback, not discoverable app guidance.
2. Why Sessions/search help described the start menu, and why a new error's F7 action showed an old chain step.
3. Where the promised result/checks “below” were: eventually found More actions → Read the result and the PRD reader.
4. How to satisfy “switch to another session” when the only session was open: used the README's bare-launch versus resume distinction.
5. Whether “daily” meant the account or a room: found the per-session qualification in the Models palette description.
6. How to repair a three-member Debate after being told to add members: inferred selecting exactly two, then successfully used `@haiku @neon $debate ...`.

Wrong `/banana`, Ctrl+A in rename, and y in the arrow-driven deletion confirmation did not unexpectedly approve spending or delete data. Ctrl+U cleared rename as advertised. Setup quit and deletion had safe defaults; idle quit printed resume/new-session commands. The draft-quit confirmation was observed with Keep editing selected; that particular disposable draft was subsequently discarded by closing the owned terminal, so its y path was not verified.

## Limits and unreached parts

- No live provider, real key, live account credit, live estimate-versus-invoice comparison, provider availability, or realistic answer quality was tested. Synthetic `SOURCE_...` and `CURRENT_TURN_...` prose is fixture content, not a model-quality defect. No scores are assigned to these unseen properties.
- Completed the free five-stage chain and an unjudged two-member paid-fixture Debate. Did not complete a paid five-stage chain or inspect its whole-path approval screen; the deliberately low-budget attempt was refused first. No conclusion about live whole-path estimate accuracy follows.
- Did not inspect every participant's full tournament entry/ballot export or a judged Debate verdict. The winner/placements were observed, but full winner-rationale discoverability is not scored independently.
- Remaining modes were browsed in menus/autocomplete, not all executed. Expert-mode offer and help were viewed; comprehensive expert-mode parity, accessibility/screen-reader behavior and other terminal emulators were not tested.
- Captured every observed stable screen/decision during the recorded interactions; the 143 PNGs are not an exhaustive frame-by-frame record of asynchronous phases. For example, Negative Nancy's completion transitioned before a separate stable completion-menu capture; its next-stage preview and retained result were observed.
- Preliminary storage failures and Python-fixture missing-model errors were environment/fixture-contaminated and excluded, as described above. The application source and tests were not changed or run as verification.

**Verification:** application build passed; free guided completion, reader, rename/resume/deletion, cancellation, simulated errors and budget default behavior were observed in native terminal captures. Build directory and temporary runtime were removed. Findings are UI observations with the limits above, not source-level diagnoses.
