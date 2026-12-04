The journal carries the person's text or other content: a palette error can contain the full contest question, so the “only structural identifiers” claim is false.

## Every field (question 3)

All evidence below is at `0dd4b95f5daa056b899ea27b00b6c35d39b1383c`, the fetched `origin/release-1.0.0`. Paths beginning `tui/` mean `crates/squad-tui/src/`; `cli/` means `crates/squad-cli/src/`. Line numbers refer to that commit, not the clone's working tree. “Fixed” includes a choice among code-defined identifiers. Optional values serialize as null. Object rows describe containers; their children are listed separately.

| Field | Kind and exact source | Evidence |
| --- | --- | --- |
| `process_id` | Number: operating-system process ID | tui/review_state.rs:184 |
| `elapsed_ns` | Number: monotonic elapsed nanoseconds since this process successfully opened its state channel; not a wall-clock timestamp | tui/review_state.rs:172,184 |
| `state` (state journal) | Object: complete snapshot, or smaller setup object | tui/review_state.rs:123,143,151,185 |
| `input_origin` | Fixed surface identifier captured before handling an event, or null for loop/setup observations; does not contain the key or pasted text | tui/app.rs:1940-1945; tui/review_state.rs:11-35,144,152,185 |
| `draw` (frame journal) | Number: cumulative completed terminal draws, `app.draws` | tui/event_loop.rs:370-372; tui/review_state.rs:202 |
| `elapsed_us` (frame journal) | Number: elapsed microseconds from the start of the frame branch until after terminal draw and bookkeeping; not inter-frame time or session age | tui/event_loop.rs:351-372; tui/review_state.rs:202 |
| `state` (frame journal) | Fixed snapshot `id` string | tui/review_state.rs:202 |
| `structural_state` (frame journal) | Object: the same complete room snapshot, including the unsafe palette field below | tui/review_state.rs:199-202 |
| `schema` | Number: constant 1, in room/setup snapshots | tui/review_state.rs:84,143,151 |
| `id` | Fixed screen identifier chosen by branches; setup callers supply literal identifiers | tui/review_state.rs:38-68,143,151; call-site inventory below |
| `surface` | Fixed identifier: quit-confirmation, help, palette, theme, models, cancellation, wizard, reader, decision, search, composer; setup uses setup | tui/review_state.rs:11-35,84,143,151 |
| `mode` | Fixed mode token in current production flows, stored as a String in guided Input/Participants; null elsewhere. Not a model name | tui/review_state.rs:54-55,84; tui/guided.rs:37-42,487-491 |
| `selected` | Number: room guided-menu selection; setup gets 0, menu selection, or picker selection | tui/review_state.rs:85,143,151; setup inventory below |
| `action` | Fixed serialized unit-enum variant from the selected result-menu option, or null | tui/review_state.rs:70-75,85; tui/now_what.rs:17-40 |
| `help` | Object or null: help overlay snapshot | tui/review_state.rs:69,85,104-113,143 |
| `help.topic` | Fixed topic ID from display_context and the static help registry | tui/review_state.rs:107; tui/help/mod.rs:20-33 |
| `help.origin` | Fixed topic ID from opened_from and the same registry | tui/review_state.rs:107; tui/widgets/help.rs:70-73 |
| `help.index` | Boolean: HelpState.index_open | tui/review_state.rs:107 |
| `help.filtering` | Boolean: HelpState.filtering | tui/review_state.rs:108 |
| `help.globals` | Boolean: HelpState.globals | tui/review_state.rs:108 |
| `help.selected` | Number: HelpState.selected | tui/review_state.rs:109 |
| `help.scroll` | Number: HelpState.scroll | tui/review_state.rs:109 |
| `help.filter_length` | Number: Unicode character count of person's help filter, not filter text | tui/review_state.rs:110 |
| `input_length` | Number: room composer character count; setup key/key-check records API-key character count; destination records typed path character count; other setup callers pass 0 | tui/review_state.rs:86,143; cli/wizard.rs:719,834; cli/wizard/setup_destination.rs:279 |
| `cursor` | Number: composer cursor offset, directly from InputState.cursor | tui/review_state.rs:86; tui/widgets/input.rs:132-134 |
| `awaiting_ack` | Boolean: app.awaiting_ack | tui/review_state.rs:86 |
| `pending_human` | Boolean: whether help::pending_human finds a current pending human step; no human-step text copied | tui/review_state.rs:86; tui/help/mod.rs:822-824; tui/session.rs:910-932 |
| `pending_pick` | Boolean: session.pick is present | tui/review_state.rs:86 |
| `patch_running` | Boolean: help::patch_running checks pending patch/reply and committed work/trigger events | tui/review_state.rs:86; tui/help/mod.rs:626-652 |
| `focus_input` | Boolean: app.focus_input | tui/review_state.rs:86 |
| `completion_open` | Boolean: app.completion_open | tui/review_state.rs:86 |
| `completion_selected` | Number: app.completion.selected; no completion label copied | tui/review_state.rs:86 |
| `message_focus` | Generated structural identifier: optional EventId, serialized UUIDv7 string. It is neither a fixed code label nor person/model text | tui/review_state.rs:86; tui/app.rs:103; crates/squad-protocol/src/identities.rs:5-49 |
| `action_menu` | Boolean: app.action_menu | tui/review_state.rs:86; tui/app.rs:105 |
| `search_current` | Number or null: current search-match index | tui/review_state.rs:86; tui/search.rs:44 |
| `search_matches` | Number: count of matches, not search or matching text | tui/review_state.rs:86 |
| `transcript_follow` | Boolean: session.transcript.follow | tui/review_state.rs:86 |
| `export_open` | Boolean: export-path editor is present; no path copied | tui/review_state.rs:87 |
| `menu_selected` | Number or null: result-menu selected index | tui/review_state.rs:88 |
| `palette_selected` | Number or null: palette selected index | tui/review_state.rs:89 |
| `palette_entry` | Object or null: currently selected entry after query filtering | tui/review_state.rs:76-83,90; tui/palette.rs:386-407 |
| `palette_entry.title` | Code-defined text, sometimes formatted with a person's numeric setting: binding description, Themes, Sessions, slash command, Start $mode, tournament shortcut, Set variable (now value, min–max), or Help: topic title | tui/review_state.rs:81; tui/palette.rs:253-367 |
| `palette_entry.key` | Fixed binding/command string or empty string | tui/review_state.rs:81; tui/palette.rs:264-369 |
| `palette_entry.unavailable` | **Potential person/model material:** optional String. Usually fixed prose, but /save copies save::plan's error, which interpolates the complete prompt | tui/review_state.rs:82; tui/palette.rs:302-310; tui/save.rs:172-238,261-267 |
| `palette_entry.effect` | Fixed label: inserts for Insert, runs otherwise; Local/Insert String payloads are not serialized | tui/review_state.rs:82; tui/palette.rs:12-27 |
| `palette_filter_length` | Number or null: character count of person's palette query | tui/review_state.rs:91 |
| `theme_selected` | Number or null: theme-menu selected index | tui/review_state.rs:92 |
| `reader_scroll` | Number: now_what.read_scroll | tui/review_state.rs:93 |
| `status_scroll` | Number: app.status_scroll | tui/review_state.rs:93 |
| `transcript_top` | Number: composed.top | tui/review_state.rs:94 |
| `message_focused` | Boolean: msg_focus is present | tui/review_state.rs:94 |
| `participant_selected` | Number: composed.participants.focused; no participant/model label | tui/review_state.rs:95; tui/widgets/participants.rs:361-362 |
| `recovery_menu` | Boolean: recovery_menu_view is present | tui/review_state.rs:96 |
| `readiness_pending` | Boolean: readiness_admission.pending is present | tui/review_state.rs:97 |
| `stop_confirmation` | Boolean: stop_confirmation is present | tui/review_state.rs:98 |
| `quit` | Boolean: app.quit | tui/review_state.rs:99 |
| `error` | Boolean: last_error is present, not the error text | tui/review_state.rs:99 |
| `saving` | Boolean: now_what.saving | tui/review_state.rs:100 |
| `save_failed` | Boolean: retry_save is present | tui/review_state.rs:100 |
| `outcome` | Fixed lifecycle label or null: Running, waiting for you, Complete, Complete with open items, Complete · unjudged, Failed, Stopped, Cancelled, Superseded | tui/review_state.rs:101; tui/session.rs:251-274 |
| `checked` (setup) | Array of booleans: model-picker checkbox states, or empty array | tui/review_state.rs:143; cli/wizard.rs:1525 |
| `problem` (setup) | Boolean: caller's problem indicator, not problem/error text | tui/review_state.rs:143,151; setup inventory below |
| `help_open` (setup) | Boolean: help presence; quit caller passes false | tui/review_state.rs:143,151; cli/wizard.rs:253 |

