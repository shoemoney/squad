# After v1.0: todo

Things the owner wants once v1.0 has shipped. Nothing here starts before v1.0. Added 2026-12-01.

## 1. Local models

Let a model running on the user's own machine or network take a seat in a room.

Owner, 2026-12-08: v1.0 ships OpenRouter-only; this comes after. For local seats, call an OpenAI-compatible
endpoint directly (the owner's oMLX server, for example wick's `http://<host>:8765/v1` serving Tina), not
opencode. Needs a per-seat base URL and key, and plain `http://` allowed for LAN and Tailscale addresses (today
only localhost). Measure a local seat against a paid one with the neutral judge before swapping any seat.

## 2. Coding-plan clients

Let a subscription command-line client take a seat: the user gives the path to an executable (`claude`,
`gemini`, `codex`, `grok`, `kimi`, `qwen` and others), so plans they already pay for can join without a metered
API key.

## 3. Mixed rooms

One room with some local models, some coding-plan clients, and OpenRouter filling the remaining seats.

Note: items 1 to 3 are one piece of work, a layer that decides where each member's answer comes from, with
three sources behind it. Build them together so mixed rooms need no extra project.

## 4. Media tournaments

Models compete on generated media, judged like a text tournament.

First test prompt, in the owner's words: "create a logo for shoemoney expanding on our existing but in a modern
new way taking our existing 30 year old logo but making it look new and modern keep all colors".

## 5. Web front end (shipped in 1.0.0)

A browser view of a room: watch a tournament live, read plans and reports, and later drive the same guided menus.
Added 2026-12-01.

How to deliver live updates, decided when this starts:

- **Squad serves the page itself (first choice).** The binary gains a small local web server that streams the
  existing in-process bus to the browser over server-sent events or a WebSocket. One process, nothing else to
  install, same one-command setup.
- **Redis as an optional bus (when the web tier is separate).** If the front end becomes its own app or a hosted
  service with several Squad instances or many viewers, add a second implementation of the `Bus` trait backed by
  Redis (Streams for anything that must not be lost, pub/sub only for live previews). Off by default. SQLite stays
  the source of truth either way. The owner's fleet already runs KeyDB, which speaks the same protocol.

Shares plumbing with items 1 to 3 (members and viewers that are not in the same process).

### Next step: write the in-depth plan (added 2026-12-07; DONE the same day, see [web-frontend/](web-frontend/README.md))

Owner's words: "create in-depth plan to add a web frontend to this rust application".

The plan is a document, not code. It covers what the app does today: Plan My Idea (writers, combine, Blow it up,
the hand-off), Model Debate, saved plans and debates, YOLO, price screens and the daily cap. The plan must answer:

- **Architecture.** A web server built into the binary (first choice above) or a separate app. How the existing
  engine commands and events reach the browser (server-sent events or WebSocket), and what stays shared with the
  terminal app so the two never drift.
- **Safety and money.** Price approval in the browser, the daily cap, YOLO, and local-only binding by default
  with an auth story before anything listens beyond localhost.
- **Front end.** Stack, design (through Picaso, graded on the rendered page), the live streaming views, the
  battle and milestone effects, and parity with the terminal flow screen by screen.
- **Delivery.** Packaging in the same one-command install, testing (Playwright on the real page), and
  phases, milestones and numbered line items, each with a checkable definition of done.

Option for writing it: run the plan through Squad itself (Plan My Idea, then Blow it up) and review the result.

**Required start flags (owner, 2026-12-07):** "Add a flag to starting in yolo mode -y enabling web -w and
specifying local host or on all". The plan must include:

- `-y` / `--yolo`: start this session in YOLO mode, with no price screens; the daily cap still applies. (This one
  does not need the web front end and is being built into the terminal app now.)
- `-w` / `--web`: start the web front end. By default it listens on localhost only.
- A way to choose localhost or all interfaces, for example `-w local` (default) and `-w all`. Listening on all
  interfaces must require the access token and print the address and the token on start.
- The flags combine: `squad -y -w all` starts the web front end on all interfaces in YOLO mode.
