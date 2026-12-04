> 📚 Historical record (2026-12-01); describes the project as it was then. For current guidance see [the living documentation](../../ROADMAP.md).

# After v1.0: todo

Things the owner wants once v1.0 has shipped. Nothing here starts before v1.0. Added 2026-12-01.

## 1. Local models

Let a model running on the user's own machine or network take a seat in a room.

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

## 5. Web front end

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
