# Published Squad offline acceptance — 2026-12-03

Outcome: verified for the exercised offline journeys and stable/beta compatibility. No product edits, builds, suites, commits, or branch changes.

## Results

- Published v0.8.0 and v0.9.0-beta.1 Linux GNU archives downloaded anonymously from github.com/shoemoney/squad/releases/download/<tag>/squad-cli-x86_64-unknown-linux-gnu.tar.xz. SHA-256 matches each release's companion checksum: stable `bac8a817a482479c25ea38bba83435bfbaec30c964dda83e84458394aa1d03e1`; beta `0ef921e8d5d431b40f0d7fe07b580dc34a5cdb5564e40f827fcd34bce0e04c13`. Binary/fixture hashes appear in raw evidence below.
- One container, `squad-beta-offline-check`, preexisting ubuntu:24.04 image `sha256:261d8cb462e9e7dba34577fd5e443220b1d9cc650157958bbab4523a5c5124e2`, `--cpus 2 --memory 4g`. Installed Python/tmux/CA certificates, then disconnected Docker bridge BEFORE any product or fixture execution. Network inspection returned `{}`. Product and fixture ran as fresh `tester` user with clean HOME and env -i, `--env-file /dev/null`, catalog updating disabled. Only synthetic fixture credentials; no inherited account credentials or .env reads.
- Fixture: `/data/review-kit/bin/mock_openrouter-0.8.0-rc1-0d52c7df`; existing Python provider adapter copied from scripts/review-kit/provider.py. Only adapter path constant changed to copied `/kit/fixtures` because its repository-relative parents calculation is invalid when copied directly to /kit. No response contracts altered. All synthetic HTTP requests shown below returned 200.
- Stable headless tournament: exit 0, COMPLETE, 12 calls, zero unknown-cost calls. Beta `run plan` independently completed a tournament → attack → patch → Nancy → PRD chain, exit 0, saved 2,278-byte offline-prd.md.
- Same data directory stable → beta → stable: stable creates session `01a23c69-7083-71bf-9da3-fe935a06e141`; beta retains it and adds a completed Survey; stable retains it and adds four normal replies. Doctor returns 0 / Overall PASS at all three stages. PRAGMA integrity_check returns `ok` throughout. PRAGMA user_version is 26 throughout, so no schema migration is needed or demonstrated by this version pair. Event counts 191 → 402 → 447. No downgrade warning was emitted; this is compatible same-schema reopening, not evidence that a future incompatible downgrade is safely refused. Original stable event payload retention was independently compared after later writes; proof below.
- Guided beta TUI at 120×36, fresh app data, writable working directory: Enter → Enter → type brief → Enter → Enter → Enter, then default Enter decisions through Tournament → Blow it up → Patch → Negative Nancy → PRD. Final screen explicitly says `PRD saved: design-a-synthetic-b-1-prd.md`, 2 milestones / 3 definition-of-done items, with visible structure-check findings and next options. Saved file 2,614 bytes; sha256 `02abfe0aed341b04352b746446ee5f6ce832ac6b74ad95f4cb452b770599f517`. Database integrity `ok`, zero failed work events. Screens below preserve exact menus and footer actions.

## Limits

No real provider, visual pixel/font/accessibility validation, online doctor, remote catalog update, OS matrix, older-schema upgrade, or incompatible future downgrade was tested. TUI evidence is exact tmux text rather than native screenshots. Synthetic PRD structural findings are reported honestly by the UI; saved does not mean the fixture document passes every structural quality check. No sessions or schema were injected/fabricated; SQLite used read-only connections only. All persistent state came from product commands.

## Independent checks

```
guided integrity [('ok',)]
failed work (0,)
terminal states [('tournament.state', 'COMPLETE', None), ('blow_it_up.state', 'COMPLETE', None), ('negative_nancy.state', 'COMPLETE', None), ('bass_ackwards_prd.state', 'COMPLETE', None)]
files [('/home/tester/evidence/offline-prd.md', 2278, '259200c025d223487f6d24916742254a4035ff812f27a9977b846912fa080b7d'), ('/home/tester/evidence/design-a-synthetic-b-1-prd.md', 2614, '02abfe0aed341b04352b746446ee5f6ce832ac6b74ad95f4cb452b770599f517')]
2000000000 4294967296 {}
Original stable event payload retention after beta, stable, and beta plan: 119 events compared; mismatches []
```


## Successful guided screens



