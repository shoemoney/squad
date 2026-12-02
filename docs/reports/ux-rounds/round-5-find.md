# Squad UX round 5 — discoverability and help accuracy

Reviewed candidate `a71341157e03e607f5e414b2144ac48af3bfea3a` on dev3, 2026-11-30, using the offline provider and a private X11 xterm/private tmux server. Scope: finding features and trusting their in-app instructions. These are independent scores for this candidate, not comparisons with previous scores.

## Scores

**Discoverability: 9/10.** The [first screen](round-5-evidence/find/first-wide.txt) teaches addressing, all 18 modes, help, the palette and exit; the [compact screen](round-5-evidence/find/idle-80.txt) preserves that route. Daily users can [search displayed key names in the palette](round-5-evidence/find/palette-ctrl-l.txt), and [help search finds Ctrl+Z](round-5-evidence/find/help-search-ctrl-z.txt); the missing export-scope list in finding 1 still makes the command reference incomplete, preventing a ten.

**Help accuracy: 8/10.** [Running Forecast](round-5-evidence/find/running-forecast-help.txt), [Debug's human answer](round-5-evidence/find/debug-context.txt), [Readback's continuation consequence](round-5-evidence/find/readback-human-help.txt), and [401 recovery](round-5-evidence/find/auth-401-help-80.txt) give usable, state-specific instructions. The tested [bare Survey export succeeds](round-5-evidence/find/export-survey-success.txt), but the dangling scope reference, progress language during a required pick, and malformed help-command syntax below keep this below nine: a user should not have to resolve contradictions in the help itself.

## Findings, most serious first

### 1. Commands promises an export-scope list that is absent — confuses; not a wall

Opened F1, searched `commands`, opened the topic, then paged to its end. It says `/export <scope> [contestId] (see scopes below)`, but the [complete 18-line topic](round-5-evidence/find/commands-confirmed.txt) ends after `/accept` and global-key navigation; [paging](round-5-evidence/find/commands-confirmed-bottom.txt) adds no scopes. Expected the accepted scope names there, or an explicit link to a topic that lists them.

The [Export destination topic](round-5-evidence/find/topic-18.txt) explains `room` and a bare `debate`, and individual mode topics teach their own export command, so users can recover inside the app. That requires piecing together separate topics instead of following the promised reference. This affects feature discovery as well as accuracy; it is one finding, not two defects.

### 2. Help describes a participant-pick pause as progressing work — confuses; not a wall