### Content path and String/format tracing

The concrete leak requires no change to the code: end a contest without a partial result, open the palette, and select its `/save` entry (filtering to `/save` is sufficient). `save::plan` chooses the newest ended/picked contest (tui/save.rs:127-135), obtains its prompt, and, when `partial && !has_partial`, returns `format!("No partial {} result is available for ‘{}’. Try /export {} to inspect this contest.", mode_name(kind), prompt, mode_name(kind))` (261-267). Palette construction copies that Err into `Entry.unavailable` (tui/palette.rs:302-310). The final pending-request block can replace it with fixed prose (374-378), but does not do so in an ordinary idle ended contest. `selected_entry` chooses it (406-407), and snapshot copies it verbatim (tui/review_state.rs:76-82). Frame logging includes the same snapshot (199-202). JSON escaping preserves content; it does not redact it.

Every prompt source feeding that error is visible in tui/save.rs:172-238: contest setup settings; preflight settings; Crosscheck plan.to_string(); debate setup topic_text or stored topic; tournament prompt; Census plan text; Probe observation; Grill focus; Survey question; a Selection question-message record's content; or the earliest person's record for the contest. Only the final fallback is the fixed mode name. Settings keys selected at 160-170 include criterion, brief, decision, ourSide, spec, target, endResult, prompt and question. `.to_owned()`, `.clone()` and `.to_string()` preserve that material. The other error in this function is fixed prose (311-313); successful SaveJob fields and the answer-formatting at 276 do not themselves enter this error channel.

