> 📚 Historical record (2026-12-01); describes the project as it was then. For current guidance see [the living documentation](../performance.md).

# Findings on the pinned candidate

Observed on release source `672cb9a45abe1770c0e637f1328fff47fa797a8a`, Linux
xterm, 80×24, dark. No application source was changed. Samples are original
window captures paired with tmux text. The sample index names full run folders.

| Finding | Evidence | Available next steps |
|---|---|---|
| Failure summary hides the provider cause. Injected 401 and 504, and dropped connections, end with `JUDGE INVALID VERDICT`, rather than naming authentication, timeout or disconnect. | [401](samples/auth-401.png), [504](samples/timeout-504.png), [resumed disconnect](samples/disconnect-resume.png); full requests.json confirms injected status/drop | Retry selected; change models; leave; normal prompt. The retry description says same prompt/models and gives no cause-specific repair. |
| Failure/stopped menus show a raw uppercase code and disabled attack/chat rows mixed with useful recovery. The row number for Leave becomes `-.` when the list exceeds nine entries. | [401 text](samples/auth-401.txt), [stopped](samples/cancelled-contest.png) | Retry selected; change models; letter q or Esc leave. No missing exit observed. |
| At 80 columns descriptions, saved paths and long refusal details truncate. The controls remain visible, but a reviewer needs full text/detail navigation to assess wording. | [save failure](samples/save-failed.png), [context refusal](samples/context-refused.png), [PRD result](samples/large-74k.png) | Save retry is available after disk failure; context refusal offers different models, Esc to retain draft, PgUp/PgDn details and Ctrl+C exit. |

The three large-result menus retained all requested actions. All three scripted
journeys reached a saved PRD after attack, patch and Nancy. No continuation wall
was observed in these synthetic runs. Saved artifacts are synthetic, not copies
of earlier private prompts or plans. Context refusal occurs during admission
under the incompatible roster; it does not claim successful generation first.

The 429 sample intentionally ends during retry backoff. It offers Wait,
Esc twice to cancel, /stop and app exit. A separate exhausted run also reached a
failure menu; the committed sample keeps the earlier user decision state.
Disconnect/resume demonstrates reopening the failed contest with its saved data;
it does not automatically retry the failed contest. Use Retry in attached mode.

Contrast: dark and mono dim/disabled cells are 3.99:1 under the documented
0.5 DIM assumption, below 4.5:1. Actual DIM is terminal-dependent. The sixteen
editor palettes pass the checked roles after the source colour repair.

Still unverified: physical key-to-pixel timing, actual terminal DIM/defaults,
macOS terminal, clipboard, Orca/VoiceOver, and matched reference-TUI captures.
The automated settle check samples pane text/SGR; PNGs may include a later paint.

Next: inspect the linked failure captures (recommended), rerun a scenario with
`--attach` to choose recovery, or stop. No product fix is included here.
