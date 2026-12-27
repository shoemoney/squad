# Changelog

All notable changes to Squad will be documented in this file, following
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- When the Squad Leader is on a plan seat, a PRD that misses sections is repaired on that plan at low effort, so an all-plan quote's worst case is $0. OpenRouter repairs it only when the leader is on OpenRouter or the paid fallback is allowed.

- Antigravity (`agy`) seats now attack in Blow it up on the Google plan, so a Claude, Codex and agy roster runs for $0 on OpenRouter. Attack prompts may be up to 48,000 estimated tokens (writers stay at 32,000); a larger PRD makes that one attacker sit out instead of asking for money. The terminal, web and MCP (the attacker's lane in `squad_run_status` and `squad_run_result`) show it as sat out with the reason, not as failed, and it is left out of the progress count. An up-front estimate counts such an attacker when only its stand-in text is too large, and says it sits out if the real PRD is. Combine, ruling, debate and design are still not offered on this seat, and Gemini CLI stays writer-only.
- Open a merged Code Review with what to do first. The Squad Leader now sorts every finding by the harm it can cause and the evidence for it into **Fix first** (file, line, why it matters and the fix), **Small stuff** (one line each) and **Not checked**, all under the summary. Sections 3 to 7 become an index by topic and the fix plan covers Fix first, so the review is shorter without losing findings. Writers, Plan My Idea, Plan a New Feature, Blow it up and debates are unchanged.
- Admit Codex CLI 0.180.0 on Linux as a ChatGPT-plan member seat (PRD writer and Blow it up attacker): exact release-folder pin, `gpt-6.3-astra` at low effort, no tools, a private login copy that cannot refresh or overwrite yours, and a 160,000-token prompt cap. Leading, combining, debate and design stay on OpenRouter for this seat.
- The Codex seat ends its own prompt with a length limit and replaces Codex's coding-agent instructions with one sentence, so an idea PRD no longer runs to about 17,600 words. Other seats and OpenRouter send the same prompts as before.
- Let Code Review run its plan seats at a higher effort: `SQUAD_CLI_REVIEW_EFFORT` for writers and attackers and `SQUAD_CLI_REVIEW_LEADER_EFFORT` for the combine and ruling (`low`, `medium`, `high`; unset keeps each seat's normal setting). Claude Code and Codex get the effort flag, Antigravity gets the model name's suffix and at `medium` or `high` up to 900 seconds instead of 240. The price screen and `squad doctor --seats` show each seat's effort, and the saved run record holds the effort sent.
- Add "Ask me first" to Plan My Idea: before the combine, Squad asks up to 5 questions about where the writers disagreed. Your answers outrank the drafts in the combine and in Blow it up, and are saved as `<idea>-decisions.md`. Works in the terminal and the browser.
- Show one price for the question call and the combine, let users skip the questions, and combine without questions when the question call fails. YOLO, Code Review, Plan a New Feature, Design Review and MCP runs do not ask.
- Admit Muse Code 1.5.1 (1.5.1-R11278.1) as a plan-billed CLI seat on Linux, now the recommended release, with its own qualification record and receipt. Muse 1.4.28 stays accepted; a pin must match one record completely.
- Accept a finished Muse answer that is closed with a second start marker, only after a successful terminal event. Every other wrong framing stays refused.
- When an OpenRouter fallback is refused with HTTP 402, recommend and preselect the CLI retry and label the OpenRouter choice "add credits first".
- Drop the "(fallback)" member label when a new attempt starts or the fallback fails.
- Give the Claude seat a 128000 output-token limit, so a newer model the pinned CLI does not know is not cut off at 32000. A cut-off answer now stops at once and says it hit the output limit.
- Suggest `claude-opus-5-6` in the Claude model step; no default changes.
- Make the frozen Muse folder read-only (`chmod 500`) in the install commands, so an update cannot replace the payload.
- Refuse a Muse stream, in a seat call or the proof, that lacks a successful terminal event or continues after it.
- Recommend checking the CLI again in the debate recovery menu after an OpenRouter 402, and keep that fact when a later budget reservation is refused.
- Add `--qualify` to the hidden `cli-seat-smoke` command so a Muse release without a record can produce the receipt for one. It admits nothing.
- Add a build log post, [The alias was the pin](blog/2026-12-21-the-alias-was-the-pin.md), on how a real run found what the seat check could not.
- Document a private frozen folder for the pinned Muse, because a normal install updates itself and the seat then reports an unconfirmed pin.

- See which folders fit before you choose. When code is too big for a plan seat, the folders and files box finds what you type anywhere in a path, lets you pick with the arrow keys and Enter, shows each size, marks what fits, and says how big your whole choice is. It measures the files as they will be sent, for the smallest plan that has to read them, and takes off your request and an attached review. In the browser too, for Code Review and Plan a New Feature.
- The folders box comes back with what you typed, so you can cut it down instead of typing it again. A long list of paths shows its end, where you are typing.
- When your choice is too big, the first Enter says so and what to do; press Enter again for the other ways.
- The price screen and `squad_quote` name the files that are not read although you chose them, or although they are code, and why (for example a possible secret).
- MCP: `squad_run_status` can wait. Pass `wait_seconds` (up to 600) and it answers as soon as the run ends; cancelling that wait does not cancel the run. The answer says what to call next, and shows how many words are written while the Squad Leader is writing.
- MCP: a job too big for your plan seats is refused with `CLI_PROMPT_TOO_BIG`, its size, what the smallest seat takes and, for code, the folders that would fit.
- MCP: `squad_quote` with `use_cli_seats: true` prices your plan seats without a `max_usd`. Starting still needs one.
- `squad doctor` says what each member and the Squad Leader really runs when you use plan seats, how many plan calls you have made today, and what to do next.

### Changed

- The price screen of a run that is all on plans says in a few lines that it is free, what will run and what to press. Estimated prices show whole cents.
- Code Review and Design Review call their documents reviews, not PRDs, on every screen and in every warning, and a Code Review says 3 to 7 minutes instead of 1 to 4.
- The repository screen shows one token figure, the same in the terminal and the browser.
- When code is too big for a plan, every screen says how big the code is and what your plan takes, in plain words and with the same numbers. The smallest plan comes first.
- A review no longer puts a problem at the top when it depends on code the models never saw; it goes under **Not checked**.
- Blow it up counts duplicate findings as merged instead of as extra accepted ones.
- Plans and reviews write their acceptance checks as "Done when:", so a saved plan no longer reads as if the work were finished.
- MCP: `squad_run_status` lists the last 6 progress lines instead of 20.
- Added recordings and web screenshots of the released v1.1.0-beta.1 frontend, CLI-seat walkthrough and MCP quote using clearly labelled offline demo fixtures (documentation only).

### Fixed

- A CLI that is stopped while saving its login, or that empties it after an error, no longer replaces your working login with a broken one, and the answer it had already finished is kept. A login in two files is saved whole or not at all, and never mixed with one you made during the call.
- The MCP server no longer keeps a processor core busy while a call with `wait: true` is open.
- A too-big refusal no longer shows byte figures for a limit that was not hit, and a Squad Leader that is signed out is no longer called too big.
- `squad doctor` no longer says the Squad Leader runs on OpenRouter when its plan seat cannot run here, or promises a format repair that cannot run.
- In the browser, a free OpenRouter writer among plan seats is listed on the price screen.
- While plan seats write, the screen names the plan ("sent to the Claude plan") instead of `cli:claude`, and says "free" instead of "$0.00 of up to $0.00".
- The web page no longer reads through a `squad-prds` or `squad-debates` folder that is a link.
- With `-w all`, sign-in tries sent all at once can no longer pass the limit, a blocked address stays blocked while many others try, and a full session list drops the session unused for longest instead of the oldest.
- In the browser, a repository that takes longer than 5 seconds to list is no longer listed again for every letter typed in the folders box.
- A code review of Squad itself now reads all of its code files; made-up test values no longer get a file left out as a possible secret.
- With `-w all`, a broken or mismatched certificate and key is reported at start with every other fault, and a key everyone on the computer can read gets a warning.
- Refused folders no longer say what exists outside the allowed ones, and passwords and tokens stay out of messages and debug output.
- A used sign-in link says what to do when Enter does nothing.
- The web page says so when saved runs cannot be read, instead of showing an empty list.
- The web page no longer uses a cookie to keep you signed in, so other services on the same computer never receive your sign-in. You may need to sign in once more after updating. A script that used the cookie must send the `x-squad-session` header with the `session` value from `POST /api/session`.
- Closing the browser no longer signs you out of a local web session.
- In local mode, another program on your computer can no longer block your sign-in with login headers or wrong tokens.
- With `-w all` behind a proxy that has its own password, that password no longer counts as a failed Squad sign-in.
- The web page says you are signed out even if your session ended before live updates started.
- Signing in works when your browser blocks site storage.
- If the web page cannot load right after you sign in, it says why and offers Try again, without asking for your token a second time.
- Signing in or out in one tab updates your other Squad tabs, and a signed-out tab can no longer act.
- A local page without a sign-in asks you to open a new link instead of asking for a token.
- A request that stalls halfway is dropped after 15 seconds instead of holding a connection.
- Squad says the local sign-in link lasts 10 minutes, and says why a link was refused.
- In a local web session, press Enter in the terminal that runs Squad for a new sign-in link. You no longer have to restart Squad, which stopped running work. It also works after Ctrl+Z, `bg` and `fg`, and typing never stops a server in the background.
- A new sign-in link pasted into an open, signed-out tab now works.
- `-w all` says when the port is taken on IPv4 or IPv6, instead of starting with only one of them.
- An open web page stops getting live updates when you sign out or your session ends, and tells you what to do.
- The installer no longer points to `./setup.sh`, which does not exist. It shows build steps that work.
- The installer no longer refuses Ubuntu and Debian machines that have musl tools installed.
- A new version that cannot start no longer replaces your working one.
- Adding Squad to your PATH no longer glues the line onto the last line of your shell profile.
- The installer turns a relative `--dir` into a full path and explains what to do with a `~` your shell did not expand.
- The installer checks that the download is the `--version` you asked for, also from a mirror.
- `install.sh --dry-run` works without a connection, and a stalled download gives up instead of hanging.
- When the installer gets the wrong version, its advice now matches where you downloaded it from.
- The installer recognises a musl system even when `ldd` prints a warning first.
- On some Macs, a failed download is now reported as a failed download, not as a missing checksum.
- Code reviews no longer call a test missing just because you sent only part of the repo: the models get a short list of the test files that were left out, with their test names. With `focus` over MCP, tests outside it are listed the same way; their code is not sent.
- A code review gives one fix order: F1 is what to do first, everywhere in the report.
- A plan for an idea says up front how much work it is and the smallest version worth building first.
- A code review that is too big for your plans says so before you start, with the size and what your plan takes, and recommends choosing folders instead of paying.
- The folder picker lists only what Squad would read, biggest folders first, with sizes. It never lists files that a folder link leads to outside the repository. You can paste paths into it.
- When one file alone is too big for your plans, Squad says so and suggests choosing other files.
- Squad offers to leave out the tests only when that makes the code small enough, and the paid model only when it can really take the call.
- When another Squad run is using a seat, the price check says which seat it waits for and for how long. Code that is too big is refused without waiting.
- The Gemini (Antigravity) seat is checked once per price, on the model it will really use.
- The internal answer markers no longer show in the live text.
- Cancelling while Squad reads the repo stops at once instead of going on with a shortened list of tests.
- `squad doctor --seats` no longer tells you to keep OpenRouter when your plan seats are ready.
- `squad doctor --seats` shows the warning about a Squad Leader limit on its `Next:` line, also when every check passes.
- `squad doctor --seats` does not promise $0 when your failure setting lets OpenRouter take over a plan seat.
- `squad doctor` no longer calls a roster that is all on plans "mixed", and its stage notes match your setup.
- The price screen says in one line when a run is $0 because it uses your plans, and only mentions a code pack when there is one.
- MCP: a quote for a run above the confirmation limit says plainly that it will not start, and offers a smaller version that will (fewer rounds, no summary, or without Blow it up). It no longer hands out a receipt that could not be used.
- MCP: the notes on what a run would cost on OpenRouter now match `counterfactualUsd`; they were two to three times too high.
- MCP: a free run is quoted as $0, and starts with `max_usd: 0`.
- MCP: a job held at the confirmation limit that would cost nothing on plan seats is offered whole, not cut down.
- MCP: the estimated OpenRouter saving no longer reads $0.00 for a debate with the paid fallback allowed.
- MCP: results start with the short facts (cost, who finished, warnings). Text over 40,000 characters is cut with a pointer to the saved file; pass `full_text: true` for all of it.
- The plan reader uses your theme for code, links and quote bars, and shows no color with `NO_COLOR` or the `mono` theme.
- Added and removed lines have different colors in the `dark` and `light` themes and on 16-color terminals.
- A misspelled theme name or a mistake in a theme file is explained on the start screen, with the line to fix.
- A custom theme that would be unreadable on a 256-color terminal is refused, with the line to fix.
- A theme based on `mono` no longer colors the model names, and `one-dark` panels stand out from the background.
- A reopened older run no longer shows a made-up sit-out reason when the Squad Leader quotes Squad's own headings.
- A Gemini CLI attacker left out of an MCP run still shows why after the run is reopened.
- If saving who sat out fails on a second Blow it up round, the first round's reasons are no longer shown as this round's.
- The web page's "The fight so far" list says which model sat out and why, also after reopening a run.
- An empty `.git` folder above the folder you start Squad in no longer counts as that folder's git root, so a CLI installed beside it is accepted.
- Plan seats no longer refuse to start with "Unsafe CLI workspace root" because another program briefly put an empty `.git`, `.agents` or `.codex` folder above their workspace, as Codex's Linux sandbox does in `/tmp`.
- Some up-front estimates are now higher, with or without plan seats, because two were too low. A format repair on a fallback model is priced for the shortest PRD as well as the longest, since a short one leaves more room for the answer. A Code Review, Plan a New Feature or Design Review ruling is priced with the whole of its real prompt.
- A paid cover for the ruling that turns out dearer than you approved is no longer dropped without a word: the failed ruling says so and how to price it again.
- The quote's note lists only stages whose first call is on OpenRouter, and a Squad Leader seat that cannot lead now names the ways on instead of telling you to turn seats off.
- A reopened run can no longer lose who sat Blow it up out to headings quoted by a reviewer or the leader, a second round in the browser starts that attacker clean, and a format repair shows the prompt its seat really received.
- A reopened older run shows the whole sat-out reason, not only its first line, and after Codex reports a prompt too big, only a prompt of that size or larger is refused.
- A doubled escape inside a hidden terminal code no longer swallows the rest of an answer.

- Tests now cover raising the concurrent-seat limit while a call waits, and giving up a wait.
- Tests now cover the per-run call budget for unlisted and separate seat kinds.
- A test now proves that giving up on a busy call counter counts nothing.
- An empty or malformed answer code is refused instead of accepted.
- Counting a plan call now requires holding the counter lock, so a later change cannot count without it.
- Longer terminal codes are removed whole from answers, so they no longer leave a stray letter such as the B in "PRDB".
- The test for the daily call limit now starts 20 counts at once on four threads, so it fails if the lock is removed.
- Tests now cover all nine Claude recovery problems: one recommended choice, listed first, the expected actions, and doctor text without app-only words.
- The sign-in choice marks its recommendation the same way as every other, so moving the mark can no longer leave it saying "recommended" twice.
- `squad doctor` no longer asks you to "confirm its binary path" when Claude is missing, and its retry advice starts with a capital letter.
- The daily CLI call count also syncs its folder, so a power cut cannot bring back yesterday's smaller number.
- A reply that only repeats the answer instruction is refused as having no text, instead of being saved as the words "Your answer".
- A damaged `cli-calls.json` is now reported as unreadable, naming the file and pointing to `squad doctor --seats`, instead of saying Squad cannot save it.
- MCP can quote and run plan, feature and code review jobs on plan seats whenever the terminal app can: it gates a seat on the expected PRD size, not the writers' maximum, instead of refusing with `CLI_UNHEALTHY`. A real prompt that is too big stops the run with `CLI_PROMPT_TOO_BIG` (or moves that stage to OpenRouter with `allow_openrouter_fallback: true`), and without that consent a Gemini writer is left out of Blow it up instead of refusing the run.
- A price given before the PRDs exist is no longer below what the stage can cost when a model's window leaves a long prompt less room to answer, or a long-prompt price tier applies. Some up-front estimates and plan-seat cover prices go up.
- A plan seat moved to OpenRouter by MCP uses only that seat's own model, for that stage only; typical costs no longer count an attacker that sits out.
- MCP no longer fails a healthy run whose plan seat stays silent for more than 10 minutes (the Codex seat answers only when done): with seats on, the silence limit follows the seat time limit.
- Keep a complete Muse answer when Muse restarts it mid-stream (its stream guard does this for some Chinese or Japanese text). The abandoned draft is no longer glued in front of the finished answer and rejected as badly framed.

## [1.1.0-beta.1] - 2026-12-15

### Added

- Add consented local stdio MCP CLI seats: `--allow-cli`, per-call `use_cli_seats` and `max_usd`, explicit priced fallback consent, seat/counterfactual quotes, pin-bound receipts and actionable CLI errors. HTTP refuses CLI enablement. Include hardening evidence and supported-CLI release guidance.

- Route Debate A, B and Judge through admitted plan CLI seats, and debate summaries through the leader seat. Show $0 routed lines, independent OpenRouter baselines and bounded fallback prices; keep ordered turns and blind judge prompts. Seat failures use current-debate recovery choices, same-step Check again and priced approval of the role's chosen OpenRouter model. Setup, terminal and local-web overlays now assign debate seats; Gemini and Antigravity retain PRD-writer-only admission. Record a real Muse 1.4.28 / Claude Code 2.1.346 one-round debate with a saved log, three plan calls and $0 OpenRouter spend.

- Add Muse qualification smoke receipts with compiled commit and binary hashes, private login copies, source-integrity checks, atomic output and cancellation cleanup. Honor custom login sources without changing output-directory permissions. Keep Grok and Codex deferred for unverified proofs; record the other deferred candidates in the CLI-seat guide.

- Add a shared six-step optional CLI-seat setup walkthrough after key setup, on the terminal start menu (Shift+S), and in local web (Shift+S). Keep OpenRouter preselected on first setup; reopening configured seats recommends reviewing the current setup. Confirm paths outside the launch/git root, validate CLI models, inspect plan login, stage all edits until Save, atomically save pin/model/seat to seats.env and reload the next quote without restarting. Show exact shadowed selected trusted-config lines without editing .env. Include honest Muse, Claude Code, Workspace Gemini, unadmitted Qwen and personal Google Antigravity guidance. Preserve the eight start options, no-seat web HTML and eight golden fixtures; add the Shift+S CLI seats hint to the terminal menu footer. Filtering selects matching items; Save requires an admitted version, and the interpreter can be accepted or replaced. Back keeps staged edits and never writes.

- Add an Antigravity CLI (`agy`) writer seat for personal Google accounts on Linux, using the exact native 1.5.30 pin, a private OAuth home and CLI-only account checks. Require weekly and five-hour paid quota, disable AI credits and automatic updates, enforce a prompt-only 32k estimate and bounded stream transport, and route attacks/combine/ruling through priced OpenRouter approval. Qualification uses a personal Ultra account; starter refusal is captured, while other account types and overage errors have synthetic coverage. Live hostile checks can report `pass_no_tool_attempted`; the tool tripwire is proven by real-capture replay plus a fake binary, with no live-refusal claim in that case.

- Add a Qwen Code 0.29.10 inherited Token Plan key mode: `QWEN_TOKENPLAN_KEY` (`sk-sp-...`) reaches the CLI only through the private seat environment beside a pinned token-plan endpoint, pinned `qwen3.8-max` and `QWEN_CODE_SUPPRESS_YOLO_WARNING`; a stored login is never copied, a pay-as-you-go key is refused as API billing, a project `.env` cannot override anything, and the key is redacted across stream chunks. Classify Token Plan quota and rate-limit 429s (Qwen retries them for minutes, so Squad stops at its first retry event paired with HTTP 429, while 5xx retries remain within the call budget), bad keys and missing models from real CLI captures. Prove every customization surface and the `/etc/qwen-code` system layer against positive controls on a local mock provider. Ship `smoke/qwen.rs` (four live plan calls) and the admission record `admitted: false` until the live smoke passes.

- Admit Gemini CLI 0.73.0 on Linux as a seat (exact launcher and package-inventory pin, stdin prompts up to a 400,000-token estimated cap, copied Gemini Code Assist Standard/Enterprise (Workspace) login with refresh write-back, `--list-models` plan probe) and add a strict stream-json parser with a surveyed event allow-list. Tools stay declared but every call is denied by an owned `argsPattern` deny-all policy (an empty tool list is an API error), and any tool event is a Safety refusal. Supervisor drops Gemini's whole-prompt echo line before it is buffered so multi-megabyte prompts pass. Surfaces (hook, MCP, memory, skill, agent, extension, system settings, 20 ancestor markers) are proven against live positive controls; admin-controls analysis and the global-memory finding are recorded in docs/cli-seats.md.

- Re-admit Claude Code 2.1.346 only for Linux inherited-token seats with the exact native pin and a proven non-interactive `claude doctor` preflight. Only its “none configured” outcome admits dispatch; applied/failed/skipped/malformed/timeout results refuse before model and probe processes. Native hook positive control proves doctor does not execute SessionStart hooks. Keep macOS, stored-login copy and managed accounts excluded, retain policy settling during/after dispatch, and accept capability-limit values independently of their restriction direction. Add adversarial model/probe gates and a real production Squad Leader combine check. See the [Claude qualification record](docs/benchmarks/cli-seats-p4/README.md).

- Admit Claude Code 2.1.346 on Linux for inherited plan-token seats after native isolation proofs, config-decoy positive controls, real process-group cancellation/write audit and a section-complete Opus combine. Permit only the four pinned built-in agent types with no Agent/Task tool; refuse all execution surfaces, custom agents, tool-use events and multiple turns. Stored-login copy and macOS remain unadmitted. Add guarded benchmark routing and plan-only judge mode. See the [Claude qualification record](docs/benchmarks/cli-seats-p4/README.md).

- Optional Muse member/leader seats now route combine, attacks and ruling through the existing parsing and revision guards. Paid `openrouter`/`fallbacks` policies are priced before approval; `ask`/`fail` never enter a paid chain automatically. Estimates separate OpenRouter spend from plan-seat counterfactuals.

- Routed run records include seat metadata, OpenRouter cost, estimated counterfactual/saving, dispatched CLI turns, paid-policy transitions, cache tokens and each turn's framing result. Old folders remain readable.

- Add an opt-in A/B evidence runner, alternating-order/washout checks and a capped blind external quality comparison. See [measurement records](docs/benchmarks/cli-seats-p3/README.md); incomplete attempts are retained and do not establish complete-run savings.

- Optional CLI writers gain a fake-only harness, supervised streaming, nonce answer extraction, zero-dollar plans, live seat state, backend-first quotes and TUI failure choices. Muse 1.4.28 was admitted first; later qualifications in this release add the other supported kinds. Re-proof commands refuse incomplete inspection evidence; automatic paid fallback is available only through an explicitly priced policy.

- CLI-seat admission work adds an explicit private-home prover example and atomic daily spawn counting. Codex 0.177.3 fails patch-tool removal; Muse Code 1.4.28 uses a schema-versioned owned profile and has passed complete admission proofs. Inspection alone never admits a kind.

- **Optional CLI seats (preview):** Muse Code 1.4.28 (1.4.28-R10562.1) is the first admitted writer backend. Adds real Muse event streaming, per-attempt enterprise preflight, complete local re-proof, five-minute health caching, live pin/proof reload, separate quota and savings lines, and explicit priced OpenRouter choices. Muse was the first admitted kind; later qualifications in this release add the other supported kinds. Default OpenRouter behavior is unchanged.

- **`squad_plan_feature` takes `focus`**, like `squad_code_review`: repo-relative files or folders, and only those are read. A repo too big for every model's window can now be planned against the parts that matter instead of copied into a smaller folder first. The same rules apply: no `..`, no absolute paths, at most 200 entries. For both tools `.` now means the whole repository and `src/./lib.rs` reads as `src/lib.rs` (before, either matched nothing).

### Changed

- Merge MCP quote counterfactual and savings notes across stages; report a new OpenRouter price after an already-consented debate fallback with `PRICE_CHANGED`.

- With the `fail` CLI policy, writer-only stage refusals offer terminal/web recovery choices recommending the priced paid OpenRouter model; no paid call starts without approval.

- Failed MCP runs cancel and drain in-flight work; failed debates save their log folder.

- Muse requires the qualification record shipped with Squad; local proof cannot enable changed installation pins. Bundled receipts identify the qualified build; smoke checks of the final commit provide separate acceptance evidence.

- Record the paid Kimi owned-agent login and tool-denial probes; exclude Kimi after the 122,935-byte stdin probe under -p fails its stdin-only marker check. Remaining isolation, refresh and cancellation proof is recorded explicitly.

- Default Antigravity seats to Gemini 4 Neon medium and suggest Neon presets first; verify availability and the Gemini quota bucket before dispatch.

- Bind Muse 1.4.28 admission to its selected runtime manifest, launcher and interpreter; ignore unrelated old payloads. Refused pins offer install guidance and priced OpenRouter recovery before spending plan quota.

- Owner-accepted known limitation (signed off 2026-12-15): Muse defaults to Contributor mode; Squad passes the Contributor-off flag but verifies only flag acceptance, not server-side behavior. Quotes and proof notices disclose this, and consent remains required before first use.

- The terminal start-menu footer adds the Shift+S CLI-seats hint described above. Existing no-seat browser output, input keyboard behavior and failed-writer stage verbs stay unchanged.

- Give every CLI seat recovery option a typed action in the terminal and web hub, including retry, sign-in, binary confirmation and exact-pin reinstall guidance. Unknown Antigravity failures and timeouts stop without automatic retry. Bind authenticated doctor probes to the admitted digest.

- Keep the Gemini price footer explicit that its stages use OpenRouter. Refused pins require their recorded qualification; local proof cannot expand Muse admission. No-seat output and all eight golden fixtures remain unchanged.

- The terminal and local web front end both show the price and require approval even in YOLO for seat-related OpenRouter choices: Gemini attacks, combine and ruling, and CLI failure fallback policies.

- Scope Gemini seats to Gemini Code Assist Standard/Enterprise (Workspace) logins. Personal AI Pro/Ultra and free individual accounts require Antigravity CLI (`agy`), handled by a separate Squad seat kind, after Google's June 18, 2026 cutoff ([notice](https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/)). Require affirmative Workspace evidence and a supported tier before further requests; check administrator controls before doctor’s authenticated status probe; offer priced OpenRouter (recommended), Workspace sign-in and Back. Preserve the recorded Workspace premium-tier response. The only tested Gemini account gets Code Assist through Google Developer Program Premium (`gdp-premium-tier`). A company-licensed Standard/Enterprise account has not been captured.

- Keep Gemini CLI writer-only after a real five-writer combine exceeded the 150-second target. Route configured Gemini attacks, combine and ruling through priced OpenRouter with `ask`/`fail` policy, including YOLO. Correct per-stage later estimates and savings. Restore the default key screen and Quit footer, preserve buffered cancellation, and return Back from cancelled account checks. Share attack prompt construction without changing no-seat messages; test actual split hostile canaries; offer full proof only for Muse and clarify Qwen remains unadmitted after adding a key.

- Build CLI attacks from explicit task/document parts, preserving quoted attack templates and separators; use consistent document-first wording and retain full Claude/Muse review depth. Writer, ruling, OpenRouter prompts and eight no-seat goldens stay unchanged.

- Refresh CLI support, fixture and historical benchmark records with current qualification and smoke evidence from the final commit.

- Historical measurements from ten matched default-roster idea/feature/review pairs: $16.390257 OpenRouter A versus $0 B, 102 Muse turns and twenty native Claude leader calls. Separate plan-only Gemini/Codex judgments favor A on mean quality; report all scores, order disagreement, two Muse framing retries and one paid A framing repair. Commit exact reproducible cases/initializer and decimal-safe judge means; all twenty v2 documents pass section checks. See the [default-roster comparison report](docs/benchmarks/cli-seats-p4/README.md).

- Historical measurements used 3 complete default-roster pairs instead of the planned 10; the ≥10-pair comparison moved to the Claude Code Squad Leader. OpenRouter scored higher than Muse; Muse-routed Squad is near $0 but lower quality in the measured tasks.

- Raise Muse's combined estimated prompt cap to 60,000 after real 64,960/100,963-input-token proofs with complete leader answers and nonce markers. Overrides only lower it. Check expected leader capacity before writers start and offer priced OpenRouter, fewer writers or Cancel; doctor warns about insufficient caps.

- Historical measurements: Ten small-roster pairs (two writers) and three unmodified default-roster pairs (five writers) completed writers, combine, attacks and ruling. Measured OpenRouter spend reduction was median 100.00% (range 100.00%–100.00%; aggregate 100.00%) for the small roster and median 100.00% (range 45.26%–100.00%; aggregate 70.17%) for the default roster. Plan-billed Gemini and Codex judges assessed independent writer alternatives and final Ultimates in separate calls, both randomized label orders. On comparisons with stable orders and judge consensus, all-OpenRouter A won 8 writer/6 Ultimate pairs; routed B won 0/0. This is a billing comparison, with quality differences reported explicitly. See the [measurement note](docs/benchmarks/cli-seats-p3/README.md) for per-pair scores, agreement, every failure and retained v1.

- README: Custom debate is menu 6, and a new "Other ways to install" section (the installer one-liner, Homebrew, build from source) that the installer's unsupported-platform message links to.

- THEMES.md describes 1.0: `--theme`, `SQUAD_THEME`, `squad theme list` and `new`, `NO_COLOR`; no in-app picker, no links to missing files.

- `.env.example` lists `OPENROUTER_BASE_URL`, `SET_YOLO`, `SQUAD_CHROME` and `SQUAD_CONFIRM_USD`, all commented out.

- Release config and the Homebrew tap script no longer point at docs that do not exist.

### Fixed

- Repair the offline golden-check recipe, include the shipped Haiku default in the fake OpenRouter catalog, and use the lockfile for source installs.

- Preserve routed MCP debate turn and judge backends in saved logs/results. Deduplicate CLI quote notices, scope receipt integrity to used installations, and distinguish changed OpenRouter prices from CLI fallback consent.

- Preselect the labelled recommended debate recovery option in terminal and browser. Back from configured alternatives accurately stops the debate without claiming a changed-price refusal.

- Keep CLI-seat debate recovery across later paid turns: Back returns to Check again, and the role keeps its picked model. Return pre-turn spending failures to the prompt without an empty saved log. Preserve no-seat web event bytes, name configured-alternative approvals accurately, stop recommending a failed OpenRouter retry, and remove the dead seat-overview action with single-Back coverage.

- Bind routed debate recovery answers to their displayed question, require a fresh approval keypress, and price configured alternatives with the debate role's output cap before dispatch. Hide unpriced alternatives and restore recovery after failed alternate planning. Settle the previous actor when switching routes and encode unusual saved backend IDs reversibly.

- Retain and save completed debate turns when a later prompt cannot be planned; show the failed row and end choices without calling the judge. Record expanded paid approval bounds, ignore stale initial-price replies, separate preparation cancellation, and clear web judge/summary recovery state.

- Show actual CLI names before the first answer. A grown OpenRouter prompt shows **Debate price changed** with Approve (recommended), Use another configured model when available, and Stop; Esc stops. Paid recovery failures show the OpenRouter error. Pick a seat recommends the first seat and has one Back/Esc exit.

- Fix two races for debates with **no CLI seats** too: the terminal ignores a current-id quote received outside its pricing phase instead of sending Decline, which could cancel pending work; web Stop assigns a new debate id so late events cannot reopen the stopped run. Frozen goldens and no-seat web DOM bytes remain unchanged.

- Save the actual backend with each routed debate turn, retain older-log reading and no-seat log bytes, and show the completed paid judge model after recovery.

- Keep newer debate recovery and consent screens when an older background browser snapshot arrives late.

- Consume debate automatic paid fallback allowances when dispatch starts, including failures, once per role across all rounds. Require fresh consent after exhaustion or a larger actual prompt; ignore stale replies during consent. Back returns to recovery choices, and failed-summary Back keeps the completed debate finished. Show the OpenRouter error after a paid override fails, scope health rechecks, and show human prompt labels and routed web headers.

- Share debate quote labels and summary prompts across both runners; compare scripted prompts, transcripts and logs in a sync test. Add Muse/Claude transport, MCP pricing, automatic-policy exhaustion and duplicate web recovery regressions.

- Debate plan seats isolate queued decisions from later recovery, cancel stopped
  checks and calls, and preserve configured fallback behavior for OpenRouter roles
  in mixed debates. Paid bounds count once per routed role.

- Debate prices name the CLI actually used; browser and saved-log judge labels
  follow the backend that answered. Routed quotes pause YOLO even at $0.

- Doctor no longer reports "admission failed" for an admitted Muse pin that is not ready, or for `squad doctor --seats --prove muse`.

- Correct Muse pin recovery by failed field; safely reap smoke runs on interrupt, termination and hangup. Reject special-file credential sources.

- Repair CLI-seat path/model Enter so it preserves typed values unless a suggestion was explicitly selected. Keep rejected input editable, check version admission before login, and complete home/dot prefixes. Explain how to re-enable saved seats while off; disable all saved debate roles too. Give shadow and disable reviews one safe recommended option. Keep paths, digests and models visible in the compact Save review, with an explicit scroll cue for longer details.

- Prevent OpenRouter escape/Back panics and repeated web replies leaving a waiting screen. Keep typed input and suggestion selection consistent, make unmatched filters stay put, list Qwen/Codex as unavailable, and restrict seat setup and host path details to local web. Disable all clears saved debate roles, which can now be assigned through the same walkthrough.

- Preserve sign-in and settings-recheck recovery in both interfaces. Give tool safety events precedence over stream ordering errors; accept final-result responses when text deltas are absent, parse stderr diagnostics per line and ignore them after terminal success.

- Extend the shared ancestor-marker guard for Muse, Claude and Gemini (and the other CLI kinds) with agent/Jujutsu, Mercurial, repo/citc and codeium YAML markers. These prevent ancestor customization from reaching a private call.

- Give Gemini bare positive controls the existing 240-second production ceiling, with no retry, after a live 180-second false-negative timeout. Check hostile text and reasoning independently across interleaved deltas.

- Preserve Gemini capacity/quota stderr at timeout and stop without retry; give doctor account checks a separate cancellable 30-second budget and report account details. Refuse present non-string tier ids while retaining the missing-id STANDARD default.

- Keep every Gemini process timeout terminal, without retry. Pass run cancellation through planning health checks and show Gemini stage policy in doctor and seat price screens.

- Reject hostile Gemini/Qwen smoke leaks in streamed text or reasoning even before Safety; consult Gemini/Claude admission records before health probes, apply argv admission to every implemented kind, use human doctor account words and recommended-first quota advice, and clarify developer-only Qwen qualification.

- Supervise bare Gemini/Qwen positive controls as process groups through every exit path. Require every Qwen surface, including independently named extension MCP and the agent answer, in decoded/joined assistant text with partial messages enabled; exercise both real smoke control call sites with per-surface omission fakes.

- Align Gemini/Qwen missing-binary advice with the recommended OpenRouter option; exercise Qwen argv under explicit test admission and account cancellation through its stop token. Use typed EPERM detection, narrow build-shim inventory exclusions, and document the benchmark-only budget guard and startup account-check race.

- Bound Gemini account refresh and checks to the caller deadline and cancellation token. Mirror the pinned CLI’s capability rules: absent/false admin applicability is inert (including `{}`), present non-boolean values and non-objects refuse, and applicable controls require audited types. Missing tier ids use the CLI’s STANDARD default; malformed projects and unknown MCP shapes refuse. Cap Gemini processes at 240 seconds before the first five-minute admin poll. Require every Gemini bare customization control, join its streamed text before checking canaries, and fix extension server naming and native skill activation.

- Check the Gemini account before any model process: ask Google `loadCodeAssist` then `fetchAdminControls` (token from the private copy, refreshed in memory) and refuse accounts whose administrator delivers `requiredMcpServers` (inject) or MCP rewrites, with cause-specific recovery; controls that only restrict pass. Document every admin control by capability. The qualified login is a Workspace account with no controls delivered, so scope is no longer "individual accounts".

- Delimit native-seat requests separately from reviewed code and PRDs before appending mandatory nonce-envelope instructions. Keep strict extraction; retain redacted raw attacker replies and exact prompts in the development benchmark runner, and enforce its optional per-kind model-call budgets across retries/resumes.

- Fix a macOS flake where a loaded Mac turned `Cancelled` into `LocalFailure`: `killpg` answers EPERM while the last group member is still exiting, so the supervisor now allows a bounded window for exit evidence.

- Make runtime-package digests independent of the install location, skip node-gyp build shims in package inventories, and report a missing Gemini or Qwen binary with its path. Add `scripts/dev/cli-seat-gemini-system-proof.sh`, a Gemini mode for `scripts/dev/cli-seat-smoke.sh`, and a `mixed` arm for the full-pipeline runner. README gains a supported-CLI table.

- Settle CLI safety evidence after process cleanup even when a protocol or pipe error arrives first; make Muse contention tests wait for actual lock contention. Clear spark pixels on layout changes, cache text masks and invalidate them on text/layout/viewport changes, and wait for a ready hand-off prompt in the browser flow.

- Repeat streaming secret redaction until a pass changes nothing, so removing one secret can never join and release another.

- Give a half-written Claude policy file up to one second to settle (polled every 25 ms) before refusing, while complete managed policy is still refused at once; fixes a false refusal on slow machines.

- Route Claude doctor failures to actionable cause-specific CLI recovery and retain leader capacity warnings.

- Distinguish missing tokens and binaries; recommend OpenRouter after an inconclusive account-check retry.

- Verify each smoke customization surface independently, move policy reads off the async runtime, and derive native combine metrics from saved output.

- Accept Claude 2.1.346 inert thinking-token and UI-render system events with only observed fields, while refusing hooks and unknown events. Identify rejected event type/subtype names in protocol diagnostics without including event content.

- Repair Claude binary confirmation with a tokenless version probe, run doctor before counter locks, share one doctor per health check, preserve runtime recovery and distinguish inconclusive checks from applied managed settings. Refuse unknown policy defaults and system events; add the opt-in five-step production smoke script.

- Close Claude qualification and streaming gaps: reject non-inert remote managed settings, unfinished drains and manufactured PROVEN values; preserve startup errors and classify failures without model text. Redact tokens across text/thinking deltas and final answers, clamp prompt caps, validate model names and use Claude-specific flag exclusions. Remove unavailable Claude proof recovery, distinguish missing Linux tokens from macOS unavailability, cache checked built-in inventories without drain-path panics, and repair macOS zombie-group assertions. Add recorded-stream and fake Claude leader coverage. See [CLI seats](docs/cli-seats.md).

- Use the resolved seats.env path in doctor recovery and a shared before-writers capacity check. Size each writer from recorded maxima plus 5%; treat Design as uncalibrated. Keep measured five-writer feature/review runs admitted and share seat display names.

- Remove hosted-CI timing flakes: inject the web session clock to test exact absolute expiry, and count streaming render work instead of bounding wall-clock frame duration. Document that roughly $12 in baseline spending led to deferring further Muse-led default pairs to the Claude-led comparison.

- Calibrate leader-capacity estimates from recorded idea/feature/review writers and share the Muse answer reserve across preflight and dispatch. Consolidate skipped-writer filtering, save stable stage names with legacy reads, and clarify capacity recovery and named Squad Leader fallback quotes.

- Restore umask-controlled run-file permissions and the original no-seat leader catalog error. Use CLI-specific priced fallback takeover notes, omit MCP counterfactuals when seats are off, exclude skipped writers from later prices, and share typed leader-capacity recovery between doctor and the engine.

- Fix remembered CLI overflow at the complete-prompt check, count paid fallback only after dispatch, and count re-approved combine estimates once. Build each paid fallback chain once.

- Finish CLI/OpenRouter turn records explicitly after cleanup, including cancellation; recover poisoned record-write locks. Record checked flag/login values through one seat-record builder. Preserve the original no-seat errors and run-file permissions.

- Doctor gives workspace/flag repairs instead of recommending unnecessary proof; Muse prompt overrides can only lower the proven 60,000-token cap. Disabled CLI calls have a typed outcome; path entry has one instruction. Slow-inventory queue regression checks serialization directly.

- Fix CLI-seat proof scope by OS, local dispatch queuing, 80×24 recovery menus,
  Muse's proven token cap, and actionable doctor/proof/call-cap messages.

- CLI seats now fail closed on unknown Muse launchers or missing runtime pins. Doctor shares local-proof readiness with dispatch and reports held writer kinds as blocked. Recovery keeps active input, cancelled proofs recommend Back, and inventory contention has a cancellable three-check limit.

- CLI writer recovery retains every concurrent failure and every quote-time seat problem. Leaving a member out works on later ideas and code jobs in the same session.

- Muse uses the shipped version’s Linux admission proof; macOS and other pins require a new reviewed shipped record; local proof cannot enable them. Proof screens show quota use and distinguish cancellation from failure; local web recovery text follows the actual problem.

- Slow Muse inventory checks no longer hold the daily counter lock. Lowering concurrency preserves in-flight accounting. Savings now reflect net shared-model cache effects, and terminal, web and estimate retain all quote notes.

- Approved CLI writer runs save secret-free per-seat kind/version/model/flags/auth records in `cli-seats.json`; older folders remain readable. Validation docs record the real missing-marker answer and explicit retry.

- CLI writers now distinguish skipped work and proof failures, retain every seat problem, recheck integrity after bounded counter waits, and show the CLI seats’ gross OpenRouter counterfactual separately from net estimated OpenRouter savings, including shared-model cache effects. Muse logged-out, quota and malformed-event outcomes stop without automatic retries.

- CLI-seat confirmation accepts internal Qwen package symlinks, recognizes native Codex installs without a standalone marker, and identifies Gemini by its own package manifest before bounded traversal. Version 2 runtime pins bind link text and file digests; earlier runtime pins need confirmation again. Refused interpreter PATH candidates no longer hide later safe entries.

- CLI-seat hashing and inventory rechecks run on the blocking pool and share file digests within a run. Doctor uses production health results, explains gate/pin reasons, names the actual configuration source to repair and reads daily counts without creating locks, including on read-only storage. Filesystem failures include the private-workspace message, path, cause and next step; confirmation timeout and spawn errors also give a next step.

- Probe cleanup retains the exited leader until group TERM, grace and KILL complete, then reaps it. An idea-mode rendered price-screen golden from unmodified main now protects the user-visible quote text and options.

- CLI-seat integrity checks now cover known package chunks, dependencies and native payloads. Local process failures do not retry as CLI exits; TERM failures still run KILL, reap and integrity checks. Fixed child HOME/PATH values take precedence over pass-through values.

- Doctor uses one shared seat footer and explains truthy off switches accurately. Pin replacement recognizes tabbed and spaced `export` lines.

- CLI seat pins now replace earlier launcher/interpreter pins completely, and diagnostics honor seat-off settings. Probe timeouts clean up their process groups and report workspace failures with the affected path.

- CLI seat configuration names are checked for typos. Doctor explains how to repair seat configuration and reset an unreadable daily count.

- **"Leave out the tests" no longer looks impossible for no reason.** Squad reads at most 6 MB of code and reads tests last, so in a big repo the size limit can cut every test before it is read. The fit check then reported `hasTests: false` and `no_tests: "not possible"`, and the `FIT_PROBLEM` message still suggested `no_tests`. Now the report counts the tests the size limit cut (`testsCutBySize`), `no_tests` says why it cannot help, the message names only the choices that can (a swap when one fits, and `focus`), and the terminal and web fit screens say how many test files the limit already cut (all of them, or some with the rest still removable). `howToChoose`, the start error and the next-step hint no longer suggest `no_tests` when it cannot help.

- **A `.env` in someone else's repository can no longer run its own program or redirect your key.** In the folder you launch in, the `./.env` may belong to a repository you do not trust, so `SQUAD_CHROME` is never read from it. `OPENROUTER_BASE_URL`, `SET_YOLO`, `SQUAD_DAILY_MAX_USD` and `SQUAD_CONFIRM_USD` are read from it only when its `OPENROUTER_API_KEY` is the key Squad uses (a different key, or none, means it is not yours); otherwise only values that make Squad safer still apply (`SET_YOLO` off, a lower cap or confirm limit), and the rest are ignored without a message. `--env-file` and the config-folder file are always trusted. `squad setup` run in such a folder drops those lines from `./.env` (and says which) before it saves your key there; the YOLO toggle never writes `SET_YOLO=1` into a `./.env` that is not yours.

- **A crafted base URL can no longer send your key over plain http.** The check that allows `http://` only for this machine now reads the host the way the HTTP client does, so `http://evil.example\@127.0.0.1/...` is refused (a backslash acts as `/`, which made the real host `evil.example`). `https://` anywhere and `http://` to `localhost`, `127.0.0.1` and `[::1]` still work.

- **`SQUAD_THEME` and `SQUAD_FX` in your env file now work.** `.env.example` offered them, but only the process environment was read. Order: `--theme`, then the process environment, then the env file, then `<config-root>/theme`. A bad `SQUAD_FX` value in the file is ignored rather than turning colour off.

- **`squad --help` and `squad mcp --help` list `squad_design_review`** with the other MCP tools.

### Removed

- 25 unused internal functions in `squad-ui` and `squad-cli` (no behaviour change).

## [1.0.1] - 2026-12-09

### Fixed

- **Esc stops a repository read the screen is still showing.** The read runs on a worker thread. A key was applied only after the app took a result that had already finished but had not been drawn, so Esc (stop reading, while that line is up) left for the menu. Keys during a read are handled first. Esc stops the read and stays on the repository screen; a second Esc goes back. A highlight moved while that line is up stays on that row when the result appears.
- **The installer speaks 1.0.** Its next steps say `squad setup` saves your key and `squad` opens the start menu (not "the room"), and removal messages talk about config and data instead of sessions.
- **The Homebrew formula installs what the archive holds.** It no longer asks for shell completions and a man page that 1.0 does not ship (`brew install` would have failed), and its description is the 1.0 one.
- **An archive tag no longer starts a release.** The Release workflow runs only on a `vMAJOR.MINOR.PATCH` tag, or that tag plus a hyphen and a prerelease suffix. `archive/v1.0.0-draft` matched the previous pattern because it contains `1.0.0`, and a junk suffix on a version tag would have started the plan job and then been rejected.

## [1.0.0] - 2026-12-08

Squad 1.0 is a rebuild. Ask "What do you want to plan?", five AI models each write a complete PRD at the same time, and the Squad Leader combines them into one Ultimate PRD. One OpenRouter key runs everything.

### ✨ Highlights

- 💡 **Plan My Idea.** Five writers (Gemini Neon, GPT Sol, Grok, Haiku, Kimi) draft in parallel, live in tabs; Opus combines the best of each into the Ultimate PRD, and Blow it up attacks it and writes v2.
- 🧩 **Plan a New Feature** and 🔍 **Code Review** read your whole repository first, so plans and findings cite real `path:line`.
- 🎨 **Design Review** screenshots a page (desktop and phone) and has vision models review it.
- 🥊 **Debates.** Two models argue a question and a third judges, with defaults or your own picks.
- 🌐 **Web front end.** `squad -w` opens Squad in your browser; `squad -w all` serves it over HTTPS with a login token, for your phone.
- 💸 **You see the worst-case price before anything is spent.** YOLO (`-y`) skips the price screens for a session; the daily cap (default $150) always applies.
- 🤖 **MCP server**, so coding agents can run every mode.

### ⬆️ Upgrading from 0.8.0

- 1.0 replaces the 0.8 room app (rooms, chat, tournaments and sessions are gone). It does not open or delete anything 0.8 saved.
- Plans are Markdown files in `./squad-prds/` (debates in `./squad-debates/`) under the folder you start Squad from.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- **New web icon: the crew.** The header's "S" tile and the browser-tab favicon are now the group mark (one person in front, two behind), drawn with `createElementNS` in `web/icons.js` (`brandMark()`) and as a data-URL SVG that passes the page's CSP. The terminal is unchanged.

### Added
- **Web front end: live effects while calls are in flight.** The long waits (writers drafting, the leader combining, attackers running) used to sit still between milestones. Now a "squad at work" rail shows one cell per live worker in its signature colour: a ticking clock, what it is doing (drafting, combining, attacking, ruling), the characters received so far (updated as the words stream, a few times a second), and a trace of the real streamed chunks scaled to that worker's own busiest moment (a flat scanner while the call is silent, a spike per chunk, a wash and sparks in the cell's text-free bottom band when a draft lands); a cell is also a shortcut to that worker's tab. The combine shows the finished drafts feeding the leader, one packet per chunk. A 4 px squad bar stays fixed at the top of the viewport, live tabs and the open panel get a signature edge, and the WebGPU grid keeps a low swell while any call is open and rings on real events (a stage change, a burst of chunks), never on a timer. All of it is canvas 2D and CSS, so iPhone Safari without WebGPU gets it. Reduced motion or Effects off: nothing moves, but the clocks and counters keep counting and live workers show a hatched mark instead of a solid one. The clocks and finish times live in one tracker fed by the event bus, so opening a draft in the reader and coming back shows the same clocks and real durations. Marks use each writer's readable signature colour (3:1 or better in light and dark), cell text stays at 4.5:1 in every state, and on a phone the rail is a slim two-column list with a thin trace and a fixed height for the whole phase. The effects loop pauses while the rail is offscreen, draws at 30 fps, cleans up its observers and listeners when the view goes, and redraws at once when Effects is toggled. Tapping a cell moves focus to its tab. New e2e spec `live-fx.spec.ts`; `mock-openrouter.py` takes `MOCK_LEAD` (seconds of silence before the first word) to rehearse a long wait; the overlay check ignores the 4 px squad bar.

- **🎨 Design Review (menu 4, MCP `squad_design_review`).** Type a page address (http, https or localhost; optionally the repository on line 2) and Squad captures it with an installed headless Chrome or Chromium (`SQUAD_CHROME` overrides the search): desktop 1440x900, narrow 390x844 and a tall desktop shot, saved in `design-evidence/` with an index. Vision-capable models review the screenshots (sent as `image_url` data URLs) against Picaso's eight design criteria, with every finding tied to a screenshot region; anything a still cannot show is NOT IN EVIDENCE, and Blow it up gets a new `NOT IN EVIDENCE` finding type. With a repo path the code pack is included so fixes cite `path:line`. Text-only models are swapped for the fallback on the fit screen (or skipped by the choice you make). The output is `<site>-design-review.prd.md`. Image prices (`pricing.image`, plus a 4,000-token bound per image) are in every call's worst case, so the quote, YOLO, the daily cap and the MCP `max_usd` gates cover them. A missing browser or a page that does not load stops before anything is sent, with three options.
- The start menu now has eight items (Design Review is 4; Start Debate 5, Custom debate 6, saved runs 7, Quit 8); the help text and README are renumbered.
- **Web front end (preview), Phases 1 and 2.** `squad -w` (or `squad web`) serves Squad to a browser instead of the terminal. `-w local` (the default for a bare `-w`) listens on 127.0.0.1 and prints `Squad web: http://127.0.0.1:PORT/#token=...`; the token works once and trades for an `HttpOnly; SameSite=Strict` cookie. `-w all` listens on every interface over native TLS (rustls) and refuses to start, exit code 2, unless `--tls-cert`, `--tls-key`, `--public-origin` (https only) and a token of 32 or more characters (`--web-token-file`, a private 0600 file, or `SQUAD_WEB_TOKEN`) are all given, naming every item that is missing or wrong. `-y/--yolo` combines with both (`squad -y -w all`); `--port`, `--no-open`, `--web-allow-path` and the `SQUAD_WEB_*` variables work with either. Host, Origin and CSRF checks, a 20-failures-a-minute lockout, and path confinement to the launch folder (and its git root) plus `--web-allow-path` folders.
- **The engine over HTTP and server-sent events.** `GET /api/state`, `GET /api/events` (monotonic ids, `Last-Event-ID` replay from a 2,048-event / 4 MiB ring, a fresh snapshot when the cursor is too old, 50 ms text coalescing, 15 s heartbeats), `POST /api/cmd`, `/api/saved`, `/api/repo/*`, `/api/doc` (Markdown rendered on the server with raw HTML shown as text), `/api/handoff`, `/api/themes`. Every price carries a `QuoteKey`: a stale tab or a double click gets a 409 and sends nothing to any model. YOLO, the quote-first rule and the daily cap behave exactly as in the terminal app; `run.json` is written the same way.
- **Web front end, Phase 3: the real browser interface.** Vanilla ES modules and one stylesheet, embedded in the binary (no CDN, no fonts, no build step, strict CSP: styles are set through the CSSOM, never inline). Every terminal flow: start menu, idea, repository and feature, Code Review, Design Review (new `submit_code` mode `design` with the page address checked first), fit check, price screen (worst case, typical, approve or cancel), live writer tabs with prompt and thinking folds, combine, Blow it up with a per-attacker story log in the terminal's own lines, hit counter, camera (`v`) and ruling tally, milestone banners, the finale with a copy-to-clipboard hand-off prompt, a reader for server-rendered Markdown, debates with the judge hidden until it has ruled and a timed reveal, saved plans and debates, YOLO and the daily cap meter. Model and user text is only ever set with `textContent`; the one `innerHTML` is the server's own rendered Markdown. Effects respect `prefers-reduced-motion`; the background is a WebGPU shader tied to real activity, with an honest static fallback.
- New API pieces: `GET /api/info`, `typical` on every quote, `verdict` and `debate_defaults` in the state, `banner` and `short` on milestone events, `git` on repository scans, `signatures` on `/api/themes`. The theme table is now squad-ui's own (`squad_ui::theme::data::BUILTINS`); the copy in `web/themes.rs` is gone.
- `scripts/dev/mock-openrouter.py` and `scripts/dev/web-demo.sh`: a fake OpenRouter and a launcher for trying the web interface at no cost.
- **Web review fixes.** (1) Slow or silent clients are cut off: hyper now has its timer, so a connection must send each request head within 15 s, and at most 256 connections are open at once (extras are dropped). (2) A page reload no longer loses the CSRF value: `GET /api/session` returns it to a cookie-authenticated client, and the page asks for it on load. (3) The session cookie is `squad_session_<port>` (local) so two `squad -w` do not overwrite each other, and `__Host-squad_session_<port>` (Secure, Path=/, no Domain) with `-w all`. (4) Only credential attempts (sign-in and bad Bearer headers) count toward the 20-a-minute lockout; a valid cookie is never locked out, the failure map is capped at 4,096 addresses and IPv6 is keyed by /64. (5) `yolo_resume` does nothing unless the run was paused, so a run started with YOLO off keeps asking for each price. (6) `/api/repo/scan` and `/api/repo/files` use the confined folder itself (no climb to the git root), so listings and stats match what is packed. (7) `SQUAD_WEB_*` lines in the env file now work (process environment still wins). Also: sessions end after 12 h idle or 7 days, the local bootstrap token expires after 10 minutes, the browser is opened through a private 0600 redirect page so the token is not on a command line, and `-w all` sends HSTS.
- **Web front end, fix round 1.** Security: a web Design Review now refuses link-local and cloud-metadata hosts like MCP does, the stale fit panel can no longer take the price screen's keys, the price screen's Approve stays disabled for 700 ms, ignores key repeat and never takes focus before that, and `/api/info` looks up the git root off the async threads. Design: the Ultimate and v2 paths reach the page without a reload (Read and Build work at once), milestone banners and title cards live in a reserved zone in the run header instead of covering text, Effects off stops the GPU loop and is remembered, number keys work on every list (Camera moved to `v`, `c` copies the hand-off prompt), the price screen shows the total and Approve first and the per-call table after, the Next list sits above the documents when it holds a decision, a new run opens on the first tab, tabs scroll sideways in one row, finished documents take their natural height, themes are pulled to 4.5:1 contrast, one recommended action on the finale, held money is shown apart from spent money (`held_micros` on the daily total), review modes say review not PRD, empty-field errors appear on the field, and a software WebGPU adapter counts as no GPU.
- **Web front end, fix round 2.** Money: idea, feature, question and URL boxes are emptied once a run starts, so a new plan never begins with the last one's words (a YOLO run was once paid for "...drink waterA shared grocery list"); the price screen says "This can stop at your $5.00 daily cap: $X left today" when the worst case passes what is left, and the headline typical cost shows two decimals. Contrast: every writer's signature colour is pulled to 4.5:1 for text (`--sig-text-N`), pale swatches get an outline, themes are checked against the hover and panel tint too, and `scripts/dev/contrast-check.js` measures every text over all 18 themes (minimum 4.56 on every screen, battle lanes included). Blow it up: the page now switches to the fight when the first attacker starts, "Blow it up started" waits for the approval, and a saved plan fills its lanes and total from the saved findings. Layout: no sideways scroll at 390 during a run (the tab strip is contained, with edge fades and the selected tab kept in view), a one-row header at 390 with the "Spent today" label and 18 px text, tab sparks are rubbed out wherever text is (`scripts/dev/overlay-check.js` now also reads the spark canvases), a debate shows its verdict and Next above the rounds and moves focus there, the hand-off actions sit above the prompt and copying shows a toast. Also: the repository step moves focus to the preselected choice once the scan works (so `1` picks it), eyebrow labels are gone, title cards use sentence case, a writer that needed a retry says "retried once", the Effects switch is plain text under a system reduced-motion setting, Design Review without a repository shows the page address, the page title names the screen, and the sign-in screen says how to back out.
- **Web front end, fix round 3.** Back and Esc work again on the idea and repository screens after a cancelled price (the server screen is reset first); a cancelled price keeps what you typed, and the boxes empty only when a run starts; the Blow it up "Findings landed" counter counts up monotonically (one loop, no repaint of the total); the fight log always shows its last line; the fit check focuses its recommended choice, names writers by nickname, and hides the trim options when trimming cannot make the code fit; leaving a run whose writers are done but not combined asks first (Stay is the recommended choice), and the Next list gains "Back to the menu"; the header keeps its height when money is held and the effects badge no longer pushes the tabs at phone width; writer tabs say writing, done or failed to screen readers; the reconnect banner says when Squad restarted; the YOLO switch keeps a visible on or off at phone width and the Pause key hint is exposed; polish: no code ticks in headings, GPT and GLM in capitals, no double brackets in choices, proper theme names, no empty Thinking bar, no leftover title card, no stray rule at the top of the reader.
- New `src/auth_token.rs`: the private token-file code the MCP HTTP server used, now shared with the web front end (no behaviour change for MCP).
- **Web front end, Phase 4: the Playwright end-to-end suite and its CI job.** `tests/web-e2e/` (TypeScript, `package-lock.json` committed) starts the fake OpenRouter and `squad -w local --no-open --port 0` itself for every test and drives the real page in Chromium: sign-in with the one-time link, fragment stripped, reload keeps the session, the link works once; Plan My Idea end to end (price, the 700 ms Enter guard, approve, streaming writers, combine, Blow it up, finale, copy hand-off), cancel and Back keep the typed idea, the next plan starts empty, and the text the mock received equals the text typed; YOLO from `-y` and the switch (price screens skipped, `.env` untouched, the daily cap still stops it, the cap warning on the price); a failing writer and its retry; the fit check (recommended swap focused, then the price); Code Review and Plan a New Feature on a git fixture; Design Review end to end with real Chrome screenshots (skipped with a message when no Chrome exists); both debates to the verdict, save, reopen from Saved; saved plans reopen with the same battle numbers; digits pick options; 390x844 and 1440x900 never scroll sideways; reduced motion and the Effects toggle; `overlay-check.js` (0 overlaps, sparks really drawn) and `contrast-check.js` (4.5 or better on every screen and in all 18 themes) run inside the tests and fail them; `-w all` refusals and the HTTPS login; unauthenticated `/api/*` is 401 and a wrong Origin, Host or missing CSRF value is 403. A new CI job, `web interface end-to-end (Playwright)`, builds the release binary and runs the suite headless in its own job (the Rust jobs are untouched), uploading the report, traces and screenshots when it fails. README: "Running the browser tests".
- Mock and check tweaks for the suite: `mock-openrouter.py` takes `--port 0`, records every chat request to `MOCK_LOG`, and quotes the section it names (a short design review no longer produced findings for sections that do not exist); `overlay-check.js` reads `window.__overlaySeconds` and can be ended early with `window.__overlayFinish()`; `contrast-check.js` skips text that has faded out completely (a finished title card).

### Fixed

- **Release builds run again.** The release workflow passed dist's whole manifest, changelog text included, between jobs; GitHub dropped that output as one that "may contain secret", so every build job was skipped and the release had no binaries. The job outputs now leave out the changelog text (release notes come from `scripts/release-notes.py`).
- **Phone rail names are no longer cut off.** With DejaVu Sans a bold "Deepseek" needed 77 px of a 64 px slot at 390 px once its clock and count showed. On phones the rail uses regular-weight names, a slightly smaller count and tighter spacing (the name now gets 70 px).
- **The web header fits a 360 px phone with wide system fonts.** With DejaVu Sans (Linux) and a $150.00 cap the theme button sat 21 px past the screen edge. Below 381 px the header's gaps, mark and money text are a little smaller; the phone test now uses a $150 cap.
- **A streaming smoothness test no longer fails on busy CI runners.** `six_streams_of_twenty_thousand_words_stay_smooth` keeps its 250 ms slowest-frame limit; its whole-run limit is now 60 s, enough to catch work that grows with the whole text without failing a loaded debug build (21-24 s measured on hosted runners).

- **Signing in after a restart loads the new scripts.** An open tab that fell back to the sign-in form after Squad restarted kept running its old JavaScript once you signed in. A successful sign-in now reloads the page (path and query, no hash); it only runs from the submitted form, so a failing state call afterwards shows the form instead of looping.
- **The page and its scripts are revalidated.** Non-API responses now carry `Cache-Control: no-cache` (the API keeps `no-store`), so an upgrade is never hidden by a cached `app.js`.
- **Phone top bar.** At 390 and 360 px the "Spent today $0.00/$150.00" amount no longer runs under the YOLO switch: the budget box keeps its full content width, YOLO on or off.
- **Web front end in Safari (WebKit).** At phone width the page scrolled sideways: the screen-reader-only YOLO hint kept its single-line text width, and the invisible colour-theme select spilled past its 44 px box, so WebKit counted both as page width. Hidden text now wraps inside its 1 px box and the theme box clips its select. Also, on an empty Saved list the Filter box kept keyboard focus in Safari after it was hidden, so pressing 1 typed into it instead of picking Plan My Idea; the box is now released first. The end-to-end suite runs in Firefox and WebKit too ().

- **Web debate Stop matches the terminal.** The button promised a judge but stopped with none. It now opens the terminal's choices: Keep going (recommended), Finish this turn then judge what exists, or Stop without a judge and go back to the menu.
- **A code-pack test no longer depends on inode reuse.** The swapped-file test holds the checked file's inode with a hard link, so Linux cannot hand the same number to the replacement (it failed on the ubuntu CI runner).
- **Empty files are in the code pack.** An empty `__init__.py` is now sent as a header with no body (`=== path (0 lines, empty file) ===`), so reviews stop calling existing files missing. The code prompts also tell writers that files listed as left out exist but were not sent. Binaries and lockfiles stay out.
- **The ruling tally counts each attack ID once.** A row "B-D1 + C-D1" plus a later row "C-D1 | MERGE into B-D1" no longer counts C-D1 twice (the habit-tracker ruling showed 24 found from 22 distinct IDs). When rows disagree the strongest verdict wins: ACCEPT, then MERGE, then REJECT.
- **Typical cost no longer underestimates the combine.** The typical output sizes are re-derived from the real run files (writer 4.6k, combine stage 11.5k, ruling 11.3k tokens) and the attackers and ruling are priced on the Ultimate PRD's real size. Typical stays display-only and never above the worst case.

- **Code-mode screens no longer cut their words at 80x24.** The hand-off panel's helper line wraps and keeps its box tall enough; the finale shows the final plan and findings paths whole (wrapped at `/`, never middle-ellipsized); the combine tab's `Next:` row wraps. A writer skipped because its model id is not in the catalogue now shows as `⤼ name skipped` in the tabs and heading (no `×`, no `r Retry` key), and its choices are Continue without it (recommended), Change the model in settings (`squad setup`) or Quit.
- **MCP round 3.** (1) A start tool called with `{}` (or missing `idea`, `feature`, `repo_path`, `url`, `question`) now returns `MISSING_ARGUMENT` naming the field with a `Next:` step (for `repo_path`, the allowed folders) instead of a raw deserialization error; the schema still lists the field as required. (2) `NEEDS_SELF_CONFIRM` advice follows the numbers: it suggests lowering `max_usd` only when the worst case already fits under the threshold, otherwise it says the run needs a human confirmation or `--allow-self-confirm` and suggests a smaller scope. (3) `squad_quote` notes label the engine's figure "Writers: typical about $X" and add "Total typical for the whole run ... about $T". (4) After a successful `squad_run_cancel`, `squad_run_status` reports `cancelling` (never `running`) until the drain ends, then `cancelled`.

- **Blow it up reads a leader answer that forgot `# Changed sections`.** When the heading is missing but, after the rulings, headings match the Ultimate PRD's own numbered top-level sections, those are spliced into v2 by heading as usual (unknown sections are still reported, never appended; if nothing matches, v1 stays with the same message). The rulings tally now counts `B-D1 + C-D1` as two findings and `ACCEPT (merged)` as one accepted plus the rest merged. The ruling prompts state the required shape explicitly.
- The NOT IN CODE check in Blow it up now searches only code files: a README or doc that promises a feature no longer makes the finding "Missing: that feature" look present, so real attack findings survive; a genuine false NOT IN CODE is still dropped.
- Citation-fixer notes no longer pile up across runs in one session or repeat on retries: they are cleared when a new run's writers start (and when the pack is forgotten) and kept once per PRD.
- Money shown for a bound ("up to ... cost not reported") rounds up; money actually spent rounds half-up, in the TUI and in debate totals. MCP Plan mode `typicalUsd` (and `withCachingLikelyUsd`, now the same number) is a real typical below the worst case instead of falling back to it; documented in `docs/mcp.md`.
- **Web review fixes, round 2.** (1) `SQUAD_WEB_TOKEN` is accepted only from the process environment, and `SQUAD_WEB_*` lines only from `--env-file` or the config folder's `.env`, never the working folder's `./.env`, so `squad -w all` inside someone else's repo cannot pick up their token. (2) The browser redirect page now lives in Squad's data folder (`run/`), not /tmp (snap browsers cannot read it), is removed on Ctrl+C as well as after 30 s, and stale ones are cleaned at start. (3) Local sessions no longer idle out (the one-use link left no way back); `-w all` keeps the 12 h idle limit, and an open event stream refreshes its session. (4) HSTS is `max-age=86400` with no `includeSubDomains`. (5) "Spent today" rounds half-up like the terminal screen; 32 connections per client address inside the 256 total.

- Code runs now give every bare `file.ext:line` citation its full repository path when the pack has exactly one such file: each writer's PRD (and its format repair), the Ultimate PRD and Ultimate v2. Counts of rewritten and ambiguous citations go to the combine analysis file (or the audit when there is no analysis) and the Blow it up findings.
- The price screen's "skipped writer" heading and its "at most" token explanation now come from the engine instead of being rewritten at render time.
- Two flaky design tests (saved evidence, oversize screenshots) no longer share a fake-browser script path and retry a "Text file busy" exec.

- **Code-mode screens (r1 UX fixes).** A folder that is not a git repository is named as such ("<folder> is not a git repository: Squad will read every text file under it (N files)") with Read this folder anyway / Change folder / Back, Change folder recommended under 5 files and Read anyway recommended above. An empty repository no longer preselects a dead "Read this repo": that row is shown as "nothing to read here" and Change folder is recommended. "What to do now" says "in the repository <path>" for Code Review, Plan a New Feature and Design with a repo (new empty folder stays for Plan My Idea and a bare page), and the hand-off prompt now names the same final plan file the finale shows. The price screen keeps the worst-case total and the Enter/Esc options on screen at 80x24 (detail lines give way), explains that the token figure is an upper bound, and its heading counts only writers that will run ("Two PRDs ... broken skipped: ..."); a writer skipped before any call says so instead of claiming every attempt was tried. Finale guidance wraps instead of truncating, the left-out list has a labelled "Back (recommended)" option, and money actually spent is rounded half-up so the screen matches `run.json`.
- **Code pack file reads are pinned to the earlier lstat.** The opened file must be a regular file with the same device and inode as the lstat taken before the checks (a file renamed over it or a swapped parent is skipped), and the open is non-blocking so a swapped-in FIFO cannot hang the read.
- **Code-mode citations are full repository paths.** Writers, combine, attackers and the ruling are told to cite the exact path from the pack header `=== path (N lines) ===`, never a bare file name (26% of cited lines were bare in the first measured runs). `Pack::qualify_citations` rewrites a bare `name.ext:line` to the full path when exactly one pack file has that name and lists the ambiguous ones.
- **Documented-but-missing mechanisms are NOT IN CODE findings.** The review prompts now treat anything the README, docs or comments promise that the code does not implement (a rate limiter, a logout route) as a finding with the documentation citation and a `Missing:` line.
- **MCP start tools share one description per parameter.** `max_usd`, `request_id`, `receipt_id`, `wait` and `fit` are described identically in every start tool's schema (`SHARED_PARAMS`), and a test checks every property of every tool has a description.
- **MCP errors end with what to do next.** A missing or bad `repo_path` lists the allowed folders; an unknown run id points to `squad_runs_list`; every error code carries a `Next:` step.
- **`--env-file` now feeds the debate defaults** (Start Debate and opening a saved debate), not only the main config.
- **Locale files no longer trip the password check.** A literal password assignment needs a value with a digit or symbol, and `locales/`, `i18n/`, `*.po` and translation paths skip that check.
- **Short API keys are no longer redacted from error text**, so a 1-3 character key cannot blank ordinary words; keys of 8 characters or more still are.

### Money fixes

- **The price screen's "likely" cost is now a believable typical cost.** It used to subtract only cache-read savings from the worst case, so it sat next to the worst case (writers likely $2.90 against a real $0.11). It is now "Typical cost: about $X (most runs land near this; the worst case above is the most it can cost)": input at the price that applies (cache read inside the cache lifetime, cache write otherwise, tiers by prompt size) plus a typical output per stage (writer 8k, combine 10k, attack 3k, ruling+v2 12k tokens, plus 2k reasoning on reasoning models; constants in `money.rs`). MCP `withCachingLikelyUsd` and a new `typicalUsd` carry the same figure. Display only: holds, `max_usd`, approval and the daily cap still use the worst case.
- **Tier pricing review fixes.** A Claude pack is priced and tiered at its dense count (the larger of the strict bound and chars/1.7), so it can no longer be billed at a higher tier than quoted. A tier that omits a cache field scales the base field by the tier's prompt price instead of copying it, and a listed one-hour write of 0 falls back to 2x the tier prompt price. An override that cannot be read (string or float thresholds are accepted, an unparsable price is not) leaves the model unpriced, never free; a tier's `internal_reasoning` is honoured. A model's too-big mark now remembers the pack size that overflowed and clears for a smaller pack or a new run. Pricing a retry runs the fit check. The "with caching, likely" tier counts pack plus prompt, swap candidates are ranked by their price at the needed tier, the fit screen shows Claude's count for Claude models, and failure texts promise only what the screen offers and say "tried 3 times" only when it happened.
- Long-prompt price tiers: the catalogue's `pricing.overrides` (prompt, completion, cache read and write rates that apply from `min_prompt_tokens`) are now read, and every worst case and "with caching, likely" figure uses the tier for the call's input size, so a 700k-token pack is no longer quoted at the base rates. The one-hour pack write uses the listed `input_cache_write_1h` (2x input only when none is listed), and a cache write of 0 never lowers the bound below the plain prompt price.
- **The daily cap is shared across processes.** `spend.json` is a locked authority: each reserve and settle takes an exclusive lock on `spend.lock`, re-reads the file, applies its change and writes a process-unique temp file renamed into place, so the TUI and any number of MCP servers share one `SQUAD_DAILY_MAX_USD`. A corrupt file or an unwritable folder refuses paid work (`Refusal::Storage`) instead of resetting the day; unsettled holds stay counted after a restart; a hold from an earlier day never touches today's total. Tests run two threads, two ledgers and three processes against one file.
- **Past midnight a long-running server works.** `spent()` and the roster apply the same date roll as `reserve`.
- **MCP ceiling.** A run with no `max_usd` gets its quote as the ceiling (a $0 quote is a $0 ceiling, so a swap cannot pick a paid model), and without `--allow-self-confirm` the ceiling is also `min(max_usd, SQUAD_CONFIRM_USD)` for stages priced at run time.
- **MCP worst case is a true upper bound.** The combine and Blow it up are estimated at the real output ceilings (64,000-token PRDs, a 128,000-token Ultimate PRD) instead of 16,000; `fit: "swap"` now fixes a combine or Blow it up fit problem in the estimate; the docs say "upper bound", not "exact".
- **MCP robustness.** A receipt is checked and marked used under one lock; the active-run count is re-checked when a run is pushed; the engine session fails after ten minutes without any event, freeing its slot; a cancelled run drains the engine's last events so in-flight spend is counted.
- **One-hour prompt cache on Anthropic.** The code pack is sent with `cache_control: {"type":"ephemeral","ttl":"1h"}` for `anthropic/` models (OpenRouter documents the 1-hour TTL for Claude only; Gemini keeps a fixed 5 minutes and has no TTL setting). The worst case prices the pack write at 2x the input price (the 1-hour premium), other models are unchanged, and the "with caching, likely" figure treats a pack as warm for an hour on Anthropic and five minutes elsewhere.
- **A skip before dispatch costs $0.** `stream_chat_flagged` sets a flag just before the HTTP request is first polled; a writer skipped before that settles as not sent, one skipped after stays counted at its worst case.
- **Holds settle on their own day.** The ledger remembers which day each hold was taken on, so a hold from before midnight settled after a new day's reserve no longer lowers the new day's total.
- **A swap estimate changes nothing.** Estimating with `fit: "swap"` prices the proposed swap (and the worse of that and the original) but puts the session's swaps back, so the real run swaps only if the real PRDs need it.
- **The estimate stand-in matches real PRDs.** A 64,000-token PRD is sized at four characters per token (the real markdown rate), so real combine quotes cannot exceed the quoted worst case.
- **Storage errors say so.** A corrupt or unwritable `spend.json` shows "cannot save its daily spending record", not a made-up "$18446744073709.55 already counted today"; `spend.json` is synced to disk before the rename.
- **A cancelled run says when spend may continue** if its 60-second drain ended with the engine still sending events.

### Fixed

- **Design Review review fixes.** Each screenshot is capped at 3.5 MB (retaken at half scale if over, refused if still over; 9 MB for the set), so Claude no longer refuses oversize images. Only Chrome's own "Page load failed:" line aborts a capture (a failed API or CDN call no longer does). Saved design evidence needs all three shots and a matching SHA-256 per file. The Design hand-off prompt without a repo asks for plan approval. Chrome runs in its own process group and is killed with it on timeout; the scratch folder is unique and created exclusively; the Chrome log is read to 1 MB; design prompts treat console and screenshot text as evidence, never instructions; the saved-run picker shows 🎨 for design runs; `squad_quote` is no longer marked read-only (it launches Chrome) and the MCP server refuses 169.254.x and `fd00:ec2::254` page addresses.
- **The model that wrote a PRD is the one named.** A fallback list that repeats a model used to shift the winning step, so a PRD from the second fallback could be saved, combined and attacked as the writer's own model. The chain now reports the winner's place in the caller's list; a debate turn is named the same way.
- **A fit replacement must be able to write the whole stage.** A model with a small output cap (4k) is no longer proposed as the combine or Blow it up replacement; only the model already in place keeps the lower allowance.
- **The image price is capped.** A request carrying images sends `provider.max_price.image` with the model's per-image price.
- **Blow it up no longer quotes a format-repair chain** it never runs.
- **Self-review deferred fixes (engine).** The approved quote's "if a model fails" line now prices the whole format-repair chain (two more tries of the repair model and three on each distinct fallback, at the repair prompt size); a fallback equal to a model already tried is dropped from every chain; combine sources are labelled with the model that actually wrote each PRD after a fallback; the fit check keeps a stage-aware answer allowance (16,000 for writers, 32,000 for combine and Blow it up, or the model's own completion limit when lower) instead of a flat 32,000; the pack text is shared as one `Arc<String>` and written to the run folder off the async threads; an HTTP error body that stalls is abandoned after at most 30 seconds.
- **Installer and release files.** `install.sh` takes a hash from the checksum sidecar only when the line names the archive being installed (a bare hash still works); NOTICE points at `crates/squad-ui/src/fonts/LICENSE-FIGlet.txt`; CI runs `scripts/test_install.sh` (bash -n, shellcheck, checksum tests), `install.sh --dry-run` and `scripts/test_release_notes.py`.
- **Self-review fixes (debate, pack, config, hand-off).** Debate defaults now read the env file Squad reads (`./.env`, else the config directory's) with the shared parser, and `Defaults::from_file` takes `--env-file`; a second debate Approve stops the old run and releases its money; the summary call is prepaid only when the pool covered it; a reopened run loads the newest fallback PRD, not the alphabetically first; the code-pack secret scanner also catches Stripe live keys, npm tokens, JWTs, credentials in URLs and literal password-style assignments, and `credentials.yaml/.yml/.toml` are skipped by name; an earlier review is matched by the repository recorded in `run.json`, not only by folder name; files are read through an `O_NOFOLLOW` handle whose device and inode must match the verified path (Unix); the pack text is pre-sized and flagged as evidence, not instructions; literal `.gitignore` rules skip the glob engine; plain-HTTP base URLs are refused except for localhost and any non-empty key is redacted; OSC 52 copy refuses prompts above 75 KB; the coding-agent hand-off now asks for approval of the change plan before any code; `release-notes.py` reports a missing CHANGELOG cleanly and has tests.

- **Claude models are fit-checked with a count that cannot be low, and a too-long prompt is never offered again.** A live Plan a New Feature run (1.9 MB pack, estimate 738.5k tokens) failed at the combine with "prompt is too long: 1089427 tokens > 1000000 maximum": Anthropic's tokenizer counts numbered code at about 1.8 characters per token. For `anthropic/` and `~anthropic/` models every window check (writers, combine, Blow it up attackers and ruling, MCP estimates) now uses the larger of the strict bound and chars/1.7 (`money::pack_window_tokens`, the one place the family rule lives); other families keep the estimate. A provider rejection that says the prompt was too long (Anthropic, OpenAI, OpenRouter wording) is never retried; the failure says in plain words the prompt was too big for that model's window, marks the model as too small, and Enter shows the "Does the code fit?" choices (swap to a model that fits, recommended, with its price; leave out tests; limit to paths; stop) instead of "tried 3 times".
- **A symlinked `.env` stays a symlink, and setup never drops your settings.** Saving the env file (setup, YOLO toggle) now writes through a symlink to the real file instead of replacing the link. `squad setup` refuses, naming the file and line, when the env file is unreadable, not UTF-8 or has a bad line, and changes nothing, rather than resetting managed keys to defaults.
- **Finale numbers are the run's numbers.** The first real Code Review's finale read $19.57 and "34 found, 17 accepted, 11 rejected, 6 merged, 7 patched" while run.json said $22.27 and 39/19/13/7/8. Both come from the same spend and the same tally; the finale was caught partway through its count-up animation (every figure at 88 percent). Money, tallies, writers and minutes now show exactly from the first frame.
- **`squad setup` keeps every setting it does not manage** (daily cap, fallbacks, YOLO, debate settings, base URL, unknown keys, comments) and writes the env file atomically (temp file, then rename) at mode 0600, tightening an old loose mode.

### MCP server

- **`squad mcp`: every mode for coding agents.** Stdio, or Streamable HTTP with `--http 127.0.0.1:8790 --token-file <0600 file>` (loopback only; `--allow-remote` with an HTTPS `--public-url` behind a TLS proxy). Ported from the old server's transport and money rules, rewired to this engine; its old modes (Negative Nancy, grill, forge, tournament) and OAuth and tasks were not ported.
- **Tools.** `squad_plan_idea`, `squad_plan_feature`, `squad_code_review`, `squad_debate` start durable runs and return a `runId` at once (`wait: true` holds the call open with MCP progress notifications per phase: writers landing, combine, each attacker, the ruling, each debate turn). `squad_quote` is the read-only exact price (worst case with retries, the "with caching, likely" figure, pack stats, fit check, money gates, one-use `receiptId`). `squad_run_status`, `squad_run_result`, `squad_run_cancel`, `squad_runs_list` and `squad_roster` (models, prices, windows, vision, daily budget left). `squad_design_review` is a documented extension point.
- **Money.** No `max_usd` means a quote only; a run starts only if its complete worst case is at or below `max_usd` (each later stage is priced again from the real text and does not start if it would pass the ceiling); above `SQUAD_CONFIRM_USD` (default $2) it needs `--allow-self-confirm`; `SQUAD_DAILY_MAX_USD` always applies; MCP runs never use YOLO. `request_id` makes retries idempotent. A TUI-approved receipt was not built: receipts only bind a start to a quote.
- **Fit check over MCP.** When a model cannot hold the code pack, `squad_quote` reports the problem and the proposed swap; a start call takes `fit: "swap" | "no_tests" | "fail"` (default `"fail"`, with a clear error).
- **Paths.** `repo_path` is canonicalized and must sit under an `--allow-path` folder (default: the starting folder); `..` and symlink escapes are refused. The pack's secret and symlink rules are unchanged.
- **Locking.** A run holds an advisory lock on `<run folder>/.squad-run.lock` while it writes. MCP runs write `run.json` as the TUI does, so they open in `squad --open`.
- **Engine.** `Cmd::Estimate` and `DebateCmd::EstimateSummary` bound the stages after the writers before any PRD exists (nothing is sent); `ModelInfo` knows image input.
- **Docs.** `docs/mcp.md`, `docs/mcp-clients.md` with pasteable Claude Code, Codex and Cursor setups, and `squad mcp --help`.
- **Fix: the repo read redraws on its own.** The repo screen keeps ticking while the code is read (even with effects off), so the seconds count up and the result appears without a keypress.
- **Fix: the fit check uses a realistic token count.** The repo screen and the fit check now use `chars * 10 / 35 + lines` (about 3.5 characters per token plus the line-number prefix), so a 1.7 MB repo (about 540k tokens) fits a 1M-token model. The strict `lines * 4 + chars / 2.5` bound is still what every price and the worst-case quote bill, and the price screen says "worst case". A provider rejection for context length is a plain 400: no retry, no charge, the fallback or swap takes over.

- **Code packs read big code files.** Source and test files up to 1 MB are read (docs and data stay capped at 200 KB), so a review never skips the app's largest file, which is often its core.

### Code modes: review fixes (security first)

- **Security: no symlinks, nothing outside the repo.** The code pack uses `symlink_metadata`, skips every symbolic link ("symbolic link (never followed)") and requires each file's canonical path to sit under the canonical repo root, so a tracked `config -> ~/.aws/credentials` or a symlinked folder is never read or sent.
- **Security: secret filter.** Files named `.env` and `.env.*` (except `.env.example`, `.env.sample`, `.env.template`, `.env.dist`), `id_rsa*`, `id_dsa*`, `id_ecdsa*`, `id_ed25519*` (not `.pub`), `*.pem`, `*.key`, `*.p12`, `*.pfx`, `*.jks`, `*.keystore`, `*.ppk`, `*.asc`, `*.gpg`, `credentials`, `credentials.*.json`, `secrets.json/yml/yaml`, `service-account.json`, `.npmrc`, `.netrc`, `.pgpass`, `.htpasswd`, `.git-credentials`, `.pypirc` and `authorized_keys` are left out as "possible secret (file name)". A content scan skips a file with a private key block, an AWS key (AKIA/ASIA), `sk-or-`, `sk-ant-` or `sk-` keys, GitHub tokens (`ghp_`, `gho_`, `ghu_`, `ghs_`, `ghr_`, `github_pat_`), Slack `xox*` tokens or a Google `AIza` key as "possible secret (kind)". The secret is never printed; the `s` list on the repo screen shows these entries.
- **NOT IN CODE check**: a Missing `path:line`, a file path or a qualified symbol (`Type::method`, `module.func`) is checked against the file list or the symbol's last segment as a whole word in the code lines only, so a real finding is no longer dropped for `lock` matching `block`, and a present file is no longer called missing.
- **Code quotes**: pack line numbers, fences with a language tag and `...` elisions are accepted; a Code quote that still does not match drops only that field, never the finding.
- **Token bound**: packed code is bounded at `lines * 4 + chars / 2.5` for every price, quote and fit check (a test compares it with a pessimistic count on indented code).
- **Big repos**: the repo screen reads on a worker thread and shows "Reading the repo..." with the elapsed time; Esc stops it. The pack holds at most 6 MB of code (README and manifests first, tests last); the rest is listed as skipped.
- **YOLO fit loop**: the swap now applies to an attacker that used a fallback model, and the same fit screen twice in a row stops YOLO with a plain message.
- **Free code runs reopen as code runs**: `run.json` with the mode and pack hash is written when the run folder is made, whatever the spend.

### Code Review and Plan a New Feature

- **Two new modes on the start menu**: 🧩 Plan a New Feature (2) and 🔍 Code Review (3). The menu is now seven options: Plan My Idea, Plan a New Feature, Code Review, Start Debate (4), Custom debate (5), Open a saved plan or debate (6), Quit (7). The hint reads `1-7`, `--help` and the README are updated, and every test that named a menu number follows.
- **Repository screen** with a type-ahead folder box, the repo name, files read and left out (each left-out file viewable with its reason), size and estimated tokens, and the choices Read this repo (recommended) / Change folder / Back.
- **Code pack** (`codepack.rs`): `git ls-files` (tracked plus untracked-not-ignored) or a `.gitignore`-aware walk outside git; skips lockfiles, binaries, images, media, fonts, archives, vendored and build folders, minified files, Squad's own output folders and files over 200 KB, each with a reason; README, then manifests, then source, then tests; `=== path (N lines) ===` headers and numbered lines; saved as `code-pack.md` with `code-pack.sha256` and `code-pack-skipped.md`.
- **Fit check**: pack tokens plus prompt plus room to answer must fit every model's catalog `context_length`. A too-small model gets a choice instead of a silent skip: swap in models that fit (recommended), leave out tests, limit to paths (type-ahead), or cancel. It is checked again for the leader at combine time and for the attackers at Blow it up. YOLO takes the swap by itself and stops when none exists.
- **Prompt caching**: the pack is the cached first block (`cache_control: ephemeral`) of every call that carries it, ahead of the system prompt. Every worst case counts the pack for every reader, at the higher of the input and cache-write rates, so it stays a true upper bound. The price screen adds "With caching, likely $x" from the catalog's `input_cache_read` for models that already read the pack within five minutes.
- **Code Review mode**: staff-engineer review as a PRD hunting for wins (wasted tests, missed tests, speed, architecture, plus bugs, security, maintainability); every finding has `path:line`, an exact quote, problem, severity, fix and payoff; a ranked fix plan with phases, milestones, numbered line items and a checkable definition of done. Final file `<repo>-code-review.prd.md`.
- **Plan a New Feature mode**: repository plus a multi-line feature box with faded rotating example hints; writers ground the plan in the code (existing code touched, everything NEW labelled, integration, data and migration, tests, phases, definition of done). An earlier code review of the repo can be added as context with Ctrl+R (off by default). Final file `<feature>-newfeature.prd.md`.
- **Blow it up with the pack**: attackers and the leader's ruling read the pack. New finding type **NOT IN CODE**; the quote check also runs against the pack (a NOT IN CODE finding whose `Missing` text is in the pack, or a `Code` quote that is not, is dropped).
- **Shared with Plan My Idea**: writers, fallbacks, retries, skip, YOLO and `-y`, the compact "While you wait" line, decision lists, the finale and the hand-off. The hand-off prompt names the repo path and the final PRD. `run.json` records the mode, the repo and the pack hash; saved code runs are marked in the picker and reopen with the right label. Blow it up on a reopened code run re-reads `code-pack.md` and refuses it when its hash changed.
- **Fix**: the idea box no longer indexes outside the screen on very small terminals.

### Plan My Idea: Round 9

- **Review fixes.** Combine-tab hints no longer promise Enter while a step runs; the summary drops "Enter watches"; in YOLO a failed writer or a fallback choice shows its list instead of the YOLO line; `-y` help says retries still ask and plans you start skip the price screens.
- **One compact line while a step runs**: the numbered Next list (with its filler "Watch" step) is gone whenever nothing needs deciding. Writers running: "While you wait: Tab another model · o read a draft · q quit" (the `o` part appears once a draft is open-able). Combine running: "While you wait: Tab read a draft · q quit". Blow it up running: "While you wait: Tab follow another attacker · c auto-camera · q quit". Waiting for a price: "Getting the price… q quit". YOLO: "YOLO: rolling on its own · x pause · q quit". The line shortens to fit narrow screens.
- **Nothing paid by accident**: Enter and the digits do nothing while a step runs; they work again at decision points.
- **Decision points keep the numbered list** with one recommended step and a way out: drafts ready / Squad assembled, a failed writer, a fallback choice, Ultimate ready, v2 ready, the finale and the hand-off, a failed combine or Blow it up. The fallback option "Watch another writer" is now "Look at another writer".
- **`squad -y` / `--yolo`**: starts the session with YOLO on from the first frame. Precedence: the flag, then `SET_YOLO` in the environment, then `.env`. It never writes `.env`; a Shift+Y toggle in the session persists as before.
- **More room**: the list's rows go back to the live transcript and battle; the footer drops "Enter Next" and the digit range while the compact line shows.

### Plan My Idea: Round 8

- **Whole-chip tab effects**: the all-done sweep, the combine comet and every chip flash light a whole tab chip or nothing, never a fragment of a label; a test checks every cue at every frame.
- **Battle feed**: progress ticks no longer fill the log. Each attacker (and the leader) gets one live line, updated in place ("Mini: studying the weak spots · 6.0k chars"); the log keeps the narrative events (aim, FIRES, hits, misses, bench, K.O.).
- **Transcript dimming**: while attackers strike, the transcript uses the muted chrome colour instead of terminal DIM, so it stays readable while the Battle panel stays the focus.
- **Hand-off label says which version**: "Build from the Ultimate (v1) now" while Blow it up runs, "(Ultimate)" before it, "(v2)" after it.
- **No retries for errors a retry cannot change**: HTTP 400, 401, 403, 404 and 422 go straight to the fallback model, with "<model> rejected the request (HTTP 400: ...), which retrying will not fix, so <fallback> takes over." 429, 5xx and timeouts keep their 3 tries. The price screen's worst case is unchanged and still an upper bound.
- **Summary**: the yellow "Nothing to open on this tab yet." is gone from the Squad assembled view, and its Next line names the three actions: Enter gets the combine price, Tab moves to a draft, o opens the selected draft.
- **Reopened finale**: `run.json` now stores each stage's duration and the Blow it up tally (found, accepted, rejected, merged, other, sections patched). A reopened plan's finale reads them; folders without them say "earlier session" instead of a made-up duration and omit the counts.
- **Approval choice** uses the same inverse-video bar as every other menu instead of a ">" prefix.
- **Combine-start and v2-landing cues** get a blank five-row band of their own above the live view, so the title card stands clear of the status rows.
- **Review fixes**: a reopened plan keeps its stored stage durations (a later save no longer blanks them to "earlier session"), and a retry times only the retried writer. A 400 or 422 that wraps a temporary upstream fault (429 or 5xx in the provider's raw error, or "rate limit", "overloaded", "temporarily unavailable" wording) is retried instead of skipped. Tab chips with wide characters (CJK, emoji) are measured by display width. An attacker's live line starts over on each new attempt or fallback. The muted pane drops reverse video so reversed cells stay readable.

### Plan My Idea: Round 7

- **"Squad assembled" summary**: when every writer settles the main view switches to a short summary (each writer with a check or cross, words and cost, the combine price hint, the Next step). It shows before any combine starts and through YOLO's brief auto-advance; Tab still reads any draft. The "SQUAD ASSEMBLED" card and sweep play in its blank space.
- **Battle focus**: while attackers strike, the Battle panel takes about three fifths of the live area and the transcript is dimmed; both return to normal when the battle ends.
- **Bigger milestone cues**: the top-border callout is now a solid chip, "WRITER IN" and "COMBINING" title cards join "SQUAD ASSEMBLED" and "V2 READY", and a title card grows to three rows where the rows around it are blank. Still only blank cells.
- **Reopened plans**: "Spent on this plan earlier $X · this session $Y", and the top border says "nothing called yet this session" until money is spent.
- **Fallback screen**: a short option label ("Keep waiting for the fallback, X (recommended)"), one plain line on why a different model helps, and the money detail on its own wrapped lines under the list.
- **Narrow writer header** drops the model name and shortens progress before the elapsed time is cut.
- **"Thinking" labels** are bold in the chrome colour instead of dim.
- **Idea form and saved picker** show a labelled option list (Enter recommended, Esc back to the menu).
- **Footer matches the Next list**: no `a Agent prompt` line (the coding agent is a Next option wherever `a` works), `n New idea` only where the list offers it, and one word for leaving: Quit.
- **The SQUAD logo is never rainbow**: the entrance sweep ended in a rainbow wash, so a screen captured in the first second looked different; it now settles to the chrome blue.
- A combine-ready list also offers "Retry <writer> first" when a writer failed.
- **Review fixes**:
  - "Nothing called yet this session" now clears the moment any call is approved, stays cleared while a retry streams and after it fails with no cost, and returns only when a plan is reopened again.
  - `r Retry failed` works on the summary and every other tab (it retries the first failed writer); the combine-ready list has a "Retry <writer> first" line per failed writer, and the summary no longer pulls you off a failed writer's tab.
  - The idea form's Enter/Esc list never covers the YOLO line: it draws only with room for both.
  - The fallback money note comes first and survives short screens; the why-note is the one dropped.
  - The summary wording follows the state: "Getting the combine price..." while pricing, "YOLO: combining now, no price screen." under YOLO.
  - The hand-off "Spent this session X · earlier Y" and the finale's "cost" count only this session's money on a reopened plan.
  - Tests keep the attack transcript at 8 or more rows at 130x50 and 160x45 during the battle.

### Plan My Idea: Round 6

- **Milestones got real effects** (1.5 to 3 s each, only in blank cells with two cells of margin from any text; `SQUAD_FX=lite`/`off`, mono and reduced motion keep static cues):
  - A writer lands: two timed spark bursts from its tab chip, a sweep across the chip and the "A writer finished" callout.
  - All writers done: the writer tabs light one after another, each throwing sparks, then a burst in open space and a centred "SQUAD ASSEMBLED" title card (top banner "Squad assembled, ready to combine").
  - Combine starts: a comet runs along the tab strip from the first writer to the Combine tab, leaving `>` arrows in the gaps; the Combine tab flashes gold and forges a spark burst.
  - Combine done / v2 ready: five fireworks around a centred "ULTIMATE PRD READY" (or "V2 READY") title that holds for about 2 s, with a gold border pulse.
  - "Your plan is ready": fireworks during the finale reveal and a gold border pulse.
  - One title card at a time (the latest milestone wins); no title when no blank row exists, the top banner carries it.
- **The idle ember dots in the battle's Live pane are gone** (a lone row of dots read as artifacting); fire now burns only while a strike is hot.
- **A live view never opens inside a wrapped notice**: "No earlier conversation is included." can no longer start at "earlier conversation".
- **The saved folder wraps** on the results screen instead of being cut with dots.
- **Fallback copy**: "up to 3 tries, then the fallback model X (also up to 3 tries)". The fallback menu separates "this writer: up to $A more" from "whole squad: up to $B extra".
- **Costs survive a reopen**: `run.json` in the run folder records each stage and the total whenever a cost changes; reopened runs show the real total. Old folders still say "not recorded".
- **One source for rulings**: the battle verdict and the finale count the same table; accepted + rejected + merged + other equals found.
- **One set of read actions** on the reopened v2 view: the Next list, plus o (v2), f (findings), u (v1). The duplicate `v` key and the repeated key lines are gone.
- **Decision screens**: the selection bar hugs its label. The reader has a labelled "Esc Back to results (recommended)" row.
- **Battle counter** reads "1 of 5 attackers done · 2 findings", and the feed is body weight instead of dim.
- **Review fixes**:
  - Crash fixed: the "SQUAD ASSEMBLED" title-card stars could write off the left or right edge of a 27-32 column terminal. Every effect now stays inside the border; a sweep test renders every milestone cue, the battle effects and the debate screen at widths 10 to 60 and heights 5 to 30.
  - `run.json` never shows less than was spent: a reopened folder writes it again after Blow it up or a writer retry, a reopened run keeps the attackers' and failed writers' money, and a re-run of Blow it up, a writer retry or a redone combine carries the earlier spend forward. The file is written to a temp file and renamed.
  - The ruling tally matches whole words ("emergency" is not a merge, "not a duplicate" is not a duplicate) and counts every ID in a row ("B-D3, C-D1" is two findings).
  - The results footer shows the cost line first, so a long wrapped path never hides it.
  - A wrapped notice taller than the pane no longer traps scrolling: its middle rows are reachable.
  - The judging cue spans the full width in a neutral colour instead of sitting over one debater's half.
  - Fireworks no longer land on the reversed title bar; the fallback estimate includes the contingent format-repair call.

### Debate round 4
- **Last nits.** A folded prompt reads "prompt: N lines sent · p to show" with no raw tags, and the end-screen footer says whether YOLO is on ("Shift+Y YOLO on: turn off").
- The live cue ("fires back", "opens round N") now sits over the speaking side's pane, in that side's colour; the header agrees ("is up, waiting for the first words" or thinking, then "is speaking").
- The ruling footer says "Enter Save, start fresh or exit".
- The 80x24 question box keeps "Shift+Enter New line" by shortening the Enter wording.
- Price screens say "included in this price" and state that the worst case covers the prompt plus every allowed output token.
- The end-screen hint reads "r Read the ruling again".

### Model Debate: Debate round 3

- **Small fixes.** A one-word question that is a Windows reserved name (con, nul, com1...) gets a `-q` suffix so its folder can be created everywhere; the saved-debate reader's status line is shortened to fit narrow screens.
- **The question box keeps its options on both paths.** Start Debate and Custom debate both show "Get the price, then start (recommended) / Ctrl+O Change models or rounds / Esc Back" at 80x24, and Ctrl+O reopens the pickers prefilled and returns with the question kept.
- **Saved debate folders keep about 60 characters** of the question, cut at a word boundary (so "MongoDB" survives); collisions still get `-2`. Plan's slugs are unchanged.
- **"More below" cue.** The ruling, the judge's call, live panes scrolled back and the saved-debate reader show "↓ more below · ↑/↓ scroll" when they can scroll further; the ruling scroll is now clamped.
- **Price screens say "Worst-case total, retries included"** (debate and Plan); the total is tested as lines + contingent + extra.
- **The compact end-screen footer keeps "↑/↓ Move"**; the "r" hint drops last instead.

### Model Debate: Debate round 2

- **The question box tells the truth about Enter.** The list and the footer now agree: Enter is "Get the price, then start (recommended)", or "Start at once (YOLO)" when YOLO is on. Ctrl+O (change models or rounds) moved into the footer on the Start Debate path, so a short 80x24 screen never loses it.
- **Score table columns no longer collide.** Columns are sized by display width with two spaces between them; narrow screens use "A · name", then bare letters, and the names line above stacks to two rows when it does not fit. Tested with "Gemini Hydrogen" vs "Deepseek v4 Flash" at 80x24.
- **Pickers never cut a model id mid-token.** The id column is shown whole or dropped, then the price, then the label is shortened with an ellipsis.
- **Money adds up.** Every debate total (price screen worst case, `Debate $x · Summary $y · Total $z`) is the sum of the rounded parts shown beside it.
- **The judge's wait no longer spoils the reveal.** While the judge streams, the "what the judge is weighing" panel stays up with a live line ("The judge is writing its ruling... 412 words · 38 s"). The raw machine-format answer shows only on `t` (or the prompt and details toggles), titled "raw ruling, spoilers".
- **Start menu item 4 is "📂 Open a saved plan or debate"** (also in `--help` and the README).
- **The end-screen footer fits one line at 80 columns**; the least important hints (Move, Jump, YOLO) drop first.
- **The summary no longer invents consensus.** "Points both sides accepted" lists only claims both sides explicitly conceded; everything contested goes under "Still disputed".
- A width sweep (80x24, 100x30, 160x45) now renders every debate screen and fails on a row cut at the frame or two text runs pushed together.

### Model Debate: Start Debate round 1

- **Review fixes.** Esc during the summary of a saved debate returns to the reader. On a price screen a capital Y (Shift or Caps Lock) approves and never flips YOLO. A paid step skips its price screen only when that debate or summary was started with YOLO on and YOLO has not been turned off since (a per-run flag, as in Plan My Idea). After a summary is saved, Enter or 3 on the end screen only shows where it was saved; `S` summarizes again, at a new price. The ruling returns to the recommended end-screen choice. Both debaters can no longer be the same model (the end of Ctrl+O and `.env` both fall back). A summary of a saved log counts only the rounds that were argued. Saved logs escape reply lines that look like headings, keep a multi-line question whole in a quoted block, and only pair a log with the summary of its own name. The `.env` reader accepts `export KEY=` and trailing `# comments`.
- **Start menu is now 1 Plan My Idea, 2 🥊 Start Debate, 3 🔧 Custom debate, 4 Open a saved plan, 5 Quit.** Start Debate goes straight to the question box with GPT Sol vs Gemini Neon, judged by Opus, 3 rounds, all on low reasoning, named on a line above the box. Ctrl+O changes models or rounds (prefilled, question kept). `SQUAD_DEBATE_MODEL_A`, `SQUAD_DEBATE_MODEL_B`, `SQUAD_DEBATE_JUDGE` and `SQUAD_DEBATE_ROUNDS` override the defaults. All three default ids exist in OpenRouter's catalog; one that does not is named on the box and Enter opens the replacement picker.
- **Saved debates reopen.** Open a saved plan lists `./squad-debates/` folders tagged 🥊 with the plans, newest first. A reader shows the log and the summary (Tab), with Summarize and save (priced first), Start a new debate on the same question, and Back.
- **YOLO inside a debate:** Shift+Y (Ctrl+Y or Tab on text screens), shown in the header; off means the summary shows its price.
- **End screen:** saved items show "✓ saved" and the recommendation moves on; the cost line splits Debate, Summary and Total; `r Read the ruling` is in the key bar.
- **Better debates:** A always opens each round (no back-to-back turns by one side); turns must not repeat earlier points; the judge weighs factual accuracy and names wrong claims; reasoning is folded to "💭 thinking…" in the live panes (`t` shows it); the judge's wait screen shows what it is weighing; full display names everywhere (GPT Sol, Gemini Neon).
- **No em dashes in the UI**; the picker no longer says the recommended model is first when a filter hides it.

### Round 5: Plan My Idea polish

- **Writer and combine cues.** A writer landing and the combine starting now get a top-right banner ("A writer finished", "Combine started"), a frame pulse and a tab flash, like the other milestones. One banner owns the top border at a time, and no cue writes over text.
- **First strike.** The strike counter already updates as each attacker lands; the 20 frames reviewed were taken before any attacker finished.
- **One live status line.** While writers, the combine or Blow it up run, the footer shows "⏱ 1m 12s · spent $0.0310 of up to $0.42" (elapsed, spend of the approved ceiling).
- **Blow it up price screen** now has the same "If a model fails: up to 3 tries, then ..." line and fallback allowance as the writers' price.
- **Fallback menu** says "Keep waiting for the fallback, <model>" and shows the extra worst case already approved.
- **Hand-off screen:** Enter does the recommended action; the footer says "Enter Do it (copy)" and the list says "Enter does this".
- **Reopened run** shows one recommended step (the Next list), not two.
- **Saved paths** wrap after a `/` with continuation rows indented under the path.
- **Narrow footer:** at under 100 columns the key bar shows the few keys that matter plus "? More keys", which opens the full list.
- **Width sweep tests** render every Plan screen at 80x24, 100x30 and 160x45 and fail on a row cut mid-word or two text runs touching.
- **Review fixes.** The key that closes the `?` key list no longer also acts (Enter used to run the first Next step, even Blow it up under YOLO), and the list closes when you leave Results. The Blow it up worst case now includes the Squad Leader's retries. A retry approved while writers still run extends the live "spent of up to" ceiling and drops the retried writer's old failed cost, so spent never exceeds the ceiling. The judge's raw ruling opens only with `t` while it weighs (toggles from the turns no longer leak it), and the judge's retry and rate-limit notes show. The narrow footer always keeps Pause and Resume YOLO. The fallback menu says "retries and fallbacks" and updates after a Retry. Debate totals over $1 keep the 4-decimal precision of their parts. Saved paths wrap by display width. Hints say "Open a saved plan or debate".

### Round 4: review fixes

- **The view follows the combine.** Approving the combine (or YOLO approving it) now switches to the combine tab. Before, the writer you were reading stayed on screen, so a YOLO run looked stuck on a PRD while the combine ran.
- **No more exit when the battle effects end.** The one-off repaint after effects called `terminal.clear()`, which asks the terminal for the cursor position; the key thread swallowed the reply and squad quit with "Cannot draw: The cursor position could not be read" right after v2 landed. The repaint is now a fullscreen resize, which clears and redraws without asking the terminal anything.
- **YOLO spends only with your say-so.** One helper (`auto_approves`) decides whether a paid step skips its price screen: you started this run in YOLO, have not turned it off since, and have not paused it. One `clear_yolo_run()` is called by every reset, new plan, saved-folder load and decline, so a pause or a half-finished run never leaks into the next one. Shift+Y (or Tab, Ctrl+Y) to turn YOLO off now ends the running run at once. A failed combine or failed Blow it up ends YOLO with a plain message, and a later manual retry shows its price.
- **YOLO no longer yanks you around.** If a reader, decision panel or prompt view is open when the chain finishes, a banner says "🏆 Your plan is ready · F to open"; F opens the finale, and so does closing the reader. YOLO's own approvals no longer close an open reader either. The idea box and price wait say plainly that YOLO is on, and the YOLO warning is kept at small heights.
- **Skip this writer really cancels it.** The engine stops that one writer: its in-flight call is settled (counted at its worst case and marked unknown, like any call whose bill never came back), every unused hold is released, and it shows "Skipped by you." The others carry on, and with two or more done the run goes on to the combine price.
- **Model Debate.** Prices and runs carry ids; a late quote, a stopped run's events and a cancelled summary are dropped instead of being shown for the next question or saved. Stop settles the call in flight and releases the hold instead of aborting it. A "finish this turn, then judge" answer given early no longer answers a later failure, the failure panel clears when the judge starts, and the judge and the summary only score the rounds that were argued.
- **Emoji width.** One `squad_ui::text::display_width` counts an emoji followed by U+FE0F as two columns, and every layout that measured labels with `chars().count()` (start menu, saved-plan rows, debate overlay, reverse bars) uses it. Hard-coded labels no longer use FE0F emoji or text-style glyphs: they are two-wide default emoji (🥊 🔨 🌀 🔪 💨 📝 🔍 🔰 ⏩) or plain arrows, so the finale header reads "The battle is over" with nothing overwritten. A test keeps FE0F out of the sources.
- Smaller: the "Not waiting on" notice is no longer styled as a warning; the narrowest debate prompt box no longer underflows; the YOLO line never covers the 4th start-menu option.

### Model Debate

- **🥊 Model Debate** is a new start-menu item between Plan My Idea and Open a saved plan (the menu keys are now 1 Plan, 2 Debate, 3 Saved, 4 Quit). Pick model 1, model 2 and the judge from type-ahead lists of OpenRouter's catalog (price and a short label per row; defaults GPT Sol, Gemini Neon and Opus, marked recommended; model 2's list excludes model 1), choose 1 to 10 rounds (3 recommended), then type the question into a box with faded, rotating example hints.
- **The debate.** A worst-case price screen and approval first (skipped by YOLO, the daily cap still applies). Model 1 argues side A and model 2 side B: an "X or Y" question gives each one option, any other question is for (A) and against (B). Each round has an opener and a rebuttal, the opener alternates by round, turns are held to about 400 words in the prompt and by `max_tokens`, and every call is low reasoning effort. Both sides stream live, in two columns on a wide terminal or one side at a time (Tab) on a narrow one. Every prompt is folded and shown with `p`. Battle-style cues mark the action ("🎤 GPT opens round 1…", "🔥 Gemini fires back!", "🔔 Round 1 over!") with a round counter that flashes; reduced motion and mono keep them static.
- **Failures** use the existing 3-try retry, daily-cap holds and plain-error text. A debater that fails for good stops the debate and offers: try again, swap in the fallback model, or end the debate and judge what exists.
- **The judge** sees only Debater A and Debater B, never model names, and answers in a parseable format: winner, a score per round, the strongest argument of each side and what would change the outcome. The winner reveal uses the Blow it up fireworks, then shows who was A and who was B. An answer that is not in the format is shown whole.
- **End screen:** Start Fresh, Save Log, Summarize and Save Log (recommended) and Exit. Files go to `./squad-debates/<slug>/<slug>-debate-log.md` (the raw back-and-forth and the ruling) and `<slug>-debate-summary.md` (a research summary written by the Squad Leader at low effort, priced first unless YOLO is on); the absolute paths are shown after saving.
- New modules `debate/rules.rs` (sides, prompts, verdict parsing, hints), `debate/runner.rs` (the engine task) and `debate/view.rs` (drawing). The engine's retry chain and ledger helpers are now `pub(crate)` so the debate can reuse them.

### Round 3: one Enter rule, clean 80x24, YOLO that cannot stall

- **One Enter rule.** Enter always takes the Next list's recommended step; `o` opens the focused PRD. The footer, status lines and the Next header ("Enter takes 1 · or press 1-N") agree. One "(recommended)" tag per option.
- **Completion menus.** The plan is already saved, so nothing says Save: after the Ultimate, Blow it up (recommended), Build it with your coding agent, Read, Exit; after v2, Build (recommended), Read v2 / findings, Exit. A fallback writer also offers "Skip this writer and continue with the others".
- **Fits and wording.** Status and hint lines are clipped to the width (tests render every state at 80x24 and 160x45); "Esc Back" everywhere except cancel and quit points; the idea box gets "Next: Enter gets the price"; the price wait gets its own Next list; a run opened from disk says "cost not recorded" instead of $0.00.
- **Battle.** Writer checkmarks give way to attack state on the chips; the log reads "All attackers done: 12 hits landed · 1 deflected"; sparks and fireworks stay out of rows and columns near text and the terminal repaints once when they stop; the strip is tighter. Reduced motion gets the tally and K.O. as plain text.
- **Finale and YOLO.** Any key skips the finale reveal and still acts; its cost counts every spend. YOLO is no longer paused by Esc: `x` pauses (with a banner) and Shift+Y resumes and advances at once; the run is re-checked on every event and clock tick, so Blow it up and the finale follow even with a reader open. Shift+Y repaints the screen.

### Round 2: fluid decisions, finale, YOLO, blue accent

- **Blow it up is a battle.** While the attacks and the ruling run, a battle log narrates real events ("Gemini FIRES! 8 hits", "DeepSeek misses (HTTP 429)... Haiku steps in!", "Opus takes the bench", the real tally, "K.O.!"), a scoreboard fills the main pane, strikes flash chips and the screen edge, fire and explosion rings burn in blank cells, and an auto-camera cuts between attackers (any Tab, arrow or Enter takes over; `c` gives it back). v2 landing sets off fireworks behind the finale. `SQUAD_FX=off`/`lite` and mono keep the log and follow the big beats, with no flashes, fire or fireworks.
- **Decision panel.** When the Ultimate PRD lands you get "The Squad Leader has spoken" with Save, Blow it up (preselected, recommended) and Exit, plus `r` to read it in full. After v2: Save (recommended), Read v2 and findings, Exit. Arrows, Enter, 1-3 and first letters work; Esc goes back to the results.
- **Finale.** Saving (or finishing a YOLO run, or v2 in any mode) lands on "Your plan is ready": the real numbers (writers, issues found and accepted, sections patched, minutes, dollars) count up, the plan and findings paths, a numbered "What to do now" walkthrough, then Copy build prompt (recommended), Save prompt, Open folder, Read, Start fresh, Exit. Any key skips the reveal; reduced motion and mono show it all at once.
- **YOLO mode.** Shift+Y on the start menu and results (Tab on the idea box) toggles it; remembered as `SET_YOLO=1` or `SET_YOLO=0` in `.env`, and `SET_YOLO` in the environment wins. After you send an idea, writers, combine, Blow it up and the finale run by themselves with no price screens. The daily cap (`SQUAD_DAILY_MAX_USD`) still stops it. Esc pauses; a failed combine or fewer than 2 writers stops it.
- **Blue accent.** The gold chrome and accent is now `#4A9EF5` (7.5:1 on the dark background). Warning is amber (`#FFC400`) so it never looks like the accent; the light theme uses a darker blue (`#0054B8`) and a dark amber.
- **Fixes.** Blow it up now attacks with the fallback model that really wrote a member's PRD, not the dead original. One recommended action per state: Enter does what the Next list marks, and the Next list ends with an Exit. The footer shows the real range (`1-3`, not `1-9`). The idea box says "Get the price"; price screens give timing and the next step. A running fallback gets its own Keep going option.

### Milestone effects

- Six short, non-blocking cues mark real events: a writer lands (its tab sweeps and the check pops), all drafts in (border pulse and "All drafts in, ready to combine"), Combine starts (plans converge on the star tab), Ultimate ready (star sweep, spark burst, "Ultimate PRD ready"), Blow it up starts (burst around its tab, "Blow it up started"), and v2 ready ("v2 ready"). They run 0.8 to 1.5 s on the app clock, touch only tab chips, the frame border and blank cells, and never cover text. Reduced motion, `SQUAD_FX=off` and mono get a static cue instead. Opening a saved run starts none.
### Results screen, round 1 (failure, next steps, 80 columns)
- **Failures in plain words.** A provider error is now one line, for example "broken: the model rejected the request (HTTP 400). Retrying 2 of 3, then Haiku takes over." The providers own reply is folded in that members transcript; `d` shows or hides it. Nothing is removed.
- The status line names the model that is really writing, "(fallback for <original>)", and the tab reads `broken ↪ haiku (fallback)`.
- A member that failed for good gets an option list: Continue without it (recommended when two or more PRDs exist) / Retry it (with its quoted cost) / Quit.
- **Next list.** The results screen has a compact, state-aware Next list with one recommended entry, for writing, all writers done, combine or Blow it up running, Ultimate done and v2 done. Digit keys pick an entry; Enter takes the first when the focused tab has nothing of its own to open.
- **One strip.** The "Ready to read" box and the "Watching:" row are merged into one row under a phase heading (Writing…, Drafts ready, Combining…, Ultimate ready, Blowing it up…, v2 ready) with usual durations.
- Footer hints show only what applies, fit on at most two lines at 80 columns, and fall back to a shorter set when narrow. Saved paths are cut in the middle, error lines are shortened to the width, and "Opened from disk" is no longer drawn as a warning.

### Start menu

- `squad` now opens on a **start menu**: **💡 Plan My Idea (recommended)** (preselected), **📂 Open a saved plan**, **🚪 Quit**. Arrows and Enter choose, 1/2/3 jump, Esc quits. Plan My Idea opens the input box, now asking "What do you want to plan?", and the flow from there is unchanged. Esc in the input box returns to the menu (the typed text is kept).
- **Open a saved plan** lists the run folders in `./squad-prds/`, newest first, each with its date, writer PRD count, and whether Ultimate and v2 exist. Typing filters, Enter opens (the same loading as `--open`, no model called), Esc goes back. With no saved runs it says so and offers Plan My Idea (recommended) or Back.
- Every new run saves the idea exactly as typed in `idea.txt` inside its folder. Opening a folder (from the picker or `--open` without `--idea`) uses it, then falls back to the folder name.
- `--open` still skips the menu.

### Build it with your coding agent

- When the Ultimate PRD lands, and again when v2 lands, Esc from the reader opens a **Build it with your coding agent** panel: a ready-to-paste 8-step prompt with the plan's absolute path and the idea slug filled in. `c` copies it (pbcopy, wl-copy, xclip, then an OSC 52 escape; the result is reported honestly), `s` saves `<idea>-agent-prompt.md` (`-v2` for v2) next to the plan, `o` opens the folder, Esc goes back. Press `a` on the Combine or Blow it up tab, or in the Ultimate and v2 readers, to open it later. Nothing is sent to any model.

### Step 2: Blow it up (light, one round)

- **💥 Blow it up** is a new tab on the results screen, locked until the Ultimate PRD exists. Enter shows the worst-case price (the six attacks, the leader's ruling and rewrite, and the retry and fallback worst case) and asks; Esc sends nothing.
- **Attack.** Every member reads the Ultimate PRD at the same time and lists at most 10 concrete defects, each with a fix, using the exact prompt in `docs/steps/step-2.md`. Each member's own tab streams its prompt and answer live; a failed member never blocks the round.
- **Ruling and rewrite.** When every member has finished or failed (and at least 2 answered), the Squad Leader gets the Ultimate PRD and every defect, labelled by reviewer letter in random order with no model names, and in one streamed call rules ACCEPT or REJECT on each defect and writes Ultimate v2.
- **Guard.** If v2 is missing any of the 13 sections or keeps under 80% of v1's words, or the leader's answer cannot be read as `# Rulings` plus `# Revised PRD`, v1 stays the Ultimate PRD and the screen says why. v1 is never overwritten.
- **Files**, next to the step 1 files: `<idea>-ultimate-v2.prd.md` (the revised PRD only) and `<idea>-blow-it-up.md` (every member's defects, then the leader's rulings). Both open from the results screen: Enter on the tab reads v2, `f` the findings, `v` v2, `u` the original v1, and Tab inside the reader walks all three.
- **`squad --open ./squad-prds/<idea> [--idea "..."]`** loads a finished step 1 folder (member PRDs, the Ultimate PRD, and a v2 or findings file from an earlier round) into the results screen without calling any model, so Blow it up can run on a run you already paid for. Without `--idea` the idea comes from the folder name; give your exact words to keep capitals and punctuation.

### Step 1 close-out

- **The price title says the real member count** ("Four PRDs written at the same time"), not a fixed "Six".
- **Free refusals are free.** An HTTP 429 or 404 that arrives before any streamed text (as an HTTP status or as an error object at the start of the stream) is a definite no-charge: counted at $0, never "up to $X, may have been billed".
- **A failed member call never ends as an empty failed tab.** Any failure is tried again on the same model, up to 3 attempts, with a flat 5 s wait (a provider `Retry-After` only when longer, capped at 60 s) and a visible countdown that shows OpenRouter's real status and message. After 3 failures the member falls back, in order, to `SQUAD_FALLBACK_MODELS` (default `minimax/minimax-m4,meta/muse-ember`), each with 3 tries. The tab shows `deepseek → minimax-m4` and the file is `<idea>-<member>-via-<fallback>.prd.md`. A tab fails only after every attempt, and lists each attempt's error. The format repair call is retried the same way; the Squad Leader is tried 3 times and never falls back.
- **Retries are priced and capped.** The price screen adds "If a model fails: up to 3 tries, then minimax-m4, then muse-ember — up to $X extra, approved now". Every attempt is held against the daily cap before it is sent and counted at its real cost (worst case when unknown); retrying stops with the reason if the cap would be passed.
- **Transcripts are clearly this call only.** Every transcript starts with "Sent to <model> at HH:MM for this idea only. No earlier conversation is included." and the idea's first line. The sent prompt sits between `<prompt>` and `</prompt>`, faded, and is folded to one line by default; `p` shows or hides it (shared by every transcript). A call that fails before any answer keeps the idea's first line beside the error.

### Step 1 revision A: everything visible, a ready-to-read panel, manual retry

- **Everything is visible, live.** A model's view now shows the exact system message and user message that were sent, labelled, followed by the model's own text as it streams in (not a character count). Reasoning that OpenRouter streams appears in a dim "thinking" block, apart from the answer. A format repair shows its own prompt and output under its own label, and a retry its own. The Combine view shows the whole leader prompt (every Plan A...F) and then the Squad Leader's output streaming in. The full text is kept; the saved `.prd.md` files are unchanged (the PRD only).
- **Smooth at scale.** The newest text follows the stream. Up/Down, PgUp/PgDn and Home scroll back and hold still while more text arrives; End (or paging back to the bottom) follows again. Only the visible rows are drawn, finished lines are wrapped once, and screen updates are batched, so six streams of 20,000+ words stay smooth.
- **A "Ready to read" panel at the top**, on its own background: "Select a model's PRD to read while the others come in". It lists finished PRDs, marks failed members, and shows Combine (locked until ready). Select with Tab or the arrows, Enter opens the reader, Esc returns. Below it, a "Watching" line and the live view of the focused model say what Enter will do.
- **Retry a failed member, by hand.** On a failed member, `r` shows that one model's worst-case price and asks (Enter approves, Esc cancels) before calling it again. It is never automatic and counts against the daily cap.
- **Real provider errors.** A failure now shows OpenRouter's status, message, provider name and the provider's own text, not just "Provider returned error".

### Step 1: start over, light

Squad now does one thing. You type what you want to build; six models write a PRD at the same time; the Squad Leader combines them into one Ultimate PRD.

- **One flow.** `squad` opens on "What do you want to build?". A results screen has a tab per member plus "Combine → Ultimate PRD"; Tab/Shift-Tab or the arrows move, Enter opens a PRD in a scrolling full-screen reader, Esc goes back. A tab shows live progress, then the PRD, or the reason it failed. One failure never blocks the others.
- **Saved as they land.** Every PRD is written to `./squad-prds/<idea>/<idea>-<member>.prd.md` the moment it arrives, the Ultimate PRD as `<idea>-ultimate.prd.md`. A second run with the same idea uses `<idea>-2`, `<idea>-3`, and so on.
- **13 sections checked.** A PRD missing sections gets one repair by a cheap model; if the repair would shorten it, the original is kept and a warning shows.
- **Money.** The worst-case price is shown, and approval is asked, before the six calls and again before the combine. Actual cost is shown afterwards. `SQUAD_DAILY_MAX_USD` is a hard cap. A call whose outcome is unknown is never resent and stays counted at its maximum.
- **New configuration.** Six `SQUAD_MODEL_<NAME>` members, `SQUAD_JUDGE_MODEL` and `SQUAD_FORMAT_MODEL`, all `~...-latest` aliases priced from OpenRouter's own listing. `squad setup` writes this file.
- **Removed.** All 19 modes and their `$commands`, `squad run plan`, sessions and resume, the MCP server, export, the catalog and ping machinery, the old setup wizard and every test and script that only guarded them. Deleted, not hidden: git history keeps them (branch `archive/full-squad-1.0`; see `docs/steps/parked.md`).
- **Kept.** Themes, banner, colours, motion effects and layout; `setup`, `doctor`, `theme`, `--version`, `--help`.
- **Smaller.** Two crates instead of seven, about 10,000 lines of Rust instead of about 500,000, and no SQLite or syntax-highlighting dependencies.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- **Dead code removed from `squad-ui`.** Six modules nothing used (`fx/bubble`, `fx/governor`, `fx/meter`, `fx/banner`, `human_money`, `theme/filter`; 1,362 lines) and the unused `serde` dependency are gone. History keeps them.
- **Render-grid tests are cheaper.** The four size sweeps (milestone and battle effects, code and debate screens) now run the boundary sizes, including 80x24 and 160x45, by default. The full 10..=60 by 5..=30 grid is an `#[ignore]`d twin test run nightly by `.github/workflows/nightly-sweeps.yml`. No assertion changed.

## [1.0.0-draft] - 2026-12-05 (never released)

This section describes the pre-reset room app. It was tagged but never published with binaries; Squad was rebuilt from 2026-12-06 and shipped as 1.0.0 below. Kept for history; the commit is tagged `archive/v1.0.0-draft`.

Squad 1.0.0 is the first stable release since 0.8.0. It includes everything from 0.9.0-beta.1 plus the money-safety work below.

### ✨ Highlights

- 💸 **You approve the worst case, never a guess.** Paid work is compared with your confirmation limit by its worst-case ceiling. Enter never approves work above that limit; press the key printed beside Run.
- 🧾 **Headless plans need explicit consent.** In a terminal, `squad run plan` asks before each paid stage. Headless and JSON runs need both `--yes` and `--max-usd` for any paid stage: exit 8 without consent, exit 6 when the cap is too low. Free stages need neither.
- 🔁 **A stage is never bought twice.** Resume skips finished stages, continues only work that was never sent, and stops with exit 8 when a sent request has an unknown outcome, printing the `squad send` command to finish that stage by hand.
- 🛑 **Quitting is safe while a paid reply streams.** Ctrl+C, `/stop`, `/clear`, `/models` and switching sessions cancel the reply first and keep the room open. In the chat input `q` types the letter; from menus and review screens it cancels or goes back.
- 🧭 **Guided recovery and member fail-over** (new since 0.8.0): a failing member is replaced during the run, recovery choices are checked before they run, and F1 help keeps your place.
- 📄 **Readable saved results** (new since 0.8.0): title-first documents, Home/End and g/G navigation, and `d` for technical run details.
- ⚡ **Faster streaming** of long replies: the first chunk still appears immediately.

### ⬆️ Upgrading from 0.8.0

- Existing sessions upgrade to saved-data version 28, with a recovery copy made before migration.
- Scripts that run `squad run plan` headless with paid stages must now pass `--yes --max-usd <cap>`.

### Spending and consent

- OpenRouter `~` alias models (for example `~anthropic/claude-opus-latest`) are priced from their own listing entry like any listed model, so `squad send` and `squad run plan` quote a real worst case instead of refusing with `COST_UNKNOWN`. The alias is sent as listed, and settlement uses the cost in the usage record, which names the model that served it. An alias the listing lacks is still `COST_UNKNOWN`, and no request is sent.
- A peer-judged Tournament's worst-case ceiling now prices each ballot seat at its own model instead of the dearest seat's price, so a mixed cheap/dear panel quotes lower (about half for Opus, Sol, Haiku with a DeepSeek judge). The ceiling still never drops below the cost of every permitted attempt.
- Compare the worst-case ceiling with your confirmation limit. Enter never approves work above that limit.
- Review each paid `squad run plan` stage against the remaining allowance before dispatch. If the cap covers one stage but falls short on the next, Squad keeps the earlier results and exits 6 before the next stage starts. At PRD review, a displayed quote above the allowance exits 6. A saved receipt above the allowance or failing validation exits 8 even with both flags, as does a quote that changes after consent.

### Reliability
- A free model whose reply stream dies no longer stops the plan with a cost approval: a call whose price ceiling is exactly $0 cannot be billed, so it fails like any ordinary provider error and takes the normal retry and failover; priced calls still stop as unknown.
- Negative Nancy's whole-plan revision is now sized like a Patch: its output allowance grows with the plan it rewrites (never below 8,192 tokens), it thinks at low effort, and its execution deadline scales with the allowance instead of stopping at 180 seconds, so long plans are no longer cut off or timed out. Quote, reservation and the request all use the same numbers, and a failover replacement inherits them.
- Patch now returns the complete revised plan. The repair request no longer asks for a shorter plan, the first request says never to summarize, and a revision that keeps under 70% of the plan's words or section headings is sent back once for the full plan.
- Patch output allowance is sized from the plan length with real headroom (2 bytes per token plus 4,096 tokens, up to 64,000), so a long champion is no longer cut off at 16,384 tokens. The quote, the reservation and the wire `max_tokens` still read the same number.
- The Patch now actually sends the output allowance it was sized and priced for. The allowance was saved on the work row but not in the saved work record the executor reads, so every model got only 2,048 visible tokens and long plans ended cut off; the failover replacement now inherits it too.
- Patch now thinks at low effort in the quote, the reservation and the request, because it only rewrites a plan the attack, challenge and rule stages already reviewed. Before, a Patch at medium effort could spend its whole output allowance on reasoning and be cut off with almost nothing written.
- Automatic Patch failover now tries a replacement author that costs more than the one that failed, as long as it fits what the Patch quote approved (two attempts at the dearest author). Before, a replacement had to fit twice the failed author's own price, so a cheap first author left every dearer replacement refused with most of the approval unused.
- The PRD body is readable prose: no `Source excerpt N` fragments, no code-quoted titles or milestone names, and later mentions of a long text carry only its opening sentence.

- A refusal before any request (a price that cannot be bounded, a missing saved model snapshot) now says no request was sent, and no longer warns that started calls may remain billable.
- The open-files warning names the real member count and stays quiet when the limit is enough for that room.
- Resuming a saved plan skips completed stages and reports any unsettled possible charge on them. An approved stage can continue work that was never sent. If an unfinished stage has a sent request with an unknown outcome or unsettled charge, Squad stops before dispatch with exit 8. Squad prints a stage-specific `squad send` command with an explicit cap. An ordinary reply can spend up to that cap and prompts only above your confirmation threshold.
- A request proven unsent may be retried. A definite no-charge refusal settles at zero. An ambiguous failure after sending reports an unknown outcome and possible charge and blocks automatic resend.

### Saved documents

- Strip raw terminal escape sequences and unsafe control characters from saved documents while preserving line breaks and tabs.
- Tune exports keep allowlisted fields, validate run references against saved records, and replace retained IDs with anonymous references.

### Terminal app

- Quit, `/clear`, `/models`, and session switching cancel an in-flight paid reply first and keep the room open. Once cancellation settles, repeat the action to continue.
- On terminal close or SIGTERM, Squad attempts a durable stop with a two-second timeout. The stop releases reservations for proven-unsent work. Sent work without a receipt can retain a possible charge.
- Correct in-app help for approval keys, Ctrl+C, setup navigation and defaults.
- Stream long replies more efficiently by batching ready text after the first chunk, which still appears immediately.
- The whole-path Tournament approval now fits the documented 80x24 minimum: it falls back to a compact layout (one line of per-stage limits, shorter session note) that still shows the worst case, the contest confirmation limit and the approve key. Every approval names the limit it uses: contests and debates follow `SQUAD_DEBATE_CONFIRM_USD`, not `SQUAD_CONFIRM_USD`, and the screen says so. The approve key's label states how much it can spend.
- The setup scan screen warns, before you press `a`, that the paid scan spends real money up to the worst case shown. Free `f` stays the recommended default. The Tournament participant prompt counts the models that exist instead of always saying four.
- A plain question typed without a recipient now goes to `@all`, as the composer placeholder says, and the sent line shows `@all`. Cost approval is unchanged.
- The guided participant prompt accepts model numbers separated by spaces or commas (`1 2` or `1,2`) and shows that syntax.
- The result reader footer lists `g/G` for top and bottom.

### Headless/CLI

- Headless `squad run plan`, including JSON mode and resumes that would dispatch paid work, requires both `--yes` and `--max-usd` for any paid stage. Missing consent exits 8 unless the stage has already failed its cap check. A cap that is too low exits 6. In a terminal, Squad shows the worst case and prompts for each new paid stage. Free stages need neither flag nor a prompt.
- MCP direct review tools refuse a worst-case cost above the confirmation threshold unless the server started with `--allow-self-confirm`.

### Fixed

- Prevent a saved plan from buying the same stage twice. Unreadable or invalid saved plan state exits 4 before dispatch.
- `squad run plan` works with the default roster. A member whose published output limit cannot fund the default high reasoning allowance (Perplexity Sonar Pro Search, 8,000 tokens) now thinks at a lower effort, disclosed in a `Note:` line, instead of failing with `MODEL_PARAMETER_UNSUPPORTED` before the quote. An effort you set explicitly is never changed.
- Failure messages are truthful about money and always name a next step: local failures and declined paid stages say no charge, free-model ($0 ceiling) stops say no charge is possible, and a damaged saved plan is no longer reported as a write failure. Out-of-credit, rate-limit, missing-model, spend-limit and approval failures list the exact command or setting to use.
- A headless `squad run plan` refused before dispatch (exit 6 or 8) no longer wedges the room with `CONTEST_BUSY`. The replay adopts the pending Tournament, and its explicit `--max-usd` replaces a cap saved by a refused run that approved nothing.
- A saved plan resumes after an unrelated OpenRouter catalog change, and a finished plan reports itself complete (exit 0) instead of `CONFIG_INVALID` (exit 3). Only the models the room can call are pinned.
- `SIGTERM` pauses a running `squad run plan` exactly like Ctrl+C (exit 130); the resume then exits 8 with the possible charge.
- Work selected as free never fails over to a paid model, so the PRD stage no longer ends in `INVALID_STATE_TRANSITION` after paid calls; a refusal before any provider call shows `charged: $0.00` instead of `unknown`.
- Setup-scan calls on zero-priced models that the provider rate-limits (HTTP 429) settle at $0 instead of staying unknown forever.
- Saved result summaries no longer print "recorded source text" glued to a label; they say the answer is recorded below.
- `squad sessions` prints each session's short id, the form `squad -r <id>` accepts.
- The PRD and result header date uses your local calendar day. Stored timestamps stay UTC.
- `squad run plan` works with the default roster. A member whose published output limit cannot fund the default high reasoning allowance (Perplexity Sonar Pro Search, 8,000 tokens) now thinks at a lower effort, disclosed in a `Note:` line, instead of failing with `MODEL_PARAMETER_UNSUPPORTED` before the quote. The same rule lowers an effort you set explicitly, with a true note; the quote, the reservation and the request sent (members, fail-over replacements and judges) always use the same effort, so a call is never sent with more reasoning than it reserved.
- Failure messages are truthful about money and always name a next step: declined paid stages and failures that prove nothing was sent say no charge, a worker, storage or closed-feed failure after a request started says the charge is unknown, free-model stops say no charge is possible only with a saved $0 ceiling, stage refusals say no new work started for that stage, and a damaged saved plan is no longer reported as a write failure. Out-of-credit, rate-limit, missing-model, spend-limit and approval failures list the exact command or setting to use.
- `squad doctor` without a key prints the setup file path, the copy-paste `KEY=` block and the check command again, and shows one line (`Model checks: not run yet; run squad setup`) instead of a failure block with cost text before any model snapshot exists.
- A headless `squad run plan` replayed after its quote expired cancels the stale Tournament and shows a fresh quote, instead of asking consent for the old one and stranding the stage as an unknown charge.
- `squad export`, `sessions`, `models` and other text output exit 0 quietly when the reader closes the pipe (`| head`) instead of panicking.
- A saved plan's cap can be raised on resume only while no stage has been approved or charged; the exit 6 advice now says so.
- The PRD stage of `squad run plan` no longer refuses your own plan as `CONTEXT_TOO_LARGE`. Its request bound counted the goal twice, so a 70 KB plan seemed to overflow 256k-token models; it now counts the goal once, as sent. A writer whose context still cannot hold the material is seated out (announced as `plan.prd_fit` / `Note:`), then a summary and smaller stages are tried, and only when nothing fits does it stop, naming the model, the size and the limit with a next step that works mid-chain.
- A PRD member step is reserved at the price of the member that runs it, not at the dearest member's price for every member (flagship five-member roster: $90.93 worst case before, $24.76 after).
- Completed plan stages whose attempts are all settled with a final provider cost count only their known charges against `--max-usd`, on a fresh run and on resume. A stage with an unknown, unsettled or in-flight attempt still keeps its whole approved ceiling, and the exit 6 advice and `docs/cli.md` say so.
- The Patch stage's output allowance follows the plan it rewrites (up to 16,384 visible tokens, bounded by the model's published output limit) instead of a fixed 2,048, so `squad run plan` finishes on long goals. The Patch quote's worst case prices the same allowance that is reserved and sent.
- A Patch cut off on a fail-over member whose approved budget has no room for the shorter retry now stops with a typed, actionable message (`MODE_INVALID_OUTPUT`) instead of `INTERNAL_ERROR`.
- A stopped plan stage whose calls all have a final cost reports that known cost, and the "Cost unknown" paragraph appears only when a call has no final cost.

- 🔁 **A stage whose fail-over member completes now counts as done.** When the first Patch member failed and Squad switched to another member that finished the patch, `squad run plan` still stopped with the first member's error. A stage now follows its fail-over replacement and fails only if the replacement fails too; the failed attempts stay recorded and charged.

- 🔁 **A dearer fail-over model no longer kills a paid stage.** A replacement that costs more than the failed model's per-step share now draws on the stage's approved remaining allowance (never past the approved ceiling, your cap or the daily limit), and a refusal that started no call no longer claims a cost is unknown. Usage totals also use each call's final receipt, so a settled run reports its charges as final.

<details>
<summary>All detailed changes since 0.9.0-beta.1</summary>

- Keep rejected command-line values private and include a stable cause category in CLI JSON errors.

- Keep CLI failure causes typed at their source: preserve fixed repairs, owned session IDs and HTTP status while withholding rejected prompt text, provider diagnostics, credentials and derived storage paths.
- Distinguish unavailable session locks from locks held by another room; keep existing retained ledgers unchanged.

- Preserve explicitly public CLI validation causes, argument values, HTTP statuses, owned session IDs and recommended repairs while keeping credentials and private failure payloads withheld. Keep JSON session management quiet during upgrades; recovery notices remain stored.

- Route legacy argument errors and partial startup-check reports through the shared CLI failure presentation, withholding rejected values and private diagnostics.

- Explain saved-work and charge uncertainty after a closed CLI feed; show labelled budget-argument repairs.

- Show the selected participants before human planning-stage approval. JSON and quiet output retain their structured contracts.

- Keep `run plan --json` stderr clean when stdin and stderr are terminals.

- Save unapproved contest drafts in the session and print a command to approve and run them. Honor numbered Question review choices and preserve the recommended cancellation default.
- Refuse `send /ping --no-wait` before model checks. Distinguish missing quote sequences, the 12-reference limit, and approval refusals from daily budget exhaustion.

- Preserve contest draft spending caps on replay, including from busy rooms and quiet sends.
- Show active holds and available balance on reservation refusals. Report retired models explicitly in catalog proof JSON and give a safe next step when a free quota reset is unknown.

- Show the USD maximum before quiet draft approvals and preserve Unicode in shell commands. Reservation refusals distinguish the pre-submission balance from the decision, and cancelling a retired-model proof exits as cancelled.
- **Added:** Forward fresh durable upgrade notices and explicit acknowledgments through the open room, so terminal clients can preserve notices across reopen and report acknowledgment failures.
- **Fixed:** The terminal upgrade notice stays pending until a plain-key Continue or a confirmed native copy.
- Held contests show paid approval only when their quote is visible. The room keeps billing notices visible alongside the saved-work status.

- Saved work held at the free allowance retry limit stays visible after reopening. Quit preserves it, and paid continuation requires a quote for that contest.

Changes since v0.9.0-beta.1.

- **Added:** Save standalone documents with accepted evidence, readable labels, ledger costs, recorded judges and persistent locations. Saved reports retain model provenance, distinguish charges from estimates and preserve accepted source as quoted data.

- **Added:** `squad ping` checks model reachability. For paid checks above the configured threshold, `--yes` approves one displayed quote.

- **Fixed:** Terminal Question reviews label approval for the exact quote and select Cancel by default.

- **Added:** Paid ordinary sends show the exact maximum and can resume or cancel the saved review by run ID. Headless sends that need approval exit with status 8.

- **Fixed:** Terminal questions, retries, and regenerations use exact admission. Paid approval shows the maximum and a recommended Back choice. Expired or changed reviews can be refreshed or cancelled.
- **Fixed:** Scheduled catalog audit artifacts use portable endpoint filenames and include an ID-to-file map. Refreshed DeepSeek V4.1 Flash, Muse Wonder and Lyria 3 Pro Preview from OpenRouter's public metadata.

- **Changed:** Use exact reviewed ceilings for paid room work, including model checks, and preserve the approved plan across retries and restarts. Each provider send is accounted for separately. Unconfirmed charges remain visible until reconciled or conservatively estimated.
- **Changed:** Saved sessions upgrade to schema 28 with a recovery copy before migration. Keep that copy if you need to reopen the session with an older build.
- Tournament defaults to participants judging, with an honorary judge only if needed. Add `@judge` or set MCP `jury: "judge"` for single-judge scoring. Tournament supports two or more entrants.
- MCP Tournament quotes with `max_usd` return a one-use receipt. The direct Tournament tool funds the exact quoted ceiling before dispatch.
- A Tournament with no participant selectors uses the first four available roster members. Use `@all` for everyone or select entrants by name.
- Renaming a historical member named `peers` lets an unfinished Tournament continue with its original bracket and the new nickname available for future work.
- Each session appends saved conversation and Tournament evidence to a local Markdown log. The terminal reads earlier Tournament text from that log on scrollback.
- The live Tournament transcript shows each full submission and its feedback, with revision markers, rank movement, round progress, and a champion card. F7 toggles the compact scoreboard.

- **Fixed:** Compact setup keeps the resize hint visible and blocks the free-scan shortcut when the screen omits that choice.

- **Fixed:** Startup names the newer database and compatible recovery copies. Narrow setup consent preserves Back and the recommendation, and Help describes the action shown on the consent screen.

- **Fixed:** Short setup screens retain a recommended choice and a way back. A Question review uses the same expiry decision for the control it draws and the key it accepts.

- **Fixed:** Paid setup requires the displayed maximum. Question refresh swaps reviews in one transaction, and cached setup pings retain their original timestamp.
- **Fixed:** Ctrl+C cancels the Question preview in a small terminal. Refresh preserves a resumable review and reconciles the live quote after a refusal.

- **Fixed:** Increase price precision only when needed to preserve affordability, reached-limit comparisons and displayed stage or ledger totals.

- **Fixed:** Round model-picker workload sample prices to nearest and keep their stated token assumptions visible.

- **Fixed:** Name session-limit scope in room accounting and F1; distinguish a blocked step from spent funds, hide raw refusal identifiers, and keep complete ledger amounts visible.

- **Fixed:** Describe an unaffordable step without falsely claiming the limit is spent, and explain each session’s local-day ledger scope.

- **Fixed:** Preserve nonzero sub-cent quotes in followup and PRD recovery, explain session scope, and identify the recommended repair.

- **Fixed:** Use setup’s model-check vocabulary for judge replacement, mark its recommended choice, and describe Enter’s selected action.

- **Fixed:** Subtract active holds from displayed session funds in Core and CLI refusals; preserve unknown accounting instead of inventing available funds.

- **Fixed:** Keep exact tiny thresholds and huge whole-dollar figures intact when rounding human prices.

- **Fixed:** Format human prices consistently: cents normally, conservative ceilings and remaining funds, and readable nonzero sub-cent amounts; keep machine numbers exact.

- **Fixed:** Keep replaced reply seats labelled after reopening or resync, including replacement chains and failed successors, while preserving queued work.

- **Fixed:** Retain other queued work counts on a replaced reply seat.

- **Fixed:** Preserve Patch recovery choices and show superseded reply seats as replaced after automatic failover, without retaining an obsolete failure modal.

- **Fixed:** Keep hidden-model counts and the selected-free summary visible at 80 columns while retaining the recommended Save cue.

- **Fixed:** Label each guided stage price as an upper bound and explain that planned bounds are not charges.

- **Changed:** Explain session-limit scope in F1 while preserving sub-cent prices.

- **Fixed:** Keep changed-plan warnings factual and derive their approval keys from the current confirmation limit instead of repeating Core key advice.

- **Fixed:** Make paid F1 describe the exact live plan and keep retired reviews from blocking help examples.

- **Fixed:** Let completed sessions return to guided work, palette commands and session switching when only retired preflight metadata remains; live price reviews still block navigation.

- **Changed:** Use session-limit wording in paid warnings and capped quote explanations while retaining stored warnings and quote authority.

- **Fixed:** Retire stale paid preflight panels and keys when their exact plans finish, while preserving fresh changed-plan and judge-only repair quotes.

- **Changed:** Name the Session limit and its separate session ledger/local-day reset in paid preflight and guided review; distinguish remaining session funds from the confirmation limit.

- **Fixed:** Keep selected models, prices and controls visible in small setup windows, retain full details through F1, and redraw modal screens immediately on resize without changing drafts.

- **Changed:** Mark setup’s low-readiness and retry defaults as recommended while retaining their keys and Back choices.

- **Changed:** Name the spending guard Session limit in setup and refusals, explaining the local-day reset and separate session ledgers.

- **Changed:** Explain Squad and the $0 first free-model contest on the key screen, state the key requirement and lack of an offline demo, and retain visible save timing and exits.

- **Changed:** Clarified setup model-check vocabulary and ready/proven limits in F1 help, while retaining original technical check evidence.

- **Changed:** Clarified preflight confirmation help and marked the displayed Run or Back default as recommended.
- **Fixed:** Give rename and deletion their own help, bind failure details to the current event, and offer a Debate picker requiring exactly two explicitly selected members. Failed-reply receipts distinguish known charges, unknown charges and saved partial output.

- **Fixed:** Prioritize Sessions and transcript search help over underlying guided tasks, and open current error details before saved follow-up material.

- **Fixed:** When a debate fails, unused funding returns immediately and its plan stays available for settling requests already sent.

- **Fixed:** Native judge and Tune candidate requests validate the pinned model’s capabilities without adding a response format to their provider requests.

- **Fixed:** Paid quota continuation keeps a contest within its accepted quote across later calls. A tournament that needs more money pauses with a new quote or a choice to keep its saved answers.

- **Fixed:** Legacy and targeted paid-continuation requests both require the selected contest’s own current held work; an unrelated account pause cannot quote or convert unheld free work.

- **Fixed:** Context-sized PRD summaries and stages subtract the same prompt and separately emitted schema allowance used by request admission, then freeze smaller stage limits that fit the selected models.

- **Fixed:** Stopping an interrupted Census makes each already accepted hunt readable once without resending the unknown request or advancing the blocked pass.

- **Fixed:** Recognize both daily free-request resources, including the real high-balance allowance, in HTTP headers, provider messages and saved pauses; unrelated prefixed and per-minute resources stay ordinary throttles.

- **Fixed:** Release only unused future-call reservations when a started result becomes unknown; keep the original possible charge counted without reserving an automatic resend.

- **Fixed:** Keep rejected provider output out of public usage, snapshots and replay; retain private per-attempt proof with at most 4,096 UTF-8 bytes of raw text plus status, cost facts and full-text digests.

- **Fixed:** Publish matching held-work release facts for manual reopening and explicit paid approval, retaining original reset evidence and distinguishing eligibility from a provider start.

- **Fixed:** Targeted paid continuation requires the selected job to remain held, includes saved future Survey and other native bindings, and clearly prices all held seats in the whole contest.

- **Changed:** New Forecast revision prompts describe the admitted task without once-only execution wording; previously saved prompt sources remain frozen.

- **Fixed:** Treat only exact daily-allowance identifiers as an account-wide pause; similarly named per-minute resources remain ordinary rate limits, including saved legacy errors.

- **Fixed:** Keep normally finished nonempty tournament replies as answers without wording-based reminders, forfeits or extra provider calls; only structured output facts decide unusable answers.

- **Fixed:** Bind a held-job paid quote and its one-use approval to the selected saved contest and work, price its frozen stages without unrelated room models, and refuse unsupported standalone paid conversion explicitly.

- **Fixed:** Publish original-receipt quota hold and reset facts, backfill saved holds once, and expose reset maintenance without claiming a provider start; fallback checks never promise a provider reset.

- **Added:** Cancel an individually selected held reply, case or debate using its current saved marker; release only that job’s unused reservations and retain started unknown charges.

- **Fixed:** Never automatically resend an interrupted provider stream without a saved terminal result; retain its possible charge and labelled recovery, and keep definitive responses, unsent proofs and committed repairs distinct.

- **Fixed:** Recognize daily allowance identity supplied only in HTTP headers, preserve its validated reset and handle non-object error bodies safely without confusing ordinary throttles with daily limits.

- **Fixed:** Recommended tournament Stop retains Retry and Continue recovery choices on reopen without starting new calls or erasing saved answers and charges.

- **Fixed:** Tournament recovery uses the schema-28 live-seat rule for guarded metadata and deterministic reply selection, and releases the current seat's unused hold when carrying a forfeit.

- **Fixed:** Saved free work re-arms once after its originally validated allowance reset, atomically across hard kills; fallback checks remain bounded and do not invent provider resets.

- **Fixed:** Approved paid continuations publish one Running event after their durable provider start even after free-quota episode metadata is removed.

- **Fixed:** Requests blocked by an earlier unknown result report their own identity and unsent state while retaining the earlier cause for review.

- **Changed:** Interrupted requests with a durable provider start and no committed local result remain result-unknown and are never resubmitted automatically. Saved answers and unresolved charges are retained; recovery offers an explicit Stop before a fresh reviewed request. Unstarted claims still resume, and committed rejected-output repairs keep their admitted repair path.

### Compatibility and scripting

- **Changed:** Opening a beta session upgrades its database from schema 26 to 27. Back up the complete data directory while Squad is closed; restore that backup to return to the beta.
- **Changed:** When `SQUAD_JUDGE_MODEL` is unset, use `baidu/ernie-5.5-flash-preview:free` as judge. Explicit model settings are retained.
- **Changed:** Pin the implicit Claude, Fable, OpenAI and Grok defaults to `anthropic/claude-opus-5.5`, `anthropic/claude-fable-5.2`, `openai/gpt-6.2-sol` and `x-ai/grok-4.7`.
- **Changed:** Paid setup starts with Mid-price. Choose Cheap, Mid-price, Premium or individual models explicitly; presets require enough proven members.
- **Added:** Record the newest Squad version that writes a data directory and warn older updated builds about newer data. This advisory record does not reverse schema upgrades.
- **Added:** Use `SSL_CERT_FILE` with a PEM CA bundle to trust a private MCP OAuth issuer. Invalid, empty or unreadable bundles require correction before server startup.
- **Changed:** `squad catalog prove` requires `--free`, `--cheap` or explicit model IDs. Invalid selections and negative or nonfinite `--max-usd` values exit with usage code 2.
- **Changed:** With `--json`, help and version output use versioned JSON records; read their `text` field.
- **Changed:** Identify Squad with application and repository headers on OpenRouter requests, including public catalog requests. Catalog requests send no key or prompt, and the hints host receives no app headers.

### CLI contracts

- **Fixed:** Daily free-request quota pauses use documented exit 7, preserve JSON error/reset/resume information, and respect quiet text output.
- **Fixed:** Theme storage failures return exit 4 with the destination and writable-configuration recovery; invalid names, sources, and name collisions retain exit 2.
- **Fixed:** JSON commands suppress writer-version and default-roster upgrade prose on stderr.

- **Fixed:** Theme and prompt-pack errors offer labelled recovery choices with one recommendation; detailed choices are preserved without an unrelated generic fix.

- **Fixed:** Structured provider refusals forfeit only their tournament seat, distinguish a model declining from provider filtering, and retain the original response for review.
- **Fixed:** Remove prose refusal inference for 1.0: valid paid answers such as “Sorry.” remain answers unless a structured provider or local bounded-reminder outcome says otherwise; heuristic refusal detection is a 1.1 candidate.
- **Documentation:** Describe Retry failed seats, Continue with existing answers and Stop, including purchases and saved-answer behavior; visibly recommend the safest Stop choice in recovery and confirmation menus.

- **Fixed:** Visible answers retain an explicit provider refusal flag in their usage receipt, independently of content filtering and the finish reason.

- **Fixed:** Room runtime errors retain a rejected submission’s original code and explanation.

- **Fixed:** New-mode execution retains typed submission refusals for work-local reporting.

- **Fixed:** Native tournament feedback preserves storage failures instead of mislabeling them as unusable work.

- **Fixed:** Router rejections identify actual SQL and store outages separately from domain internal errors.

- **Fixed:** Rejected results and Thinking updates fail only their assigned work, preserve recovery choices, and let the next queued job run.

- **Fixed:** Submission acknowledgements distinguish store outages, stale work, and domain refusals without losing their original diagnostics.

- **Fixed:** Executor submission refusals retain their original cause and recovery choices in a dedicated capability error.

- **Tests:** Positively unsent worker cancellations require a known zero-cost accounting record while still proving the executor was never polled.
- **Fixed:** Recovery plan caps include settled conservative estimates for earlier lost-receipt attempts, preserving the fresh quote and the existing late-correction accounting rules.

- **Fixed:** Tournament recovery upper-bound prices show all six decimal places from integer microdollars, so small or large caps are never rounded below their admitted amount.

- **Fixed:** Failed paid tournament recovery requires a separate one-use approval above the configured forecast threshold, with Stop selected and fresh price and daily-cap checks before work starts.
- **Fixed:** Tournament cutoffs, empty or filtered answers, and exhausted non-answer reminders forfeit only their seat while retaining actual provider usage.
- **Fixed:** Unclaimed ordinary replies stop blocking tournaments after two minutes, pause their dispatch clock during free-account quota waits, and offer safe dismissal or editing the original question.
- **Fixed:** Session deletion releases unused prepaid work reservations and refunds prepared requests that never reached the provider. Sending and unknown charges remain available for reconciliation.
- **Fixed:** Terminal work releases its unused generation reservation while retaining the possible charge for a request already sent.

- **Fixed:** Native sends use the billing day assigned at Start for daily limits and settlement.

- **Added:** Tournament and direct-review admission can preview the whole-run maximum and confirm the exact quote once by receipt.

- **Fixed:** Paid retries and regenerations ask for a fresh quote when the earlier price choice cannot be established.
- **Fixed:** Provider timeouts keep their explanation and possible charge without triggering an automatic resend when the result is unknown.
- **Fixed:** Ordinary replies held by a contest stay queued without funding until release.
- **Fixed:** Input remains available for export even when every selected member's queue is full.
- **Fixed:** Lease recovery preserves unsent attempts and carries confirmed-failure timing forward without releasing unresolved charges.

- **Fixed:** Admission includes published prompt cache-write premiums in request quotes.
- **Fixed:** An overbilled contest returns unused and provably unsent holds immediately while keeping possible charges from requests already sent.
- **Fixed:** Reopened native work keeps its original spending run across retries.
- **Fixed:** A contest with exhausted approval requires a fresh explicit receipt before paid work can resume.
- **Fixed:** Cancelling or failing work after sealed zero-charge rejections returns its logical reply attempt without erasing the send history, including when a prepared successor is abandoned after cancellation.

- **Added:** Set `SQUAD_CONFIRM_USD` to change the ordinary confirmation threshold. The default is $2.00, and `squad doctor` shows the effective value.

- **Fixed:** Native provider sends use the confirmation already granted for their logical quote while continuing to enforce the current spending limits.

- **Added:** Exact ordinary Question reviews carry the full reply and retry quote, recover after reopening and move the same hold to the provider call.

- **Fixed:** A provider charge above its request bound immediately reduces the contest’s unused approval. When it uses all remaining funds, the contest stops paid sends and offers a fresh quote.

- **Fixed:** Native recovery preserves unsent attempts and valid approvals, counts late earlier receipts, and carries bounded cooldown credit and fallback pacing across sends.

- **Fixed:** An above-quote provider receipt reduces capacity for every later send, including scopes funded or prepared earlier.

- **Fixed:** A definite native failure can retry within its attempt and spending limits while its possible charge stays reserved for reconciliation.

- **Fixed:** Complete HTTP 429 rejections can release their holds when the provider omits a message and supplies no billing evidence.

- **Fixed:** Saved-data upgrade 28 can resume or replay existing schema objects without overwriting corrected charges.

- **Fixed:** Regeneration supersedes a completed reply while retaining its original price choice and quote, without misclassifying it as failed-work replacement.

- **Fixed:** Native rate-limit retries retain one logical reply attempt while each physical send has its own settled rejection and returned hold before the next admission.

- **Fixed:** Queued requests apply the live limit when the writer admits their actual send.
- **Fixed:** Incomplete provider errors cannot invent zero-cost receipts; valid top-level receipts remain usable despite opaque diagnostics.

- **Fixed:** Counting an unresolved charge at its reserved maximum keeps that cost counted and never authorizes an automatic retry.

- **Fixed:** A receipt for another generation cannot clear an unresolved call or restore spending room.
- **Fixed:** Replacing a job first requires cancelling its unsent prepared calls, keeping their holds recoverable.
- **Fixed:** Every provider POST has its own admission and durable attempt history; a saved rejection is settled before a quoted retry can send.
- **Fixed:** Startup distinguishes both published daily free allowance identifiers from similarly named upstream limits on real HTTP errors.

- **Fixed:** Pending paid calls can be safely abandoned or recovered after a crash; receipt settlement releases their holds once, including after session deletion.
- **Fixed:** Lazy provider requests recheck the current day, limit, prices and session at the actual send; a late refusal releases unsent money and offers a fresh quote.
- **Fixed:** Replacement work preserves immutable original price choices and quotes across approval and reopening.
- **Fixed:** Inner transport retries retain the earlier rejection before sending under a new attempt number; startup rate-limit labels distinguish both published daily identifiers from look-alike names.
- **Fixed:** Retired billing evidence is created by the saved-data migration; deleting an older unopened store now requires an explicit upgrade first.

- **Fixed:** Executor-owned provider attempts send once; parameter repair and rate-limit retries require fresh financial admission instead of reusing a paid permit.

- **Fixed:** The shared admission boundary retains whole-run spending ceilings across stages and reopening, binds one-use approval to the current request and prices, and prevents copied permits from starting another call.

- **Fixed:** Regenerating a reply preserves its original price-class choice and accepted quote, so a free reply cannot silently become paid after a catalog refresh.

- **Fixed:** Probe estimates stay distinct from receipts, unavailable receipts cannot strand holds, and late billing notices and balances reach live clients in order.

- **Fixed:** Receipt corrections explain lower and below-limit charges once; missing-counter corrections replace stale usage costs so replay cannot restore an old charge.

- **Fixed:** Debate quotes identify future replies and judge prompt sizes as planning estimates; larger rendered requests stop for a fresh quote without enlarging accepted spending.

- **Fixed:** Extreme legacy estimates keep consuming capped budgets with saturating arithmetic; corrections cannot add a receipt to an already-charged amount with an unknown baseline.

- **Fixed:** Reopening a room cannot run paid startup or alias probes against its saved free choice; skipped checks explain how to approve a scan or choose free models.

- **Fixed:** Retry and automatic replacement preserve the original price-class choice and accepted quote; missing paid consent cannot become paid consent after a catalog refresh.

- **Fixed:** Unrecoverable work receipts settle at their reserved estimate after five minutes, including known IDs and crashed leases; live requests remain protected and late receipts still correct the charge.

- **Fixed:** Authoritative provider costs settle charges even when token counters are missing; absent counts remain unknown, and corrections still trigger limit warnings.

- **Fixed:** Startup-probe holds missed by a quick reopen are revisited by periodic receipt recovery after their existing grace period.

- **Documentation:** Clarify schema-28 recovery compatibility, replacement markers, session deletion and retained billing/recovery copies.

- **Fixed:** Daily free-quota errors retain their canonical allowance type in billing diagnostics even when no reset time is supplied.

- **Fixed:** Schema-28 backfill leaves non-finite or unsafe historical float estimates without settled authority, preserving the original ledger instead of saturating an integer.

- **Fixed:** Debate first and repair calls draw their own approved quote shares, and new quotes include rendered member prompts and framed UTF-8 history; unchanged paid plans no longer fail an averaged-share or full-context check.

- **Fixed:** Debate round pricing refusals retain their true code and fresh-quote choices; they cannot advance a round as an unscored result.

- **Fixed:** Session deletion scrubs user tables whose names resemble SQLite's internal prefix.

- **Fixed:** Saved-data upgrade notices remain pending across restarts until explicitly acknowledged, with missing recovery copies reported.

- **Fixed:** Session deletion retains receipt replay and conflicting-cost evidence alongside existing billing totals and holds.
- **Fixed:** Session deletion also retains whole-run billing ceilings and one-use approval/start facts for late charges.

- **Fixed:** Existing exports are kept under numbered names unless replacement is explicitly chosen; terminal collisions offer keep both, replace and cancel.
- **Fixed:** Interrupted deletions block room work and offer working restore, finish and later recovery commands.
- **Fixed:** Committed deletions durably retain file-removal intent and resume ledger archiving and file cleanup on startup.
- **Fixed:** Deletion disclosure counts orphan recovery scratch files and includes them in removal commands.
- **Fixed:** Newer saved formats are checked without SQLite before writability probes, chmod, locks, WAL setup or legacy conversion.

- **Fixed:** Refuse newer saved sessions before updating interactive selection metadata.
- **Fixed:** Report completed upgrades with the recovery path and numbered rollback instructions.
- **Fixed:** Session deletion counts retained recovery copies and shows how to remove them; copies are retained indefinitely until explicit removal.

- **Fixed:** Preserve exact closed-beta database bytes in verified recovery copies, announce completed upgrades with their recovery path, and offer labelled retry/cancel choices when storage cannot upgrade.

- **Fixed:** Keep a private, WAL-complete recovery copy before upgrading an existing session schema; a failed copy leaves the original session unchanged, and deletion explains when recovery copies are retained.

- **Fixed:** Legacy quota receipts match native saved errors regardless of JSON key order, preserving the original daily-reset barrier across replay.

- **Fixed:** Admission counts separately emitted response schemas as well as completed messages; previews reserve a bounded sanitized schema allowance and oversized requests stop before transport.

- **Fixed:** Conservative billing estimates and corrections above the daily limit reach headless and MCP callers, including quiet output and tool errors.

- **Fixed:** Fresh paid work and saved per-model debate quotes retain their actual selected price class without authorizing unknown paid upgrades.

- **Fixed:** Price-filtered probe 404s explain that no provider fits the selected cap, retain that cap, and show working startup retry/back choices instead of declaring the model retired.

- **Fixed:** Finalized billing estimates remain inside plan caps and fallback allowances until real receipts correct them, using one integer settled-cost ledger.
- **Changed:** Saved-data schema 28 preserves existing rows, backfills settled amounts, and fences older writers after a private recovery copy.
- **Fixed:** Replaced tournament entrants release their seat while a second live reply remains forbidden; SQL NULL or malformed scheduling metadata stays live in the index; a present replacedBy key, including JSON null, counts as replaced.

- **Fixed:** Quota resets use the original durable receipt across replay and backward clock changes; legacy implausible resets stay ignored and produce explicit retry/resume/cancel advice.

- **Fixed:** Missing or legacy price-class evidence permits only models that are free now; paid execution requires a recorded paid choice or a fresh explicit approval.

- **Fixed:** Unsent transport failures release holds at zero; lost request IDs finalize after five minutes as visible conservative estimates, with live budget updates and automatic correction by late receipts.

- **Fixed:** Completed Patch prompts and every repair/reminder retry must fit context and reserve their full appended messages; oversized input is refused instead of under-reserved.

- **Fixed:** Native fixed plans admit their completed first and repair prompts before sending; unchanged or cheaper saved steps no longer fail an unrelated full-context price check.

- **Fixed:** Later stages of older free plans retain their historical free choice across catalog refreshes instead of silently acquiring a paid class.

- **Fixed:** Older queued work resumes without new price-class metadata; recoverable historical free choices remain protected and unknown choices use ordinary budget admission.

- **Fixed:** Startup explains when an alias has no enforceable probe price and offers refresh, concrete-model selection and cancellation instead of reporting provider silence.

- **Fixed:** Ignore daily quota reset times more than 25 hours after receipt, retain believable reset times, and show when a provider reset time was ignored.

- **Fixed:** Queued and saved-plan work retain the selected free/paid class; a free-to-paid change stops for review unless an exact paid continuation was explicitly approved.

- **Fixed:** Saved fixed-plan steps stop for a fresh quote when current call prices exceed their approved share, before starting a provider request.

- **Fixed:** Reopening honors a lower configured daily cap; explicit increases remain active only for the current session and local day.

- **Fixed:** Interrupted calls without billing receipts stay unresolved and reserved; known-unsent calls release their hold only with explicit zero-cost evidence.

- **Fixed:** Patch admission includes server-issued finding IDs and final retry instructions in its prompt bound before sending.

- **Fixed:** Sync the containing directory before acknowledging settings, roster, writer-version, menu-preference and recovery-manifest replacements.

- **Fixed:** Interrupted deletion receipts keep sessions discoverable and report labelled finish, restore (recommended), and decide-later recovery choices.

- **Fixed:** Slash-command exports use the same private atomic writer as CLI exports, with mode 0600 and refusal of symbolic links.

- **Fixed:** Session deletion retains billing attempt identities, provider receipts, model billing details and unresolved holds alongside totals, and explains what is kept.

- **Fixed:** Publish private saved documents and exports atomically; interrupted writes preserve existing files, never expose a partial new document, and leave replaced scratch paths untouched.

### CLI contracts

- **Fixed:** Ctrl+C during `send`, including terminal approval, durably stops active work and reports known and unresolved charges with a saved-session check command. A second Ctrl+C exits immediately if cleanup stalls.

- **Fixed:** Daily free-request quota pauses use documented exit 7, preserve JSON error/reset/resume information, and respect quiet text output.
- **Fixed:** Theme storage failures return exit 4 with the destination and writable-configuration recovery; invalid names, sources, and name collisions retain exit 2.
- **Fixed:** JSON commands suppress writer-version and default-roster upgrade prose on stderr.

- **Fixed:** Theme and prompt-pack errors offer labelled recovery choices with one recommendation; detailed choices are preserved without an unrelated generic fix.

- **Fixed:** Keep damaged-session JSON output clean on stderr and include the session, store path, and labelled recovery choices in its `diagnostic` field.
- **Fixed:** Refuse every existing session-deletion receipt, including pending receipts from interrupted attempts, and preserve it and session data. New receipts are reserved exclusively before scrubbing, including concurrent collisions.

### Judging evidence

- **Fixed:** Pause tournament non-answer reminders on daily free quota refusals instead of settling the seat with a fallback answer; retain completed entries for resume.

- **Fixed:** Recognize daily free-quota markers regardless of letter case and preserve the exact HTTP reset time even without a remaining-count header.

- **Fixed:** Preserve history-store outages during member context preparation and retries without inventing a failed seat or fallback result; release a known-unsent attempt at zero cost while retaining prior provider charges.

- **Fixed:** Keep Blow it up rulings resumable on quota exhaustion without inventing a participant judge or replacing retained fallback material.

- **Fixed:** Keep question-first debates collecting while a quota-paused answer resumes, and include the resumed answer in the participant picker.
- **Fixed:** Retain the correct preceding-round feedback across tournament recovery jumps without mixing contests.

- **Fixed:** Bound queued tournament dispatch, preserve watchdog retry deadlines and suspend queued clocks atomically during free-quota pauses.
- **Fixed:** Offer bounded retries, saved-answer continuation and a default Stop after tournament failure; preserve original answers and charges instead of rerunning successful seats.
- **Fixed:** Record an over-limit tournament answer as a forfeited seat with its original charge, while the other entrants keep streaming.

- **Fixed:** Keep substantive numbers and software versions intact when hiding tournament model identities, including resumed runs with older identity maps.
- **Fixed:** Align Blow it up ruling instructions with all three supplied schema statuses and distinguish unchallenged findings from whole-report judge fallback.

### Model catalog

- **Fixed:** Disclose retired saved bindings before startup checks and require an explicit run-local choice for retired proof selections. Cached and newly probed alias targets pass the same retirement check before health checks or execution.
- **Fixed:** Compare catalog drift against acknowledged retirements and hint-only metadata, reject stale captures, and keep historical missing hints from blocking proposals.

- **Fixed:** Refresh release model metadata, hide five vanished IDs and the unserved free router, and audit prices, capabilities, expiry and provider availability in the daily catalog workflow.

### PRD quality

- **Fixed:** Keep the same physical judge eligible when a retained PRD merge resumes after account allowance exhaustion.

- **Fixed:** Bound PRD quality repair by the remaining attempt allowance and reject contrary scope promoted from a single source.
- **Fixed:** Keep guided PRDs anchored to the complete original request and patched plan; repair missing named capabilities and declared producer dependencies, and disclose remaining coverage gaps.
- **Fixed:** Reconcile PRD review remedies, risk state, questions and prose prerequisites with final tasks through bounded repair; preserve historical evidence and keep planned decisions open.
- **Fixed:** Label PRD stage spend from reconciled attempt microdollars and disclose unresolved receipts.

### First run and setup

- **Fixed:** Mask formatted Bearer credentials and use a saved artifact ID in copy errors instead of a title-derived filename.

- **Fixed:** Mask Bearer credentials without changing surrounding punctuation and identify symbolic links when a PRD copy is refused.

- **Fixed:** Mask credentials in compact JSON examples and show the requested destination when a local PRD copy fails.

- **Fixed:** Keep unapproved paid repairs off the default recovery action, return a session-relative PRD reference, and preserve JSON punctuation when masking credentials.

- **Fixed:** Keep recovery keys aligned with the highlighted action, scrub nested saved failures, retain failed PRD copy references, and show declined paid startup checks as uncharged.

- **Fixed:** Make Enter follow the recommended recovery exit after failed startup checks, keep successful CLI JSON content intact, and preserve charge uncertainty when startup checks or saved failures lack a durable send record.

- **Fixed:** Keep the optional keyboard retry control on eligible failed replies when cleaning their diagnostic text.

- **Fixed:** Keep cleaned call-failure references and charge disclosures in shareable result files.

- **Fixed:** Retain charge warnings alongside terminal recovery help and require a typed transport cause before reporting that a request was never sent.

- **Fixed:** Treat JSON-string and unstructured error bodies as private diagnostics even when they claim public-cause metadata, discard malformed public-cause fields, and retain typed causes when presenting pre-start charge wording.

- **Fixed:** Retain typed failure causes and timeout durations through both shareable-export cleaning passes, matched to the original work and attempt, while preserving charge disclosures.

- **Fixed:** Carry source-owned public failure causes separately from private diagnostics through protocol records, model workers, core failures and terminal saves; preserve public setting names, HTTP statuses, timeout durations and saved-data error kinds.

- **Fixed:** Clean historical failures at the terminal presentation boundary, remove duplicate diagnostic fields and paid retry remedies from shared error records, and retain charge disclosures in exports and judge failures. Keep sibling live output intact while cleaning replayed failures.
- **Fixed:** Review complete source files across product crates for diagnostic bypasses, retain numeric refusal facts and command-specific argument help, and use the shared human money formatter for failure amounts.

- **Fixed:** Preserve specific CLI failure causes, route diagnostic and session notices through labelled recovery, and recommend inspection before any new paid work. Mask nested errors, verbose diagnostics and shared exports; retain safe quota-reset facts and failure references without provider bodies.
- **Fixed:** Make startup, input, catalog fallback and saved-output recovery actionable; distinguish requests never sent, reconciled proof charges and calls awaiting final receipts. Guard new CLI output/error return sites for presentation review.

- **Fixed:** Keep provider bodies from changing the diagnosed cause, show account-check failures through the CLI recovery boundary, disclose uncertain startup-check charges, and reject whitespace inside a key before checking it.

- **Fixed:** Route CLI command and event failures through one private-data-safe presentation boundary, with recommended recovery choices, first-run commands and usage readback before retrying interrupted work.

- **Fixed:** Explain unsupported installer platforms without directing them into an unsupported setup script; distinguish access restrictions from rejected keys and stop promising a rate-limit reset.

- **Fixed:** Show the exact key-save destination and visibly refuse early input while the room is still opening.

- **Fixed:** Find spending help by searching for cost or budget, and see how to configure custom models.
- **Fixed:** Check a shared member and judge model once during setup instead of paying for duplicate checks.
- **Fixed:** Complete guided model setup on a first launch even when your key is already supplied by the environment.
- **Fixed:** Approve paid model checks against the same model list that setup actually scans.
- **Fixed:** Choose a usable settings destination or a session-only setup before any provider check.
- **Added:** Save a validated key for later only by completing setup or choosing the explicit save action when quota blocks setup.
- **Fixed:** See current model failures and dated proof in the picker instead of a stale cached success.
- **Fixed:** Use the ready-model action without ending up with an empty selection.

### Money and limits

- **Fixed:** Show exact micro-dollar amounts in spending refusals when the cost, remaining budget or limit is below one cent.

- **Fixed:** Preserve the admitted history snapshot when a reply is replaced, so messages arriving during a quota pause cannot alter its resumed input.
- **Fixed:** Recheck automatic quota limits at provider start, renew held dispatch clocks and publish real resumed starts while keeping paid review available for a held contest after its reset.

- **Fixed:** Stop automatic free-quota retries after three replacements or 25 hours, keeping the saved work resumable through explicit reopening or an approved paid quote.

- **Fixed:** Save and pause daily allowance refusals with missing or unusable reset data, stating a conservative one-hour fallback and the available choices.

- **Fixed:** Verify resumed Crosscheck watchdog deadlines on one forward timeline, including survival before expiry and terminal timeout after the final allowed attempt.

- **Fixed:** Keep ordinary quota replacements runnable in their admitted one-shot invocation without waking unrelated queued replies.

- **Fixed:** Exclude manually retried reply ancestors when reporting resumed question status and current work counts.

- **Fixed:** Keep executor model capabilities aligned after ordinary failover, quota pauses, and approved paid continuation.
- **Fixed:** Prevent manual retry from duplicating a saved replacement reply.
- **Fixed:** Keep Patch authors eligible after an account quota pause.

- **Fixed:** Report resumed questions from current assignments, with explicit quota-paused status and preserved attempt history.
- **Fixed:** Clear historical participation warnings after a resumed stage succeeds while retaining failures from distinct stages.

- **Fixed:** Keep unstarted Crosscheck work resumable through daily quota waits and reopening; start its execution deadline only when the resumed attempt runs.

- **Fixed:** Offer paid continuation quotes for saved Debate and Grill runs using their full native attempt bounds.
- **Fixed:** Carry held model prices through startup, ping and alias checks, reject unpriced aliases before sending, and retain validated free-quota resets in scheduler failure receipts.
- **Fixed:** Anchor direct quota-failure admission to its original acceptance receipt, preserving the pause and replacement after the shared reset-parser upgrade.

- **Fixed:** Apply catalog price ceilings to paid and free model-proof requests before sending them, retaining any stricter approved bound.

- **Fixed:** Preserve quota-paused sessions and paid quotes through contextual help and Esc, with the normal cancel-first and unsaved-draft guards. Wait, Quit and idle Ctrl+C preserve queued native work for resume; reviewing a quote does not count as paid approval.

- **Fixed:** Persist each funded attempt's price ceiling across repeated starts and catalogue refreshes, and convert decimal token rates exactly into provider wire units.
- **Fixed:** Count saved terminal costs once per attempt using reported charges and the ledger's micro-dollar rounding.
- **Fixed:** Constrain contest provider routing to the admission catalogue token prices; retain the price ceiling on retries and refuse unpriced replacement models.
- **Fixed:** Bind paid quota-continuation approval to a one-use quote for the exact saved contest, material, member mapping and amount; require fresh review after any change.
- **Fixed:** Pause saved contests when the account-wide daily free quota is exhausted, show the local reset time and a quoted paid-continuation choice, and use headless exit 7 instead of cycling through free members.

- **Fixed:** State capped follow-up cost once in three lines, preserving the Back default and spending guards.

- **Fixed:** Keep provider-reported charges for failed replies and model checks even when token counts are missing.
- **Fixed:** Stop a supposedly free model proof if a response reports an unexpected or invalid charge.
- **Fixed:** Run an explicitly free Census even when the paid spending cap is exhausted.
- **Fixed:** See the outcome and reported cost of headless planning and model proofs.
- **Added:** Review the paid guided chain before starting and see a likely price and maximum before each stage, including Patch.
- **Fixed:** Keep your selected paid models when accepting stage-by-stage review above the projected whole-chain limit.
- **Fixed:** Keep each stage within its approved remaining budget and output allowance, including reasoning and request fees.
- **Fixed:** Price Patch from its actual rendered prompt and include only runnable eligible replacement authors in its maximum.
- **Fixed:** Approve the exact quoted follow-up and receive a fresh review if its material or price changes.

### The guided chain

- **Fixed:** Mark guided defaults as recommended, keep compact Start controls intact, and describe Enter using the participant selection you entered.

- **Fixed:** Identify Census plan review, Readback readings, Debug test results and PRD review as waiting for you even before their review details arrive. Screen, F1 and Enter defaults agree; missing details default to cancellation.
- **Fixed:** Show committed reading choices and Debug outcome labels on human review cards, with the same recommended continuation and explanation as help.
- **Fixed:** Preserve guided participant text, caret, selection and attachments after preview cancellation, including numeric selections and the empty everyone default; acknowledge free model selection in the existing picker rows.

- **Fixed:** Try eligible untried Patch authors without cycling through authors that already failed on the retained material.
- **Fixed:** Wait for a complete committed replacement before declaring Patch failed.
- **Fixed:** Resume checked follow-up recovery with its admission and cancellation choices intact, clear completed PRD recovery prompts and keep current recovery ahead of older replacement notices.
- **Fixed:** Accept source-backed attack quotations with harmless formatting differences while rejecting invented evidence and changing retry input.
- **Fixed:** Keep completed PRD planning trees through judge repair and restart, with a disclosed local assembly if eligible merge judges are exhausted.
- **Fixed:** Continue exact reviewed recovery after a model change and stop offering retries for superseded refusals.

### Results and saved documents

- **Fixed:** Read human command results without protocol records unless you request JSON or diagnostics.
- **Fixed:** Keep exact export filenames, literal links, code fences and Survey prose in saved output.
- **Fixed:** See result totals drawn from accepted evidence and Nancy findings labelled by their recorded stage.
- **Fixed:** See missing Crosscheck remediation stated explicitly instead of a repeated risk presented as a proposed fix.

### Modes

- **Fixed:** Keep confirmed, addition and unresolved Census counts and missing-review phases in the opening; verify free Census at zero and exhausted paid caps.
- **Fixed:** Publish expired Crosscheck assignments as terminal work events, end legacy headless runs at native completion, and identify malformed priority keys in repair feedback.
- **Fixed:** Require four checked working participants when recovering Negotiate or Probe admission; select a fourth ready model when available and explain when none exists.

- **Fixed:** Retry failed Debug, Trace and Census runs from their committed task fields.
- **Fixed:** Complete, edit or cancel PRD human review without leaving acknowledgement stuck.

- **Fixed:** Keep supplied Forecast rules, deadlines and as-of dates fixed across restart and preserve Grill constraints during rebuilds.
- **Fixed:** Use structured separator input normally and get a roster-change choice when Probe or Negotiate needs another participant.
- **Fixed:** Retain Tune proposals and the winning prompt in human output without candidate internals, with clearer damaged-history recovery.
- **Fixed:** Treat cut-off negotiation output as incomplete instead of accepting it as a finished agreement.

### Sessions

- **Fixed:** Keep quit and stop controls visible alongside the compact start choices in resumed sessions.

- **Fixed:** Refuse copied session identities before changing data and reserve deletion safely before clearing conversation records.

- **Added:** Rename sessions and confirm deletion from the session picker or the sessions commands.
- **Fixed:** Keep saved files by default, external exports and recorded daily spending when deleting a session, and refuse deletion of an open session.
- **Fixed:** Prevent stale resumes from reopening deleted sessions and keep the ledger recoverable when cleanup is blocked.
- **Fixed:** Restore the resumed room's saved models and serialize concurrent session selection safely.

### The tool server

- **Fixed:** Close the tool server's room even when graceful cancellation cleanup times out.
- **Fixed:** Keep credentials out of helper process environments and validate the HTTP server's bearer token as visible ASCII.

### Install and platforms

- **Fixed:** Harden installer staging and recovery messages, support stock-machine Bash/PATH combinations, and diagnose demo prerequisites before starting work.

- **Added:** Generate shell completions and a manual page, and inspect build identity and clearer doctor checks.
- **Changed:** Use consistent output-file flags and command-specific suggestions for invalid choices.
- **Fixed:** Install on stock macOS without a separate xz command when tar already supports it, with clearer prerequisite and staging failures.
- **Fixed:** Run the installer without awk and keep your custom installation path in removal instructions.

### Reliability

- **Fixed:** Lead reader help with reading controls, distinguish session edit/confirmation footers, clarify model details and help search, use compatible overlay borders, and preserve sub-cent amounts. Correct Debate speaker advice and explain session spending scope and the absence of a packaged no-key demo.

- **Fixed:** Distinguish parameter-routing 404 responses from retired models; retry once without optional hints while preserving required schemas and explicit reasoning settings.

- **Fixed:** Keep key references unique to their actual context, including panel-close and transcript-quit actions.

- **Fixed:** Respect provider cooldowns and structured-output support, and hide credentials echoed in failed-response metadata.
- **Fixed:** Reject incomplete saved event groups and damaged saved rosters instead of resuming an inconsistent room.
- **Fixed:** Keep Shift+End selection working and handle empty Markdown viewports safely.
- **Changed:** Reuse transcript layouts and decode saved events in batches to reduce repeated work during resize and resume.
- **Fixed:** Reach case cards, reports, streaming replies, copying and contextual help through their advertised controls.
- **Fixed:** Keep prior results when a follow-up is cancelled and explain actual pause, stop and approval actions without losing overlay help.
- **Fixed:** Distinguish selected rows across built-in themes and name the completed mode correctly in navigation.

### Documentation

- Refresh recorded walkthroughs, installation guidance and generated command references; recordings retain their original version labels.
- Document a one-command installed-release verification procedure with explicit failure and evidence reporting.

### Development checks

- **Changed:** Partition CI across both runners per platform with exact inventory and disk-space checks.
- **Fixed:** Reject stale terminal-journey evidence after assertion helpers, mappings or source inputs change.
- **Fixed:** Compare help restoration against completed terminal frames, preserving all structural state checks.

</details>

## [0.9.0-beta.1] - 2026-12-03

- Complete the round-ten review pass: restore cancelled admission drafts, preserve prior Judge-only results, expose active-task help and participation caveats, and make tiny-screen quit choices and setup Expert state visible.
- Keep technical reader provenance behind an explicit details toggle; resolve frozen Forecast references, label the Debate judge by role, and retain original legacy Crosscheck labels as evidence.
- Show human replies, typed results and coalesced usage by default in headless output; reserve event/diagnostic objects and cursors for explicit JSON or verbose output.

- Avoid early-exit pipe races in installer and CI shell checks; audit the installer with ShellCheck on both platforms.

- Preserve complete saved prose, resolve comparison and task references from stored evidence, label PRD structure checks, and disclose incomplete excerpts and generic residuals without inventing missing content.

- Show current replacement members beside logical roles, keep live recovery ahead of old toasts, and explain budget, unusable-output and complete context reasons without hiding controls.

- Close refused PRD preflights durably and clear stale admission overlays on replay; bound Patch author retries by retained material and physical binding, preserving price class and first-prompt bounds.

- Replace the unavailable Flint free-judge default with Ernie, retain Super/Ultra/Nano fallbacks, and distinguish observed contest completion from full catalog proof.

- Render saved code and diffs without synthetic Markdown fence labels, retaining highlighting and exact code copying.

- Preserve literal links, paths, addresses and cited case numbers while formatting internal writer labels.

- Count each mode’s accepted output in saved and result-menu summaries, humanize coverage labels, use one-based case labels, and keep Tune diffs in valid fenced code blocks.
- Keep help above discard and other modal choices; preserve their state while help owns input. Give live participant picks, Census plan pauses and human review steps explicit Enter defaults ahead of old saved-material details, accept guided fenced attack material, and shorten prose summaries at word boundaries.

- Guard all 19 result writers with healthy and failed-member offline runs, keep saved Run details short, and round displayed scores with explicit units.

- Make saved results title-first, name Probe possibilities and checks, replace opaque references with readable labels, move provenance to plain Markdown Run details, disclose failed replies, and convert wide tables to lists.
- Clamp saved-document scrolling to the final page with position and end cues; add Home/End and g/G navigation, readable HTML sections, aligned responsive tables, hanging lists and a bounded prose measure.
- Give Dark and Light explicit foreground/background pairs, audit semantic contrast across all 19 themes and retain textual selection under NO_COLOR.
- Explain plain-mode limitations before setup with copyable 80-column headless examples and an offline `squad modes` command.

- Reject malformed saved numeric limits, Tune setup bounds, unavailable forecast bindings and overflowing call-release counts; preserve Unicode boundaries in session identifiers.

- Explain Tune failures without internal reason codes; preserve Trace audit fields, Readback recap-first transcripts, and title-first saved documents.
- Use readable explanation/check labels in Probe and preserve selected meanings in the offline Readback fixture.
- Clarify Debug, Trace, Probe, Crosscheck, Readback and Tune input/help; render report reasons as readable text and keep Readback titles before open-item recaps.

### Documentation

- Add the six-minute walkthrough, offline preparation/preflight scripts, persistent resume launchers and retained two-size capture evidence; use the reader’s explicit Run details control.

- Record round-eight UX findings and offline capture evidence, including remaining review limits.
- Record the Rank, Survey, Census, Blow it up, Negative Nancy, and Grill offline journey matrix at two terminal sizes, with per-member failures, cancellation, clean resume, and shared UI handoffs.
- Verify v0.8.0 Linux Homebrew, archive and installer paths in clean containers; fix manual destination/PATH setup and document observed prerequisite errors.

- Lead the README with eight reviewed v0.8.0 offline-fixture recordings, retaining their exact captions and round-seven evidence.

### Fixed

- Include the known session in automatically saved guided Run details.

- Preserve native PRD goals, starting points and inline settings across refusal, checked retry and Edit; keep advertised free-roster recovery free through judge selection.
- Preserve literal code, decimal values, inline identifiers and technical JSON in saved reports; bound public Probe labels and retain Markdown cell styles on narrow readers.

- Route PRD rematches, resumed retries and model or budget repairs through the same checked summary and staged planner; retain canonical PRD material and choices across restarts.
- Compare actual bounded PRD costs, offer free members with a free judge, and advance repeated refusals to another disclosed fallback instead of looping through model recovery.
- Keep an excerpt of every requested Forge entry when recovering with summaries.

- Repair refused small-context rosters with larger proven models, prefer the same price class, disclose a free fallback, preserve guided material across model selection, preselect confirmation on the repaired admission quote, and leave an editable brief when saved sources or replacement rosters are unavailable.

- Treat printable setup-key characters as text, select useful empty-picker actions, route healthy work to stage help, and context-size saved follow-ups across stages.

- Omit private Nancy cache locators from public MCP reports, bound refusal recovery payloads, and drain scoped contest cleanup before shutdown, including error exits.

- Reject damaged replay positions and commit groups, overflowing ledger balances and mode counts, invalid saved mode artifacts, non-Unicode MCP report paths and out-of-range deadlines; validate dispatch without blocking watchdog recovery and retain room state after a poisoned worker lock.
- Lead analytical results with Read and their own mode trail, preserve recovery instructions, show Census plan pauses explicitly, and keep empty Enter waiting during provider work.
- Derive plain room titles from fenced material and use readable Rank explanations in terminal cards.
- Preserve carriage-return paste sections and block credential-like help input with invisible separators.
- Require nonzero panic receipts in the review kit, close resources after constructor failures, and unify setup telemetry without copying private text.
- Admit small-context PRD follow-ups with an explicitly selected, context-sized extractive summary of the question, plan and findings, and bounded staged document generation. Check larger-context room replacements, select a forward recovery action, and explain unavailable alternatives.
- Keep peer ballots attached to their assigned voter during model recovery, while allowing the separate quorum judge to fail over.
- Automatically replace paid Nancy rewrite authors after invalid output while retaining completed critiques, and describe exhausted rewrites without claiming other members are still working.
- Restore a resumed room's own roster and paid scan class, preserving working saved model selections during recovery and keeping fresh setup's confirmed roster separate from provisional scans.
- Carry a guided shorter-tournament recovery choice through confirmation so Enter does not cancel it.
- Exercise the Enter-only chaos chain with a priced, small-context roster through a saved complete PRD and reader exit.
- Fold result and failure actions behind More actions, preview guided choices, disclose paid continuation on the selected row, and keep retry notices clear of replacement progress.
- Validate MCP input/output contracts with official clients; retain structured refusals for strict SDKs, return concise summaries and public report locators, hide internal evidence IDs, opt into tasks per call, and stop direct contests on cancellation or transport loss before closing their room. Add an offline Rust matrix and opt-in Python/TypeScript/Inspector scripts with sourced client configuration examples.

- Keep plain/quiet JSON behavior consistent, retain typed partial results in exit codes, and report plan destination errors as storage failures with the completed PRD retained.

- Explain the standalone separator line in guided Negotiate input.

- Preserve readable Census status sentences, keep estimator details behind expansion, and replace unsupported Nancy exit commands with idle Ctrl+C guidance.

- Show option and criterion names in Decide reports and render Negotiate report sections as prose while retaining audit evidence. Preserve retained Decide report headings and fallback labels. Close stopped negotiation tables as unfinished with matching outcome counts.
- Add state-aware offline journeys and readable fixture prose for the seven Modes A review modes.
- Describe Survey rosters separately from accepted participation, keep degraded status in saved summaries, and avoid doubled punctuation in consensus quotes.

- Keep Rank comparison identifiers and failure codes out of its compact report, use human finding numbers in Nancy revision dispositions, explain Blow it up export status, and keep Census estimator internals behind details with plain labels for recognized missing work while preserving other report text for literal search.
- Save Grill’s final plan as a document when its empty evidence heading is omitted by the document parser, including runs where every questioner passes.
- Enforce terminal colour/ASCII and reduced-motion preferences, add a linear renderer and plain startup guard, and expose fixture-tested headless planning, file/stdin input, versioned JSON and cancellation/exit contracts.

- Preserve graphemes and visible ellipses in footer/path clipping, match Ratatui cell widths for contextual ligatures, bound narrow Markdown/editor rows, and sanitize direct styled wrapping and residual cells; add hostile-content and streaming-resize regression coverage.
- Keep private key pastes out of setup help and reject credential-like help searches.
- Prefer fresh fail-over models and disclose recently failed last resorts; report damaged Tune state without a panic.
- Dismiss recovery with one Escape, provide safe empty-control fallbacks, and keep read-only price previews from sending Stop.
- Bound finding deduplication on oversized prose and disclose rematches that switch to the current room roster.
- Report the displayed help topic in the review channel and verify live help routes and return state through PTYs, including setup. Keep help available just below the terminal minimum and preserve overlay-specific introductions.
- Redraw theme previews without competing with the input reader for cursor replies.
- Preserve curated catalog entries and notes during automated additions; report vanished IDs separately, guard mass disappearance, and retain proposal branches with a compare link when Actions cannot create a PR.

- Replace failed single-member steps across modes, including Nancy rewrites, and recover PRD trees before giving up on the first attempt.
- Retry the durably admitted material with the current room roster. Check recovery alternatives against member, context and budget rules before selecting a default.
- Preserve dimming for eliminated debugging rows when rendering saved reports.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- Seed dated v0.8.0 model proofs from live provider checks; ship three proven free entrants and a separate proven judge, and keep free picker defaults and fallbacks within the proven set.

- Ctrl+C cancels active work in place, retaining partial output and the recovery menu; idle quit confirms unsaved drafts only.
- Esc backs out one step and never exits setup. The first setup screen offers explicit Quit setup choices with Continue setup selected.
- q quits root menus, returns from submenus and readers, and stays literal in text fields. Guided menus retain their selected row when returning from a mode.
- Guided-menu ? and F1 open help without abandoning navigation. Palette ? filters and F1 opens help; Tab expands compact action lists. Only the input owner shows composer focus.
- Setup and guided navigation share the binding registry; keyboard journey and PTY checks enforce cancellation, focus return and terminal restoration.

- Add specific draft-discard help and preserve its safe default and any underlying help reader.

- Keep completed-result help focused on the current repair after model failover, without reviving earlier provider errors.

- Open every guided mode input on its own syntax and prerequisites. Keep theme previews through help, separate status details from settings, and lead failed-result help with the actual repair.

- Explain live result options, follow-up approval costs and failed model-readiness checks. Keep all setup controls visible without reducing the model list, and keep help from choosing pending work or changing a browsed topic when checks finish.

- Keep help open when key validation, catalog loading or model checks finish. Show the exact selected claim, eligible participants and startup recovery choices.
- Check the code-derived help inventory against reviewed contracts, attach cause-specific setup/MCP repairs, and give every unscoped refusal a visible safe default and exit.

- Keep guided and result-menu selections across F1, and open setup help without changing the key, highlighted model or checked roster. Show the current refusal choices and preselected action in help.
- Explain finding dispositions, verification, member presence, reply completion and failed review states from exhaustive protocol inventories. Retain dynamic terminal causes with repair and exit instructions.

- Open guided help on the current step; add phase-specific guidance for all nineteen modes and repairs for every protocol refusal. Explain mode choices and historical costs without inventing unmeasured totals.
- Put the context answer first in the help index, search repairs and cost notes, restore prior reader position with Backspace, and show related topics. Correct cancellation defaults and offline doctor guidance.
- Exercise help starters through the offline provider fixture, check phase/refusal inventories and prices, audit end-menu defaults and exits, and record ten 80×24 help frames plus widget-owner follow-ups.

- Print a finding title once when its description repeats it, consistently in saved risks and transcript findings while retaining attribution and resolution.
- Fold the roster on narrow terminals, preserve useful reading width during theme previews, and remove repeated transcript rails and menu footers.
- Wrap recovery copy and selected menu explanations, mark shortened cells with an ellipsis, and present recovery choices before result-dependent actions.
- Use readable secondary text, consistent selection bars and visible setup defaults.

## [0.8.0] - 2026-12-02

Squad started as a room where models debate. In 0.8.0 it helps you finish a plan: make a complete plan, pick a winner, find every reason it will fail, fix those, and save the PRD. A start menu asks what you are here for. It has three choices: Build a plan, Break something, and Just chat. After every contest, a **Now what?** menu suggests the next step (Tournament, then Blow it up, Patch the holes, Negative Nancy, and Write the PRD), and you can write the PRD at any point. Back to the room and Ctrl+C exit stay visible. Expert mode (Ctrl+G) turns the guidance off, puts each decision on one line, and keeps every existing command working. Negative Nancy (also `$why_it_fails`) has every model list all the reasons the plan will fail, then the plan is revised and attacked again. Squad ships 19 colour themes, chosen with `/theme`. Five direct MCP review tools expose the same contests. Among those tools, only Negative Nancy and Grill accept a rounds setting, both defaulting to three.

### Upgrade note

- The first start of v0.8.0 upgrades the database schema from version 23 to 26 in one step, with no downgrade path. A v0.7.0 build cannot open an upgraded database. Copy your data directory before upgrading.

### Added and changed

- Keep live status lines clear of overlays, refresh rejected-key guidance on edits, and carry attack authors through patched-plan risks while omitting unknown attribution.

- Render saved readers and expanded review reports with the shared Markdown layout, preserving cached wrapping and live theme styles.

- Replace exhausted single-member format failures automatically; identify cut-off patches and request a shorter complete answer. Retry names the next member.
- Price Nancy attacks per member and omit repeated evidence from attack prompts; offer a computed cheaper roster within the remaining daily limit. Defer catalog-only menu prices until material is quoted.
- Recover PRD completion criteria without consensus, disclose criteria not agreed by the squad, and save finished documents with `-prd.md` while keeping partial filenames separate.
- Advance the guided chain with Enter through saved PRD, reading and return; keep rejected critiques in details, name unchallenged vectors, and scope failure notices to their step with readable PRD retry guidance.

- Hide internal cache roots in result locators, avoid repeated PRD overviews, distinguish free scan consent from paid estimates, and reflow live theme previews with concise result summaries and one scoped completion hint row. Name MCP attack, revision and ruling stages without inflating the requested round count.

- Show committed tournament judging results, scope footer actors and clocks to current work, restore settled Patch recovery menus on resume, and keep retry hints executable. Retire waiting rows when debates, replays and votes end.
- Preserve failed judge calls as billable history while allowing an explicit replacement to take the unique judging slot; current and completed judge slots remain unique.

- Quote saved follow-ups with the admission planner's likely and maximum costs; price Blow it up members individually, offer a computed affordable roster, and allow an explicit limit increase for today.
- Fail over single-member chain steps to session-ranked room models after provider failures, retain failure events, skip recent failures, and keep paid replacements within the original quote and daily limit.
- Keep model recovery scans in the picker when a configured model disappeared, including rooms started without ping or catalog updates; canceling setup after a stale binding keeps room recovery open, while startup errors retain a non-zero exit status.

- Ask once for a shorter complete tournament plan when an answer exceeds the encoded-byte allowance; record exhausted oversized answers as rejected entries instead of completed placeholder plans.

- Keep result-menu rows to keys, labels and prices, with wrapped selected details; keep picker Help and Quit on one footer row. Theme previews, restore and keep clear the terminal diff buffer and recolour retained report rows in one draw.

- Use human room titles, collapse saved follow-up material into readable evidence cards, and fit expert action strips on one row from 80 columns with `?` for the full list.

- Open saved results with their title; keep PRD input ledgers out of the deliverable, summarize addressed and open risks near the end, and collapse provenance. Keep the populated room visible during theme preview, shorten result paths, and transfer setup directly into the room without a shell flash.

- Carry typed patch validation metadata and server-issued finding IDs; reject quoted or ambiguous embedded JSON answers.
- Disclose participant fallback judges, exclude their own findings from the ruling, preserve those as “Unruled, kept”, and price fallback reasoning at judge effort.
- Share attempt limits between leases, executor retries and watchdog settlement, preserving admitted tournament and census retries.
- Confine MCP file reviews to safe project roots, refuse credential and binary files, redact the provider key before prompting, and require fresh spending approval for suggested follow-ups. Label failed and partial reviews with their terminal reason. Isolate HTTP tasks by session and bound retained task results by count and age.
- Check strict contest ballots after startup ping; cache ready, shaky and not-ready results for seven days and include paid checks in approved scan estimates.
- Add versioned catalog proof metadata and `squad catalog prove --free|--cheap|<model ids>`, with paid budget guards and a JSON merge patch for review.
- Prefer ready or proven models in setup, explain shaky models, fold not-ready models behind expert mode, and confirm risky contest rosters with swapping preselected. Show readiness in models and doctor.

- Reduce transcript frame allocations by painting cached Markdown with borrowed spans, preparing headers once and sanitizing only clean streaming suffixes; preserve existing cells, wrapping and themes.
- Keep quiet rooms free of redraws and terminal writes; batch input and resize events, wake visible timers at their own cadence, and buffer terminal output once per frame.

- Recommend cause-specific recovery for missing judges, rejected keys and context refusals; mark unchanged Retry unavailable with its reason. Offer Save recovery only after a save fails, align letter keys above nine rows, and reserve accounting-only wait instructions for idle providers.
- Repair unusable or malformed attack, rebuttal, ruling and patch answers once with explicit examples, then disclose forfeits and answer counts. Retry failed rulings with a fallback judge, retain unruled findings for Patch, and end attack steps with no work left in flight. Resume clocks exclude time spent offline.
- Settle expired provider failures and abandoned work across contest steps; a watchdog releases stalled barriers instead of leaving the room waiting forever.

- Show remaining findings and saved reports above every result menu, with a local report reader and the same actions in guided and expert forms. Follow the suggested plan trail, keep guidance preselected at the expert offer, and name the room/exit controls consistently.
- Stop showing provider working clocks for completed contests, even while the final presence update is pending.
- Consolidate voting counts with the current vote clock; make F7 status details scrollable. Explain provider authentication, timeout and connection failures in result summaries. Raise dark and mono quiet-text contrast without terminal DIM.

- Label provider clocks per attempt, reset them on attempt changes and exclude terminal execution from activity while billing settles. Compact room notices into one exceptional row with F7 details. Paid admission defaults to Cancel (Enter/Esc); literal Y approves. Preserve separate recovery paragraphs.

- Keep next steps ready after standalone Forge, Forecast, Decide, Rank, Readback and Negotiate runs: write the PRD from the saved result, or run the original task again with its inputs and models.
- Keep all next-step options visible for large plans. Follow-ups load the champion’s final plan from storage; Forge loads all final entries. Confirmations name the source and word count. Unavailable actions explain why and offer model selection, a labelled summary or back.
- Keep guided choices and the original material after an admission refusal. Cancel returns to the door; Edit returns to the material step, including after choosing different models.
- Keep theme-picker help and exit discoverable: F1 restores the previous palette and opens command help; show Ctrl+C exit alongside preview, keep and restore.

- Add familiar editor colour themes with credited upstream palettes: Dracula, Gruvbox dark/light, Nord, Catppuccin Mocha/Latte, Solarized dark/light, Tokyo Night, One Dark, Monokai, Rosé Pine, Everforest dark, Kanagawa and GitHub dark/light.
- Add `/theme` and a command-palette picker with live preview, Enter to save and Esc to restore. `--theme`, `SQUAD_THEME` and the saved setting choose a palette; terminal background detection remains automatic on first run.
- Add `squad theme list` and `squad theme new <name> --from <built-in>` plus semantic TOML theme files, inheritance and recoverable file/line diagnostics. Keep the original dark/light/mono rendering and map new themes safely to true colour, 256 or 16 colours.
- Show a suggested path and aligned icon column in grouped result menus, using semantic heading, trail and icon colours.
- Audit every editor theme's role pairs and member colours for contrast, and add `scripts/onramp-evidence.py --themes` with an 80×24 screenshot grid.
- MCP requires explicit catalog model IDs: unresolved `~` selectors are refused before unquoted generation probes, with the exact settings and configuration/retry steps.

- Expose Negative Nancy, Blow It Up, peer-voted tournaments, Grill and Forge as direct MCP review tools with bounded paid authorization, free-only defaults, confined file inputs, structured results and chainable saved reports.
- Emit contest progress and honor request/task cancellation through core reservation cleanup; support the tasks extension available in the pinned rmcp 3.11.0.
- Add `--mcp-http` with generated private bearer credentials and explicit non-loopback opt-in, retaining stdio and Streamable HTTP.
- Write the PRD from any result, or keep improving the plan. Group next steps into Keep going and Finish; recommend Patch after findings and Nancy after a patch. Saved PRDs preselect their reader, with attacks, revision and return-to-room actions also available.
- Resume PRD drafting without starting it again, and revise a PRD that was started on its own.
- Remember each plan’s saved files, current version and finding dispositions across quit/resume. PRDs use the latest plan, fixed and surviving reasons, accepted risks and original question in fresh context; the confirmation names the inputs and price. New plans start separate chains.
- Detect macOS terminal loss during startup as well as room use; support Darwin terminal-loss fixtures without TIOCNOTTY, use native wizard config paths, and preserve the user's saved-plan directory spelling.
- Fix BSD shell portability in the offline launcher and soak script; release provider fixture reactors at fixture teardown and warn about small open-file limits with a shell fix.
- Document the macOS gate runner and its bounded reusable build cache.

- Keep long rooms lighter by retaining at most 512 Markdown layouts and combining adjacent text with the same style. Older messages rebuild when visited; history, search and source anchors remain available.
- Use at most four asynchronous worker threads by default on many-core machines, reducing spare allocator memory while keeping all members concurrent. `TOKIO_WORKER_THREADS` remains an explicit override.
- Add offline memory-growth and terminal-timing checks, with pauses recorded when builds or low available RAM interrupt measurement.

- Show a preselected “Now what?” menu when any contest completes, fails, stops or is cancelled. Save results automatically, reuse prior saves, and offer applicable follow-ups with material-specific price previews and normal budget admission.
- Chain attacks, champion revisions, Forge, PRD, rematches and champion chat using isolated contexts and suffixed result files. Negative Nancy is available in the Break door and after saved results.
- Use the same numbered choices, letter keys, back controls and compact expert lines throughout guidance. Existing commands, help and the palette remain available.

- Guided start menu: Build a plan, Break something, or Just chat, followed by mode descriptions, material input and participant selection through the existing admission path. Every step has a back control and a route to normal commands.
- Persisted expert mode with Ctrl+G, a command-palette entry, `--expert` / `--guided` overrides, a compact startup line and a one-time offer after three completed contests.
- Group `$` suggestions by purpose. Leaving a result returns to the start menu in guided mode or the prompt in expert mode; Ctrl+C exits.
- Add `$why_it_fails` as a plain alias for `$negative_nancy`, and explain the mode
  beside its nickname in listings. Result headings use plain words.
- Add Negative Nancy: the room lists only reasons a plan will fail, rewrites it once,
  then attacks it again. Choose one to five rounds per half (three by default).
- Keep repeated reasons together with who raised them and when. Show which reasons
  the rewrite addressed, which survived, and which appeared afterward. Save the
  complete rewritten plan and report beside a saved input, or in the session results.
- Show the cost estimate and reservation, retain off-task replies after one reminder,
  explain missing replies, and resume unfinished reviews after quitting.
- Patch Nancy’s revised plan against its surviving findings. Keep existing rooms and queued follow-ups when upgrading either v0.8 development database.

### Fixed

- Preserve eliminated differential row colours through formatted Markdown, including wrapped text, inline code and table cells.
- Name exhausted rate-limit failures as HTTP 429 in live and restored result menus, with retry-after guidance.
- Print a copyable setup command for the actual built binary, including custom Cargo target directories and paths containing spaces.
- CI: the `rust` job now installs cargo-nextest 0.9.152 itself (prebuilt binary, `cargo install` fallback, skipped when already present), so a brand-new self-hosted runner or a hosted runner no longer fails with "no such command: nextest".

## [0.7.0] - 2026-12-01

Squad now starts you on a free path. With no key it walks you through getting one, checks every model before the room opens, and picks free models that actually answer. It also gains a live catalog of free models, a peer-voted tournament, an in-room session picker, ordinary questions over MCP, and a fix for the vanished-terminal problem that was the known issue in 0.6.0.

### Upgrade notes

Read these if you are coming from 0.6.0.

- **A new schema, and no way back.** The first start of 0.7.0 upgrades an existing 0.6.0 database (schema version 20) in one step to version 23, keeping all of its sessions, replies and spend records. A 0.6.0 build cannot open an upgraded database, so copy your data directory first if you may go back. A database written by a development build at version 21 is refused with a message that says how to back it up and start a new directory.
- **Model checks run before the room opens.** Squad sends one tiny request (a few tokens; more for reasoning models) to every member and the judge and shows each result with its latency. Free models cost nothing; paid ones are charged against your daily cap like any other call. Passing checks are remembered for 15 minutes, so a quick restart does not repeat them. To skip them for one run use `squad --no-ping`; to turn them off set `SQUAD_PING=off`; to force fresh checks use `squad --ping` or `SQUAD_PING=force`. `SQUAD_PING_CACHE_TTL_SECONDS` (default 900) and `SQUAD_PING_TIMEOUT_SECONDS` (default 15, 1 to 60) tune them. `squad doctor` stays offline and never sends model requests: use `/ping` in a room for an explicit check.
- **A first-run wizard.** If no key is found, or the one found is malformed, `squad` opens a guided setup instead of printing an error. It takes a masked paste of your key, validates it, can open the OpenRouter key page (and prints a link to copy when it cannot), and then shows a model checklist. Free-tier keys start with working free models selected. Scanning paid models happens only when you ask for it. `squad setup` and `/models` bring the wizard and the picker back later. Setup saves the key and your choices together, privately and atomically, and leaves your other settings alone; quitting leaves your files untouched.
- **A new network request at startup: the public free-model catalog.** Squad fetches OpenRouter's public model list (no key, no account data, no user data) to learn which free models exist, with a three-second limit and a one-day cache, then falls back to the last good copy and a copy built into the program. Turn it off with `SQUAD_CATALOG=off` in your environment or `.env`, or per run with `--no-catalog-update`; either one makes zero catalog requests. `squad catalog` lists the free models it knows about and `squad catalog --refresh` updates the cache by hand. Neither changes your roster or your budget.
- **Cost confirmation compares the forecast, not the worst case.** Squad now compares the calibrated expected cost of a request, including MCP requests, with your confirmation threshold. Your approval is permission to start at that forecast, not a promise that the full worst case fits. A tournament can therefore start when its worst case is above what is left of the daily cap and stop at the cap before it finishes. Every provider call must still fit the daily cap, and unknown charges keep their reservations.
- **Headless runs keep going with the members that work.** `squad send` and MCP now start with the available members when another member's check fails, and say which failed and why. A rate-limited check is reported but does not remove the model. Asking for a member that is unavailable, or for more entrants than are available, still fails.
- **Free means free.** A model is labelled FREE only when every advertised price is zero, including any fee per request. A paid-looking model that is free in the catalog keeps its free hint, and models whose price could not be resolved say so instead of showing a misleading credits warning.
- **If you came from 0.5.x, the 0.6.0 notes still apply:** the room has a seventh default member, `@perplexity`, and the note under 0.6.0 explains how to keep six.

### Fixed in this release from 0.6.0

- Restore the terminal before cleaning up interrupted startup storage, so a busy disk cannot leave the screen or keyboard stuck when the process exits.
- Fix terminal-loss detection on macOS and make the offline launcher work with macOS's standard tools. Setup tests also work on runners without Ruby.
- Make the startup recovery screen test use an explicit provider timeout response instead of racing healthy model checks against a one-second timer.
- Keep self-hosted CI storage bounded by removing build artifacts after each native build job.
- Provider request rejections (400, 404, 413 and 422) stop unchanged retries. Tournament failures show the provider's reason, keep its raw explanation with the attempt and in F7 details and saved reports, and use lower published provider limits. A size rejection can use one existing retry with shorter critiques when that reduces the input; the question and own plans stay intact.
- Tournament context refusals name every affected model and step, show the required allowance and excess, and offer checked smaller-roster or shorter-plan choices before a fresh cost confirmation. Model selection and cancellation are explicit. CLI and MCP errors include the same choices.
- New tournaments freeze available room history at submission and exclude previous tournaments from their new input bounds. Single-judge bounds cover every permitted replay, and repair bounds include the frozen repair template. Budget refusals distinguish money spent, money held by other work, and money still available.
- Tournament bounds account for the entries each voter actually reads, only the latest feedback, actual model reasoning support, and reply reminders without a rejected-answer resend. Accepted plans and critiques have enforced size allowances so escaping and anonymization cannot outrun their reservations. Oversized plans are visibly labelled and remain fully charged. Pre-start budget, member-count, missing-model, missing-price and rate-limit errors have recovery choices; generic notices explain how to keep and edit the draft.
- Contest waiting now shows elapsed time and the current allowance in words, with actual inactivity warnings and complete limits in F1/F7. Entrant failures explain the cause and continuation; raw provider details stay in F7 and saved reports. Exhausted tournament entrants are published immediately while other entries are still running, instead of waiting for the whole round.

- Reasoning and provider keep-alives now keep answer streams alive. Contest calls can think until their own deadline, and ordinary reasoning models get longer to begin answering. Silent connections still time out. Retry notices and forfeits name the limit that fired, the waiting footer shows the active call's enforced limits, and recovery hints let a running contest continue.
- Failed model checks name the affected members and let you retry, choose replacements in setup, continue with working members, or view the credits link. Setup explains one-model limits and paid-only choices, keeps one payment summary, and aligns status columns. Catalog notices use plain sentences, and debate verdicts name the judge instead of showing a model ID.

- Tournament reminders now run after a completed non-answer with their own deadline and budget check. Both calls count toward spend; a refused or failed reminder keeps the original answer labelled “Did not answer”. Saved answers and champion cards preserve the accepted text and label, trailing newlines leave no stray quote, and rival feedback is clearly fenced as data. Tournament answer budgets now scale from five to ten minutes with output allowance. Actual rate-limit waits add up to three minutes per attempt while leases continue to renew, and timeout forfeits explain the reason in plain words.
- Paid replies, debates and tournaments no longer refuse ordinary text models because the catalog lists an optional search price. Requests explicitly disable web search; native search models without a known fee bound name the model and suggest removing it with /models. Reservations include reasoning prices and long-prompt price tiers, and provider receipts still count all actual charges against the daily cap.
- Model checks stop waiting when their own timeout cannot fit the provider's cooldown, report a busy model, and keep room waiting notices for replies. Replies fail promptly when the provider's wait cannot fit their deadline. Rate-limit retries wait at least one second, and the room keeps errors and other hints visible beside a compact waiting countdown.
- Setup stays cancellable while fetching scan prices and offers a choice after three seconds if prices are unavailable. Estimates cover the models being scanned and identify missing prices. The picker refuses a thirteenth tick with an explanation.
- Startup waits for resolved prices before showing FREE or PAID. Catalog updates name only the sources fetched and explain rejected notes. Free rooms still show genuinely unknown charges.

- Startup reports the OpenRouter model list separately from Squad's notes on GitHub, uses plain saved or included fallback wording, and remembers a failed notes download for six hours.
- Rooms containing only free models say “Free models: no charge”. Unresolved charges remain visible even in a free room. The FREE member list leaves out the separate judge.
- Rate-limited replies and debate judges now wait and retry up to three times, respect the provider’s wait time (up to a minute), and share a cooldown for the same model. The room shows a countdown while waiting; cancellation still works immediately.
- Setup warnings and key hints fit an 80-column terminal. Model scans keep names and price badges in the same columns as the picker, and model notes use plain words.
- Paid checks show a price estimate and your daily budget. Paid answers start unticked, and setup prefers a free debate judge and names the judge's price tier.
- Two-model rooms explain which modes work before saving. A refused debate offers a model picker, editing or cancellation, keeps the draft, and explains why another judge is needed.
- Tournament entries that promise to answer later get one reminder when they shrink sharply from the previous answer. Tournament tasks allow up to 8,192 answer tokens, follow the requested depth, show their actual word bound, and label answers cut off by the output limit. Peer ballots end with a clear JSON example, keep full entries, and name missing voters in the result.

- Tournament survivors receive the question and their feedback again every round. Bare acknowledgements get one reminder and are labelled if they still do not answer. The winner’s final answer appears in the room summary and saved report.

- A failed paid model check may count a fraction of a cent against the day's budget. If the provider may have received the request but supplies no receipt, Squad counts the reserved estimate. Connection failures before sending cost zero. Interrupted scans recover old unfinished holds on the next start instead of leaving money reserved for the day.
- Empty startup sessions can be removed during a forced exit while their owner is still alive. Error shutdowns also keep an emergency deadline after the terminal has been restored.
- Models with unconfirmed prices start unticked, even when model checks are disabled and the catalog hints that they are free. Retry the scan to confirm their price.
- Setup uses a working unticked model to judge debates when one is available, without adding it to the room. If no model outside the debate can judge, Squad explains that you need a third model and points to /models.
- **The picker names the judge when it is not in your room.** With a small selection, setup picks a working model you did not tick as the judge and says so above the key hints: "ernie will judge debates; it is not in the room". If you tick the only models that answered, nobody is left to judge, and the debate card now says "A debate needs a judge that is not debating. Add a third model with /models." instead of a bare "MODEL UNAVAILABLE" and the advice to run it again, which could not help.
- **A picker that cannot tick anything no longer offers Save.** If every model that answered has an unconfirmed price (for example when model checks are off), setup shows "No models to choose" with retry, back and quit, the same as when no model answers.

- **The vanished-terminal problem (the 0.6.0 known issue) is fixed.** When a terminal closes, hangs up, or a terminating signal arrives, Squad now exits promptly, even in the middle of a stalled shutdown, restores the terminal, keeps unfinished replies recoverable and no longer burns a CPU core. Only a truly disconnected terminal takes that exit path: an ordinary error in the room now shows its message instead of quietly exiting as if the terminal had gone. A slow ordinary quit or model-picker switch still succeeds after its shutdown deadline, and a stalled quit restores the terminal, prints a resume hint and exits successfully.

### Added

- **Guided setup and model checks** as described above, with plain-language failures, per-model latency and recorded answers. After a failed check you can retry, explicitly continue without the failed members, or quit; a working judge and at least one member are always required.
- **Free models.** A ready-to-copy `.env.example.free` (seven free members and a free judge, request-limit guidance and a zero-dollar paid budget), a start-up notice about free models, a persistent FREE mark on members and the judge, and free flags in `squad doctor` and MCP roster output. Free rosters can finish judged debates with every member: when the usual judge is also debating, another configured member judges instead.
- **A live catalog of free models** (`squad catalog`, `squad catalog --refresh`, `SQUAD_CATALOG`, `--no-catalog-update`), merged with notes, display order, judge suggestions and hides kept in the repository. New free tool-capable models appear without a release; vanished and paid models are excluded. The catalog can never set prices, rebind model IDs or change rosters or budgets, and hostile input (unknown fields, future schemas, terminal escapes, oversized files) is rejected. The picker and the startup screen show whether the catalog is loading, disabled, updated, unchanged or on a fallback copy and why. `docs/model-catalog.md` describes it and the daily maintenance workflow that proposes new entries by pull request.
- **Peer-voted tournaments.** `@peers` (and MCP `jury: "peers"`) lets the entrants themselves vote with blind ballots instead of a separate judge. Votes are durable, feedback to revising entrants is anonymised and redacted like the answers voters saw, a quorum fallback applies when voters drop out, and exports show every vote. On screen, each round shows one compact line of voting progress instead of a stack of judge cards: how many ballots have arrived out of all the original entrants, and which anonymous voter is still awaited (eliminated entrants still vote). Results group each entry with its score and its peers' critiques, say once per round who took part, state how each elimination was decided, and end in a plain verdict that names the winner, the runner-up and both scores and identifies participants judging. A recording is at `docs/media/tournament-peers.gif`, with full-size versions in `docs/media/full/`.
- **`squad_ask` over MCP** asks one question of selected members or everyone, with no tournament and no judge. It returns every reply and failure, shares the confirmation, status, result, cancel and list tools, remembers pending approvals and retries across restarts, and cancels only that question's work. Normal billing and the daily cap apply before any provider call.
- **An in-room session picker** (`/sessions`, or Ctrl+P then Sessions) with IDs, opening times, message counts and previews, paging and help. Each room keeps its own draft while Squad is open, active work must finish or be stopped first, and a failed switch keeps your current room alive.
- **Provider-wait feedback:** elapsed queue and work time, first-token and idle limits, bounded retries of replies and contests, and the visible `/stop`.
- **A Homebrew tap updater** that, after a stable release, opens a pull request on the tap from the published assets and checksums (with a dry run and retries; prereleases never replace the stable formula). `docs/homebrew.md` explains it.
- **Evidence and test tooling:** `scripts/onramp-evidence.py` drives the real first-run screens at 80 by 24 and 140 by 42 in every theme and records panes, images and storage under `docs/reports/onramp-evidence/`; the offline fixture gained scenarios for failed, busy, slow, rate-limited and free pings, free and paid setup keys, a stream barrier and a peer-vote showcase; and regression tests submit all 18 help examples to the seven-member room.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- **Model checks and billing.** Startup and model-check reservations now carry their attempt identity. A call that fails without a generation ID, or a scan you cancel, releases its hold immediately; an unknown receipt that has a generation ID keeps its budget protection and settles once when the receipt arrives. A zero-dollar paid cap no longer blocks a debate whose complete reservation costs zero, while plans that need paid credit are still refused. Free fixture replies and judge results report zero cost.
- **Tournament cost previews** forecast a normal first pass across the real roster instead of charging every slot at the most expensive member's limit, calibrated from recent successful calls for the same model; the all-retry upper bound is a separate `worstCaseUsd`. Admission reserves the forecast plus one full bounded attempt and grows the reservation only after checking the daily cap. Daily-budget refusals over MCP now say the expected cost, the reservation, the limit and what to do next.
- **Default selections** tick only successful free models, up to 12, even with a funded key. Paid models need explicit ticks. The picker always shows the selected count and 12-member limit, says when more rows are below, and shows the highlighted model’s full name.
- **Setup behaves under real conditions:** a replacement key is used for model checks and room requests the moment it is accepted; first-run checks honour configured round counts while keeping choices saved in existing sessions; opening the key page never freezes setup even when the browser launcher keeps running; scan help opens and closes with the keys it advertises; recovery help fits at 80 columns.
- **Start-up is lighter:** unchanged catalog files are left alone and initial room settings are saved together, avoiding extra disk syncs. Typing, paging and search edits are painted as soon as input arrives, and search text is prepared once per search.
- **Store errors are explained:** full-disk, read-only, permission and other SQLite failures keep their cause, path and repair advice without exposing SQL, and the diagnostic reaches the room even when an error event cannot be saved. Rejected drafts stay editable and the store reopens after repair.
- **Help and navigation:** the commands help lists every export scope, participant selection says "Waiting for you" and names how many to choose, accounting help points to `/help participants`, the palette groups Help's alternate keys, calls F12 Diagnostics and drops mouse-only entries, and Help, Models and Diagnostics share one Escape or q way out. `squad help --help` works with global options and no key. Installer help uses `TAG` placeholders so examples never name an old release.
- **Catalog maintenance** removes vanished entries, keeps intentional hides for current models and refuses to publish over the client size limit.
- **Question reads are cheaper:** MCP reads only the question you ask about, and question lists batch their reads through an index.
- **Peer tournament reports and exports** use the same wording as the screen: scores to one decimal (more digits only when rounding would hide a difference), a note on why a five-voter round gives each entry four scores, and the verdict that names the winner and runner-up. `/save` and `/export tournament` group attributed critiques under the scored entry, keep blind labels and individual ballot scores for audit, leave out duplicate ballot tables once the round ranking is accepted, and label participants judging and the honorary judge when used. Single-judge tournaments look exactly as before.
- **Test suite:** waits go through the shared deadline helper; the PTY test helper kills and reaps a leftover child and then fails the test, because Squad now has to exit on its own when its terminal goes away.

- **The first-run screens now look like the rest of Squad.** The key screen, the model check, the picker, the "needs attention" screen and their help use the same framed surface, title, accent colour and key-hint line as the help overlay and the confirmation panel. Free and paid, ok and failed are told apart by words and symbols (`FREE`, `PAID`, `✓ ok`, `✗ not found`, `○ needs credits`) and also by colour, so the mono and 16-colour themes lose nothing. The first screens show "1 of 3", "2 of 3" and "3 of 3".
- **A clearer picker.** Free models are listed first and paid models below, never mixed. Each row shows a tick, the name, FREE or PAID, a status and a short note; the full model name, its note and what to do about a failure show for the highlighted row. Paid rows say `PAID` and why they are unticked ("needs credits"), and the `?` and `FREE?` marks and their legend are gone. The count and limit are always shown, with "showing 1–13 of 16 ▼" when the list continues. Ticking paid models tells you that every message to them is charged to your OpenRouter credits.
- **Plain words for the model list.** Startup names the model list from OpenRouter and Squad's notes from the Squad repo on GitHub separately. It says when the list is current but the notes are bundled, or when it must use a saved or shipped list and models may have changed. First runs never claim changes since a previous run.
- **Each failed model gets its own true sentence and a next step** you can take from that screen, instead of "replace this model in your environment file" and a rate-limit hint on every failure. Busy models say they are busy and usually clear; missing models say OpenRouter no longer has them and point to the picker through `squad setup`.
- **Readable nicknames** for catalog models that have no curated one (`nano`, `gemma_26b`) instead of `free8` and `free9`.
- **Paid members are visible in a mixed room.** Paid members are tagged `PAID` and listed first in the sidebar, and the first guide panel names them and says each reply is charged to your OpenRouter credits.
- **README:** the first-run section shows the redesigned screens, the install pin example names this release, the doctor screenshot shows `squad 0.7.0`, and the environment table lists every variable `squad doctor --env` does, including the per-contest seeds (`SQUAD_NEGOTIATE_ROUNDS`, `SQUAD_READBACK_ROUNDS`, `SQUAD_DEBUG_ROUNDS`, `SQUAD_TUNE_GENERATIONS`, `SQUAD_PRD_HUMAN_REVIEW`).
- **Setup says where it saved your key.** After you confirm your models, the next screens say where the key and members were saved and that only you can read the file, once.

### Fixed

- First-run screens classify failed replies in plain language, explain credit blocks on free models, label the judge and model IDs, and show catalog prices with a typical-question estimate. Setup previews the private save location, uses consistent headers and bold mono titles, and leaves clear controls on every screen. Deliberate setup and recovery quits print how to return and exit successfully; interrupts retain their signal status. Room member rows hide unused counters and keep meaningful scores readable.

- When no model answers during setup, the picker is replaced by a screen that says so and offers only retry, going back to change the key, and quit. Before, it still offered "All free" and "Save and open".
- The debate participant picker no longer shows its heading twice, and the input title no longer cuts the list of names off mid-name; it says "Pick: choose two of 9" when the names do not fit.
- Model names in the debate verdict card (the judge's name especially) move to the next line whole instead of being split at a hyphen.
- The evidence harness now proves the mono theme draws no colour, and the mono captures are checked for it.
- The first-run evidence harness covers rooms of exactly one and two ticked models, the judge line, and the refused debate, and its report counts ticked models by the picker's current `[x]` marks.
- Startup locks release as soon as their owner exits, even when another subprocess briefly inherited a duplicate descriptor, and session leases release the same way.
- Long recovery notices reserve enough wrapped rows at narrow terminal sizes, so the accounting explanation can be read in full.
- The free-members header at the top of the room is summarised instead of being cut off mid-word when many free members are ticked (for example "ernie, super, … flint, +6 more"), and on a resumed session the session id no longer shows through its end.
- In the light themes, the verdict card's labels ("Tie on score", "Decision", "Takeaway", "Round tally") are bold or a real grey instead of pale tan and faint, matching the contrast of the rest of the text. Dark and 16-colour light screens are unchanged.
- Input polling stops after a stream error instead of spinning.
- An interrupted start discards its empty new session.
- Discovery keeps a live empty startup allocation while its catalog fetch is still running, using a lease separate from the room lock.
- Migration 0023 restores one judge case per round for judge-mode tournaments while keeping separate peer cases, and the peer-feedback and free-label rules above close two gaps found in review.
- Budget refusal messages own their text instead of leaking one allocation per distinct forecast.
- Offline PRD, Tune, Readback, Census, Forecast and Trace fixtures handle the shipped Perplexity seat and unstructured member calls without hidden failures.
- README installation guidance describes the latest published stable release, independent of the development checkout, and installer messages say which version they resolved.

## [0.6.0] - 2026-11-30

### Upgrade note

- With no explicit model lines, the room now includes `@perplexity` in every `@all`. Its listed fee is $0.018 per request, including internal searches, plus $3/M input and $15/M output tokens. A one-time notice explains this change and how to keep the previous six-member roster: explicitly list those members and omit `SQUAD_MODEL_PERPLEXITY`. Explicit rosters keep their membership.

### Added

- Perplexity Sonar Pro Search as the seventh default room member (`@perplexity`, `SQUAD_MODEL_PERPLEXITY`); preserve streamed provider citations and show ordinary-reply sources.
- `docs/terminal-support.md` (which terminals are verified and which are guesses), `docs/onboarding-checklist.md`, and demos re-recorded on the v0.5.0 offline fixture.
- Performance measurement harness (`ux_r4_speed`, long-session and startup sampling) and the round-4 speed report.
- Offline fixture: stateful `fail-once-429` and `fail-once-500` scenarios (the first reply fails on every provider attempt, the retry succeeds), a `soak` scenario with 2.9 KB Markdown replies, and `--members N` (up to 12) on `mock_openrouter` and `scripts/offline-room.sh`.
- `ux_r4_recovery` integration tests: failed reply, one retry, exactly one replacement, stale source and replacement ineligible, rapid double retry sends one request, stop and resume keep the right state.
- `scripts/ux-soak.sh`: repeatable optimized 12-member soak with paging, search, resize and resume, input-to-echo latency probes and per-process CPU/RSS sampling; v0.5.0 numbers in `docs/performance.md`.
- One-line installer: `install.sh` (run with `curl` or `wget`) downloads the release binary for your platform, verifies its checksum and installs it. It takes `--version`, `--dir`, `--dry-run` and `--uninstall` (which leaves your key, config and sessions alone). `scripts/test-install.sh` checks it on a Docker matrix of Linux distributions.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- Version outer CLI JSON records with `schemaVersion: 1`, preserving shared event payloads.
- Align installer fixtures with runtime-only defaults and missing-key onboarding while retaining development-tool opt-in and genuine doctor-failure checks.
- Saved results link to their exact contest export in the original room, omit empty decorative sections and blank Debug limits, and explain Debate opening turns, score totals and Tournament replay counts.
- Reduce transcript wrapping allocations while preserving Unicode, tab, and style output; add long-session timing and streaming RSS evidence.
- Default setup to runtime tools with optional development tools, offer OS configuration paths, and finish successful installs when only an API key is missing.
- One panel frame for every surface (Start here, Model details, Diagnostics, Preflight, Export, the transient pane): rounded corners, the quiet border colour, the title set off from the corners, one column of padding. The Start here guide is as tall as its content instead of filling the transcript, with its labels quiet.
- The confirm panel is the only place that asks for Y or N; the status line under it that repeated the question is gone.
- The Preflight panel leads with the plan's headline in bold and answers on a line of its own in the accent; the verdict card keeps the winner's line as its one bold line, with section labels in the accent at normal weight and a quiet frame.
- The pane that holds the keys is marked: while the transcript is focused a heavy bar runs down the gutter beside it, bold so it shows without colour.
- The too-small screen leads with a bold verdict and a quiet way out.
- Theme gains the remaining roles (`success`, `warning`, `error`, `border`, `selected`, `panel`), so screens draw from one set.
- Headings inside a contest (Opening, Round 2, Final round, Verdict, and the Survey, Probe and Census headings) are one line of weighted text with a quiet rule to the edge, instead of block letters that took a third of the screen. The block letters stay on the startup screen only. The verdict card no longer repeats the winner's name in block letters; the winner's line carries it.
- The command palette, help and every dialog (Preflight, Export, the transient pane) now own the screen: everything behind them is dimmed, and they get a heavy accent border and a highlighted title, so it is plain where the keys are. In light themes the backdrop is flattened to the quiet grey, because a light terminal has no faint.
- Panel titles in the mono and 16-colour themes are bold text again; reverse video is kept for the one focused element (the composer's label and the selected row).
- The Preflight dialog is an aligned table (Members, Mode, Cost, Search, Breakdown) that fits at 80 columns and breaks only between phrases, so a figure is never cut in half. It is as tall as its content and centred, with the room dimmed behind it.
- When several members fail the same way, the transcript shows one card with a count and the other members' names ("Failed the same way: member1, member2 · F7 shows each"). F7 opens every card again, so each can still be retried.
- The too-small screen is one centred sentence: the size needed, the size you have, and the way out. A one-row window still shows the spend.
- In the 16-colour light theme, quiet text (labels, token counts, footers) is a real grey, so text, secondary text and headings are three distinct levels.
- The tests wait through one shared helper (`squad-test-support`, a private development-only crate and the workspace's seventh package). `SQUAD_TEST_TIMEOUT_MULTIPLIER` scales every completion deadline; it defaults to 1 and the CI workflow sets 10 only on the shared Linux runner. No assertion, product timeout or performance limit changed. CI now builds and runs the tests once through nextest (one worker, no retries, a 20-minute outer limit per test) plus a separate doctest step; see `docs/ci.md` and `docs/ci-wait-audit.md`.
- Forecast and Bass-Ackwards PRD build their redaction patterns once per transaction instead of once per string, so those workflows spend less CPU while committing.

### Fixed

- Keep missing-key source installs successful using a stable doctor status instead of parsing diagnostic prose; exercise the real doctor in installer CI and retain failures for broken data directories.

- Refuse search fees without a documented bound. Sonar Pro Search's fee is per request, including its internal searches; estimates explain the fee rule.
- Prune deleted sessions, keep obstructing paths visible, recover recency when an unreadable store heals, and move full store checks from selection to doctor. Explain database and WAL access failures accurately.
- Refuse export symlinks and preserve existing file permissions; new exports remain private.
- Trim surrounding spaces, tabs and carriage returns from credentials while still rejecting embedded whitespace and invalid header characters.
- Wait for durable replies in recovery tests and verify signal interruption does not duplicate settlement.
- Keep stream accounting bounded per reply: routing fields no longer create stored events on every chunk. Preserve citations and Sources, and avoid unchanged settlement writes.
- Match F7 admission and hints to real expanded views, explain active debate cases and tied or unverifiable verdicts, retain tournament placements, and leave history navigation when a recalled draft is cleared.
- Present unjudged Forge ballot fallbacks honestly, remove redundant Census estimate effects and static severity colours, and keep mode reports, human-answer progress and tournament fields accurate.
- Keep slow-fixture delays on chat completions, wait for rendered settings acknowledgements in PTY audits, and allow finite CI headroom for six-member decision repairs.
- Create TUI and CLI exports privately (0600), preserving or tightening existing destination permissions.
- Give `@perplexity` its own palette colour so widgets and the roster agree, and keep the "End: back to live" footer from clipping its last command at 80 columns.
- Include catalog request and search fees in estimates, reservations and confirmation thresholds, assuming one search per reply; reject unknown search pricing and use prompt-only structured-output repair for Perplexity.
- Bare contest exports resolve the latest contest of the requested mode, including failed and resumed contests, before opening the destination editor; missing targets explain what is absent.
- Palette search recognizes displayed keys and Ctrl aliases, ranks exact keys first, offers an empty-search hint and clears with Ctrl+U. Composer Enter explicitly shows unavailable.
- Repeated palette edits retain one recovery checkpoint, preserve edited recalls and stashed drafts, and keep refusal reasons visible when saving text.
- Retain accepted interim pools, ledgers, fitted rankings, diagnostic differentials, decision matrices, playbooks and saved specs after interruption, including when no final report exists. Preserve quoted numbers and nested evidence headings while simplifying report titles.
- Derive pinned contest summaries from accepted typed results: Rank requires a fitted winner or tie, Trace counts supported ledger claims, and interrupted or unjudged runs never promote a topic or heading into an answer.
- Keep older result-card exports attached to their owning contest, including cached cards as soon as a newer same-mode contest appears, and simplify report headings, duplicate Debug differentials, Forecast pools, Decide matrices and fitted Rank score precision.
- Context help leads with confirmation, cost and export recovery steps, distinguishes contest targets from destination failures, and teaches latest-mode exports. Human pauses avoid repeated question and answer reference text.
- Help search accepts displayed key aliases such as `Ctrl+L`, `C-l` and `ctrl l`, and matches complete slash commands and mode names. Report help names executable export targets.
- Decide omits missing matrix sections and empty reason rows; loading mode views retain visible content.
- Readback labels each nonempty rewrite with its round and omits empty rewrite sections.
- Forge labels unordered ballots accurately and suppresses the fusion verdict claim until a judge verdict exists.
- Probe deduplicates committed evidence by event ID, renders checks before branches and explains incomplete trees.
- Forecast clamps and orders finite range endpoints, omits invalid bands and waits for pooled evidence before showing its heading.
- Negotiate wraps multiline messages safely in both layouts, labels empty messages and omits empty preparation headings.
- Blow It Up selects the latest report, strips its header by marker and colors severity with existing palette roles.
- Survey places graphics after measured wrapped text, uses palette roles and caches banner configuration.
- Crosscheck uses sampled counts and readable audit facts, conditional acceptance guidance and default body text.
- PRD hides empty sections and nonexistent trees, marks unknown decisions and rejects stale state.
- Tune counts completed executions within the active step and generation and labels reporting as reporting.
- Grill distinguishes missing setup from zero counters, humanizes wire labels and retains later valid updates.
- Debate reserves pending scoring for completed live rounds, shows missing values as dashes and bounds score graphics.
- Census omits its uncomputed estimate row, counts source events and measures wrapped content.
- Report damaged selected sessions in doctor and model-cache commands instead of treating them as a fresh installation.
- Preserve send messages, export scopes and help commands when an optional resume ID is omitted.
- Preserve startup probe attempts and budget records during failed-start rollback, including before room events are published.
- Keep fresh model inspection read-only while checking writable storage before commands that select sessions.
- Keep JSON confirmation noninteractive, report otherwise silent member failures, and format CLI argument failures as JSON records.
- Keep sanitized MCP configuration and lock-owner details with structured fixes, and document automatic paid starts at the confirmation threshold and the daily budget cap.
- Check storage before selecting sessions, retain damaged stores with paths and recovery steps, create first-use headless sessions, and roll back failed interactive starts without leaving empty sessions.
- Preserve export error codes, distinguish usage/configuration/storage/unavailable exit categories, and provide key-refusal and MCP transport recovery instructions.
- Reject placeholder and malformed credentials offline, identify working-directory environment files, normalize provider URL paths, and distinguish offline doctor success from key verification.
- Copying a message (Ctrl+Y or the palette) now writes the OSC 52 request to the terminal. Before, the app built the request and showed "Copy requested" but nothing wrote it, so no copied text ever reached the host clipboard.
- Light themes no longer use the terminal's faint attribute. kitty draws faint black on white at about 1.6:1, which made roster status, the composer placeholder and the footers nearly invisible; quiet text is now a real grey that meets text contrast, in true colour, 256 colours and ANSI-16.
- On a dark terminal limited to 16 colours, plain blue text (xterm's blue is 2.2:1 on black) is drawn in bright blue.
- The too-small screen drew its faint line without the light-theme pass, so it faded on white.
- SIGTERM, SIGHUP, SIGQUIT and SIGINT now put the terminal back (alternate screen, bracketed paste, mouse tracking, cursor, raw mode) and exit with 128 plus the signal. Work in flight stays unfinished in the store, as after any hangup, and the next start recovers it. Before, the process died with the screen, mouse tracking and raw mode still on, including when the terminal window was closed. A signal during the startup screen restores the terminal too. A panic restoring the terminal is now covered by a PTY test.
- Copy uses the machine's own clipboard tool when there is one: `pbcopy` on macOS, `wl-copy` under Wayland, then `xclip` or `xsel` under X11. The text is piped to it off the UI thread with a 1.5 s limit and "Copied N characters (tool)" is said only when it exits 0; a failure falls back to OSC 52 and says so. Over SSH (`SSH_TTY` or `SSH_CONNECTION`) only OSC 52 is used, since the clipboard that matters is on the other machine. Terminal.app ignores OSC 52, so Ctrl+Y never changed the clipboard there; xterm ignores it by default too.
- A background-colour reply that arrives in two parts more than 250 ms apart no longer leaks its tail into the composer: after a held `ESC ] 11 ;` reply times out, hex digits, `/`, `:` and `rgb` are still discarded until its BEL or ST terminator, any other key, or 2 s. A user's own Alt+] followed by typing is still replayed intact and in order.
- Clearing a recalled history entry ends the recall: the composer title stops saying `history 2/2 · Down newer · Esc restore draft`, and Down no longer swaps the fresh text for the stashed draft.
- A terminal that never answers the background query on a light background got the dark palette with no explanation; after two seconds the room now says so once, with `SQUAD_THEME=light` as the way out.
- Survey, Probe, Census and Crosscheck reports, and command output shown in the pane, are drawn as Markdown. The literal `###` and `**` are gone.
- When a signal ends Squad while another path is already restoring the terminal, the process now waits for every restore command to be written before it exits, so the terminal is never left half restored.
- The offline room launcher (`scripts/offline-room.sh`) runs on the stock bash 3.2 that macOS ships.

### Known issues

- **A terminal that disappears without telling Squad to quit can leave Squad running at full speed.** If the terminal goes away (window closed, SSH dropped) and Squad is not sent a hangup signal, for example because it was started without a controlling terminal, the process stays alive and keeps one CPU core at 100% until it is killed. When the hangup signal does arrive, which is the usual case for a closed window, Squad restores the terminal and exits with status 129. Workaround: quit with `Ctrl+C` before you close the terminal, and if a `squad` is left behind, stop it with `pkill squad`. This is fixed in the next version.

## [0.5.0] - 2026-11-29

### Added

- Ctrl+P opens an inventory-backed command palette from any focus: fuzzy search, descriptions, safe run/insert labels, unavailable reasons and drafts preserved in history.
- The composer grows with its draft: one editor row for a single line, up to a third of the screen (never fewer than three editor rows at 80x24), then it scrolls with the caret line visible, `▲`/`▼` edge marks and a `line 4/9` indicator in the title. The transcript gives up the rows and takes them back when the draft is sent or cleared.
- Long lines wrap with a `↩` marker, and a grapheme too wide for the editor shows `…` instead of vanishing. Home, End and Ctrl+E now follow the visual row, like Up and Down.
- While a recalled history entry is shown, the composer title reads `history 3/12 · Down newer · Esc restore draft`, and Esc puts the stashed draft back.
- A pasted multi-line block shows `pasted 14 lines` in the composer title until the next edit.
- `SQUAD_THEME=auto|dark|light|mono` (default `auto`). Auto asks the terminal for its background with OSC 11, then falls back to `COLORFGBG`, then to dark. The probe is asynchronous: the normal input reader filters its OSC reply, including late replies, and retains ordinary keystrokes. Silence never delays startup.
- A light palette whose member colours, accent and status colours all reach 4.5:1 against white (3:1 for rules and glyphs), and a test that computes the WCAG contrast of every palette entry for both themes, in true colour and the 256-colour palette. Colours produced elsewhere (markdown, syntax highlighting, effects) are pulled onto the palette as the frame is finished.
- `scripts/offline-room.sh` passes `NO_COLOR`, `COLORTERM` and `SQUAD_THEME` into the sanitised room (and into `--tmux` sessions); everything else stays cleared.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- A selected line break is drawn as a reverse-video block, so a multi-line selection is visible with and without colour.
- A paste over the size limit says `Paste refused`, names the limit and that nothing was inserted.
- Colour depth: `COLORTERM=truecolor|24bit` selects true colour, a TERM with 16 or fewer colours (`xterm-16color`, `linux`, `vt100`, `screen`…) selects the ANSI-16 mapping, and any other TERM gets the 256-colour palette. RGB is never emitted below true colour.
- `NO_COLOR` with an empty value no longer disables colour (only a non-empty value does, as documented). `SQUAD_THEME=mono` is the same as `NO_COLOR`; focus, severity and identity then rely on bold, reverse, dim and the nick text.
- Calmer bottom of the screen: the input rule is dim and only its label carries the accent, the outcome bar has one bold row, and the notice hint no longer shouts. No layout or wording changed.
- `/save` writes an answer-first artifact for all modes available in that release: a title (mode and topic), a one-paragraph result, the full deliverable, how it was produced (members, judge, rounds, cost, date, session) and an appendix with the evidence and IDs. JSON is rendered as tables and lists, nothing before the appendix carries a UUID, and a stopped or failed contest is labelled as a partial result at the top. A saved Survey is about 80 lines of result instead of a transcript.
- Saved files are named from the contest's own topic in every mode (Debate, Crosscheck and PRD used to fall back to the mode name), and the acknowledgement says what was saved: `Saved Survey result (38 lines) → /abs/path`.
- The first line of `/export` and of `/save` output says which one it is and how to get the other. `/export` is still the complete transcript and evidence.

### Fixed

- Filter background replies through the normal event reader across startup and composer handoff, preserving typed keys and applying late auto-theme answers without a raw stdin race or a competing keyboard-probe terminator.

- Show provider failure retry guidance only once on each reply card.

- Make empty/reversed result section spans safe, shorten UUIDs in saved titles, and omit the empty trailing debate verdict heading.

- Disable palette insert/local commands while a plan or acknowledgement is pending, and recheck before touching the draft.

- Restore a stashed draft before saving it to history when a palette command or help example replaces recalled input.

- Never lose an edited recalled history entry when a palette command or help example replaces the composer: the edit and the stashed draft both go to history, and the notice says which were saved.

- Every retryable failed reply shows `F6, then ↑/↓ to this reply, then t` exactly once, whatever the error class, and an ordinary reply is never told to rerun a contest.

- The palette marks a key unavailable exactly where pressing it does nothing, using the same key translation and read-only gate as the input handler: composer editing keys outside the composer, history keys with nothing to recall, Tab in the export path without a suggested name, `/` outside help (it filters topics inside help), keys a read-only panel swallows, and mouse-only entries. Ctrl+U now clears the export path field.

- A palette entry can never send paid work or submit the draft. "Previous search match; newline in the composer" is unavailable in the composer without the kitty keyboard protocol (use Ctrl+J), because there Shift+Enter is a plain Enter. Whatever key an entry replays, requests that cost money and draft submission are refused while it runs, and text a replayed key would delete (Ctrl+U, Ctrl+W, Backspace) is saved to history first.

- The budget snapshot the router publishes names the local accounting day, like every other spend record, instead of the UTC date. Between local evening and UTC midnight it used to publish an extra rollover snapshot for a day nothing was spent on.

- The OSC 11 reply filter keeps held keys in order around paste, mouse and resize events, drops an unterminated or timed-out reply instead of typing it into the composer, and the unused synchronous background probe is removed.

- Remove contradictory and duplicate help bindings, keep working composer and redraw commands available, and label q as cancelling a pending plan.

- Keep Ctrl+C active in the command palette, prevent hidden palettes below 80×24, and clear the full background behind the overlay.

- Reconcile contest outcomes with terminal state after human answers, continuation and stopping; keep the pinned result through lifecycle commands, replay and resume.

- Expose a lifecycle context accessor with “Latest result” and terminal save/export actions for contextual help consumers.

- Give outcome summaries mode-specific labels, rounded numbers and word-aware Unicode cell clipping across the available terminal width.

- Pin the real pending human prompt with an answer command derived from its current outcome label or unanswered Readback item.

- Clear pending retry requests on session restoration/resync so stale acknowledgements cannot suppress retry eligibility.

- Scope pinned-outcome dismissal to a state version, so queuing a human answer or stop cannot hide the later terminal outcome; flatten multiline pending prompts and use the full room width.

- Quote transfers focus to the composer and teaches the next step; recipient recall also focuses its draft.

- Models, Debug, Settings, Actions and confirmation panels consume their own keys and paste; q closes the visible panel.

- Focused reply hints and Actions share retry/regenerate/stop eligibility; unavailable menu actions explain why, and failed cards teach the exact F6 route.

- Ctrl+L clears and repaints; Ctrl+Z explains the portable suspend no-op. Click focuses the composer or selects a reply; SQUAD_MOUSE=off enables native selection. All controls are in the binding inventory.

- Provider/rate-limit notices offer reply retry only when the error identifies eligible failed work.

- Context help distinguishes healthy in-flight accounting from unsettled costs, labels completed results accurately, and refreshes the task block while open.

- Help leads with the current answer and commands, collapses the topic index while reading, labels both Enter actions, and shows wrapped scroll position. Human step identifiers follow the response guidance.

- Composer help and search teach last-recipient insertion, wheel scrolling, click focus, help search/global keys and the registered redraw/suspend behavior. Error help places the applicable fix before diagnostics.

- Lifecycle help distinguishes running, human review, completed, open-item, failed, stopped, cancelled and unjudged results, with supported next actions and protection against stale human prompts.

- Help search ranks exact topics, keys and commands before incidental text, includes a dedicated retry guide, and explains how to edit an empty search.

- Current validation errors retain help priority, human-answer examples are concrete and parser-checked, and Enter in the reader always uses the visible example after leaving search. Provider recovery only offers retry for an eligible target.

- Healthy provider work remains the help context while its committed state is Queued; completed calls with missing final costs still select accounting recovery during other work.

- Help queries entered through `/help <text>` immediately own filter editing, so Backspace works on the advertised no-match instruction.

- Help filters advertise only editing controls, and global-key browsing cannot insert a hidden mode example. Opening an indexed topic restores its topic view.

- Human question text containing a step label stays in the answer block; only the generated trailing step metadata moves behind the reference.

- On a light terminal the member labels, the gold input divider and the budget glyphs were nearly invisible.

## [0.4.0] - 2026-11-29

### Added

- Readline keys in the composer and the export path editor: Ctrl+W deletes the previous word, Ctrl+K deletes to the end of the line (joining the next line at a line end) and Ctrl+E jumps to the end of the line. Ctrl+A still selects the whole draft. All three are in the key table.
- `squad sessions [--json]` lists sessions newest first as `<short-id>  <last opened>  <N messages>  <first prompt…>`, so nobody has to trigger an error to find an ID.
- `squad doctor` ends with its single most important next step, or "You're ready: run `squad`" when every check passes.
- A pinned outcome bar keeps the latest contest's result and its `/save`, `/export` and F7 actions visible above notices, and the actions repeat at the report tail.
- Failed reply work becomes a selectable card before any tokens arrive, and partial failures are kept. Focus a failed card with F6 and the arrows, then press `t` to retry it.
- Recovery text follows the typed error: provider, credential, cap, contest output and accounting failures each say the cause and the next action, and a provider Retry-After is preserved with HTTP 429 recovery.
- Help teaches newline, selection, history, suggestion and mouse controls, lists local keys first and discloses global keys with `g`. Enter on a mode example inserts an editable draft, and help search covers full topic text, commands, generated references and editor bindings.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- Search says what it could not find (`No matches for "dns" · edit or Esc`) and its hint lists every navigation key from the key table: `Enter/Down Next · Up/Shift+Enter Prev · Esc Close`.
- Every CLI failure now prints one sentence, a `Fix:` line and no raw debug text (`Some(..)`, `os error N`, `Http(503)`). A catalog outage explains the cause, that it is usually temporary, the exact retry command and `squad doctor --online`. A table test covers every error code.
- Leaving the TUI prints one tidy line, `Resume this session: squad -r <short-id> · a bare squad starts a new one.`, and a failed launch no longer prints a resume line.
- Reports lead with the answer across all modes available in that release. Terminal diagnostics collapse behind Details, stale Census stop guidance is gone, and Readback recaps its open items.
- `/save` saves the latest stopped or failed contest itself, by ID, with partial labels and an acknowledgement that names its prompt. A stopped question-first contest saves from its collected answers and never falls back to an older result.
- Context help follows visible settings and message actions before expanded details, composer help includes the current mode and phase, and F1 explains armed stops. Human-step help keeps the pending question, choices, outcome labels and valid answer syntax. Debug and participant help explain F12 counters and budget spent, pending reserves, remaining funds and unknown costs.
- Cache prepared terminal reports by contest state version, report revision, width and Details state; expose an export preparation counter for regression checks.

### Fixed

- Accounting notices can be dismissed with Esc and yield to current request errors and other recovery guidance; held reserves are unaffected.
- Handled local commands leave the composer empty and remain in history, including refused /save; the input recipient label always has a fallback.
- Terminal reply failures publish the final released reserve; the store was correct and the pending-dollar header was stale. Unknown-cost attempts keep their holds.
- Budget display refresh failures log a warning and preserve the request outcome and final receipt.
- Esc dismisses the outcome bar after overlays and stop actions; /clear and new requests retire it too.
- Outcome actions and recovery help share result availability: /save for available partial results, /export otherwise.
- Terminal report caches invalidate on state version, palette/no-color, width and Details changes, with fresh presentation revisions.
- Search consumes unhandled editing keys; search, help filters and export paths cannot edit the hidden composer.
- Inserting a help example preserves an existing draft in recall history and explains how to recall it.
- A failed judge card stays visible when its contest ends without a ruling.
- Scoped contest recovery retires after a successful rerun, including modes that produce only artifacts. Dismissed recovery stays dismissed, failed reply selection records retire on recovery, unrelated file errors are preserved, and delayed tokens after a failure are ignored.
- Accepted Debate case titles resolve from their owning contest in live and resumed history.
- Published accounting refreshes after engine moves release unused reservations, so completed contests no longer leave stale pending spend in the live header.
- Plain Up on an empty draft, or on the first line of a draft, recalls the previous input, and Down on the last line steps forward again, as the failed-run hints already promised. Alt+Up and Alt+Down still work, and multi-line drafts still move between lines first.
- Input history survives `squad -r`: it is rebuilt from the session's own sent messages.
- A bracketed paste now lands in the text field that has focus (help filter, export path, search query, then the composer) instead of always in the composer. Single-line fields take it literally with newlines turned into spaces, and the composer draft is left untouched.
- 🛡️ Make explicit failed-reply retries durably single-use and replace the failed card while retrying; restrict recovery hints to supported actions. Preserve completed selection save labels and order recovery freshness by committed sequence.
- Materialize selectable failed reply work before tokens arrive and retain partial failures for retry.
- Explain typed provider, credential, cap, contest output and accounting failures; retire dismissed recovery.
- Save the latest stopped or failed contest by ID with partial labels and an acknowledgement naming its prompt.
- Keep failed judge cards visible when their contest ends without a ruling.
- Preserve provider Retry-After timing in failed reply diagnostics and recognize HTTP 429 recovery.
- Retire scoped contest recovery after a successful rerun, including modes that produce only artifacts.
- Retire failed reply selection records on recovery, preserve unrelated file errors, and ignore delayed tokens after failure.
- Save stopped question-first contests from their collected answers without falling back to older results.

## [0.3.0] - 2026-11-29

### Added

- Context-sensitive TUI help with F1, `?` and `/help [topic]`, a searchable topic index, shared key hints and recovery guidance. Offline render and keyboard regressions guard help coverage and dead ends.
- Persistent room guidance, generated Commands and Settings help, focus and search hints, and a wrapping notice area with permanent help and quit keys.
- A development-only offline OpenRouter fixture provides named success, delay and failure
  scenarios, plus an isolated TUI launcher and capture recipes in `docs/offline-fixture.md`.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- **Breaking:** A bare `squad` now starts a new session. `squad -r` resumes the newest one and `squad -r <id>` a specific one. Your previous room becomes the first session.
- Each launch creates a new session without deleting older transcripts. Use
  `squad -r` / `--resume` for the last opened session, or `squad -r <session-id>`
  with a UUID or unique prefix of at least 8 characters. Interactive recovery
  still resumes eligible unfinished work without repeating accepted turns.
- Sessions live in `<data-dir>/sessions/<session-id>/`. The legacy room migrates
  through a validated, fsynced SQLite snapshot; its original files remain as a
  backup. Empty legacy WAL sidecars left by an interrupted rename are cleaned up;
  nonempty WALs are preserved. An older Squad binary starts a fresh, empty room
  and cannot see migrated sessions.
- The disposable session index rebuilds only when missing, corrupt, or its rows
  differ from session folders. Recovery skips unreadable stores and stores with
  no metadata, reporting each folder while retaining healthy sessions.
- One-shot commands select the newest session (or `-r <id>`) without creating
  sessions or waking unrelated work. `/clear` affects only the current session.
- The TUI displays its session ID and prints a resume command on exit.
- Unknown or ambiguous session IDs return `SESSION_NOT_FOUND` with up to five
  recent sessions, last-opened dates, and first prompts.
- `/set` lists every setting with current values, ranges, defaults and purpose;
  updates show old and new values and when they apply. Help and doctor share
  parser inventories, and command errors suggest valid commands and live nicks.

### Fixed

- Local save and export results retire only errors from their own request kind;
  saving cannot hide a daily-cap refusal, and sending cannot hide a file failure.
- Escape does nothing when idle or awaiting acknowledgement, and focused stop
  reports when the previous request must be acknowledged first.
- Parse and validation errors show input guidance instead of reply retry hints.
- Ctrl+U clears the composer to the start of its current line and appears in help.

- CLI setup errors now include a private, non-overwriting key-file recipe and doctor checks;
  doctor failures include fixes, resume errors offer copyable commands, and locked rooms
  and non-interactive launches explain recovery. CLI help includes command examples.
- Participant pick examples use eligible room members and explain names-only selection.
- `/save` names contest results from their own topic, shows the result and absolute path,
  and explains missing folders or denied permissions while preserving the draft.
- All contest modes now show a clear terminal outcome and a save or rerun hint,
  retaining reports while retiring stale phases and internal judging cards on completion,
  stop, failure and cancellation, including after resume.
- Text fields accept question marks, including an empty composer; F1 opens help.
  Escape hints match their actions, replies stop immediately, and contests retain
  confirmation while idle Escape leaves the room alone.
- Typed error banners persist until related recovery or dismissal; cap refusals
  require a sufficient limit increase or a new day. Help commands and all key
  bindings have executable coverage guards.
- Export failures explain folder and permission problems without suggesting
  unusable alternate names. Pick and pending setting cues return to the input
  chrome; dead-end outcomes are cached by contest state version.
- Esc dismisses panels before confirming a stop; recovered errors retire, unavailable F-keys explain their purpose, and failed exports preserve paths with numbered alternatives.

## [0.2.2] - 2026-11-29

### Added

- `/save [path]` writes the headline result, not the evidence, of the newest finished contest
  (or the focused or last member message) to Markdown in the working directory. Default names
  are the first 20 characters of the prompt plus `-N.md`; existing files are never overwritten,
  an explicit path that exists is refused with the next free name, and files are created with
  mode 0600.
- A working indicator ("Sending to N members…", "Waiting for the first response…") shows
  until the first visible reply.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- The composer clears as soon as a request is accepted for sending and keeps it in history
  (recall with Up). A rejected request restores the text and shows the reason.
- A request refused by the daily cap no longer claims its request id, so a retry after
  raising the cap is not an idempotency conflict.

### Fixed

- `/save` now saves only the debate verdict, the grill's final plan (without the Q&A appendix)
  and the decide answer (without the ballots). Complete multi-section deliverables, including
  Debug reports and patches, are still preserved; regression coverage checks newest-contest
  selection, live working indicators and retryable cap refusals.
- Completed Tune and Blow It Up contests no longer leave the room stuck "awaiting ruling"
  (issue #3), including judge cards that open before the contest's first state event.
- Debate round 0 shows queued debaters, and the `/judge` controls appear for Stopped,
  CompleteUnjudged and Failed debates.
- A non-writable data directory fails fast with `DATA_DIR_NOT_WRITABLE` before the room lock
  is taken. The error gives the path and a remedy.

- Enter with the suggestion list open now submits a fully typed command. It accepts a
  completion only after Tab or an arrow selection, or when the token under the cursor is a
  prefix the selection would change.
- A tournament over the daily cap is rejected at admission with the exact reason, hint and
  estimate. It no longer leaves a FAILED contest card with no visible explanation.

### Internal

- Test coverage for census restore and duplicate replay, completed D71 mode results, and
  large-report paging and search navigation. The unused `can_judge` debate flag was removed.

## [0.2.1] - 2026-11-27

### Fixed

- Contest panels, transcripts and markdown exports no longer show Rust debug text such as
  `Some(Member(Nick("claude")))` or raw enum names; states, verdicts and actors read as
  plain labels and nicks. Regression tests render the new-mode widgets and exports and
  reject those substrings.
- The post-call provider cost lookup is bounded at 15 seconds. A lookup that never answered
  could hold a finished judge call for up to five minutes (per attempt), which looked like a
  judge that never returned. The cost now stays unknown and the step moves on.

## [0.2.0] - 2026-11-27

### Added

- Eleven new contest modes: Forge, Forecast, Decide, Negotiate, Blow It Up,
  Readback, Debug, Trace, Rank, Tune and Bass Ackwards PRD. Each has cost
  previews, reports, offline export, crash recovery and private repairs; see
  [docs/modes](docs/modes/).
- Cross-mode regression suites: router fencing, blind-projection isolation over a
  hostile roster for every mode (including the Negotiate table view), and
  recovery at every boundary; plus store reader tests.
- Public preflight regressions for script-derived call and reservation counts,
  including Tune executors and optional PRD human review.
- Live evidence on one release binary: eleven default six-member smoke runs, one
  per mode ($10.13 total), and a final `$negotiate` and `$trace` pair, all `COMPLETE`
  with zero reservations and zero unknown-cost calls left. See
  [cost evidence](docs/costs.md) and the
  [v0.2.0 live smoke](docs/live-smoke-2026-11-27-v0.2.0.md).

### Performance

- Composed rendering publishes only dirty transcript cards, reuses layout anchors
  and releases completed syntax-fence state. On the macOS runner (Apple M3 Ultra,
  10,000 history cards, twelve 40-delta/s streams) draw p95 fell from 10.8-11.6 ms
  to 2.6 / 0.9 / 3.7 ms at 140x42 / 80x24 / 200x60, under the 6 ms target. See
  [performance](docs/performance.md).

### Fixed

Accounting and cost safety

- Delayed receipts for timed-out and cancelled attempts are reconciled (while a
  room is open, after restart and clear, and in a bounded shutdown pass), so holds
  no longer outlive their charges; unknown receipts keep their holds and known ones
  update their original billing day once.
- The receipt reconciler no longer ends the room: a bad row or transient store
  error is logged and skipped, only cancellation stops it, and each unresolved
  attempt backs off exponentially (10 s doubling to 5 min, 12 tries); the
  conservative hold stays when it gives up.
- Work that fails before its provider call (history or frozen-JSON read, decode,
  render) fails and releases its hold at zero cost instead of leaking a reservation
  and an unknown call against the daily cap. A store outage inside a new-mode
  executor stops the worker like every other path.
- Plan pricing refuses a catalog row without a price (`COST_UNKNOWN`) instead of
  treating it as free.
- `$tune` executor calls on reasoning models carry and reserve a separate reasoning
  allowance, so hidden reasoning cannot consume the 1,024 visible tokens.
- Inline `PRD_HUMAN_REVIEW=1` freezes the requested review and reserves its call;
  startup identity-probe receipts keep their separate accounting owner.

Blindness and isolation

- Blind projections redact a short provider such as `x-ai` as a whole token and
  write `[redacted]` in Forge and Negotiate (they left it readable and wrote `?`).
- Trace freezes provider and family names, not only nicks, slugs and personas, so
  `openai`, `claude` or `gpt` in a claim no longer reaches the blind judge.
- Negotiate (D81): negotiator and counterpart prompts receive only a counterpart
  turn's `message`, `response` and `counterOffer`; the hidden `violatedInterest`
  stays with the judge's playbook input and the human report.
- Blind judge prompts replace the identity header throughout the new modes.

Mode correctness

- Trace counts only verified supporting quotes toward claim status and independent
  sources (counter-quotes stay in the ledger for contradictions), and the final
  judge's ledger carries anonymous verdicts instead of member-nick keys.
- Bass Ackwards PRD closes its human step through the versioned state save, and its
  contribution labels (A, T, R, H) come from a persisted seeded permutation.
- Offline Readback export of a contest without a terminal report says
  `contest has no terminal report yet` instead of `contest not found`.
- Shared new-mode judge dispatch and member validation repairs.

Interface and tooling

- Doctor warns when the data directory permits group/world access and prints a
  quoted `chmod 700` fix, including macOS's shared config/data folder.
- Negotiate tables use the actual viewport width for side-by-side layout, and
  Debug eliminated rows keep their grey styling in the compositor.
- Test fixtures observe stable completion state, startup probe concurrency is
  checked through observed dispatch, and the doctor permission test holds on macOS
  canonical `/private` temp paths.

## [0.1.3] - 2026-11-26

### Added

- Milestone audit evidence and regression coverage across room API/CLI, TUI,
  seven contest modes, foundations, agents, hardening and launch. Of 1,231
  checklist tasks, 1,216 are checked as implemented/verified (191 newly checked)
  and 15 remain open. The checked grill prompt row separately records the PRD's
  unresolved 150-versus-200-word inconsistency.
- A new README hero GIF showing typeahead, six-way streaming and a judged
  debate, with its recording tape and editing recipe.
- Default-roster survey and probe walkthrough GIFs, embedded FIGlet licence
  access and licence tests, canonical terminal-flow coverage, and qualified
  streaming/transcript memory evidence with retained failed attempts.

### Fixed

- macOS PTY tests keep draining terminal output through child exit and inspect
  restored termios through the master. Every real PTY test now has a 60-second
  overall deadline that kills its subprocess groups and reports diagnostics.
- Empty OpenRouter answers now fail with distinct reasons, including reasoning
  exhausting the output budget, while retaining billed failed attempts and
  ordinary retry limits. Typed visible content is preserved without exposing
  private reasoning.
- Flaky macOS release tests now run private binary snapshots copied under a
  lock, protecting them from concurrent Cargo executable publication.
- Preserve admitted debate word limits on restart, freeze complete prompt
  composition hashes, select final closing compositions, and persist canonical
  plan/case prompt provenance, concrete models and override hashes.
- Restore cancelled debate work correctly, accept retained round-score case
  references for final/manual judging, and avoid repeating selected solutions
  in captured debate-turn inputs.
- Search, reveal, expand, copy and prepare draft-preserving quotes from TUI
  reports; preserve report sources across authoritative restore and resize.
- Show survey collection counts and nested grill plans/rounds correctly in
  preflight, keep confirmation controls visible, and expand round-score reasons.
- Preserve medium reasoning and the 4,096-token visible ceiling for structured
  judges, and connect body-free contest/step/pass attempt diagnostics.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- Add a manually dispatched macOS performance-gate workflow on the dedicated
  hueb runner.

## [0.1.2] - 2026-11-26

### Added

- Built-in MCP server: local stdio and authenticated Streamable HTTP for Claude,
  Codex, ChatGPT and API clients. Tournament tools share the room's durable
  receipts, roster and budget; remote OAuth uses an external authorization server.
- MCP client setup and a Supabase product planning tournament example.
- Composer typeahead for `@` members, `$` contest modes and `/` commands, Tab
  starter menus, and a rotating idle TIP line controlled by `SQUAD_TIPS`.
- An immediate startup checklist screen while the room resolves its roster.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- Resolve startup aliases and identity probes in parallel. In the measured
  12-seat fresh startup, first frame improved from 5.26 s to 0.008 s and room
  readiness from 5.26 s to 2.23 s.

### Security

- MCP spend approval requires explicit server opt-in (`--allow-self-confirm`);
  bearer tokens require at least 32 bytes. OAuth supports rate-limited early
  signing-key rotation refreshes without blocking cached-key reads and allows
  30 seconds of clock skew. Read-only tournament tools no longer submit expiry.

## [0.1.1] - 2026-11-26

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- The default `SQUAD_DAILY_MAX_USD` is now `150` (was `20`). Worst-case up-front
  reservations with the default Opus-class roster sit far above real spend (a
  plain `@all` question reserves about $39.60 for about $0.17 actual; survey and
  tournament reserve about $110), so at $20 nearly every mode was refused on its
  first message. The reservation math is unchanged; only the default cap moved.

### Fixed

- Live `MODE_INVALID_OUTPUT` / `JUDGE_INVALID_VERDICT` failures on the default roster:
  Anthropic models go out prompt-only (constrained decoding answered an empty placeholder) and
  take `reasoning.effort`; Gemini reasoning is capped at low effort; one surrounding Markdown
  fence is removed before validation; grill, census, crosscheck and probe prompts state
  calibrated word budgets; the crosscheck ruling names only challenged cells; probe validation
  errors name the offending node, leaf and check.

Also in 0.1.1: test-coverage and keyboard-reachability release: six gap branches merged on top
of 0.1.0, plus the fixes their tests exposed.

### Added

- Prompt pack: grill focus, already-asked list and shared floor plans; census,
  survey and probe shared-move compositions; composition provenance hashes and
  prompt refs; named constants for the new modes' medium judge effort and
  4,096-token visible ceiling; expanded prompt-pack guide.
- Step, pass and execution attribution on `UsageRecord` for the new modes.
- `squad doctor` reports the effective value, source and default for
  `SQUAD_BANNERS` and `SQUAD_FX`.
- TUI: retry, regenerate and per-target stop through `RoomHandle`; source
  selection for debate solutions and grill plans with previews; per-mode
  preflight breakdowns and post-pick context; pick routing, judge validation
  and contest progress cards.
- TUI: Ctrl+F transcript search and OSC 52 clipboard copy (Ctrl+Y); anchored
  PageUp/PageDown and wheel paging with a new-activity count; presentation
  expansion for tournament rankings and grill plans; incomplete and superseded
  replies rendered in the transcript.
- TUI keys with the room focused: `r` regenerates the focused reply (or the
  latest), `t` retries its failed or cancelled work item, `x` stops only its
  member. Search and copy keys added to the README key table.
- Tests: judge request capture and provenance for the new modes; router
  revalidation and contest error-code mapping; contest engine scripts, one
  active contest across seven modes, storage limits at maximum census passes,
  12-member probe and 25 survey claims; privacy injection; 20 s work-lease
  renewal; grill isolation and restart; room-level and CLI tests across modes
  (requests, actions, judge, history, state, feed, clear, export, send,
  output); PTY end-to-end with streamed round trip, terminal restore and SIGHUP
  recovery; banner snapshots at 120/80/40 columns, completion popups and render
  budget layouts.

### Fixed

- Explicit debate solution selections map reply events to their own debate.
- Judge case follow-ups use their own invocation.
- Replayed preflight receipts compare equal (`serde_json` `float_roundtrip`).
- Terminal control bytes in model text are neutralised in export.
- A started attempt cancelled before its provider call (stop or `/clear`)
  releases its spend reservation instead of leaking it.
- Contest plan reservations are sized from what each planned step can actually
  receive (frozen templates, response schema, frozen inputs and accepted
  artifacts bounded by their word limits and output ceilings) instead of assuming
  prompts fill the model's context window. Every permitted attempt is still
  reserved, each started attempt draws a frozen per-step share, and a census plan
  that grows between passes needs a revised preflight. A six-member grill no
  longer fails with `CONTEXT_TOO_LARGE` on 256k-context models.
- Debate reservations use the same bounds: prior turns are bounded by their word
  limit or four bytes per visible token (not one byte per token), selected
  solutions and the opening round count toward the judge's input, and per-round
  scores are included. The default-roster debate reserves $7.62 (was $5.58).
- Structured-output schemas are sanitised per provider (`wire_schema`), map
  schemas fall back to prompt-only JSON, survey, probe and census live-run
  failures are fixed, and OpenAI and xAI models receive `reasoning.effort`.
- One usage record is committed per attempt change, not per streamed chunk (a
  single call used to commit about 1,300), and `squad send` waits on the room feed
  instead of re-reading the whole history every 50 ms, so it exits promptly once
  a contest ends.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- Workspace version is 0.1.1.

## [0.1.0] - 2026-11-25

First public release: a single-binary terminal room for six models over
OpenRouter with seven contest modes. Binaries for macOS arm64 and Linux x64
are attached to the GitHub Release with SHA-256 checksums.

### Added

- Census estimate range: Chao (1987) log-normal plausible range around the Chao1 estimate, `Nothing found yet.` when empty, and a real `Census is quiet. Good place to stop.` condition (upper bound below 2, no new gap, full participation, no unresolved ratings).
- Six-crate Rust workspace (protocol, store, agents, core, TUI, CLI), licensed
  Apache-2.0, with a single `squad` binary.
- CLI surface: `squad` (TUI), `send` (text and `--json` records, `--yes`
  pre-confirmation, `--no-wait` commit-only acceptance with an accepted cursor,
  `--quote`, `--verbose`), read-only `export` for `room` and every contest
  scope, `models`, and `doctor` (`--env`, `--online`). Exit codes: 0 success,
  1 failure or refused confirmation, 2 usage error, 130 interrupt.
- Persistent room with crash recovery, same-room locking, restart persistence,
  `/clear`, regeneration and offline markdown export that works while the room
  is locked.
- All seven contest modes run over the shared engine, built in D71 order:
  debate, grill, census, crosscheck, tournament, survey and probe, each with
  typed contracts, blind steps where specified, preflight estimates, durable
  recovery, stop handling and a committed report:
  - `$census` with persistent `CENSUS_PASSES` (seed `SQUAD_CENSUS_PASSES`,
    default 2, range 1 to 5), discovery curve and singleton hints;
  - `$crosscheck` with plan-blind inventory and human risk acceptance;
  - `$survey` with blind claims, votes, revotes and five report bands;
  - `$probe` with committed predictions, a decision tree and unresolved
    explanations;
  - blind `$tournament` judging and `$grill` with a shared floor and plan
    versions; question-first picks for debate and grill.
- Daily spending ledger with a priced reservation taken before every dispatch,
  `SQUAD_DAILY_MAX_USD`, unknown-cost accounting that is never reported as zero,
  and `DAILY_MAX_REACHED` rejections that report spent, cap and the required
  reservation.
- Durable model-alias probe cache so paid `~...-latest` alias probes are not
  repeated across starts; offline commands never probe.
- OpenRouter streaming SSE transport, retry and cancellation handling, valid
  reasoning budgets, a fake provider for offline tests, and sanitized provider
  status and message detail on executor failures.
- TUI with streamed Markdown and highlighted code, contest banners built from
  embedded FIGlet fonts, effects and motion with a frame-budget governor, and
  terminal colour fallbacks.
- `setup.sh` (pinned toolchain, reruns, private `.env`), CI gates, a prompt pack
  of 46 embedded templates, cargo-dist configuration for macOS arm64 and Linux
  x64 archives with SHA-256 checksums, and a Homebrew formula template.
- Release test suite `crates/squad-cli/tests/release.rs`, which drives the
  optimized `squad` binary against a loopback OpenRouter fixture.

### Changed

- **New default lineup for v1.0.** Five writers (gemini, gpt, grok, haiku, kimi), Opus as the Squad Leader, and Haiku as the format fixer and the fallback. DeepSeek Flash is gone from the defaults because it returned HTTP 429 on every run, and Opus is no longer a default writer. Any OpenRouter model can still be set through `SQUAD_MODEL_*`, `SQUAD_JUDGE_MODEL`, `SQUAD_FORMAT_MODEL` and `SQUAD_FALLBACK_MODELS`.
- SQLite upgraded to 3.51.3 through `rusqlite` 0.39 to prevent WAL lifecycle
  deadlocks.
- Surveys report a `DEGRADED` status for degraded cycles, with clearer revote
  validation messages.
- Usage lines are coalesced per call in CLI output; `--verbose` prints raw
  accounting updates.

### Fixed

- `--bus-log` / `--bus-log-bodies` now write request, commit and wake-up JSON lines (bodies only with the explicit flag); `doctor --bus-log` no longer errors.
- A refused noninteractive preflight is cancelled, so the `--yes` re-run is admitted instead of failing with `CONTEST_BUSY` / `DEBATE_BUSY`.
- Ordinary dispatch reservations are sized from the prompt actually assembled
  for the request (plus the output ceiling and reasoning budget) instead of the
  model's whole context window, so an Opus-class reply no longer exceeds the
  default cap with nothing spent. Retries re-price the attempts that
  remain, and the attempt limits come from one shared table.
- Calls that fail or are stopped before OpenRouter returns a generation id
  release their reservation immediately instead of holding it until midnight;
  only calls with an id and a failed cost lookup stay reserved as unknown.
- A cached model alias whose target has left the fresh catalog is re-resolved
  once instead of failing every call with `COST_UNKNOWN` for 24 hours.
- Alias repair now triggers on any HTTP 404 from OpenRouter, including 404s
  with a JSON error body.
- `--bus-log` refuses symlinks and non-regular files (`O_NOFOLLOW`) rather than
  truncating or changing the permissions of whatever they point to.
- The storage ceiling guard fails closed when the database size cannot be read.
- Removed raw run logs carrying local home paths from `docs/reports`.
- Startup credential exposure through non-UTF-8 environment errors.
- Doctor configuration reporting and setup script toolchain handling.
- Terminal control sequences are stripped from CLI replies and exports.

### Known issues (found by the release tests, not fixed here)

- (fixed) `--bus-log` and `--bus-log-bodies` now write for `send`, and `doctor --bus-log` no longer errors.
- (fixed) a noninteractive refusal ("Re-run with --yes") now cancels the pending preflight, so the re-run starts clean.
- (fixed) the prompt pack now lives in `crates/squad-core/prompts/`, inside the
  `squad-core` package, so a registry package of `squad-core` carries every
  embedded prompt.

### Planned after v1

- `$lattice`, `$delphi`, `$assemble`, and a spending-controlled meta-mode that
  loops `$grill` and `$census` until quiet (the human-directed `$grill`,
  `$census`, patch, `$crosscheck`, `$census` pipeline is the v1 route).
- Additional architecture targets, signing and notarisation, multi-room
  operation, remote attachment, tools, and image and file uploads, as tracked in
  the launch PRD.

[Unreleased]: https://github.com/shoemoney/squad/compare/v1.1.0-beta.1...HEAD
[1.1.0-beta.1]: https://github.com/shoemoney/squad/compare/v1.0.1...v1.1.0-beta.1