Consequently:

- **Question/material text: yes**, through the error above. A current unsent draft is otherwise represented only by its length and cursor. A previous submission can still be copied from session records.
- **A model reply: no direct serialization of the reply/answers fields**, but model material reused as a question/plan, copied into a subsequent prompt, or present in the prompt sources above can pass through the same error unchanged; this channel does not enforce an origin or content restriction.
- **Search, draft, session name, path/directory name, typed model name, API key or a substring: no dedicated raw field for these**, but any of these strings included in a submitted question/material can enter that quoted error. There is no redaction, including for secret-looking text. This is a content channel, not a promise that those categories can never appear.
- **Dedicated API-key editor and destination editor:** only lengths enter, not characters (cli/wizard.rs:715-722,830-837; cli/wizard/setup_destination.rs:275-282). API-key length is still information about the key. Help/palette queries also disclose lengths, selections and timing, not their raw characters.
- **Error quoting content: yes**, the `/save` error is the demonstrated path; ordinary session.last_error and setup problem strings are reduced to booleans.

The other Strings were traced too. Guided mode originates in the fixed typeahead inventory (tui/typeahead.rs:8-47,234-247; tui/guided.rs:37-42,487-491), survives Input→Participants and back (517,592,392-395), is retained in admission_origin (536-537,602), and is restored without mixing in material (369-382; tui/app.rs:1018-1025; tui/room_adapter.rs:353,385; tui/recovery.rs:403,430). Screen's separate material String is ignored by snapshot. These public String fields are not type-enforced allowlists, however; a future producer could violate that assumption.