TUI start
```
 SQUAD / New room
$0.00 ▱▱▱▱▱▱▱▱ $200.00 · pending $0.00 · remaining $199.99
╭ Start here · Ctrl+G: expert/guided ──────────────────────────────────────────────────────────────────────────────────╮
│ What are you here to do?                                                                                             │
│                                                                                                                      │
│ > 1. [p] Build a plan                                                                                                │
│   2. [b] Break something                                                                                             │
│   3. [c] Just chat                                                                                                   │
│                                                                                                                      │
│     Compete for the best plan; find risks, fix them, save the PRD                                                    │
│     You provide: a goal or question, then choose models.                                                             │
│     You get: a plan you can test, improve and save as a PRD.                                                         │
│     Cost: priced when you start.                                                                                     │
│ ↑/↓ Enter · Esc chat · q/Ctrl+C quit · F1/? help · $/@ normal prompt                                                 │
╰──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╯


















─ Input · To squad ─────────────────────────────────────────────────────────────────────────────────────────────────────
> @all your question…

```

TUI build
```
 SQUAD / New room
$0.00 ▱▱▱▱▱▱▱▱ $200.00 · pending $0.00 · remaining $199.99
╭ Start here · Ctrl+G: expert/guided ──────────────────────────────────────────────────────────────────────────────────╮
│ Build a plan                                                                                                         │
│                                                                                                                      │
│ > 1. [a] Tournament                                                                                                  │
│   2. [b] Forge                                                                                                       │
│   3. [c] Debate                                                                                                      │
│   4. [d] Decide                                                                                                      │
│   5. [e] Forecast                                                                                                    │
│   6. [f] Write the PRD (build spec)                                                                                  │
│   7. [g] Negotiate                                                                                                   │
│   8. [h] Rank                                                                                                        │
│   9. [i] Survey                                                                                                      │
│      [l] Census                                                                                                      │
│      [q] Back                                                                                                        │
│                                                                                                                      │
│     Compete to choose the best plan                                                                                  │
│     You provide: Enter the question or goal, paste a plan, or file:<path>.                                           │
│     You get: a winning plan and the comparison behind it.                                                            │
│     Cost: priced when you start.                                                                                     │
│ ↑/↓ Enter · 0/[q] Back · Esc · Ctrl+C quit · F1/? help · $/@ normal prompt                                           │
╰──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╯










─ Input · To squad ─────────────────────────────────────────────────────────────────────────────────────────────────────
> @all your question…

```

TUI mode
```
 SQUAD / New room
$0.00 ▱▱▱▱▱▱▱▱ $200.00 · pending $0.00 · remaining $199.99
╭ Start here ──────────────────────────────────────────────────────────────────────────────────────────────────────────╮
│ Tournament · priced when you start                                                                                   │
│ Enter the question or goal, paste a plan, or file:<path>.                                                            │
│ Type below · Ctrl+J newline · > Enter next · Esc back · Ctrl+C exits                                                 │
│ $ / @: normal prompt · Ctrl+P commands · F1 help · Ctrl+G: expert/guided                                             │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
╰──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
─ Input · To squad ─────────────────────────────────────────────────────────────────────────────────────────────────────
> @all your question…

```

TUI brief
```
 SQUAD / New room
$0.00 ▱▱▱▱▱▱▱▱ $200.00 · pending $0.00 · remaining $199.99
╭ Start here ──────────────────────────────────────────────────────────────────────────────────────────────────────────╮
│ Who takes part in Tournament? · priced when you start                                                                │
│ > Enter: everyone (all) · or type model numbers below                                                                │
│ Available: [1] Member0 · [2] Member1 · [3] Member2 · [4] Perplexity                                                  │
│ Enter starts via normal cost approval · Esc back · Ctrl+C exits                                                      │
│ $ / @: normal prompt · Ctrl+P commands · F1 help · Ctrl+G: expert/guided                                             │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
│                                                                                                                      │
╰──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
─ Input · To squad ─────────────────────────────────────────────────────────────────────────────────────────────────────
> @all your question…

```

