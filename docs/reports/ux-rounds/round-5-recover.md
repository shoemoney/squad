# Squad UX round 5 — error recovery and feedback

Reviewed v0.6.0 candidate `a71341157e03e607f5e414b2144ac48af3bfea3a` on dev3, Linux, 2026-11-30. Scope: error recovery and feedback. All provider responses and dollar amounts were synthetic.

## Scores

**Error recovery: 8/10.** Ordinary failures retain useful diagnostics and recoverable cards; both [429](round-5-evidence/recover/fail-once-429--success-proof.txt) and [500](round-5-evidence/recover/fail-once-500--success-proof.txt) succeeded on explicit retry without replacing the healthy sibling. [Read-only startup](round-5-evidence/recover/readonly--startup.txt), [same-room locking](round-5-evidence/recover/same-room--locked.txt), [oversized paste](round-5-evidence/recover/paste--composing.txt), and [restored network](round-5-evidence/recover/network--restored.txt) give usable outcomes, but the [full-disk diagnostic](round-5-evidence/recover/disk--full.txt) leaves a new user without the information needed to repair storage; that prevents a nine.

**Feedback: 8/10.** The UI distinguishes [thinking](round-5-evidence/recover/slow--working.txt), [human action required](round-5-evidence/recover/human--waiting.txt), [completion](round-5-evidence/recover/network--restored.txt), [invalid output](round-5-evidence/recover/malformed--settled.txt), and [unknown cost](round-5-evidence/recover/accounting-timeout--settled.txt), which makes routine use understandable. A nine needs an accurate accounting-details route and a bounded-wait explanation during interrupted networking: [the notice](round-5-evidence/recover/network--down.txt) promises budget details on F8, while [F8 actually opens Model details](round-5-evidence/recover/accounting--budget.txt), and the interrupted contest gives no elapsed time or deadline.

## Findings, most serious first

### 1. Full disk loses the cause and actionable recovery — confuses; diagnostic wall

**Did:** Mounted a private 32 MiB tmpfs on an owned temporary data directory inside a private mount/network namespace, resumed a room, filled only that tmpfs until ENOSPC, then submitted an ordinary question. The [driver](round-5-evidence/recover/disk.py) and [action log](round-5-evidence/recover/actions.jsonl) record the mount, filler failure and `df` output.

**Observed:** The [failure](round-5-evidence/recover/disk--full.txt) says only “Storage operation failed” and “Read the error details; use /help for available actions.” [Contextual help](round-5-evidence/recover/disk--help.txt) repeats the same generic instruction. The attempted input remains in the composer and the transcript does not falsely claim it was sent. It does not identify a full disk, affected path, or concrete repair; this is a wall for understanding the cause without external inspection, rather than a frozen application.

**Expected:** State that storage is full, name the data path, say the draft was retained and that no new reply was started, then teach “free space and press Enter again.” Removing the private filler allowed [submission](round-5-evidence/recover/disk--freed.txt) and [restart](round-5-evidence/recover/disk--restart.txt); no product edit was needed. The recovery mechanism works once the cause is known.

### 2. Accounting advice sends the user to the wrong panel — confuses; no wall

**Did:** Interrupted a Debate's loopback network, then separately used `accounting-timeout` and pressed the advertised F8 key. See the [network driver](round-5-evidence/recover/namespace.py), [details driver](round-5-evidence/recover/details.py), and [exact keys](round-5-evidence/recover/actions.jsonl).

**Observed:** [The notice](round-5-evidence/recover/network--down.txt) correctly explains that pending is a held reserve and unknown counts calls without final cost, but says “Open F8 for budget details before another run.” [F8](round-5-evidence/recover/accounting--budget.txt) opens Model details for member0, with `28 tok · n/a`, rather than explaining the room's pending reserve or unknown calls. [Help](round-5-evidence/recover/accounting--help.txt) explains the terms but does not make the promised panel appear. Source confirmation: `crates/squad-tui/src/help/mod.rs` contains that literal F8 instruction.

**Expected:** Route to actual accounting details, or remove the incorrect shortcut and give the supported route. Retain the honest unknown-cost presentation; do not imply that the synthetic pending amount is a final bill.

### 3. Interrupted networking has activity feedback but no wait horizon — confuses; no wall

**Did:** Started question-first Debate, supplied the participant pick, brought down only the private namespace's loopback while the contest was active, waited twelve seconds, then restored it. [Actions](round-5-evidence/recover/actions.jsonl) record both interface changes; no shared interface changed.

**Observed:** [During the interruption](round-5-evidence/recover/network--down.txt), the sidebar says `think`, cards say `waiting`, and Debate says judging has not started. The screen does not show elapsed time, a request deadline, or when waiting will become a retriable failure. This is a limited observation of a short interruption, not proof of an infinite hang: after restoration, [Debate completed](round-5-evidence/recover/network--restored.txt), `/stop` correctly said [nothing was running](round-5-evidence/recover/network--stop.txt), and [another question worked](round-5-evidence/recover/network--next.txt).

**Expected:** Keep the phase feedback, and add elapsed/deadline information plus an immediately visible stop action while provider work is outstanding. No invented ETA is necessary.

## Coverage and successful recovery evidence