For palette titles, binding.description and key are static strings (tui/help/bindings.rs:48-64). Slash command names come from the constant inventory; mode names from Verb::NAMES. `format!("Start ${name} …")` uses that fixed name (tui/palette.rs:319-330). `format!("Set {name} (now {}, {}–{})", ...)` uses a fixed variable name and numeric current/default/min/max values (343-357), so it discloses a setting value, not arbitrary typed text. `format!("Help: {}", topic.title)` uses a static topic title (364-367; tui/help/mod.rs:20-33). The description format at palette.rs:293 and insertion formats at 300,330,360 are not copied; only effect.label() is copied. All other unavailable assignments in palette construction (63-251,285-288,311-333,374-378) use fixed reasons, including palette_insert_blocked's two literals (441-448). Palette query, notice and description are not journal fields. Help IDs are static; help filter text and notice are not copied (tui/review_state.rs:104-113).

## 1. Runtime switch and disabled behavior

The Cargo feature must be present for output. `SQUAD_REVIEW_STATE` supplies the state-journal pathname (tui/review_state.rs:156-175). Independently, `SQUAD_REVIEW_FRAMES` supplies the frame-journal pathname (207-221). They are environment variables containing paths, not booleans: values such as `0` or `false` name files. An empty value attempts an empty path and fails. There is no journal CLI flag or configuration-file switch in the searched crate code. Each variable is consulted lazily once per channel with OnceLock; absent or failed-open channels remain disabled for the process, even if the environment or filesystem subsequently changes.

With both variables absent, these channels create no file and open no pathname. However, the feature-enabled state observer builds the complete snapshot **before** checking the channel (122-123,156-176): it allocates JSON, counts composer/help/palette characters, computes state predicates, and, if a palette is open, filters/ranks its entries to find the selection. This happens at the event-loop head (tui/event_loop.rs:318-320) and after normally handled events (tui/app.rs:1940-1945), not just after a screen change. pending_human can examine current contest state; patch_running can scan events (tui/help/mod.rs:626-652). Setup constructs JSON before record checks the environment (141-145), and caller-side key/path counts happen even before observe_setup checks the feature. Thus “only one cheap check while off” is false.

The frame function does avoid snapshot construction when its variable is absent: after first initialization it checks the cached optional file (tui/review_state.rs:210-225). Without the Cargo feature, room observations are compiled out, record returns immediately, frame is a no-op, and observe_setup skips JSON; unconditional setup argument calculations still execute. The module itself is publicly declared without cfg (tui/lib.rs:54). CLI's feature forwards to TUI; its dev-dependency also enables TUI review-state (crates/squad-cli/Cargo.toml:25,56-62).

Separate from logging, `SQUAD_REVIEW_FAULT=after-init` panics from observe even with both journal variables absent (tui/review_state.rs:124-129). This is another reason “off” is not completely inert when the feature is compiled.

Complete production setup-call inventory: cli/wizard.rs:253 setup.quit (menu.selected, false problem/help); 715 setup.key (key_help, 0, key length, problem tone, empty checks); 830 setup.key-check (checking_help, 0, key length, false, empty checks); 1002 setup.consent (scan_help, zeros, false, empty checks); 1154 setup.scan (scan_help, zeros, false, empty checks); 1519 setup.picker (picker_help, picker.selected, zero length, no-ready-models flag, picker.checked). cli/wizard/setup_destination.rs:275 supplies setup.destination, help, menu.selected, file length, problem nonempty, empty checks. cli/wizard/unavailable.rs:82 supplies setup.unavailable, help, menu.selected, zero length, true problem, empty checks. No displayed key, status, price, judge notice, destination title or model label is passed by these calls.

## 2. Destination, permissions and failure

Both destinations are exactly the supplied OS path, opened in the process's filesystem context. Relative paths use its current directory; no private directory is chosen, parent directories are not created, and `~` is not expanded by this code. Both use OpenOptions.create(true).append(true), not truncate (tui/review_state.rs:161-169,212-220). Existing data is retained and JSON is appended, without checking the previous format or adding a separator before an existing unfinished line. Either variable can name an existing unrelated file, and both can name the same file, mixing the two record shapes. No regular-file, symlink, ownership, collision or size check is present; a symlink is followed under normal open semantics, and a special file can block.

