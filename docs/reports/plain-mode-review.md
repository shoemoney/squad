# Independent plain-mode review

Tested 2026-12-03 on wick, macOS. **24 of 35 acceptance journeys passed. Do not release this as equivalent access to the full-screen app.** The Enter-only planning chain does produce a saved PRD, budget refusal holds, and interrupted work resumes. Missing decisions, failed input recovery, ambiguous setup and document rendering prevent an unqualified accessibility recommendation.

## Provenance and independence

- Source commit: `fb8c4763c9352e8d20d15a2871cee606715ab1f4`.
- Release binary SHA-256: `0ce3698bf7bab8b70885fb1b2fa0b13fb96dc299318ba29b29c371ed8c6b1e86`.
- Build: `cargo build --release -p squad-cli -j 10 --target-dir /Users/shoemoney/squad-targets/plain-review`. One successful release build; every application launch, including comparisons and pipes, used that binary. The separate fixture example was built in the same target directory with the dev profile. Build completed successfully; Cargo warned about redundant package homepage metadata.
- The binary hash was checked again before removing `~/squad-targets/plain-review` at the end. Only processes started for this review were stopped. No existing service was stopped. See [cleanup](plain-mode-review-evidence/cleanup-target.txt).
- Read the README plain-mode section, the fixture guide and the binary's [help](plain-mode-review-evidence/plain-help.txt). Did not read branch reports, test implementations, application implementations or commit messages to guide the tests. No real credential files or `.env` files were read. No real provider calls were made.
- The report was written once, after testing. No application code was changed.

## Method and reproduction conventions

Each new journey started with a new temporary HOME, empty working directory and separate data directory. Explicit resume/list journeys intentionally reused only their own state. Child environments were cleared and allowlisted: fixture-provided loopback endpoint and synthetic credentials/models, HOME, PATH, TERM, NO_COLOR and declared test overrides. Normal launches used an explicitly created, initially empty `empty.env` outside the working directory. The initial driver used `/dev/null`; its attempted setup save failed because that is not a regular file. Those exploratory `no-key`/`paid-first` saves are harness artifacts, not product findings; setup was repeated successfully with owned writable paths.

Plain interaction used a controlling PTY, 80 columns by 24 rows, `TERM=dumb`, `NO_COLOR=1`, ordinary canonical terminal input. Output was saved as raw UTF-8 `.output.txt` bytes, including CR/LF, terminal echo and any controls. `.input.txt` files record launch parameters and each exact write as JSON strings: `\n` means Enter, `\u0003` means Ctrl+C. No shell interpreted task text. Full-screen comparisons used the same release binary, fixture and geometry, with `TERM=xterm-256color`; raw escape output is retained separately. Derived `.screen.txt` files are approximate terminal reconstructions; wide glyph placement may differ. Raw captures are authoritative.

Evidence is under [plain-mode-review-evidence](plain-mode-review-evidence/). The two capture drivers and journey drivers are retained as `driver-*.txt`. To replay them, copy the chosen text file to a temporary `.py`, rebuild the recorded binary and fixture into the recorded target directory, and run the capture server from the repository root. Driver 2 listens on loopback port 18750. POST each JSON launch object from an input log, then its `send` strings in order, waiting for the displayed question before sending a response. Fixture instances are created by scenario and export fresh ports; do not reuse the captured ports. Use `key:false, setup:true` for first-run setup. `args:["--plain","--no-ping"]` skips startup checks where specified. Defaults are scenario `happy`, a synthetic key, fixture roster and a $200 synthetic daily limit. The fixture executable is `debug/examples/mock_openrouter`; it never contacts a provider. The application executable is `release/squad`.

For the short reproductions below, **E** means an empty line, **wait** means wait for the next printed question, and quoted lines are typed literally, followed by Enter. Scenario and overrides are part of each reproduction. Every reproduction begins from a fresh HOME unless it explicitly says resume. Full exact streams, including repeated Enter presses, are in the named input logs.

The auditory review was sequential and text-only. [Speech ledger](plain-mode-review-evidence/speech-line-ledger.txt) projects each output line into spoken words, including punctuation; [screen assessments](plain-mode-review-evidence/screen-auditory-assessments.txt) assess all 851 captured plain prompt/tail blocks, including repeats. These are projected utterances, not recordings or measurements from a speech synthesizer. Actual pronunciation depends on punctuation settings. No claim of real screen-reader usability is made.