| Exercise | Observed result |
|---|---|
| Wrong key, 401 | [Names revoked/wrong key, doctor, env-file and retry route](round-5-evidence/recover/auth-401--settled.txt). No credential was changed and no real provider was contacted. |
| Persistent 429 / 500 | [Retry-after and rate-limit guidance](round-5-evidence/recover/rate-429--settled.txt); [temporary provider guidance](round-5-evidence/recover/server-500--settled.txt). |
| Failure then success | Explicit `F6`, `Up`, `Up`, `t` gives [429 replacement](round-5-evidence/recover/fail-once-429--success-proof.txt) and [500 replacement](round-5-evidence/recover/fail-once-500--success-proof.txt); [second retry is refused](round-5-evidence/recover/fail-once-500--repeat-refused.txt). |
| Partial stream / offline member | [Partial text stays incomplete with network error](round-5-evidence/recover/partial-stream--settled.txt); [healthy sibling finishes beside failed member](round-5-evidence/recover/one-member-offline--settled.txt). |
| Malformed Rank | [Failed, no ranking produced, no fitted order, rerun guidance](round-5-evidence/recover/malformed--settled.txt). |
| Catalog down | [Startup exits 5 with retry command and cache explanation](round-5-evidence/recover/catalog-down--start.txt). |
| Accounting timeout | [Replies complete while two costs remain unknown and reserves held](round-5-evidence/recover/accounting-timeout--settled.txt); no claim that accounting ultimately settled. |
| SIGINT / SIGTERM / SIGKILL during outstanding reply streams | Paused only the owned fixture to retain the interruption window. [SIGINT restart](round-5-evidence/recover/stream-SIGINT--resumed.txt) retained incomplete WORK_CANCELLED cards; [SIGTERM](round-5-evidence/recover/stream-SIGTERM--resumed.txt) and [SIGKILL](round-5-evidence/recover/stream-SIGKILL--resumed.txt) resumed to completed replies. New questions worked after [INT](round-5-evidence/recover/stream-SIGINT--next.txt), [TERM](round-5-evidence/recover/stream-SIGTERM--next.txt), and [KILL](round-5-evidence/recover/stream-SIGKILL--next.txt). |
| Rapid resize | Thirty window changes through 20×5, 180×60, 40×10, 80×24 and 140×42; [Survey finished at restored size](round-5-evidence/recover/survey--after-resize.txt), with [help reporting Latest result](round-5-evidence/recover/survey--help.txt). |
| Huge paste | [200,011-byte paste explicitly refused against 32,768-byte limit; nothing inserted](round-5-evidence/recover/paste--composing.txt); [small next message succeeded](round-5-evidence/recover/paste--next.txt). |
| Two instances / same data | Bare second instance [opens a separate session](round-5-evidence/recover/second-instance--locked.txt); second `-r` [names the owner PID and teaches a bare session](round-5-evidence/recover/same-room--locked.txt), while [original stays usable](round-5-evidence/recover/same-room--original.txt). |
| Read-only data | [Actionable permission/path error, exit 4](round-5-evidence/recover/readonly--startup.txt); restoring owner permissions [starts normally](round-5-evidence/recover/readonly--recovered.txt). |
| Human wait | Debug [names the test, expected effort and answer command](round-5-evidence/recover/human--waiting.txt); [contextual help](round-5-evidence/recover/human--help.txt) and [post-answer state](round-5-evidence/recover/human--answered.txt) distinguish the human pause from provider work. |

## Method, limits and tools

[Build log](round-5-evidence/recover/build.txt): prescribed four-job debug build completed in 1m19s. No full suite, release build or product edits. [Cleanup](round-5-evidence/recover/cleanup.txt) removed owned temporary data, and [cargo clean](round-5-evidence/recover/clean.txt) removed the build output. Most cases use the same mock provider, cleared child environment, synthetic fixture key and `/dev/null` env-file as the launcher, through [drive.py](round-5-evidence/recover/drive.py); persistent owned data directories permit restart tests. The human run uses the actual launcher. [actions.jsonl](round-5-evidence/recover/actions.jsonl) records keys, commands, resize dimensions, captures and destructive actions; paired `.txt`/`.ansi` files preserve PTY state. Failed preliminary probes remain in the evidence and are not used as proof of successful exercise.

The private X11 xterm window was inspected in [failed](round-5-evidence/recover/terminal--failed.png) and [retried](round-5-evidence/recover/terminal--retried.png) states. Ordinary text and Return were injected to its explicit window ID; retry keys were sent through its private tmux pane. Direct synthetic X11 F6 did not arrive even in a [raw key probe](round-5-evidence/recover/xterm-key-bytes.txt), so this review cannot certify physical F6 delivery. No global focus or another terminal was used.

Signal tests prove interruption/restart with provider work outstanding, not an arbitrary durable token cutoff: [the pre-signal frame](round-5-evidence/recover/stream-SIGINT--before.txt) is still `think`, and the fixture was paused during transport. The earlier `signal-*` runs landed after the short replies finished and do not establish mid-stream recovery. Token-exact crash coverage remains unassessed. Actual internet loss, real credential correction, real billing reconciliation, a permanent outage through the full transport timeout, macOS/Windows terminals, and physical keyboard input were not assessed. Full-disk testing covered a submission after filling storage, not a power failure or an ENOSPC during a result commit.

Missing tools/data: a physical-terminal operator or reliable per-window F6 injection on this X11 desktop, and a fixture barrier that pauses after the first visible token but before completion would improve repeatability. Existing namespace, tmpfs, tmux, xterm, xdotool and ImageMagick tools were sufficient for isolated destructive tests; no additional shared networking privileges are needed.

## Outside my part

No additional finding is claimed outside recovery and feedback.