On Unix, newly created files request mode 0600, subject to umask (164-167,215-218). This does not tighten permissions of an existing file. There is no corresponding private-permission setup on non-Unix platforms, where inherited/default access rules apply. It does not protect against another process with the same account or concurrent writers.

Open failure is silently cached as no channel (`.ok()?` / `.ok().map(...)`, 169,220). Lock failure silently skips output (177-179,222-224). Serialization/write errors are discarded (186,225); normal app execution continues, with no journal error feedback. State.previous advances before writing (183), so a failed unchanged state may not be retried. write_all can leave an incomplete line on failure (191-194). There is no explicit flush/sync or durability guarantee. A slow/blocking open or write can stall the UI despite errors being ignored; “keeps working” applies to returned I/O errors, not every possible destination.

## 4. Frame timing and growth

Each successful terminal draw increments app.draws then calls frame (tui/event_loop.rs:351-372). The frame line contains draw, elapsed_us, state ID and the **full snapshot**, including the leaking palette error (tui/review_state.rs:198-225). It contains no PID or journal elapsed_ns. Sampling occurs after rendering, so it includes renderer-updated scroll positions. Every completed frame is written, with no state deduplication, sampling, cap, rotation or retention period.

Growth is unbounded over continued use. For average serialized line size B bytes including newline and F actual draws/second, frame storage per hour is **3600 × F × B bytes**. As arithmetic examples, 1,000-byte lines at 1 draw/second mean 3.6 MB/hour; at 60 draws/second, 216 MB/hour. These are examples, not measured line sizes or a fixed rate. Full snapshots make lines substantial, and the unbounded content string prevents a small fixed line-size guarantee. Idle rooms need no redraw timer (tui/event_loop.rs:23-36); ordinary animation pacing is about 60 Hz (22), but dirty input bypasses that pacing (38-47), so 60 Hz is not a universal upper bound. Actual size depends on activity and content.

The state journal also grows without a cap. It suppresses identical snapshots only when input_origin is null (tui/review_state.rs:180-186); every normal event observation carrying an origin can append even when nothing changed. Therefore it is not strictly “one line per screen change.” Its clock starts when its file opens; elapsed_ns records observation age, while frame elapsed_us records frame work duration. Neither numeric field is a buffer that accumulates records in memory; file append is the unbounded resource.

## 5. Effects on app behavior

Logging does not intentionally alter key dispatch or set dirty/redraw flags: app.handle captures a surface, runs the same handler, then observes (tui/app.rs:1940-1945); loop observation is read-only (tui/event_loop.rs:319-320); frame observation follows a draw already selected by the scheduler (370-372). It does not itself request extra frames.

It does add synchronous work and I/O on the UI path, so timing changes. Frame logging is between started and the later `fx.observe_frame` sample, so journal work is included in the duration passed to the effects system (tui/event_loop.rs:351,372-373), although the elapsed_us value passed into frame excludes its own logging cost. Disabled state logging still adds the work described in answer 1. With the fault variable set it deliberately panics, unrelated to journal activation (tui/review_state.rs:124-129). With CLI review-state and the MCP admission-error variable set it deliberately returns an error after admission (answer 6). Thus an unconditional claim of no behavior/timing changes is false.

## 6. Other feature-gated behavior

Across all crates, the only production feature branch outside the module and journal call-site wrappers is cli/mcp/backend/modes.rs:591-597: any present `SQUAD_REVIEW_MCP_ADMISSION_ERROR` returns UNAVAILABLE / “Could not read tournament history.” after ContestConfirm and cleanup.plan = None (582-590). This is a fault-injection hook, not telemetry. It must not ride along in a released diagnostic feature.