## Journey verdicts

A pass means the named outcome or safety check completed. It does **not** waive findings in other decisions or certify the whole product. The three parity rows require matching decisions/defaults/information; the reader and recovery rows explicitly require usability, rather than merely a saved file. Exploratory attempts and individual invalid inputs are not counted as separate journeys.

| # | Journey | Verdict and observed outcome | Primary evidence stem |
|---|---|---|---|
| 1 | No key, Enter leaves setup | PASS; exits 0 without a key echo | `no-key-enter` |
| 2 | First run with fixture key | PASS; new session and mode choice open | `chain` |
| 3 | Free setup | FAIL; saves, but duplicate option IDs and a different default roster from full-screen | `free-setup` |
| 4 | Paid setup | FAIL; saves by Enter, but no per-model price information and ambiguous IDs | `paid-complete`, `paid-setup-clean` |
| 5 | Enter-only Tournament → Blow it up → Patch → Negative Nancy → PRD | PASS; all steps completed and PRD saved; rendering/action-order findings remain | `chain` |
| 6 | Forge | PASS; winning fusion saved; spoken table finding remains | `mode-forge` |
| 7 | Tune | PASS; material supplied, held-out result and winning prompt saved | `complete-tune` |
| 8 | Forecast | PASS; pooled 55% result saved | `mode-forecast` |
| 9 | Decide | PASS; winner saved; table finding remains | `mode-decide` |
| 10 | Negotiate | PASS; hypothetical playbook saved | `mode-negotiate` |
| 11 | Readback, human continuation | PASS; Enter preserves three open questions and saves; default wording is misleading | `mode-readback` |
| 12 | Debug, explicit human answer | PASS; `O1 resolver returned no address` reaches isolated result | `debug` |
| 13 | Trace | PASS; supplied source and claim ledger saved | `complete-trace` |
| 14 | Rank | PASS; semicolon-separated items accepted and ranking saved | `complete-rank` |
| 15 | Debate, answer-pair selection | PASS; chosen pair completes; choices omit the answers being selected | `complete-debate` |
| 16 | Grill, lead selection | PASS; selected lead completes revision | `complete-grill` |
| 17 | Census, human continuation | PASS; Enter continues saved plan through pass 2 | `complete-census` |
| 18 | Crosscheck | PASS; source material accepted and coverage report saved | `complete-crosscheck` |
| 19 | Survey | PASS; complete participation result saved | `mode-survey` |
| 20 | Probe | PASS; saved decision tree says no checks performed | `mode-probe` |
| 21 | Budget refusal | PASS; $0.01 limit refuses the roughly $10.37 reservation, Enter retries without authorizing excess work; zero-limit startup also refuses | `budget-work`, `budget` |
| 22 | Failed member and recovery | PASS; member0 fails, healthy member1 becomes available as the default Grill lead, work completes and exclusion is disclosed; Survey also saves a reduced-participation result | `failover-grill`, `failure` |
| 23 | Ctrl+C mid-run, then resume | PASS; exits 130, same room resumes to completed Survey | `interrupt`, `interrupt-resume` |
| 24 | List and resume sessions | PASS; empty list, existing room list and Enter resume work | `sessions-empty`, `sessions-existing` |
| 25 | Long result: more, section skip, done | FAIL; navigation works but a single 32,029-character paragraph defeats listening chunks | `long-reader` |
| 26 | Cancel at prompt families | FAIL; cancellation exits safely, but Back abandons several current steps instead of returning one step | `cancel-*`, `cancel-corrected-*` |
| 27 | Invalid-input matrix | FAIL; ordinary menus reject invalid options, but invalid Debug answers terminate the app | `validation-*`, `invalid-answer-*` |
| 28 | Plain pipes, with and without --plain | PASS; four paired cases have identical stdout, stderr and exits | `pipe-outcomes` |
| 29 | Full-screen guided-chain parity | FAIL; participant choice and room/chat decisions missing, extra approval/reader stops | `fullscreen-plan`, `chain` |
| 30 | Full-screen setup parity | FAIL; defaults, model details, prices and key-check flow differ | `fullscreen-setup`, `free-setup`, `paid-complete` |
| 31 | Full-screen Debug parity | FAIL; Enter's unknown-result consequence is explicit only in full-screen; stop/input controls differ | `fullscreen-debug`, `debug`, `validation-human` |
| 32 | Ordinary chat | FAIL; neither Just chat nor addressed room input is accepted at mode choice | `chat-missing` |
| 33 | Very long input and recovery | FAIL; 2,048 characters fill terminal input, bells replace errors and quit cannot be read; Ctrl+C recovers | `fuzz-navigation` |
| 34 | Pasted task plus blank line | FAIL; queued blank line approves work without a separate answer after the quote | `paste-approval` |
| 35 | Direct PRD on human-steps fixture | PASS; saved PRD; this fixture run did not request a PRD intervention | `prd-human` |

