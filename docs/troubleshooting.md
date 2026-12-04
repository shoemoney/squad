# 🔧 Troubleshooting

[Back to Squad](../README.md) · [Install](install.md) · [Pricing](pricing-and-limits.md)

| Error or symptom | Recovery |
|:--|:--|
| `OPENROUTER_API_KEY is required` | Run interactive setup or set the key in the process environment; never send it as chat text |
| HTTP 401 / rejected key | Replace the key through setup and retry after validation |
| HTTP 429 / rate limited | Allow the retry delay; if exhausted, choose a working model or retry later |
| `DAILY_MAX_REACHED` | Inspect spend and held reservations; reduce work/use cheaper models, wait for the next local day, or deliberately raise `SQUAD_DAILY_MAX_USD` |
| `COST_UNKNOWN` | Check catalog availability/pricing; a missing price is not treated as zero |
| `CONTEXT_TOO_LARGE` | Reduce supplied material or select the offered checked summary, staged PRD or larger-context roster |
| `Confirmation required. Re-run with --yes in noninteractive mode.` | Review the forecast, then add `--yes` if you approve the spend |
| `Room main is already open in another squad process` | Close the process holding that session, or use a new session; do not delete a live lock |
| `Data directory is not writable` | Fix directory permissions or choose a writable `--data-dir` |
| `Cannot read environment file` | Check the explicit `--env-file` path exists and is readable |
| `Terminal too small` | Resize to at least 80×24 |
| Saved-result write fails | Keep the completed result and retry `/save <writable-path>` |
| Installer reports missing curl/wget or unpack tools | Install the [prerequisites](install.md#-prerequisites), then rerun |
| `squad: command not found` after installer | Run `export PATH="$HOME/.local/bin:$PATH"`; persist the printed PATH instruction in your shell profile |

The messages above are backed by source strings and offline fixture cases; wording can include IDs, amounts or paths. [Checks and limitations](install-proof/README.md).

## 🛟 What fail-over preserves

Eligible judge and single-assignee steps, patch validation, and PRD completion/tree work can use another room model after supported provider, timeout, context or format failures. The replacement retains the logical role and inputs; previously completed work remains. Candidates must have known pricing and fit the allowed attempt budget. A replacement is disclosed in the room.

Peer ballots remain attached to their original voter; substituting another voter would break blindness. Tune's executor is frozen to keep prompt comparisons meaningful. An exhausted roster can still fail, and some multi-member work proceeds with disclosed missing replies instead of replacing every failed member. Read the result's limitations before using it.

## 💾 Upgrade and rollback

Close Squad and back up the entire data directory before upgrading. Migrations move forward. Older binaries reject databases with a newer schema; rollback requires the pre-upgrade backup. A successful migration does not create a downgrade path.

[Terminal support](terminal-support.md) · [Accessibility and headless operation](accessibility-and-scripting.md) · [Report a bug](https://github.com/shoemoney/squad/issues).

Set `SQUAD_REVIEW_STATE` and/or `SQUAD_REVIEW_FRAMES` to new private file paths for structural state/frame diagnostics (fixed identifiers, numbers and booleans; no text or key lengths); unset both for inert diagnostics. Each channel stops at 16 MiB or the first write/queue failure.