TUI participants
```
 SQUAD / Design a synthetic bounded offline queue
$0.00 ▱▱▱▱▱▱▱▱ $200.00 · pending $0.40 · remaining $199.59
member0 · 0           me · complete
ready                   Design a synthetic bounded offline queue
member1 · 1
ready                 ▾ TOURNAMENT · JUDGING
member2 · 2           Design a synthetic bounded offline queue
ready                 Judge fixture/judge · round 1 · survivors member0, member1, member2, perplexity
perplexity · 3        @member0
ready                 @member1
                      @member2
                      @perplexity
                      ▾ ROUND 1 · 4 REMAIN
                      @member0 · complete
                      SOURCE_fixture/member0
                      @member1 · complete
                      SOURCE_fixture/member1
                      @member2 · complete
                      SOURCE_fixture/member2
                      @perplexity · complete
                      SOURCE_fixture/member3

                      ▾ Judging · @judge · Judge: judge
                      Tournament · round 1 · Design a synthetic bounded offline queue
                      @judge · awaiting ruling






  judge: this attempt 0:00 · ▶ Wait · /stop cancels
Your terminal did not report its background colour, so the dark theme is in use. If text is ha… · F7 details · Esc close
─ Input · To squad ─────────────────────────────────────────────────────────────────────────────────────────────────────
> @all your question…
INPUT · Ctrl+F search · F6 focus · F1 help · Ctrl+C stop · Ctrl+P commands
```

TUI settled 0
```
🏆 Congratulations! Member1 is your champion.
member1 won the tournament after 3 elimination rounds (3 accepted rankings, including replays). Champion's final answer:
SOURCE_fixture/member1
Saved to design-a-synthetic-b-1.md
Now what?
[Tournament] → Blow it up → Patch → Negative Nancy → PRD

> [b] 💣 Blow it up · quote at start
  [n] !  Negative Nancy · quote at start
  [p] ✎  Patch the holes · unavailable
  [q] →  Back to the room · free
  More actions · Enter expands · Tab folds

    Everyone attacks the plan; keep the holes that survive





















↓ Enter · Tab more · [q]/Esc · Ctrl+C quit · F1 · $/@ normal prompt; result kept
```

TUI settled 1
```
Blow it up tested the plan
1 vector survived the attack; the worst is high / likely · Unauthenticated arbitrary requests · risk score 9 points.
Saved to design-a-synthetic-b-1-blown-up.md
Now what?
Tournament → [Blow it up] → Patch → Negative Nancy → PRD

> [p] ✎  Patch the holes · priced when you start
  [n] !  Negative Nancy · quote at start
  [g] ♨  Grill the plan · priced when you start
  [q] →  Back to the room · free
  More actions · Enter expands · Tab folds

    Rewrite the plan against the findings so far






















↓ Enter · Tab more · [q]/Esc · Ctrl+C quit · F1 · $/@ normal prompt; result kept
```

TUI settled 2
```
Champion patched the plan
PATCHED_CHAIN_PLAN: authenticate requests and enforce a bounded queue.
Saved to design-a-synthetic-b-1-patched.md
Now what?
Tournament → Blow it up → [Patch] → Negative Nancy → PRD

> [n] !  Negative Nancy · quote at start
  [p] ✎  Patch the holes · unavailable
  [g] ♨  Grill the plan · priced when you start
  [q] →  Back to the room · free
  More actions · Enter expands · Tab folds

    Every model lists why it fails; revise, repeat






















↓ Enter · Tab more · [q]/Esc · Ctrl+C quit · F1 · $/@ normal prompt; result kept
```

TUI settled 3
```
Negative Nancy revised and tested the plan
1 failure reason remains. Review the findings before using the revised plan.
Saved to design-a-synthetic-b-1-nancy.md
Now what?
Tournament → Blow it up → Patch → [Negative Nancy] → PRD

> [w] ▤  Write the PRD (build spec) · quote at start
  [b] 💣 Blow it up · quote at start
  [n] !  Negative Nancy · quote at start
  [q] →  Back to the room · free
  More actions · Enter expands · Tab folds

    Turn everything so far into a build spec and save it






















↓ Enter · Tab more · [q]/Esc · Ctrl+C quit · F1 · $/@ normal prompt; result kept
```

TUI settled 4
```
PRD saved: design-a-synthetic-b-1-prd.md
A PRD for “Status page” with 2 milestones and 3 definition-of-done items. Checks have findings; review the PRD structure
checks below.
Now what?
Tournament → Blow it up → Patch → Negative Nancy → [PRD]

> [v] ▤  Read the PRD · free
  [b] 💣 Blow it up · quote at start
  [n] !  Negative Nancy · quote at start
  [q] →  Back to the room · free
  More actions · Enter expands · Tab folds

    Open the saved report






















↓ Enter · Tab more · [q]/Esc · Ctrl+C quit · F1 · $/@ normal prompt; result kept
```