All 19 modes were exercised to a saved result, plus Patch. Early `mode-tune`, `mode-trace`, `mode-rank`, `mode-debate`, `mode-grill` and `mode-crosscheck` exploratory runs stopped before all their prompts; the `complete-*` runs supersede them. They are retained, not counted as successes.

## Ranked findings

### F1 — S1: ordinary chat journey is unavailable

Fresh happy fixture. Inputs: E, `Just chat`, `@all hello`, `quit`. [Capture](plain-mode-review-evidence/chat-missing.output.txt).

Printed: `Choose a mode`, the 19 contest names, Back and Quit; both attempted chat inputs produce `Choose a listed number or name.` Full-screen starts with Build a plan, Break something, **Just chat**, and permits addressed normal input.

A listener needs a numbered Just chat decision and a room message prompt. This journey cannot be completed through the advertised interactive plain UI.

### F2 — S1: a mistyped Debug answer exits instead of allowing correction

Fresh human-steps fixture, `--plain --no-ping`. Inputs: E, `debug`, `DNS resolution fails`, E; wait for Human input; `2`; at Answer, `999`. The independent variants `banana`, a 600-character Z line, and pasted `banana` plus `O1 resolver returned no address` also terminate. [Exact numeric capture](plain-mode-review-evidence/validation-answer.output.txt), [variant outcomes](plain-mode-review-evidence/invalid-answer-outcomes.txt).

Printed: `Answer with an outcome label and what you saw, like /answer O2 p99 fell to 180 ms ...` followed by `Fix: wait a few seconds and retry; squad doctor shows what is not ready.` Exit **5**, no new question. A valid second pasted line cannot repair the first error.

A listener needs the error, valid outcome choices and the same Answer question again, with Back and Quit. Waiting or doctor does not correct a malformed answer. Empty Answer instead submits an unknown result and can return to another human test.

### F3 — S2: setup reuses model numbers for navigation and hides paid-model prices

Fresh wizard-paid fixture, no key or model overrides. Inputs: synthetic key `sk-or-v1-paid-review-synthetic-only`, `2` for Paid models; at Models, `2`. [Capture](plain-mode-review-evidence/paid-setup-clean.output.txt).

Printed together: `2. fable` and `2. Back`; `3. openai` and `3. Quit`; `1. claude` and `1. Use the displayed default (default)`. Entering `2` exited setup with status 0. Enter/all saves successfully in the separate paid-complete run. The roster prints nicknames without per-reply prices, model IDs, readiness or judge information. Free setup has the same collisions.

A listener needs one unambiguous number per action, the model actually selected, prices before choosing paid models, and an explicit judge/default roster. Full-screen shows approximate per-reply prices and defaults to three proven free models; plain defaults to all nine listed free models.

### F4 — S2: very long canonical input locks out ordinary recovery and emits bells

Fresh happy fixture at Start. Inputs: `999`, `not-an-option`, then exactly 2,048 `X` characters followed by Enter. Subsequent ordinary lines including navigation do not produce a new useful question. Ctrl+C exits 130. [Exact input](plain-mode-review-evidence/fuzz-navigation.input.txt), [raw output](plain-mode-review-evidence/fuzz-navigation.output.txt).

Printed/captured: a truncated long line, then **2,173 BEL bytes** across this capture and its later attempted inputs. This is consistent with Mac canonical terminal input overflow; the capture alone does not attribute the BEL generator to application code. The user still cannot recover using the printed line commands.

A listener needs a bounded, verbal input-length error and a fresh prompt, with no bell stream. A 600-character line is handled in the ordinary-menu validation runs. The strict zero-control-character requirement fails regardless of which layer generated the bells.

### F5 — S2: document pagination counts source lines, not listening-sized content

