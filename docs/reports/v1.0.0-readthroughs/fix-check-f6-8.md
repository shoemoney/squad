final accepted

Reviewer: Kimi (read-only pass over `git diff 316a8f055 354aa9e57` on `fix/v1.0.0-tui-blind-c-f6`; a lighter check than the earlier reads, used for this small delta).


| item | verdict | file:line evidence |
|------|---------|-------------------|
| (1) rejected key still changed flags | closed fully | `app.rs:22-31` early-return guard uses `accepts_event` before any routing; `session_picker.rs:187-193` repeats guard inside picker handler; `session_picker.rs:598-654` immutable allow-list rejects modified/Repeat/Release/unprinted keys; `tests/session_lifecycle.rs:993-1003` asserts full picker equality, app flags, host frame, saved bytes, and zero navigation calls for every rejected modifier/kind |
| (2) help advertised removed Delete key | closed fully | `help/content/room.rs:43-44` now reads "Press d to delete"; `widgets/help.rs:392` distinguishes live/recovery rows; `tests/session_lifecycle.rs:1273-1274` asserts summary has no "d or Delete" and contains "Recovery rows use Enter or d" |
| (3) rename key inert on recovery rows | closed fully | `session_picker.rs:723-736` recovery Browse footer shows "Enter/d recover" with no "r rename"; `session_picker.rs:648-652` rejects `Char('r')` when selected row starts with "[Recovery]"; `widgets/help.rs:392` states "rename unavailable" for recovery rows |
| (4) acting key not printed | closed fully | `session_picker.rs:242-353` decision matches use only Enter/Esc/Up/Down (no Tab); `session_picker.rs:433-486` Delete match uses only Esc/Up/Down/Enter (no q/Left/Right); `session_picker.rs:547-557` Browse uses only Up/Down (no PageUp/PageDown); `session_picker.rs:714-748` prints Esc, F1, Ctrl+C and ↑/↓/Enter on every screen; `tests/session_lifecycle.rs:1237-1242,1258-1269` verifies printed controls and that removed keys leave state/frame unchanged |
| (5) test matrix missed recovery variants | closed fully | `tests/session_lifecycle.rs:967` matrix now includes modes 14-18 (interrupted Restore/Finish, recovery-row entry, Delete Keep); `tests/session_lifecycle.rs:1233` covers all 21 modes; `tests/session_lifecycle.rs:1277-1347` asserts exact deferred Restore/Finish/Restore-new/delete dispatch |
| (6) direct exits not exercised at every step | closed fully | `tests/session_lifecycle.rs:1058-1145` exercises Esc and Ctrl+C across all 21 picker modes, current/non-current, draft/no draft, five pending-work states (idle, awaiting ack, preflight, active contest, queued work), and help-open/closed, asserting no navigation calls, unchanged saved file, no switch, and retained draft |

New findings: none.

I did not run tests or builds, and I did not read unchanged files such as the full `app.rs`, `ui.rs`, bindings, or external test logs.