## Headless saved PRD


```markdown
# Status page

A PRD with 2 milestones and 3 acceptance checks.
Checks have findings; review the PRD structure checks below.

## Overview
A hosted public page with alerts.

## Requirements
- Public page is reachable
- Outage alerts reach operators
- History persists after restart

## Definition of done
- Done item 1 — Public page is reachable (verified by: HTTP request; support: 4 members)
- Done item 2 — Outage alerts reach operators (verified by: Simulated outage; support: 4 members)
- Done item 3 — History persists after restart (verified by: Restart test; support: 4 members)

## Dependency order
**Critical path:** Task 1 → Task 2

**Can run in parallel:**
- Level 1: Task 1
- Level 2: Task 2

## Milestones

### Milestone 1 — Foundation
**Goal:** Serve status
**Serves:** Done item 1

#### Phase 1 of milestone 1 — Build
- [ ] Task 1 — Deploy the public status page (owner: Developer; needs: Host available; after: No prerequisites; done: Done item 1; risk: Host outage)

### Milestone 2 — Alerts
**Goal:** Notify operators
**Serves:** Done item 2

#### Phase 1 of milestone 2 — Notify
- [ ] Task 2 — Deliver outage alerts (owner: Operator; needs: Page available; after: Task 1; done: Done item 2; risk: Delivery failure)

## Open questions

## Risks addressed
- **Unauthenticated arbitrary requests:** Any outsider submits requests. Raised by member0, member1, member2, perplexity. fixed: requests now require authorization.
- **Unauthenticated requests expose records:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, perplexity. The full revision now requires an explicit release check.

## Risks still open
- **Capacity can still fail under bursts:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, perplexity. Raised after revision; not yet handled.

## Appendix

### Single-source done items

### Checks
- Every line maps to DoD: true
- Every DoD item served: false
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: Done item 3

### Provenance

- Foundation: member2 — From member tree
- Alerts: member2 — From member tree

### Changes after review


### Last must-haves


```

## Guided saved PRD

```markdown
# Status page

A PRD for “Status page” with 2 milestones and 3 definition-of-done
items. Checks have findings; review the PRD structure checks below.

## Overview

A hosted public page with alerts.

## Requirements

- Public page is reachable
- Outage alerts reach operators
- History persists after restart

## Definition of done

- Done item 1 — Public page is reachable (verified by: HTTP request; support: 4 members)
- Done item 2 — Outage alerts reach operators (verified by: Simulated outage; support: 4 members)
- Done item 3 — History persists after restart (verified by: Restart test; support: 4 members)

## Dependency order

**Critical path:** Task 1 → Task 2

**Can run in parallel:**
- Level 1: Task 1
- Level 2: Task 2

## Milestones

### Milestone 1 — Foundation

**Goal:** Serve status
**Serves:** Done item 1

#### Phase 1 of milestone 1 — Build

- [ ] Task 1 — Deploy the public status page (owner: Developer; needs: Host available; after: No prerequisites; done: Done item 1; risk: Host outage)

### Milestone 2 — Alerts

**Goal:** Notify operators
**Serves:** Done item 2

#### Phase 1 of milestone 2 — Notify

- [ ] Task 2 — Deliver outage alerts (owner: Operator; needs: Page available; after: Task 1; done: Done item 2; risk: Delivery failure)

## Risks addressed

- **Unauthenticated arbitrary requests:** Any outsider submits requests. Raised by member0, member1, member2, perplexity. fixed: requests now require authorization.
- **Unauthenticated requests expose records:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, perplexity. The full revision now requires an explicit release check.

## Risks still open

- **Capacity can still fail under bursts:** The supplied plan does not bound demand or prove its release checks under load. Raised by member0, member1, member2, perplexity. Raised after revision; not yet handled.


## Validation checks

#### Checks

- Every line maps to DoD: true
- Every DoD item served: false
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: Done item 3

#### Provenance

- Foundation: member2 — From member tree
- Alerts: member2 — From member tree

## Run details

### How this was produced

- **Members:** member0, member1, member2, perplexity
- **Cost:** $0.0018
- **Date:** 2026-12-03
- **Session:** 01a23c69-d5fd-750d-a568-6d8d961f7bc3

- **Contest ID:** `01a23c69-fa67-7026-977b-8eb70634e2b9`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a23c69-fa67-7026-977b-8eb70634e2b9`.

```