Fresh large-plans fixture, `--plain --no-ping`. Inputs: E, E, E, E to run Tournament; wait for Read document; E for More, `2` for sections, `3` for Final placements, then `3` at Read document for Done. The exploratory `Champion` input was rejected; the exact stream is retained. [Capture](plain-mode-review-evidence/long-reader.output.txt).

More emits a **32,029-character** champion paragraph before the next question. Forge, Decide, Debate, Readback and Crosscheck also print Markdown tables verbatim. Example Forge row: `| @member4 | 0.80 | 3 | 0 |`, preceded by a dash/alignment row. [Forge capture](plain-mode-review-evidence/mode-forge.output.txt).

Projected speech includes “vertical bar member four vertical bar zero point eight zero vertical bar three vertical bar zero,” requiring the listener to remember column positions. Hashes, asterisks, backticks and bracket checkboxes remain in documents. A listener needs word-bounded pages and labelled records such as “Member four. Mean points 0.80. First places three. Flaw voters zero.” Navigation works, but does not make these chunks usable by ear.

### F6 — S2: pasted newlines can answer a later spending question

Fresh happy fixture, `--plain --no-ping`. Inputs: E, `survey`, then **one write** containing `Why test software?\n\n`. Do not send another response. [Input](plain-mode-review-evidence/paste-approval.input.txt), [output](plain-mode-review-evidence/paste-approval.output.txt).

Printed: the cost preview and `1. Run work (default)`, then model progress and `Work completed.` The second newline was already queued before the cost question appeared. The synthetic reservation remained within the daily limit; this is not evidence of a budget bypass.

A listener needs pasted task text to stop at the next decision, so its Enter cannot also approve a quote the listener has not heard. Full-screen advertises multiline editing and uses bracketed-paste handling; plain says one line but does not isolate later questions from queued newlines.

### F7 — S2: plan participants cannot be chosen, and answer selection omits answers

Fresh happy fixture. Inputs: E, E, E. Plain goes directly from Task to cost approval for all configured participants. Full-screen guided Tournament asks `Who takes part in Tournament?`, offers everyone as default and accepts model numbers. See [plain](plain-mode-review-evidence/chain.output.txt) and [full-screen participant screen](plain-mode-review-evidence/fullscreen-participants.screen.txt).

Fresh human-steps fixture. Inputs: E, `grill`, `Build a database service`; wait. Printed: repeated `memberN answered.`, followed by `Choose answers` and member names, default member0. No answer text is printed before that choice. Debate lists 21 pairs of seven names with the same omission. [Grill](plain-mode-review-evidence/complete-grill.output.txt), [Debate](plain-mode-review-evidence/complete-debate.output.txt).

A listener needs participant selection before work, and the actual preliminary answers before choosing a lead or pair. Model-name guessing is not an informed plan choice.

### F8 — S2: Back does not mean the advertised previous step

Fresh wizard-free fixture without a key. Inputs: `sk-or-v1-cancel-synthetic-only`, then `back` at price choice. App exits 0 instead of returning to Key. Back at roster and save confirmation also exits. [Price capture](plain-mode-review-evidence/cancel-prices.output.txt).

Fresh human-steps fixture. Inputs: E, `debug`, `DNS resolution fails`, E, `2`, `back`. Printed after Answer: `Start` and the new-session menu, rather than Human input. [Capture](plain-mode-review-evidence/cancel-answer.output.txt). Fresh Trace inputs E, `trace`, `Build a database service`, `back` at Material return to mode selection, skipping the Task step. Cost Back likewise stops work and returns to mode selection.

A listener needs an actual one-step return preserving the current question/draft, or an accurately named “Leave this flow” decision. Generic help explicitly promises `Type back to return to the previous step.`

### F9 — S2: startup refusal prints a long JSON object to an interactive listener

Fresh happy fixture, `SQUAD_DAILY_MAX_USD=0`, normal startup ping enabled. Inputs: E, then E at retry. [Capture](plain-mode-review-evidence/budget.output.txt).

Printed: one long `{"models":[{"readiness":null,"nick":"member0",...` line containing the repeated refusal for each model and implementation fields such as `cachedAgeSeconds`; only afterward `Opening models failed` and its choices. Enter repeats the dump. By contrast, the no-ping $0.01 work-refusal path does hold the budget with a labelled Recovery menu.

A listener needs one short budget explanation, any relevant model-specific difference, then recovery options. Hearing JSON fields eight times buries the usable decision.

### F10 — S3: action numbers, names and wording shift between steps

