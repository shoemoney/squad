# Documentation newcomer test

Tested 2026-12-03 America/Chicago (2026-12-04 UTC), against commit `d59a61a4d2489960b0c87156c93577a1b5e7811e`.

The documented workflows produced a first saved tournament result, three selected mode results, and a successful MCP roster call. The material documentation failures were the missing source-install destination, incorrect expert confirmation defaults, references to unavailable session management, and an unreachable troubleshooting message. No documentation or product code was changed.

## Method and limits

I began at [the proposed release repository page](https://github.com/shoemoney/squad/tree/docs/v1.0.0-final), followed its links, and read GitHub's rendered pages in the machine's shared Chromium browser, using one tab. Expanded prose captures are `evidence/browser-*.txt`; PNGs capture diagrams and the broken session link. I scrolled diagrams into view and waited before judging them. The tab was closed afterward.

The machine was Apple silicon, macOS 27.2.1. Each journey had a separate temporary HOME and initially empty working directory. Installation of the candidate into that HOME's `.local/bin` was preparation for the application journeys. Commands ran with a newly constructed environment containing HOME, TERM=xterm-256color and the minimal system PATH plus the installed command directory. Homebrew's route additionally needed its existing `/opt/homebrew/bin`; the wget route exposed only the already installed wget through a symlink in the temporary command directory. No real credential was supplied. The exact environments, commands, exits and command durations are in the `.log` files and [environment.json](evidence/environment.json).

I built the candidate command once with `cargo build --release -p squad-cli --target-dir /Users/shoemoney/squad-targets/docs-newcomer`, using the machine's installed Rust toolchain and build cache. It took 1m52s. The command reports `0.9.0-beta.1`, with the candidate commit and build timestamp, rather than claiming to be a published 1.0 release. Its SHA-256 was `a1d84afb8dc8e918ab4faec09923a66cbb3d206d41e4a12752661fe817c4c331`. I separately built the documented `mock_openrouter` example in the same external target folder. See [build.log](evidence/build.log) and [fixture-build.log](evidence/fixture-build.log).

The offline launcher explicitly ignores an external target directory. To honor the requested external build location, I followed the offline documentation to the explicit-binary approach, ran the fixture example directly, and supplied its synthetic exports to the installed candidate. I read `scripts/offline-room.sh` to reproduce its cleared environment and `/dev/null` input configuration after getting stuck. This was a source-assisted adaptation, not a successful execution of the launcher's command exactly as printed. The fixture's documented port 8765 was occupied; its documented port-0 alternative worked. I did not disturb the existing listener.

**Test limitation: the offline-only condition was breached during harness preparation.** My first export-copying code dropped the loopback URL because a transcript delimiter preceded its line. Two unsuccessful startup attempts therefore lacked `OPENROUTER_BASE_URL`, while carrying only the synthetic `fixture-key`. One reported downloading a model list and then rejected the fixture model IDs. I stopped both, corrected the export, verified `http://127.0.0.1:62875/api/v1/`, and reran the workflows. Those earlier attempts could contact the real default endpoint; this report cannot certify zero real-provider requests across the whole test. No real key was present, and no real paid run was authorized. This was a test error, not a documentation finding. The initial unsuccessful attempt survives in [modes.tty](evidence/modes.tty); subsequent successful mode work is in [modes-room.tty](evidence/modes-room.tty). The offline reruns do not erase that limitation.

Timing was interleaved while the builds ran. The broad journey windows below are approximate wall-clock windows, **not uninterrupted newcomer completion times**. The finer command durations are measured by the runner; the Money reread and Find things replay have separate browser timers. Replays benefited from earlier reading. This limits comparisons between journey durations.

## Scores and journey outcomes

| Journey | Could a newcomer do it from these docs alone? | Time and endpoint |
| --- | --- | --- |
| 1. Install | **7/10** | Approximately 00:50–00:58 UTC, including interleaved work; successful published install command blocks totaled 26.5s. Installed stable and beta; source route hit a missing section. |
| 2. First run | **9/10** | Approximately 00:51–00:57 UTC, including fixture preparation. Stopped at the real-key screen, then completed a synthetic guided tournament and opened its saved result. |
| 3. Pick a mode | **7/10** | Approximately 00:51–00:59 UTC, including fixture build and harness correction. Exact examples and three personal tasks reached saved Markdown. |
| 4. Money | **10/10** | Timed repository → pricing → costs reread: 37.7s; separate expert prompt check approximately 15s. All four answers below matched the inspected code. |
| 5. Coding-agent setup | **10/10** | Initial reading/preparation overlapped other work; final repository-to-client replay approximately 8s. Protocol initialization, listing and tool call took 0.97s. |
| 6. Something goes wrong | **8/10** | Approximately 00:53–01:01 UTC with long gaps for other work; noninteractive failure/remedy blocks totaled about 1s, plus terminal interaction. Three offline failures reproduced; one quoted message did not match. |
| 7. Find things | **5/10** | Familiar-path replay: 43.6s. Resume, saved locations and roadmap found by 8.7s; theme instructions by 14.0s; session-management link ended at 404. |

### 1. Install

Route: repository Quick start → Which version do I get?/install guide → route blocks. The guide correctly distinguishes stable, explicitly selected prereleases, and candidate behavior.

| Route on this Mac | What happened | Evidence |
| --- | --- | --- |
| Recommended curl pipeline | Printed `Checksum verified.`, installed `.local/bin/squad`, and printed `squad 0.8.0` plus help. The block took 3.965s. | [install.log](evidence/install.log) |
| wget pipeline, with wget already installed | Installed the same stable command; version/help succeeded, 3.797s. An earlier attempt without exposing wget in the minimal PATH said `wget: command not found`; that is a harness prerequisite issue, not a failed supported route. | [wget.log](evidence/wget.log) |
| Downloaded installer, explicit beta and alternate directory | Installer help worked; `--version v0.9.0-beta.1 --dir "$HOME/bin"` installed that version. Dry run described the asset/destination and uninstall removed it. Block: 3.803s. | [beta.log](evidence/beta.log) |
| `brew install shoemoney/tap/squad` | Installed stable 0.8.0; version/help succeeded. Block: 14.920s. Existing Homebrew printed unrelated tap-trust warnings, but this formula installed. | [brew.log](evidence/brew.log) |
| Source | README's “Source / Locked build, Rust 1.99.1” link targets `docs/install.md#from-source`. The rendered page has no source heading or instructions. I could not follow this route from that destination. The candidate build was possible because the test request supplied its command. | [rendered install page](evidence/browser-install.txt), [build log](evidence/build.log) |

The manual archive block is explicitly Linux x64; the page directs Mac users to the installer instead. I did not pretend that Linux route was supported here. All applicable published-route “you should see” version/checksum/help checks matched. The installer also supplied a release-specific warning, avoiding confusion between the tested candidate and installed stable version.

**Finding I1 — source installation dead end:** README Quick start/Other ways to install promises a linked source route, but the destination lacks it. A newcomer cannot infer the full locked-build/install sequence from that page. No product fix was attempted.

### 2. First run

Route: repository Walkthrough → getting-started, Ready to begin → Make your first saved result.

The real-key boundary was clear: the page requires an OpenRouter key even for free models. `squad setup` opened “1 of 3 · Your OpenRouter key.” I entered no key. Esc opened the quit choices with Continue setup selected; `q` exited with “No setup changes were saved.” The page prepared me for both the key screen and quit confirmation. See [first-setup2.tty](evidence/first-setup2.tty).

For a no-provider continuation, I found the fixture through the modes index and offline-fixture page. With synthetic roster exports, the candidate opened the room after model checks. I followed Build a plan → Tournament → typed “Design a local checklist app for one person.” → Enter → participant selection → Enter for everyone. The guided price review showed a likely and maximum price and the whole-path forecast; Enter continued within the synthetic budget. The contest finished and saved `design-a-local-check-1.md`. The labelled `v` read action opened that file. See [first-room.tty](evidence/first-room.tty), [price capture](evidence/first-price.txt), [reader capture](evidence/first-result.txt), and the [saved result](evidence/first-design-a-local-check-1.md).

The encountered workflow prompts had usable controls: arrows/Enter for the menus, Enter for the brief and participant default, Enter/Esc on price review, and a labelled read action. The terminal also emitted a background-colour fallback notice with F7 details/Esc close; getting-started does not mention that notice, although it did not block progress. The synthetic setup bypasses actual key validation and model-scan choices, so those later wizard screens are not claimed as manually verified here.

**Finding F1 — offline continuation is hard to discover:** getting-started offers no direct offline exercise or fixture link at the key prerequisite. Under this test's no-key rule, I had to leave the walkthrough, enter the modes reference, and then read developer fixture instructions. The real-key requirement itself is accurate; this is a navigation limitation, not a claim that normal free use needs no key.

### 3. Pick a mode

Route: repository Input formats and detailed mode pages → modes index → the three “Open” guides. The result-oriented descriptions made these choices straightforward:

| Personal task | Choice and command shape | Result |
| --- | --- | --- |
| Compare SQLite and PostgreSQL for a one-person offline checklist app | Decide; brief followed by `--` and the two actual newline-separated options | Completed, with the supplied options, rubric, weights, score matrix, sensitivity and evidence. [decide-own.md](evidence/decide-own.md) |
| Find omissions in “ship next week: build UI, store tasks in SQLite, publish a signed Mac binary” | Census; supplied that plan | Paused at “Review the plan”; `/continue` kept it and completed the second pass. Saved gap ledger and discovery estimates. [census-own.md](evidence/census-own.md) |
| Stress a public checklist-sync plan that accepts every request without authentication | Blow it up; fenced target, then `--` and access-abuse focus | Completed and retained a ranked, grounded finding. No exploit was executed. [blow-own.md](evidence/blow-own.md) |

I first ran each guide's exact fixed example, then the personal variants above. Their concise saved outputs are also retained as `decide-saved.md`, `census-saved.md`, and `blow_it_up-saved.md`. I used `/save decide.md`, `/save census.md`, `/save blow_it_up.md`, then separate `*-own.md` filenames for the variants. Files were in the launch working directory as described. [environment.json](evidence/environment.json) records their paths, sizes and hashes; [modes-room.tty](evidence/modes-room.tty) captures the personal runs and saves.

The fixture replies remain synthetic. In particular, the score matrix is not evidence for choosing SQLite in a real project. The documentation warns about fixed responses and quote-sensitive attack contracts, which helped me preserve the attack sentence while varying its context.

**Finding M1 — confirmation default is false for expert use:** the modes index, Before a run, and all three guides, Human pauses, say Enter/y confirms and “Confirm” is preselected. Ordinary expert confirmation actually preselects Cancel. I tested the documented Decide command with three explicit members and a zero synthetic confirmation threshold: the screen said `▶ [N Cancel] · [Y Confirm] · Enter/Esc cancel; Y approves`. Enter produced “Cost preview cancelled. Your request is kept.” [money-expert-price.txt](evidence/money-expert-price.txt), [money-room.tty](evidence/money-room.tty). The code in `app.rs:2471` confirms only the explicit Confirm binding or Enter during `recovery_review`; ordinary Enter cancels. The pricing page correctly explains this exception. A user following only a mode page would unexpectedly cancel their run.

After several runs, a “Switch to expert mode?” nudge appeared. Its labelled choices were sufficient, but the selected guides do not prepare the reader for that extra decision. It did not prevent completion. I also opened `/theme`, previewed the next palette and kept it; the saved theme file contained `dracula`, recorded in environment.json.

### 4. Money

Route: repository Pricing and limits → pricing-and-limits → Measured examples/costs. I answered from those two pages before checking the implementation.

| Question | Documentation-only answer | Code check |
| --- | --- | --- |
| What will my first paid run cost at most? | There is no universal fixed run price. Read that step's maximum, not its likely figure or the historical $0.29/$0.86 examples. Work must fit the remaining session daily budget; the fresh default cap is $150. A capped run can stop partial. This is a local session cap, not an account-wide guarantee across rooms. | `constants.rs:162` sets 150; accounting admission adds known spend, pending reservations and the new amount before permitting work. Supported bounded dispatch is checked before calls. No real provider bill was tested. |
| How do I cap a day's spending? | Launch `SQUAD_DAILY_MAX_USD=5 squad`, then read the effective display because a persisted limit can take precedence. Separate sessions do not constitute one global account cap. | Config reads the setting; `effective_daily_max` can retain persisted settings. The offline prompt displayed $5, with slightly less remaining after synthetic startup usage. |
| What happens when I press Enter at a price prompt? | It follows that screen's selected action. Guided review can start paid work; ordinary expert review normally cancels. Enter never raises the cap or silently switches class. | Guided first-run review proceeded; expert Enter cancelled. `app.rs` distinguishes recovery/guided review from ordinary admission. |
| What happens when free daily allowance runs out? | Free is not unlimited. Exhaustion offers try-later/save-key, paid consent, quit and help. It does not automatically upgrade to paid models. | Wizard quota recognition distinguishes named daily quota evidence from ordinary rate limits. `wizard/unavailable.rs` selects Later first; Paid opens fresh consent. This answer concerns the pricing page's setup explanation, not an independently exercised in-contest quota-resume mechanism. |

The relevant numbered source excerpts are in [source-proof.txt](evidence/source-proof.txt); the $5 configuration check is in [money.log](evidence/money.log). Nothing material to fix in these two pages for the four requested questions. The historical measured dollar figures were not re-created with live providers.

### 5. Coding-agent setup

Route: repository Server, cost authorization and limits → pasteable client configurations → Generic clients; the offline examples supplied the roster-call shape.

I chose the documented generic stdio client, rather than a paid model-backed client. I substituted absolute temporary paths in the private shell wrapper, fixed its working directory, passed a private fixture configuration file and separate room, and made the wrapper executable. A small standard-library client launched that wrapper and exchanged one JSON-RPC object per line. It initialized, sent `notifications/initialized`, listed **13 tools**, then called `squad_roster` with `{}`. The response was successful, contained the fixture members and daily ledger, and the server exited cleanly when stdin closed. The wrapper invocation and every request/response are in [mcp-client.log](evidence/mcp-client.log); [generic-client.py](evidence/generic-client.py) is the executable transcript.

This verifies the generic connection and one read-only tool, not Claude Code, Codex or Cursor UI registration, HTTP, OAuth, or a generation tool. Those were not needed to complete the chosen documented client journey. No source inspection was needed for the protocol connection. Nothing material to fix for this scope.

### 6. Something goes wrong

Route: repository Real error messages and recovery commands → troubleshooting, Start with an offline check and Setup and credentials.

| Caused failure | Screen/command result versus page | Remedy and outcome |
| --- | --- | --- |
| Explicit missing env file | `squad --env-file missing.env doctor` printed `Environment file not found: missing.env.` as documented. | Corrected to the documented null input, `/dev/null`. The missing-file error disappeared. Doctor still correctly failed for the independently absent key. |
| Invalid dotenv syntax | An unterminated quoted value produced `Invalid environment file: ...broken.env, line 1.` as documented. | Removed the invalid line. The syntax error disappeared; the expected missing-key diagnostic remained. No fake successful credential check is claimed. |
| Redirected/noninteractive setup | `squad setup` exited 2, but printed `Full-screen UI unavailable: no interactive TTY. Squad needs an interactive terminal to open the room.` | Ran setup in a 120×36 interactive terminal in the troubleshooting journey's HOME. The key-entry screen opened. Esc then q exited without saving. No key was entered. |

Commands and messages: [trouble.log](evidence/trouble.log). Terminal remedy: [trouble-terminal-remedy.tty](evidence/trouble-terminal-remedy.tty). A fresh missing-key doctor failure was also expected and correctly explained.

**Finding T1 — the quoted noninteractive setup message is unreachable on this path:** troubleshooting promises `Setup requires a terminal. Run ...`. That string exists in `main.rs:400`, but the general noninteractive fullscreen guard at `main.rs:162` runs first. The actual error recommends general room/headless alternatives. The remedy still works, so this is a mismatch in a page explicitly promising relevant exact messages, rather than a failed recovery.

### 7. Find things

The replay started at the proposed repository page and was timed separately. [browser-timings.json](evidence/browser-timings.json) and `find-*.json` retain its measurements and rendered answers.

| Item | Where I found it | Outcome |
| --- | --- | --- |
| Resume | README Quick start and Sessions disclosure | `squad -r` resumes newest; `squad -r <id>` is in command help. Actual `-r` reopened the completed fixture room. |
| Saved files | README Quick start → Sessions and saved files | Platform data roots and database layout are explicit. The actual reader shows its filename; `/save <path>` works. The test found result files in the launch directory, matching the mode guides. |
| Planned next versus an idea | README Roadmap → full roadmap | Next: Linux ARM64/static builds and plain interactive mode, already built/in verification, no dates. Exploring: OpenRouter sign-in, explicitly uncommitted. The distinctions were clear. |
| Theme | README Themes disclosure showed a recording and `squad theme`; repository file listing → THEMES.md supplied the actual change controls | `/theme`, arrows to preview, Enter to keep, Esc to restore. Verified with a saved Dracula selection. The task could be completed, but the disclosure has no prose link to this reference. |
| Rename or delete | Mode index's session-management link | GitHub 404. No working instruction found. Source/help inspection confirmed this candidate's `sessions` command lists sessions and has no rename/delete subcommands. |

**Finding S1 — references promise unavailable session-management behavior:** the modes index says rename does not rewrite documents and deletion retires a database while retaining the ledger. The three selected mode pages also refer to rename/delete controls and link `docs/session-management.md`. That file is absent on the proposed branch. `squad sessions rename example renamed` fails with “unexpected argument 'rename'.” This is not merely a stale URL: the inspected command's source declares listing options, without those subcommands. Evidence: [session404.png](evidence/session404.png), [browser-sessions-error.txt](evidence/browser-sessions-error.txt), [find.log](evidence/find.log), [session-args-proof.txt](evidence/session-args-proof.txt), and [session-source-search.txt](evidence/session-source-search.txt). I did not remove a live database to improvise deletion.

## False statements, usability, and pictures

The proven code/document mismatches are **M1** (ordinary expert Enter confirms), **T1** (the quoted setup diagnostic on redirected setup), and **S1** (session rename/delete behavior presented as available in this candidate). Each has runtime output and source corroboration above. **I1** is a broken installation destination, rather than a false runtime claim.

True but harder-to-use material: the first-run key prerequisite is honest, but offers no adjacent offline exercise; external-target fixture use requires assembling several developer pages and, here, source assistance; theme controls are well explained in THEMES.md but poorly linked from the prominent Themes disclosure. The result-path instructions were accurate, though the terminal's friendly “in this session's folder” wording was less precise than the observed working-directory location.

All **18 diagrams** on the pages read rendered after scrolling and waiting: three README diagrams, three roadmap diagrams, and one each in installation, getting-started, the three chosen mode guides, pricing, MCP, MCP clients, MCP fixture examples, offline fixture, offline command examples and themes. Captures are `*-diagram*.png` and `diagram1.png`–`diagram3.png`. None was judged broken from its initial blank loading space. Several tall flows require substantial scrolling at 1280×800. The README's roadmap boxes mostly repeat Shipped/Now/Next/Later; the adjacent table carries the useful details. The theme precedence flow also becomes small at this width. These are limited usefulness observations, not rendering failures.

The README hero, setup and chain GIFs loaded with nonzero natural dimensions after scrolling and waiting; dimensions are in browser-timings.json. Their synthetic-fixture labels help prevent mistaking them for live price/quality evidence. I did not audit every animation frame or every historical collapsed recording.

What worked well:

- Stable versus beta versus candidate warnings accurately predicted the installed versions.
- Supported published installers provided checksums, concrete paths and successful version/help checks.
- Mode summaries led directly to sensible choices; Census clearly documented its human pause.
- Saves produced inspectable, labelled Markdown with the described mode-specific evidence.
- Pricing distinguishes forecasts, maximum bounds, reservations, actual spend and pending charges, and explains the Enter exception correctly.
- Generic stdio setup worked with absolute paths and no real credential.
- Troubleshooting remedies handled the selected offline failures, and the roadmap distinguishes commitments from ideas.

## Completion and cleanup

The browser tab, fixture process, temporary homes, external build folder and temporary analysis environment were removed. The Homebrew package and tap introduced by this test were removed. [cleanup.json](evidence/cleanup.json) records the checks; no project implementation or documentation page was edited. Only this report and its evidence were added.

The observations and saved artifacts are reviewable, but full compliance with the requested offline-only test is **unverified** because of the disclosed endpoint-export mistake. Timing should likewise be read with the interleaving/replay limits above.
