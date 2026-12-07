# Web front end: the plan

Written by Squad itself on 2026-12-07 (Plan My Idea, then Blow it up): five writers (GPT Sol, Gemini Neon, Grok,
Haiku, Kimi Pro), Opus as Squad Leader, YOLO on. About 15 minutes and $2.86. Blow it up found 47 issues, accepted
47, and patched 7 sections.

- [web-frontend-prd-v2.md](web-frontend-prd-v2.md): the final plan (16 sections, phases, milestones, definition of
  done, traceability matrix, ready-to-code checklist).
- [blow-it-up-findings.md](blow-it-up-findings.md): every attack and the leader's ruling.
- [idea.txt](idea.txt): the exact idea the squad was given.

## Owner addendum: start flags (2026-12-07)

Jeremy asked for these after the run had started, so the plan does not have them. They take precedence over FR-001
and FR-002 where they differ, and they keep every security rule of DEC-04 to DEC-06:

| Flag | Meaning | Maps to the plan |
|---|---|---|
| `-y`, `--yolo` | Start this session in YOLO: plans you start skip the price screens, retries still ask, the daily cap applies. | Already built into the terminal app; the web front end honours the same flag. |
| `-w`, `--web` | Start the web front end instead of the terminal UI (same as `squad web`). | FR-001 |
| `-w local` (default) | Listen on localhost only. | **local** mode: loopback bind, bootstrap token in the URL. |
| `-w all` | Listen on all interfaces. | **remote** mode: bind `0.0.0.0` (and `::`). DEC-05 still applies: it refuses to start without TLS (`--tls-cert`, `--tls-key`), `--public-origin` and a token of 32 or more characters, and says exactly which is missing. |

Flags combine: `squad -y -w all` starts the web front end on all interfaces in YOLO mode. `--port`, `--no-open`
and the other FR-002 flags work with `-w` as they do with `squad web`. Add an acceptance test for each row.