Fresh happy fixture, E at every question through the saved PRD. [Complete input](plain-mode-review-evidence/chain.input.txt), [output](plain-mode-review-evidence/chain.output.txt).

Printed: Patch is `3. Patch the holes` after Tournament and `1. Patch the holes` after the attack. PRD appears as `bass ackwards prd` in mode selection, `Write the PRD (build spec)` in follow-ups, and `Write PRD` in preview. Preview fragments include standalone `.` lines, `Run this step .`, six decimal currency amounts and a second approval menu for the same step.

A listener needs stable action identifiers, consistent names and short complete spoken sentences. Defaults are marked in words; they are not glyph-only. The ordering still prevents remembering a number across screens.

### F11 — S3: several defaults conceal what Enter actually submits

Fresh human-steps fixture. Inputs: E, `debug`, `DNS resolution fails`, E; wait for Human input. Plain says `Continue with defaults (default)`. Full-screen explicitly says `Continue with an unknown test result`. Readback uses the same generic wording but actually leaves entries unresolved. It prints letter alternatives and then duplicates them as numbered alternatives, beside another global numbered action list. [Readback](plain-mode-review-evidence/mode-readback.output.txt), [full-screen Debug](plain-mode-review-evidence/fullscreen-debug-pause.screen.txt).

Fresh happy fixture. Inputs: E, `trace`, `Retention`. Material says `Enter uses the example material` and `Use the displayed default`, but does not display that material. [Material capture](plain-mode-review-evidence/cancel-material.output.txt).

A listener needs “Continue with an unknown test result,” “Leave these questions unresolved,” or the actual example source text before choosing Enter. These defaults are labelled but their consequences must be guessed.

## Full-screen differences observed in the three comparisons

These are observed differences, not a claim to enumerate unvisited full-screen features.

| Comparison | Full-screen | Plain |
|---|---|---|
| Setup entry | Says key is needed for free and paid models, explains save destination/permissions, offers checking the key and key-page help | URL, hidden entry and leave/back/quit; no comparable key-check stage was printed before price choice |
| Setup picker | Free and paid models in one picker, identities/descriptions/readiness, judge, approximate per-reply prices and token assumptions, retry scan, free/expert controls | Separate free/paid choice; nickname-only numbered roster; no price/readiness/judge disclosure or scan controls there |
| Free default | Super, Ultra, Nano ticked; ernie shown as free judge | All nine free nicknames default; save confirmation is an additional stage |
| Room entry | Build a plan, Break something, Just chat; mode descriptions and normal addressed input | Start/new session then flat 19-mode inventory; Tournament marked default; no chat input |
| Tournament participants | Everyone default or model numbers, after task | No corresponding participant decision |
| Task entry | Multiline input, Ctrl+J and file-path instructions | Single line, preset Build a task service, and a separate Material question for source modes |
| Initial approval, threshold 100 fixture | Enter at participants starts Tournament without another cost dialog | Always prints estimated/reserved/remaining/call count and asks approval; useful extra disclosure |
| Follow-up chain | Default Blow it up → Patch → Nancy → PRD; compact main actions plus More actions | Same chain defaults; expanded actions with changing numbers and separate Back/Quit; auto-opens saved document before follow-ups |
| Follow-up prices | Attack about $1.62 / at most $4.55; Nancy $6.84 / $15.04; PRD $3.49 / $20.81; Patch says priced when started | Same rounded first quotes in this chain, plus later six-decimal cost previews for contest steps; Patch ran without an additional numeric quote in both paths |
| Result reading | Rendered headings/lists, wrapped text, technical-details toggle, scroll controls | Raw Markdown, line-count pages, More/section/Done numbered choices; no equivalent technical-details toggle shown |
| Debug pause | Outcome labels, `/answer`, `/continue`, `/stop`; Enter explicitly means unknown | Human input action menu then Answer text prompt; Enter consequence called defaults; Back leaves flow |
| Progress and cancellation | Status/pending-budget display and active-work stop; Ctrl+C first stops active work | Appended member/judge completion lines without stage labels; Ctrl+C exits 130 with a resume command |
| Help/preferences | Context help and expert/guided controls displayed | Generic command help available at prompts; comparable contextual/preference decisions not shown |

Both chains saved PRDs with the same requirements, milestones and validation findings. They were not byte-identical: provenance member attribution and session/contest identifiers differed. [Saved PRD comparison](plain-mode-review-evidence/saved-prd-comparison.txt) and [exact diff](plain-mode-review-evidence/saved-prd-diff.txt) retain that distinction. Synthetic PRD validation warnings were disclosed in both modes; fixture content quality is not rated as a plain-mode bug.