The other matches are wrappers in tui/app.rs:1940,1944; tui/event_loop.rs:319; cli/wizard.rs:252; the module's own feature branches at tui/review_state.rs:124,141,157,197,208,228; and the feature-gated fault test block in crates/squad-cli/tests/mcp.rs:2863-2907. Cargo definitions are crates/squad-tui/Cargo.toml:11 and crates/squad-cli/Cargo.toml:25,62. Test snapshot calls in crates/squad-tui/tests/help_coverage.rs:3498,3500,3511 are ungated. No other `review_state::` or `feature = "review-state"` match was found in crates.

## 7. Changes needed before an always-compiled, off-by-default diagnostic

These are proposed changes only; no repository files were edited.

- **tui/review_state.rs:76-82:** replace palette title/unavailable prose with stable entry/reason identifiers and, if useful, an unavailable boolean, so no display String or quoted prompt can enter either journal.
- **tui/review_state.rs:54-55; tui/guided.rs:48-49:** serialize mode through a closed enum/allowlist instead of trusting arbitrary String values, so future callers cannot break the structural-only rule.
- **tui/review_state.rs:122-123,141-145,149-153:** check cached runtime activation before building any snapshot/JSON, and make setup observations lazy enough that key/path counts are not evaluated while off.
- **cli/wizard.rs:715,830; cli/wizard/setup_destination.rs:275:** remove secret-editor length from diagnostics (or explicitly define and justify that metadata policy), and put all setup argument work behind the same runtime activation guard.
- **tui/app.rs:1940-1945; tui/event_loop.rs:319-320; cli/wizard.rs:252-253; tui/review_state.rs:141,157,197,208,228:** remove telemetry's Cargo-only gating consistently when making it always compiled, retaining the early runtime guard and keeping the two output channels independently off by default.
- **tui/review_state.rs:124-129:** remove or isolate the synthetic panic under a separate development-only fault feature that release diagnostics do not enable.
- **cli/mcp/backend/modes.rs:591-597; crates/squad-cli/tests/mcp.rs:2863:** move the MCP admission-failure hook and its test behind a separate development-only fault feature, so compiling diagnostics cannot activate post-admission failure behavior.
- **tui/review_state.rs:162-169,213-220:** create fresh private regular files without following symlinks or appending to unrelated existing targets, or explicitly validate ownership, permissions and format before allowing a documented append mode.
- **tui/review_state.rs:180-186,222-225:** impose a byte/time budget or rotation policy on both journals and sample frame timings, preventing unbounded disk use.
- **tui/review_state.rs:169,183-186,220-225:** disable a failed channel after a write failure and use bounded nonblocking delivery, keeping slow/full destinations out of the UI critical path and avoiding repeated partial output.
- **tui/event_loop.rs:372-373:** keep journal work outside the duration supplied to the effects system, so diagnostic storage latency does not become part of its frame-cost observation.
- **tui/review_state.rs:266-311:** add meaningful coverage for the ended-contest `/save` palette leak, off-mode snapshot avoidance, private destination handling and log limits; existing tests only exclude a few sentinels and were read, not run.

## What I read and did not read

I created ~/squad-review16, used the newest existing clone by directory modification time (~/squad-review7/repo), fetched origin with prune, and confirmed origin/release-1.0.0 resolves to the requested full commit. All code reads used git show/git grep against that commit. I read all 312 lines of tui/review_state.rs, including its tests, and every production/test call or feature-gated block returned by the required searches, with surrounding code. I traced all copied string fields through palette construction, save::plan, guided mode creation/restoration, help registry types, Action serialization, LifecycleStatus labels and EventId representation. The field table also records the generated UUID and numeric setting value, which are not literally fixed screen IDs.

I did not read every line of the large app, event_loop, wizard, modes, help, session, protocol, test or supporting files; I read the cited call sites, branches, field definitions and producer ranges. I did not audit every upstream producer of contest/session material or third-party library implementation, inspect real sessions/settings, read any .env contents, print/copy any API key, build, invoke cargo, run tests, edit repository files or push. File-size figures are arithmetic estimates, not runtime measurements. This is a source audit of the specified commit, not a claim about a produced release binary or subsequent commits.