Inserted and submitted the Debate and Grill help examples, waited for candidates, then opened F1. Both [Debate](round-5-evidence/find/debate-context.txt) and [Grill](round-5-evidence/find/grill-context.txt) show `Now running: Participant selection · AWAITING_PICK` followed by `Work is progressing; /stop stops active work.` Expected “Waiting for you” and the required number of picks, matching the [room's explicit Choose 2 instruction](round-5-evidence/find/debate-after-send.txt).

The same help eventually says to type eligible `@names`, so this is not a dead end; [choosing two completes Debate](round-5-evidence/find/debate-after-followup.txt). The first answer nevertheless invites passive waiting at exactly the point where work cannot advance without the user.

### 3. Commands mixes prose into the `/help` syntax — cosmetic; not a wall

The same [Commands reference](round-5-evidence/find/commands-confirmed.txt) prints `/help Open context help [topic]` under “Supported room commands and their syntax.” Expected `/help [topic]` with the description separated, as it is for normal command-reference entries. The actually typed [`/help commands` opens the topic](round-5-evidence/find/help-command-after-enter.txt), so this is a reference-format defect rather than a broken command.

No unrecoverable wall was demonstrated in these reviewed paths.

## All 18 mode references against the real app

For every row, opened the named mode through F1 search, captured its reference, pressed Enter to insert its example as a draft, then submitted it in a fresh offline room. The table records the resulting UI, not a claim that every intermediate engine stage or every optional parameter was exercised. The overview descriptions matched the observed kind of result in the successful runs; fixture errors below are not charged as help inaccuracies.

| Mode | In-app reference | Observed behavior / evidence |
|---|---|---|
| `debate` | [Help](round-5-evidence/find/debate-reference.txt) | [Pick two after independent answers; judged verdict and complete result](round-5-evidence/find/debate-after-followup.txt) |
| `tournament` | [Help](round-5-evidence/find/tournament-reference.txt) | [Champion and ordered placements](round-5-evidence/find/tournament-after-send.txt) |
| `grill` | [Help](round-5-evidence/find/grill-reference.txt) | [Pick one after answers; revised plan after questioning](round-5-evidence/find/grill-after-followup.txt) |
| `census` | [Help](round-5-evidence/find/census-reference.txt) | [Refinement report; completed with missing Perplexity contributions disclosed](round-5-evidence/find/census-after-followup.txt) |
| `survey` | [Help](round-5-evidence/find/survey-reference.txt) | [Claim map with consensus](round-5-evidence/find/survey-after-followup.txt) |
| `probe` | [Help](round-5-evidence/find/probe-reference.txt) | [Hypotheses, tests and decision report](round-5-evidence/find/probe-after-followup.txt) |
| `forge` | [Help](round-5-evidence/find/forge-reference.txt) | [Completed revised announcement/report](round-5-evidence/find/forge-after-followup.txt) |
| `forecast` | [Help](round-5-evidence/find/forecast-reference.txt) | [Pooled forecast report](round-5-evidence/find/forecast-after-followup.txt) |
| `decide` | [Help](round-5-evidence/find/decide-reference.txt) | [Options, weighted rubric and winner](round-5-evidence/find/decide-after-followup.txt) |
| `negotiate` | [Help](round-5-evidence/find/negotiate-reference.txt) | [Negotiation result and agreement report](round-5-evidence/find/negotiate-after-followup.txt) |
| `blow_it_up` | [Help](round-5-evidence/find/blow_it_up-reference.txt) | [Attack/survivor report](round-5-evidence/find/blow_it_up-after-followup.txt) |
| `readback` | [Help](round-5-evidence/find/readback-reference.txt) | [Short help example reaches invalid-output recovery; documented fixture input reaches human review, then completes with OPEN items after /continue](round-5-evidence/find/readback-continued.txt) |
| `debug` | [Help](round-5-evidence/find/debug-reference.txt) | [Human test prompt; /answer produces completed diagnosis/report](round-5-evidence/find/debug-after-followup.txt) |
| `bass_ackwards_prd` | [Help](round-5-evidence/find/bass_ackwards_prd-reference.txt) | [Example triggers fixture panic; cannot validate its later stages](round-5-evidence/find/prd-fixture-panic.txt) |
| `crosscheck` | [Help](round-5-evidence/find/crosscheck-reference.txt) | [Audit report completes](round-5-evidence/find/crosscheck-after-followup.txt) |
| `trace` | [Help](round-5-evidence/find/trace-reference.txt) | [Claims/source report completes](round-5-evidence/find/trace-after-followup.txt) |
| `rank` | [Help](round-5-evidence/find/rank-reference.txt) | [Ordered comparison result completes](round-5-evidence/find/rank-after-followup.txt) |
| `tune` | [Help](round-5-evidence/find/tune-reference.txt) | [Example admitted, then provider-error recovery; cannot validate evolution result](round-5-evidence/find/tune-context.txt) |

For Readback, the [failed short example](round-5-evidence/find/readback-context.txt) is explicitly separated from the [human-review help using fixture-compatible input](round-5-evidence/find/readback-human-help.txt). The latter correctly says that `/continue` leaves unanswered entries OPEN, and that is the [observed terminal result](round-5-evidence/find/readback-continued.txt).

## Additional coverage and evidence method

- [All-topic index traversal](round-5-evidence/find/index-first.txt): `topic-01.txt` through `topic-48.txt`, with matching `-bottom.txt` pages, capture the 48 indexed topics. These are reference captures, not execution proof for every instruction they contain.
- Actual xterm screenshots at [140 columns](round-5-evidence/find/help-wide.png) and [80 columns](round-5-evidence/find/help-small-tmux.png) accompany real pane captures. Compact help includes a scroll position and “PgDn more”; the reviewed [Models help](round-5-evidence/find/models-help-80.txt), [diagnostics help](round-5-evidence/find/diagnostics-help-80.txt), and [grid-without-result guidance](round-5-evidence/find/grid-help-80.txt) give routes back or explain the prerequisite.
- Confirmed [preflight help](round-5-evidence/find/preflight-help.txt), then in a separate attempt used its `y` instruction and saw [running Forecast help](round-5-evidence/find/running-forecast-help.txt). [Two Esc presses](round-5-evidence/find/active-stopped.txt) stopped active work; [post-stop help](round-5-evidence/find/active-stopped-help.txt) explained the remaining accounting reserve.
- [Malformed Rank recovery](round-5-evidence/find/malformed-rank-help.txt) instructs rerunning the contest. Sampled ordinary-reply recovery help for [401](round-5-evidence/find/auth-401-help-80.txt), [429](round-5-evidence/find/rate-429-help-80.txt), [500](round-5-evidence/find/server-500-help-80.txt), [partial stream](round-5-evidence/find/partial-stream-help-80.txt), [one offline member](round-5-evidence/find/one-member-offline-help-80.txt), and [unsettled accounting](round-5-evidence/find/accounting-timeout-help-80.txt). This checks instructions presented after failure, not successful retry recovery.
- [Ctrl+Z's notice](round-5-evidence/find/suspend-confirmed.txt) matches the [composer reference](round-5-evidence/find/topic-11-bottom.txt). [Ctrl+L palette aliases](round-5-evidence/find/palette-c-l.txt) resolve, and [running its palette entry](round-5-evidence/find/palette-redraw-ran.txt) returns to the room.

[Environment/build record](round-5-evidence/find/environment.txt): memory checked before one prescribed four-job debug build, which succeeded in 1m17s. No suite, release build, product edits, real provider calls or real `.env` reads. Subsequent fixture launches used `--run` against that build; isolated fixture credentials, HOME/data and `/dev/null` env-file were supplied by the launcher.

[actions.jsonl](round-5-evidence/find/actions.jsonl) records exact text, tmux keys, X11 attempts, captures and sizes. Helper-script snapshots accompany it. Pilot attempts include commands intercepted by completion, a failed window-reset attempt and overlapping terminal setup at the end of one pilot; only the explicitly linked, state-confirmed captures above support findings. PNGs show the actual owned terminal window; they are not reconstructed screens.

## Could not assess

This is not exhaustive certification of every key in every stage. Happy mode runs advance too quickly to sample every intermediate stage; only Forecast was deliberately held in running/preflight/stop states. Every mode reference and example was examined, but PRD fixture panics and Tune provider errors prevented assessment of their successful later-stage help; the short Readback example needed the documented quote-compatible input. See the mode evidence above.

The keyboard-driving evidence primarily uses tmux key injection into a displayed xterm. Per-window xdotool F1/F8 attempts did not reliably reach the terminal; an [isolated raw-input probe](round-5-evidence/find/native-keyprobe-bytes.txt) also captured no bytes, so those attempts cannot establish a product function-key defect. [Attempted native F1](round-5-evidence/find/native-f1.txt), [tmux F1 on the same screen](round-5-evidence/find/help-small-tmux.txt), and the action log distinguish those paths. Physical keyboard behavior, Kitty's modified Enter/selection protocol, host clipboard delivery, mouse gestures, macOS/Windows, screen-reader use, and an unprimed person's ability to discover features remain unverified.

Catalog-down startup, stateful fail-once retry, unwritable/colliding export destinations, resumed rooms, all `/set` combinations, every `/accept`/judge/regenerate variation, and full per-mode failure matrices were not exercised. The [settings reference](round-5-evidence/find/topic-13.txt) was inspected, not certified by changing every value.

## Tools missing

No package needed for pane capture, screenshots or offline execution was missing. Better native-key verification needs a working X11 input-injection route to this specific terminal, or physical access to dev3's desktop; the raw-input probe should first demonstrate the expected F1/F8 bytes. Also needed: a fixture that can answer the shipped PRD and Tune help examples without panic/error, and a terminal matrix with Kitty and a macOS terminal for their distinct key protocols. Independent novice participants would improve discovery assessment; this run was informed by the fixture recipes.

## Outside my part

The fixture panics during PRD ([capture](round-5-evidence/find/prd-fixture-panic.txt)); Census discloses missing Perplexity work ([report](round-5-evidence/find/census-after-followup.txt)), and Tune's example fails with a provider error ([help](round-5-evidence/find/tune-context.txt)); lifecycle and fixture correctness are left to the other areas.