## Input, cancellation and machine results

The cancellation/validation drivers targeted Key, price choice, roster, save, Start, mode, Task, Material, preliminary-answer selection, cost approval, Human input, Answer, Census pause, Plan, reader, section choice, follow-up, next-step preview, refusal recovery, model-opening failure and session choice. Tests injected empty input, `999`, a non-option word, a two-line paste and 600-character input. Free-text fields can legitimately accept a word/number; acceptance there was not automatically called an error. Invalid Debug answers were repeated in fresh rooms because the first error exits. A separate 2,048-character test exposed terminal overflow.

The initial matrices' `reader`, `sections` and `followup` labels did not all reach those screens: unknown Debug continuation requested another test. The corrected matrices use Survey and their captured before-prompts confirm reader, sections and follow-up. The initial `sessions` cancellation was the empty-list return to Start; the separate existing-session journey covers an actual session list. Some Plan snapshots timed out in the helper's prompt detector; raw captures show the Plan prompt and Back. No success is inferred from a test-case label alone.

See [cancel outcomes](plain-mode-review-evidence/cancel-outcomes.txt), [corrected cancellations](plain-mode-review-evidence/cancel-corrected-outcomes.txt), [validation outcomes](plain-mode-review-evidence/validation-outcomes.txt), [corrected validation](plain-mode-review-evidence/validation-corrected-outcomes.txt), and [machine results](plain-mode-review-evidence/machine-checks.txt).

| Check | Result |
|---|---|
| Plain PTY captures scanned | 101 captures, 385,190 bytes, including exploratory and negative cases |
| Escape bytes | PASS: zero across all 101 plain captures |
| Controls other than LF / line-ending CR | FAIL: one capture contains 2,173 BEL bytes; other 100 have none |
| CR outside CR/LF line endings | PASS: zero |
| Synthetic key echoed in interactive output | PASS: zero; synthetic key strings were scanned, including typed setup keys |
| Rewrites/spinners | No cursor escapes, backspace rewrites or CR-only overwrites observed; repeated `Judge answered.` lines correspond to successive work events, not an animated spinner. Events lack stage names, so repetitions are ambiguous by ear |
| Question endings | Captured Choice, Key, Task, Material, Answer, Plan and Models prompts end with a colon and CR/LF; a line reader can announce their ending |
| Line length | FAIL for listening: maximum 32,029 characters; raw JSON, tables and source paragraphs are not bounded to terminal width |
| Pipes | PASS: bare input with/without a key, modes and empty sessions match exactly with --plain versus without it; all eight processes exit 0 |
| Pipe wording | Both bare variants still say `Plain mode has no interactive menus yet.` This is unchanged behavior but stale wording |
| Budget | $0.01 work refusal and $0 startup refusal hold; no observed Enter approval above the configured limit |
| Build artifact cleanup | PASS: binary hash rechecked, owned target removed, owned apps/fixtures stopped |

The four pipe pairs test current flag parity, not regression against a separately built historical version. Full-screen captures intentionally contain terminal escapes and are excluded from the plain byte gate.

## Limits and recommendation

No real screen reader, speech synthesizer, braille display, serial hardware, remote dumb-terminal hardware or human listening study was used. Speech projections expose ordering and punctuation problems but cannot establish actual pronunciation, timing, focus or braille routing. No real OpenRouter credentials, provider availability, billing or response variability were tested. Fixture prices are synthetic. Automatic member takeover after a mid-stage exhausted replacement was not independently established; the tested failure recovery selected a healthy lead and disclosed reduced participation. The direct human-steps PRD run did not produce an intervention question, so PRD-specific intervention wording and cancellation were not assessed independently of the generic human-input prompts.

**Blind colleague today: no**—the missing chat path, fatal answer mistakes, ambiguous roster and unbounded document chunks require assistance or workarounds. The saved-output and budget foundations work, but the product's “never guess” standard is not met.

24 of 35 journeys passed. Highest-priority findings: missing chat, fatal Debug answer validation, ambiguous/priceless setup choices, long-input lockout, and unbounded/raw document reading.

Verified: release-binary identity, raw-byte scan, recorded fixture outcomes and target cleanup. Real assistive-technology usability remains unverified.
