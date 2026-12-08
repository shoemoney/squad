# Built-in help truth audit

Read-only review of `origin/wip/batch-next`, commit `4e592970ee8aea42595ec2a1d06e3c2e40cc6aa5`, fetched 2026-12-04. No build, cargo invocation, tests, application execution, provider requests, repository edits or pushes. Only this requested report was written outside the checkout.

1120 instruction claims checked: TRUE 919, FALSE 43, DEAD 34, CONDITIONAL 118, MISSING 6.

A claim is a help instruction at a particular surface/state; aliases with the same effect are one instruction. Repeated topic, prose and footer claims are separate rows where their source or state differs. TRUE concerns the advertised action, not guaranteed success of I/O or admission. CONDITIONAL identifies an omitted state/focus/deadline qualification. DEAD means that dispatch consumes/ignores the key in that state. MISSING rows have no help location. Commands in mode references are instructions to use at the command prompt after closing the help reader, not to execute from inside help. References are to source at the pinned commit. The collected source appendix includes non-key explanatory text as well.

## Findings by screen

### Error

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/errors.rs:8](crates/squad-tui/src/help/content/errors.rs:8); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/errors.rs:9](crates/squad-tui/src/help/content/errors.rs:9); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) |  |
| F6: Focus | TRUE | [crates/squad-tui/src/help/content/errors.rs:10](crates/squad-tui/src/help/content/errors.rs:10); [crates/squad-tui/src/help/bindings.rs:187](crates/squad-tui/src/help/bindings.rs:187) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/errors.rs:12](crates/squad-tui/src/help/content/errors.rs:12) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Error help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Provider/rate-limit recovery: F6, arrows, t retries failed ordinary reply | TRUE | [crates/squad-tui/src/help/mod.rs:159](crates/squad-tui/src/help/mod.rs:159) | [crates/squad-tui/src/app.rs:1207](crates/squad-tui/src/app.rs:1207) |  |
| Cancelled reply: Up recalls submitted input | CONDITIONAL | [crates/squad-tui/src/help/mod.rs:169](crates/squad-tui/src/help/mod.rs:169) | [crates/squad-tui/src/widgets/input.rs:354](crates/squad-tui/src/widgets/input.rs:354) | Requires composer focus, top line, and no completion that owns Up. Error prose omits those conditions. |
| Esc closes notice and keeps draft | TRUE | [crates/squad-tui/src/help/mod.rs:177](crates/squad-tui/src/help/mod.rs:177) | [crates/squad-tui/src/app.rs:1630](crates/squad-tui/src/app.rs:1630) |  |
| Enter retries corrected draft | TRUE | [crates/squad-tui/src/help/mod.rs:177](crates/squad-tui/src/help/mod.rs:177) | [crates/squad-tui/src/app.rs:559](crates/squad-tui/src/app.rs:559) |  |
| Accounting while work runs: /stop cancels work | TRUE | [crates/squad-tui/src/help/mod.rs:199](crates/squad-tui/src/help/mod.rs:199) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) |  |
| F7 accounting details | TRUE | [crates/squad-tui/src/help/mod.rs:199](crates/squad-tui/src/help/mod.rs:199) | [crates/squad-tui/src/app.rs:2592](crates/squad-tui/src/app.rs:2592) |  |

### Retry

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F6: Focus | TRUE | [crates/squad-tui/src/help/content/errors.rs:30](crates/squad-tui/src/help/content/errors.rs:30); [crates/squad-tui/src/help/bindings.rs:187](crates/squad-tui/src/help/bindings.rs:187) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) |  |
| Up: Previous | TRUE | [crates/squad-tui/src/help/content/errors.rs:31](crates/squad-tui/src/help/content/errors.rs:31); [crates/squad-tui/src/help/bindings.rs:211](crates/squad-tui/src/help/bindings.rs:211) | [crates/squad-tui/src/app.rs:2494](crates/squad-tui/src/app.rs:2494) |  |
| Down: Next | TRUE | [crates/squad-tui/src/help/content/errors.rs:32](crates/squad-tui/src/help/content/errors.rs:32); [crates/squad-tui/src/help/bindings.rs:212](crates/squad-tui/src/help/bindings.rs:212) | [crates/squad-tui/src/app.rs:2494](crates/squad-tui/src/app.rs:2494) |  |
| t: Retry reply | TRUE | [crates/squad-tui/src/help/content/errors.rs:33](crates/squad-tui/src/help/content/errors.rs:33); [crates/squad-tui/src/help/bindings.rs:224](crates/squad-tui/src/help/bindings.rs:224) | [crates/squad-tui/src/app.rs:2527](crates/squad-tui/src/app.rs:2527) |  |
| /help error: Find the cause and fix before retrying | TRUE | [crates/squad-tui/src/help/content/errors.rs:35](crates/squad-tui/src/help/content/errors.rs:35) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |

### GuidedStart

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Up: Previous | TRUE | [crates/squad-tui/src/help/content/guided.rs:12](crates/squad-tui/src/help/content/guided.rs:12); [crates/squad-tui/src/help/bindings.rs:211](crates/squad-tui/src/help/bindings.rs:211) | [crates/squad-tui/src/guided.rs:441](crates/squad-tui/src/guided.rs:441) |  |
| Down: Next | TRUE | [crates/squad-tui/src/help/content/guided.rs:13](crates/squad-tui/src/help/content/guided.rs:13); [crates/squad-tui/src/help/bindings.rs:212](crates/squad-tui/src/help/bindings.rs:212) | [crates/squad-tui/src/guided.rs:441](crates/squad-tui/src/guided.rs:441) |  |
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/guided.rs:14](crates/squad-tui/src/help/content/guided.rs:14); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/guided.rs:441](crates/squad-tui/src/guided.rs:441) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/guided.rs:15](crates/squad-tui/src/help/content/guided.rs:15); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/guided.rs:441](crates/squad-tui/src/guided.rs:441) |  |
| Ctrl+C: Cancel running work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/guided.rs:16](crates/squad-tui/src/help/content/guided.rs:16); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) |  |
| F1 opens GuidedStart help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/help/mod.rs:821](crates/squad-tui/src/help/mod.rs:821) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/guided.rs:943](crates/squad-tui/src/guided.rs:943) | [crates/squad-tui/src/guided.rs:441](crates/squad-tui/src/guided.rs:441) |  |
| Footer: Enter chooses highlighted task | TRUE | [crates/squad-tui/src/guided.rs:943](crates/squad-tui/src/guided.rs:943) | [crates/squad-tui/src/guided.rs:441](crates/squad-tui/src/guided.rs:441) |  |
| Footer: Esc opens plain chat | TRUE | [crates/squad-tui/src/guided.rs:943](crates/squad-tui/src/guided.rs:943) | [crates/squad-tui/src/guided.rs:441](crates/squad-tui/src/guided.rs:441) |  |
| Footer: q quits | CONDITIONAL | [crates/squad-tui/src/guided.rs:943](crates/squad-tui/src/guided.rs:943) | [crates/squad-tui/src/app.rs:1996](crates/squad-tui/src/app.rs:1996) | Retained draft opens discard confirmation; active work invokes global interrupt before menu dispatch. |
| Footer: Ctrl+C exits | CONDITIONAL | [crates/squad-tui/src/guided.rs:943](crates/squad-tui/src/guided.rs:943) | [crates/squad-tui/src/app.rs:1996](crates/squad-tui/src/app.rs:1996) | Retained draft opens discard confirmation; active work invokes global interrupt before menu dispatch. |
| Footer: F1/? help | TRUE | [crates/squad-tui/src/guided.rs:943](crates/squad-tui/src/guided.rs:943) | [crates/squad-tui/src/guided.rs:441](crates/squad-tui/src/guided.rs:441) |  |
| Footer: $ / @ normal prompt | TRUE | [crates/squad-tui/src/guided.rs:943](crates/squad-tui/src/guided.rs:943) | [crates/squad-tui/src/guided.rs:441](crates/squad-tui/src/guided.rs:441) |  |
| Ctrl+G switches guided/expert | TRUE | [crates/squad-tui/src/help/bindings.rs:151](crates/squad-tui/src/help/bindings.rs:151) | [crates/squad-tui/src/app.rs:2111](crates/squad-tui/src/app.rs:2111) |  |
| Ctrl+P commands | TRUE | [crates/squad-tui/src/help/bindings.rs:158](crates/squad-tui/src/help/bindings.rs:158) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) |  |
| Displayed p/b/c chooses Plan/Break/Chat directly | TRUE | [crates/squad-tui/src/guided.rs:15](crates/squad-tui/src/guided.rs:15) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |

### GuidedBuild

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Up: Previous | TRUE | [crates/squad-tui/src/help/content/guided.rs:31](crates/squad-tui/src/help/content/guided.rs:31); [crates/squad-tui/src/help/bindings.rs:211](crates/squad-tui/src/help/bindings.rs:211) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Down: Next | TRUE | [crates/squad-tui/src/help/content/guided.rs:32](crates/squad-tui/src/help/content/guided.rs:32); [crates/squad-tui/src/help/bindings.rs:212](crates/squad-tui/src/help/bindings.rs:212) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/guided.rs:33](crates/squad-tui/src/help/content/guided.rs:33); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/guided.rs:34](crates/squad-tui/src/help/content/guided.rs:34); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Ctrl+C: Cancel running work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/guided.rs:35](crates/squad-tui/src/help/content/guided.rs:35); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) |  |
| F1 opens GuidedBuild help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/help/mod.rs:821](crates/squad-tui/src/help/mod.rs:821) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Footer: Enter chooses highlighted mode | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Footer: 0/q Back | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Footer: Esc back | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Footer: Ctrl+C exits | CONDITIONAL | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/app.rs:1996](crates/squad-tui/src/app.rs:1996) | Retained draft opens discard confirmation; active work invokes global interrupt before menu dispatch. |
| Footer: F1/? help | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Footer: $ / @ normal prompt | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Ctrl+G switches guided/expert | TRUE | [crates/squad-tui/src/help/bindings.rs:151](crates/squad-tui/src/help/bindings.rs:151) | [crates/squad-tui/src/app.rs:2111](crates/squad-tui/src/app.rs:2111) |  |
| Ctrl+P commands | TRUE | [crates/squad-tui/src/help/bindings.rs:158](crates/squad-tui/src/help/bindings.rs:158) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) |  |

### GuidedBreak

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Up: Previous | TRUE | [crates/squad-tui/src/help/content/guided.rs:50](crates/squad-tui/src/help/content/guided.rs:50); [crates/squad-tui/src/help/bindings.rs:211](crates/squad-tui/src/help/bindings.rs:211) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Down: Next | TRUE | [crates/squad-tui/src/help/content/guided.rs:51](crates/squad-tui/src/help/content/guided.rs:51); [crates/squad-tui/src/help/bindings.rs:212](crates/squad-tui/src/help/bindings.rs:212) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/guided.rs:52](crates/squad-tui/src/help/content/guided.rs:52); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/guided.rs:53](crates/squad-tui/src/help/content/guided.rs:53); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Ctrl+C: Cancel running work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/guided.rs:54](crates/squad-tui/src/help/content/guided.rs:54); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) |  |
| F1 opens GuidedBreak help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/help/mod.rs:821](crates/squad-tui/src/help/mod.rs:821) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Footer: Enter chooses highlighted mode | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Footer: 0/q Back | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Footer: Esc back | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Footer: Ctrl+C exits | CONDITIONAL | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/app.rs:1996](crates/squad-tui/src/app.rs:1996) | Retained draft opens discard confirmation; active work invokes global interrupt before menu dispatch. |
| Footer: F1/? help | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Footer: $ / @ normal prompt | TRUE | [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | [crates/squad-tui/src/guided.rs:459](crates/squad-tui/src/guided.rs:459) |  |
| Ctrl+G switches guided/expert | TRUE | [crates/squad-tui/src/help/bindings.rs:151](crates/squad-tui/src/help/bindings.rs:151) | [crates/squad-tui/src/app.rs:2111](crates/squad-tui/src/app.rs:2111) |  |
| Ctrl+P commands | TRUE | [crates/squad-tui/src/help/bindings.rs:158](crates/squad-tui/src/help/bindings.rs:158) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) |  |

### GuidedMaterial

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/guided.rs:69](crates/squad-tui/src/help/content/guided.rs:69); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/guided.rs:498](crates/squad-tui/src/guided.rs:498) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/guided.rs:70](crates/squad-tui/src/help/content/guided.rs:70); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/guided.rs:498](crates/squad-tui/src/guided.rs:498) |  |
| Ctrl+C: Cancel running work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/guided.rs:71](crates/squad-tui/src/help/content/guided.rs:71); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) |  |
| Footer: Enter next | TRUE | [crates/squad-tui/src/guided.rs:748](crates/squad-tui/src/guided.rs:748) | [crates/squad-tui/src/guided.rs:498](crates/squad-tui/src/guided.rs:498) |  |
| Footer: Ctrl+J newline | TRUE | [crates/squad-tui/src/guided.rs:748](crates/squad-tui/src/guided.rs:748) | [crates/squad-tui/src/guided.rs:498](crates/squad-tui/src/guided.rs:498) |  |
| Footer: Esc back | TRUE | [crates/squad-tui/src/guided.rs:748](crates/squad-tui/src/guided.rs:748) | [crates/squad-tui/src/guided.rs:498](crates/squad-tui/src/guided.rs:498) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/guided.rs:748](crates/squad-tui/src/guided.rs:748) | [crates/squad-tui/src/guided.rs:498](crates/squad-tui/src/guided.rs:498) |  |
| Footer: Ctrl+C exits | CONDITIONAL | [crates/squad-tui/src/guided.rs:748](crates/squad-tui/src/guided.rs:748) | [crates/squad-tui/src/app.rs:1996](crates/squad-tui/src/app.rs:1996) | Nonempty material/input causes discard confirmation. Saved material in Participants is explicitly checked. |
| Ctrl+G switches guided/expert | TRUE | [crates/squad-tui/src/help/bindings.rs:151](crates/squad-tui/src/help/bindings.rs:151) | [crates/squad-tui/src/app.rs:2111](crates/squad-tui/src/app.rs:2111) |  |
| Ctrl+P commands | TRUE | [crates/squad-tui/src/help/bindings.rs:158](crates/squad-tui/src/help/bindings.rs:158) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) |  |

### GuidedParticipants

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/guided.rs:86](crates/squad-tui/src/help/content/guided.rs:86); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/guided.rs:528](crates/squad-tui/src/guided.rs:528) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/guided.rs:87](crates/squad-tui/src/help/content/guided.rs:87); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/guided.rs:528](crates/squad-tui/src/guided.rs:528) |  |
| Ctrl+C: Cancel running work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/guided.rs:88](crates/squad-tui/src/help/content/guided.rs:88); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) |  |
| F1 opens GuidedParticipants help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/help/mod.rs:821](crates/squad-tui/src/help/mod.rs:821) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Enter starts via normal cost approval | TRUE | [crates/squad-tui/src/guided.rs:779](crates/squad-tui/src/guided.rs:779) | [crates/squad-tui/src/guided.rs:528](crates/squad-tui/src/guided.rs:528) |  |
| Footer: Esc back | TRUE | [crates/squad-tui/src/guided.rs:779](crates/squad-tui/src/guided.rs:779) | [crates/squad-tui/src/guided.rs:528](crates/squad-tui/src/guided.rs:528) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/guided.rs:779](crates/squad-tui/src/guided.rs:779) | [crates/squad-tui/src/guided.rs:528](crates/squad-tui/src/guided.rs:528) |  |
| Footer: Ctrl+C exits | CONDITIONAL | [crates/squad-tui/src/guided.rs:779](crates/squad-tui/src/guided.rs:779) | [crates/squad-tui/src/app.rs:1996](crates/squad-tui/src/app.rs:1996) | Nonempty material/input causes discard confirmation. Saved material in Participants is explicitly checked. |
| Ctrl+G switches guided/expert | TRUE | [crates/squad-tui/src/help/bindings.rs:151](crates/squad-tui/src/help/bindings.rs:151) | [crates/squad-tui/src/app.rs:2111](crates/squad-tui/src/app.rs:2111) |  |
| Ctrl+P commands | TRUE | [crates/squad-tui/src/help/bindings.rs:158](crates/squad-tui/src/help/bindings.rs:158) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) |  |
| Empty entry selects everyone; numbered/named choices resolve roster | TRUE | [crates/squad-tui/src/help/content/guided.rs:84](crates/squad-tui/src/help/content/guided.rs:84) | [crates/squad-tui/src/guided.rs:543](crates/squad-tui/src/guided.rs:543) |  |
| Enter opens model picker for Probe/Negotiate with fewer than four roster members | TRUE | [crates/squad-tui/src/guided.rs:759](crates/squad-tui/src/guided.rs:759) | [crates/squad-tui/src/guided.rs:529](crates/squad-tui/src/guided.rs:529) |  |

### GuidedOffer

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Up: Previous | TRUE | [crates/squad-tui/src/help/content/guided.rs:103](crates/squad-tui/src/help/content/guided.rs:103); [crates/squad-tui/src/help/bindings.rs:211](crates/squad-tui/src/help/bindings.rs:211) | [crates/squad-tui/src/guided.rs:606](crates/squad-tui/src/guided.rs:606) |  |
| Down: Next | TRUE | [crates/squad-tui/src/help/content/guided.rs:104](crates/squad-tui/src/help/content/guided.rs:104); [crates/squad-tui/src/help/bindings.rs:212](crates/squad-tui/src/help/bindings.rs:212) | [crates/squad-tui/src/guided.rs:606](crates/squad-tui/src/guided.rs:606) |  |
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/guided.rs:105](crates/squad-tui/src/help/content/guided.rs:105); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/guided.rs:606](crates/squad-tui/src/guided.rs:606) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/guided.rs:106](crates/squad-tui/src/help/content/guided.rs:106); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/guided.rs:606](crates/squad-tui/src/guided.rs:606) |  |
| Ctrl+C: Cancel running work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/guided.rs:107](crates/squad-tui/src/help/content/guided.rs:107); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) |  |
| F1 opens GuidedOffer help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/help/mod.rs:821](crates/squad-tui/src/help/mod.rs:821) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/guided.rs:947](crates/squad-tui/src/guided.rs:947) | [crates/squad-tui/src/guided.rs:606](crates/squad-tui/src/guided.rs:606) |  |
| Footer: Enter keeps highlighted style | TRUE | [crates/squad-tui/src/guided.rs:947](crates/squad-tui/src/guided.rs:947) | [crates/squad-tui/src/guided.rs:606](crates/squad-tui/src/guided.rs:606) |  |
| Footer: Esc keeps guidance | TRUE | [crates/squad-tui/src/guided.rs:947](crates/squad-tui/src/guided.rs:947) | [crates/squad-tui/src/guided.rs:606](crates/squad-tui/src/guided.rs:606) |  |
| Ctrl+G switches guided/expert | TRUE | [crates/squad-tui/src/help/bindings.rs:151](crates/squad-tui/src/help/bindings.rs:151) | [crates/squad-tui/src/app.rs:2111](crates/squad-tui/src/app.rs:2111) |  |
| Ctrl+P commands | TRUE | [crates/squad-tui/src/help/bindings.rs:158](crates/squad-tui/src/help/bindings.rs:158) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) |  |
| Displayed y uses expert shortcuts; n/d retains guidance | TRUE | [crates/squad-tui/src/guided.rs:878](crates/squad-tui/src/guided.rs:878) | [crates/squad-tui/src/guided.rs:606](crates/squad-tui/src/guided.rs:606) |  |

### ResultMenu

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Up: Previous | TRUE | [crates/squad-tui/src/help/content/guided.rs:122](crates/squad-tui/src/help/content/guided.rs:122); [crates/squad-tui/src/help/bindings.rs:211](crates/squad-tui/src/help/bindings.rs:211) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Down: Next | TRUE | [crates/squad-tui/src/help/content/guided.rs:123](crates/squad-tui/src/help/content/guided.rs:123); [crates/squad-tui/src/help/bindings.rs:212](crates/squad-tui/src/help/bindings.rs:212) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/guided.rs:124](crates/squad-tui/src/help/content/guided.rs:124); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/guided.rs:125](crates/squad-tui/src/help/content/guided.rs:125); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Ctrl+C: Cancel running work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/guided.rs:126](crates/squad-tui/src/help/content/guided.rs:126); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) |  |
| F1 opens ResultMenu help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/help/mod.rs:821](crates/squad-tui/src/help/mod.rs:821) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/now_what.rs:1778](crates/squad-tui/src/now_what.rs:1778) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: Enter selects | TRUE | [crates/squad-tui/src/now_what.rs:1778](crates/squad-tui/src/now_what.rs:1778) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: Tab more actions | TRUE | [crates/squad-tui/src/now_what.rs:1778](crates/squad-tui/src/now_what.rs:1778) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: q/Esc leave result | TRUE | [crates/squad-tui/src/now_what.rs:1778](crates/squad-tui/src/now_what.rs:1778) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/now_what.rs:1778](crates/squad-tui/src/now_what.rs:1778) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: $ / @ normal prompt | TRUE | [crates/squad-tui/src/now_what.rs:1778](crates/squad-tui/src/now_what.rs:1778) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Hidden action shortcuts listed in help still work | TRUE | [crates/squad-tui/src/help/content/guided.rs:120](crates/squad-tui/src/help/content/guided.rs:120) | [crates/squad-tui/src/widgets/menu.rs:157](crates/squad-tui/src/widgets/menu.rs:157) |  |
| Ctrl+C quit | CONDITIONAL | [crates/squad-tui/src/now_what.rs:1778](crates/squad-tui/src/now_what.rs:1778) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Unsaved text requires confirmation; active work interrupts first. |
| Displayed shortcut/Enter: Read action | TRUE | [crates/squad-tui/src/help/menus.rs:26](crates/squad-tui/src/help/menus.rs:26) | [crates/squad-tui/src/now_what.rs:2075](crates/squad-tui/src/now_what.rs:2075) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: ErrorDetails action | TRUE | [crates/squad-tui/src/help/menus.rs:27](crates/squad-tui/src/help/menus.rs:27) | [crates/squad-tui/src/now_what.rs:2060](crates/squad-tui/src/now_what.rs:2060) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: BlowUp action | TRUE | [crates/squad-tui/src/help/menus.rs:28](crates/squad-tui/src/help/menus.rs:28) | [crates/squad-tui/src/now_what.rs:2263](crates/squad-tui/src/now_what.rs:2263) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: Nancy action | TRUE | [crates/squad-tui/src/help/menus.rs:29](crates/squad-tui/src/help/menus.rs:29) | [crates/squad-tui/src/now_what.rs:2263](crates/squad-tui/src/now_what.rs:2263) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: Grill action | TRUE | [crates/squad-tui/src/help/menus.rs:30](crates/squad-tui/src/help/menus.rs:30) | [crates/squad-tui/src/now_what.rs:2263](crates/squad-tui/src/now_what.rs:2263) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: Patch action | TRUE | [crates/squad-tui/src/help/menus.rs:31](crates/squad-tui/src/help/menus.rs:31) | [crates/squad-tui/src/now_what.rs:2263](crates/squad-tui/src/now_what.rs:2263) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: Forge action | TRUE | [crates/squad-tui/src/help/menus.rs:32](crates/squad-tui/src/help/menus.rs:32) | [crates/squad-tui/src/now_what.rs:2263](crates/squad-tui/src/now_what.rs:2263) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: Prd action | TRUE | [crates/squad-tui/src/help/menus.rs:33](crates/squad-tui/src/help/menus.rs:33) | [crates/squad-tui/src/now_what.rs:2263](crates/squad-tui/src/now_what.rs:2263) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: Rematch action | TRUE | [crates/squad-tui/src/help/menus.rs:34](crates/squad-tui/src/help/menus.rs:34) | [crates/squad-tui/src/now_what.rs:2263](crates/squad-tui/src/now_what.rs:2263) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: Ask action | TRUE | [crates/squad-tui/src/help/menus.rs:35](crates/squad-tui/src/help/menus.rs:35) | [crates/squad-tui/src/now_what.rs:2263](crates/squad-tui/src/now_what.rs:2263) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: Models action | TRUE | [crates/squad-tui/src/help/menus.rs:36](crates/squad-tui/src/help/menus.rs:36) | [crates/squad-tui/src/now_what.rs:2160](crates/squad-tui/src/now_what.rs:2160) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: ChangeJudge action | TRUE | [crates/squad-tui/src/help/menus.rs:37](crates/squad-tui/src/help/menus.rs:37) | [crates/squad-tui/src/now_what.rs:2149](crates/squad-tui/src/now_what.rs:2149) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: CheckKey action | TRUE | [crates/squad-tui/src/help/menus.rs:38](crates/squad-tui/src/help/menus.rs:38) | [crates/squad-tui/src/now_what.rs:2144](crates/squad-tui/src/now_what.rs:2144) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: Save action | TRUE | [crates/squad-tui/src/help/menus.rs:39](crates/squad-tui/src/help/menus.rs:39) | [crates/squad-tui/src/now_what.rs:2171](crates/squad-tui/src/now_what.rs:2171) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: Leave action | TRUE | [crates/squad-tui/src/help/menus.rs:40](crates/squad-tui/src/help/menus.rs:40) | [crates/squad-tui/src/now_what.rs:2115](crates/squad-tui/src/now_what.rs:2115) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: Back action | TRUE | [crates/squad-tui/src/help/menus.rs:41](crates/squad-tui/src/help/menus.rs:41) | [crates/squad-tui/src/now_what.rs:2093](crates/squad-tui/src/now_what.rs:2093) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: FreshChain action | TRUE | [crates/squad-tui/src/help/menus.rs:42](crates/squad-tui/src/help/menus.rs:42) | [crates/squad-tui/src/now_what.rs:1982](crates/squad-tui/src/now_what.rs:1982) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: ChainFolder action | TRUE | [crates/squad-tui/src/help/menus.rs:43](crates/squad-tui/src/help/menus.rs:43) | [crates/squad-tui/src/now_what.rs:1982](crates/squad-tui/src/now_what.rs:1982) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |
| Displayed shortcut/Enter: EditPlan action | TRUE | [crates/squad-tui/src/help/menus.rs:44](crates/squad-tui/src/help/menus.rs:44) | [crates/squad-tui/src/now_what.rs:1991](crates/squad-tui/src/now_what.rs:1991) | Only offered, enabled options; widgets/help.rs:374 copies live option.key/action labels. Shared menu dispatch at widgets/menu.rs:149/157; provider actions proceed through cost/quote approval. |

### FollowupConfirm

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Up: Previous choice | TRUE | [crates/squad-tui/src/help/content/guided.rs:146](crates/squad-tui/src/help/content/guided.rs:146) | [crates/squad-tui/src/now_what.rs:1816](crates/squad-tui/src/now_what.rs:1816) |  |
| Down: Next choice | TRUE | [crates/squad-tui/src/help/content/guided.rs:147](crates/squad-tui/src/help/content/guided.rs:147) | [crates/squad-tui/src/now_what.rs:1816](crates/squad-tui/src/now_what.rs:1816) |  |
| Enter: Choose the highlighted option | CONDITIONAL | [crates/squad-tui/src/help/content/guided.rs:148](crates/squad-tui/src/help/content/guided.rs:148) | [crates/squad-tui/src/now_what.rs:1816](crates/squad-tui/src/now_what.rs:1816) | Above confirmation limit Enter always returns to result even if Run is highlighted; while calculating price the Run row is disabled. |
| y: Run this step | CONDITIONAL | [crates/squad-tui/src/help/content/guided.rs:149](crates/squad-tui/src/help/content/guided.rs:149) | [crates/squad-tui/src/now_what.rs:1816](crates/squad-tui/src/now_what.rs:1816) | Quote must have arrived; Run is disabled while quote_pending. |
| q: Back to the result | TRUE | [crates/squad-tui/src/help/content/guided.rs:150](crates/squad-tui/src/help/content/guided.rs:150) | [crates/squad-tui/src/now_what.rs:1816](crates/squad-tui/src/now_what.rs:1816) |  |
| Esc: Back to the result | TRUE | [crates/squad-tui/src/help/content/guided.rs:151](crates/squad-tui/src/help/content/guided.rs:151) | [crates/squad-tui/src/now_what.rs:1816](crates/squad-tui/src/now_what.rs:1816) |  |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/guided.rs:152](crates/squad-tui/src/help/content/guided.rs:152) | [crates/squad-tui/src/now_what.rs:1816](crates/squad-tui/src/now_what.rs:1816) |  |
| Ctrl+C: Exit Squad | CONDITIONAL | [crates/squad-tui/src/help/content/guided.rs:153](crates/squad-tui/src/help/content/guided.rs:153) | [crates/squad-tui/src/now_what.rs:1816](crates/squad-tui/src/now_what.rs:1816) | Outer interrupt cancels active work or pending preflight, or asks to discard draft before exiting; see app.rs:1944–2006. |
| F1 opens FollowupConfirm help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/help/mod.rs:821](crates/squad-tui/src/help/mod.rs:821) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: q/Esc back to result | TRUE | [crates/squad-tui/src/now_what.rs:2429](crates/squad-tui/src/now_what.rs:2429) | [crates/squad-tui/src/now_what.rs:1816](crates/squad-tui/src/now_what.rs:1816) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/now_what.rs:2429](crates/squad-tui/src/now_what.rs:2429) | [crates/squad-tui/src/now_what.rs:1816](crates/squad-tui/src/now_what.rs:1816) |  |
| Under-limit quote footer: Enter run | CONDITIONAL | [crates/squad-tui/src/app.rs:942](crates/squad-tui/src/app.rs:942) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) | True with Run selected, which is selected when quote arrives. Arrows can select Back; Enter then returns. Above limit has an unconditional Enter-to-Back guard. |
| Over-limit footer: Enter back to result | TRUE | [crates/squad-tui/src/app.rs:940](crates/squad-tui/src/app.rs:940) | [crates/squad-tui/src/now_what.rs:1816](crates/squad-tui/src/now_what.rs:1816) |  |
| Over-limit footer: Y approve | TRUE | [crates/squad-tui/src/app.rs:940](crates/squad-tui/src/app.rs:940) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) | Menu lowercases letters; y and Y both choose Run. Daily admission limits still apply. |
| Calculating price: q/Esc back; no approval yet | TRUE | [crates/squad-tui/src/now_what.rs:2441](crates/squad-tui/src/now_what.rs:2441) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) | Run row disabled at now_what.rs:2436; its y shortcut is blocked too. |

### Debate

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:8](crates/squad-tui/src/help/content/modes.rs:8); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:9](crates/squad-tui/src/help/content/modes.rs:9); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:10](crates/squad-tui/src/help/content/modes.rs:10); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:11](crates/squad-tui/src/help/content/modes.rs:11); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $debate tabs or spaces: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:14](crates/squad-tui/src/help/content/modes.rs:14) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:18](crates/squad-tui/src/help/content/modes.rs:18) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:19](crates/squad-tui/src/help/content/modes.rs:19) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export debate: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:20](crates/squad-tui/src/help/content/modes.rs:20) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Debate help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:26](crates/squad-tui/src/help/content/modes.rs:26) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Grill

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:37](crates/squad-tui/src/help/content/modes.rs:37); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:38](crates/squad-tui/src/help/content/modes.rs:38); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:39](crates/squad-tui/src/help/content/modes.rs:39); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:40](crates/squad-tui/src/help/content/modes.rs:40); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $grill Design a backup plan: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:43](crates/squad-tui/src/help/content/modes.rs:43) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:47](crates/squad-tui/src/help/content/modes.rs:47) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:48](crates/squad-tui/src/help/content/modes.rs:48) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export grill: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:49](crates/squad-tui/src/help/content/modes.rs:49) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Grill help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Tournament

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:67](crates/squad-tui/src/help/content/modes.rs:67); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:68](crates/squad-tui/src/help/content/modes.rs:68); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:69](crates/squad-tui/src/help/content/modes.rs:69); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:70](crates/squad-tui/src/help/content/modes.rs:70); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $tournament Design a puzzle game @peers: Start with all entrants voting; omit @peers for one judge | TRUE | [crates/squad-tui/src/help/content/modes.rs:73](crates/squad-tui/src/help/content/modes.rs:73) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:77](crates/squad-tui/src/help/content/modes.rs:77) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:78](crates/squad-tui/src/help/content/modes.rs:78) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export tournament: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:79](crates/squad-tui/src/help/content/modes.rs:79) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Tournament help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:85](crates/squad-tui/src/help/content/modes.rs:85) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |
| @peers F7 toggles ballot progress, entries and critiques | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:86](crates/squad-tui/src/help/content/modes.rs:86) | [crates/squad-tui/src/app.rs:2589](crates/squad-tui/src/app.rs:2589) | F7 opens saved-followup or status-notice details first; only otherwise toggles composed verdict/details. Topic does not mention those priorities. |

### Census

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:97](crates/squad-tui/src/help/content/modes.rs:97); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:98](crates/squad-tui/src/help/content/modes.rs:98); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:99](crates/squad-tui/src/help/content/modes.rs:99); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:100](crates/squad-tui/src/help/content/modes.rs:100); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $census Launch one region first: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:103](crates/squad-tui/src/help/content/modes.rs:103) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:107](crates/squad-tui/src/help/content/modes.rs:107) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:108](crates/squad-tui/src/help/content/modes.rs:108) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export census: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:109](crates/squad-tui/src/help/content/modes.rs:109) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Census help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:115](crates/squad-tui/src/help/content/modes.rs:115) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |
| /continue advances plan pause; quoted replacement edits plan | TRUE | [crates/squad-tui/src/help/content/modes.rs:95](crates/squad-tui/src/help/content/modes.rs:95) | [crates/squad-protocol/src/parser/parser.rs:835](crates/squad-protocol/src/parser/parser.rs:835) |  |

### Crosscheck

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:126](crates/squad-tui/src/help/content/modes.rs:126); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:127](crates/squad-tui/src/help/content/modes.rs:127); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:128](crates/squad-tui/src/help/content/modes.rs:128); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:129](crates/squad-tui/src/help/content/modes.rs:129); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $crosscheck Launch one region first ↵ -- ↵ Recover safely from outages: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:132](crates/squad-tui/src/help/content/modes.rs:132) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:136](crates/squad-tui/src/help/content/modes.rs:136) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:137](crates/squad-tui/src/help/content/modes.rs:137) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export crosscheck: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:138](crates/squad-tui/src/help/content/modes.rs:138) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Crosscheck help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:145](crates/squad-tui/src/help/content/modes.rs:145) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Survey

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:156](crates/squad-tui/src/help/content/modes.rs:156); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:157](crates/squad-tui/src/help/content/modes.rs:157); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:158](crates/squad-tui/src/help/content/modes.rs:158); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:159](crates/squad-tui/src/help/content/modes.rs:159); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $survey Which database fits a small CLI?: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:162](crates/squad-tui/src/help/content/modes.rs:162) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:166](crates/squad-tui/src/help/content/modes.rs:166) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:167](crates/squad-tui/src/help/content/modes.rs:167) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export survey: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:168](crates/squad-tui/src/help/content/modes.rs:168) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Survey help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:174](crates/squad-tui/src/help/content/modes.rs:174) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Probe

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:185](crates/squad-tui/src/help/content/modes.rs:185); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:186](crates/squad-tui/src/help/content/modes.rs:186); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:187](crates/squad-tui/src/help/content/modes.rs:187); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:188](crates/squad-tui/src/help/content/modes.rs:188); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $probe Requests stall; logs can be inspected locally: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:191](crates/squad-tui/src/help/content/modes.rs:191) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:195](crates/squad-tui/src/help/content/modes.rs:195) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:196](crates/squad-tui/src/help/content/modes.rs:196) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export probe: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:197](crates/squad-tui/src/help/content/modes.rs:197) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Probe help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:204](crates/squad-tui/src/help/content/modes.rs:204) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Forge

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:215](crates/squad-tui/src/help/content/modes.rs:215); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:216](crates/squad-tui/src/help/content/modes.rs:216); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:217](crates/squad-tui/src/help/content/modes.rs:217); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:218](crates/squad-tui/src/help/content/modes.rs:218); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $forge Write a launch post: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:221](crates/squad-tui/src/help/content/modes.rs:221) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:225](crates/squad-tui/src/help/content/modes.rs:225) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:226](crates/squad-tui/src/help/content/modes.rs:226) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export forge: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:227](crates/squad-tui/src/help/content/modes.rs:227) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Forge help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:233](crates/squad-tui/src/help/content/modes.rs:233) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Forecast

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:244](crates/squad-tui/src/help/content/modes.rs:244); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:245](crates/squad-tui/src/help/content/modes.rs:245); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:246](crates/squad-tui/src/help/content/modes.rs:246); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:247](crates/squad-tui/src/help/content/modes.rs:247); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $forecast Will we ship by June 30?: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:250](crates/squad-tui/src/help/content/modes.rs:250) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:254](crates/squad-tui/src/help/content/modes.rs:254) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:255](crates/squad-tui/src/help/content/modes.rs:255) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export forecast: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:256](crates/squad-tui/src/help/content/modes.rs:256) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Forecast help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:262](crates/squad-tui/src/help/content/modes.rs:262) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Decide

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:273](crates/squad-tui/src/help/content/modes.rs:273); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:274](crates/squad-tui/src/help/content/modes.rs:274); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:275](crates/squad-tui/src/help/content/modes.rs:275); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:276](crates/squad-tui/src/help/content/modes.rs:276); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $decide Choose a database ↵ -- ↵ SQLite ↵ PostgreSQL: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:279](crates/squad-tui/src/help/content/modes.rs:279) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:283](crates/squad-tui/src/help/content/modes.rs:283) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:284](crates/squad-tui/src/help/content/modes.rs:284) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export decide: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:285](crates/squad-tui/src/help/content/modes.rs:285) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Decide help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:291](crates/squad-tui/src/help/content/modes.rs:291) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Negotiate

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:302](crates/squad-tui/src/help/content/modes.rs:302); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:303](crates/squad-tui/src/help/content/modes.rs:303); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:304](crates/squad-tui/src/help/content/modes.rs:304); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:305](crates/squad-tui/src/help/content/modes.rs:305); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $negotiate Agree a support contract ↵ -- ↵ The vendor wants predictable scope.: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:308](crates/squad-tui/src/help/content/modes.rs:308) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:312](crates/squad-tui/src/help/content/modes.rs:312) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:313](crates/squad-tui/src/help/content/modes.rs:313) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export negotiate: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:314](crates/squad-tui/src/help/content/modes.rs:314) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Negotiate help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:320](crates/squad-tui/src/help/content/modes.rs:320) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### BlowItUp

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:331](crates/squad-tui/src/help/content/modes.rs:331); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:332](crates/squad-tui/src/help/content/modes.rs:332); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:333](crates/squad-tui/src/help/content/modes.rs:333); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:334](crates/squad-tui/src/help/content/modes.rs:334); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $blow_it_up All requests are accepted without authentication.: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:337](crates/squad-tui/src/help/content/modes.rs:337) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:341](crates/squad-tui/src/help/content/modes.rs:341) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:342](crates/squad-tui/src/help/content/modes.rs:342) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export blow_it_up: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:343](crates/squad-tui/src/help/content/modes.rs:343) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens BlowItUp help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:349](crates/squad-tui/src/help/content/modes.rs:349) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### NegativeNancy

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:360](crates/squad-tui/src/help/content/modes.rs:360); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:361](crates/squad-tui/src/help/content/modes.rs:361); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:362](crates/squad-tui/src/help/content/modes.rs:362); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:363](crates/squad-tui/src/help/content/modes.rs:363); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $why_it_fails --rounds 3 All requests are accepted without authentication.: Start the same mode using its plain alias | TRUE | [crates/squad-tui/src/help/content/modes.rs:366](crates/squad-tui/src/help/content/modes.rs:366) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| @all $negative_nancy --rounds 3 All requests are accepted without authentication.: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:370](crates/squad-tui/src/help/content/modes.rs:370) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:374](crates/squad-tui/src/help/content/modes.rs:374) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:375](crates/squad-tui/src/help/content/modes.rs:375) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export negative_nancy: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:376](crates/squad-tui/src/help/content/modes.rs:376) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens NegativeNancy help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:384](crates/squad-tui/src/help/content/modes.rs:384) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |
| $why_it_fails alias, --rounds 1..5, --author nick | TRUE | [crates/squad-tui/src/help/content/modes.rs:382](crates/squad-tui/src/help/content/modes.rs:382) | [crates/squad-protocol/src/parser/types.rs:653](crates/squad-protocol/src/parser/types.rs:653) | Lexer/Verb and parser/new_modes govern this syntax; see collected source inventory for exact entry points. |

### Readback

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:395](crates/squad-tui/src/help/content/modes.rs:395); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:396](crates/squad-tui/src/help/content/modes.rs:396); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:397](crates/squad-tui/src/help/content/modes.rs:397); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:398](crates/squad-tui/src/help/content/modes.rs:398); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $readback The service retains records.: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:401](crates/squad-tui/src/help/content/modes.rs:401) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:405](crates/squad-tui/src/help/content/modes.rs:405) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:406](crates/squad-tui/src/help/content/modes.rs:406) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export readback: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:407](crates/squad-tui/src/help/content/modes.rs:407) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Readback help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:414](crates/squad-tui/src/help/content/modes.rs:414) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |
| /continue leaves unanswered readings open | TRUE | [crates/squad-tui/src/help/content/modes.rs:393](crates/squad-tui/src/help/content/modes.rs:393) | [crates/squad-tui/src/pause.rs:35](crates/squad-tui/src/pause.rs:35) |  |

### Debugging

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:425](crates/squad-tui/src/help/content/modes.rs:425); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:426](crates/squad-tui/src/help/content/modes.rs:426); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:427](crates/squad-tui/src/help/content/modes.rs:427); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:428](crates/squad-tui/src/help/content/modes.rs:428); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $debug Requests stall after deployment ↵ -- ↵ Inspect local logs only: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:431](crates/squad-tui/src/help/content/modes.rs:431) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:435](crates/squad-tui/src/help/content/modes.rs:435) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:436](crates/squad-tui/src/help/content/modes.rs:436) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export debug: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:437](crates/squad-tui/src/help/content/modes.rs:437) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Debugging help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:444](crates/squad-tui/src/help/content/modes.rs:444) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Trace

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:455](crates/squad-tui/src/help/content/modes.rs:455); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:456](crates/squad-tui/src/help/content/modes.rs:456); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:457](crates/squad-tui/src/help/content/modes.rs:457); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:458](crates/squad-tui/src/help/content/modes.rs:458); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $trace When is support available? ↵ -- ↵ Support is available Monday through Friday.: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:461](crates/squad-tui/src/help/content/modes.rs:461) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:465](crates/squad-tui/src/help/content/modes.rs:465) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:466](crates/squad-tui/src/help/content/modes.rs:466) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export trace: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:467](crates/squad-tui/src/help/content/modes.rs:467) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Trace help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:474](crates/squad-tui/src/help/content/modes.rs:474) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Rank

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:485](crates/squad-tui/src/help/content/modes.rs:485); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:486](crates/squad-tui/src/help/content/modes.rs:486); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:487](crates/squad-tui/src/help/content/modes.rs:487); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:488](crates/squad-tui/src/help/content/modes.rs:488); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $rank impact for effort ↵ -- ↵ feature A ↵ feature B ↵ feature C: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:491](crates/squad-tui/src/help/content/modes.rs:491) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:495](crates/squad-tui/src/help/content/modes.rs:495) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:496](crates/squad-tui/src/help/content/modes.rs:496) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export rank: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:497](crates/squad-tui/src/help/content/modes.rs:497) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Rank help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:503](crates/squad-tui/src/help/content/modes.rs:503) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Tune

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:514](crates/squad-tui/src/help/content/modes.rs:514); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:515](crates/squad-tui/src/help/content/modes.rs:515); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:516](crates/squad-tui/src/help/content/modes.rs:516); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:517](crates/squad-tui/src/help/content/modes.rs:517); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $tune Answer in one concise sentence ↵ -- ↵ Summarize a support ticket: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:520](crates/squad-tui/src/help/content/modes.rs:520) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:524](crates/squad-tui/src/help/content/modes.rs:524) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:525](crates/squad-tui/src/help/content/modes.rs:525) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export tune: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:526](crates/squad-tui/src/help/content/modes.rs:526) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Tune help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:533](crates/squad-tui/src/help/content/modes.rs:533) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### BassAckwardsPrd

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/modes.rs:544](crates/squad-tui/src/help/content/modes.rs:544); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Esc: Back one step; press twice to stop a contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:545](crates/squad-tui/src/help/content/modes.rs:545); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Two Esc presses stop only after higher-priority completion/history/quotes/notice overlays are gone, and within two seconds (app.rs:1549). In guided material entry Esc goes to the mode menu. |
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/modes.rs:546](crates/squad-tui/src/help/content/modes.rs:546); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/modes.rs:547](crates/squad-tui/src/help/content/modes.rs:547); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| @all $bass_ackwards_prd Our CLI is installed by 1000 teams: Start (use your configured roster) | TRUE | [crates/squad-tui/src/help/content/modes.rs:550](crates/squad-tui/src/help/content/modes.rs:550) | [crates/squad-protocol/src/requests.rs:430](crates/squad-protocol/src/requests.rs:430) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /stop: Stop active work | TRUE | [crates/squad-tui/src/help/content/modes.rs:554](crates/squad-tui/src/help/content/modes.rs:554) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/modes.rs:555](crates/squad-tui/src/help/content/modes.rs:555) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export bass_ackwards_prd: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/modes.rs:556](crates/squad-tui/src/help/content/modes.rs:556) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens BassAckwardsPrd help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Esc twice within two seconds also stops active contest | CONDITIONAL | [crates/squad-tui/src/help/content/modes.rs:562](crates/squad-tui/src/help/content/modes.rs:562) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | True only after dismissing higher-priority notice/completion/history/quotes; the mode tip does not name those conditions. |
| Room footer: Ctrl+F search | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F6 focus | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Mode shown in unobstructed room; modal variants have their own rows above. |
| Room footer: Ctrl+C stop while active | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Mode shown in unobstructed room; modal variants have their own rows above. |

### Participants

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F8: Models: identity and usage | TRUE | [crates/squad-tui/src/help/content/panels.rs:8](crates/squad-tui/src/help/content/panels.rs:8); [crates/squad-tui/src/help/bindings.rs:188](crates/squad-tui/src/help/bindings.rs:188) | [crates/squad-tui/src/app.rs:2477](crates/squad-tui/src/app.rs:2477) |  |
| Up: Previous | TRUE | [crates/squad-tui/src/help/content/panels.rs:9](crates/squad-tui/src/help/content/panels.rs:9); [crates/squad-tui/src/help/bindings.rs:211](crates/squad-tui/src/help/bindings.rs:211) | [crates/squad-tui/src/app.rs:2477](crates/squad-tui/src/app.rs:2477) |  |
| Down: Next | TRUE | [crates/squad-tui/src/help/content/panels.rs:10](crates/squad-tui/src/help/content/panels.rs:10); [crates/squad-tui/src/help/bindings.rs:212](crates/squad-tui/src/help/bindings.rs:212) | [crates/squad-tui/src/app.rs:2477](crates/squad-tui/src/app.rs:2477) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/panels.rs:12](crates/squad-tui/src/help/content/panels.rs:12) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Participants help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Room footer: Ctrl+F search | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: F6 focus | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: ? help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:904](crates/squad-tui/src/ui.rs:904) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Rendered only if width permits. |
| Room footer: Ctrl+C quit | CONDITIONAL | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Active work/preview or unsaved draft changes this to cancel/confirm. Render only tests active execution when relabelling quit to stop. |
| Room footer when paused: End back to live | DEAD | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | Status details sends End to the end of its own text; other read-only surfaces swallow End. Neither resumes transcript follow. |
| Footer: Up/Down choose member | TRUE | [crates/squad-tui/src/ui.rs:947](crates/squad-tui/src/ui.rs:947) | [crates/squad-tui/src/app.rs:2477](crates/squad-tui/src/app.rs:2477) |  |
| Footer: Esc / q / F8 close | TRUE | [crates/squad-tui/src/ui.rs:947](crates/squad-tui/src/ui.rs:947) | [crates/squad-tui/src/app.rs:2477](crates/squad-tui/src/app.rs:2477) |  |

### Debug

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F12: Diagnostics | TRUE | [crates/squad-tui/src/help/content/panels.rs:24](crates/squad-tui/src/help/content/panels.rs:24); [crates/squad-tui/src/help/bindings.rs:198](crates/squad-tui/src/help/bindings.rs:198) | [crates/squad-tui/src/app.rs:2639](crates/squad-tui/src/app.rs:2639) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/panels.rs:27](crates/squad-tui/src/help/content/panels.rs:27) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Debug help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Room footer: Ctrl+F search | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: F6 focus | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: ? help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:904](crates/squad-tui/src/ui.rs:904) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Rendered only if width permits. |
| Room footer: Ctrl+C quit | CONDITIONAL | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Active work/preview or unsaved draft changes this to cancel/confirm. Render only tests active execution when relabelling quit to stop. |
| Room footer when paused: End back to live | DEAD | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | Status details sends End to the end of its own text; other read-only surfaces swallow End. Neither resumes transcript follow. |
| Footer: Esc / q / F12 close | TRUE | [crates/squad-tui/src/widgets/debug.rs:13](crates/squad-tui/src/widgets/debug.rs:13) | [crates/squad-tui/src/app.rs:2639](crates/squad-tui/src/app.rs:2639) |  |

### Grid

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F5: Grid | TRUE | [crates/squad-tui/src/help/content/panels.rs:36](crates/squad-tui/src/help/content/panels.rs:36); [crates/squad-tui/src/help/bindings.rs:196](crates/squad-tui/src/help/bindings.rs:196) | [crates/squad-tui/src/app.rs:2543](crates/squad-tui/src/app.rs:2543) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/panels.rs:39](crates/squad-tui/src/help/content/panels.rs:39) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Grid help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### Detail

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F7: Details | TRUE | [crates/squad-tui/src/help/content/panels.rs:48](crates/squad-tui/src/help/content/panels.rs:48); [crates/squad-tui/src/help/bindings.rs:195](crates/squad-tui/src/help/bindings.rs:195) | [crates/squad-tui/src/app.rs:2584](crates/squad-tui/src/app.rs:2584) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/panels.rs:51](crates/squad-tui/src/help/content/panels.rs:51) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Detail help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### TraceClaim

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F9: Trace claim | TRUE | [crates/squad-tui/src/help/content/panels.rs:60](crates/squad-tui/src/help/content/panels.rs:60); [crates/squad-tui/src/help/bindings.rs:197](crates/squad-tui/src/help/bindings.rs:197) | [crates/squad-tui/src/app.rs:2460](crates/squad-tui/src/app.rs:2460) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/panels.rs:63](crates/squad-tui/src/help/content/panels.rs:63) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens TraceClaim help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Missing retained evidence: F9 selects another claim when available | TRUE | [crates/squad-tui/src/help/details.rs:109](crates/squad-tui/src/help/details.rs:109) | [crates/squad-tui/src/app.rs:1770](crates/squad-tui/src/app.rs:1770) |  |
| Missing retained evidence: Esc closes help | TRUE | [crates/squad-tui/src/help/details.rs:109](crates/squad-tui/src/help/details.rs:109) | [crates/squad-tui/src/widgets/help.rs:764](crates/squad-tui/src/widgets/help.rs:764) |  |
| Missing retained evidence: Ctrl+C exits | CONDITIONAL | [crates/squad-tui/src/help/details.rs:109](crates/squad-tui/src/help/details.rs:109) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Stops work or confirms discard first. |

### Verdict

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F7: Details | TRUE | [crates/squad-tui/src/help/content/panels.rs:72](crates/squad-tui/src/help/content/panels.rs:72); [crates/squad-tui/src/help/bindings.rs:195](crates/squad-tui/src/help/bindings.rs:195) | [crates/squad-tui/src/app.rs:2584](crates/squad-tui/src/app.rs:2584) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/panels.rs:75](crates/squad-tui/src/help/content/panels.rs:75) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Verdict help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### Reports

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| PgUp: Page up | TRUE | [crates/squad-tui/src/help/content/panels.rs:85](crates/squad-tui/src/help/content/panels.rs:85); [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/panels.rs:86](crates/squad-tui/src/help/content/panels.rs:86); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| Ctrl+F: Search | TRUE | [crates/squad-tui/src/help/content/panels.rs:87](crates/squad-tui/src/help/content/panels.rs:87); [crates/squad-tui/src/help/bindings.rs:202](crates/squad-tui/src/help/bindings.rs:202) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/panels.rs:89](crates/squad-tui/src/help/content/panels.rs:89) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Reports help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### Actions

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/panels.rs:99](crates/squad-tui/src/help/content/panels.rs:99); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/app.rs:2504](crates/squad-tui/src/app.rs:2504) |  |
| Space: Select reply | TRUE | [crates/squad-tui/src/help/content/panels.rs:100](crates/squad-tui/src/help/content/panels.rs:100); [crates/squad-tui/src/help/bindings.rs:223](crates/squad-tui/src/help/bindings.rs:223) | [crates/squad-tui/src/app.rs:2504](crates/squad-tui/src/app.rs:2504) |  |
| Ctrl+Y: Copy | TRUE | [crates/squad-tui/src/help/content/panels.rs:101](crates/squad-tui/src/help/content/panels.rs:101); [crates/squad-tui/src/help/bindings.rs:203](crates/squad-tui/src/help/bindings.rs:203) | [crates/squad-tui/src/app.rs:2504](crates/squad-tui/src/app.rs:2504) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/panels.rs:103](crates/squad-tui/src/help/content/panels.rs:103) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Actions help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Room footer: Ctrl+F search | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: F6 focus | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: ? help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:904](crates/squad-tui/src/ui.rs:904) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Rendered only if width permits. |
| Room footer: Ctrl+C quit | CONDITIONAL | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Active work/preview or unsaved draft changes this to cancel/confirm. Render only tests active execution when relabelling quit to stop. |
| Room footer when paused: End back to live | DEAD | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | Status details sends End to the end of its own text; other read-only surfaces swallow End. Neither resumes transcript follow. |

### Case

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/panels.rs:114](crates/squad-tui/src/help/content/panels.rs:114); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/panels.rs:115](crates/squad-tui/src/help/content/panels.rs:115); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/panels.rs:118](crates/squad-tui/src/help/content/panels.rs:118) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export room: Export transcript and evidence | TRUE | [crates/squad-tui/src/help/content/panels.rs:119](crates/squad-tui/src/help/content/panels.rs:119) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Case help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### CensusReport

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/panels.rs:131](crates/squad-tui/src/help/content/panels.rs:131); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/panels.rs:132](crates/squad-tui/src/help/content/panels.rs:132); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/panels.rs:135](crates/squad-tui/src/help/content/panels.rs:135) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export census: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/panels.rs:136](crates/squad-tui/src/help/content/panels.rs:136) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens CensusReport help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### CrosscheckReport

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/panels.rs:151](crates/squad-tui/src/help/content/panels.rs:151); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/panels.rs:152](crates/squad-tui/src/help/content/panels.rs:152); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/panels.rs:155](crates/squad-tui/src/help/content/panels.rs:155) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export crosscheck: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/panels.rs:156](crates/squad-tui/src/help/content/panels.rs:156) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens CrosscheckReport help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### SurveyReport

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/panels.rs:171](crates/squad-tui/src/help/content/panels.rs:171); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/panels.rs:172](crates/squad-tui/src/help/content/panels.rs:172); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/panels.rs:175](crates/squad-tui/src/help/content/panels.rs:175) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export survey: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/panels.rs:176](crates/squad-tui/src/help/content/panels.rs:176) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens SurveyReport help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### ProbeReport

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/panels.rs:191](crates/squad-tui/src/help/content/panels.rs:191); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| PgDn: Page down | TRUE | [crates/squad-tui/src/help/content/panels.rs:192](crates/squad-tui/src/help/content/panels.rs:192); [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | [crates/squad-tui/src/app.rs:2648](crates/squad-tui/src/app.rs:2648) |  |
| /save: Save selected result | FALSE | [crates/squad-tui/src/help/content/panels.rs:195](crates/squad-tui/src/help/content/panels.rs:195) | [crates/squad-tui/src/save.rs:127](crates/squad-tui/src/save.rs:127) | Help says “Save selected result/content”. Actual dispatch selects latest finished/picked contest first: “if let Some((id, kind)) = latest” (135), returning its SaveJob before consulting focused at 303. Space multi-selection is never read by save::plan. A focused older result/message is not necessarily what gets saved. |
| /export probe: Export latest contest transcript and evidence for this mode | TRUE | [crates/squad-tui/src/help/content/panels.rs:196](crates/squad-tui/src/help/content/panels.rs:196) | [crates/squad-tui/src/app.rs:652](crates/squad-tui/src/app.rs:652) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens ProbeReport help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### Composer

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Ctrl+U: Clear to line start | TRUE | [crates/squad-tui/src/help/content/room.rs:8](crates/squad-tui/src/help/content/room.rs:8); [crates/squad-tui/src/help/bindings.rs:215](crates/squad-tui/src/help/bindings.rs:215) | [crates/squad-tui/src/app.rs:2744](crates/squad-tui/src/app.rs:2744) |  |
| F6: Focus | TRUE | [crates/squad-tui/src/help/content/room.rs:9](crates/squad-tui/src/help/content/room.rs:9); [crates/squad-tui/src/help/bindings.rs:187](crates/squad-tui/src/help/bindings.rs:187) | [crates/squad-tui/src/app.rs:2658](crates/squad-tui/src/app.rs:2658) |  |
| Tab: Complete | TRUE | [crates/squad-tui/src/help/content/room.rs:10](crates/squad-tui/src/help/content/room.rs:10); [crates/squad-tui/src/help/bindings.rs:222](crates/squad-tui/src/help/bindings.rs:222) | [crates/squad-tui/src/app.rs:2423](crates/squad-tui/src/app.rs:2423) |  |
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/room.rs:11](crates/squad-tui/src/help/content/room.rs:11); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/app.rs:2454](crates/squad-tui/src/app.rs:2454) |  |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/room.rs:12](crates/squad-tui/src/help/content/room.rs:12); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/room.rs:14](crates/squad-tui/src/help/content/room.rs:14) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| Ctrl+J: newline | TRUE | [crates/squad-tui/src/help/bindings.rs:279](crates/squad-tui/src/help/bindings.rs:279) | [crates/squad-tui/src/input_events.rs:38](crates/squad-tui/src/input_events.rs:38) |  |
| Alt+Enter: newline | TRUE | [crates/squad-tui/src/help/bindings.rs:287](crates/squad-tui/src/help/bindings.rs:287) | [crates/squad-tui/src/input_events.rs:35](crates/squad-tui/src/input_events.rs:35) |  |
| Ctrl+A: select all input | TRUE | [crates/squad-tui/src/help/bindings.rs:311](crates/squad-tui/src/help/bindings.rs:311) | [crates/squad-tui/src/input_events.rs:43](crates/squad-tui/src/input_events.rs:43) |  |
| Ctrl+U: clear to line start | TRUE | [crates/squad-tui/src/help/bindings.rs:216](crates/squad-tui/src/help/bindings.rs:216) | [crates/squad-tui/src/input_events.rs:48](crates/squad-tui/src/input_events.rs:48) |  |
| Ctrl+W: delete previous word | TRUE | [crates/squad-tui/src/help/bindings.rs:255](crates/squad-tui/src/help/bindings.rs:255) | [crates/squad-tui/src/input_events.rs:49](crates/squad-tui/src/input_events.rs:49) |  |
| Ctrl+K: delete to end of line | TRUE | [crates/squad-tui/src/help/bindings.rs:263](crates/squad-tui/src/help/bindings.rs:263) | [crates/squad-tui/src/input_events.rs:50](crates/squad-tui/src/input_events.rs:50) |  |
| Ctrl+E: end of line | TRUE | [crates/squad-tui/src/help/bindings.rs:271](crates/squad-tui/src/help/bindings.rs:271) | [crates/squad-tui/src/input_events.rs:51](crates/squad-tui/src/input_events.rs:51) |  |
| Alt+Up: recall previous input | TRUE | [crates/squad-tui/src/help/bindings.rs:236](crates/squad-tui/src/help/bindings.rs:236) | [crates/squad-tui/src/input_events.rs:44](crates/squad-tui/src/input_events.rs:44) |  |
| Alt+Down: recall next input | TRUE | [crates/squad-tui/src/help/bindings.rs:243](crates/squad-tui/src/help/bindings.rs:243) | [crates/squad-tui/src/input_events.rs:47](crates/squad-tui/src/input_events.rs:47) |  |
| Left: move cursor left | TRUE | [crates/squad-tui/src/help/bindings.rs:463](crates/squad-tui/src/help/bindings.rs:463) | [crates/squad-tui/src/input_events.rs:52](crates/squad-tui/src/input_events.rs:52) |  |
| Right: move cursor right | TRUE | [crates/squad-tui/src/help/bindings.rs:471](crates/squad-tui/src/help/bindings.rs:471) | [crates/squad-tui/src/input_events.rs:53](crates/squad-tui/src/input_events.rs:53) |  |
| Home: line start | TRUE | [crates/squad-tui/src/help/bindings.rs:479](crates/squad-tui/src/help/bindings.rs:479) | [crates/squad-tui/src/input_events.rs:56](crates/squad-tui/src/input_events.rs:56) |  |
| Backspace: delete previous character | TRUE | [crates/squad-tui/src/help/bindings.rs:487](crates/squad-tui/src/help/bindings.rs:487) | [crates/squad-tui/src/input_events.rs:58](crates/squad-tui/src/input_events.rs:58) |  |
| Delete: delete next character | TRUE | [crates/squad-tui/src/help/bindings.rs:495](crates/squad-tui/src/help/bindings.rs:495) | [crates/squad-tui/src/input_events.rs:59](crates/squad-tui/src/input_events.rs:59) |  |
| Shift+Left: extend/select input | TRUE | [crates/squad-tui/src/help/bindings.rs:319](crates/squad-tui/src/help/bindings.rs:319) | [crates/squad-tui/src/input_events.rs:52](crates/squad-tui/src/input_events.rs:52) |  |
| Shift+Right: extend/select input | TRUE | [crates/squad-tui/src/help/bindings.rs:327](crates/squad-tui/src/help/bindings.rs:327) | [crates/squad-tui/src/input_events.rs:53](crates/squad-tui/src/input_events.rs:53) |  |
| Shift+Up: extend/select input | TRUE | [crates/squad-tui/src/help/bindings.rs:335](crates/squad-tui/src/help/bindings.rs:335) | [crates/squad-tui/src/input_events.rs:54](crates/squad-tui/src/input_events.rs:54) |  |
| Shift+Down: extend/select input | TRUE | [crates/squad-tui/src/help/bindings.rs:343](crates/squad-tui/src/help/bindings.rs:343) | [crates/squad-tui/src/input_events.rs:55](crates/squad-tui/src/input_events.rs:55) |  |
| Shift+Home: extend/select input | TRUE | [crates/squad-tui/src/help/bindings.rs:351](crates/squad-tui/src/help/bindings.rs:351) | [crates/squad-tui/src/input_events.rs:56](crates/squad-tui/src/input_events.rs:56) |  |
| Shift+End: extend/select input | TRUE | [crates/squad-tui/src/help/bindings.rs:359](crates/squad-tui/src/help/bindings.rs:359) | [crates/squad-tui/src/input_events.rs:57](crates/squad-tui/src/input_events.rs:57) |  |
| Shift+Enter: newline in composer (Kitty) | TRUE | [crates/squad-tui/src/help/bindings.rs:250](crates/squad-tui/src/help/bindings.rs:250) | [crates/squad-tui/src/input_events.rs:35](crates/squad-tui/src/input_events.rs:35) | Help explicitly qualifies the terminal protocol. |
| Up / Down: recall submitted history on first / last line | TRUE | [crates/squad-tui/src/help/bindings.rs:295](crates/squad-tui/src/help/bindings.rs:295) | [crates/squad-tui/src/widgets/input.rs:354](crates/squad-tui/src/widgets/input.rs:354) |  |
| Esc restores draft recalled from history | CONDITIONAL | [crates/squad-tui/src/help/bindings.rs:303](crates/squad-tui/src/help/bindings.rs:303) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Only after suggestions are closed; completion_open takes priority over history. |
| Ctrl+R inserts last recipients and focuses composer | TRUE | [crates/squad-tui/src/help/bindings.rs:391](crates/squad-tui/src/help/bindings.rs:391) | [crates/squad-tui/src/app.rs:2671](crates/squad-tui/src/app.rs:2671) |  |
| Left click focuses composer/transcript and selects clicked reply | TRUE | [crates/squad-tui/src/help/bindings.rs:383](crates/squad-tui/src/help/bindings.rs:383) | [crates/squad-tui/src/app.rs:2192](crates/squad-tui/src/app.rs:2192) |  |
| Mouse wheel scrolls transcript/roster under pointer | TRUE | [crates/squad-tui/src/help/bindings.rs:375](crates/squad-tui/src/help/bindings.rs:375) | [crates/squad-tui/src/app.rs:2221](crates/squad-tui/src/app.rs:2221) |  |
| Ctrl+L clears and repaints | TRUE | [crates/squad-tui/src/help/bindings.rs:164](crates/squad-tui/src/help/bindings.rs:164) | [crates/squad-tui/src/app.rs:2260](crates/squad-tui/src/app.rs:2260) |  |
| Ctrl+Z shows suspension-unavailable notice | TRUE | [crates/squad-tui/src/help/bindings.rs:171](crates/squad-tui/src/help/bindings.rs:171) | [crates/squad-tui/src/app.rs:2265](crates/squad-tui/src/app.rs:2265) |  |
| g: Global keys in help (explicitly says in help) | TRUE | [crates/squad-tui/src/help/bindings.rs:399](crates/squad-tui/src/help/bindings.rs:399) | [crates/squad-tui/src/widgets/help.rs:786](crates/squad-tui/src/widgets/help.rs:786) |  |
| /: Filter topics (listed in composer keyboard reference) | FALSE | [crates/squad-tui/src/help/mod.rs:786](crates/squad-tui/src/help/mod.rs:786) | [crates/squad-tui/src/input_events.rs:60](crates/squad-tui/src/input_events.rs:60) | Help says “/: Filter topics”; on the composer / is inserted into input. Only the help reader uses / to filter (help.rs:806). |
| F1 opens Composer help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Ctrl+F search | TRUE | [crates/squad-tui/src/help/bindings.rs:735](crates/squad-tui/src/help/bindings.rs:735) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) |  |
| Footer: F6 focus | TRUE | [crates/squad-tui/src/help/bindings.rs:735](crates/squad-tui/src/help/bindings.rs:735) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/help/bindings.rs:735](crates/squad-tui/src/help/bindings.rs:735) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) |  |
| Footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/help/bindings.rs:735](crates/squad-tui/src/help/bindings.rs:735) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) |  |
| Footer: Ctrl+C quit (idle) | CONDITIONAL | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1996](crates/squad-tui/src/app.rs:1996) | Draft => discard confirmation. Footer switches to stop for execution_in_flight/active_contest, but awaiting_ack-only and a manual preflight are not checked. |

### Transcript

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F6: Focus | TRUE | [crates/squad-tui/src/help/content/room.rs:24](crates/squad-tui/src/help/content/room.rs:24); [crates/squad-tui/src/help/bindings.rs:187](crates/squad-tui/src/help/bindings.rs:187) | [crates/squad-tui/src/app.rs:2494](crates/squad-tui/src/app.rs:2494) |  |
| Space: Select reply | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:25](crates/squad-tui/src/help/content/room.rs:25); [crates/squad-tui/src/help/bindings.rs:223](crates/squad-tui/src/help/bindings.rs:223) | [crates/squad-tui/src/app.rs:2494](crates/squad-tui/src/app.rs:2494) | Focused eligible ordinary reply required. Retry requires unretried failed ordinary work; stop requires running reply; streaming reply cannot be selected. Only the error/retry topic states these qualifications. |
| t: Retry reply | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:26](crates/squad-tui/src/help/content/room.rs:26); [crates/squad-tui/src/help/bindings.rs:224](crates/squad-tui/src/help/bindings.rs:224) | [crates/squad-tui/src/app.rs:2494](crates/squad-tui/src/app.rs:2494) | Focused eligible ordinary reply required. Retry requires unretried failed ordinary work; stop requires running reply; streaming reply cannot be selected. Only the error/retry topic states these qualifications. |
| r: Regenerate reply | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:27](crates/squad-tui/src/help/content/room.rs:27); [crates/squad-tui/src/help/bindings.rs:225](crates/squad-tui/src/help/bindings.rs:225) | [crates/squad-tui/src/app.rs:2494](crates/squad-tui/src/app.rs:2494) | Focused eligible ordinary reply required. Retry requires unretried failed ordinary work; stop requires running reply; streaming reply cannot be selected. Only the error/retry topic states these qualifications. |
| x: Stop reply | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:28](crates/squad-tui/src/help/content/room.rs:28); [crates/squad-tui/src/help/bindings.rs:232](crates/squad-tui/src/help/bindings.rs:232) | [crates/squad-tui/src/app.rs:2494](crates/squad-tui/src/app.rs:2494) | Focused eligible ordinary reply required. Retry requires unretried failed ordinary work; stop requires running reply; streaming reply cannot be selected. Only the error/retry topic states these qualifications. |
| Ctrl+Y: Copy | TRUE | [crates/squad-tui/src/help/content/room.rs:29](crates/squad-tui/src/help/content/room.rs:29); [crates/squad-tui/src/help/bindings.rs:203](crates/squad-tui/src/help/bindings.rs:203) | [crates/squad-tui/src/app.rs:2494](crates/squad-tui/src/app.rs:2494) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/room.rs:31](crates/squad-tui/src/help/content/room.rs:31) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Transcript help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Ctrl+F search | TRUE | [crates/squad-tui/src/help/bindings.rs:735](crates/squad-tui/src/help/bindings.rs:735) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) |  |
| Footer: F6 focus | TRUE | [crates/squad-tui/src/help/bindings.rs:735](crates/squad-tui/src/help/bindings.rs:735) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) |  |
| Footer: ? help | TRUE | [crates/squad-tui/src/help/bindings.rs:735](crates/squad-tui/src/help/bindings.rs:735) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) |  |
| Footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/help/bindings.rs:735](crates/squad-tui/src/help/bindings.rs:735) | [crates/squad-tui/src/app.rs:2361](crates/squad-tui/src/app.rs:2361) |  |
| q quits | CONDITIONAL | [crates/squad-tui/src/help/bindings.rs:451](crates/squad-tui/src/help/bindings.rs:451) | [crates/squad-tui/src/app.rs:2667](crates/squad-tui/src/app.rs:2667) | Unsaved composer draft or export opens discard confirmation. |
| Footer: Ctrl+C stop (active work) | TRUE | [crates/squad-tui/src/ui.rs:879](crates/squad-tui/src/ui.rs:879) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) |  |

### Search

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Ctrl+F: Search | TRUE | [crates/squad-tui/src/help/content/room.rs:41](crates/squad-tui/src/help/content/room.rs:41); [crates/squad-tui/src/help/bindings.rs:202](crates/squad-tui/src/help/bindings.rs:202) | [crates/squad-tui/src/app.rs:1472](crates/squad-tui/src/app.rs:1472) |  |
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/room.rs:42](crates/squad-tui/src/help/content/room.rs:42); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/app.rs:1478](crates/squad-tui/src/app.rs:1478) |  |
| Up: Previous | TRUE | [crates/squad-tui/src/help/content/room.rs:43](crates/squad-tui/src/help/content/room.rs:43); [crates/squad-tui/src/help/bindings.rs:211](crates/squad-tui/src/help/bindings.rs:211) | [crates/squad-tui/src/app.rs:1472](crates/squad-tui/src/app.rs:1472) |  |
| Down: Next | TRUE | [crates/squad-tui/src/help/content/room.rs:44](crates/squad-tui/src/help/content/room.rs:44); [crates/squad-tui/src/help/bindings.rs:212](crates/squad-tui/src/help/bindings.rs:212) | [crates/squad-tui/src/app.rs:1472](crates/squad-tui/src/app.rs:1472) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/room.rs:45](crates/squad-tui/src/help/content/room.rs:45); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1472](crates/squad-tui/src/app.rs:1472) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/room.rs:47](crates/squad-tui/src/help/content/room.rs:47) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Search help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Enter/Down next | TRUE | [crates/squad-tui/src/search.rs:183](crates/squad-tui/src/search.rs:183) | [crates/squad-tui/src/app.rs:1472](crates/squad-tui/src/app.rs:1472) |  |
| Footer: Up/Shift+Enter previous | TRUE | [crates/squad-tui/src/search.rs:183](crates/squad-tui/src/search.rs:183) | [crates/squad-tui/src/app.rs:1472](crates/squad-tui/src/app.rs:1472) |  |
| Footer: Esc close | TRUE | [crates/squad-tui/src/search.rs:183](crates/squad-tui/src/search.rs:183) | [crates/squad-tui/src/app.rs:1472](crates/squad-tui/src/app.rs:1472) |  |
| Room footer: F6 focus | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2374](crates/squad-tui/src/app.rs:2374) | search_key ignores F6 and returns; app does not fall through. |
| Room footer while paused: End back to live | DEAD | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | [crates/squad-tui/src/app.rs:2374](crates/squad-tui/src/app.rs:2374) | Search owns the key and ignores End. |

### Typeahead

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Tab: Complete | TRUE | [crates/squad-tui/src/help/content/room.rs:57](crates/squad-tui/src/help/content/room.rs:57); [crates/squad-tui/src/help/bindings.rs:222](crates/squad-tui/src/help/bindings.rs:222) | [crates/squad-tui/src/app.rs:2394](crates/squad-tui/src/app.rs:2394) |  |
| Up: Previous | TRUE | [crates/squad-tui/src/help/content/room.rs:58](crates/squad-tui/src/help/content/room.rs:58); [crates/squad-tui/src/help/bindings.rs:211](crates/squad-tui/src/help/bindings.rs:211) | [crates/squad-tui/src/app.rs:2394](crates/squad-tui/src/app.rs:2394) |  |
| Down: Next | TRUE | [crates/squad-tui/src/help/content/room.rs:59](crates/squad-tui/src/help/content/room.rs:59); [crates/squad-tui/src/help/bindings.rs:212](crates/squad-tui/src/help/bindings.rs:212) | [crates/squad-tui/src/app.rs:2394](crates/squad-tui/src/app.rs:2394) |  |
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/room.rs:60](crates/squad-tui/src/help/content/room.rs:60); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/app.rs:2394](crates/squad-tui/src/app.rs:2394) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/room.rs:61](crates/squad-tui/src/help/content/room.rs:61); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:2394](crates/squad-tui/src/app.rs:2394) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/room.rs:63](crates/squad-tui/src/help/content/room.rs:63) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Typeahead help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/help/content/room.rs:55](crates/squad-tui/src/help/content/room.rs:55) | [crates/squad-tui/src/app.rs:2394](crates/squad-tui/src/app.rs:2394) |  |
| Footer: Shift+Tab previous suggestion | TRUE | [crates/squad-tui/src/help/content/room.rs:55](crates/squad-tui/src/help/content/room.rs:55) | [crates/squad-tui/src/app.rs:2394](crates/squad-tui/src/app.rs:2394) |  |
| Footer: Esc closes suggestions | TRUE | [crates/squad-tui/src/help/content/room.rs:55](crates/squad-tui/src/help/content/room.rs:55) | [crates/squad-tui/src/app.rs:2394](crates/squad-tui/src/app.rs:2394) |  |
| Enter accepts a selected suggestion | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:55](crates/squad-tui/src/help/content/room.rs:55) | [crates/squad-tui/src/app.rs:2434](crates/squad-tui/src/app.rs:2434) | enter_accepts_completion may return false and submit the input instead (typeahead.rs). |
| Tab opens starter menu | TRUE | [crates/squad-tui/src/help/content/room.rs:55](crates/squad-tui/src/help/content/room.rs:55) | [crates/squad-tui/src/app.rs:2423](crates/squad-tui/src/app.rs:2423) |  |
| Tab: Complete | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:57](crates/squad-tui/src/help/content/room.rs:57) | [crates/squad-tui/src/app.rs:2423](crates/squad-tui/src/app.rs:2423) | First Tab opens/selects; a subsequent Tab accepts after completion_tabbed is set. |

### Confirm

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| y: Confirm plan | TRUE | [crates/squad-tui/src/help/content/room.rs:73](crates/squad-tui/src/help/content/room.rs:73); [crates/squad-tui/src/help/bindings.rs:233](crates/squad-tui/src/help/bindings.rs:233) | [crates/squad-tui/src/app.rs:2679](crates/squad-tui/src/app.rs:2679) |  |
| n: Cancel plan | TRUE | [crates/squad-tui/src/help/content/room.rs:74](crates/squad-tui/src/help/content/room.rs:74); [crates/squad-tui/src/help/bindings.rs:234](crates/squad-tui/src/help/bindings.rs:234) | [crates/squad-tui/src/app.rs:2679](crates/squad-tui/src/app.rs:2679) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/room.rs:75](crates/squad-tui/src/help/content/room.rs:75); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:1609](crates/squad-tui/src/app.rs:1609) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/room.rs:77](crates/squad-tui/src/help/content/room.rs:77) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Confirm help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Room footer: Ctrl+F search | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: F6 focus | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: ? help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:904](crates/squad-tui/src/ui.rs:904) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Rendered only if width permits. |
| Room footer: Ctrl+C quit | CONDITIONAL | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Active work/preview or unsaved draft changes this to cancel/confirm. Render only tests active execution when relabelling quit to stop. |
| Room footer when paused: End back to live | DEAD | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | Status details sends End to the end of its own text; other read-only surfaces swallow End. Neither resumes transcript follow. |
| “Enter runs work inside your limit” | FALSE | [crates/squad-tui/src/help/content/room.rs:71](crates/squad-tui/src/help/content/room.rs:71) | [crates/squad-tui/src/app.rs:2686](crates/squad-tui/src/app.rs:2686) | For a displayed ordinary manual preflight, confirm is false for Enter unless recovery_review; it queues cancellation (“Enter: Back to edit the request”, preflight.rs:347). Core-auto-confirmed plans do not need a key here. |
| “Enter ... never approves work above it” | FALSE | [crates/squad-tui/src/help/content/room.rs:71](crates/squad-tui/src/help/content/room.rs:71) | [crates/squad-tui/src/app.rs:2686](crates/squad-tui/src/app.rs:2686) | recovery_review makes Enter approve with no estimated_usd comparison here. HelpState even replaces the dynamic notice to “Enter / y approves the displayed plan and cost” (widgets/help.rs:408). |
| Footer: Enter back to edit request | TRUE | [crates/squad-tui/src/widgets/preflight.rs:347](crates/squad-tui/src/widgets/preflight.rs:347) | [crates/squad-tui/src/app.rs:2679](crates/squad-tui/src/app.rs:2679) |  |
| Footer: Y Confirm | TRUE | [crates/squad-tui/src/widgets/preflight.rs:347](crates/squad-tui/src/widgets/preflight.rs:347) | [crates/squad-tui/src/app.rs:2679](crates/squad-tui/src/app.rs:2679) |  |
| Footer: n/q back | TRUE | [crates/squad-tui/src/widgets/preflight.rs:347](crates/squad-tui/src/widgets/preflight.rs:347) | [crates/squad-tui/src/app.rs:2679](crates/squad-tui/src/app.rs:2679) |  |
| Footer: Esc back | TRUE | [crates/squad-tui/src/widgets/preflight.rs:347](crates/squad-tui/src/widgets/preflight.rs:347) | [crates/squad-tui/src/app.rs:2679](crates/squad-tui/src/app.rs:2679) |  |
| Repaired roster footer: Enter/Y Confirm | TRUE | [crates/squad-tui/src/widgets/preflight.rs:599](crates/squad-tui/src/widgets/preflight.rs:599) | [crates/squad-tui/src/app.rs:2686](crates/squad-tui/src/app.rs:2686) | Rendered for recovery_review; implementation does what this footer says, even though static Confirm summary contradicts it. |
| Room footer: Ctrl+C quit (manual idle preflight) | FALSE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1959](crates/squad-tui/src/app.rs:1959) | “Ctrl+C quit” remains because no execution is active; actual interrupt queues preflight cancellation and keeps the room open. |
| y approves current plan | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:71](crates/squad-tui/src/help/content/room.rs:71) | [crates/squad-tui/src/app.rs:2684](crates/squad-tui/src/app.rs:2684) | Ignored while awaiting_ack; plan must exist. AdmissionWaiting topic explains this only in relevant routing paths. |

### QuitConfirm

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter: Keep editing (default) | TRUE | [crates/squad-tui/src/help/content/room.rs:88](crates/squad-tui/src/help/content/room.rs:88); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/app.rs:2018](crates/squad-tui/src/app.rs:2018) |  |
| Esc: Keep editing | TRUE | [crates/squad-tui/src/help/content/room.rs:92](crates/squad-tui/src/help/content/room.rs:92); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:2018](crates/squad-tui/src/app.rs:2018) |  |
| n: Keep editing | TRUE | [crates/squad-tui/src/help/content/room.rs:96](crates/squad-tui/src/help/content/room.rs:96); [crates/squad-tui/src/help/bindings.rs:234](crates/squad-tui/src/help/bindings.rs:234) | [crates/squad-tui/src/app.rs:2037](crates/squad-tui/src/app.rs:2037) |  |
| y: Room draft discard and quit; setup uses q | TRUE | [crates/squad-tui/src/help/content/room.rs:100](crates/squad-tui/src/help/content/room.rs:100); [crates/squad-tui/src/help/bindings.rs:233](crates/squad-tui/src/help/bindings.rs:233) | [crates/squad-tui/src/app.rs:2038](crates/squad-tui/src/app.rs:2038) |  |
| F1: Help and return | TRUE | [crates/squad-tui/src/help/content/room.rs:104](crates/squad-tui/src/help/content/room.rs:104); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2018](crates/squad-tui/src/app.rs:2018) |  |
| F1 opens QuitConfirm help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Enter / Esc / n keep editing | TRUE | [crates/squad-tui/src/ui.rs:1410](crates/squad-tui/src/ui.rs:1410) | [crates/squad-tui/src/app.rs:2018](crates/squad-tui/src/app.rs:2018) |  |
| Footer: y discard and quit | TRUE | [crates/squad-tui/src/ui.rs:1410](crates/squad-tui/src/ui.rs:1410) | [crates/squad-tui/src/app.rs:2018](crates/squad-tui/src/app.rs:2018) |  |
| Footer: F1 / ? Help | TRUE | [crates/squad-tui/src/ui.rs:1410](crates/squad-tui/src/ui.rs:1410) | [crates/squad-tui/src/app.rs:2018](crates/squad-tui/src/app.rs:2018) |  |
| “In the room, only y discards ... and quits” | TRUE | [crates/squad-tui/src/help/content/room.rs:85](crates/squad-tui/src/help/content/room.rs:85) | [crates/squad-tui/src/app.rs:2037](crates/squad-tui/src/app.rs:2037) |  |
| Setup: Enter keeps editing | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:85](crates/squad-tui/src/help/content/room.rs:85) | [crates/squad-cli/src/wizard.rs:286](crates/squad-cli/src/wizard.rs:286) | True only while Continue setup is highlighted. Up/Down can select Quit and Enter then discards. Dynamic notice and footer correctly say Enter chooses selected row. |

### ExportPath

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter: Open / submit | TRUE | [crates/squad-tui/src/help/content/room.rs:118](crates/squad-tui/src/help/content/room.rs:118); [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | [crates/squad-tui/src/app.rs:2704](crates/squad-tui/src/app.rs:2704) |  |
| Esc: Back one step; press twice to stop a contest | TRUE | [crates/squad-tui/src/help/content/room.rs:119](crates/squad-tui/src/help/content/room.rs:119); [crates/squad-tui/src/help/bindings.rs:180](crates/squad-tui/src/help/bindings.rs:180) | [crates/squad-tui/src/app.rs:2704](crates/squad-tui/src/app.rs:2704) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/room.rs:121](crates/squad-tui/src/help/content/room.rs:121) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens ExportPath help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Enter Save | TRUE | [crates/squad-tui/src/ui.rs:1082](crates/squad-tui/src/ui.rs:1082) | [crates/squad-tui/src/app.rs:2718](crates/squad-tui/src/app.rs:2718) |  |
| Footer: Esc Cancel | TRUE | [crates/squad-tui/src/ui.rs:1082](crates/squad-tui/src/ui.rs:1082) | [crates/squad-tui/src/app.rs:2718](crates/squad-tui/src/app.rs:2718) |  |
| Tab offers unused filename after collision | TRUE | [crates/squad-tui/src/help/content/room.rs:125](crates/squad-tui/src/help/content/room.rs:125) | [crates/squad-tui/src/app.rs:2708](crates/squad-tui/src/app.rs:2708) |  |
| Room footer: Ctrl+F search | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2704](crates/squad-tui/src/app.rs:2704) | Export editor consumes key; no search dispatch while export_path exists. |
| Room footer: F6 focus | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2704](crates/squad-tui/src/app.rs:2704) | Export editor consumes the key; input_events has no F6 edit. |
| Room footer while paused: End back to live | FALSE | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | [crates/squad-tui/src/input_events.rs:57](crates/squad-tui/src/input_events.rs:57) | End moves to end of destination input, not transcript follow. |

### Pick

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/room.rs:135](crates/squad-tui/src/help/content/room.rs:135); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/room.rs:138](crates/squad-tui/src/help/content/room.rs:138) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Pick help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| “Esc to cancel” (both Debate and Grill prompts) | FALSE | [crates/squad-tui/src/widgets/pick.rs:27](crates/squad-tui/src/widgets/pick.rs:27) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | No Pick escape branch. With notices gone first Esc arms contest stop; next Esc within two seconds stops. With notices/history/quotes it dismisses those first. /stop is the reliable single command. |
| Enter uses suggested eligible names | TRUE | [crates/squad-tui/src/widgets/pick.rs:127](crates/squad-tui/src/widgets/pick.rs:127) | [crates/squad-tui/src/validation.rs:18](crates/squad-tui/src/validation.rs:18) |  |
| Type only required eligible @names, Enter chooses | TRUE | [crates/squad-tui/src/help/states.rs:567](crates/squad-tui/src/help/states.rs:567) | [crates/squad-protocol/src/parser/parser.rs:237](crates/squad-protocol/src/parser/parser.rs:237) |  |
| “Ctrl+C exits” | CONDITIONAL | [crates/squad-tui/src/help/states.rs:567](crates/squad-tui/src/help/states.rs:567) | [crates/squad-tui/src/app.rs:1966](crates/squad-tui/src/app.rs:1966) | Selection counts as active contest; interrupt stops and keeps room open. Only a subsequent idle interrupt can quit. |

### HumanStep

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/room.rs:147](crates/squad-tui/src/help/content/room.rs:147); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| /answer <your observation or decision>: Respond to the pending step using its example above | TRUE | [crates/squad-tui/src/help/content/room.rs:151](crates/squad-tui/src/help/content/room.rs:151) | [crates/squad-protocol/src/parser/parser.rs:758](crates/squad-protocol/src/parser/parser.rs:758) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /continue: Advance the pending step; read its consequence above | TRUE | [crates/squad-tui/src/help/content/room.rs:155](crates/squad-tui/src/help/content/room.rs:155) | [crates/squad-protocol/src/parser/parser.rs:835](crates/squad-protocol/src/parser/parser.rs:835) | Pending-human behavior is state dependent and explained in the dynamic notice; pause.rs:34, parser/context.rs. |
| /help: Open contextual help | TRUE | [crates/squad-tui/src/help/content/room.rs:159](crates/squad-tui/src/help/content/room.rs:159) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens HumanStep help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Enter continues with /continue | TRUE | [crates/squad-tui/src/widgets/human_step.rs:24](crates/squad-tui/src/widgets/human_step.rs:24) | [crates/squad-tui/src/validation.rs:18](crates/squad-tui/src/validation.rs:18) |  |
| Footer: /stop cancels | TRUE | [crates/squad-tui/src/widgets/human_step.rs:24](crates/squad-tui/src/widgets/human_step.rs:24) | [crates/squad-tui/src/validation.rs:18](crates/squad-tui/src/validation.rs:18) |  |
| /answer your-note then /continue saves PRD review | TRUE | [crates/squad-tui/src/widgets/human_step.rs:26](crates/squad-tui/src/widgets/human_step.rs:26) | [crates/squad-protocol/src/parser/parser.rs:758](crates/squad-protocol/src/parser/parser.rs:758) |  |
| Readback: 1b 2a or /answer 3: reading | TRUE | [crates/squad-tui/src/widgets/human_step.rs:31](crates/squad-tui/src/widgets/human_step.rs:31) | [crates/squad-protocol/src/parser/parser.rs:758](crates/squad-protocol/src/parser/parser.rs:758) |  |
| Debug: /answer O1 observation | TRUE | [crates/squad-tui/src/widgets/human_step.rs:33](crates/squad-tui/src/widgets/human_step.rs:33) | [crates/squad-protocol/src/parser/parser.rs:758](crates/squad-protocol/src/parser/parser.rs:758) |  |

### Commands

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/room.rs:170](crates/squad-tui/src/help/content/room.rs:170); [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Ctrl+C: Exit | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:170](crates/squad-tui/src/help/content/room.rs:170); [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Running work and preflights are cancelled first; drafts need discard confirmation. |

### Settings

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/room.rs:181](crates/squad-tui/src/help/content/room.rs:181); [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Ctrl+C: Exit | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:181](crates/squad-tui/src/help/content/room.rs:181); [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Running work and preflights are cancelled first; drafts need discard confirmation. |
| F1 opens Settings help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Room footer: Ctrl+F search | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: F6 focus | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: ? help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:904](crates/squad-tui/src/ui.rs:904) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Rendered only if width permits. |
| Room footer: Ctrl+C quit | CONDITIONAL | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Active work/preview or unsaved draft changes this to cancel/confirm. Render only tests active execution when relabelling quit to stop. |
| Room footer when paused: End back to live | DEAD | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | Status details sends End to the end of its own text; other read-only surfaces swallow End. Neither resumes transcript follow. |
| Footer: Esc / q close | TRUE | [crates/squad-tui/src/ui.rs:1075](crates/squad-tui/src/ui.rs:1075) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) |  |

### Sessions

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/room.rs:192](crates/squad-tui/src/help/content/room.rs:192); [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Ctrl+C: Exit | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:192](crates/squad-tui/src/help/content/room.rs:192); [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Running work and preflights are cancelled first; drafts need discard confirmation. |
| /sessions: List and switch sessions | TRUE | [crates/squad-tui/src/help/content/room.rs:193](crates/squad-tui/src/help/content/room.rs:193) | [crates/squad-tui/src/app.rs:598](crates/squad-tui/src/app.rs:598) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens Sessions help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/session_picker.rs:331](crates/squad-tui/src/session_picker.rs:331) | [crates/squad-tui/src/session_picker.rs:240](crates/squad-tui/src/session_picker.rs:240) |  |
| Footer: Enter switch | TRUE | [crates/squad-tui/src/session_picker.rs:331](crates/squad-tui/src/session_picker.rs:331) | [crates/squad-tui/src/session_picker.rs:240](crates/squad-tui/src/session_picker.rs:240) |  |
| Footer: r rename | TRUE | [crates/squad-tui/src/session_picker.rs:331](crates/squad-tui/src/session_picker.rs:331) | [crates/squad-tui/src/session_picker.rs:240](crates/squad-tui/src/session_picker.rs:240) |  |
| Footer: d delete | TRUE | [crates/squad-tui/src/session_picker.rs:331](crates/squad-tui/src/session_picker.rs:331) | [crates/squad-tui/src/session_picker.rs:240](crates/squad-tui/src/session_picker.rs:240) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/session_picker.rs:331](crates/squad-tui/src/session_picker.rs:331) | [crates/squad-tui/src/session_picker.rs:240](crates/squad-tui/src/session_picker.rs:240) |  |
| Footer: Esc/q close | TRUE | [crates/squad-tui/src/session_picker.rs:331](crates/squad-tui/src/session_picker.rs:331) | [crates/squad-tui/src/session_picker.rs:240](crates/squad-tui/src/session_picker.rs:240) |  |
| Enter switches chosen session | CONDITIONAL | [crates/squad-tui/src/session_picker.rs:331](crates/squad-tui/src/session_picker.rs:331) | [crates/squad-tui/src/session_picker.rs:288](crates/squad-tui/src/session_picker.rs:288) | Cannot switch damaged sessions, active work, waiting acknowledgement, active contest or pending plan. Static Sessions summary states the active-work condition. |
| d or Delete opens deletion with Keep selected | TRUE | [crates/squad-tui/src/help/content/room.rs:191](crates/squad-tui/src/help/content/room.rs:191) | [crates/squad-tui/src/session_picker.rs:265](crates/squad-tui/src/session_picker.rs:265) |  |
| Footer: Ctrl+C exit | CONDITIONAL | [crates/squad-tui/src/session_picker.rs:331](crates/squad-tui/src/session_picker.rs:331) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Global intercept happens before session_picker_event; active work/preview cancelled first, unsaved underlying draft requires confirmation. |
| PgUp/PgDn moves selection by eight | MISSING | No advertised help location found | [crates/squad-tui/src/session_picker.rs:284](crates/squad-tui/src/session_picker.rs:284) | Neither Sessions topic nor browser footer mentions paging. |

### GuidedMenus

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter: Choose / next / start | TRUE | [crates/squad-tui/src/help/content/room.rs:204](crates/squad-tui/src/help/content/room.rs:204) | [crates/squad-tui/src/guided.rs:401](crates/squad-tui/src/guided.rs:401) |  |
| Esc: Back / plain chat | TRUE | [crates/squad-tui/src/help/content/room.rs:205](crates/squad-tui/src/help/content/room.rs:205) | [crates/squad-tui/src/guided.rs:401](crates/squad-tui/src/guided.rs:401) |  |
| Ctrl+G: Toggle expert mode | TRUE | [crates/squad-tui/src/help/content/room.rs:206](crates/squad-tui/src/help/content/room.rs:206) | [crates/squad-tui/src/guided.rs:401](crates/squad-tui/src/guided.rs:401) |  |
| F1: Open help | TRUE | [crates/squad-tui/src/help/content/room.rs:207](crates/squad-tui/src/help/content/room.rs:207) | [crates/squad-tui/src/guided.rs:401](crates/squad-tui/src/guided.rs:401) |  |
| ?: Help outside text fields | TRUE | [crates/squad-tui/src/help/content/room.rs:208](crates/squad-tui/src/help/content/room.rs:208) | [crates/squad-tui/src/guided.rs:401](crates/squad-tui/src/guided.rs:401) |  |
| Tab: Expand compact action menu | TRUE | [crates/squad-tui/src/help/content/room.rs:209](crates/squad-tui/src/help/content/room.rs:209) | [crates/squad-tui/src/guided.rs:401](crates/squad-tui/src/guided.rs:401) |  |
| q: Quit root / back from submenu | TRUE | [crates/squad-tui/src/help/content/room.rs:210](crates/squad-tui/src/help/content/room.rs:210) | [crates/squad-tui/src/guided.rs:401](crates/squad-tui/src/guided.rs:401) |  |
| Ctrl+C: Cancel work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/room.rs:211](crates/squad-tui/src/help/content/room.rs:211) | [crates/squad-tui/src/guided.rs:401](crates/squad-tui/src/guided.rs:401) |  |
| $: Every mode, grouped by purpose | TRUE | [crates/squad-tui/src/help/content/room.rs:214](crates/squad-tui/src/help/content/room.rs:214) | [crates/squad-tui/src/app.rs:559](crates/squad-tui/src/app.rs:559) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| normal prompt: Type @ for recipients | TRUE | [crates/squad-tui/src/help/content/room.rs:215](crates/squad-tui/src/help/content/room.rs:215) | [crates/squad-tui/src/app.rs:559](crates/squad-tui/src/app.rs:559) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| --expert / --guided: Override the saved menu preference | TRUE | [crates/squad-tui/src/help/content/room.rs:216](crates/squad-tui/src/help/content/room.rs:216) | [crates/squad-cli/src/args.rs:29](crates/squad-cli/src/args.rs:29) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |

### AdmissionWaiting

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/room.rs:231](crates/squad-tui/src/help/content/room.rs:231); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Ctrl+C: Cancel pending request; keep room open | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:233](crates/squad-tui/src/help/content/room.rs:233); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Ordinary acknowledgement waits cancel first; idle quote requests use request_quit (app.rs:1947). |
| F1 opens AdmissionWaiting help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Editing keys are paused | FALSE | [crates/squad-tui/src/help/content/room.rs:229](crates/squad-tui/src/help/content/room.rs:229) | [crates/squad-tui/src/app.rs:2750](crates/squad-tui/src/app.rs:2750) | awaiting_ack guards submit(), not edit(). In the ordinary composer, printable input, Delete, Ctrl+U still edit next draft while awaiting acknowledgement. Manual preflight modal does swallow editing. |
| Ctrl+C cancels pending request and keeps room open | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:229](crates/squad-tui/src/help/content/room.rs:229) | [crates/squad-tui/src/app.rs:1947](crates/squad-tui/src/app.rs:1947) | Idle quote requests take the request_quit path; ordinary awaiting_ack sets interrupt_pending and stays open (1983). |

### ResultReader

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Up: Read earlier lines | TRUE | [crates/squad-tui/src/help/content/room.rs:251](crates/squad-tui/src/help/content/room.rs:251) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| Down: Read later lines | TRUE | [crates/squad-tui/src/help/content/room.rs:252](crates/squad-tui/src/help/content/room.rs:252) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| PgUp: Read the previous page | TRUE | [crates/squad-tui/src/help/content/room.rs:253](crates/squad-tui/src/help/content/room.rs:253) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| PgDn: Read the next page | TRUE | [crates/squad-tui/src/help/content/room.rs:254](crates/squad-tui/src/help/content/room.rs:254) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| Home: Start of document (also g) | TRUE | [crates/squad-tui/src/help/content/room.rs:255](crates/squad-tui/src/help/content/room.rs:255) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| g: Start of document | TRUE | [crates/squad-tui/src/help/content/room.rs:256](crates/squad-tui/src/help/content/room.rs:256) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| End: End of document (also G) | TRUE | [crates/squad-tui/src/help/content/room.rs:257](crates/squad-tui/src/help/content/room.rs:257) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| G: End of document | TRUE | [crates/squad-tui/src/help/content/room.rs:258](crates/squad-tui/src/help/content/room.rs:258) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| Esc: Back to result options | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:259](crates/squad-tui/src/help/content/room.rs:259) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) | From technical details Esc returns to result first; summary states this, but this local key line says options unconditionally. |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/room.rs:260](crates/squad-tui/src/help/content/room.rs:260) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| Ctrl+C: Exit Squad | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:261](crates/squad-tui/src/help/content/room.rs:261) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) | Outer interrupt cancels active work or pending preflight, or asks to discard draft before exiting; see app.rs:1944–2006. |
| F1 opens ResultReader help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/help/mod.rs:821](crates/squad-tui/src/help/mod.rs:821) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: PgUp/PgDn page | TRUE | [crates/squad-tui/src/ui.rs:1329](crates/squad-tui/src/ui.rs:1329) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| Footer: Home/End document ends | TRUE | [crates/squad-tui/src/ui.rs:1329](crates/squad-tui/src/ui.rs:1329) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| Footer: d toggles result/technical details | TRUE | [crates/squad-tui/src/ui.rs:1329](crates/squad-tui/src/ui.rs:1329) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| Footer: Esc returns to result from details | TRUE | [crates/squad-tui/src/ui.rs:1329](crates/squad-tui/src/ui.rs:1329) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| Footer: Esc returns to menu from result | TRUE | [crates/squad-tui/src/ui.rs:1329](crates/squad-tui/src/ui.rs:1329) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| Footer: Enter/q leaves result for room/start | TRUE | [crates/squad-tui/src/ui.rs:1329](crates/squad-tui/src/ui.rs:1329) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/ui.rs:1329](crates/squad-tui/src/ui.rs:1329) | [crates/squad-tui/src/now_what.rs:1827](crates/squad-tui/src/now_what.rs:1827) |  |
| j: documented reader navigation | TRUE | [crates/squad-tui/src/help/content/room.rs:248](crates/squad-tui/src/help/content/room.rs:248) | [crates/squad-tui/src/now_what.rs:1851](crates/squad-tui/src/now_what.rs:1851) |  |
| k: documented reader navigation | TRUE | [crates/squad-tui/src/help/content/room.rs:248](crates/squad-tui/src/help/content/room.rs:248) | [crates/squad-tui/src/now_what.rs:1851](crates/squad-tui/src/now_what.rs:1851) |  |
| g: documented reader navigation | TRUE | [crates/squad-tui/src/help/content/room.rs:248](crates/squad-tui/src/help/content/room.rs:248) | [crates/squad-tui/src/now_what.rs:1851](crates/squad-tui/src/now_what.rs:1851) |  |
| G: documented reader navigation | TRUE | [crates/squad-tui/src/help/content/room.rs:248](crates/squad-tui/src/help/content/room.rs:248) | [crates/squad-tui/src/now_what.rs:1851](crates/squad-tui/src/now_what.rs:1851) |  |
| v: documented reader navigation | TRUE | [crates/squad-tui/src/help/content/room.rs:248](crates/squad-tui/src/help/content/room.rs:248) | [crates/squad-tui/src/now_what.rs:1851](crates/squad-tui/src/now_what.rs:1851) |  |

### ThemePicker

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Up: Preview the previous theme | TRUE | [crates/squad-tui/src/help/content/room.rs:277](crates/squad-tui/src/help/content/room.rs:277) | [crates/squad-tui/src/theme/picker.rs:143](crates/squad-tui/src/theme/picker.rs:143) |  |
| Down: Preview the next theme | TRUE | [crates/squad-tui/src/help/content/room.rs:278](crates/squad-tui/src/help/content/room.rs:278) | [crates/squad-tui/src/theme/picker.rs:143](crates/squad-tui/src/theme/picker.rs:143) |  |
| Enter: Keep the previewed theme | TRUE | [crates/squad-tui/src/help/content/room.rs:279](crates/squad-tui/src/help/content/room.rs:279) | [crates/squad-tui/src/theme/picker.rs:143](crates/squad-tui/src/theme/picker.rs:143) |  |
| Esc: Restore the previous theme | TRUE | [crates/squad-tui/src/help/content/room.rs:280](crates/squad-tui/src/help/content/room.rs:280) | [crates/squad-tui/src/theme/picker.rs:143](crates/squad-tui/src/theme/picker.rs:143) |  |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/room.rs:281](crates/squad-tui/src/help/content/room.rs:281) | [crates/squad-tui/src/theme/picker.rs:143](crates/squad-tui/src/theme/picker.rs:143) |  |
| Ctrl+C: Exit Squad | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:282](crates/squad-tui/src/help/content/room.rs:282) | [crates/squad-tui/src/theme/picker.rs:143](crates/squad-tui/src/theme/picker.rs:143) | Outer interrupt cancels active work or pending preflight, or asks to discard draft before exiting; see app.rs:1944–2006. |
| /theme: Open theme selection | TRUE | [crates/squad-tui/src/help/content/room.rs:284](crates/squad-tui/src/help/content/room.rs:284) | [crates/squad-tui/src/app.rs:593](crates/squad-tui/src/app.rs:593) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens ThemePicker help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/help/mod.rs:821](crates/squad-tui/src/help/mod.rs:821) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Up/Down preview | TRUE | [crates/squad-tui/src/theme/picker.rs:66](crates/squad-tui/src/theme/picker.rs:66) | [crates/squad-tui/src/theme/picker.rs:143](crates/squad-tui/src/theme/picker.rs:143) |  |
| Footer: Enter keep | TRUE | [crates/squad-tui/src/theme/picker.rs:66](crates/squad-tui/src/theme/picker.rs:66) | [crates/squad-tui/src/theme/picker.rs:143](crates/squad-tui/src/theme/picker.rs:143) |  |
| Footer: Esc restore | TRUE | [crates/squad-tui/src/theme/picker.rs:66](crates/squad-tui/src/theme/picker.rs:66) | [crates/squad-tui/src/theme/picker.rs:143](crates/squad-tui/src/theme/picker.rs:143) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/theme/picker.rs:66](crates/squad-tui/src/theme/picker.rs:66) | [crates/squad-tui/src/theme/picker.rs:143](crates/squad-tui/src/theme/picker.rs:143) |  |
| Footer Ctrl+C exit | CONDITIONAL | [crates/squad-tui/src/theme/picker.rs:66](crates/squad-tui/src/theme/picker.rs:66) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | This picker can be opened while work is running: global interrupt restores theme and cancels work before exit. |
| q also restores previous theme | MISSING | No advertised help location found | [crates/squad-tui/src/theme/picker.rs:150](crates/squad-tui/src/theme/picker.rs:150) | q works here but neither theme topic nor theme footer advertises it. |

### StatusDetails

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Up: Scroll up | TRUE | [crates/squad-tui/src/help/content/room.rs:297](crates/squad-tui/src/help/content/room.rs:297) | [crates/squad-tui/src/app.rs:2323](crates/squad-tui/src/app.rs:2323) |  |
| Down: Scroll down | TRUE | [crates/squad-tui/src/help/content/room.rs:298](crates/squad-tui/src/help/content/room.rs:298) | [crates/squad-tui/src/app.rs:2323](crates/squad-tui/src/app.rs:2323) |  |
| PgUp: Previous page | TRUE | [crates/squad-tui/src/help/content/room.rs:299](crates/squad-tui/src/help/content/room.rs:299) | [crates/squad-tui/src/app.rs:2323](crates/squad-tui/src/app.rs:2323) |  |
| PgDn: Next page | TRUE | [crates/squad-tui/src/help/content/room.rs:300](crates/squad-tui/src/help/content/room.rs:300) | [crates/squad-tui/src/app.rs:2323](crates/squad-tui/src/app.rs:2323) |  |
| Esc: Close details | TRUE | [crates/squad-tui/src/help/content/room.rs:301](crates/squad-tui/src/help/content/room.rs:301) | [crates/squad-tui/src/app.rs:2323](crates/squad-tui/src/app.rs:2323) |  |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/room.rs:302](crates/squad-tui/src/help/content/room.rs:302) | [crates/squad-tui/src/app.rs:2323](crates/squad-tui/src/app.rs:2323) |  |
| F1 opens StatusDetails help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/help/mod.rs:821](crates/squad-tui/src/help/mod.rs:821) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Room footer: Ctrl+F search | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: F6 focus | DEAD | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) | read_only_surface owns input and read_only_allows rejects this action (app.rs:1796). The footer is only relabelled PANEL; its keys are retained. |
| Room footer: ? help | TRUE | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Room footer: Ctrl+P commands | TRUE | [crates/squad-tui/src/ui.rs:904](crates/squad-tui/src/ui.rs:904) | [crates/squad-tui/src/app.rs:2160](crates/squad-tui/src/app.rs:2160) | Rendered only if width permits. |
| Room footer: Ctrl+C quit | CONDITIONAL | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Active work/preview or unsaved draft changes this to cancel/confirm. Render only tests active execution when relabelling quit to stop. |
| Room footer when paused: End back to live | FALSE | [crates/squad-tui/src/ui.rs:902](crates/squad-tui/src/ui.rs:902) | [crates/squad-tui/src/app.rs:2339](crates/squad-tui/src/app.rs:2339) | Status details sends End to the end of its own text; other read-only surfaces swallow End. Neither resumes transcript follow. |
| Footer: Up/Down scroll | TRUE | [crates/squad-tui/src/ui.rs:1071](crates/squad-tui/src/ui.rs:1071) | [crates/squad-tui/src/app.rs:2328](crates/squad-tui/src/app.rs:2328) |  |
| Footer: PgUp/PgDn scroll | TRUE | [crates/squad-tui/src/ui.rs:1071](crates/squad-tui/src/ui.rs:1071) | [crates/squad-tui/src/app.rs:2328](crates/squad-tui/src/app.rs:2328) |  |
| Footer: Home/End scroll | TRUE | [crates/squad-tui/src/ui.rs:1071](crates/squad-tui/src/ui.rs:1071) | [crates/squad-tui/src/app.rs:2328](crates/squad-tui/src/app.rs:2328) |  |
| Footer: F7/Esc/q close | TRUE | [crates/squad-tui/src/ui.rs:1071](crates/squad-tui/src/ui.rs:1071) | [crates/squad-tui/src/app.rs:2328](crates/squad-tui/src/app.rs:2328) |  |

### PatchRunning

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter: Keep waiting | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:317](crates/squad-tui/src/help/content/room.rs:317) | [crates/squad-tui/src/app.rs:2753](crates/squad-tui/src/app.rs:2753) | Empty composer waits; nonempty input submits another request (app.rs:2753). |
| Esc: Stop active work | CONDITIONAL | [crates/squad-tui/src/help/content/room.rs:318](crates/squad-tui/src/help/content/room.rs:318) | [crates/squad-tui/src/app.rs:2753](crates/squad-tui/src/app.rs:2753) | Notice/history/quotes and overlays take priority over stopping the reply (app.rs:1549). |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/room.rs:319](crates/squad-tui/src/help/content/room.rs:319) | [crates/squad-tui/src/app.rs:2753](crates/squad-tui/src/app.rs:2753) |  |
| Ctrl+C: Cancel active work | TRUE | [crates/squad-tui/src/help/content/room.rs:320](crates/squad-tui/src/help/content/room.rs:320) | [crates/squad-tui/src/app.rs:2753](crates/squad-tui/src/app.rs:2753) |  |
| /stop: Stop the patch | TRUE | [crates/squad-tui/src/help/content/room.rs:322](crates/squad-tui/src/help/content/room.rs:322) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens PatchRunning help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### FreeQuota

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Open or close quota help | TRUE | [crates/squad-tui/src/help/content/room.rs:359](crates/squad-tui/src/help/content/room.rs:359) | [crates/squad-tui/src/free_quota.rs:59](crates/squad-tui/src/free_quota.rs:59) |  |
| F1 opens FreeQuota help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Enter cancels active work and keeps room | TRUE | [crates/squad-tui/src/free_quota.rs:96](crates/squad-tui/src/free_quota.rs:96) | [crates/squad-tui/src/free_quota.rs:59](crates/squad-tui/src/free_quota.rs:59) |  |
| Footer: q/Ctrl+C cancels active work and keeps room | TRUE | [crates/squad-tui/src/free_quota.rs:96](crates/squad-tui/src/free_quota.rs:96) | [crates/squad-tui/src/free_quota.rs:59](crates/squad-tui/src/free_quota.rs:59) |  |
| Footer: Enter idle exit/resume later | TRUE | [crates/squad-tui/src/free_quota.rs:96](crates/squad-tui/src/free_quota.rs:96) | [crates/squad-tui/src/free_quota.rs:59](crates/squad-tui/src/free_quota.rs:59) |  |
| Footer: q/Ctrl+C idle quit | TRUE | [crates/squad-tui/src/free_quota.rs:96](crates/squad-tui/src/free_quota.rs:96) | [crates/squad-tui/src/free_quota.rs:59](crates/squad-tui/src/free_quota.rs:59) |  |
| Footer: p review paid quote | TRUE | [crates/squad-tui/src/free_quota.rs:96](crates/squad-tui/src/free_quota.rs:96) | [crates/squad-tui/src/free_quota.rs:59](crates/squad-tui/src/free_quota.rs:59) |  |
| Footer: c approve exact displayed quote when available | TRUE | [crates/squad-tui/src/free_quota.rs:96](crates/squad-tui/src/free_quota.rs:96) | [crates/squad-tui/src/free_quota.rs:59](crates/squad-tui/src/free_quota.rs:59) |  |
| Footer: Esc stay; keep session and quote | TRUE | [crates/squad-tui/src/free_quota.rs:96](crates/squad-tui/src/free_quota.rs:96) | [crates/squad-tui/src/free_quota.rs:59](crates/squad-tui/src/free_quota.rs:59) |  |
| Footer: F1/? quota help | TRUE | [crates/squad-tui/src/free_quota.rs:96](crates/squad-tui/src/free_quota.rs:96) | [crates/squad-tui/src/free_quota.rs:59](crates/squad-tui/src/free_quota.rs:59) |  |
| F1 opens or closes quota help | TRUE | [crates/squad-tui/src/help/content/room.rs:359](crates/squad-tui/src/help/content/room.rs:359) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| Paid approval binds to exact quote and daily cap | TRUE | [crates/squad-tui/src/help/content/room.rs:364](crates/squad-tui/src/help/content/room.rs:364) | [crates/squad-core/src/router/free_quota.rs:134](crates/squad-core/src/router/free_quota.rs:134) | Router verifies saved quote identity/epoch/material/mapping; reserve at line 247 enforces daily max. This was read only, not executed. |

### Startup

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Ctrl+C: Cancel running work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/startup.rs:8](crates/squad-tui/src/help/content/startup.rs:8); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/startup.rs:9](crates/squad-tui/src/help/content/startup.rs:9); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| F1 opens Startup help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### TooSmall

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Ctrl+C: Cancel running work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/startup.rs:33](crates/squad-tui/src/help/content/startup.rs:33); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) |  |
| F1 opens TooSmall help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Quit confirmation: Enter keep | TRUE | [crates/squad-tui/src/screens.rs:50](crates/squad-tui/src/screens.rs:50) | [crates/squad-tui/src/app.rs:2018](crates/squad-tui/src/app.rs:2018) |  |
| Footer: Quit confirmation: y quit | TRUE | [crates/squad-tui/src/screens.rs:50](crates/squad-tui/src/screens.rs:50) | [crates/squad-tui/src/app.rs:2018](crates/squad-tui/src/app.rs:2018) |  |
| Quit confirmation: Enter/Esc keep editing | TRUE | [crates/squad-tui/src/screens.rs:57](crates/squad-tui/src/screens.rs:57) | [crates/squad-tui/src/app.rs:2037](crates/squad-tui/src/app.rs:2037) |  |
| Resize to continue; draft/activity preserved | TRUE | [crates/squad-tui/src/help/content/startup.rs:32](crates/squad-tui/src/help/content/startup.rs:32) | [crates/squad-tui/src/ui.rs:90](crates/squad-tui/src/ui.rs:90) |  |
| Ctrl+C label dynamically distinguishes Quit/Cancel preview/Cancel work | TRUE | [crates/squad-tui/src/ui.rs:92](crates/squad-tui/src/ui.rs:92) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) |  |
| F1 opens TooSmall topic | CONDITIONAL | [crates/squad-tui/src/help/content/startup.rs:29](crates/squad-tui/src/help/content/startup.rs:29) | [crates/squad-tui/src/widgets/help.rs:883](crates/squad-tui/src/widgets/help.rs:883) | HelpState is created, but no topic renders below 60 columns or 16 rows. render_themed falls back to terminal_too_small; help owns input invisibly until closed/resized. |

### WizardKey

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Ctrl+C: Cancel running work; otherwise quit | CONDITIONAL | [crates/squad-tui/src/help/content/startup.rs:60](crates/squad-tui/src/help/content/startup.rs:60); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) | Shared room description is not this setup operation: key entry may open Quit setup, picker opens Quit setup, key/catalog check cancels to key entry. See the state tables below. |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/startup.rs:61](crates/squad-tui/src/help/content/startup.rs:61); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| squad setup: Open guided setup | TRUE | [crates/squad-tui/src/help/content/startup.rs:63](crates/squad-tui/src/help/content/startup.rs:63) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens WizardKey help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Alt+o open key page | TRUE | [crates/squad-tui/src/wizard.rs:190](crates/squad-tui/src/wizard.rs:190) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| Footer: Enter check key | TRUE | [crates/squad-tui/src/wizard.rs:190](crates/squad-tui/src/wizard.rs:190) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| Footer: Esc quit setup options | TRUE | [crates/squad-tui/src/wizard.rs:190](crates/squad-tui/src/wizard.rs:190) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/wizard.rs:190](crates/squad-tui/src/wizard.rs:190) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| ? enters literal text | TRUE | [crates/squad-tui/src/help/content/startup.rs:58](crates/squad-tui/src/help/content/startup.rs:58) | [crates/squad-cli/src/wizard.rs:802](crates/squad-cli/src/wizard.rs:802) |  |
| No key saved until roster confirmation | FALSE | [crates/squad-tui/src/help/content/startup.rs:65](crates/squad-tui/src/help/content/startup.rs:65) | [crates/squad-cli/src/wizard/unavailable.rs:48](crates/squad-cli/src/wizard/unavailable.rs:48) | No usable models decision can save only the key and exit (credential::save), without confirming a roster. Key-entry status in wizard.rs:799 already mentions this exception. |

### ModelPicker

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Ctrl+C: Cancel running work; otherwise quit | CONDITIONAL | [crates/squad-tui/src/help/content/startup.rs:75](crates/squad-tui/src/help/content/startup.rs:75); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-cli/src/wizard.rs:1654](crates/squad-cli/src/wizard.rs:1654) | Shared room description is not this setup operation: key entry may open Quit setup, picker opens Quit setup, key/catalog check cancels to key entry. See the state tables below. |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/startup.rs:76](crates/squad-tui/src/help/content/startup.rs:76); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-cli/src/wizard.rs:1654](crates/squad-cli/src/wizard.rs:1654) |  |
| /models: Choose models | TRUE | [crates/squad-tui/src/help/content/startup.rs:79](crates/squad-tui/src/help/content/startup.rs:79) | [crates/squad-tui/src/app.rs:567](crates/squad-tui/src/app.rs:567) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| /ping: Check model reachability | TRUE | [crates/squad-tui/src/help/content/startup.rs:80](crates/squad-tui/src/help/content/startup.rs:80) | [crates/squad-protocol/src/parser/parser.rs:929](crates/squad-protocol/src/parser/parser.rs:929) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens ModelPicker help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Space Tick | TRUE | [crates/squad-tui/src/wizard.rs:1075](crates/squad-tui/src/wizard.rs:1075) | [crates/squad-cli/src/wizard.rs:1654](crates/squad-cli/src/wizard.rs:1654) |  |
| Footer: r Retry scan | TRUE | [crates/squad-tui/src/wizard.rs:1075](crates/squad-tui/src/wizard.rs:1075) | [crates/squad-cli/src/wizard.rs:1654](crates/squad-cli/src/wizard.rs:1654) |  |
| Footer: Esc/q Back | TRUE | [crates/squad-tui/src/wizard.rs:1075](crates/squad-tui/src/wizard.rs:1075) | [crates/squad-cli/src/wizard.rs:1654](crates/squad-cli/src/wizard.rs:1654) |  |
| Footer: F1/? Help | TRUE | [crates/squad-tui/src/wizard.rs:1075](crates/squad-tui/src/wizard.rs:1075) | [crates/squad-cli/src/wizard.rs:1654](crates/squad-cli/src/wizard.rs:1654) |  |
| Footer: Enter Save and open | CONDITIONAL | [crates/squad-tui/src/wizard.rs:1077](crates/squad-tui/src/wizard.rs:1077) | [crates/squad-cli/src/wizard.rs:1668](crates/squad-cli/src/wizard.rs:1668) | Footer renders whenever count>0, but handler additionally requires valid(), an eligible judge and recovery-specific roster/context conditions. Invalid nonempty selection can leave Enter ignored or show a refusal. |
| Up/Down or j/k move | TRUE | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | [crates/squad-cli/src/wizard.rs:1663](crates/squad-cli/src/wizard.rs:1663) |  |
| f selects working free models | TRUE | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | [crates/squad-cli/src/wizard.rs:1666](crates/squad-cli/src/wizard.rs:1666) |  |
| 1/2/3 Cheap/Mid/Premium presets after paid scan | TRUE | [crates/squad-tui/src/wizard.rs:582](crates/squad-tui/src/wizard.rs:582) | [crates/squad-cli/src/wizard.rs:1655](crates/squad-cli/src/wizard.rs:1655) |  |

### ModelCheck

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Ctrl+C: Cancel running work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/startup.rs:96](crates/squad-tui/src/help/content/startup.rs:96); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) |  |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/startup.rs:97](crates/squad-tui/src/help/content/startup.rs:97); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) |  |
| /ping: Check the room models | TRUE | [crates/squad-tui/src/help/content/startup.rs:99](crates/squad-tui/src/help/content/startup.rs:99) | [crates/squad-protocol/src/parser/parser.rs:929](crates/squad-protocol/src/parser/parser.rs:929) | Command-prompt instruction; close help and focus composer before typing. Examples insert drafts, never send from help. |
| F1 opens ModelCheck help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Esc Close | TRUE | [crates/squad-tui/src/ui.rs:1073](crates/squad-tui/src/ui.rs:1073) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) |  |
| Footer: ? Help | TRUE | [crates/squad-tui/src/ui.rs:1073](crates/squad-tui/src/ui.rs:1073) | [crates/squad-tui/src/app.rs:2350](crates/squad-tui/src/app.rs:2350) |  |

### ScanConsent

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| f: Scan free models | TRUE | [crates/squad-tui/src/help/content/startup.rs:112](crates/squad-tui/src/help/content/startup.rs:112) | [crates/squad-cli/src/wizard.rs:1059](crates/squad-cli/src/wizard.rs:1059) |  |
| a: Approve paid checks | TRUE | [crates/squad-tui/src/help/content/startup.rs:113](crates/squad-tui/src/help/content/startup.rs:113) | [crates/squad-cli/src/wizard.rs:1059](crates/squad-cli/src/wizard.rs:1059) |  |
| Esc: Back to key | TRUE | [crates/squad-tui/src/help/content/startup.rs:114](crates/squad-tui/src/help/content/startup.rs:114) | [crates/squad-cli/src/wizard.rs:1059](crates/squad-cli/src/wizard.rs:1059) |  |
| q: Back to key | TRUE | [crates/squad-tui/src/help/content/startup.rs:115](crates/squad-tui/src/help/content/startup.rs:115) | [crates/squad-cli/src/wizard.rs:1059](crates/squad-cli/src/wizard.rs:1059) |  |
| ?: Help | TRUE | [crates/squad-tui/src/help/content/startup.rs:116](crates/squad-tui/src/help/content/startup.rs:116) | [crates/squad-cli/src/wizard.rs:1059](crates/squad-cli/src/wizard.rs:1059) |  |
| F1 opens ScanConsent help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Enter/f free scan when free-only selected | TRUE | [crates/squad-tui/src/wizard.rs:293](crates/squad-tui/src/wizard.rs:293) | [crates/squad-cli/src/wizard.rs:1074](crates/squad-cli/src/wizard.rs:1074) |  |
| Footer: Enter/a includes paid checks when include_paid selected | TRUE | [crates/squad-tui/src/wizard.rs:293](crates/squad-tui/src/wizard.rs:293) | [crates/squad-cli/src/wizard.rs:1074](crates/squad-cli/src/wizard.rs:1074) |  |
| Footer: a explicitly approves paid checks | TRUE | [crates/squad-tui/src/wizard.rs:293](crates/squad-tui/src/wizard.rs:293) | [crates/squad-cli/src/wizard.rs:1074](crates/squad-cli/src/wizard.rs:1074) |  |
| Footer: f free scan | TRUE | [crates/squad-tui/src/wizard.rs:293](crates/squad-tui/src/wizard.rs:293) | [crates/squad-cli/src/wizard.rs:1074](crates/squad-cli/src/wizard.rs:1074) |  |
| Footer: Esc/q back to key | TRUE | [crates/squad-tui/src/wizard.rs:293](crates/squad-tui/src/wizard.rs:293) | [crates/squad-cli/src/wizard.rs:1074](crates/squad-cli/src/wizard.rs:1074) |  |
| Footer: F1/? help | TRUE | [crates/squad-tui/src/wizard.rs:293](crates/squad-tui/src/wizard.rs:293) | [crates/squad-cli/src/wizard.rs:1074](crates/squad-cli/src/wizard.rs:1074) |  |
| Free-tier keys skip consent | TRUE | [crates/squad-tui/src/help/content/startup.rs:119](crates/squad-tui/src/help/content/startup.rs:119) | [crates/squad-cli/src/wizard.rs:997](crates/squad-cli/src/wizard.rs:997) |  |

### ModelScan

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/startup.rs:129](crates/squad-tui/src/help/content/startup.rs:129); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-cli/src/wizard.rs:1185](crates/squad-cli/src/wizard.rs:1185) |  |
| Ctrl+C: Cancel running work; otherwise quit | TRUE | [crates/squad-tui/src/help/content/startup.rs:130](crates/squad-tui/src/help/content/startup.rs:130); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-cli/src/wizard.rs:1185](crates/squad-cli/src/wizard.rs:1185) |  |
| F1 opens ModelScan help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Setup footer: Esc Back | TRUE | [crates/squad-tui/src/startup.rs:211](crates/squad-tui/src/startup.rs:211) | [crates/squad-cli/src/wizard.rs:1199](crates/squad-cli/src/wizard.rs:1199) |  |
| Setup help notice: “Ctrl+C to quit” | FALSE | [crates/squad-tui/src/startup.rs:119](crates/squad-tui/src/startup.rs:119) | [crates/squad-cli/src/wizard.rs:1199](crates/squad-cli/src/wizard.rs:1199) | setup_quit treats Ctrl+C as cancellation; returns to key entry with key retained, status “Model scan cancelled”. It does not exit setup. |
| Setup help notice: “Esc/q outside help also quits setup” | FALSE | [crates/squad-tui/src/startup.rs:119](crates/squad-tui/src/startup.rs:119) | [crates/squad-cli/src/wizard.rs:1199](crates/squad-cli/src/wizard.rs:1199) | Actual Esc/q cancels scan and continues outer setup loop at key entry. Topic tip at startup.rs:134 correctly says return to prior step. |
| Setup F1/? opens scan help | TRUE | [crates/squad-tui/src/startup.rs:211](crates/squad-tui/src/startup.rs:211) | [crates/squad-cli/src/wizard.rs:1205](crates/squad-cli/src/wizard.rs:1205) |  |

### KeyCheck

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/startup.rs:144](crates/squad-tui/src/help/content/startup.rs:144); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-cli/src/wizard.rs:871](crates/squad-cli/src/wizard.rs:871) |  |
| Ctrl+C: Cancel running work; otherwise quit | CONDITIONAL | [crates/squad-tui/src/help/content/startup.rs:145](crates/squad-tui/src/help/content/startup.rs:145); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-cli/src/wizard.rs:871](crates/squad-cli/src/wizard.rs:871) | Shared room description is not this setup operation: key entry may open Quit setup, picker opens Quit setup, key/catalog check cancels to key entry. See the state tables below. |
| F1 opens KeyCheck help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Alt+o Open key page | DEAD | [crates/squad-tui/src/wizard.rs:190](crates/squad-tui/src/wizard.rs:190) | [crates/squad-cli/src/wizard.rs:875](crates/squad-cli/src/wizard.rs:875) | The checking loop handles help and Esc only; Alt+o is ignored. |
| Footer: Enter Check key | DEAD | [crates/squad-tui/src/wizard.rs:191](crates/squad-tui/src/wizard.rs:191) | [crates/squad-cli/src/wizard.rs:875](crates/squad-cli/src/wizard.rs:875) | Validation is already pending; Enter ignored. Reused highlighted “Enter Check this key” at wizard.rs:236 is equally dead. |
| Footer: Esc Quit setup options | FALSE | [crates/squad-tui/src/wizard.rs:192](crates/squad-tui/src/wizard.rs:192) | [crates/squad-cli/src/wizard.rs:878](crates/squad-cli/src/wizard.rs:878) | Actual Esc breaks validation with None and returns to key entry; no Quit setup choices. |
| Esc or Ctrl+C cancels to key entry | TRUE | [crates/squad-tui/src/help/content/startup.rs:142](crates/squad-tui/src/help/content/startup.rs:142) | [crates/squad-cli/src/wizard.rs:873](crates/squad-cli/src/wizard.rs:873) |  |
| F1 / ? opens KeyCheck topic | TRUE | [crates/squad-tui/src/help/content/startup.rs:142](crates/squad-tui/src/help/content/startup.rs:142) | [crates/squad-cli/src/wizard.rs:877](crates/squad-cli/src/wizard.rs:877) |  |

### CatalogWait

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1: Help | TRUE | [crates/squad-tui/src/help/content/startup.rs:160](crates/squad-tui/src/help/content/startup.rs:160); [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | [crates/squad-cli/src/wizard.rs:358](crates/squad-cli/src/wizard.rs:358) |  |
| Ctrl+C: Cancel running work; otherwise quit | CONDITIONAL | [crates/squad-tui/src/help/content/startup.rs:161](crates/squad-tui/src/help/content/startup.rs:161); [crates/squad-tui/src/help/bindings.rs:204](crates/squad-tui/src/help/bindings.rs:204) | [crates/squad-cli/src/wizard.rs:358](crates/squad-cli/src/wizard.rs:358) | Shared room description is not this setup operation: key entry may open Quit setup, picker opens Quit setup, key/catalog check cancels to key entry. See the state tables below. |
| F1 opens CatalogWait help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: F1/? Help | TRUE | [crates/squad-cli/src/wizard.rs:352](crates/squad-cli/src/wizard.rs:352) | [crates/squad-cli/src/wizard.rs:358](crates/squad-cli/src/wizard.rs:358) |  |
| Footer: Esc/q Back | TRUE | [crates/squad-cli/src/wizard.rs:352](crates/squad-cli/src/wizard.rs:352) | [crates/squad-cli/src/wizard.rs:358](crates/squad-cli/src/wizard.rs:358) |  |
| Footer: Ctrl+C Cancel lookup | TRUE | [crates/squad-cli/src/wizard.rs:352](crates/squad-cli/src/wizard.rs:352) | [crates/squad-cli/src/wizard.rs:358](crates/squad-cli/src/wizard.rs:358) |  |

### CreditsLink

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter: Back to recovery options | TRUE | [crates/squad-tui/src/help/content/startup.rs:176](crates/squad-tui/src/help/content/startup.rs:176) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| Esc: Back to recovery options | TRUE | [crates/squad-tui/src/help/content/startup.rs:177](crates/squad-tui/src/help/content/startup.rs:177) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| q: Back to recovery options | TRUE | [crates/squad-tui/src/help/content/startup.rs:178](crates/squad-tui/src/help/content/startup.rs:178) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/startup.rs:179](crates/squad-tui/src/help/content/startup.rs:179) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| Ctrl+C: Exit | TRUE | [crates/squad-tui/src/help/content/startup.rs:180](crates/squad-tui/src/help/content/startup.rs:180) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| F1 opens CreditsLink help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Footer: Enter/Esc/q Back to options | TRUE | [crates/squad-tui/src/startup.rs:1051](crates/squad-tui/src/startup.rs:1051) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| Footer: F1/? Help | TRUE | [crates/squad-tui/src/startup.rs:1051](crates/squad-tui/src/startup.rs:1051) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| Ctrl+C exits (no work running) | TRUE | [crates/squad-tui/src/help/content/startup.rs:174](crates/squad-tui/src/help/content/startup.rs:174) | [crates/squad-tui/src/startup.rs:1117](crates/squad-tui/src/startup.rs:1117) |  |

### ReadinessGate

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Up: Previous choice | TRUE | [crates/squad-tui/src/help/content/startup.rs:195](crates/squad-tui/src/help/content/startup.rs:195) | [crates/squad-tui/src/readiness_admission.rs:145](crates/squad-tui/src/readiness_admission.rs:145) |  |
| Down: Next choice | TRUE | [crates/squad-tui/src/help/content/startup.rs:196](crates/squad-tui/src/help/content/startup.rs:196) | [crates/squad-tui/src/readiness_admission.rs:145](crates/squad-tui/src/readiness_admission.rs:145) |  |
| Enter: Choose the highlighted option | TRUE | [crates/squad-tui/src/help/content/startup.rs:197](crates/squad-tui/src/help/content/startup.rs:197) | [crates/squad-tui/src/readiness_admission.rs:145](crates/squad-tui/src/readiness_admission.rs:145) |  |
| Esc: Cancel this contest request | TRUE | [crates/squad-tui/src/help/content/startup.rs:198](crates/squad-tui/src/help/content/startup.rs:198) | [crates/squad-tui/src/readiness_admission.rs:145](crates/squad-tui/src/readiness_admission.rs:145) |  |
| F1: Help | TRUE | [crates/squad-tui/src/help/content/startup.rs:199](crates/squad-tui/src/help/content/startup.rs:199) | [crates/squad-tui/src/readiness_admission.rs:145](crates/squad-tui/src/readiness_admission.rs:145) |  |
| Ctrl+C: Exit Squad | CONDITIONAL | [crates/squad-tui/src/help/content/startup.rs:200](crates/squad-tui/src/help/content/startup.rs:200) | [crates/squad-tui/src/readiness_admission.rs:145](crates/squad-tui/src/readiness_admission.rs:145) | Outer global interrupt runs first: draft => discard confirmation; active work => stop. The local quit=true branch is shadowed (app.rs:2047). |
| F1 opens ReadinessGate help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |

### Palette

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| F1 opens Palette help | TRUE | [crates/squad-tui/src/widgets/help.rs:133](crates/squad-tui/src/widgets/help.rs:133) | [crates/squad-tui/src/help/mod.rs:821](crates/squad-tui/src/help/mod.rs:821) | Setup uses its explicit HelpState constructor; app screens pass through surface_context. Contexts may be overridden by higher-priority visible dialogs. |
| Backspace edits palette filter | MISSING | No advertised help location found | [crates/squad-tui/src/palette.rs:491](crates/squad-tui/src/palette.rs:491) | Neither palette topic nor footer explicitly identifies Backspace; generic typing/filter prose only. |
| Ctrl+P: commands | DEAD | [crates/squad-tui/src/help/content/palette.rs:11](crates/squad-tui/src/help/content/palette.rs:11) | [crates/squad-tui/src/app.rs:2145](crates/squad-tui/src/app.rs:2145) | Ctrl+P is swallowed while palette owns input; it does not toggle. |
| Up: Previous action | TRUE | [crates/squad-tui/src/help/content/palette.rs:12](crates/squad-tui/src/help/content/palette.rs:12) | [crates/squad-tui/src/palette.rs:483](crates/squad-tui/src/palette.rs:483) |  |
| Down: Next action | TRUE | [crates/squad-tui/src/help/content/palette.rs:13](crates/squad-tui/src/help/content/palette.rs:13) | [crates/squad-tui/src/palette.rs:484](crates/squad-tui/src/palette.rs:484) |  |
| PgUp: Previous ten actions | TRUE | [crates/squad-tui/src/help/content/palette.rs:14](crates/squad-tui/src/help/content/palette.rs:14) | [crates/squad-tui/src/palette.rs:485](crates/squad-tui/src/palette.rs:485) |  |
| PgDn: Next ten actions | TRUE | [crates/squad-tui/src/help/content/palette.rs:15](crates/squad-tui/src/help/content/palette.rs:15) | [crates/squad-tui/src/palette.rs:486](crates/squad-tui/src/palette.rs:486) |  |
| Enter: Open / submit selected action | TRUE | [crates/squad-tui/src/help/content/palette.rs:16](crates/squad-tui/src/help/content/palette.rs:16) | [crates/squad-tui/src/palette.rs:482](crates/squad-tui/src/palette.rs:482) |  |
| Esc: Return to prior view | TRUE | [crates/squad-tui/src/help/content/palette.rs:17](crates/squad-tui/src/help/content/palette.rs:17) | [crates/squad-tui/src/palette.rs:477](crates/squad-tui/src/palette.rs:477) |  |
| Enter runs labelled action or inserts draft without sending | TRUE | [crates/squad-tui/src/help/content/palette.rs:21](crates/squad-tui/src/help/content/palette.rs:21) | [crates/squad-tui/src/palette.rs:526](crates/squad-tui/src/palette.rs:526) | Effect::Local may submit local /sessions,/theme commands; provider-starting keys are refused by palette_replay, app.rs:559. |
| No matches: Ctrl+U clears filter | TRUE | [crates/squad-tui/src/widgets/palette.rs:82](crates/squad-tui/src/widgets/palette.rs:82) | [crates/squad-tui/src/palette.rs:487](crates/squad-tui/src/palette.rs:487) |  |
| No matches: Enter clears search | TRUE | [crates/squad-tui/src/widgets/palette.rs:87](crates/squad-tui/src/widgets/palette.rs:87) | [crates/squad-tui/src/palette.rs:508](crates/squad-tui/src/palette.rs:508) |  |

### Setup quit choices

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Up/Down choose | TRUE | [crates/squad-cli/src/wizard.rs:249](crates/squad-cli/src/wizard.rs:249) | [crates/squad-cli/src/wizard.rs:274](crates/squad-cli/src/wizard.rs:274) |  |
| Footer: Enter selects | TRUE | [crates/squad-cli/src/wizard.rs:249](crates/squad-cli/src/wizard.rs:249) | [crates/squad-cli/src/wizard.rs:274](crates/squad-cli/src/wizard.rs:274) |  |
| Footer: Esc/n continue | TRUE | [crates/squad-cli/src/wizard.rs:249](crates/squad-cli/src/wizard.rs:249) | [crates/squad-cli/src/wizard.rs:274](crates/squad-cli/src/wizard.rs:274) |  |
| Footer: q quit setup | TRUE | [crates/squad-cli/src/wizard.rs:249](crates/squad-cli/src/wizard.rs:249) | [crates/squad-cli/src/wizard.rs:274](crates/squad-cli/src/wizard.rs:274) |  |
| Footer: F1 help | TRUE | [crates/squad-cli/src/wizard.rs:249](crates/squad-cli/src/wizard.rs:249) | [crates/squad-cli/src/wizard.rs:274](crates/squad-cli/src/wizard.rs:274) |  |
| y has no effect | TRUE | [crates/squad-tui/src/help/content/room.rs:85](crates/squad-tui/src/help/content/room.rs:85) | [crates/squad-tui/src/widgets/menu.rs:157](crates/squad-tui/src/widgets/menu.rs:157) |  |
| Check terminal input and restart squad setup. Nothing is saved until you explicitly choose to save. Enter or Esc keeps editing when the choices can accept input; q explicitly quits setup. | CONDITIONAL | [crates/squad-tui/src/help/setup.rs:85](crates/squad-tui/src/help/setup.rs:85) | [crates/squad-cli/src/wizard.rs:286](crates/squad-cli/src/wizard.rs:286) | Enter chooses current row; after selecting Quit, Enter quits. Esc always keeps editing. |

### Armed stop

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Enter keep running | TRUE | [crates/squad-tui/src/app.rs:1651](crates/squad-tui/src/app.rs:1651) | [crates/squad-tui/src/app.rs:2306](crates/squad-tui/src/app.rs:2306) |  |
| Footer: Esc again within 2 seconds stops contest | TRUE | [crates/squad-tui/src/app.rs:1651](crates/squad-tui/src/app.rs:1651) | [crates/squad-tui/src/app.rs:2306](crates/squad-tui/src/app.rs:2306) |  |
| Footer: Ctrl+C cancels work | TRUE | [crates/squad-tui/src/app.rs:1651](crates/squad-tui/src/app.rs:1651) | [crates/squad-tui/src/app.rs:2306](crates/squad-tui/src/app.rs:2306) |  |
| F1 preserves original two-second deadline | TRUE | [crates/squad-tui/src/widgets/help.rs:17](crates/squad-tui/src/widgets/help.rs:17) | [crates/squad-tui/src/app.rs:1708](crates/squad-tui/src/app.rs:1708) |  |

### Census plan pause

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Enter accepts current plan | TRUE | [crates/squad-tui/src/pause.rs:59](crates/squad-tui/src/pause.rs:59) | [crates/squad-tui/src/pause.rs:46](crates/squad-tui/src/pause.rs:46) |  |
| Footer: /continue accepts current plan | TRUE | [crates/squad-tui/src/pause.rs:59](crates/squad-tui/src/pause.rs:59) | [crates/squad-tui/src/pause.rs:46](crates/squad-tui/src/pause.rs:46) |  |
| Footer: /stop cancels | TRUE | [crates/squad-tui/src/pause.rs:59](crates/squad-tui/src/pause.rs:59) | [crates/squad-tui/src/pause.rs:46](crates/squad-tui/src/pause.rs:46) |  |

### Guided chain review

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/guided_chain_review.rs:237](crates/squad-tui/src/guided_chain_review.rs:237) | [crates/squad-tui/src/guided_chain_review.rs:140](crates/squad-tui/src/guided_chain_review.rs:140) |  |
| Footer: Enter uses selected | TRUE | [crates/squad-tui/src/guided_chain_review.rs:237](crates/squad-tui/src/guided_chain_review.rs:237) | [crates/squad-tui/src/guided_chain_review.rs:140](crates/squad-tui/src/guided_chain_review.rs:140) |  |
| Footer: Esc/q cancel | TRUE | [crates/squad-tui/src/guided_chain_review.rs:237](crates/squad-tui/src/guided_chain_review.rs:237) | [crates/squad-tui/src/guided_chain_review.rs:140](crates/squad-tui/src/guided_chain_review.rs:140) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/guided_chain_review.rs:237](crates/squad-tui/src/guided_chain_review.rs:237) | [crates/squad-tui/src/guided_chain_review.rs:140](crates/squad-tui/src/guided_chain_review.rs:140) |  |
| 1/f: choose free roster | TRUE | [crates/squad-tui/src/guided_chain_review.rs:172](crates/squad-tui/src/guided_chain_review.rs:172) | [crates/squad-tui/src/guided_chain_review.rs:140](crates/squad-tui/src/guided_chain_review.rs:140) |  |
| 2/c: choose cheaper paid roster | TRUE | [crates/squad-tui/src/guided_chain_review.rs:172](crates/squad-tui/src/guided_chain_review.rs:172) | [crates/squad-tui/src/guided_chain_review.rs:140](crates/squad-tui/src/guided_chain_review.rs:140) |  |
| 3/t: approve tournament then quote later stages | TRUE | [crates/squad-tui/src/guided_chain_review.rs:172](crates/squad-tui/src/guided_chain_review.rs:172) | [crates/squad-tui/src/guided_chain_review.rs:140](crates/squad-tui/src/guided_chain_review.rs:140) |  |
| 4/q/Esc: cancel and keep brief | TRUE | [crates/squad-tui/src/guided_chain_review.rs:172](crates/squad-tui/src/guided_chain_review.rs:172) | [crates/squad-tui/src/guided_chain_review.rs:140](crates/squad-tui/src/guided_chain_review.rs:140) |  |

### Guided chain review — changing roster

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Esc/q Cancel | DEAD | [crates/squad-tui/src/guided_chain_review.rs:239](crates/squad-tui/src/guided_chain_review.rs:239) | [crates/squad-tui/src/guided_chain_review.rs:137](crates/squad-tui/src/guided_chain_review.rs:137) | When review.changing is Some, handler returns true before key dispatch; only Ctrl+C is passed through. Footer does not change. |
| Footer: F1 Help | DEAD | [crates/squad-tui/src/guided_chain_review.rs:240](crates/squad-tui/src/guided_chain_review.rs:240) | [crates/squad-tui/src/guided_chain_review.rs:137](crates/squad-tui/src/guided_chain_review.rs:137) | Same early return; no F1 during roster-change acknowledgement. |

### Startup — opening room

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Ctrl+C Quit | TRUE | [crates/squad-tui/src/startup.rs:213](crates/squad-tui/src/startup.rs:213) | [crates/squad-tui/src/startup.rs:562](crates/squad-tui/src/startup.rs:562) |  |
| Footer: F1/? Help | TRUE | [crates/squad-tui/src/startup.rs:213](crates/squad-tui/src/startup.rs:213) | [crates/squad-tui/src/startup.rs:562](crates/squad-tui/src/startup.rs:562) |  |
| Enter dismisses upgrade notice | TRUE | [crates/squad-tui/src/startup.rs:204](crates/squad-tui/src/startup.rs:204) | [crates/squad-tui/src/startup.rs:563](crates/squad-tui/src/startup.rs:563) |  |

### Startup — catalog discovery

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: ? Help | DEAD | [crates/squad-tui/src/startup.rs:213](crates/squad-tui/src/startup.rs:213) | [crates/squad-tui/src/startup.rs:449](crates/squad-tui/src/startup.rs:449) | wait_catalog handles Ctrl+C and Enter-for-notice only. F1 also ignored; unlike run_opening it has no HelpState. |
| Ctrl+C Quit | TRUE | [crates/squad-tui/src/startup.rs:213](crates/squad-tui/src/startup.rs:213) | [crates/squad-tui/src/startup.rs:450](crates/squad-tui/src/startup.rs:450) |  |

### Startup — recovery

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Enter/r retry check | TRUE | [crates/squad-tui/src/startup.rs:832](crates/squad-tui/src/startup.rs:832) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| Footer: m choose different models | TRUE | [crates/squad-tui/src/startup.rs:832](crates/squad-tui/src/startup.rs:832) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| Footer: q Quit | TRUE | [crates/squad-tui/src/startup.rs:832](crates/squad-tui/src/startup.rs:832) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| Footer: F1/? Help | TRUE | [crates/squad-tui/src/startup.rs:832](crates/squad-tui/src/startup.rs:832) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |  |
| Help: Esc Quit | DEAD | [crates/squad-tui/src/startup.rs:1008](crates/squad-tui/src/startup.rs:1008) | [crates/squad-tui/src/startup.rs:1116](crates/squad-tui/src/startup.rs:1116) | Dispatch says “KeyCode::Esc if help.is_none() => continue”; recovery remains open. |
| c continues without failed models when offered | TRUE | [crates/squad-tui/src/startup.rs:1011](crates/squad-tui/src/startup.rs:1011) | [crates/squad-tui/src/startup.rs:1149](crates/squad-tui/src/startup.rs:1149) |  |
| a shows account credits link when needed | TRUE | [crates/squad-tui/src/startup.rs:1018](crates/squad-tui/src/startup.rs:1018) | [crates/squad-tui/src/startup.rs:1091](crates/squad-tui/src/startup.rs:1091) |  |

### ModelPicker — low ready

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Enter Use default | TRUE | [crates/squad-tui/src/wizard.rs:1022](crates/squad-tui/src/wizard.rs:1022) | [crates/squad-cli/src/wizard.rs:1622](crates/squad-cli/src/wizard.rs:1622) |  |
| Footer: e expert picker | TRUE | [crates/squad-tui/src/wizard.rs:1022](crates/squad-tui/src/wizard.rs:1022) | [crates/squad-cli/src/wizard.rs:1622](crates/squad-cli/src/wizard.rs:1622) |  |
| Footer: s include shaky | TRUE | [crates/squad-tui/src/wizard.rs:1022](crates/squad-tui/src/wizard.rs:1022) | [crates/squad-cli/src/wizard.rs:1622](crates/squad-cli/src/wizard.rs:1622) |  |
| Footer: a add paid key | TRUE | [crates/squad-tui/src/wizard.rs:1022](crates/squad-tui/src/wizard.rs:1022) | [crates/squad-cli/src/wizard.rs:1622](crates/squad-cli/src/wizard.rs:1622) |  |
| Footer: Esc/q back | TRUE | [crates/squad-tui/src/wizard.rs:1022](crates/squad-tui/src/wizard.rs:1022) | [crates/squad-cli/src/wizard.rs:1622](crates/squad-cli/src/wizard.rs:1622) |  |
| Help: Up/Down chooses (inherited ModelPicker topic) | DEAD | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | [crates/squad-cli/src/wizard.rs:1622](crates/squad-cli/src/wizard.rs:1622) | No Up/Down cases in low_ready branch; Enter always low_ready_default(), independent of highlighted row. |
| Help: Esc/q exits | CONDITIONAL | [crates/squad-tui/src/wizard.rs:598](crates/squad-tui/src/wizard.rs:598) | [crates/squad-cli/src/wizard.rs:1575](crates/squad-cli/src/wizard.rs:1575) | Exits picker in reuse_session; initial setup goes back to key entry rather than exiting setup. |
| u uses ready models when any exist | TRUE | [crates/squad-tui/src/wizard.rs:598](crates/squad-tui/src/wizard.rs:598) | [crates/squad-cli/src/wizard.rs:1632](crates/squad-cli/src/wizard.rs:1632) |  |

### ModelPicker — nothing works

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Enter selects recovery | TRUE | [crates/squad-tui/src/wizard.rs:1558](crates/squad-tui/src/wizard.rs:1558) | [crates/squad-cli/src/wizard.rs:1587](crates/squad-cli/src/wizard.rs:1587) |  |
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/wizard.rs:1558](crates/squad-tui/src/wizard.rs:1558) | [crates/squad-cli/src/wizard.rs:1587](crates/squad-cli/src/wizard.rs:1587) |  |
| Footer: r retries | TRUE | [crates/squad-tui/src/wizard.rs:1558](crates/squad-tui/src/wizard.rs:1558) | [crates/squad-cli/src/wizard.rs:1587](crates/squad-cli/src/wizard.rs:1587) |  |
| Footer: k changes key | TRUE | [crates/squad-tui/src/wizard.rs:1558](crates/squad-tui/src/wizard.rs:1558) | [crates/squad-cli/src/wizard.rs:1587](crates/squad-cli/src/wizard.rs:1587) |  |
| Footer: f scans free models | TRUE | [crates/squad-tui/src/wizard.rs:1558](crates/squad-tui/src/wizard.rs:1558) | [crates/squad-cli/src/wizard.rs:1587](crates/squad-cli/src/wizard.rs:1587) |  |
| Footer: b/q back | TRUE | [crates/squad-tui/src/wizard.rs:1558](crates/squad-tui/src/wizard.rs:1558) | [crates/squad-cli/src/wizard.rs:1587](crates/squad-cli/src/wizard.rs:1587) |  |
| Footer: F1/? help | TRUE | [crates/squad-tui/src/wizard.rs:1558](crates/squad-tui/src/wizard.rs:1558) | [crates/squad-cli/src/wizard.rs:1587](crates/squad-cli/src/wizard.rs:1587) |  |
| Esc back to change key | CONDITIONAL | [crates/squad-tui/src/wizard.rs:1561](crates/squad-tui/src/wizard.rs:1561) | [crates/squad-cli/src/wizard.rs:1575](crates/squad-cli/src/wizard.rs:1575) | reuse_session exits to saved room instead; normal setup returns to key. |

### Setup destination choices

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Up/Down choose | TRUE | [crates/squad-cli/src/wizard/setup_destination.rs:268](crates/squad-cli/src/wizard/setup_destination.rs:268) | [crates/squad-cli/src/wizard/setup_destination.rs:303](crates/squad-cli/src/wizard/setup_destination.rs:303) |  |
| Footer: Enter selected action | TRUE | [crates/squad-cli/src/wizard/setup_destination.rs:268](crates/squad-cli/src/wizard/setup_destination.rs:268) | [crates/squad-cli/src/wizard/setup_destination.rs:303](crates/squad-cli/src/wizard/setup_destination.rs:303) |  |
| Footer: s session only | TRUE | [crates/squad-cli/src/wizard/setup_destination.rs:268](crates/squad-cli/src/wizard/setup_destination.rs:268) | [crates/squad-cli/src/wizard/setup_destination.rs:303](crates/squad-cli/src/wizard/setup_destination.rs:303) |  |
| Footer: p file path | TRUE | [crates/squad-cli/src/wizard/setup_destination.rs:268](crates/squad-cli/src/wizard/setup_destination.rs:268) | [crates/squad-cli/src/wizard/setup_destination.rs:303](crates/squad-cli/src/wizard/setup_destination.rs:303) |  |
| Footer: Esc/q exit | TRUE | [crates/squad-cli/src/wizard/setup_destination.rs:268](crates/squad-cli/src/wizard/setup_destination.rs:268) | [crates/squad-cli/src/wizard/setup_destination.rs:303](crates/squad-cli/src/wizard/setup_destination.rs:303) |  |
| Footer: F1/? help | TRUE | [crates/squad-cli/src/wizard/setup_destination.rs:268](crates/squad-cli/src/wizard/setup_destination.rs:268) | [crates/squad-cli/src/wizard/setup_destination.rs:303](crates/squad-cli/src/wizard/setup_destination.rs:303) |  |
| F1 inherited WizardKey: Alt+o opens key page | DEAD | [crates/squad-tui/src/help/content/startup.rs:58](crates/squad-tui/src/help/content/startup.rs:58) | [crates/squad-cli/src/wizard/setup_destination.rs:309](crates/squad-cli/src/wizard/setup_destination.rs:309) | Uses WizardKey static topic, but no Alt+o handler in destination decision. |
| F1 inherited WizardKey: Esc opens Quit setup choices | FALSE | [crates/squad-tui/src/help/content/startup.rs:58](crates/squad-tui/src/help/content/startup.rs:58) | [crates/squad-cli/src/wizard/setup_destination.rs:359](crates/squad-cli/src/wizard/setup_destination.rs:359) | Here Esc directly selects DestinationAction::Exit; no keep-editing confirmation. Dynamic notice says Esc/q exits, contradicting static summary. |
| Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. | CONDITIONAL | [crates/squad-tui/src/help/setup.rs:33](crates/squad-tui/src/help/setup.rs:33) | [crates/squad-cli/src/wizard/setup_destination.rs:359](crates/squad-cli/src/wizard/setup_destination.rs:359) | Enter uses highlighted choice; s is always the session-only shortcut. Session-only is only the initial default. |
| Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. | CONDITIONAL | [crates/squad-tui/src/help/setup.rs:37](crates/squad-tui/src/help/setup.rs:37) | [crates/squad-cli/src/wizard/setup_destination.rs:359](crates/squad-cli/src/wizard/setup_destination.rs:359) | Enter uses highlighted choice; s is always the session-only shortcut. Session-only is only the initial default. |
| Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. | CONDITIONAL | [crates/squad-tui/src/help/setup.rs:41](crates/squad-tui/src/help/setup.rs:41) | [crates/squad-cli/src/wizard/setup_destination.rs:359](crates/squad-cli/src/wizard/setup_destination.rs:359) | Enter uses highlighted choice; s is always the session-only shortcut. Session-only is only the initial default. |
| Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. | CONDITIONAL | [crates/squad-tui/src/help/setup.rs:45](crates/squad-tui/src/help/setup.rs:45) | [crates/squad-cli/src/wizard/setup_destination.rs:359](crates/squad-cli/src/wizard/setup_destination.rs:359) | Enter uses highlighted choice; s is always the session-only shortcut. Session-only is only the initial default. |
| Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. | CONDITIONAL | [crates/squad-tui/src/help/setup.rs:49](crates/squad-tui/src/help/setup.rs:49) | [crates/squad-cli/src/wizard/setup_destination.rs:359](crates/squad-cli/src/wizard/setup_destination.rs:359) | Enter uses highlighted choice; s is always the session-only shortcut. Session-only is only the initial default. |

### Setup destination path

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Enter Use path | TRUE | [crates/squad-cli/src/wizard/setup_destination.rs:285](crates/squad-cli/src/wizard/setup_destination.rs:285) | [crates/squad-cli/src/wizard/setup_destination.rs:319](crates/squad-cli/src/wizard/setup_destination.rs:319) |  |
| Footer: Esc Destination choices | TRUE | [crates/squad-cli/src/wizard/setup_destination.rs:285](crates/squad-cli/src/wizard/setup_destination.rs:285) | [crates/squad-cli/src/wizard/setup_destination.rs:319](crates/squad-cli/src/wizard/setup_destination.rs:319) |  |
| Footer: F1 Help | TRUE | [crates/squad-cli/src/wizard/setup_destination.rs:285](crates/squad-cli/src/wizard/setup_destination.rs:285) | [crates/squad-cli/src/wizard/setup_destination.rs:319](crates/squad-cli/src/wizard/setup_destination.rs:319) |  |
| Footer: Ctrl+C Exit | TRUE | [crates/squad-cli/src/wizard/setup_destination.rs:285](crates/squad-cli/src/wizard/setup_destination.rs:285) | [crates/squad-cli/src/wizard/setup_destination.rs:319](crates/squad-cli/src/wizard/setup_destination.rs:319) |  |
| F1 inherited ExportPath: “Enter writes” | FALSE | [crates/squad-tui/src/help/content/room.rs:116](crates/squad-tui/src/help/content/room.rs:116) | [crates/squad-cli/src/wizard/setup_destination.rs:328](crates/squad-cli/src/wizard/setup_destination.rs:328) | Here Enter accepts/prepares destination and returns to setup. It does not save an export or the key. |
| F1 inherited ExportPath: Tab chooses unused filename | DEAD | [crates/squad-tui/src/help/content/room.rs:116](crates/squad-tui/src/help/content/room.rs:116) | [crates/squad-cli/src/wizard/setup_destination.rs:319](crates/squad-cli/src/wizard/setup_destination.rs:319) | No Tab case; no export collision alternative exists here. |

### Setup no usable models

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Up/Down choose | TRUE | [crates/squad-cli/src/wizard/unavailable.rs:78](crates/squad-cli/src/wizard/unavailable.rs:78) | [crates/squad-cli/src/wizard/unavailable.rs:103](crates/squad-cli/src/wizard/unavailable.rs:103) |  |
| Footer: Enter selected action | TRUE | [crates/squad-cli/src/wizard/unavailable.rs:78](crates/squad-cli/src/wizard/unavailable.rs:78) | [crates/squad-cli/src/wizard/unavailable.rs:103](crates/squad-cli/src/wizard/unavailable.rs:103) |  |
| Footer: s save key and try later | TRUE | [crates/squad-cli/src/wizard/unavailable.rs:78](crates/squad-cli/src/wizard/unavailable.rs:78) | [crates/squad-cli/src/wizard/unavailable.rs:103](crates/squad-cli/src/wizard/unavailable.rs:103) |  |
| Footer: p paid consent | TRUE | [crates/squad-cli/src/wizard/unavailable.rs:78](crates/squad-cli/src/wizard/unavailable.rs:78) | [crates/squad-cli/src/wizard/unavailable.rs:103](crates/squad-cli/src/wizard/unavailable.rs:103) |  |
| Footer: Esc/q quit | TRUE | [crates/squad-cli/src/wizard/unavailable.rs:78](crates/squad-cli/src/wizard/unavailable.rs:78) | [crates/squad-cli/src/wizard/unavailable.rs:103](crates/squad-cli/src/wizard/unavailable.rs:103) |  |
| Footer: F1/? help | TRUE | [crates/squad-cli/src/wizard/unavailable.rs:78](crates/squad-cli/src/wizard/unavailable.rs:78) | [crates/squad-cli/src/wizard/unavailable.rs:103](crates/squad-cli/src/wizard/unavailable.rs:103) |  |
| F1 opens ModelPicker rather than a no-usable-models topic | CONDITIONAL | [crates/squad-cli/src/wizard.rs:2230](crates/squad-cli/src/wizard.rs:2230) | [crates/squad-cli/src/wizard/unavailable.rs:110](crates/squad-cli/src/wizard/unavailable.rs:110) | Dynamic notice lists current choices, but static picker summary still advertises Space/f/r/Enter saves with different or ignored semantics here. |
| Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. The key is only in memory. Enter explicitly saves it and exits, p opens paid consent without saving, and Esc or q exits without saving. | CONDITIONAL | [crates/squad-tui/src/help/setup.rs:25](crates/squad-tui/src/help/setup.rs:25) | [crates/squad-cli/src/wizard/unavailable.rs:118](crates/squad-cli/src/wizard/unavailable.rs:118) | Only initially selected Save/Try later; on another highlighted row Enter executes that choice. |
| Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. The key is only in memory. Enter explicitly saves it and exits, p opens paid consent without saving, and Esc or q exits without saving. | CONDITIONAL | [crates/squad-tui/src/help/setup.rs:29](crates/squad-tui/src/help/setup.rs:29) | [crates/squad-cli/src/wizard/unavailable.rs:118](crates/squad-cli/src/wizard/unavailable.rs:118) | Only initially selected Save/Try later; on another highlighted row Enter executes that choice. |

### Session rename

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Enter saves | TRUE | [crates/squad-tui/src/session_picker.rs:335](crates/squad-tui/src/session_picker.rs:335) | [crates/squad-tui/src/session_picker.rs:125](crates/squad-tui/src/session_picker.rs:125) |  |
| Footer: Esc cancels | TRUE | [crates/squad-tui/src/session_picker.rs:335](crates/squad-tui/src/session_picker.rs:335) | [crates/squad-tui/src/session_picker.rs:125](crates/squad-tui/src/session_picker.rs:125) |  |
| Footer: Ctrl+U clears | TRUE | [crates/squad-tui/src/session_picker.rs:335](crates/squad-tui/src/session_picker.rs:335) | [crates/squad-tui/src/session_picker.rs:125](crates/squad-tui/src/session_picker.rs:125) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/session_picker.rs:335](crates/squad-tui/src/session_picker.rs:335) | [crates/squad-tui/src/session_picker.rs:125](crates/squad-tui/src/session_picker.rs:125) |  |
| Empty names refused | TRUE | [crates/squad-tui/src/help/content/room.rs:191](crates/squad-tui/src/help/content/room.rs:191) | [crates/squad-tui/src/session_picker.rs:132](crates/squad-tui/src/session_picker.rs:132) |  |
| Sessions topic: q closes without switching | FALSE | [crates/squad-tui/src/help/content/room.rs:191](crates/squad-tui/src/help/content/room.rs:191) | [crates/squad-tui/src/session_picker.rs:191](crates/squad-tui/src/session_picker.rs:191) | During rename q is inserted into the session name. F1 still returns the undifferentiated Sessions topic; no rename context qualifier. |
| Footer: Ctrl+C exit | CONDITIONAL | [crates/squad-tui/src/session_picker.rs:335](crates/squad-tui/src/session_picker.rs:335) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Global intercept happens before session_picker_event; active work/preview cancelled first, unsaved underlying draft requires confirmation. |
| Left/Right/Home/End cursor editing | MISSING | No advertised help location found | [crates/squad-tui/src/session_picker.rs:159](crates/squad-tui/src/session_picker.rs:159) | F1 returns the generic browser topic; rename footer names only save/cancel/clear. |
| Delete deletes next name character | MISSING | No advertised help location found | [crates/squad-tui/src/session_picker.rs:182](crates/squad-tui/src/session_picker.rs:182) | Delete is documented as deleting a session in the generic topic, with no rename qualification. |

### Session delete confirmation

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/session_picker.rs:339](crates/squad-tui/src/session_picker.rs:339) | [crates/squad-tui/src/session_picker.rs:203](crates/squad-tui/src/session_picker.rs:203) |  |
| Footer: Enter confirms selected choice | TRUE | [crates/squad-tui/src/session_picker.rs:339](crates/squad-tui/src/session_picker.rs:339) | [crates/squad-tui/src/session_picker.rs:203](crates/squad-tui/src/session_picker.rs:203) |  |
| Footer: Esc keeps | TRUE | [crates/squad-tui/src/session_picker.rs:339](crates/squad-tui/src/session_picker.rs:339) | [crates/squad-tui/src/session_picker.rs:203](crates/squad-tui/src/session_picker.rs:203) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/session_picker.rs:339](crates/squad-tui/src/session_picker.rs:339) | [crates/squad-tui/src/session_picker.rs:203](crates/squad-tui/src/session_picker.rs:203) |  |
| Default Enter keeps session | TRUE | [crates/squad-tui/src/help/content/room.rs:191](crates/squad-tui/src/help/content/room.rs:191) | [crates/squad-tui/src/session_picker.rs:210](crates/squad-tui/src/session_picker.rs:210) |  |
| Enter on conversation-only removes conversation, preserves files | TRUE | [crates/squad-tui/src/session_picker.rs:370](crates/squad-tui/src/session_picker.rs:370) | [crates/squad-tui/src/session_picker.rs:217](crates/squad-tui/src/session_picker.rs:217) |  |
| Enter on with-files removes session-directory files too | TRUE | [crates/squad-tui/src/session_picker.rs:370](crates/squad-tui/src/session_picker.rs:370) | [crates/squad-tui/src/session_picker.rs:217](crates/squad-tui/src/session_picker.rs:217) |  |
| q keeps session | TRUE | [crates/squad-tui/src/help/content/room.rs:191](crates/squad-tui/src/help/content/room.rs:191) | [crates/squad-tui/src/session_picker.rs:205](crates/squad-tui/src/session_picker.rs:205) |  |
| Footer: Ctrl+C exit | CONDITIONAL | [crates/squad-tui/src/session_picker.rs:339](crates/squad-tui/src/session_picker.rs:339) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Global intercept happens before session_picker_event; active work/preview cancelled first, unsaved underlying draft requires confirmation. |
| Left/Right/Tab changes deletion choice | MISSING | No advertised help location found | [crates/squad-tui/src/session_picker.rs:206](crates/squad-tui/src/session_picker.rs:206) | Only Up/Down advertised in current footer and F1 topic. |

### F1 help reader

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| PgUp/PgDn scroll | TRUE | [crates/squad-tui/src/widgets/help.rs:911](crates/squad-tui/src/widgets/help.rs:911) | [crates/squad-tui/src/widgets/help.rs:822](crates/squad-tui/src/widgets/help.rs:822) |  |
| Tab index / reader | TRUE | [crates/squad-tui/src/widgets/help.rs:911](crates/squad-tui/src/widgets/help.rs:911) | [crates/squad-tui/src/widgets/help.rs:828](crates/squad-tui/src/widgets/help.rs:828) |  |
| Up/Down select topic | TRUE | [crates/squad-tui/src/widgets/help.rs:911](crates/squad-tui/src/widgets/help.rs:911) | [crates/squad-tui/src/widgets/help.rs:812](crates/squad-tui/src/widgets/help.rs:812) |  |
| Enter open topic | TRUE | [crates/squad-tui/src/widgets/help.rs:911](crates/squad-tui/src/widgets/help.rs:911) | [crates/squad-tui/src/widgets/help.rs:832](crates/squad-tui/src/widgets/help.rs:832) |  |
| g globals / topic | TRUE | [crates/squad-tui/src/widgets/help.rs:911](crates/squad-tui/src/widgets/help.rs:911) | [crates/squad-tui/src/widgets/help.rs:786](crates/squad-tui/src/widgets/help.rs:786) |  |
| / search | TRUE | [crates/squad-tui/src/widgets/help.rs:919](crates/squad-tui/src/widgets/help.rs:919) | [crates/squad-tui/src/widgets/help.rs:806](crates/squad-tui/src/widgets/help.rs:806) |  |
| Backspace back | TRUE | [crates/squad-tui/src/widgets/help.rs:925](crates/squad-tui/src/widgets/help.rs:925) | [crates/squad-tui/src/widgets/help.rs:791](crates/squad-tui/src/widgets/help.rs:791) |  |
| Backspace edit filter | TRUE | [crates/squad-tui/src/widgets/help.rs:915](crates/squad-tui/src/widgets/help.rs:915) | [crates/squad-tui/src/widgets/help.rs:860](crates/squad-tui/src/widgets/help.rs:860) |  |
| Enter clears search with no matches | TRUE | [crates/squad-tui/src/widgets/help.rs:1173](crates/squad-tui/src/widgets/help.rs:1173) | [crates/squad-tui/src/widgets/help.rs:833](crates/squad-tui/src/widgets/help.rs:833) |  |
| Enter inserts displayed example as draft, never submits | TRUE | [crates/squad-tui/src/widgets/help.rs:1019](crates/squad-tui/src/widgets/help.rs:1019) | [crates/squad-tui/src/app.rs:2270](crates/squad-tui/src/app.rs:2270) |  |
| Esc/F1 returns to underlying screen | TRUE | [crates/squad-tui/src/widgets/help.rs:764](crates/squad-tui/src/widgets/help.rs:764) | [crates/squad-tui/src/widgets/help.rs:764](crates/squad-tui/src/widgets/help.rs:764) |  |
| q closes help | CONDITIONAL | [crates/squad-tui/src/widgets/help.rs:765](crates/squad-tui/src/widgets/help.rs:765) | [crates/squad-tui/src/widgets/help.rs:765](crates/squad-tui/src/widgets/help.rs:765) | Only outside filter mode; q types into the filter otherwise. F1 and Esc always close. |
| Private key origin: search/typing disabled, browse with arrows/Tab/Enter | TRUE | [crates/squad-tui/src/widgets/help.rs:749](crates/squad-tui/src/widgets/help.rs:749) | [crates/squad-tui/src/widgets/help.rs:774](crates/squad-tui/src/widgets/help.rs:774) |  |
| Private-paste warning: Backspace clears warning for a new search | TRUE | [crates/squad-tui/src/widgets/help.rs:751](crates/squad-tui/src/widgets/help.rs:751) | [crates/squad-tui/src/widgets/help.rs:778](crates/squad-tui/src/widgets/help.rs:778) |  |
| Global room-only keys require finishing setup/closing current view | TRUE | [crates/squad-tui/src/widgets/help.rs:1074](crates/squad-tui/src/widgets/help.rs:1074) | [crates/squad-tui/src/widgets/help.rs:1077](crates/squad-tui/src/widgets/help.rs:1077) | This qualification makes the g reference a room-key reference, not a promise that F5/F6/etc work inside every modal. |

### Completed room footer

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: /save | TRUE | [crates/squad-tui/src/ui.rs:1839](crates/squad-tui/src/ui.rs:1839) | [crates/squad-tui/src/app.rs:559](crates/squad-tui/src/app.rs:559) |  |
| Footer: /export <mode> | TRUE | [crates/squad-tui/src/ui.rs:1839](crates/squad-tui/src/ui.rs:1839) | [crates/squad-tui/src/app.rs:559](crates/squad-tui/src/app.rs:559) |  |
| Footer: F7 details | TRUE | [crates/squad-tui/src/ui.rs:1839](crates/squad-tui/src/ui.rs:1839) | [crates/squad-tui/src/app.rs:559](crates/squad-tui/src/app.rs:559) |  |
| Footer: Ctrl+G mode | TRUE | [crates/squad-tui/src/ui.rs:1839](crates/squad-tui/src/ui.rs:1839) | [crates/squad-tui/src/app.rs:559](crates/squad-tui/src/app.rs:559) |  |
| Footer: End back to live when paused | TRUE | [crates/squad-tui/src/ui.rs:1839](crates/squad-tui/src/ui.rs:1839) | [crates/squad-tui/src/app.rs:559](crates/squad-tui/src/app.rs:559) |  |
| Esc back | CONDITIONAL | [crates/squad-tui/src/ui.rs:1843](crates/squad-tui/src/ui.rs:1843) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | Esc dismisses overlays/history/quotes/notice/outcome in that order; it does not necessarily return to a prior screen. |
| Ctrl+C quit | CONDITIONAL | [crates/squad-tui/src/ui.rs:1845](crates/squad-tui/src/ui.rs:1845) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Complete latest lifecycle does not guarantee idle ordinary replies; also confirms unsaved draft. |

### Slash command reference

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| /set [NAME VALUE] (omit to list settings) | TRUE | [crates/squad-protocol/src/parser/parser.rs:714](crates/squad-protocol/src/parser/parser.rs:714) | [crates/squad-protocol/src/parser/parser.rs:772](crates/squad-protocol/src/parser/parser.rs:772) | This line promises syntax only; current-state refusal is not a dead command. |
| /answer <literal text> | TRUE | [crates/squad-protocol/src/parser/parser.rs:715](crates/squad-protocol/src/parser/parser.rs:715) | [crates/squad-protocol/src/parser/parser.rs:758](crates/squad-protocol/src/parser/parser.rs:758) | This line promises syntax only; current-state refusal is not a dead command. |
| /stop [@nick] | TRUE | [crates/squad-protocol/src/parser/parser.rs:716](crates/squad-protocol/src/parser/parser.rs:716) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | This line promises syntax only; current-state refusal is not a dead command. |
| /judge [debateId] | TRUE | [crates/squad-protocol/src/parser/parser.rs:717](crates/squad-protocol/src/parser/parser.rs:717) | [crates/squad-protocol/src/parser/parser.rs:813](crates/squad-protocol/src/parser/parser.rs:813) | This line promises syntax only; current-state refusal is not a dead command. |
| /regen [messageId] | TRUE | [crates/squad-protocol/src/parser/parser.rs:718](crates/squad-protocol/src/parser/parser.rs:718) | [crates/squad-protocol/src/parser/parser.rs:824](crates/squad-protocol/src/parser/parser.rs:824) | This line promises syntax only; current-state refusal is not a dead command. |
| /clear  | TRUE | [crates/squad-protocol/src/parser/parser.rs:719](crates/squad-protocol/src/parser/parser.rs:719) | [crates/squad-protocol/src/parser/parser.rs:929](crates/squad-protocol/src/parser/parser.rs:929) | This line promises syntax only; current-state refusal is not a dead command. |
| /who  | TRUE | [crates/squad-protocol/src/parser/parser.rs:720](crates/squad-protocol/src/parser/parser.rs:720) | [crates/squad-protocol/src/parser/parser.rs:929](crates/squad-protocol/src/parser/parser.rs:929) | This line promises syntax only; current-state refusal is not a dead command. |
| /ping  | TRUE | [crates/squad-protocol/src/parser/parser.rs:721](crates/squad-protocol/src/parser/parser.rs:721) | [crates/squad-protocol/src/parser/parser.rs:929](crates/squad-protocol/src/parser/parser.rs:929) | This line promises syntax only; current-state refusal is not a dead command. |
| /models  | TRUE | [crates/squad-protocol/src/parser/parser.rs:722](crates/squad-protocol/src/parser/parser.rs:722) | [crates/squad-tui/src/app.rs:567](crates/squad-tui/src/app.rs:567) | This line promises syntax only; current-state refusal is not a dead command. |
| /help  | TRUE | [crates/squad-protocol/src/parser/parser.rs:723](crates/squad-protocol/src/parser/parser.rs:723) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) | This line promises syntax only; current-state refusal is not a dead command. |
| /export <scope> [contestId] (see scopes below) | TRUE | [crates/squad-protocol/src/parser/parser.rs:724](crates/squad-protocol/src/parser/parser.rs:724) | [crates/squad-protocol/src/parser/parser.rs:875](crates/squad-protocol/src/parser/parser.rs:875) | This line promises syntax only; current-state refusal is not a dead command. |
| /save [path] | TRUE | [crates/squad-protocol/src/parser/parser.rs:725](crates/squad-protocol/src/parser/parser.rs:725) | [crates/squad-protocol/src/parser/parser.rs:924](crates/squad-protocol/src/parser/parser.rs:924) | This line promises syntax only; current-state refusal is not a dead command. |
| /accept <cellId…> -- <reason> | TRUE | [crates/squad-protocol/src/parser/parser.rs:727](crates/squad-protocol/src/parser/parser.rs:727) | [crates/squad-protocol/src/parser/parser.rs:848](crates/squad-protocol/src/parser/parser.rs:848) | This line promises syntax only; current-state refusal is not a dead command. |
| /help [topic] opens contextual help | TRUE | [crates/squad-tui/src/help/mod.rs:557](crates/squad-tui/src/help/mod.rs:557) | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) |  |
| /sessions lists/switches sessions | TRUE | [crates/squad-tui/src/help/mod.rs:518](crates/squad-tui/src/help/mod.rs:518) | [crates/squad-tui/src/app.rs:598](crates/squad-tui/src/app.rs:598) |  |
| /theme Up/Down preview; Enter keep; Esc restore | TRUE | [crates/squad-tui/src/help/mod.rs:520](crates/squad-tui/src/help/mod.rs:520) | [crates/squad-tui/src/theme/picker.rs:143](crates/squad-tui/src/theme/picker.rs:143) |  |
| /export mode uses latest matching contest; explicit ID chooses exact result | TRUE | [crates/squad-tui/src/help/mod.rs:525](crates/squad-tui/src/help/mod.rs:525) | [crates/squad-tui/src/actions.rs:337](crates/squad-tui/src/actions.rs:337) |  |

### Error recovery choices

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Up/Down chooses | TRUE | [crates/squad-tui/src/recovery.rs:650](crates/squad-tui/src/recovery.rs:650) | [crates/squad-tui/src/recovery.rs:162](crates/squad-tui/src/recovery.rs:162) |  |
| Footer: Enter chooses highlighted repair | TRUE | [crates/squad-tui/src/recovery.rs:650](crates/squad-tui/src/recovery.rs:650) | [crates/squad-tui/src/recovery.rs:162](crates/squad-tui/src/recovery.rs:162) |  |
| Footer: PgUp/PgDn reads details | TRUE | [crates/squad-tui/src/recovery.rs:650](crates/squad-tui/src/recovery.rs:650) | [crates/squad-tui/src/recovery.rs:162](crates/squad-tui/src/recovery.rs:162) |  |
| Footer: Esc cancels | TRUE | [crates/squad-tui/src/recovery.rs:650](crates/squad-tui/src/recovery.rs:650) | [crates/squad-tui/src/recovery.rs:162](crates/squad-tui/src/recovery.rs:162) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/recovery.rs:650](crates/squad-tui/src/recovery.rs:650) | [crates/squad-tui/src/recovery.rs:162](crates/squad-tui/src/recovery.rs:162) |  |
| Tab more when more than four options | TRUE | [crates/squad-tui/src/recovery.rs:648](crates/squad-tui/src/recovery.rs:648) | [crates/squad-tui/src/recovery.rs:114](crates/squad-tui/src/recovery.rs:114) |  |
| Ctrl+C exit | CONDITIONAL | [crates/squad-tui/src/recovery.rs:650](crates/squad-tui/src/recovery.rs:650) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Draft confirmation or cancellation precedes exit. |
| q cancels | TRUE | [crates/squad-tui/src/help/content/room.rs:71](crates/squad-tui/src/help/content/room.rs:71) | [crates/squad-tui/src/recovery.rs:108](crates/squad-tui/src/recovery.rs:108) |  |
| F1 opens contextual recovery topic | CONDITIONAL | [crates/squad-tui/src/widgets/help.rs:471](crates/squad-tui/src/widgets/help.rs:471) | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) | If focus_input is false and an earlier contest is present, help_context returns that contest/topic before Error; add_recovery_help attaches choices but static title/keys remain the old mode. No dedicated RecoveryChoice context. |
| F6 Focus from Error help | DEAD | [crates/squad-tui/src/help/content/errors.rs:10](crates/squad-tui/src/help/content/errors.rs:10) | [crates/squad-tui/src/recovery.rs:59](crates/squad-tui/src/recovery.rs:59) | Recovery owns input and returns true even for unmatched F6 before focus dispatch (recovery.rs:397). |
| ? Help from room footer | CONDITIONAL | [crates/squad-tui/src/ui.rs:864](crates/squad-tui/src/ui.rs:864) | [crates/squad-tui/src/app.rs:2055](crates/squad-tui/src/app.rs:2055) | If focus_input remains true, read_only_surface plus no text-entry field makes ? help; if search/export still owns input the condition can change. F1 is reliable. |

### Follow-up recovery menu

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/followup_recovery.rs:441](crates/squad-tui/src/followup_recovery.rs:441) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: Enter selects | TRUE | [crates/squad-tui/src/followup_recovery.rs:441](crates/squad-tui/src/followup_recovery.rs:441) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: q/Esc back | TRUE | [crates/squad-tui/src/followup_recovery.rs:441](crates/squad-tui/src/followup_recovery.rs:441) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/followup_recovery.rs:441](crates/squad-tui/src/followup_recovery.rs:441) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: $ / @ normal prompt | TRUE | [crates/squad-tui/src/followup_recovery.rs:441](crates/squad-tui/src/followup_recovery.rs:441) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Ctrl+C quit | CONDITIONAL | [crates/squad-tui/src/followup_recovery.rs:441](crates/squad-tui/src/followup_recovery.rs:441) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Interrupt/unsaved-draft guard still applies. |

### Chain manifest recovery

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Up/Down choose | TRUE | [crates/squad-tui/src/plan_chain.rs:416](crates/squad-tui/src/plan_chain.rs:416) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: Enter selected action | TRUE | [crates/squad-tui/src/plan_chain.rs:416](crates/squad-tui/src/plan_chain.rs:416) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: q/Esc room | TRUE | [crates/squad-tui/src/plan_chain.rs:416](crates/squad-tui/src/plan_chain.rs:416) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| Footer: F1 help | TRUE | [crates/squad-tui/src/plan_chain.rs:416](crates/squad-tui/src/plan_chain.rs:416) | [crates/squad-tui/src/now_what.rs:1885](crates/squad-tui/src/now_what.rs:1885) |  |
| f starts fresh chain preserving bad file | TRUE | [crates/squad-tui/src/plan_chain.rs:393](crates/squad-tui/src/plan_chain.rs:393) | [crates/squad-tui/src/plan_chain.rs:421](crates/squad-tui/src/plan_chain.rs:421) |  |
| o shows file folder path | TRUE | [crates/squad-tui/src/plan_chain.rs:393](crates/squad-tui/src/plan_chain.rs:393) | [crates/squad-tui/src/plan_chain.rs:460](crates/squad-tui/src/plan_chain.rs:460) |  |
| q/Esc returns room without changing file | TRUE | [crates/squad-tui/src/plan_chain.rs:393](crates/squad-tui/src/plan_chain.rs:393) | [crates/squad-tui/src/plan_chain.rs:475](crates/squad-tui/src/plan_chain.rs:475) |  |
| Ctrl+C quit | CONDITIONAL | [crates/squad-tui/src/plan_chain.rs:416](crates/squad-tui/src/plan_chain.rs:416) | [crates/squad-tui/src/app.rs:1944](crates/squad-tui/src/app.rs:1944) | Normal draft/active work guard applies. |
| F1 specific recovery topic | CONDITIONAL | [crates/squad-tui/src/plan_chain.rs:416](crates/squad-tui/src/plan_chain.rs:416) | [crates/squad-tui/src/help/mod.rs:892](crates/squad-tui/src/help/mod.rs:892) | Opens ResultMenu; dynamic notice carries the three chain recovery choices. No chain recovery topic. |

### PRD judge picker

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Up/Down or j/k choose | TRUE | [crates/squad-cli/src/wizard.rs:1808](crates/squad-cli/src/wizard.rs:1808) | [crates/squad-cli/src/wizard.rs:1406](crates/squad-cli/src/wizard.rs:1406) |  |
| Footer: Enter saves selected judge and reviews PRD | TRUE | [crates/squad-cli/src/wizard.rs:1808](crates/squad-cli/src/wizard.rs:1808) | [crates/squad-cli/src/wizard.rs:1406](crates/squad-cli/src/wizard.rs:1406) |  |
| Footer: r rescan | TRUE | [crates/squad-cli/src/wizard.rs:1808](crates/squad-cli/src/wizard.rs:1808) | [crates/squad-cli/src/wizard.rs:1406](crates/squad-cli/src/wizard.rs:1406) |  |
| Footer: Esc/q back with trees kept | TRUE | [crates/squad-cli/src/wizard.rs:1808](crates/squad-cli/src/wizard.rs:1808) | [crates/squad-cli/src/wizard.rs:1406](crates/squad-cli/src/wizard.rs:1406) |  |
| Empty choices: Enter/r rescans | TRUE | [crates/squad-cli/src/wizard.rs:1806](crates/squad-cli/src/wizard.rs:1806) | [crates/squad-cli/src/wizard.rs:1413](crates/squad-cli/src/wizard.rs:1413) |  |
| F1/? help lists selected choice and options | TRUE | [crates/squad-cli/src/wizard.rs:2233](crates/squad-cli/src/wizard.rs:2233) | [crates/squad-cli/src/wizard.rs:1400](crates/squad-cli/src/wizard.rs:1400) |  |
| Static ModelPicker: Space ticks members | DEAD | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | [crates/squad-cli/src/wizard.rs:1410](crates/squad-cli/src/wizard.rs:1410) | Menu::key has no matching Space option and returns Prompt; owner loop ignores it. This screen changes only judge, not member ticks. |
| Static ModelPicker: f selects all working free models | FALSE | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | [crates/squad-cli/src/wizard.rs:1740](crates/squad-cli/src/wizard.rs:1740) | Judge rows use letter keys a,b,c,d,e,f,g,i. When a sixth candidate exists f selects that judge; it never selects all free members. On shorter pages f is ignored. |

### Exhausted member / judge recovery

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Footer: Up/Down or j/k choose | TRUE | [crates/squad-tui/src/widgets/menu.rs:66](crates/squad-tui/src/widgets/menu.rs:66) | [crates/squad-cli/src/wizard.rs:1486](crates/squad-cli/src/wizard.rs:1486) |  |
| Footer: Enter selected action | TRUE | [crates/squad-tui/src/widgets/menu.rs:66](crates/squad-tui/src/widgets/menu.rs:66) | [crates/squad-cli/src/wizard.rs:1486](crates/squad-cli/src/wizard.rs:1486) |  |
| Footer: q/Esc return saved recovery | TRUE | [crates/squad-tui/src/widgets/menu.rs:66](crates/squad-tui/src/widgets/menu.rs:66) | [crates/squad-cli/src/wizard.rs:1486](crates/squad-cli/src/wizard.rs:1486) |  |
| Footer: r rescan | TRUE | [crates/squad-tui/src/widgets/menu.rs:66](crates/squad-tui/src/widgets/menu.rs:66) | [crates/squad-cli/src/wizard.rs:1486](crates/squad-cli/src/wizard.rs:1486) |  |
| F1/? shows current choices | TRUE | [crates/squad-cli/src/wizard.rs:2242](crates/squad-cli/src/wizard.rs:2242) | [crates/squad-cli/src/wizard.rs:1480](crates/squad-cli/src/wizard.rs:1480) |  |
| Static ModelPicker: Space ticks members | DEAD | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | [crates/squad-cli/src/wizard.rs:1486](crates/squad-cli/src/wizard.rs:1486) | No Space option; this two-row menu offers Return and Rescan only. |
| Static ModelPicker: Enter saves | FALSE | [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | [crates/squad-cli/src/wizard.rs:1490](crates/squad-cli/src/wizard.rs:1490) | Initially selected Return gives “MemberRecoveryExhaustedAction::Return ... return Ok(None)”; on Rescan it requests scan. It cannot save a roster here. |
| Use a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. | TRUE | [crates/squad-tui/src/help/setup.rs:53](crates/squad-tui/src/help/setup.rs:53) | [crates/squad-cli/src/wizard.rs:1486](crates/squad-cli/src/wizard.rs:1486) |  |
| Use a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. | TRUE | [crates/squad-tui/src/help/setup.rs:57](crates/squad-tui/src/help/setup.rs:57) | [crates/squad-cli/src/wizard.rs:1486](crates/squad-cli/src/wizard.rs:1486) |  |
| Use a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. | TRUE | [crates/squad-tui/src/help/setup.rs:61](crates/squad-tui/src/help/setup.rs:61) | [crates/squad-cli/src/wizard.rs:1486](crates/squad-cli/src/wizard.rs:1486) |  |
| Check terminal input in a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. | TRUE | [crates/squad-tui/src/help/setup.rs:65](crates/squad-tui/src/help/setup.rs:65) | [crates/squad-cli/src/wizard.rs:1486](crates/squad-cli/src/wizard.rs:1486) |  |
| Check terminal input in a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. | TRUE | [crates/squad-tui/src/help/setup.rs:69](crates/squad-tui/src/help/setup.rs:69) | [crates/squad-cli/src/wizard.rs:1486](crates/squad-cli/src/wizard.rs:1486) |  |
| Check terminal input in a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. | TRUE | [crates/squad-tui/src/help/setup.rs:73](crates/squad-tui/src/help/setup.rs:73) | [crates/squad-cli/src/wizard.rs:1486](crates/squad-cli/src/wizard.rs:1486) |  |

### Setup key failure repair

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup. | TRUE | [crates/squad-tui/src/help/setup.rs:5](crates/squad-tui/src/help/setup.rs:5) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup. | TRUE | [crates/squad-tui/src/help/setup.rs:9](crates/squad-tui/src/help/setup.rs:9) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup. | TRUE | [crates/squad-tui/src/help/setup.rs:13](crates/squad-tui/src/help/setup.rs:13) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup. | TRUE | [crates/squad-tui/src/help/setup.rs:17](crates/squad-tui/src/help/setup.rs:17) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup. | TRUE | [crates/squad-tui/src/help/setup.rs:21](crates/squad-tui/src/help/setup.rs:21) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| Resume an active saved room with squad -r <session-id>, then choose Change the judge from its failed PRD. The existing members and saved trees are kept; Esc or q returns without changing the judge. | TRUE | [crates/squad-tui/src/help/setup.rs:77](crates/squad-tui/src/help/setup.rs:77) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. Nothing is saved until you explicitly choose to save. Continue setup is the safe default when the choices can be displayed. | TRUE | [crates/squad-tui/src/help/setup.rs:81](crates/squad-tui/src/help/setup.rs:81) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. | TRUE | [crates/squad-tui/src/help/setup.rs:89](crates/squad-tui/src/help/setup.rs:89) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. | TRUE | [crates/squad-tui/src/help/setup.rs:93](crates/squad-tui/src/help/setup.rs:93) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. | TRUE | [crates/squad-tui/src/help/setup.rs:97](crates/squad-tui/src/help/setup.rs:97) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. | TRUE | [crates/squad-tui/src/help/setup.rs:101](crates/squad-tui/src/help/setup.rs:101) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. | TRUE | [crates/squad-tui/src/help/setup.rs:105](crates/squad-tui/src/help/setup.rs:105) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. | TRUE | [crates/squad-tui/src/help/setup.rs:109](crates/squad-tui/src/help/setup.rs:109) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. | TRUE | [crates/squad-tui/src/help/setup.rs:113](crates/squad-tui/src/help/setup.rs:113) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. | TRUE | [crates/squad-tui/src/help/setup.rs:117](crates/squad-tui/src/help/setup.rs:117) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. | TRUE | [crates/squad-tui/src/help/setup.rs:121](crates/squad-tui/src/help/setup.rs:121) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. | TRUE | [crates/squad-tui/src/help/setup.rs:125](crates/squad-tui/src/help/setup.rs:125) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. | TRUE | [crates/squad-tui/src/help/setup.rs:129](crates/squad-tui/src/help/setup.rs:129) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. | TRUE | [crates/squad-tui/src/help/setup.rs:133](crates/squad-tui/src/help/setup.rs:133) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. | TRUE | [crates/squad-tui/src/help/setup.rs:137](crates/squad-tui/src/help/setup.rs:137) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. | TRUE | [crates/squad-tui/src/help/setup.rs:141](crates/squad-tui/src/help/setup.rs:141) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. | TRUE | [crates/squad-tui/src/help/setup.rs:145](crates/squad-tui/src/help/setup.rs:145) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. | TRUE | [crates/squad-tui/src/help/setup.rs:149](crates/squad-tui/src/help/setup.rs:149) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. | TRUE | [crates/squad-tui/src/help/setup.rs:153](crates/squad-tui/src/help/setup.rs:153) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. | TRUE | [crates/squad-tui/src/help/setup.rs:157](crates/squad-tui/src/help/setup.rs:157) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Open Quit setup choices with Esc, check connectivity and system TLS with squad doctor --online, then restart setup. This check has not saved a new key; existing settings are kept. | TRUE | [crates/squad-tui/src/help/setup.rs:161](crates/squad-tui/src/help/setup.rs:161) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. | TRUE | [crates/squad-tui/src/help/setup.rs:165](crates/squad-tui/src/help/setup.rs:165) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Open Quit setup choices with Esc, check connectivity and system TLS with squad doctor --online, then restart setup. This check has not saved a new key; existing settings are kept. | TRUE | [crates/squad-tui/src/help/setup.rs:169](crates/squad-tui/src/help/setup.rs:169) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| The catalog contains an invalid member name. Refresh with squad catalog and restart setup using valid catalog entries. Nothing was saved. | TRUE | [crates/squad-tui/src/help/setup.rs:173](crates/squad-tui/src/help/setup.rs:173) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. | TRUE | [crates/squad-tui/src/help/setup.rs:177](crates/squad-tui/src/help/setup.rs:177) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Paste a valid key without spaces, then press Enter. This check has not saved a new key; existing settings are kept. Esc opens Quit setup choices; Continue setup is selected. | TRUE | [crates/squad-tui/src/help/setup.rs:181](crates/squad-tui/src/help/setup.rs:181) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| The provider did not return a usable key check. Press Enter to check again after the provider recovers, or open Quit setup choices with Esc. | TRUE | [crates/squad-tui/src/help/setup.rs:185](crates/squad-tui/src/help/setup.rs:185) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| Open Quit setup choices with Esc and correct OPENROUTER_BASE_URL to an HTTP or HTTPS endpoint without a username or password. Restart setup after correcting the endpoint. | TRUE | [crates/squad-tui/src/help/setup.rs:189](crates/squad-tui/src/help/setup.rs:189) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| Paste a valid key without spaces, then press Enter. This check has not saved a new key; existing settings are kept. Esc opens Quit setup choices; Continue setup is selected. | TRUE | [crates/squad-tui/src/help/setup.rs:193](crates/squad-tui/src/help/setup.rs:193) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| Run squad doctor --online to check catalog access, then restart squad setup. Choose available free models or explicitly approve a paid scan when offered. | TRUE | [crates/squad-tui/src/help/setup.rs:197](crates/squad-tui/src/help/setup.rs:197) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |
| Paste a valid key without spaces, then press Enter. This check has not saved a new key; existing settings are kept. Esc opens Quit setup choices; Continue setup is selected. | TRUE | [crates/squad-tui/src/help/setup.rs:201](crates/squad-tui/src/help/setup.rs:201) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| The provider did not return a usable key check. Press Enter to check again after the provider recovers, or open Quit setup choices with Esc. | TRUE | [crates/squad-tui/src/help/setup.rs:205](crates/squad-tui/src/help/setup.rs:205) | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |  |
| Wait for the provider retry time before pressing Enter again. Esc exits without saving; retrying immediately may hit the same limit. | FALSE | [crates/squad-tui/src/help/setup.rs:209](crates/squad-tui/src/help/setup.rs:209) | [crates/squad-cli/src/wizard.rs:786](crates/squad-cli/src/wizard.rs:786) | Repair says “Esc exits without saving”; actual “confirm_quit_setup(...).await?” starts with Continue selected. Esc opens the dialog and a second Esc keeps editing; q/selected Quit is required to exit. |
| Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. | TRUE | [crates/squad-tui/src/help/setup.rs:213](crates/squad-tui/src/help/setup.rs:213) | [crates/squad-cli/src/args.rs:273](crates/squad-cli/src/args.rs:273) |  |

### Phase-specific help

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| y approves when confirmation required; cancel default | CONDITIONAL | [crates/squad-tui/src/help/states.rs:372](crates/squad-tui/src/help/states.rs:372) | [crates/squad-tui/src/app.rs:2679](crates/squad-tui/src/app.rs:2679) | Repaired roster and whole-chain review select approval by default, unlike shared “cancel default” wording. |
| eligible member names + Enter select | TRUE | [crates/squad-tui/src/help/states.rs:375](crates/squad-tui/src/help/states.rs:375) | [crates/squad-protocol/src/parser/parser.rs:237](crates/squad-protocol/src/parser/parser.rs:237) |  |
| /continue keeps current plan or quoted replacement revises | TRUE | [crates/squad-tui/src/help/states.rs:378](crates/squad-tui/src/help/states.rs:378) | [crates/squad-protocol/src/parser/parser.rs:835](crates/squad-protocol/src/parser/parser.rs:835) |  |
| /answer responds to human step | TRUE | [crates/squad-tui/src/help/states.rs:381](crates/squad-tui/src/help/states.rs:381) | [crates/squad-protocol/src/parser/parser.rs:758](crates/squad-protocol/src/parser/parser.rs:758) |  |
| /save retains completed result | TRUE | [crates/squad-tui/src/help/states.rs:384](crates/squad-tui/src/help/states.rs:384) | [crates/squad-protocol/src/parser/parser.rs:924](crates/squad-protocol/src/parser/parser.rs:924) |  |
| Running phases: /stop ends active work | TRUE | [crates/squad-tui/src/help/states.rs:396](crates/squad-tui/src/help/states.rs:396) | [crates/squad-protocol/src/parser/parser.rs:792](crates/squad-protocol/src/parser/parser.rs:792) | All phase_answer branches with /stop route through the same Stop request; terminal and saving branches omit it. |

### Stopped contest card

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter for Retry in result menu | CONDITIONAL | [crates/squad-tui/src/widgets/contest_status.rs:203](crates/squad-tui/src/widgets/contest_status.rs:203) | [crates/squad-tui/src/now_what.rs:1538](crates/squad-tui/src/now_what.rs:1538) | Recommended action may be Save, Models, key/judge repair, or Leave; Retry need not be selected, enabled, or even offered. Card omits that condition. |
| m changes models in result menu | TRUE | [crates/squad-tui/src/widgets/contest_status.rs:203](crates/squad-tui/src/widgets/contest_status.rs:203) | [crates/squad-tui/src/now_what.rs:2160](crates/squad-tui/src/now_what.rs:2160) |  |
| q back to room in result menu | TRUE | [crates/squad-tui/src/widgets/contest_status.rs:203](crates/squad-tui/src/widgets/contest_status.rs:203) | [crates/squad-tui/src/now_what.rs:2115](crates/squad-tui/src/now_what.rs:2115) |  |

### Failed contest card

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter for Retry in result menu | CONDITIONAL | [crates/squad-tui/src/widgets/contest_status.rs:208](crates/squad-tui/src/widgets/contest_status.rs:208) | [crates/squad-tui/src/now_what.rs:1538](crates/squad-tui/src/now_what.rs:1538) | Recommended action may be Save, Models, key/judge repair, or Leave; Retry need not be selected, enabled, or even offered. Card omits that condition. |
| m changes models in result menu | TRUE | [crates/squad-tui/src/widgets/contest_status.rs:208](crates/squad-tui/src/widgets/contest_status.rs:208) | [crates/squad-tui/src/now_what.rs:2160](crates/squad-tui/src/now_what.rs:2160) |  |
| q back to room in result menu | TRUE | [crates/squad-tui/src/widgets/contest_status.rs:208](crates/squad-tui/src/widgets/contest_status.rs:208) | [crates/squad-tui/src/now_what.rs:2115](crates/squad-tui/src/now_what.rs:2115) |  |

### Cancelled contest card

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter for Retry in result menu | CONDITIONAL | [crates/squad-tui/src/widgets/contest_status.rs:213](crates/squad-tui/src/widgets/contest_status.rs:213) | [crates/squad-tui/src/now_what.rs:1538](crates/squad-tui/src/now_what.rs:1538) | Recommended action may be Save, Models, key/judge repair, or Leave; Retry need not be selected, enabled, or even offered. Card omits that condition. |
| m changes models in result menu | TRUE | [crates/squad-tui/src/widgets/contest_status.rs:213](crates/squad-tui/src/widgets/contest_status.rs:213) | [crates/squad-tui/src/now_what.rs:2160](crates/squad-tui/src/now_what.rs:2160) |  |
| q back to room in result menu | TRUE | [crates/squad-tui/src/widgets/contest_status.rs:213](crates/squad-tui/src/widgets/contest_status.rs:213) | [crates/squad-tui/src/now_what.rs:2115](crates/squad-tui/src/now_what.rs:2115) |  |

### PRD recovery material editor

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Enter reviews edited PRD goal | TRUE | [crates/squad-tui/src/followup_recovery.rs:396](crates/squad-tui/src/followup_recovery.rs:396) | [crates/squad-tui/src/app.rs:559](crates/squad-tui/src/app.rs:559) |  |
| Esc choices | CONDITIONAL | [crates/squad-tui/src/followup_recovery.rs:396](crates/squad-tui/src/followup_recovery.rs:396) | [crates/squad-tui/src/app.rs:1549](crates/squad-tui/src/app.rs:1549) | This is an editable composer, not an explicit modal-back handler; completion/history/notice can be dismissed first. No direct PRD-editor case in escape_action. |
| Ctrl+C exit | CONDITIONAL | [crates/squad-tui/src/followup_recovery.rs:396](crates/squad-tui/src/followup_recovery.rs:396) | [crates/squad-tui/src/app.rs:1996](crates/squad-tui/src/app.rs:1996) | Nonempty edited goal opens discard confirmation. |

### Chain save failure notice

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| s retries saving | CONDITIONAL | [crates/squad-tui/src/plan_chain.rs:532](crates/squad-tui/src/plan_chain.rs:532) | [crates/squad-tui/src/now_what.rs:2171](crates/squad-tui/src/now_what.rs:2171) | Works only if a result menu offering s/Save remains. Several callers just assign notice; in the composer s inserts literal text, and there is no global save-key handler. |

### Stored setup recovery hint

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| “open its page with o” | FALSE | [crates/squad-tui/src/help/mod.rs:130](crates/squad-tui/src/help/mod.rs:130) | [crates/squad-cli/src/wizard.rs:794](crates/squad-cli/src/wizard.rs:794) | The key page handler is “bindings::OPEN_KEY_PAGE if event.modifiers.contains(KeyModifiers::ALT)”. Plain o is appended to the masked key by append_key_text. This generic DeadEnd variant is not selected by an active setup screen; stored text is stale. |

### CLI session-delete confirmation

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Bare Enter keeps the session | TRUE | [crates/squad-cli/src/main.rs:516](crates/squad-cli/src/main.rs:516) | [crates/squad-cli/src/main.rs:519](crates/squad-cli/src/main.rs:519) |  |
| Type delete then Enter confirms deletion | TRUE | [crates/squad-cli/src/main.rs:516](crates/squad-cli/src/main.rs:516) | [crates/squad-cli/src/main.rs:519](crates/squad-cli/src/main.rs:519) |  |
| --with-files also removes session directory files | TRUE | [crates/squad-cli/src/main.rs:516](crates/squad-cli/src/main.rs:516) | [crates/squad-cli/src/main.rs:521](crates/squad-cli/src/main.rs:521) |  |

### CLI paid-plan confirmation

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| Confirm plan? [y/N]: y/yes approves | TRUE | [crates/squad-cli/src/main.rs:1035](crates/squad-cli/src/main.rs:1035) | [crates/squad-cli/src/main.rs:1039](crates/squad-cli/src/main.rs:1039) |  |
| Bare Enter defaults to No | TRUE | [crates/squad-cli/src/main.rs:1035](crates/squad-cli/src/main.rs:1035) | [crates/squad-cli/src/main.rs:1039](crates/squad-cli/src/main.rs:1039) |  |

### Participant recovery picker

| Claim | Verdict | Help text: file and line | Dispatch: file and line | Evidence / qualification |
|---|---|---|---|---|
| r rescans after too few working participants | TRUE | [crates/squad-cli/src/wizard.rs:4441](crates/squad-cli/src/wizard.rs:4441) | [crates/squad-cli/src/wizard.rs:1662](crates/squad-cli/src/wizard.rs:1662) |  |
| Esc returns with brief retained | TRUE | [crates/squad-cli/src/wizard.rs:4441](crates/squad-cli/src/wizard.rs:4441) | [crates/squad-cli/src/wizard.rs:1575](crates/squad-cli/src/wizard.rs:1575) |  |
| Space selects replacement models | TRUE | [crates/squad-cli/src/wizard.rs:4445](crates/squad-cli/src/wizard.rs:4445) | [crates/squad-cli/src/wizard.rs:1665](crates/squad-cli/src/wizard.rs:1665) |  |

## 4. Topic coverage, reachability, and ways back

There are 75 registry topics plus the widget's special `armed-stop` presentation. All 19 protocol modes have a topic and a `kind_context` mapping. All 19 guided material-entry modes map to their own mode topic instead of generic material help. `$why_it_fails` is an alias for Negative Nancy, not a twentieth mode. Guided mode groups are built from the same enabled mode inventory (`guided.rs:37`). The exact origin path for every registry topic is below. “Reference only” means no application screen chooses that topic on F1; it is still accessible through the topic index, `/help <id>`, or the palette.

| Topic | Defined at | Screen / automatic F1 entry | Routing evidence |
|---|---|---|---|
| Error | [crates/squad-tui/src/help/content/errors.rs:3](crates/squad-tui/src/help/content/errors.rs:3) | Composer error/accounting uncertainty | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) |
| Retry | [crates/squad-tui/src/help/content/errors.rs:25](crates/squad-tui/src/help/content/errors.rs:25) | Reference only; /help retry and help index | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) |
| GuidedStart | [crates/squad-tui/src/help/content/guided.rs:7](crates/squad-tui/src/help/content/guided.rs:7) | Start task menu (including compact resumed strip) | [crates/squad-tui/src/help/mod.rs:885](crates/squad-tui/src/help/mod.rs:885) |
| GuidedBuild | [crates/squad-tui/src/help/content/guided.rs:26](crates/squad-tui/src/help/content/guided.rs:26) | Build mode menu | [crates/squad-tui/src/help/mod.rs:885](crates/squad-tui/src/help/mod.rs:885) |
| GuidedBreak | [crates/squad-tui/src/help/content/guided.rs:45](crates/squad-tui/src/help/content/guided.rs:45) | Break mode menu | [crates/squad-tui/src/help/mod.rs:885](crates/squad-tui/src/help/mod.rs:885) |
| GuidedMaterial | [crates/squad-tui/src/help/content/guided.rs:64](crates/squad-tui/src/help/content/guided.rs:64) | No current 19-mode screen opens it; only unknown-mode fallback of mode_input_context | [crates/squad-tui/src/help/mod.rs:919](crates/squad-tui/src/help/mod.rs:919) |
| GuidedParticipants | [crates/squad-tui/src/help/content/guided.rs:81](crates/squad-tui/src/help/content/guided.rs:81) | Participant input step | [crates/squad-tui/src/help/mod.rs:885](crates/squad-tui/src/help/mod.rs:885) |
| GuidedOffer | [crates/squad-tui/src/help/content/guided.rs:98](crates/squad-tui/src/help/content/guided.rs:98) | Guidance/expert offer | [crates/squad-tui/src/help/mod.rs:885](crates/squad-tui/src/help/mod.rs:885) |
| ResultMenu | [crates/squad-tui/src/help/content/guided.rs:117](crates/squad-tui/src/help/content/guided.rs:117) | Ended-result action menu and chain-manifest recovery | [crates/squad-tui/src/help/mod.rs:892](crates/squad-tui/src/help/mod.rs:892) |
| FollowupConfirm | [crates/squad-tui/src/help/content/guided.rs:141](crates/squad-tui/src/help/content/guided.rs:141) | Result follow-up approval when confirmation and menu both present | [crates/squad-tui/src/help/mod.rs:879](crates/squad-tui/src/help/mod.rs:879) |
| Debate | [crates/squad-tui/src/help/content/modes.rs:3](crates/squad-tui/src/help/content/modes.rs:3) | Guided material for $debate; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Grill | [crates/squad-tui/src/help/content/modes.rs:32](crates/squad-tui/src/help/content/modes.rs:32) | Guided material for $grill; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Tournament | [crates/squad-tui/src/help/content/modes.rs:62](crates/squad-tui/src/help/content/modes.rs:62) | Guided material for $tournament; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Census | [crates/squad-tui/src/help/content/modes.rs:92](crates/squad-tui/src/help/content/modes.rs:92) | Guided material for $census; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Crosscheck | [crates/squad-tui/src/help/content/modes.rs:121](crates/squad-tui/src/help/content/modes.rs:121) | Guided material for $crosscheck; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Survey | [crates/squad-tui/src/help/content/modes.rs:151](crates/squad-tui/src/help/content/modes.rs:151) | Guided material for $survey; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Probe | [crates/squad-tui/src/help/content/modes.rs:180](crates/squad-tui/src/help/content/modes.rs:180) | Guided material for $probe; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Forge | [crates/squad-tui/src/help/content/modes.rs:210](crates/squad-tui/src/help/content/modes.rs:210) | Guided material for $forge; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Forecast | [crates/squad-tui/src/help/content/modes.rs:239](crates/squad-tui/src/help/content/modes.rs:239) | Guided material for $forecast; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Decide | [crates/squad-tui/src/help/content/modes.rs:268](crates/squad-tui/src/help/content/modes.rs:268) | Guided material for $decide; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Negotiate | [crates/squad-tui/src/help/content/modes.rs:297](crates/squad-tui/src/help/content/modes.rs:297) | Guided material for $negotiate; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| BlowItUp | [crates/squad-tui/src/help/content/modes.rs:326](crates/squad-tui/src/help/content/modes.rs:326) | Guided material for $blow_it_up; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| NegativeNancy | [crates/squad-tui/src/help/content/modes.rs:355](crates/squad-tui/src/help/content/modes.rs:355) | Guided material for $negative_nancy; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Readback | [crates/squad-tui/src/help/content/modes.rs:390](crates/squad-tui/src/help/content/modes.rs:390) | Guided material for $readback; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Debugging | [crates/squad-tui/src/help/content/modes.rs:420](crates/squad-tui/src/help/content/modes.rs:420) | Guided material for $debug; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Trace | [crates/squad-tui/src/help/content/modes.rs:450](crates/squad-tui/src/help/content/modes.rs:450) | Guided material for $trace; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Rank | [crates/squad-tui/src/help/content/modes.rs:480](crates/squad-tui/src/help/content/modes.rs:480) | Guided material for $rank; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Tune | [crates/squad-tui/src/help/content/modes.rs:509](crates/squad-tui/src/help/content/modes.rs:509) | Guided material for $tune; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| BassAckwardsPrd | [crates/squad-tui/src/help/content/modes.rs:539](crates/squad-tui/src/help/content/modes.rs:539) | Guided material for $bass_ackwards_prd; active contest in unobstructed room; transcript fallback for that contest | [crates/squad-tui/src/help/mod.rs:897](crates/squad-tui/src/help/mod.rs:897) |
| Palette | [crates/squad-tui/src/help/content/palette.rs:6](crates/squad-tui/src/help/content/palette.rs:6) | Command palette | [crates/squad-tui/src/help/mod.rs:835](crates/squad-tui/src/help/mod.rs:835) |
| Participants | [crates/squad-tui/src/help/content/panels.rs:3](crates/squad-tui/src/help/content/panels.rs:3) | F8 model details | [crates/squad-tui/src/app.rs:2477](crates/squad-tui/src/app.rs:2477) |
| Debug | [crates/squad-tui/src/help/content/panels.rs:20](crates/squad-tui/src/help/content/panels.rs:20) | F12 diagnostics | [crates/squad-tui/src/app.rs:2639](crates/squad-tui/src/app.rs:2639) |
| Grid | [crates/squad-tui/src/help/content/panels.rs:32](crates/squad-tui/src/help/content/panels.rs:32) | Transcript fallback with crosscheck grid or selected trace claim, after focused-event/expanded-detail/active-contest checks | [crates/squad-tui/src/app.rs:331](crates/squad-tui/src/app.rs:331) |
| Detail | [crates/squad-tui/src/help/content/panels.rs:44](crates/squad-tui/src/help/content/panels.rs:44) | Expanded evidence in transcript when no higher-priority focused event | [crates/squad-tui/src/app.rs:325](crates/squad-tui/src/app.rs:325) |
| TraceClaim | [crates/squad-tui/src/help/content/panels.rs:56](crates/squad-tui/src/help/content/panels.rs:56) | Transcript fallback with crosscheck grid or selected trace claim, after focused-event/expanded-detail/active-contest checks | [crates/squad-tui/src/app.rs:331](crates/squad-tui/src/app.rs:331) |
| Verdict | [crates/squad-tui/src/help/content/panels.rs:68](crates/squad-tui/src/help/content/panels.rs:68) | Transcript focus on corresponding committed report/event | [crates/squad-tui/src/app.rs:303](crates/squad-tui/src/app.rs:303) |
| Reports | [crates/squad-tui/src/help/content/panels.rs:80](crates/squad-tui/src/help/content/panels.rs:80) | Transcript focus on corresponding committed report/event | [crates/squad-tui/src/app.rs:303](crates/squad-tui/src/app.rs:303) |
| Actions | [crates/squad-tui/src/help/content/panels.rs:94](crates/squad-tui/src/help/content/panels.rs:94) | Focused message action menu | [crates/squad-tui/src/app.rs:2504](crates/squad-tui/src/app.rs:2504) |
| Case | [crates/squad-tui/src/help/content/panels.rs:109](crates/squad-tui/src/help/content/panels.rs:109) | Transcript focus on corresponding committed report/event | [crates/squad-tui/src/app.rs:303](crates/squad-tui/src/app.rs:303) |
| CensusReport | [crates/squad-tui/src/help/content/panels.rs:126](crates/squad-tui/src/help/content/panels.rs:126) | Transcript focus on corresponding committed report/event | [crates/squad-tui/src/app.rs:303](crates/squad-tui/src/app.rs:303) |
| CrosscheckReport | [crates/squad-tui/src/help/content/panels.rs:146](crates/squad-tui/src/help/content/panels.rs:146) | Transcript focus on corresponding committed report/event | [crates/squad-tui/src/app.rs:303](crates/squad-tui/src/app.rs:303) |
| SurveyReport | [crates/squad-tui/src/help/content/panels.rs:166](crates/squad-tui/src/help/content/panels.rs:166) | Transcript focus on corresponding committed report/event | [crates/squad-tui/src/app.rs:303](crates/squad-tui/src/app.rs:303) |
| ProbeReport | [crates/squad-tui/src/help/content/panels.rs:186](crates/squad-tui/src/help/content/panels.rs:186) | Transcript focus on corresponding committed report/event | [crates/squad-tui/src/app.rs:303](crates/squad-tui/src/app.rs:303) |
| Composer | [crates/squad-tui/src/help/content/room.rs:3](crates/squad-tui/src/help/content/room.rs:3) | Room input default | [crates/squad-tui/src/app.rs:2454](crates/squad-tui/src/app.rs:2454) |
| Transcript | [crates/squad-tui/src/help/content/room.rs:19](crates/squad-tui/src/help/content/room.rs:19) | Transcript focus without more-specific evidence/contest | [crates/squad-tui/src/app.rs:2494](crates/squad-tui/src/app.rs:2494) |
| Search | [crates/squad-tui/src/help/content/room.rs:36](crates/squad-tui/src/help/content/room.rs:36) | Transcript search field | [crates/squad-tui/src/app.rs:1472](crates/squad-tui/src/app.rs:1472) |
| Typeahead | [crates/squad-tui/src/help/content/room.rs:52](crates/squad-tui/src/help/content/room.rs:52) | Open composer suggestion list | [crates/squad-tui/src/app.rs:2394](crates/squad-tui/src/app.rs:2394) |
| Confirm | [crates/squad-tui/src/help/content/room.rs:68](crates/squad-tui/src/help/content/room.rs:68) | Pending preflight; also armed Esc stop rendered with ARMED_STOP override | [crates/squad-tui/src/app.rs:288](crates/squad-tui/src/app.rs:288) |
| QuitConfirm | [crates/squad-tui/src/help/content/room.rs:82](crates/squad-tui/src/help/content/room.rs:82) | Room discard draft modal and setup quit choices | [crates/squad-tui/src/app.rs:2028](crates/squad-tui/src/app.rs:2028) |
| ExportPath | [crates/squad-tui/src/help/content/room.rs:113](crates/squad-tui/src/help/content/room.rs:113) | Export destination editor | [crates/squad-tui/src/app.rs:2704](crates/squad-tui/src/app.rs:2704) |
| Pick | [crates/squad-tui/src/help/content/room.rs:131](crates/squad-tui/src/help/content/room.rs:131) | Pending participant selection | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) |
| HumanStep | [crates/squad-tui/src/help/content/room.rs:143](crates/squad-tui/src/help/content/room.rs:143) | Pending committed human review | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) |
| Commands | [crates/squad-tui/src/help/content/room.rs:166](crates/squad-tui/src/help/content/room.rs:166) | Reference only; /help commands and help index | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) |
| Settings | [crates/squad-tui/src/help/content/room.rs:177](crates/squad-tui/src/help/content/room.rs:177) | Read-only /set and other non-scrollable transient text | [crates/squad-tui/src/app.rs:241](crates/squad-tui/src/app.rs:241) |
| Sessions | [crates/squad-tui/src/help/content/room.rs:188](crates/squad-tui/src/help/content/room.rs:188) | Sessions browse, rename and delete (same topic for all states) | [crates/squad-tui/src/app.rs:267](crates/squad-tui/src/app.rs:267) |
| GuidedMenus | [crates/squad-tui/src/help/content/room.rs:199](crates/squad-tui/src/help/content/room.rs:199) | Whole guided-path forecast review opens generic GuidedMenus with a custom notice | [crates/squad-tui/src/guided_chain_review.rs:154](crates/squad-tui/src/guided_chain_review.rs:154) |
| AdmissionWaiting | [crates/squad-tui/src/help/content/room.rs:226](crates/squad-tui/src/help/content/room.rs:226) | Awaiting acknowledgement with composer/confirm/guided fallback | [crates/squad-tui/src/help/mod.rs:859](crates/squad-tui/src/help/mod.rs:859) |
| ResultReader | [crates/squad-tui/src/help/content/room.rs:245](crates/squad-tui/src/help/content/room.rs:245) | Retained result and technical-details reader | [crates/squad-tui/src/help/mod.rs:847](crates/squad-tui/src/help/mod.rs:847) |
| ThemePicker | [crates/squad-tui/src/help/content/room.rs:272](crates/squad-tui/src/help/content/room.rs:272) | Theme preview drawer | [crates/squad-tui/src/help/mod.rs:838](crates/squad-tui/src/help/mod.rs:838) |
| StatusDetails | [crates/squad-tui/src/help/content/room.rs:292](crates/squad-tui/src/help/content/room.rs:292) | Status details / saved material / Full error scrollable drawer | [crates/squad-tui/src/help/mod.rs:850](crates/squad-tui/src/help/mod.rs:850) |
| PatchRunning | [crates/squad-tui/src/help/content/room.rs:312](crates/squad-tui/src/help/content/room.rs:312) | Saved-plan patch ordinary reply in progress | [crates/squad-tui/src/app.rs:2753](crates/squad-tui/src/app.rs:2753) |
| FreeQuota | [crates/squad-tui/src/help/content/room.rs:330](crates/squad-tui/src/help/content/room.rs:330) | Account free-quota full-screen pause | [crates/squad-tui/src/app.rs:242](crates/squad-tui/src/app.rs:242) |
| Startup | [crates/squad-tui/src/help/content/startup.rs:3](crates/squad-tui/src/help/content/startup.rs:3) | Startup failed-model recovery (not running-check screen) | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |
| MissingKey | [crates/squad-tui/src/help/content/startup.rs:16](crates/squad-tui/src/help/content/startup.rs:16) | No live screen opens it; missing key routes through setup/CLI diagnostics | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) |
| TooSmall | [crates/squad-tui/src/help/content/startup.rs:29](crates/squad-tui/src/help/content/startup.rs:29) | Room below 80×24 (topic itself needs at least 60×16 to draw) | [crates/squad-tui/src/app.rs:248](crates/squad-tui/src/app.rs:248) |
| RoomLocked | [crates/squad-tui/src/help/content/startup.rs:42](crates/squad-tui/src/help/content/startup.rs:42) | No live screen opens it; room_locked renderer has no production call site | [crates/squad-tui/src/app.rs:572](crates/squad-tui/src/app.rs:572) |
| WizardKey | [crates/squad-tui/src/help/content/startup.rs:55](crates/squad-tui/src/help/content/startup.rs:55) | Setup masked key entry | [crates/squad-cli/src/wizard.rs:782](crates/squad-cli/src/wizard.rs:782) |
| ModelPicker | [crates/squad-tui/src/help/content/startup.rs:70](crates/squad-tui/src/help/content/startup.rs:70) | Model picker; also reused for judge/exhausted/no-usable decisions | [crates/squad-cli/src/wizard.rs:1654](crates/squad-cli/src/wizard.rs:1654) |
| ModelCheck | [crates/squad-tui/src/help/content/startup.rs:91](crates/squad-tui/src/help/content/startup.rs:91) | Room /ping result table | [crates/squad-tui/src/app.rs:256](crates/squad-tui/src/app.rs:256) |
| ScanConsent | [crates/squad-tui/src/help/content/startup.rs:107](crates/squad-tui/src/help/content/startup.rs:107) | Setup free/paid scan consent | [crates/squad-cli/src/wizard.rs:1059](crates/squad-cli/src/wizard.rs:1059) |
| ModelScan | [crates/squad-tui/src/help/content/startup.rs:124](crates/squad-tui/src/help/content/startup.rs:124) | Setup model scan and room opening model checks | [crates/squad-cli/src/wizard.rs:1185](crates/squad-cli/src/wizard.rs:1185) |
| KeyCheck | [crates/squad-tui/src/help/content/startup.rs:139](crates/squad-tui/src/help/content/startup.rs:139) | Setup asynchronous key validation | [crates/squad-cli/src/wizard.rs:871](crates/squad-cli/src/wizard.rs:871) |
| CatalogWait | [crates/squad-tui/src/help/content/startup.rs:155](crates/squad-tui/src/help/content/startup.rs:155) | Setup catalog/price lookup | [crates/squad-cli/src/wizard.rs:358](crates/squad-cli/src/wizard.rs:358) |
| CreditsLink | [crates/squad-tui/src/help/content/startup.rs:171](crates/squad-tui/src/help/content/startup.rs:171) | Startup recovery credits-link screen | [crates/squad-tui/src/startup.rs:1086](crates/squad-tui/src/startup.rs:1086) |
| ReadinessGate | [crates/squad-tui/src/help/content/startup.rs:190](crates/squad-tui/src/help/content/startup.rs:190) | Pre-start not-ready model decision | [crates/squad-tui/src/readiness_admission.rs:145](crates/squad-tui/src/readiness_admission.rs:145) |

Screens/states with no dedicated topic or no usable F1 route:

- Room-opening catalog discovery: `StartupSession::wait_catalog` ignores F1 and ?, although the startup footer advertises help. It has no help-state field or rendering path. `startup.rs:432–464`.
- Whole-guided-path roster-change acknowledgement: `review.changing` consumes F1 and Esc/q before dispatch; old choice footer stays visible. `guided_chain_review.rs:137`.
- Setup destination choices and path editor reuse **WizardKey** and **ExportPath**. Their dynamic notices explain current actions, but static topics retain unrelated Alt+o, Esc-quit-options, Tab-unused-export-filename, and Enter-write claims. `wizard/setup_destination.rs:309–315`.
- PRD judge selection, exhausted member/judge recovery, and account-quota/no-usable-models setup decision reuse **ModelPicker**. Dynamic options are present; static member-ticking/free-selection/save instructions are wrong or ignored for these menus. `wizard.rs:2230`, `wizard/unavailable.rs:110`.
- Session rename and deletion have no distinct F1 topic. They open **Sessions**, including browse-only instructions; notably q edits a rename rather than closing. `app.rs:267`, `session_picker.rs:117`.
- Chain-manifest failure and follow-up recovery reuse **ResultMenu** with a current-choice notice. There is no dedicated chain-recovery topic. `help/mod.rs:892`, `plan_chain.rs:377`.
- Generic credential-repair/read-only informational text opens **Settings** unless it matches a special status prefix; model ping does have **ModelCheck**. `app.rs:256–277`, `help/mod.rs:850`.
- Recovery choices do not force Error as their context. A retained transcript focus can keep an older mode/report topic; recovery instructions are appended, but the topic title and static keys need not match. `app.rs:303–342`, `widgets/help.rs:471`.
- Below 60×16, F1 can create a HelpState but the widget paints only the too-small fallback. Closing help or resizing is necessary to see the underlying choice again. `widgets/help.rs:883–899`.

Topics no current screen opens directly on F1: **Commands, Retry** (reference/index destinations), **GuidedMaterial** (unknown-mode fallback only), **MissingKey, RoomLocked** (no live screen origin). The latter two are still searchable; the unused `screens::room_locked` function's exit/help sentence does not establish a reachable screen. All other registry topics have the origin listed above. The special **armed-stop** topic is selected by `widgets/help.rs:931–937`, not a separate registry enum.

Ways back: every rendered topic gets the shared help chrome “Esc / q / ? / F1 close” (filtering: “Esc / F1 close”), regardless of whether its prose ends in a back instruction. `HelpState::key` at `widgets/help.rs:763` returns close before any topic action. Backspace navigates prior help pages; it is a no-op if there is no prior page. Enter on a topic example only inserts a draft and closes help when a prompt is available; setup/modal origins disable examples. Thus a topic with no final prose back sentence is not a navigation dead end at drawable sizes. Generic topic reuse and undersized rendering are the exceptions above.

## 5. Terminology and screen-label consistency

| Same concept / confusing term | Help evidence | Screen/code evidence | Assessment |
|---|---|---|---|
| Daily **budget**, **cap**, **daily max**, **daily spending limit** | `help/content/panels.rs:6,15`, `help/content/room.rs:71`, `help/content/startup.rs:110`, `help/recovery.rs:170` | `widgets/budget.rs:77` shows spent / max, pending and remaining; `ui.rs:275` shows status | These refer to the same per-session daily accounting limit. Help switches names. |
| **Your limit** in confirmation vs daily limit | `help/content/room.rs:71`, `help/content/guided.rs:144` | `widgets/preflight.rs:80` uses the confirmation threshold; `app.rs:864` compares estimated_usd to confirmation_limit_usd; daily admission separately checks remaining funds | Two different limits. Static “your limit” obscures the distinction; dynamic “Approval needs Y: above your $… limit” describes confirmation threshold, not daily funds. |
| **Allowance** | `app.rs:896` “bounded repair allowance”; `help/costs.rs:44` retries in upper bound | Quote title includes alternate authors and bounded repairs | A repair-attempt cost allowance, not another name for daily available money. No whole-account allowance is shown. |
| **Session**, **room** | `help/content/room.rs:191` “switch rooms … currently open session”; `help/content/panels.rs:6` daily budget per session | Session picker title “Sessions”; `app.rs:1349` “Session”; transcript says “room” | Same user conversation is called both. “Room main” remains in the unused lock renderer (`screens.rs:28`). |
| **Member**, **participant**, **model**, **entrant** | `help/content/startup.rs:73` chooses members/models; `help/content/guided.rs:84` model numbers; `help/content/modes.rs:75,87` entrants/voters | F8 title “Model details”; guided step chooses participants; Tournament uses entrants | Entrant/voter is a tournament role, not a different configured entity. General help changes between members, participants and models, although nicknames are seats and model IDs are underlying provider identities. |
| **Settings** topic for saved/status/instruction text | `help/content/room.rs:179–180` “Settings (/set)” | `app.rs:276` routes arbitrary non-scrollable transient content to Settings | Some F1 instructions tell users to `/set` when the visible screen is key repair or another informational panel, not room settings. |
| **Cost** topic title vs **Model details** screen | `help/content/panels.rs:5` | `ui.rs:953` | F8 opens a topic titled Cost; the panel itself says Model details. It contains budget definitions as well as identity/usage help. |
| **Grid**, **ledger**, **report**, **cells** | `help/content/panels.rs:35,149`; `help/content/modes.rs:124,144` | F5 flips grid collapsed_cells while running and report_collapsed once complete (`app.rs:2555`) | Different views of Crosscheck evidence. The help does state the completion-dependent distinction; no separate screen named “ledger” is required to operate F5. |
| **Diagnostics** vs **Debugging** | `help/content/panels.rs:21–23`; `help/content/modes.rs:421–423` | F12 diagnostic panel versus `$debug` contest | Distinct functions; IDs `debug-panel` and `debug` distinguish them. No absent `$debugging` command was advertised. |
| **PRD**, **Write requirements backward**, **Write PRD** | `help/content/guided.rs:10`; `help/content/modes.rs:541` | Guided/result menu labels and `$bass_ackwards_prd` command | Multiple visible names for this mode; the start topic defines PRD. The CLI command keeps its internal long spelling. |
| **Back** / **room** / **result** | `help/content/room.rs:259` says Esc back to options; reader summary at 248 says details return to result first | `ui.rs:1323` displays state-specific “result” / “menu”; `now_what.rs:1831` implements it | Local key line is incomplete for technical-details state; dynamic footer is accurate. Guided result leave may open Start; expert leave returns to prompt. |

Words in help that do not name the current screen/action include the reused setup destination “export”, judge-picker “tick members”, and generic transient “Settings” above. These are functional mismatches, not stylistic findings. “Proven” and “ready” are explicitly separate evidence classes in model help and the picker, so they were not treated as synonyms.

## 6. Stale instructions and CLI cross-check

- Removed/changed behavior still described: plain **o** opening the key page in `help/mod.rs:130` (actual Alt+o); Enter-based confirmation prose conflicting with manual/repaired preflights; startup recovery Esc-quit; setup scan quit wording; checking-key entry footer; selected-content `/save` wording despite latest-contest priority; and unrelated inherited setup topics. Their verdicts and dispatch lines are in the tables.
- Stale setup key-saving promise: `help/content/startup.rs:65` says no key is saved until roster confirmation. The no-usable-models decision can explicitly save only the validated key and exit (`wizard/unavailable.rs:48`, `wizard.rs:1330`, `wizard/credential.rs:4`). Key-entry status at `wizard.rs:799` already describes this exception.
- No user-facing “soon” or “new feature” promise, or old product-version requirement, was found in the help tree. “Version” in human-step help is a committed state version (`widgets/help.rs:591`); compatible versions in `help/recovery.rs:81` concern protocol mismatch. “New” otherwise refers to new paths, requests, messages, or chains. None implies an unreleased feature.
- CLI references were checked against `crates/squad-cli/src/args.rs` source, without executing CLI help: `setup` (273), `doctor` and `--online` (320–326), `catalog` (293), `models` (304), `sessions` and nested rename/delete (309, 1058), `theme list/new` (966), `mcp` (278), `--env-file` (54), `--no-ping` (40), `--ping` (48), `-r/--resume` (51), `--expert/--guided` (29–32). These commands/options remain defined. MCP repair flags in `help/mcp.rs` also remain in the Mcp argument structure; they are not TUI slash commands.
- All 14 protocol slash names have parser cases (`parser/parser.rs:713–941`), and the two local names `/sessions` and `/theme` are handled before protocol parsing (`app.rs:593–601`). `/help [topic]` is likewise intercepted locally (`app.rs:572`), explaining why the protocol syntax alone has no topic argument. No removed slash name was found. `/accept`, `/continue`, `/answer`, `/judge` and `/regen` remain state-dependent operations; existence in syntax help does not promise admission in an unrelated phase.
- All 19 `$mode` names remain in `Verb` and export scopes. `$why_it_fails` normalizes to `$negative_nancy` (`parser/types.rs:653`); the Nancy rounds/author options remain in `parser/parser.rs:1134`. No invented twentieth mode or removed CLI command was found.

## Collected help and hint inventory

The following inventory preserves help strings and rendered hint templates from source with exact line anchors. It is deliberately separate from adjudicated claims: explanatory prose and duplicate format templates are not extra “checked claims.” The tables above count instructions, not string literals. Test modules and snapshots are excluded; no tests were run. Full state-dependent values (roster names, costs, provider errors, paths) are supplied at runtime; their fixed templates and option dispatch are retained here.

### crates/squad-tui/src/help/bindings.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/bindings.rs:76](crates/squad-tui/src/help/bindings.rs:76) | Switch to the mode prompt |
| [crates/squad-tui/src/help/bindings.rs:84](crates/squad-tui/src/help/bindings.rs:84) | Switch to the member prompt |
| [crates/squad-tui/src/help/bindings.rs:88](crates/squad-tui/src/help/bindings.rs:88) | Alt+o |
| [crates/squad-tui/src/help/bindings.rs:92](crates/squad-tui/src/help/bindings.rs:92) | Open key page |
| [crates/squad-tui/src/help/bindings.rs:100](crates/squad-tui/src/help/bindings.rs:100) | Toggle expert model details |
| [crates/squad-tui/src/help/bindings.rs:108](crates/squad-tui/src/help/bindings.rs:108) | Select working free models |
| [crates/squad-tui/src/help/bindings.rs:116](crates/squad-tui/src/help/bindings.rs:116) | Use ready models |
| [crates/squad-tui/src/help/bindings.rs:124](crates/squad-tui/src/help/bindings.rs:124) | Include shaky models |
| [crates/squad-tui/src/help/bindings.rs:132](crates/squad-tui/src/help/bindings.rs:132) | Next model |
| [crates/squad-tui/src/help/bindings.rs:140](crates/squad-tui/src/help/bindings.rs:140) | Previous model |
| [crates/squad-tui/src/help/bindings.rs:148](crates/squad-tui/src/help/bindings.rs:148) | Back |
| [crates/squad-tui/src/help/bindings.rs:151](crates/squad-tui/src/help/bindings.rs:151) | Ctrl+G |
| [crates/squad-tui/src/help/bindings.rs:155](crates/squad-tui/src/help/bindings.rs:155) | Toggle expert / guided menus |
| [crates/squad-tui/src/help/bindings.rs:158](crates/squad-tui/src/help/bindings.rs:158) | Ctrl+P |
| [crates/squad-tui/src/help/bindings.rs:162](crates/squad-tui/src/help/bindings.rs:162) | commands |
| [crates/squad-tui/src/help/bindings.rs:165](crates/squad-tui/src/help/bindings.rs:165) | Ctrl+L |
| [crates/squad-tui/src/help/bindings.rs:169](crates/squad-tui/src/help/bindings.rs:169) | Clear and repaint the screen |
| [crates/squad-tui/src/help/bindings.rs:172](crates/squad-tui/src/help/bindings.rs:172) | Ctrl+Z |
| [crates/squad-tui/src/help/bindings.rs:176](crates/squad-tui/src/help/bindings.rs:176) | Suspend unavailable: notice explains Ctrl+C to quit |
| [crates/squad-tui/src/help/bindings.rs:178](crates/squad-tui/src/help/bindings.rs:178) | Help |
| [crates/squad-tui/src/help/bindings.rs:179](crates/squad-tui/src/help/bindings.rs:179) | Help |
| [crates/squad-tui/src/help/bindings.rs:181](crates/squad-tui/src/help/bindings.rs:181) | Esc |
| [crates/squad-tui/src/help/bindings.rs:185](crates/squad-tui/src/help/bindings.rs:185) | Back one step; press twice to stop a contest |
| [crates/squad-tui/src/help/bindings.rs:187](crates/squad-tui/src/help/bindings.rs:187) | Focus |
| [crates/squad-tui/src/help/bindings.rs:193](crates/squad-tui/src/help/bindings.rs:193) | Models: identity and usage |
| [crates/squad-tui/src/help/bindings.rs:195](crates/squad-tui/src/help/bindings.rs:195) | Details |
| [crates/squad-tui/src/help/bindings.rs:196](crates/squad-tui/src/help/bindings.rs:196) | Grid |
| [crates/squad-tui/src/help/bindings.rs:197](crates/squad-tui/src/help/bindings.rs:197) | Trace claim |
| [crates/squad-tui/src/help/bindings.rs:198](crates/squad-tui/src/help/bindings.rs:198) | F12 |
| [crates/squad-tui/src/help/bindings.rs:198](crates/squad-tui/src/help/bindings.rs:198) | Diagnostics |
| [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | PgUp |
| [crates/squad-tui/src/help/bindings.rs:199](crates/squad-tui/src/help/bindings.rs:199) | Page up |
| [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | PgDn |
| [crates/squad-tui/src/help/bindings.rs:200](crates/squad-tui/src/help/bindings.rs:200) | Page down |
| [crates/squad-tui/src/help/bindings.rs:201](crates/squad-tui/src/help/bindings.rs:201) | End |
| [crates/squad-tui/src/help/bindings.rs:201](crates/squad-tui/src/help/bindings.rs:201) | Return live |
| [crates/squad-tui/src/help/bindings.rs:202](crates/squad-tui/src/help/bindings.rs:202) | Ctrl+F |
| [crates/squad-tui/src/help/bindings.rs:202](crates/squad-tui/src/help/bindings.rs:202) | Search |
| [crates/squad-tui/src/help/bindings.rs:203](crates/squad-tui/src/help/bindings.rs:203) | Ctrl+Y |
| [crates/squad-tui/src/help/bindings.rs:203](crates/squad-tui/src/help/bindings.rs:203) | Copy |
| [crates/squad-tui/src/help/bindings.rs:205](crates/squad-tui/src/help/bindings.rs:205) | Ctrl+C |
| [crates/squad-tui/src/help/bindings.rs:209](crates/squad-tui/src/help/bindings.rs:209) | Cancel running work; otherwise quit |
| [crates/squad-tui/src/help/bindings.rs:211](crates/squad-tui/src/help/bindings.rs:211) | Previous |
| [crates/squad-tui/src/help/bindings.rs:212](crates/squad-tui/src/help/bindings.rs:212) | Down |
| [crates/squad-tui/src/help/bindings.rs:212](crates/squad-tui/src/help/bindings.rs:212) | Next |
| [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | Enter |
| [crates/squad-tui/src/help/bindings.rs:213](crates/squad-tui/src/help/bindings.rs:213) | Open / submit |
| [crates/squad-tui/src/help/bindings.rs:214](crates/squad-tui/src/help/bindings.rs:214) | Filter topics |
| [crates/squad-tui/src/help/bindings.rs:216](crates/squad-tui/src/help/bindings.rs:216) | Ctrl+U |
| [crates/squad-tui/src/help/bindings.rs:220](crates/squad-tui/src/help/bindings.rs:220) | Clear to line start |
| [crates/squad-tui/src/help/bindings.rs:222](crates/squad-tui/src/help/bindings.rs:222) | Tab |
| [crates/squad-tui/src/help/bindings.rs:222](crates/squad-tui/src/help/bindings.rs:222) | Complete |
| [crates/squad-tui/src/help/bindings.rs:223](crates/squad-tui/src/help/bindings.rs:223) | Space |
| [crates/squad-tui/src/help/bindings.rs:223](crates/squad-tui/src/help/bindings.rs:223) | Select reply |
| [crates/squad-tui/src/help/bindings.rs:224](crates/squad-tui/src/help/bindings.rs:224) | Retry reply |
| [crates/squad-tui/src/help/bindings.rs:230](crates/squad-tui/src/help/bindings.rs:230) | Regenerate reply |
| [crates/squad-tui/src/help/bindings.rs:232](crates/squad-tui/src/help/bindings.rs:232) | Stop reply |
| [crates/squad-tui/src/help/bindings.rs:233](crates/squad-tui/src/help/bindings.rs:233) | Confirm plan |
| [crates/squad-tui/src/help/bindings.rs:234](crates/squad-tui/src/help/bindings.rs:234) | Cancel plan |
| [crates/squad-tui/src/help/bindings.rs:236](crates/squad-tui/src/help/bindings.rs:236) | Alt+Up |
| [crates/squad-tui/src/help/bindings.rs:240](crates/squad-tui/src/help/bindings.rs:240) | Recall previous submitted input |
| [crates/squad-tui/src/help/bindings.rs:243](crates/squad-tui/src/help/bindings.rs:243) | Alt+Down |
| [crates/squad-tui/src/help/bindings.rs:247](crates/squad-tui/src/help/bindings.rs:247) | Recall next submitted input |
| [crates/squad-tui/src/help/bindings.rs:250](crates/squad-tui/src/help/bindings.rs:250) | Shift+Enter |
| [crates/squad-tui/src/help/bindings.rs:254](crates/squad-tui/src/help/bindings.rs:254) | Previous search match; newline in the composer (Kitty) |
| [crates/squad-tui/src/help/bindings.rs:257](crates/squad-tui/src/help/bindings.rs:257) | Ctrl+W |
| [crates/squad-tui/src/help/bindings.rs:261](crates/squad-tui/src/help/bindings.rs:261) | Delete previous word |
| [crates/squad-tui/src/help/bindings.rs:264](crates/squad-tui/src/help/bindings.rs:264) | Ctrl+K |
| [crates/squad-tui/src/help/bindings.rs:268](crates/squad-tui/src/help/bindings.rs:268) | Delete to end of line |
| [crates/squad-tui/src/help/bindings.rs:271](crates/squad-tui/src/help/bindings.rs:271) | Ctrl+E |
| [crates/squad-tui/src/help/bindings.rs:275](crates/squad-tui/src/help/bindings.rs:275) | Go to end of line |
| [crates/squad-tui/src/help/bindings.rs:279](crates/squad-tui/src/help/bindings.rs:279) | Ctrl+J |
| [crates/squad-tui/src/help/bindings.rs:283](crates/squad-tui/src/help/bindings.rs:283) | newline |
| [crates/squad-tui/src/help/bindings.rs:287](crates/squad-tui/src/help/bindings.rs:287) | Alt+Enter |
| [crates/squad-tui/src/help/bindings.rs:291](crates/squad-tui/src/help/bindings.rs:291) | newline |
| [crates/squad-tui/src/help/bindings.rs:295](crates/squad-tui/src/help/bindings.rs:295) | Up / Down |
| [crates/squad-tui/src/help/bindings.rs:299](crates/squad-tui/src/help/bindings.rs:299) | Recall previous / next submitted input on the first / last line |
| [crates/squad-tui/src/help/bindings.rs:303](crates/squad-tui/src/help/bindings.rs:303) | Esc |
| [crates/squad-tui/src/help/bindings.rs:307](crates/squad-tui/src/help/bindings.rs:307) | Put your draft back after recalling history |
| [crates/squad-tui/src/help/bindings.rs:311](crates/squad-tui/src/help/bindings.rs:311) | Ctrl+A |
| [crates/squad-tui/src/help/bindings.rs:315](crates/squad-tui/src/help/bindings.rs:315) | Select all input |
| [crates/squad-tui/src/help/bindings.rs:319](crates/squad-tui/src/help/bindings.rs:319) | Shift+Left |
| [crates/squad-tui/src/help/bindings.rs:323](crates/squad-tui/src/help/bindings.rs:323) | Extend selection left |
| [crates/squad-tui/src/help/bindings.rs:327](crates/squad-tui/src/help/bindings.rs:327) | Shift+Right |
| [crates/squad-tui/src/help/bindings.rs:331](crates/squad-tui/src/help/bindings.rs:331) | Extend selection right |
| [crates/squad-tui/src/help/bindings.rs:335](crates/squad-tui/src/help/bindings.rs:335) | Shift+Up |
| [crates/squad-tui/src/help/bindings.rs:339](crates/squad-tui/src/help/bindings.rs:339) | Extend selection up |
| [crates/squad-tui/src/help/bindings.rs:343](crates/squad-tui/src/help/bindings.rs:343) | Shift+Down |
| [crates/squad-tui/src/help/bindings.rs:347](crates/squad-tui/src/help/bindings.rs:347) | Extend selection down |
| [crates/squad-tui/src/help/bindings.rs:351](crates/squad-tui/src/help/bindings.rs:351) | Shift+Home |
| [crates/squad-tui/src/help/bindings.rs:355](crates/squad-tui/src/help/bindings.rs:355) | Select to line start |
| [crates/squad-tui/src/help/bindings.rs:359](crates/squad-tui/src/help/bindings.rs:359) | Shift+End |
| [crates/squad-tui/src/help/bindings.rs:363](crates/squad-tui/src/help/bindings.rs:363) | Select to line end |
| [crates/squad-tui/src/help/bindings.rs:367](crates/squad-tui/src/help/bindings.rs:367) | Shift+Tab |
| [crates/squad-tui/src/help/bindings.rs:371](crates/squad-tui/src/help/bindings.rs:371) | Previous suggestion |
| [crates/squad-tui/src/help/bindings.rs:375](crates/squad-tui/src/help/bindings.rs:375) | Mouse wheel |
| [crates/squad-tui/src/help/bindings.rs:379](crates/squad-tui/src/help/bindings.rs:379) | Scroll transcript or roster under pointer |
| [crates/squad-tui/src/help/bindings.rs:383](crates/squad-tui/src/help/bindings.rs:383) | Left click |
| [crates/squad-tui/src/help/bindings.rs:387](crates/squad-tui/src/help/bindings.rs:387) | Focus composer or transcript; select clicked reply (SQUAD_MOUSE=off disables capture for native selection) |
| [crates/squad-tui/src/help/bindings.rs:391](crates/squad-tui/src/help/bindings.rs:391) | Ctrl+R |
| [crates/squad-tui/src/help/bindings.rs:395](crates/squad-tui/src/help/bindings.rs:395) | Insert last recipients and focus composer |
| [crates/squad-tui/src/help/bindings.rs:403](crates/squad-tui/src/help/bindings.rs:403) | Global keys in help |
| [crates/squad-tui/src/help/bindings.rs:411](crates/squad-tui/src/help/bindings.rs:411) | Close panel |
| [crates/squad-tui/src/help/bindings.rs:419](crates/squad-tui/src/help/bindings.rs:419) | Close panel |
| [crates/squad-tui/src/help/bindings.rs:427](crates/squad-tui/src/help/bindings.rs:427) | Close panel |
| [crates/squad-tui/src/help/bindings.rs:435](crates/squad-tui/src/help/bindings.rs:435) | Close panel |
| [crates/squad-tui/src/help/bindings.rs:443](crates/squad-tui/src/help/bindings.rs:443) | Cancel plan |
| [crates/squad-tui/src/help/bindings.rs:451](crates/squad-tui/src/help/bindings.rs:451) | Quit from transcript |
| [crates/squad-tui/src/help/bindings.rs:455](crates/squad-tui/src/help/bindings.rs:455) | Tab |
| [crates/squad-tui/src/help/bindings.rs:459](crates/squad-tui/src/help/bindings.rs:459) | Toggle the topic index in help |
| [crates/squad-tui/src/help/bindings.rs:463](crates/squad-tui/src/help/bindings.rs:463) | Left |
| [crates/squad-tui/src/help/bindings.rs:467](crates/squad-tui/src/help/bindings.rs:467) | Move cursor left |
| [crates/squad-tui/src/help/bindings.rs:471](crates/squad-tui/src/help/bindings.rs:471) | Right |
| [crates/squad-tui/src/help/bindings.rs:475](crates/squad-tui/src/help/bindings.rs:475) | Move cursor right |
| [crates/squad-tui/src/help/bindings.rs:479](crates/squad-tui/src/help/bindings.rs:479) | Home |
| [crates/squad-tui/src/help/bindings.rs:483](crates/squad-tui/src/help/bindings.rs:483) | Go to line start |
| [crates/squad-tui/src/help/bindings.rs:487](crates/squad-tui/src/help/bindings.rs:487) | Backspace |
| [crates/squad-tui/src/help/bindings.rs:491](crates/squad-tui/src/help/bindings.rs:491) | Delete previous character; edit the filter inside help |
| [crates/squad-tui/src/help/bindings.rs:495](crates/squad-tui/src/help/bindings.rs:495) | Delete |
| [crates/squad-tui/src/help/bindings.rs:499](crates/squad-tui/src/help/bindings.rs:499) | Delete next character |
| [crates/squad-tui/src/help/bindings.rs:507](crates/squad-tui/src/help/bindings.rs:507) | Scan free models |
| [crates/squad-tui/src/help/bindings.rs:515](crates/squad-tui/src/help/bindings.rs:515) | Approve paid model checks |
| [crates/squad-tui/src/help/bindings.rs:523](crates/squad-tui/src/help/bindings.rs:523) | Write or revise the PRD in a result menu |
| [crates/squad-tui/src/help/bindings.rs:531](crates/squad-tui/src/help/bindings.rs:531) | Toggle technical run details / return to result |
| [crates/squad-tui/src/help/bindings.rs:535](crates/squad-tui/src/help/bindings.rs:535) | Home |
| [crates/squad-tui/src/help/bindings.rs:539](crates/squad-tui/src/help/bindings.rs:539) | Start of document |
| [crates/squad-tui/src/help/bindings.rs:547](crates/squad-tui/src/help/bindings.rs:547) | Start of document |
| [crates/squad-tui/src/help/bindings.rs:551](crates/squad-tui/src/help/bindings.rs:551) | End |
| [crates/squad-tui/src/help/bindings.rs:555](crates/squad-tui/src/help/bindings.rs:555) | End of document |
| [crates/squad-tui/src/help/bindings.rs:563](crates/squad-tui/src/help/bindings.rs:563) | End of document |
| [crates/squad-tui/src/help/bindings.rs:571](crates/squad-tui/src/help/bindings.rs:571) | Review paid switching; request a quote |
| [crates/squad-tui/src/help/bindings.rs:579](crates/squad-tui/src/help/bindings.rs:579) | Approve the exact displayed paid quote when available |
| [crates/squad-tui/src/help/bindings.rs:587](crates/squad-tui/src/help/bindings.rs:587) | Quit when idle; cancel active work first |
| [crates/squad-tui/src/help/bindings.rs:595](crates/squad-tui/src/help/bindings.rs:595) | Admission pending · {} Confirm · {} Cancel |
| [crates/squad-tui/src/help/bindings.rs:601](crates/squad-tui/src/help/bindings.rs:601) | {} help · {} quit |
| [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | Help |
| [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | Ctrl+C |
| [crates/squad-tui/src/help/bindings.rs:603](crates/squad-tui/src/help/bindings.rs:603) | Exit |
| [crates/squad-tui/src/help/bindings.rs:619](crates/squad-tui/src/help/bindings.rs:619) | {key} {description} |
| [crates/squad-tui/src/help/bindings.rs:621](crates/squad-tui/src/help/bindings.rs:621) | help binding |
| [crates/squad-tui/src/help/bindings.rs:622](crates/squad-tui/src/help/bindings.rs:622) | {} help |
| [crates/squad-tui/src/help/bindings.rs:623](crates/squad-tui/src/help/bindings.rs:623) |  ·  |
| [crates/squad-tui/src/help/bindings.rs:634](crates/squad-tui/src/help/bindings.rs:634) | missing binding |
| [crates/squad-tui/src/help/bindings.rs:645](crates/squad-tui/src/help/bindings.rs:645) | missing binding |
| [crates/squad-tui/src/help/bindings.rs:665](crates/squad-tui/src/help/bindings.rs:665) | missing named key |
| [crates/squad-tui/src/help/bindings.rs:675](crates/squad-tui/src/help/bindings.rs:675) | Alt+o |
| [crates/squad-tui/src/help/bindings.rs:684](crates/squad-tui/src/help/bindings.rs:684) | Backspace |
| [crates/squad-tui/src/help/bindings.rs:704](crates/squad-tui/src/help/bindings.rs:704) | INPUT |
| [crates/squad-tui/src/help/bindings.rs:706](crates/squad-tui/src/help/bindings.rs:706) | TRANSCRIPT |
| [crates/squad-tui/src/help/bindings.rs:714](crates/squad-tui/src/help/bindings.rs:714) | {key} {} |
| [crates/squad-tui/src/help/bindings.rs:716](crates/squad-tui/src/help/bindings.rs:716) | help |
| [crates/squad-tui/src/help/bindings.rs:717](crates/squad-tui/src/help/bindings.rs:717) | quit |
| [crates/squad-tui/src/help/bindings.rs:718](crates/squad-tui/src/help/bindings.rs:718) | focus |
| [crates/squad-tui/src/help/bindings.rs:719](crates/squad-tui/src/help/bindings.rs:719) | search |
| [crates/squad-tui/src/help/bindings.rs:724](crates/squad-tui/src/help/bindings.rs:724) |  ·  |
| [crates/squad-tui/src/help/bindings.rs:739](crates/squad-tui/src/help/bindings.rs:739) | {} newline · {} send |
| [crates/squad-tui/src/help/bindings.rs:740](crates/squad-tui/src/help/bindings.rs:740) | Ctrl+J |
| [crates/squad-tui/src/help/bindings.rs:775](crates/squad-tui/src/help/bindings.rs:775) | control |
| [crates/squad-tui/src/help/bindings.rs:775](crates/squad-tui/src/help/bindings.rs:775) | ctrl |
| [crates/squad-tui/src/help/bindings.rs:776](crates/squad-tui/src/help/bindings.rs:776) | meta |
| [crates/squad-tui/src/help/bindings.rs:776](crates/squad-tui/src/help/bindings.rs:776) | alt |
| [crates/squad-tui/src/help/bindings.rs:777](crates/squad-tui/src/help/bindings.rs:777) | shift |
| [crates/squad-tui/src/help/bindings.rs:791](crates/squad-tui/src/help/bindings.rs:791) | Esc / q / {toggle} close |
| [crates/squad-tui/src/help/bindings.rs:799](crates/squad-tui/src/help/bindings.rs:799) | {}/{} |
| [crates/squad-tui/src/help/bindings.rs:802](crates/squad-tui/src/help/bindings.rs:802) | {} / {}: normal prompt · {} commands · {help} help · {}: expert/guided |

### crates/squad-tui/src/help/content/errors.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/content/errors.rs:4](crates/squad-tui/src/help/content/errors.rs:4) | error |
| [crates/squad-tui/src/help/content/errors.rs:5](crates/squad-tui/src/help/content/errors.rs:5) | Errors and recovery |
| [crates/squad-tui/src/help/content/errors.rs:6](crates/squad-tui/src/help/content/errors.rs:6) | Read the diagnostic before retrying. Only failed ordinary replies that have not been retried offer t; cancelled replies: send again (Up recalls it); contest work: wait while it runs, or rerun after it ends; /help lists recovery topics. |
| [crates/squad-tui/src/help/content/errors.rs:12](crates/squad-tui/src/help/content/errors.rs:12) | /help |
| [crates/squad-tui/src/help/content/errors.rs:12](crates/squad-tui/src/help/content/errors.rs:12) | Open contextual help |
| [crates/squad-tui/src/help/content/errors.rs:14](crates/squad-tui/src/help/content/errors.rs:14) | 401/403: key wrong or revoked; run squad doctor. Check OPENROUTER_API_KEY in the selected --env-file (default .env) or environment. |
| [crates/squad-tui/src/help/content/errors.rs:15](crates/squad-tui/src/help/content/errors.rs:15) | 429: rate limited; wait for any provider retry-after detail before retrying. |
| [crates/squad-tui/src/help/content/errors.rs:16](crates/squad-tui/src/help/content/errors.rs:16) | 5xx or network: temporary provider problem; retry or ask another member. |
| [crates/squad-tui/src/help/content/errors.rs:17](crates/squad-tui/src/help/content/errors.rs:17) | Daily max: raise SQUAD_DAILY_MAX_USD and restart, or wait for tomorrow's reset. |
| [crates/squad-tui/src/help/content/errors.rs:18](crates/squad-tui/src/help/content/errors.rs:18) | Malformed contest output: wait while remaining work runs; rerun the contest command after it ends. |
| [crates/squad-tui/src/help/content/errors.rs:19](crates/squad-tui/src/help/content/errors.rs:19) | Pending is a held cost reserve. Unknown counts calls whose final cost has not arrived; accounting settles later. Esc dismisses the accounting notice after current errors and other overlays. |
| [crates/squad-tui/src/help/content/errors.rs:26](crates/squad-tui/src/help/content/errors.rs:26) | retry |
| [crates/squad-tui/src/help/content/errors.rs:27](crates/squad-tui/src/help/content/errors.rs:27) | Retry a failed reply |
| [crates/squad-tui/src/help/content/errors.rs:28](crates/squad-tui/src/help/content/errors.rs:28) | Press F6, then Up/Down to the failed ordinary reply, then t to retry it once. A cancelled reply must be sent again; a failed contest must be rerun from its mode example. |
| [crates/squad-tui/src/help/content/errors.rs:35](crates/squad-tui/src/help/content/errors.rs:35) | /help error |
| [crates/squad-tui/src/help/content/errors.rs:35](crates/squad-tui/src/help/content/errors.rs:35) | Find the cause and fix before retrying |
| [crates/squad-tui/src/help/content/errors.rs:37](crates/squad-tui/src/help/content/errors.rs:37) | Only a failed, ordinary, non-superseded reply is retryable. A retry that already replaced the reply cannot be repeated on that original. |

### crates/squad-tui/src/help/content/guided.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/content/guided.rs:8](crates/squad-tui/src/help/content/guided.rs:8) | guided-start |
| [crates/squad-tui/src/help/content/guided.rs:9](crates/squad-tui/src/help/content/guided.rs:9) | Choose a task |
| [crates/squad-tui/src/help/content/guided.rs:10](crates/squad-tui/src/help/content/guided.rs:10) | Choose Build a plan to create or compare plans, Break something to review existing material, or Just chat to ask a question. A PRD is a product requirements document: a build spec saved as a file. Arrows move the preselected choice; Enter chooses it. Esc returns to the normal prompt. |
| [crates/squad-tui/src/help/content/guided.rs:20](crates/squad-tui/src/help/content/guided.rs:20) | If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept. |
| [crates/squad-tui/src/help/content/guided.rs:27](crates/squad-tui/src/help/content/guided.rs:27) | guided-build |
| [crates/squad-tui/src/help/content/guided.rs:28](crates/squad-tui/src/help/content/guided.rs:28) | Choose how to build |
| [crates/squad-tui/src/help/content/guided.rs:29](crates/squad-tui/src/help/content/guided.rs:29) | Choose a planning mode from the displayed list. Arrows move the preselected choice; Enter selects it. Choose Tournament for competing plans, Forge for one combined artifact, or the other mode descriptions for a narrower task. Esc returns to the task menu. |
| [crates/squad-tui/src/help/content/guided.rs:39](crates/squad-tui/src/help/content/guided.rs:39) | If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept. |
| [crates/squad-tui/src/help/content/guided.rs:46](crates/squad-tui/src/help/content/guided.rs:46) | guided-break |
| [crates/squad-tui/src/help/content/guided.rs:47](crates/squad-tui/src/help/content/guided.rs:47) | Choose how to review |
| [crates/squad-tui/src/help/content/guided.rs:48](crates/squad-tui/src/help/content/guided.rs:48) | Choose a review mode from the displayed list. Arrows move the preselected choice; Enter selects it. Negative Nancy repeats objections with a revision; Blow It Up also challenges the objections. Esc returns to the task menu. |
| [crates/squad-tui/src/help/content/guided.rs:58](crates/squad-tui/src/help/content/guided.rs:58) | If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept. |
| [crates/squad-tui/src/help/content/guided.rs:65](crates/squad-tui/src/help/content/guided.rs:65) | guided-material |
| [crates/squad-tui/src/help/content/guided.rs:66](crates/squad-tui/src/help/content/guided.rs:66) | Supply the material |
| [crates/squad-tui/src/help/content/guided.rs:67](crates/squad-tui/src/help/content/guided.rs:67) | Write the requested question or material in the prompt, then press Enter to choose participants. Your chosen mode explains any extra sections it needs. Esc returns to mode selection. |
| [crates/squad-tui/src/help/content/guided.rs:75](crates/squad-tui/src/help/content/guided.rs:75) | If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept. |
| [crates/squad-tui/src/help/content/guided.rs:82](crates/squad-tui/src/help/content/guided.rs:82) | guided-participants |
| [crates/squad-tui/src/help/content/guided.rs:83](crates/squad-tui/src/help/content/guided.rs:83) | Choose who takes part |
| [crates/squad-tui/src/help/content/guided.rs:84](crates/squad-tui/src/help/content/guided.rs:84) | Leave the field empty for everyone, or enter space-separated model numbers or names shown on screen. Enter advances to the normal cost preview. Esc returns to your material so you can edit it. Unavailable choices explain what needs changing. |
| [crates/squad-tui/src/help/content/guided.rs:92](crates/squad-tui/src/help/content/guided.rs:92) | If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept. |
| [crates/squad-tui/src/help/content/guided.rs:99](crates/squad-tui/src/help/content/guided.rs:99) | guided-offer |
| [crates/squad-tui/src/help/content/guided.rs:100](crates/squad-tui/src/help/content/guided.rs:100) | Choose your menu style |
| [crates/squad-tui/src/help/content/guided.rs:101](crates/squad-tui/src/help/content/guided.rs:101) | Keep guided menus is preselected. Choose expert mode if you prefer compact options and commands. Arrows move; Enter keeps the highlighted style. Ctrl+G changes it later. Esc keeps guidance. |
| [crates/squad-tui/src/help/content/guided.rs:111](crates/squad-tui/src/help/content/guided.rs:111) | If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept. |
| [crates/squad-tui/src/help/content/guided.rs:118](crates/squad-tui/src/help/content/guided.rs:118) | result-menu |
| [crates/squad-tui/src/help/content/guided.rs:119](crates/squad-tui/src/help/content/guided.rs:119) | Choose the next step |
| [crates/squad-tui/src/help/content/guided.rs:120](crates/squad-tui/src/help/content/guided.rs:120) | The contest has ended. More actions expands in place with Enter; Tab expands or folds it. Hidden action keys still work directly and are listed below. Review its result and choose an offered follow-up, save recovery when offered, or the labelled leave option. Arrows move the preselected option; Enter chooses it. Unavailable options explain why and how to repair them. Esc goes back. |
| [crates/squad-tui/src/help/content/guided.rs:130](crates/squad-tui/src/help/content/guided.rs:130) | If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept. |
| [crates/squad-tui/src/help/content/guided.rs:142](crates/squad-tui/src/help/content/guided.rs:142) | followup-approval |
| [crates/squad-tui/src/help/content/guided.rs:143](crates/squad-tui/src/help/content/guided.rs:143) | Approve the follow-up |
| [crates/squad-tui/src/help/content/guided.rs:144](crates/squad-tui/src/help/content/guided.rs:144) | Decide whether to run this follow-up. Enter runs work inside your limit and never approves work above it. Above your limit, Enter goes back to the result; Y approves. Review the highlighted option; explicit y approves the step and may start paid work. The daily spending limit still applies. q or Esc returns to your result. Arrows change the choice. The selection stays in place while help is open. Ctrl+C exits Squad. |
| [crates/squad-tui/src/help/content/guided.rs:146](crates/squad-tui/src/help/content/guided.rs:146) | Previous choice |
| [crates/squad-tui/src/help/content/guided.rs:147](crates/squad-tui/src/help/content/guided.rs:147) | Down |
| [crates/squad-tui/src/help/content/guided.rs:147](crates/squad-tui/src/help/content/guided.rs:147) | Next choice |
| [crates/squad-tui/src/help/content/guided.rs:148](crates/squad-tui/src/help/content/guided.rs:148) | Enter |
| [crates/squad-tui/src/help/content/guided.rs:148](crates/squad-tui/src/help/content/guided.rs:148) | Choose the highlighted option |
| [crates/squad-tui/src/help/content/guided.rs:149](crates/squad-tui/src/help/content/guided.rs:149) | Run this step |
| [crates/squad-tui/src/help/content/guided.rs:150](crates/squad-tui/src/help/content/guided.rs:150) | Back to the result |
| [crates/squad-tui/src/help/content/guided.rs:151](crates/squad-tui/src/help/content/guided.rs:151) | Esc |
| [crates/squad-tui/src/help/content/guided.rs:151](crates/squad-tui/src/help/content/guided.rs:151) | Back to the result |
| [crates/squad-tui/src/help/content/guided.rs:152](crates/squad-tui/src/help/content/guided.rs:152) | Help |
| [crates/squad-tui/src/help/content/guided.rs:153](crates/squad-tui/src/help/content/guided.rs:153) | Ctrl+C |
| [crates/squad-tui/src/help/content/guided.rs:153](crates/squad-tui/src/help/content/guided.rs:153) | Exit Squad |
| [crates/squad-tui/src/help/content/guided.rs:157](crates/squad-tui/src/help/content/guided.rs:157) | Review the source and maximum cost above. To change the material or participants, return to the result first; help never approves the follow-up. |

### crates/squad-tui/src/help/content/modes.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/content/modes.rs:4](crates/squad-tui/src/help/content/modes.rs:4) | debate |
| [crates/squad-tui/src/help/content/modes.rs:5](crates/squad-tui/src/help/content/modes.rs:5) | Debate mode |
| [crates/squad-tui/src/help/content/modes.rs:6](crates/squad-tui/src/help/content/modes.rs:6) | Head-to-head arguments followed by a judge. Choose it for two opposing positions; choose Survey for independent views. Follow arguments in the room, then read the ruling. |
| [crates/squad-tui/src/help/content/modes.rs:15](crates/squad-tui/src/help/content/modes.rs:15) | @all $debate tabs or spaces |
| [crates/squad-tui/src/help/content/modes.rs:16](crates/squad-tui/src/help/content/modes.rs:16) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:18](crates/squad-tui/src/help/content/modes.rs:18) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:18](crates/squad-tui/src/help/content/modes.rs:18) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:19](crates/squad-tui/src/help/content/modes.rs:19) | /save |
| [crates/squad-tui/src/help/content/modes.rs:19](crates/squad-tui/src/help/content/modes.rs:19) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:21](crates/squad-tui/src/help/content/modes.rs:21) | /export debate |
| [crates/squad-tui/src/help/content/modes.rs:22](crates/squad-tui/src/help/content/modes.rs:22) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:26](crates/squad-tui/src/help/content/modes.rs:26) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:27](crates/squad-tui/src/help/content/modes.rs:27) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:33](crates/squad-tui/src/help/content/modes.rs:33) | grill |
| [crates/squad-tui/src/help/content/modes.rs:34](crates/squad-tui/src/help/content/modes.rs:34) | Grill mode |
| [crates/squad-tui/src/help/content/modes.rs:35](crates/squad-tui/src/help/content/modes.rs:35) | Question and improve a plan through rounds. Choose it to improve one plan through questions; choose Crosscheck for an audit. Answer any participant selection, then review the revised plan. |
| [crates/squad-tui/src/help/content/modes.rs:44](crates/squad-tui/src/help/content/modes.rs:44) | @all $grill Design a backup plan |
| [crates/squad-tui/src/help/content/modes.rs:45](crates/squad-tui/src/help/content/modes.rs:45) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:47](crates/squad-tui/src/help/content/modes.rs:47) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:47](crates/squad-tui/src/help/content/modes.rs:47) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:48](crates/squad-tui/src/help/content/modes.rs:48) | /save |
| [crates/squad-tui/src/help/content/modes.rs:48](crates/squad-tui/src/help/content/modes.rs:48) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:50](crates/squad-tui/src/help/content/modes.rs:50) | /export grill |
| [crates/squad-tui/src/help/content/modes.rs:51](crates/squad-tui/src/help/content/modes.rs:51) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:55](crates/squad-tui/src/help/content/modes.rs:55) | With @all and a brief, models draft answers first. At Choose who gets grilled, type one listed @name and press Enter. That model answers the others, then produces a revised plan. |
| [crates/squad-tui/src/help/content/modes.rs:56](crates/squad-tui/src/help/content/modes.rs:56) | Use Grill the plan from a finished result to question the saved plan. Ctrl+C cancels active work and keeps the room. |
| [crates/squad-tui/src/help/content/modes.rs:57](crates/squad-tui/src/help/content/modes.rs:57) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:63](crates/squad-tui/src/help/content/modes.rs:63) | tournament |
| [crates/squad-tui/src/help/content/modes.rs:64](crates/squad-tui/src/help/content/modes.rs:64) | Tournament mode |
| [crates/squad-tui/src/help/content/modes.rs:65](crates/squad-tui/src/help/content/modes.rs:65) | Elimination rounds choose a winner. Choose it to create competing plans and pick a winner; choose Rank for items you already have. Read the winning plan and choose a follow-up. |
| [crates/squad-tui/src/help/content/modes.rs:74](crates/squad-tui/src/help/content/modes.rs:74) | @all $tournament Design a puzzle game @peers |
| [crates/squad-tui/src/help/content/modes.rs:75](crates/squad-tui/src/help/content/modes.rs:75) | Start with all entrants voting; omit @peers for one judge |
| [crates/squad-tui/src/help/content/modes.rs:77](crates/squad-tui/src/help/content/modes.rs:77) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:77](crates/squad-tui/src/help/content/modes.rs:77) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:78](crates/squad-tui/src/help/content/modes.rs:78) | /save |
| [crates/squad-tui/src/help/content/modes.rs:78](crates/squad-tui/src/help/content/modes.rs:78) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:80](crates/squad-tui/src/help/content/modes.rs:80) | /export tournament |
| [crates/squad-tui/src/help/content/modes.rs:81](crates/squad-tui/src/help/content/modes.rs:81) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:85](crates/squad-tui/src/help/content/modes.rs:85) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:86](crates/squad-tui/src/help/content/modes.rs:86) | With @peers, the round block counts received ballots. F7 toggles ballot progress, entries and critiques. Voter numbers follow the original entrant order, including eliminated entrants. |
| [crates/squad-tui/src/help/content/modes.rs:87](crates/squad-tui/src/help/content/modes.rs:87) | Entrants vote blind on other entries, never their own. Five or more valid voters use the mean; fewer use the median. The round result explains any tie or judge fallback. |
| [crates/squad-tui/src/help/content/modes.rs:93](crates/squad-tui/src/help/content/modes.rs:93) | census |
| [crates/squad-tui/src/help/content/modes.rs:94](crates/squad-tui/src/help/content/modes.rs:94) | Census mode |
| [crates/squad-tui/src/help/content/modes.rs:95](crates/squad-tui/src/help/content/modes.rs:95) | Collect independent findings and refine a plan. Choose it to refine a plan across passes; choose Survey for a single comparison. At the plan pause, supply a revision or use /continue. |
| [crates/squad-tui/src/help/content/modes.rs:104](crates/squad-tui/src/help/content/modes.rs:104) | @all $census Launch one region first |
| [crates/squad-tui/src/help/content/modes.rs:105](crates/squad-tui/src/help/content/modes.rs:105) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:107](crates/squad-tui/src/help/content/modes.rs:107) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:107](crates/squad-tui/src/help/content/modes.rs:107) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:108](crates/squad-tui/src/help/content/modes.rs:108) | /save |
| [crates/squad-tui/src/help/content/modes.rs:108](crates/squad-tui/src/help/content/modes.rs:108) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:110](crates/squad-tui/src/help/content/modes.rs:110) | /export census |
| [crates/squad-tui/src/help/content/modes.rs:111](crates/squad-tui/src/help/content/modes.rs:111) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:115](crates/squad-tui/src/help/content/modes.rs:115) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:116](crates/squad-tui/src/help/content/modes.rs:116) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:122](crates/squad-tui/src/help/content/modes.rs:122) | crosscheck |
| [crates/squad-tui/src/help/content/modes.rs:123](crates/squad-tui/src/help/content/modes.rs:123) | Crosscheck mode |
| [crates/squad-tui/src/help/content/modes.rs:124](crates/squad-tui/src/help/content/modes.rs:124) | Audit a plan for gaps and risks. Choose it to find gaps in an existing plan; choose Census to revise through passes. Review findings and their supporting evidence. |
| [crates/squad-tui/src/help/content/modes.rs:133](crates/squad-tui/src/help/content/modes.rs:133) | @all $crosscheck Launch one region first\n--\nRecover safely from outages |
| [crates/squad-tui/src/help/content/modes.rs:134](crates/squad-tui/src/help/content/modes.rs:134) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:136](crates/squad-tui/src/help/content/modes.rs:136) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:136](crates/squad-tui/src/help/content/modes.rs:136) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:137](crates/squad-tui/src/help/content/modes.rs:137) | /save |
| [crates/squad-tui/src/help/content/modes.rs:137](crates/squad-tui/src/help/content/modes.rs:137) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:139](crates/squad-tui/src/help/content/modes.rs:139) | /export crosscheck |
| [crates/squad-tui/src/help/content/modes.rs:140](crates/squad-tui/src/help/content/modes.rs:140) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:144](crates/squad-tui/src/help/content/modes.rs:144) | Paste the plan first, then -- on its own line, then the goal and constraints. Without the separator, the whole input is treated as a plan and the goal is inferred. Review the resulting gaps and supporting evidence. |
| [crates/squad-tui/src/help/content/modes.rs:145](crates/squad-tui/src/help/content/modes.rs:145) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:146](crates/squad-tui/src/help/content/modes.rs:146) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:152](crates/squad-tui/src/help/content/modes.rs:152) | survey |
| [crates/squad-tui/src/help/content/modes.rs:153](crates/squad-tui/src/help/content/modes.rs:153) | Survey mode |
| [crates/squad-tui/src/help/content/modes.rs:154](crates/squad-tui/src/help/content/modes.rs:154) | Compare independent answers and claim votes. Choose it for independent answers and agreement; choose Debate for opposing arguments. Review the claim votes and combined answer. |
| [crates/squad-tui/src/help/content/modes.rs:163](crates/squad-tui/src/help/content/modes.rs:163) | @all $survey Which database fits a small CLI? |
| [crates/squad-tui/src/help/content/modes.rs:164](crates/squad-tui/src/help/content/modes.rs:164) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:166](crates/squad-tui/src/help/content/modes.rs:166) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:166](crates/squad-tui/src/help/content/modes.rs:166) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:167](crates/squad-tui/src/help/content/modes.rs:167) | /save |
| [crates/squad-tui/src/help/content/modes.rs:167](crates/squad-tui/src/help/content/modes.rs:167) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:169](crates/squad-tui/src/help/content/modes.rs:169) | /export survey |
| [crates/squad-tui/src/help/content/modes.rs:170](crates/squad-tui/src/help/content/modes.rs:170) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:174](crates/squad-tui/src/help/content/modes.rs:174) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:175](crates/squad-tui/src/help/content/modes.rs:175) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:181](crates/squad-tui/src/help/content/modes.rs:181) | probe |
| [crates/squad-tui/src/help/content/modes.rs:182](crates/squad-tui/src/help/content/modes.rs:182) | Probe mode |
| [crates/squad-tui/src/help/content/modes.rs:183](crates/squad-tui/src/help/content/modes.rs:183) | Investigate hypotheses against evidence. Choose it to compare explanations from supplied evidence; choose Debug when you can run tests. Review the hypotheses and evidence report. |
| [crates/squad-tui/src/help/content/modes.rs:192](crates/squad-tui/src/help/content/modes.rs:192) | @all $probe Requests stall; logs can be inspected locally |
| [crates/squad-tui/src/help/content/modes.rs:193](crates/squad-tui/src/help/content/modes.rs:193) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:195](crates/squad-tui/src/help/content/modes.rs:195) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:195](crates/squad-tui/src/help/content/modes.rs:195) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:196](crates/squad-tui/src/help/content/modes.rs:196) | /save |
| [crates/squad-tui/src/help/content/modes.rs:196](crates/squad-tui/src/help/content/modes.rs:196) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:198](crates/squad-tui/src/help/content/modes.rs:198) | /export probe |
| [crates/squad-tui/src/help/content/modes.rs:199](crates/squad-tui/src/help/content/modes.rs:199) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:203](crates/squad-tui/src/help/content/modes.rs:203) | Describe the unexplained observation and any safety limits. The squad proposes explanations and checks, predicts outcomes and writes an investigation report; no physical test is run for you. |
| [crates/squad-tui/src/help/content/modes.rs:204](crates/squad-tui/src/help/content/modes.rs:204) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:205](crates/squad-tui/src/help/content/modes.rs:205) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:211](crates/squad-tui/src/help/content/modes.rs:211) | forge |
| [crates/squad-tui/src/help/content/modes.rs:212](crates/squad-tui/src/help/content/modes.rs:212) | Forge mode |
| [crates/squad-tui/src/help/content/modes.rs:213](crates/squad-tui/src/help/content/modes.rs:213) | Fuse blind drafts into one artifact. Choose it to combine competing drafts; choose Tournament to retain a single winner. Compare the combined artifact with the originals. |
| [crates/squad-tui/src/help/content/modes.rs:222](crates/squad-tui/src/help/content/modes.rs:222) | @all $forge Write a launch post |
| [crates/squad-tui/src/help/content/modes.rs:223](crates/squad-tui/src/help/content/modes.rs:223) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:225](crates/squad-tui/src/help/content/modes.rs:225) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:225](crates/squad-tui/src/help/content/modes.rs:225) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:226](crates/squad-tui/src/help/content/modes.rs:226) | /save |
| [crates/squad-tui/src/help/content/modes.rs:226](crates/squad-tui/src/help/content/modes.rs:226) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:228](crates/squad-tui/src/help/content/modes.rs:228) | /export forge |
| [crates/squad-tui/src/help/content/modes.rs:229](crates/squad-tui/src/help/content/modes.rs:229) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:233](crates/squad-tui/src/help/content/modes.rs:233) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:234](crates/squad-tui/src/help/content/modes.rs:234) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:240](crates/squad-tui/src/help/content/modes.rs:240) | forecast |
| [crates/squad-tui/src/help/content/modes.rs:241](crates/squad-tui/src/help/content/modes.rs:241) | Forecast mode |
| [crates/squad-tui/src/help/content/modes.rs:242](crates/squad-tui/src/help/content/modes.rs:242) | Pool probabilities with cruxes and signposts. Choose it for a future event with a deadline; choose Decide for a choice you control. Review pooled probabilities, cruxes and signposts. |
| [crates/squad-tui/src/help/content/modes.rs:251](crates/squad-tui/src/help/content/modes.rs:251) | @all $forecast Will we ship by June 30? |
| [crates/squad-tui/src/help/content/modes.rs:252](crates/squad-tui/src/help/content/modes.rs:252) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:254](crates/squad-tui/src/help/content/modes.rs:254) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:254](crates/squad-tui/src/help/content/modes.rs:254) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:255](crates/squad-tui/src/help/content/modes.rs:255) | /save |
| [crates/squad-tui/src/help/content/modes.rs:255](crates/squad-tui/src/help/content/modes.rs:255) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:257](crates/squad-tui/src/help/content/modes.rs:257) | /export forecast |
| [crates/squad-tui/src/help/content/modes.rs:258](crates/squad-tui/src/help/content/modes.rs:258) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:262](crates/squad-tui/src/help/content/modes.rs:262) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:263](crates/squad-tui/src/help/content/modes.rs:263) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:269](crates/squad-tui/src/help/content/modes.rs:269) | decide |
| [crates/squad-tui/src/help/content/modes.rs:270](crates/squad-tui/src/help/content/modes.rs:270) | Decide mode |
| [crates/squad-tui/src/help/content/modes.rs:271](crates/squad-tui/src/help/content/modes.rs:271) | Score options on a frozen rubric. Choose it to score explicit options against criteria; choose Rank for pairwise ordering. Review scores, tradeoffs and the recommendation. |
| [crates/squad-tui/src/help/content/modes.rs:280](crates/squad-tui/src/help/content/modes.rs:280) | @all $decide Choose a database\n--\nSQLite\nPostgreSQL |
| [crates/squad-tui/src/help/content/modes.rs:281](crates/squad-tui/src/help/content/modes.rs:281) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:283](crates/squad-tui/src/help/content/modes.rs:283) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:283](crates/squad-tui/src/help/content/modes.rs:283) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:284](crates/squad-tui/src/help/content/modes.rs:284) | /save |
| [crates/squad-tui/src/help/content/modes.rs:284](crates/squad-tui/src/help/content/modes.rs:284) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:286](crates/squad-tui/src/help/content/modes.rs:286) | /export decide |
| [crates/squad-tui/src/help/content/modes.rs:287](crates/squad-tui/src/help/content/modes.rs:287) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:291](crates/squad-tui/src/help/content/modes.rs:291) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:292](crates/squad-tui/src/help/content/modes.rs:292) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:298](crates/squad-tui/src/help/content/modes.rs:298) | negotiate |
| [crates/squad-tui/src/help/content/modes.rs:299](crates/squad-tui/src/help/content/modes.rs:299) | Negotiate mode |
| [crates/squad-tui/src/help/content/modes.rs:300](crates/squad-tui/src/help/content/modes.rs:300) | Rehearse a negotiation with private roles. Choose it to rehearse both sides of a deal; choose Debate to test an argument. Review deals and unfinished tables before using the advice. |
| [crates/squad-tui/src/help/content/modes.rs:309](crates/squad-tui/src/help/content/modes.rs:309) | @all $negotiate Agree a support contract\n--\nThe vendor wants predictable scope. |
| [crates/squad-tui/src/help/content/modes.rs:310](crates/squad-tui/src/help/content/modes.rs:310) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:312](crates/squad-tui/src/help/content/modes.rs:312) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:312](crates/squad-tui/src/help/content/modes.rs:312) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:313](crates/squad-tui/src/help/content/modes.rs:313) | /save |
| [crates/squad-tui/src/help/content/modes.rs:313](crates/squad-tui/src/help/content/modes.rs:313) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:315](crates/squad-tui/src/help/content/modes.rs:315) | /export negotiate |
| [crates/squad-tui/src/help/content/modes.rs:316](crates/squad-tui/src/help/content/modes.rs:316) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:320](crates/squad-tui/src/help/content/modes.rs:320) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:321](crates/squad-tui/src/help/content/modes.rs:321) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:327](crates/squad-tui/src/help/content/modes.rs:327) | blow_it_up |
| [crates/squad-tui/src/help/content/modes.rs:328](crates/squad-tui/src/help/content/modes.rs:328) | Blow It Up |
| [crates/squad-tui/src/help/content/modes.rs:329](crates/squad-tui/src/help/content/modes.rs:329) | Red-team a plan and retain surviving attacks. Choose it to challenge attacks as well as the plan; choose Negative Nancy for repeated objections. Review surviving findings, then patch the plan. |
| [crates/squad-tui/src/help/content/modes.rs:338](crates/squad-tui/src/help/content/modes.rs:338) | @all $blow_it_up All requests are accepted without authentication. |
| [crates/squad-tui/src/help/content/modes.rs:339](crates/squad-tui/src/help/content/modes.rs:339) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:341](crates/squad-tui/src/help/content/modes.rs:341) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:341](crates/squad-tui/src/help/content/modes.rs:341) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:342](crates/squad-tui/src/help/content/modes.rs:342) | /save |
| [crates/squad-tui/src/help/content/modes.rs:342](crates/squad-tui/src/help/content/modes.rs:342) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:344](crates/squad-tui/src/help/content/modes.rs:344) | /export blow_it_up |
| [crates/squad-tui/src/help/content/modes.rs:345](crates/squad-tui/src/help/content/modes.rs:345) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:349](crates/squad-tui/src/help/content/modes.rs:349) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:350](crates/squad-tui/src/help/content/modes.rs:350) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:356](crates/squad-tui/src/help/content/modes.rs:356) | negative_nancy |
| [crates/squad-tui/src/help/content/modes.rs:357](crates/squad-tui/src/help/content/modes.rs:357) | Negative Nancy |
| [crates/squad-tui/src/help/content/modes.rs:358](crates/squad-tui/src/help/content/modes.rs:358) | Negative Nancy: every model lists the reasons it will fail, the plan is revised, then they try again. --rounds 1..5 changes each half (default 3); --author nick picks the rewriter. Blow It Up attacks once then challenges the attacks. Choose it for repeated objections with a revision midway; Blow It Up also challenges attacks. Review the revised plan and remaining reasons it could fail. |
| [crates/squad-tui/src/help/content/modes.rs:367](crates/squad-tui/src/help/content/modes.rs:367) | @all $why_it_fails --rounds 3 All requests are accepted without authentication. |
| [crates/squad-tui/src/help/content/modes.rs:368](crates/squad-tui/src/help/content/modes.rs:368) | Start the same mode using its plain alias |
| [crates/squad-tui/src/help/content/modes.rs:371](crates/squad-tui/src/help/content/modes.rs:371) | @all $negative_nancy --rounds 3 All requests are accepted without authentication. |
| [crates/squad-tui/src/help/content/modes.rs:372](crates/squad-tui/src/help/content/modes.rs:372) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:374](crates/squad-tui/src/help/content/modes.rs:374) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:374](crates/squad-tui/src/help/content/modes.rs:374) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:375](crates/squad-tui/src/help/content/modes.rs:375) | /save |
| [crates/squad-tui/src/help/content/modes.rs:375](crates/squad-tui/src/help/content/modes.rs:375) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:377](crates/squad-tui/src/help/content/modes.rs:377) | /export negative_nancy |
| [crates/squad-tui/src/help/content/modes.rs:378](crates/squad-tui/src/help/content/modes.rs:378) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:382](crates/squad-tui/src/help/content/modes.rs:382) | $why_it_fails is an alias for $negative_nancy. --rounds 1..5 changes each half (default 3); --author nick picks the rewriter. |
| [crates/squad-tui/src/help/content/modes.rs:383](crates/squad-tui/src/help/content/modes.rs:383) | Blow It Up attacks once then challenges the attacks. Negative Nancy only attacks, with one revision in the middle. |
| [crates/squad-tui/src/help/content/modes.rs:384](crates/squad-tui/src/help/content/modes.rs:384) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:385](crates/squad-tui/src/help/content/modes.rs:385) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:391](crates/squad-tui/src/help/content/modes.rs:391) | readback |
| [crates/squad-tui/src/help/content/modes.rs:392](crates/squad-tui/src/help/content/modes.rs:392) | Readback mode |
| [crates/squad-tui/src/help/content/modes.rs:393](crates/squad-tui/src/help/content/modes.rs:393) | Find ambiguous readings and propose repairs. Choose it to expose ambiguous wording; choose Trace to check quotations against sources. Answer the requested reading or use /continue to leave entries open. |
| [crates/squad-tui/src/help/content/modes.rs:402](crates/squad-tui/src/help/content/modes.rs:402) | @all $readback The service retains records. |
| [crates/squad-tui/src/help/content/modes.rs:403](crates/squad-tui/src/help/content/modes.rs:403) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:405](crates/squad-tui/src/help/content/modes.rs:405) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:405](crates/squad-tui/src/help/content/modes.rs:405) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:406](crates/squad-tui/src/help/content/modes.rs:406) | /save |
| [crates/squad-tui/src/help/content/modes.rs:406](crates/squad-tui/src/help/content/modes.rs:406) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:408](crates/squad-tui/src/help/content/modes.rs:408) | /export readback |
| [crates/squad-tui/src/help/content/modes.rs:409](crates/squad-tui/src/help/content/modes.rs:409) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:413](crates/squad-tui/src/help/content/modes.rs:413) | Paste the specification to review. The squad compares independent readings; choose readings with 1a 2b, or type /answer 1: followed by your intended meaning. It rewrites the specification and reads it back again. |
| [crates/squad-tui/src/help/content/modes.rs:414](crates/squad-tui/src/help/content/modes.rs:414) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:415](crates/squad-tui/src/help/content/modes.rs:415) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:421](crates/squad-tui/src/help/content/modes.rs:421) | debug |
| [crates/squad-tui/src/help/content/modes.rs:422](crates/squad-tui/src/help/content/modes.rs:422) | Debugging mode |
| [crates/squad-tui/src/help/content/modes.rs:423](crates/squad-tui/src/help/content/modes.rs:423) | Narrow a failure with tests you run. Choose it when you can run a proposed test; choose Probe for an evidence-only investigation. Run the proposed test yourself, then report observations with /answer. |
| [crates/squad-tui/src/help/content/modes.rs:432](crates/squad-tui/src/help/content/modes.rs:432) | @all $debug Requests stall after deployment\n--\nInspect local logs only |
| [crates/squad-tui/src/help/content/modes.rs:433](crates/squad-tui/src/help/content/modes.rs:433) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:435](crates/squad-tui/src/help/content/modes.rs:435) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:435](crates/squad-tui/src/help/content/modes.rs:435) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:436](crates/squad-tui/src/help/content/modes.rs:436) | /save |
| [crates/squad-tui/src/help/content/modes.rs:436](crates/squad-tui/src/help/content/modes.rs:436) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:438](crates/squad-tui/src/help/content/modes.rs:438) | /export debug |
| [crates/squad-tui/src/help/content/modes.rs:439](crates/squad-tui/src/help/content/modes.rs:439) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:443](crates/squad-tui/src/help/content/modes.rs:443) | Type the failure, then -- on its own line, then any limits on investigation. Run the proposed test yourself and submit /answer O1 followed by what you observed; /answer unknown records an inconclusive test. |
| [crates/squad-tui/src/help/content/modes.rs:444](crates/squad-tui/src/help/content/modes.rs:444) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:445](crates/squad-tui/src/help/content/modes.rs:445) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:451](crates/squad-tui/src/help/content/modes.rs:451) | trace |
| [crates/squad-tui/src/help/content/modes.rs:452](crates/squad-tui/src/help/content/modes.rs:452) | Trace mode |
| [crates/squad-tui/src/help/content/modes.rs:453](crates/squad-tui/src/help/content/modes.rs:453) | Build claims backed by source quotations. Choose it when you have source text to quote; choose Survey for independent opinions. Review each claim and its supporting quotations. |
| [crates/squad-tui/src/help/content/modes.rs:462](crates/squad-tui/src/help/content/modes.rs:462) | @all $trace When is support available?\n--\nSupport is available Monday through Friday. |
| [crates/squad-tui/src/help/content/modes.rs:463](crates/squad-tui/src/help/content/modes.rs:463) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:465](crates/squad-tui/src/help/content/modes.rs:465) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:465](crates/squad-tui/src/help/content/modes.rs:465) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:466](crates/squad-tui/src/help/content/modes.rs:466) | /save |
| [crates/squad-tui/src/help/content/modes.rs:466](crates/squad-tui/src/help/content/modes.rs:466) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:468](crates/squad-tui/src/help/content/modes.rs:468) | /export trace |
| [crates/squad-tui/src/help/content/modes.rs:469](crates/squad-tui/src/help/content/modes.rs:469) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:473](crates/squad-tui/src/help/content/modes.rs:473) | Type your question, then -- on its own line, then the source text. Add another -- line between sources. The squad extracts claims, checks exact quotations and assembles a source-backed brief. |
| [crates/squad-tui/src/help/content/modes.rs:474](crates/squad-tui/src/help/content/modes.rs:474) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:475](crates/squad-tui/src/help/content/modes.rs:475) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:481](crates/squad-tui/src/help/content/modes.rs:481) | rank |
| [crates/squad-tui/src/help/content/modes.rs:482](crates/squad-tui/src/help/content/modes.rs:482) | Rank mode |
| [crates/squad-tui/src/help/content/modes.rs:483](crates/squad-tui/src/help/content/modes.rs:483) | Order items through pairwise comparisons. Choose it to order existing items pairwise; choose Decide for an explicit scoring rubric. Review the order and explanations. |
| [crates/squad-tui/src/help/content/modes.rs:492](crates/squad-tui/src/help/content/modes.rs:492) | @all $rank impact for effort\n--\nfeature A\nfeature B\nfeature C |
| [crates/squad-tui/src/help/content/modes.rs:493](crates/squad-tui/src/help/content/modes.rs:493) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:495](crates/squad-tui/src/help/content/modes.rs:495) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:495](crates/squad-tui/src/help/content/modes.rs:495) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:496](crates/squad-tui/src/help/content/modes.rs:496) | /save |
| [crates/squad-tui/src/help/content/modes.rs:496](crates/squad-tui/src/help/content/modes.rs:496) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:498](crates/squad-tui/src/help/content/modes.rs:498) | /export rank |
| [crates/squad-tui/src/help/content/modes.rs:499](crates/squad-tui/src/help/content/modes.rs:499) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:503](crates/squad-tui/src/help/content/modes.rs:503) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:504](crates/squad-tui/src/help/content/modes.rs:504) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:510](crates/squad-tui/src/help/content/modes.rs:510) | tune |
| [crates/squad-tui/src/help/content/modes.rs:511](crates/squad-tui/src/help/content/modes.rs:511) | Tune mode |
| [crates/squad-tui/src/help/content/modes.rs:512](crates/squad-tui/src/help/content/modes.rs:512) | Evolve a prompt against a hidden test set. Choose it to improve a reusable prompt against cases; choose Forge to improve one artifact. Review held-out results before keeping the prompt. |
| [crates/squad-tui/src/help/content/modes.rs:521](crates/squad-tui/src/help/content/modes.rs:521) | @all $tune Answer in one concise sentence\n--\nSummarize a support ticket |
| [crates/squad-tui/src/help/content/modes.rs:522](crates/squad-tui/src/help/content/modes.rs:522) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:524](crates/squad-tui/src/help/content/modes.rs:524) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:524](crates/squad-tui/src/help/content/modes.rs:524) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:525](crates/squad-tui/src/help/content/modes.rs:525) | /save |
| [crates/squad-tui/src/help/content/modes.rs:525](crates/squad-tui/src/help/content/modes.rs:525) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:527](crates/squad-tui/src/help/content/modes.rs:527) | /export tune |
| [crates/squad-tui/src/help/content/modes.rs:528](crates/squad-tui/src/help/content/modes.rs:528) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:532](crates/squad-tui/src/help/content/modes.rs:532) | Type the reusable prompt, then -- on its own line, then the task to test. The squad builds test cases, tries prompt variants and checks held-out cases before selecting a prompt. |
| [crates/squad-tui/src/help/content/modes.rs:533](crates/squad-tui/src/help/content/modes.rs:533) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:534](crates/squad-tui/src/help/content/modes.rs:534) | Availability and participant requirements are checked before admission. |
| [crates/squad-tui/src/help/content/modes.rs:540](crates/squad-tui/src/help/content/modes.rs:540) | bass_ackwards_prd |
| [crates/squad-tui/src/help/content/modes.rs:541](crates/squad-tui/src/help/content/modes.rs:541) | Write requirements backward |
| [crates/squad-tui/src/help/content/modes.rs:542](crates/squad-tui/src/help/content/modes.rs:542) | Plan backward from a desired result into a PRD. Choose it to work backward from an outcome into requirements; choose Tournament to explore competing plans. Review the requirements and saved document; answer review prompts if enabled. |
| [crates/squad-tui/src/help/content/modes.rs:551](crates/squad-tui/src/help/content/modes.rs:551) | @all $bass_ackwards_prd Our CLI is installed by 1000 teams |
| [crates/squad-tui/src/help/content/modes.rs:552](crates/squad-tui/src/help/content/modes.rs:552) | Start (use your configured roster) |
| [crates/squad-tui/src/help/content/modes.rs:554](crates/squad-tui/src/help/content/modes.rs:554) | /stop |
| [crates/squad-tui/src/help/content/modes.rs:554](crates/squad-tui/src/help/content/modes.rs:554) | Stop active work |
| [crates/squad-tui/src/help/content/modes.rs:555](crates/squad-tui/src/help/content/modes.rs:555) | /save |
| [crates/squad-tui/src/help/content/modes.rs:555](crates/squad-tui/src/help/content/modes.rs:555) | Save selected result |
| [crates/squad-tui/src/help/content/modes.rs:557](crates/squad-tui/src/help/content/modes.rs:557) | /export bass_ackwards_prd |
| [crates/squad-tui/src/help/content/modes.rs:558](crates/squad-tui/src/help/content/modes.rs:558) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/modes.rs:562](crates/squad-tui/src/help/content/modes.rs:562) | Results appear in the transcript. Esc twice within two seconds also stops the active contest. |
| [crates/squad-tui/src/help/content/modes.rs:563](crates/squad-tui/src/help/content/modes.rs:563) | Availability and participant requirements are checked before admission. |

### crates/squad-tui/src/help/content/palette.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/content/palette.rs:7](crates/squad-tui/src/help/content/palette.rs:7) | palette |
| [crates/squad-tui/src/help/content/palette.rs:8](crates/squad-tui/src/help/content/palette.rs:8) | Command palette |
| [crates/squad-tui/src/help/content/palette.rs:9](crates/squad-tui/src/help/content/palette.rs:9) | Ctrl+P opens commands from any focus. Type or paste to filter. Rows say runs or inserts; inserted drafts are never sent. Dimmed rows explain why they are unavailable. |
| [crates/squad-tui/src/help/content/palette.rs:21](crates/squad-tui/src/help/content/palette.rs:21) | Enter runs an action or inserts a draft at the composer cursor. Your previous draft is saved to history. |
| [crates/squad-tui/src/help/content/palette.rs:22](crates/squad-tui/src/help/content/palette.rs:22) | Prefix matches rank before word starts, then subsequences. Provider-starting shortcuts require their original controls. |

### crates/squad-tui/src/help/content/panels.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/content/panels.rs:4](crates/squad-tui/src/help/content/panels.rs:4) | participants |
| [crates/squad-tui/src/help/content/panels.rs:5](crates/squad-tui/src/help/content/panels.rs:5) | Cost |
| [crates/squad-tui/src/help/content/panels.rs:6](crates/squad-tui/src/help/content/panels.rs:6) | FREE models cost $0. Paid prices depend on the model, input, output and retries. Contest cost previews show likely and maximum cost. The daily budget is per session, not your whole OpenRouter account. F8 shows model identity, presence, queue and reported session usage for each member. Missing usage or cost is named, not counted as zero; these session subtotals are not per-run prices. Esc / q / F8 close; Up and Down choose a member. Spent is known daily cost; pending is reserved money for unfinished or unsettled calls. Remaining is the limit minus spent and pending. Unknown counts calls whose final cost is unavailable; ~ marks incomplete accounting. A completed answer may retain a reservation until its cost is known. |
| [crates/squad-tui/src/help/content/panels.rs:12](crates/squad-tui/src/help/content/panels.rs:12) | /help |
| [crates/squad-tui/src/help/content/panels.rs:12](crates/squad-tui/src/help/content/panels.rs:12) | Open contextual help |
| [crates/squad-tui/src/help/content/panels.rs:14](crates/squad-tui/src/help/content/panels.rs:14) | F8 also shows model identity, presence, queue and per-member usage. Up and Down choose a member; Esc / q / F8 close. |
| [crates/squad-tui/src/help/content/panels.rs:15](crates/squad-tui/src/help/content/panels.rs:15) | Set SQUAD_DAILY_MAX_USD before starting Squad; 0 allows free models only. The default is $150 per local day in each session. Other tools using your OpenRouter key are not counted here. |
| [crates/squad-tui/src/help/content/panels.rs:21](crates/squad-tui/src/help/content/panels.rs:21) | debug-panel |
| [crates/squad-tui/src/help/content/panels.rs:22](crates/squad-tui/src/help/content/panels.rs:22) | Diagnostics |
| [crates/squad-tui/src/help/content/panels.rs:23](crates/squad-tui/src/help/content/panels.rs:23) | F12 shows diagnostic state and full identities. draws counts rendered frames; feed_items counts received feed events; max_feed_batch is the largest event batch. Error codes and provider status help diagnose failures. Esc / q / F12 close and return to the room. |
| [crates/squad-tui/src/help/content/panels.rs:27](crates/squad-tui/src/help/content/panels.rs:27) | /help |
| [crates/squad-tui/src/help/content/panels.rs:27](crates/squad-tui/src/help/content/panels.rs:27) | Open contextual help |
| [crates/squad-tui/src/help/content/panels.rs:33](crates/squad-tui/src/help/content/panels.rs:33) | grid |
| [crates/squad-tui/src/help/content/panels.rs:34](crates/squad-tui/src/help/content/panels.rs:34) | Crosscheck grid |
| [crates/squad-tui/src/help/content/panels.rs:35](crates/squad-tui/src/help/content/panels.rs:35) | F5 collapses or expands cells in the latest crosscheck grid. On a completed grid it collapses the ledger to a summary or restores all cells. Page through the shared transcript. |
| [crates/squad-tui/src/help/content/panels.rs:39](crates/squad-tui/src/help/content/panels.rs:39) | /help |
| [crates/squad-tui/src/help/content/panels.rs:39](crates/squad-tui/src/help/content/panels.rs:39) | Open contextual help |
| [crates/squad-tui/src/help/content/panels.rs:45](crates/squad-tui/src/help/content/panels.rs:45) | detail |
| [crates/squad-tui/src/help/content/panels.rs:46](crates/squad-tui/src/help/content/panels.rs:46) | Scores and details |
| [crates/squad-tui/src/help/content/panels.rs:47](crates/squad-tui/src/help/content/panels.rs:47) | F7 expands verdict reasons, probe matrices, decision scoring and survey details. These cards share transcript scrolling. |
| [crates/squad-tui/src/help/content/panels.rs:51](crates/squad-tui/src/help/content/panels.rs:51) | /help |
| [crates/squad-tui/src/help/content/panels.rs:51](crates/squad-tui/src/help/content/panels.rs:51) | Open contextual help |
| [crates/squad-tui/src/help/content/panels.rs:57](crates/squad-tui/src/help/content/panels.rs:57) | traceclaim |
| [crates/squad-tui/src/help/content/panels.rs:58](crates/squad-tui/src/help/content/panels.rs:58) | Trace sources |
| [crates/squad-tui/src/help/content/panels.rs:59](crates/squad-tui/src/help/content/panels.rs:59) | F9 advances the selected trace claim. Inspect its quoted sources in the transcript. |
| [crates/squad-tui/src/help/content/panels.rs:63](crates/squad-tui/src/help/content/panels.rs:63) | /help |
| [crates/squad-tui/src/help/content/panels.rs:63](crates/squad-tui/src/help/content/panels.rs:63) | Open contextual help |
| [crates/squad-tui/src/help/content/panels.rs:69](crates/squad-tui/src/help/content/panels.rs:69) | verdict |
| [crates/squad-tui/src/help/content/panels.rs:70](crates/squad-tui/src/help/content/panels.rs:70) | Verdict and case |
| [crates/squad-tui/src/help/content/panels.rs:71](crates/squad-tui/src/help/content/panels.rs:71) | Read the ruling, weighted scores and reasoning. F7 expands detail; /judge requests a ruling where supported. |
| [crates/squad-tui/src/help/content/panels.rs:75](crates/squad-tui/src/help/content/panels.rs:75) | /help |
| [crates/squad-tui/src/help/content/panels.rs:75](crates/squad-tui/src/help/content/panels.rs:75) | Open contextual help |
| [crates/squad-tui/src/help/content/panels.rs:81](crates/squad-tui/src/help/content/panels.rs:81) | reports |
| [crates/squad-tui/src/help/content/panels.rs:82](crates/squad-tui/src/help/content/panels.rs:82) | Reports |
| [crates/squad-tui/src/help/content/panels.rs:83](crates/squad-tui/src/help/content/panels.rs:83) | Reports remain in the transcript and use its paging and search. /save saves selected content; /export writes a core-rendered Markdown report. |
| [crates/squad-tui/src/help/content/panels.rs:89](crates/squad-tui/src/help/content/panels.rs:89) | /help |
| [crates/squad-tui/src/help/content/panels.rs:89](crates/squad-tui/src/help/content/panels.rs:89) | Open contextual help |
| [crates/squad-tui/src/help/content/panels.rs:95](crates/squad-tui/src/help/content/panels.rs:95) | actions |
| [crates/squad-tui/src/help/content/panels.rs:96](crates/squad-tui/src/help/content/panels.rs:96) | Message actions |
| [crates/squad-tui/src/help/content/panels.rs:97](crates/squad-tui/src/help/content/panels.rs:97) | Enter on a focused message opens its action menu. Space selects messages; Ctrl+Y copies selected content. |
| [crates/squad-tui/src/help/content/panels.rs:103](crates/squad-tui/src/help/content/panels.rs:103) | /help |
| [crates/squad-tui/src/help/content/panels.rs:103](crates/squad-tui/src/help/content/panels.rs:103) | Open contextual help |
| [crates/squad-tui/src/help/content/panels.rs:110](crates/squad-tui/src/help/content/panels.rs:110) | case |
| [crates/squad-tui/src/help/content/panels.rs:111](crates/squad-tui/src/help/content/panels.rs:111) | Case card |
| [crates/squad-tui/src/help/content/panels.rs:112](crates/squad-tui/src/help/content/panels.rs:112) | Review the case material, rulings and followups in the shared transcript. Page to inspect the complete record. |
| [crates/squad-tui/src/help/content/panels.rs:118](crates/squad-tui/src/help/content/panels.rs:118) | /save |
| [crates/squad-tui/src/help/content/panels.rs:118](crates/squad-tui/src/help/content/panels.rs:118) | Save selected result |
| [crates/squad-tui/src/help/content/panels.rs:119](crates/squad-tui/src/help/content/panels.rs:119) | /export room |
| [crates/squad-tui/src/help/content/panels.rs:119](crates/squad-tui/src/help/content/panels.rs:119) | Export transcript and evidence |
| [crates/squad-tui/src/help/content/panels.rs:121](crates/squad-tui/src/help/content/panels.rs:121) | Ctrl+F searches loaded report text; End returns to live activity. |
| [crates/squad-tui/src/help/content/panels.rs:127](crates/squad-tui/src/help/content/panels.rs:127) | censusreport |
| [crates/squad-tui/src/help/content/panels.rs:128](crates/squad-tui/src/help/content/panels.rs:128) | Census ledger report |
| [crates/squad-tui/src/help/content/panels.rs:129](crates/squad-tui/src/help/content/panels.rs:129) | The ledger records findings and the plan review across passes. Scroll the transcript or search for a finding. |
| [crates/squad-tui/src/help/content/panels.rs:135](crates/squad-tui/src/help/content/panels.rs:135) | /save |
| [crates/squad-tui/src/help/content/panels.rs:135](crates/squad-tui/src/help/content/panels.rs:135) | Save selected result |
| [crates/squad-tui/src/help/content/panels.rs:137](crates/squad-tui/src/help/content/panels.rs:137) | /export census |
| [crates/squad-tui/src/help/content/panels.rs:138](crates/squad-tui/src/help/content/panels.rs:138) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/panels.rs:141](crates/squad-tui/src/help/content/panels.rs:141) | Ctrl+F searches loaded report text; End returns to live activity. |
| [crates/squad-tui/src/help/content/panels.rs:147](crates/squad-tui/src/help/content/panels.rs:147) | crosscheckreport |
| [crates/squad-tui/src/help/content/panels.rs:148](crates/squad-tui/src/help/content/panels.rs:148) | Crosscheck grid report |
| [crates/squad-tui/src/help/content/panels.rs:149](crates/squad-tui/src/help/content/panels.rs:149) | The grid records audited gaps, rulings and accepted risks. F5 expands cells; search the transcript to locate a cell. |
| [crates/squad-tui/src/help/content/panels.rs:155](crates/squad-tui/src/help/content/panels.rs:155) | /save |
| [crates/squad-tui/src/help/content/panels.rs:155](crates/squad-tui/src/help/content/panels.rs:155) | Save selected result |
| [crates/squad-tui/src/help/content/panels.rs:157](crates/squad-tui/src/help/content/panels.rs:157) | /export crosscheck |
| [crates/squad-tui/src/help/content/panels.rs:158](crates/squad-tui/src/help/content/panels.rs:158) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/panels.rs:161](crates/squad-tui/src/help/content/panels.rs:161) | Ctrl+F searches loaded report text; End returns to live activity. |
| [crates/squad-tui/src/help/content/panels.rs:167](crates/squad-tui/src/help/content/panels.rs:167) | surveyreport |
| [crates/squad-tui/src/help/content/panels.rs:168](crates/squad-tui/src/help/content/panels.rs:168) | Survey claim map report |
| [crates/squad-tui/src/help/content/panels.rs:169](crates/squad-tui/src/help/content/panels.rs:169) | The map compares claims and votes from independent answers. F7 expands detail; the report includes skipped work. |
| [crates/squad-tui/src/help/content/panels.rs:175](crates/squad-tui/src/help/content/panels.rs:175) | /save |
| [crates/squad-tui/src/help/content/panels.rs:175](crates/squad-tui/src/help/content/panels.rs:175) | Save selected result |
| [crates/squad-tui/src/help/content/panels.rs:177](crates/squad-tui/src/help/content/panels.rs:177) | /export survey |
| [crates/squad-tui/src/help/content/panels.rs:178](crates/squad-tui/src/help/content/panels.rs:178) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/panels.rs:181](crates/squad-tui/src/help/content/panels.rs:181) | Ctrl+F searches loaded report text; End returns to live activity. |
| [crates/squad-tui/src/help/content/panels.rs:187](crates/squad-tui/src/help/content/panels.rs:187) | probereport |
| [crates/squad-tui/src/help/content/panels.rs:188](crates/squad-tui/src/help/content/panels.rs:188) | Probe matrix and decision tree |
| [crates/squad-tui/src/help/content/panels.rs:189](crates/squad-tui/src/help/content/panels.rs:189) | Compare hypothesis predictions in the matrix and follow the decision tree. F7 toggles the matrix; scroll to inspect tree branches. |
| [crates/squad-tui/src/help/content/panels.rs:195](crates/squad-tui/src/help/content/panels.rs:195) | /save |
| [crates/squad-tui/src/help/content/panels.rs:195](crates/squad-tui/src/help/content/panels.rs:195) | Save selected result |
| [crates/squad-tui/src/help/content/panels.rs:197](crates/squad-tui/src/help/content/panels.rs:197) | /export probe |
| [crates/squad-tui/src/help/content/panels.rs:198](crates/squad-tui/src/help/content/panels.rs:198) | Export latest contest transcript and evidence for this mode |
| [crates/squad-tui/src/help/content/panels.rs:201](crates/squad-tui/src/help/content/panels.rs:201) | Ctrl+F searches loaded report text; End returns to live activity. |

### crates/squad-tui/src/help/content/room.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/content/room.rs:4](crates/squad-tui/src/help/content/room.rs:4) | composer |
| [crates/squad-tui/src/help/content/room.rs:5](crates/squad-tui/src/help/content/room.rs:5) | Room composer |
| [crates/squad-tui/src/help/content/room.rs:6](crates/squad-tui/src/help/content/room.rs:6) | Address members with @nick or @all, then write your message. Tab offers recipients, modes and commands. |
| [crates/squad-tui/src/help/content/room.rs:14](crates/squad-tui/src/help/content/room.rs:14) | /help |
| [crates/squad-tui/src/help/content/room.rs:14](crates/squad-tui/src/help/content/room.rs:14) | Open contextual help |
| [crates/squad-tui/src/help/content/room.rs:15](crates/squad-tui/src/help/content/room.rs:15) | Esc dismisses the outcome bar after overlays and active stop actions. |
| [crates/squad-tui/src/help/content/room.rs:20](crates/squad-tui/src/help/content/room.rs:20) | transcript |
| [crates/squad-tui/src/help/content/room.rs:21](crates/squad-tui/src/help/content/room.rs:21) | Transcript |
| [crates/squad-tui/src/help/content/room.rs:22](crates/squad-tui/src/help/content/room.rs:22) | F6 moves focus to the transcript. Up/Down selects a message. With no current message, Up starts at the latest and Down at the first. Select, copy, retry, regenerate or stop the focused reply. End returns live. |
| [crates/squad-tui/src/help/content/room.rs:31](crates/squad-tui/src/help/content/room.rs:31) | /help |
| [crates/squad-tui/src/help/content/room.rs:31](crates/squad-tui/src/help/content/room.rs:31) | Open contextual help |
| [crates/squad-tui/src/help/content/room.rs:37](crates/squad-tui/src/help/content/room.rs:37) | search |
| [crates/squad-tui/src/help/content/room.rs:38](crates/squad-tui/src/help/content/room.rs:38) | Transcript search |
| [crates/squad-tui/src/help/content/room.rs:39](crates/squad-tui/src/help/content/room.rs:39) | Ctrl+F searches loaded transcript text. Enter and Down advance; Up and Shift+Enter move to the previous match. |
| [crates/squad-tui/src/help/content/room.rs:47](crates/squad-tui/src/help/content/room.rs:47) | /help |
| [crates/squad-tui/src/help/content/room.rs:47](crates/squad-tui/src/help/content/room.rs:47) | Open contextual help |
| [crates/squad-tui/src/help/content/room.rs:53](crates/squad-tui/src/help/content/room.rs:53) | typeahead |
| [crates/squad-tui/src/help/content/room.rs:54](crates/squad-tui/src/help/content/room.rs:54) | Suggestions |
| [crates/squad-tui/src/help/content/room.rs:55](crates/squad-tui/src/help/content/room.rs:55) | Type @, $ or / to find recipients, modes or commands. Tab opens the starter menu; Enter accepts a selected suggestion. |
| [crates/squad-tui/src/help/content/room.rs:63](crates/squad-tui/src/help/content/room.rs:63) | /help |
| [crates/squad-tui/src/help/content/room.rs:63](crates/squad-tui/src/help/content/room.rs:63) | Open contextual help |
| [crates/squad-tui/src/help/content/room.rs:64](crates/squad-tui/src/help/content/room.rs:64) | Shift+Tab selects the previous suggestion. |
| [crates/squad-tui/src/help/content/room.rs:69](crates/squad-tui/src/help/content/room.rs:69) | confirm |
| [crates/squad-tui/src/help/content/room.rs:70](crates/squad-tui/src/help/content/room.rs:70) | Plan confirmation |
| [crates/squad-tui/src/help/content/room.rs:71](crates/squad-tui/src/help/content/room.rs:71) | Enter runs work inside your limit and never approves work above it. Above your limit, Enter goes back to edit the request; Y approves. Press y to approve or n (or q) to cancel. Esc keeps your draft. Review participants, work and estimated cost, plus the upper bound. Approval does not override the daily cap. |
| [crates/squad-tui/src/help/content/room.rs:77](crates/squad-tui/src/help/content/room.rs:77) | /help |
| [crates/squad-tui/src/help/content/room.rs:77](crates/squad-tui/src/help/content/room.rs:77) | Open contextual help |
| [crates/squad-tui/src/help/content/room.rs:83](crates/squad-tui/src/help/content/room.rs:83) | quit-confirm |
| [crates/squad-tui/src/help/content/room.rs:84](crates/squad-tui/src/help/content/room.rs:84) | Discard unsaved draft? |
| [crates/squad-tui/src/help/content/room.rs:85](crates/squad-tui/src/help/content/room.rs:85) | Keep editing is selected. Enter, Esc or n closes this choice and retains your text. In the room, only y discards the unsaved draft and quits Squad. During setup, the labelled q option discards setup; y has no effect. F1 or ? opens help without choosing either action; close help to return to the same choice. Saved results remain on disk. |
| [crates/squad-tui/src/help/content/room.rs:89](crates/squad-tui/src/help/content/room.rs:89) | Keep editing (default) |
| [crates/squad-tui/src/help/content/room.rs:93](crates/squad-tui/src/help/content/room.rs:93) | Keep editing |
| [crates/squad-tui/src/help/content/room.rs:97](crates/squad-tui/src/help/content/room.rs:97) | Keep editing |
| [crates/squad-tui/src/help/content/room.rs:101](crates/squad-tui/src/help/content/room.rs:101) | Room draft: discard and quit (setup uses q) |
| [crates/squad-tui/src/help/content/room.rs:105](crates/squad-tui/src/help/content/room.rs:105) | Help and return |
| [crates/squad-tui/src/help/content/room.rs:109](crates/squad-tui/src/help/content/room.rs:109) | Opening help never approves discarding a draft. |
| [crates/squad-tui/src/help/content/room.rs:114](crates/squad-tui/src/help/content/room.rs:114) | exportpath |
| [crates/squad-tui/src/help/content/room.rs:115](crates/squad-tui/src/help/content/room.rs:115) | Export destination |
| [crates/squad-tui/src/help/content/room.rs:116](crates/squad-tui/src/help/content/room.rs:116) | Choose a new filename with Tab if the path exists; for a path that is not writable, edit it to a writable directory. Enter writes; Esc cancels. |
| [crates/squad-tui/src/help/content/room.rs:121](crates/squad-tui/src/help/content/room.rs:121) | /help |
| [crates/squad-tui/src/help/content/room.rs:121](crates/squad-tui/src/help/content/room.rs:121) | Open contextual help |
| [crates/squad-tui/src/help/content/room.rs:123](crates/squad-tui/src/help/content/room.rs:123) | Target problem: no such contest or wrong mode? Esc to the composer, run the intended mode or correct its target, then retry. Targets are checked before the destination opens. |
| [crates/squad-tui/src/help/content/room.rs:124](crates/squad-tui/src/help/content/room.rs:124) | Bare /export debate targets the latest debate in this room; an explicit ID after the mode still works. No such contest means no destination editor. |
| [crates/squad-tui/src/help/content/room.rs:125](crates/squad-tui/src/help/content/room.rs:125) | Destination problem: path exists or not writable? Keep this editor open and change the path; Tab offers an unused filename after a collision. Existing files are never overwritten. |
| [crates/squad-tui/src/help/content/room.rs:126](crates/squad-tui/src/help/content/room.rs:126) | /export room exports the room transcript and evidence; /save saves a result artifact. |
| [crates/squad-tui/src/help/content/room.rs:132](crates/squad-tui/src/help/content/room.rs:132) | pick |
| [crates/squad-tui/src/help/content/room.rs:133](crates/squad-tui/src/help/content/room.rs:133) | Participant selection |
| [crates/squad-tui/src/help/content/room.rs:134](crates/squad-tui/src/help/content/room.rs:134) | Enter uses the suggested eligible participants shown on screen. To choose others, type the required @names and press Enter. Other room messages remain available while selection waits. |
| [crates/squad-tui/src/help/content/room.rs:138](crates/squad-tui/src/help/content/room.rs:138) | /help |
| [crates/squad-tui/src/help/content/room.rs:138](crates/squad-tui/src/help/content/room.rs:138) | Open contextual help |
| [crates/squad-tui/src/help/content/room.rs:144](crates/squad-tui/src/help/content/room.rs:144) | humanstep |
| [crates/squad-tui/src/help/content/room.rs:145](crates/squad-tui/src/help/content/room.rs:145) | Human review |
| [crates/squad-tui/src/help/content/room.rs:146](crates/squad-tui/src/help/content/room.rs:146) | The contest is waiting for your observation or decision. Read your pending question, answer example and the effect of /continue below. |
| [crates/squad-tui/src/help/content/room.rs:152](crates/squad-tui/src/help/content/room.rs:152) | /answer <your observation or decision> |
| [crates/squad-tui/src/help/content/room.rs:153](crates/squad-tui/src/help/content/room.rs:153) | Respond to the pending step using its example above |
| [crates/squad-tui/src/help/content/room.rs:156](crates/squad-tui/src/help/content/room.rs:156) | /continue |
| [crates/squad-tui/src/help/content/room.rs:157](crates/squad-tui/src/help/content/room.rs:157) | Advance the pending step; read its consequence above |
| [crates/squad-tui/src/help/content/room.rs:159](crates/squad-tui/src/help/content/room.rs:159) | /help |
| [crates/squad-tui/src/help/content/room.rs:159](crates/squad-tui/src/help/content/room.rs:159) | Open contextual help |
| [crates/squad-tui/src/help/content/room.rs:167](crates/squad-tui/src/help/content/room.rs:167) | commands |
| [crates/squad-tui/src/help/content/room.rs:168](crates/squad-tui/src/help/content/room.rs:168) | Commands |
| [crates/squad-tui/src/help/content/room.rs:169](crates/squad-tui/src/help/content/room.rs:169) | Supported room commands and their syntax |
| [crates/squad-tui/src/help/content/room.rs:178](crates/squad-tui/src/help/content/room.rs:178) | settings |
| [crates/squad-tui/src/help/content/room.rs:179](crates/squad-tui/src/help/content/room.rs:179) | Settings (/set) |
| [crates/squad-tui/src/help/content/room.rs:180](crates/squad-tui/src/help/content/room.rs:180) | Current room values, valid ranges and scope. Use /set NAME VALUE to change the next contest. |
| [crates/squad-tui/src/help/content/room.rs:189](crates/squad-tui/src/help/content/room.rs:189) | sessions |
| [crates/squad-tui/src/help/content/room.rs:190](crates/squad-tui/src/help/content/room.rs:190) | Sessions |
| [crates/squad-tui/src/help/content/room.rs:191](crates/squad-tui/src/help/content/room.rs:191) | List saved sessions with /sessions or Ctrl+P then Sessions. Up/Down selects; Enter switches. Press r to rename (Enter saves, Esc cancels; empty names are refused). Press d or Delete to delete: Keep is selected first. Conversation deletion keeps saved files; a separate option also removes session directory files. Exports elsewhere stay at their chosen paths. Daily spend is retained. Switch rooms before deleting the currently open session. Finish or /stop active work and cancel pending plans first. Drafts stay with their session while this app is open. Esc / q close without switching. |
| [crates/squad-tui/src/help/content/room.rs:193](crates/squad-tui/src/help/content/room.rs:193) | /sessions |
| [crates/squad-tui/src/help/content/room.rs:193](crates/squad-tui/src/help/content/room.rs:193) | List and switch sessions |
| [crates/squad-tui/src/help/content/room.rs:200](crates/squad-tui/src/help/content/room.rs:200) | guided-menus |
| [crates/squad-tui/src/help/content/room.rs:201](crates/squad-tui/src/help/content/room.rs:201) | Guided menus and expert mode |
| [crates/squad-tui/src/help/content/room.rs:202](crates/squad-tui/src/help/content/room.rs:202) | Choose Build a plan, Break something or Just chat. Arrows and Enter select; numbers and displayed letters choose directly. Enter the requested material, then choose everyone or type member names. Normal cost approval still applies. Esc goes back at each step, and opens plain chat at the first screen. After every contest, Now what? saves the result and offers follow-ups in fresh context. Its leave option returns to the start menu (guided) or prompt (expert). Ctrl+G controls both menu forms. |
| [crates/squad-tui/src/help/content/room.rs:204](crates/squad-tui/src/help/content/room.rs:204) | Enter |
| [crates/squad-tui/src/help/content/room.rs:204](crates/squad-tui/src/help/content/room.rs:204) | Choose / next / start |
| [crates/squad-tui/src/help/content/room.rs:205](crates/squad-tui/src/help/content/room.rs:205) | Esc |
| [crates/squad-tui/src/help/content/room.rs:205](crates/squad-tui/src/help/content/room.rs:205) | Back / plain chat |
| [crates/squad-tui/src/help/content/room.rs:206](crates/squad-tui/src/help/content/room.rs:206) | Ctrl+G |
| [crates/squad-tui/src/help/content/room.rs:206](crates/squad-tui/src/help/content/room.rs:206) | Toggle expert mode |
| [crates/squad-tui/src/help/content/room.rs:207](crates/squad-tui/src/help/content/room.rs:207) | Open help |
| [crates/squad-tui/src/help/content/room.rs:208](crates/squad-tui/src/help/content/room.rs:208) | Help outside text fields |
| [crates/squad-tui/src/help/content/room.rs:209](crates/squad-tui/src/help/content/room.rs:209) | Tab |
| [crates/squad-tui/src/help/content/room.rs:209](crates/squad-tui/src/help/content/room.rs:209) | Expand compact action menu |
| [crates/squad-tui/src/help/content/room.rs:210](crates/squad-tui/src/help/content/room.rs:210) | Quit root / back from submenu |
| [crates/squad-tui/src/help/content/room.rs:211](crates/squad-tui/src/help/content/room.rs:211) | Ctrl+C |
| [crates/squad-tui/src/help/content/room.rs:211](crates/squad-tui/src/help/content/room.rs:211) | Cancel work; otherwise quit |
| [crates/squad-tui/src/help/content/room.rs:214](crates/squad-tui/src/help/content/room.rs:214) | Every mode, grouped by purpose |
| [crates/squad-tui/src/help/content/room.rs:215](crates/squad-tui/src/help/content/room.rs:215) | normal prompt |
| [crates/squad-tui/src/help/content/room.rs:215](crates/squad-tui/src/help/content/room.rs:215) | Type @ for recipients |
| [crates/squad-tui/src/help/content/room.rs:216](crates/squad-tui/src/help/content/room.rs:216) | --expert / --guided |
| [crates/squad-tui/src/help/content/room.rs:216](crates/squad-tui/src/help/content/room.rs:216) | Override the saved menu preference |
| [crates/squad-tui/src/help/content/room.rs:219](crates/squad-tui/src/help/content/room.rs:219) | Now what? groups Keep going and Finish. Its displayed w choice writes or revises the PRD, with the original question, current plan and fixed, surviving or accepted findings in fresh context. The private session chain manifest survives quit and resume; new startup plans create separate chains. |
| [crates/squad-tui/src/help/content/room.rs:220](crates/squad-tui/src/help/content/room.rs:220) | $, @ and / switch to the normal prompt. Ctrl+P opens commands; F1 and ? open help and return to the same menu. Ctrl+G persists the preference. After three completed contests, the expert offer appears once; every answer dismisses it permanently. |
| [crates/squad-tui/src/help/content/room.rs:227](crates/squad-tui/src/help/content/room.rs:227) | admission-wait |
| [crates/squad-tui/src/help/content/room.rs:228](crates/squad-tui/src/help/content/room.rs:228) | Waiting for acknowledgement |
| [crates/squad-tui/src/help/content/room.rs:229](crates/squad-tui/src/help/content/room.rs:229) | Your request was sent and Squad is waiting for the room to acknowledge it. Keep waiting is the default. Approval and editing keys are paused so the request cannot be sent twice. Ctrl+C cancels the pending request and keeps this room open for its result and recovery choices. |
| [crates/squad-tui/src/help/content/room.rs:234](crates/squad-tui/src/help/content/room.rs:234) | Cancel pending request; keep the room open |
| [crates/squad-tui/src/help/content/room.rs:239](crates/squad-tui/src/help/content/room.rs:239) | If the room stops responding, quit and reopen the same session with squad -r. Inspect its history before sending again; do not assume an unacknowledged request was unbilled. |
| [crates/squad-tui/src/help/content/room.rs:246](crates/squad-tui/src/help/content/room.rs:246) | read-result |
| [crates/squad-tui/src/help/content/room.rs:247](crates/squad-tui/src/help/content/room.rs:247) | Read the result |
| [crates/squad-tui/src/help/content/room.rs:248](crates/squad-tui/src/help/content/room.rs:248) | You are reading the retained result inside its action menu. Up/Down or j and k scroll one line; PageUp/PageDown move one page; Home or g goes to the start, End or G to the end. The footer shows position and the end of the document. Technical run details are hidden initially; use the details toggle to read identifiers, provenance and export commands. Toggle back to restore your result position. Esc from details returns to the result; Esc or v from the result returns to the same options. q leaves the result for the start menu or room. Ctrl+C exits Squad. |
| [crates/squad-tui/src/help/content/room.rs:251](crates/squad-tui/src/help/content/room.rs:251) | Read earlier lines |
| [crates/squad-tui/src/help/content/room.rs:252](crates/squad-tui/src/help/content/room.rs:252) | Down |
| [crates/squad-tui/src/help/content/room.rs:252](crates/squad-tui/src/help/content/room.rs:252) | Read later lines |
| [crates/squad-tui/src/help/content/room.rs:253](crates/squad-tui/src/help/content/room.rs:253) | PgUp |
| [crates/squad-tui/src/help/content/room.rs:253](crates/squad-tui/src/help/content/room.rs:253) | Read the previous page |
| [crates/squad-tui/src/help/content/room.rs:254](crates/squad-tui/src/help/content/room.rs:254) | PgDn |
| [crates/squad-tui/src/help/content/room.rs:254](crates/squad-tui/src/help/content/room.rs:254) | Read the next page |
| [crates/squad-tui/src/help/content/room.rs:255](crates/squad-tui/src/help/content/room.rs:255) | Home |
| [crates/squad-tui/src/help/content/room.rs:255](crates/squad-tui/src/help/content/room.rs:255) | Start of document (also g) |
| [crates/squad-tui/src/help/content/room.rs:256](crates/squad-tui/src/help/content/room.rs:256) | Start of document |
| [crates/squad-tui/src/help/content/room.rs:257](crates/squad-tui/src/help/content/room.rs:257) | End |
| [crates/squad-tui/src/help/content/room.rs:257](crates/squad-tui/src/help/content/room.rs:257) | End of document (also G) |
| [crates/squad-tui/src/help/content/room.rs:258](crates/squad-tui/src/help/content/room.rs:258) | End of document |
| [crates/squad-tui/src/help/content/room.rs:259](crates/squad-tui/src/help/content/room.rs:259) | Esc |
| [crates/squad-tui/src/help/content/room.rs:259](crates/squad-tui/src/help/content/room.rs:259) | Back to result options |
| [crates/squad-tui/src/help/content/room.rs:260](crates/squad-tui/src/help/content/room.rs:260) | Help |
| [crates/squad-tui/src/help/content/room.rs:261](crates/squad-tui/src/help/content/room.rs:261) | Ctrl+C |
| [crates/squad-tui/src/help/content/room.rs:261](crates/squad-tui/src/help/content/room.rs:261) | Exit Squad |
| [crates/squad-tui/src/help/content/room.rs:265](crates/squad-tui/src/help/content/room.rs:265) | The saved file and exports retain the complete result and technical details. The details toggle only changes this reader and never starts provider work. |
| [crates/squad-tui/src/help/content/room.rs:266](crates/squad-tui/src/help/content/room.rs:266) | If no readable result is retained, return with Esc and inspect its failure or save/export options. Reading and opening help never starts another contest. |
| [crates/squad-tui/src/help/content/room.rs:273](crates/squad-tui/src/help/content/room.rs:273) | theme-picker |
| [crates/squad-tui/src/help/content/room.rs:274](crates/squad-tui/src/help/content/room.rs:274) | Choose a theme |
| [crates/squad-tui/src/help/content/room.rs:275](crates/squad-tui/src/help/content/room.rs:275) | Choose how the room looks. Up/Down previews the highlighted theme. Enter keeps it; Esc restores the previous theme. Close help to return to the same preview and selection. Ctrl+C exits Squad. |
| [crates/squad-tui/src/help/content/room.rs:277](crates/squad-tui/src/help/content/room.rs:277) | Preview the previous theme |
| [crates/squad-tui/src/help/content/room.rs:278](crates/squad-tui/src/help/content/room.rs:278) | Down |
| [crates/squad-tui/src/help/content/room.rs:278](crates/squad-tui/src/help/content/room.rs:278) | Preview the next theme |
| [crates/squad-tui/src/help/content/room.rs:279](crates/squad-tui/src/help/content/room.rs:279) | Enter |
| [crates/squad-tui/src/help/content/room.rs:279](crates/squad-tui/src/help/content/room.rs:279) | Keep the previewed theme |
| [crates/squad-tui/src/help/content/room.rs:280](crates/squad-tui/src/help/content/room.rs:280) | Esc |
| [crates/squad-tui/src/help/content/room.rs:280](crates/squad-tui/src/help/content/room.rs:280) | Restore the previous theme |
| [crates/squad-tui/src/help/content/room.rs:281](crates/squad-tui/src/help/content/room.rs:281) | Help |
| [crates/squad-tui/src/help/content/room.rs:282](crates/squad-tui/src/help/content/room.rs:282) | Ctrl+C |
| [crates/squad-tui/src/help/content/room.rs:282](crates/squad-tui/src/help/content/room.rs:282) | Exit Squad |
| [crates/squad-tui/src/help/content/room.rs:284](crates/squad-tui/src/help/content/room.rs:284) | /theme |
| [crates/squad-tui/src/help/content/room.rs:284](crates/squad-tui/src/help/content/room.rs:284) | Open theme selection |
| [crates/squad-tui/src/help/content/room.rs:286](crates/squad-tui/src/help/content/room.rs:286) | If a custom theme cannot load, choose a built-in theme or Esc to restore the previous one. Repair the custom theme file before trying it again. |
| [crates/squad-tui/src/help/content/room.rs:293](crates/squad-tui/src/help/content/room.rs:293) | status-details |
| [crates/squad-tui/src/help/content/room.rs:294](crates/squad-tui/src/help/content/room.rs:294) | Status details |
| [crates/squad-tui/src/help/content/room.rs:295](crates/squad-tui/src/help/content/room.rs:295) | Read the current session, saved material and call status. Up/Down and PgUp/PgDn scroll the details. Esc closes the details and returns to the room; help closes back to the same status and scroll position. No work starts here. |
| [crates/squad-tui/src/help/content/room.rs:297](crates/squad-tui/src/help/content/room.rs:297) | Scroll up |
| [crates/squad-tui/src/help/content/room.rs:298](crates/squad-tui/src/help/content/room.rs:298) | Down |
| [crates/squad-tui/src/help/content/room.rs:298](crates/squad-tui/src/help/content/room.rs:298) | Scroll down |
| [crates/squad-tui/src/help/content/room.rs:299](crates/squad-tui/src/help/content/room.rs:299) | PgUp |
| [crates/squad-tui/src/help/content/room.rs:299](crates/squad-tui/src/help/content/room.rs:299) | Previous page |
| [crates/squad-tui/src/help/content/room.rs:300](crates/squad-tui/src/help/content/room.rs:300) | PgDn |
| [crates/squad-tui/src/help/content/room.rs:300](crates/squad-tui/src/help/content/room.rs:300) | Next page |
| [crates/squad-tui/src/help/content/room.rs:301](crates/squad-tui/src/help/content/room.rs:301) | Esc |
| [crates/squad-tui/src/help/content/room.rs:301](crates/squad-tui/src/help/content/room.rs:301) | Close details |
| [crates/squad-tui/src/help/content/room.rs:302](crates/squad-tui/src/help/content/room.rs:302) | Help |
| [crates/squad-tui/src/help/content/room.rs:306](crates/squad-tui/src/help/content/room.rs:306) | If work failed, read its cause and use the offered recovery choices after closing this view. For a missing result, return to the room and select its saved result. Opening these details never retries a call. |
| [crates/squad-tui/src/help/content/room.rs:313](crates/squad-tui/src/help/content/room.rs:313) | patch_running |
| [crates/squad-tui/src/help/content/room.rs:314](crates/squad-tui/src/help/content/room.rs:314) | Patch in progress |
| [crates/squad-tui/src/help/content/room.rs:315](crates/squad-tui/src/help/content/room.rs:315) | A member is revising the saved plan against the finding ledger, recording which findings are fixed or accepted. A reply usually takes seconds to a few minutes; the room shows elapsed time and provider retries. Wait for the patched plan and its next-step menu. |
| [crates/squad-tui/src/help/content/room.rs:317](crates/squad-tui/src/help/content/room.rs:317) | Enter |
| [crates/squad-tui/src/help/content/room.rs:317](crates/squad-tui/src/help/content/room.rs:317) | Keep waiting |
| [crates/squad-tui/src/help/content/room.rs:318](crates/squad-tui/src/help/content/room.rs:318) | Esc |
| [crates/squad-tui/src/help/content/room.rs:318](crates/squad-tui/src/help/content/room.rs:318) | Stop active work |
| [crates/squad-tui/src/help/content/room.rs:319](crates/squad-tui/src/help/content/room.rs:319) | Help |
| [crates/squad-tui/src/help/content/room.rs:320](crates/squad-tui/src/help/content/room.rs:320) | Ctrl+C |
| [crates/squad-tui/src/help/content/room.rs:320](crates/squad-tui/src/help/content/room.rs:320) | Cancel active work |
| [crates/squad-tui/src/help/content/room.rs:322](crates/squad-tui/src/help/content/room.rs:322) | /stop |
| [crates/squad-tui/src/help/content/room.rs:322](crates/squad-tui/src/help/content/room.rs:322) | Stop the patch |
| [crates/squad-tui/src/help/content/room.rs:324](crates/squad-tui/src/help/content/room.rs:324) | You can read earlier replies while the patch runs. Completed evidence remains saved if you stop. |
| [crates/squad-tui/src/help/content/room.rs:331](crates/squad-tui/src/help/content/room.rs:331) | free-quota |
| [crates/squad-tui/src/help/content/room.rs:332](crates/squad-tui/src/help/content/room.rs:332) | Account free quota exhausted |
| [crates/squad-tui/src/help/content/room.rs:333](crates/squad-tui/src/help/content/room.rs:333) | The account free quota is exhausted until the displayed reset. Your saved session and any paid quote are kept while you read help. Close help before choosing an action. |
| [crates/squad-tui/src/help/content/room.rs:336](crates/squad-tui/src/help/content/room.rs:336) | Enter |
| [crates/squad-tui/src/help/content/room.rs:337](crates/squad-tui/src/help/content/room.rs:337) | When idle: exit now; wait and resume the saved session later |
| [crates/squad-tui/src/help/content/room.rs:341](crates/squad-tui/src/help/content/room.rs:341) | Review paid switching; requests a quote without approval |
| [crates/squad-tui/src/help/content/room.rs:345](crates/squad-tui/src/help/content/room.rs:345) | Approve only the exact displayed paid quote, when available |
| [crates/squad-tui/src/help/content/room.rs:348](crates/squad-tui/src/help/content/room.rs:348) | Esc |
| [crates/squad-tui/src/help/content/room.rs:349](crates/squad-tui/src/help/content/room.rs:349) | Close help; on the quota screen stay without quitting |
| [crates/squad-tui/src/help/content/room.rs:353](crates/squad-tui/src/help/content/room.rs:353) | Quit when idle; cancel active work first and keep the room open |
| [crates/squad-tui/src/help/content/room.rs:356](crates/squad-tui/src/help/content/room.rs:356) | Ctrl+C |
| [crates/squad-tui/src/help/content/room.rs:357](crates/squad-tui/src/help/content/room.rs:357) | Quit when idle; cancel active work first and keep the room open |
| [crates/squad-tui/src/help/content/room.rs:359](crates/squad-tui/src/help/content/room.rs:359) | Open or close quota help |
| [crates/squad-tui/src/help/content/room.rs:363](crates/squad-tui/src/help/content/room.rs:363) | If work is still active, Enter also cancels it first and keeps the room open. Unsaved text uses the normal discard confirmation. |
| [crates/squad-tui/src/help/content/room.rs:364](crates/squad-tui/src/help/content/room.rs:364) | Reviewing a quote does not spend money. Paid approval is checked against that exact quote and the spending cap. |
| [crates/squad-tui/src/help/content/room.rs:365](crates/squad-tui/src/help/content/room.rs:365) | Esc never quits, changes the saved session, or approves paid switching. |

### crates/squad-tui/src/help/content/startup.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/content/startup.rs:4](crates/squad-tui/src/help/content/startup.rs:4) | startup |
| [crates/squad-tui/src/help/content/startup.rs:5](crates/squad-tui/src/help/content/startup.rs:5) | Startup checklist |
| [crates/squad-tui/src/help/content/startup.rs:6](crates/squad-tui/src/help/content/startup.rs:6) | Squad asks every model for a short reply (/ping) before the room opens. Retry with r, continue without failed members with c when allowed, or quit with q. Rate limits can be temporary: follow the provider retry time before trying again. A model OpenRouter no longer has needs a replacement from squad setup. Free models are limited and unreliable; FREE marks them and PAID marks models that cost money. Ctrl+C exits. |
| [crates/squad-tui/src/help/content/startup.rs:12](crates/squad-tui/src/help/content/startup.rs:12) | After quitting, run squad setup to change unavailable models or replace the key. |
| [crates/squad-tui/src/help/content/startup.rs:17](crates/squad-tui/src/help/content/startup.rs:17) | missingkey |
| [crates/squad-tui/src/help/content/startup.rs:18](crates/squad-tui/src/help/content/startup.rs:18) | Missing API key |
| [crates/squad-tui/src/help/content/startup.rs:19](crates/squad-tui/src/help/content/startup.rs:19) | Set OPENROUTER_API_KEY in the selected environment file or process environment, then restart. Run squad doctor to check configuration. |
| [crates/squad-tui/src/help/content/startup.rs:30](crates/squad-tui/src/help/content/startup.rs:30) | toosmall |
| [crates/squad-tui/src/help/content/startup.rs:31](crates/squad-tui/src/help/content/startup.rs:31) | Terminal too small |
| [crates/squad-tui/src/help/content/startup.rs:32](crates/squad-tui/src/help/content/startup.rs:32) | Resize to at least 80 columns and 24 rows. Your draft and room activity are preserved. |
| [crates/squad-tui/src/help/content/startup.rs:43](crates/squad-tui/src/help/content/startup.rs:43) | roomlocked |
| [crates/squad-tui/src/help/content/startup.rs:44](crates/squad-tui/src/help/content/startup.rs:44) | Room already open |
| [crates/squad-tui/src/help/content/startup.rs:45](crates/squad-tui/src/help/content/startup.rs:45) | A second process owns this room. Close that process before reopening; do not delete its lock while it runs. |
| [crates/squad-tui/src/help/content/startup.rs:50](crates/squad-tui/src/help/content/startup.rs:50) | Run squad doctor to inspect room configuration. |
| [crates/squad-tui/src/help/content/startup.rs:56](crates/squad-tui/src/help/content/startup.rs:56) | setup-key |
| [crates/squad-tui/src/help/content/startup.rs:57](crates/squad-tui/src/help/content/startup.rs:57) | OpenRouter key |
| [crates/squad-tui/src/help/content/startup.rs:58](crates/squad-tui/src/help/content/startup.rs:58) | One OpenRouter key runs free and paid models. Creating a key is free. Paste your key privately; Enter validates. Alt+o opens the key page; all unmodified printable characters enter text; Esc opens Quit setup choices; Enter keeps editing. F1 opens help; ? is typed literally. |
| [crates/squad-tui/src/help/content/startup.rs:63](crates/squad-tui/src/help/content/startup.rs:63) | squad setup |
| [crates/squad-tui/src/help/content/startup.rs:63](crates/squad-tui/src/help/content/startup.rs:63) | Open guided setup |
| [crates/squad-tui/src/help/content/startup.rs:65](crates/squad-tui/src/help/content/startup.rs:65) | No key is saved until you confirm the roster. It is then saved in your settings file, readable only by you. |
| [crates/squad-tui/src/help/content/startup.rs:71](crates/squad-tui/src/help/content/startup.rs:71) | models |
| [crates/squad-tui/src/help/content/startup.rs:72](crates/squad-tui/src/help/content/startup.rs:72) | Choose models |
| [crates/squad-tui/src/help/content/startup.rs:73](crates/squad-tui/src/help/content/startup.rs:73) | /models chooses 1–12 members. Arrows or j and k move; Space ticks; f selects working free models. Enter saves; r retries; Esc or q goes back. Proven passed recorded ballot, attack, ruling and revision checks; ready passed your recent ballot check. FREE models cost nothing but can be slow or unreliable. PAID models spend your OpenRouter credits and need credits to be ticked. Paid scans need approval. The highlighted row shows the full OpenRouter ID and any failure. |
| [crates/squad-tui/src/help/content/startup.rs:79](crates/squad-tui/src/help/content/startup.rs:79) | /models |
| [crates/squad-tui/src/help/content/startup.rs:79](crates/squad-tui/src/help/content/startup.rs:79) | Choose models |
| [crates/squad-tui/src/help/content/startup.rs:80](crates/squad-tui/src/help/content/startup.rs:80) | /ping |
| [crates/squad-tui/src/help/content/startup.rs:80](crates/squad-tui/src/help/content/startup.rs:80) | Check model reachability |
| [crates/squad-tui/src/help/content/startup.rs:83](crates/squad-tui/src/help/content/startup.rs:83) | A rate limit means busy, not broken. Wait and retry. |
| [crates/squad-tui/src/help/content/startup.rs:84](crates/squad-tui/src/help/content/startup.rs:84) | If no model answers, r tries again and Esc goes back to change the key. |
| [crates/squad-tui/src/help/content/startup.rs:85](crates/squad-tui/src/help/content/startup.rs:85) | For an OpenRouter ID not listed here, set SQUAD_MODEL_<NICK>=<OpenRouter model ID> in your selected settings file and restart. An explicit roster contains only the members you list. |
| [crates/squad-tui/src/help/content/startup.rs:92](crates/squad-tui/src/help/content/startup.rs:92) | ping |
| [crates/squad-tui/src/help/content/startup.rs:93](crates/squad-tui/src/help/content/startup.rs:93) | Model reachability |
| [crates/squad-tui/src/help/content/startup.rs:94](crates/squad-tui/src/help/content/startup.rs:94) | /ping shows whether every member and the judge can answer. Recent passes are cached for 15 minutes by default. Rate limited means busy; retry later. Paid checks use the ordinary daily budget. Esc closes the table. |
| [crates/squad-tui/src/help/content/startup.rs:99](crates/squad-tui/src/help/content/startup.rs:99) | /ping |
| [crates/squad-tui/src/help/content/startup.rs:99](crates/squad-tui/src/help/content/startup.rs:99) | Check the room models |
| [crates/squad-tui/src/help/content/startup.rs:101](crates/squad-tui/src/help/content/startup.rs:101) | squad doctor checks configuration offline. squad doctor --online reads catalog and key status without billed model probes. Use /ping for reachability checks; --no-ping skips startup checks and --ping forces fresh startup requests. |
| [crates/squad-tui/src/help/content/startup.rs:108](crates/squad-tui/src/help/content/startup.rs:108) | scan-approval |
| [crates/squad-tui/src/help/content/startup.rs:109](crates/squad-tui/src/help/content/startup.rs:109) | Approve a model scan |
| [crates/squad-tui/src/help/content/startup.rs:110](crates/squad-tui/src/help/content/startup.rs:110) | f scans free candidates with no paid budget. a includes the paid defaults and authorizes tiny billed checks against your configured daily cap. No paid model is called before approval. Esc and q return to the key; ? closes help. |
| [crates/squad-tui/src/help/content/startup.rs:112](crates/squad-tui/src/help/content/startup.rs:112) | Scan free models |
| [crates/squad-tui/src/help/content/startup.rs:113](crates/squad-tui/src/help/content/startup.rs:113) | Approve paid checks |
| [crates/squad-tui/src/help/content/startup.rs:114](crates/squad-tui/src/help/content/startup.rs:114) | Esc |
| [crates/squad-tui/src/help/content/startup.rs:114](crates/squad-tui/src/help/content/startup.rs:114) | Back to key |
| [crates/squad-tui/src/help/content/startup.rs:115](crates/squad-tui/src/help/content/startup.rs:115) | Back to key |
| [crates/squad-tui/src/help/content/startup.rs:116](crates/squad-tui/src/help/content/startup.rs:116) | Help |
| [crates/squad-tui/src/help/content/startup.rs:119](crates/squad-tui/src/help/content/startup.rs:119) | Free-tier keys skip this choice and check only free candidates. |
| [crates/squad-tui/src/help/content/startup.rs:125](crates/squad-tui/src/help/content/startup.rs:125) | model-scan |
| [crates/squad-tui/src/help/content/startup.rs:126](crates/squad-tui/src/help/content/startup.rs:126) | Checking the models |
| [crates/squad-tui/src/help/content/startup.rs:127](crates/squad-tui/src/help/content/startup.rs:127) | Squad is checking which models can answer and follow the contest format. Keep waiting is the default. Results lead to model selection or the room. Ctrl+C stops the check. Help never approves paid checks or starts another scan. |
| [crates/squad-tui/src/help/content/startup.rs:134](crates/squad-tui/src/help/content/startup.rs:134) | A failed check is explained in the results. Choose a working model or retry after its reported problem is repaired. Esc closes help; during setup, Esc or q outside help cancels the check and returns to the prior step without saving. |
| [crates/squad-tui/src/help/content/startup.rs:140](crates/squad-tui/src/help/content/startup.rs:140) | key-check |
| [crates/squad-tui/src/help/content/startup.rs:141](crates/squad-tui/src/help/content/startup.rs:141) | Checking your key |
| [crates/squad-tui/src/help/content/startup.rs:142](crates/squad-tui/src/help/content/startup.rs:142) | Squad is checking the key with the configured provider. Keep waiting is the default. A successful check leads to scan choices; a failed check returns to key entry with its cause. Esc or Ctrl+C cancels the check and returns to key entry without saving. |
| [crates/squad-tui/src/help/content/startup.rs:149](crates/squad-tui/src/help/content/startup.rs:149) | Close help with Esc to return to the check. If the provider is unreachable, check connectivity with squad doctor --online after quitting, then retry setup. |
| [crates/squad-tui/src/help/content/startup.rs:156](crates/squad-tui/src/help/content/startup.rs:156) | catalog-wait |
| [crates/squad-tui/src/help/content/startup.rs:157](crates/squad-tui/src/help/content/startup.rs:157) | Reading model information |
| [crates/squad-tui/src/help/content/startup.rs:158](crates/squad-tui/src/help/content/startup.rs:158) | Squad is reading model descriptions or prices. Keep waiting is the default. These requests do not generate model replies or approve a paid scan. The current operation and its result appear above. Esc, q or Ctrl+C outside help cancels the lookup. Setup returns to key entry or keeps the model picker; no settings are saved. |
| [crates/squad-tui/src/help/content/startup.rs:165](crates/squad-tui/src/help/content/startup.rs:165) | If the catalog is unreachable, the next step explains whether an included list or missing price estimate was used. Close help to continue. Never assume a failed price lookup makes a paid model free. |
| [crates/squad-tui/src/help/content/startup.rs:172](crates/squad-tui/src/help/content/startup.rs:172) | account-credits |
| [crates/squad-tui/src/help/content/startup.rs:173](crates/squad-tui/src/help/content/startup.rs:173) | Account credits |
| [crates/squad-tui/src/help/content/startup.rs:174](crates/squad-tui/src/help/content/startup.rs:174) | A selected model needs account credits. This screen only shows the OpenRouter credits link; it does not make a payment or start another check. Enter or Esc returns to the recovery options. q also returns to the recovery options; Ctrl+C exits when no work is running. |
| [crates/squad-tui/src/help/content/startup.rs:176](crates/squad-tui/src/help/content/startup.rs:176) | Enter |
| [crates/squad-tui/src/help/content/startup.rs:176](crates/squad-tui/src/help/content/startup.rs:176) | Back to recovery options |
| [crates/squad-tui/src/help/content/startup.rs:177](crates/squad-tui/src/help/content/startup.rs:177) | Esc |
| [crates/squad-tui/src/help/content/startup.rs:177](crates/squad-tui/src/help/content/startup.rs:177) | Back to recovery options |
| [crates/squad-tui/src/help/content/startup.rs:178](crates/squad-tui/src/help/content/startup.rs:178) | Back to recovery options |
| [crates/squad-tui/src/help/content/startup.rs:179](crates/squad-tui/src/help/content/startup.rs:179) | Help |
| [crates/squad-tui/src/help/content/startup.rs:180](crates/squad-tui/src/help/content/startup.rs:180) | Ctrl+C |
| [crates/squad-tui/src/help/content/startup.rs:180](crates/squad-tui/src/help/content/startup.rs:180) | Exit |
| [crates/squad-tui/src/help/content/startup.rs:184](crates/squad-tui/src/help/content/startup.rs:184) | After adding credits in your browser, return to the recovery options and retry. You can choose different models instead of adding credits. |
| [crates/squad-tui/src/help/content/startup.rs:191](crates/squad-tui/src/help/content/startup.rs:191) | contest-readiness |
| [crates/squad-tui/src/help/content/startup.rs:192](crates/squad-tui/src/help/content/startup.rs:192) | Models are not ready for this contest |
| [crates/squad-tui/src/help/content/startup.rs:193](crates/squad-tui/src/help/content/startup.rs:193) | Some chosen models did not pass the contest checks. s swaps them for ready models and is the initial default; r runs anyway; c, q or Esc cancels. Arrows change the choice and Enter chooses it. Running anyway can stall or end early. Normal budget checks still apply. Ctrl+C exits. |
| [crates/squad-tui/src/help/content/startup.rs:195](crates/squad-tui/src/help/content/startup.rs:195) | Previous choice |
| [crates/squad-tui/src/help/content/startup.rs:196](crates/squad-tui/src/help/content/startup.rs:196) | Down |
| [crates/squad-tui/src/help/content/startup.rs:196](crates/squad-tui/src/help/content/startup.rs:196) | Next choice |
| [crates/squad-tui/src/help/content/startup.rs:197](crates/squad-tui/src/help/content/startup.rs:197) | Enter |
| [crates/squad-tui/src/help/content/startup.rs:197](crates/squad-tui/src/help/content/startup.rs:197) | Choose the highlighted option |
| [crates/squad-tui/src/help/content/startup.rs:198](crates/squad-tui/src/help/content/startup.rs:198) | Esc |
| [crates/squad-tui/src/help/content/startup.rs:198](crates/squad-tui/src/help/content/startup.rs:198) | Cancel this contest request |
| [crates/squad-tui/src/help/content/startup.rs:199](crates/squad-tui/src/help/content/startup.rs:199) | Help |
| [crates/squad-tui/src/help/content/startup.rs:200](crates/squad-tui/src/help/content/startup.rs:200) | Ctrl+C |
| [crates/squad-tui/src/help/content/startup.rs:200](crates/squad-tui/src/help/content/startup.rs:200) | Exit Squad |
| [crates/squad-tui/src/help/content/startup.rs:204](crates/squad-tui/src/help/content/startup.rs:204) | If there are too few ready replacements, Swap opens model selection. Cancel keeps the request from being sent. Recheck or replace the affected models before starting again. Opening help never chooses Run anyway. |

### crates/squad-tui/src/help/costs.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/costs.rs:9](crates/squad-tui/src/help/costs.rs:9) | $2.778–$2.845 |
| [crates/squad-tui/src/help/costs.rs:10](crates/squad-tui/src/help/costs.rs:10) | $1.707–$1.784 |
| [crates/squad-tui/src/help/costs.rs:11](crates/squad-tui/src/help/costs.rs:11) | $0.897–$0.971 |
| [crates/squad-tui/src/help/costs.rs:12](crates/squad-tui/src/help/costs.rs:12) | $2.243–$2.418 |
| [crates/squad-tui/src/help/costs.rs:13](crates/squad-tui/src/help/costs.rs:13) | $2.516–$2.542 |
| [crates/squad-tui/src/help/costs.rs:14](crates/squad-tui/src/help/costs.rs:14) | $1.500–$1.715 |
| [crates/squad-tui/src/help/costs.rs:15](crates/squad-tui/src/help/costs.rs:15) | $0.854–$0.961 |
| [crates/squad-tui/src/help/costs.rs:16](crates/squad-tui/src/help/costs.rs:16) | $0.441333 |
| [crates/squad-tui/src/help/costs.rs:17](crates/squad-tui/src/help/costs.rs:17) | $0.471815 |
| [crates/squad-tui/src/help/costs.rs:18](crates/squad-tui/src/help/costs.rs:18) | $0.443567 |
| [crates/squad-tui/src/help/costs.rs:19](crates/squad-tui/src/help/costs.rs:19) | $2.022003 |
| [crates/squad-tui/src/help/costs.rs:20](crates/squad-tui/src/help/costs.rs:20) | $1.765600 |
| [crates/squad-tui/src/help/costs.rs:21](crates/squad-tui/src/help/costs.rs:21) | $0.420513 |
| [crates/squad-tui/src/help/costs.rs:22](crates/squad-tui/src/help/costs.rs:22) | $1.357046 |
| [crates/squad-tui/src/help/costs.rs:23](crates/squad-tui/src/help/costs.rs:23) | $0.356130 |
| [crates/squad-tui/src/help/costs.rs:24](crates/squad-tui/src/help/costs.rs:24) | $0.155734 |
| [crates/squad-tui/src/help/costs.rs:25](crates/squad-tui/src/help/costs.rs:25) | $0.552148 |
| [crates/squad-tui/src/help/costs.rs:26](crates/squad-tui/src/help/costs.rs:26) | $2.146136 |
| [crates/squad-tui/src/help/costs.rs:40](crates/squad-tui/src/help/costs.rs:40) | Paid models: no measured total in the cost study. |
| [crates/squad-tui/src/help/costs.rs:41](crates/squad-tui/src/help/costs.rs:41) | Paid models: historical six-member study {amount} per run (cost study). |
| [crates/squad-tui/src/help/costs.rs:44](crates/squad-tui/src/help/costs.rs:44) | Cost before you start\n{paid}\nFree models: no measured run totals in that study. A paid judge or rewriter can still add cost.\nThese are historical observations, not current prices or limits. Review the current model and cost preview before approving.\nExpected cost is a forecast; the upper bound includes retries. The daily cap still applies after approval.\nIf this went wrong\nKeep your draft. Read the refusal before changing participants or models. Wait while other work runs; after a failed contest, start again from its example. Reply retry does not restart a contest.\nRelated: /help error · /help participants · /help commands |

### crates/squad-tui/src/help/details.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/details.rs:17](crates/squad-tui/src/help/details.rs:17) | detail/{}/{} |
| [crates/squad-tui/src/help/details.rs:18](crates/squad-tui/src/help/details.rs:18) | The challenge disproved this attack. Review its ruling before removing the risk. |
| [crates/squad-tui/src/help/details.rs:18](crates/squad-tui/src/help/details.rs:18) | This attack is disputed. Compare the attack, challenge and ruling before accepting its risk. |
| [crates/squad-tui/src/help/details.rs:18](crates/squad-tui/src/help/details.rs:18) | This attack still stands after review. Patch the plan or explicitly accept the risk. |
| [crates/squad-tui/src/help/details.rs:18](crates/squad-tui/src/help/details.rs:18) | No usable challenge arrived. This is not proof that the attack is correct; inspect its evidence. |
| [crates/squad-tui/src/help/details.rs:19](crates/squad-tui/src/help/details.rs:19) | No usable ruling arrived. The finding was retained as unruled, rather than silently discarded. Review its evidence before patching. |
| [crates/squad-tui/src/help/details.rs:19](crates/squad-tui/src/help/details.rs:19) | This concern survived review. Read its supporting evidence before patching or accepting the risk. |
| [crates/squad-tui/src/help/details.rs:19](crates/squad-tui/src/help/details.rs:19) | This challenge lost strength under review. Keep the remaining concern visible when patching. |
| [crates/squad-tui/src/help/details.rs:20](crates/squad-tui/src/help/details.rs:20) | The preview was approved. Follow progress; /stop stops active work. |
| [crates/squad-tui/src/help/details.rs:20](crates/squad-tui/src/help/details.rs:20) | This work was cancelled. Recall or edit the original message to start again. A cancelled reply cannot use retry. |
| [crates/squad-tui/src/help/details.rs:20](crates/squad-tui/src/help/details.rs:20) | The preview expired before starting. Submit the draft again for a fresh preview. |
| [crates/squad-tui/src/help/details.rs:20](crates/squad-tui/src/help/details.rs:20) | The plan was refused. Read the specific refusal and correct it before submitting again. |
| [crates/squad-tui/src/help/details.rs:21](crates/squad-tui/src/help/details.rs:21) | This participant missed the response deadline. Remaining work may continue. Check the final outcome before starting again. |
| [crates/squad-tui/src/help/details.rs:21](crates/squad-tui/src/help/details.rs:21) | This participant reported a problem. Read its diagnostic before choosing another model or retrying a failed ordinary reply. |
| [crates/squad-tui/src/help/details.rs:22](crates/squad-tui/src/help/details.rs:22) | This cause still fits the observations. Run the next proposed test and report what you observe. |
| [crates/squad-tui/src/help/details.rs:22](crates/squad-tui/src/help/details.rs:22) | The observations ruled this cause out. Keep the observation as evidence; do not retest without new information. |
| [crates/squad-tui/src/help/details.rs:23](crates/squad-tui/src/help/details.rs:23) | The model finished its reply normally. Read it before quoting or asking a follow-up. |
| [crates/squad-tui/src/help/details.rs:23](crates/squad-tui/src/help/details.rs:23) | The reply reached its output limit and may be incomplete. Ask for a shorter answer or a focused continuation. |
| [crates/squad-tui/src/help/details.rs:23](crates/squad-tui/src/help/details.rs:23) | The provider filtered this reply. Rephrase the request or choose a suitable model; retrying unchanged may give the same result. |
| [crates/squad-tui/src/help/details.rs:24](crates/squad-tui/src/help/details.rs:24) | This member is ready. Address it by name or choose it for a task. |
| [crates/squad-tui/src/help/details.rs:24](crates/squad-tui/src/help/details.rs:24) | This member is preparing a reply. Wait or stop the active work if it is no longer needed. |
| [crates/squad-tui/src/help/details.rs:24](crates/squad-tui/src/help/details.rs:24) | This member is sending its reply. Read incoming text or stop active work. |
| [crates/squad-tui/src/help/details.rs:24](crates/squad-tui/src/help/details.rs:24) | This participant reported a problem. Read its diagnostic before choosing another model or retrying a failed ordinary reply. |
| [crates/squad-tui/src/help/details.rs:24](crates/squad-tui/src/help/details.rs:24) | This member is unavailable. Use /models or /ping to check it, or choose another member. |
| [crates/squad-tui/src/help/details.rs:25](crates/squad-tui/src/help/details.rs:25) | This reply is queued. Wait for the result or stop it. Queued work can already be in provider execution. |
| [crates/squad-tui/src/help/details.rs:25](crates/squad-tui/src/help/details.rs:25) | This reply is in progress. Wait for the result or stop it. |
| [crates/squad-tui/src/help/details.rs:25](crates/squad-tui/src/help/details.rs:25) | This reply completed. Read, quote or copy it. Final billing may settle later. |
| [crates/squad-tui/src/help/details.rs:25](crates/squad-tui/src/help/details.rs:25) | This reply failed. Read its cause. Only an ordinary reply that still offers retry can be retried with t after focusing it. |
| [crates/squad-tui/src/help/details.rs:25](crates/squad-tui/src/help/details.rs:25) | This work was cancelled. Recall or edit the original message to start again. A cancelled reply cannot use retry. |
| [crates/squad-tui/src/help/details.rs:26](crates/squad-tui/src/help/details.rs:26) | The reviewer supplied no further question for this pass. Read the revised plan before continuing. |
| [crates/squad-tui/src/help/details.rs:26](crates/squad-tui/src/help/details.rs:26) | This participant missed the response deadline. Remaining work may continue. Check the final outcome before starting again. |
| [crates/squad-tui/src/help/details.rs:26](crates/squad-tui/src/help/details.rs:26) | This participant reported a problem. Read its diagnostic before choosing another model or retrying a failed ordinary reply. |
| [crates/squad-tui/src/help/details.rs:27](crates/squad-tui/src/help/details.rs:27) | The revision addressed this reason. Check the change before treating the risk as resolved. |
| [crates/squad-tui/src/help/details.rs:27](crates/squad-tui/src/help/details.rs:27) | This concern survived review. Read its supporting evidence before patching or accepting the risk. |
| [crates/squad-tui/src/help/details.rs:27](crates/squad-tui/src/help/details.rs:27) | This reason first appeared after the rewrite. Review it together with the revised plan. |
| [crates/squad-tui/src/help/details.rs:28](crates/squad-tui/src/help/details.rs:28) | The source supports this claim. Read the quotation in its original context before relying on it. |
| [crates/squad-tui/src/help/details.rs:28](crates/squad-tui/src/help/details.rs:28) | Sources or reviewers disagree about this claim. Compare quotations and qualify your conclusion. |
| [crates/squad-tui/src/help/details.rs:28](crates/squad-tui/src/help/details.rs:28) | The supplied source does not support this claim. Remove it or supply better source material. |
| [crates/squad-tui/src/help/details.rs:28](crates/squad-tui/src/help/details.rs:28) | This claim has not been verified. Keep it uncertain until a source check succeeds. |
| [crates/squad-tui/src/help/details.rs:37](crates/squad-tui/src/help/details.rs:37) | state |
| [crates/squad-tui/src/help/details.rs:38](crates/squad-tui/src/help/details.rs:38) | status |
| [crates/squad-tui/src/help/details.rs:39](crates/squad-tui/src/help/details.rs:39) | rebuttalStatus |
| [crates/squad-tui/src/help/details.rs:40](crates/squad-tui/src/help/details.rs:40) | finishReason |
| [crates/squad-tui/src/help/details.rs:41](crates/squad-tui/src/help/details.rs:41) | forfeitReason |
| [crates/squad-tui/src/help/details.rs:42](crates/squad-tui/src/help/details.rs:42) | reasonCode |
| [crates/squad-tui/src/help/details.rs:43](crates/squad-tui/src/help/details.rs:43) | passReason |
| [crates/squad-tui/src/help/details.rs:44](crates/squad-tui/src/help/details.rs:44) | reason |
| [crates/squad-tui/src/help/details.rs:55](crates/squad-tui/src/help/details.rs:55) | {}: {} |
| [crates/squad-tui/src/help/details.rs:62](crates/squad-tui/src/help/details.rs:62) | claimId |
| [crates/squad-tui/src/help/details.rs:63](crates/squad-tui/src/help/details.rs:63) | status |
| [crates/squad-tui/src/help/details.rs:109](crates/squad-tui/src/help/details.rs:109) | The selected claim has no retained evidence. F9 selects another claim when available; /help trace shows how to start a source check. Esc closes help; Ctrl+C exits. |
| [crates/squad-tui/src/help/details.rs:117](crates/squad-tui/src/help/details.rs:117) | {}: {} |

### crates/squad-tui/src/help/mcp.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/mcp.rs:4](crates/squad-tui/src/help/mcp.rs:4) | Path is not safe review material. Set --allow-path DIR to an explicit project root, or supply subject text. |
| [crates/squad-tui/src/help/mcp.rs:5](crates/squad-tui/src/help/mcp.rs:5) | Choose text input or a non-secret UTF-8 file inside an explicit --allow-path project directory. Keep private files outside review material. |
| [crates/squad-tui/src/help/mcp.rs:8](crates/squad-tui/src/help/mcp.rs:8) | File cannot be read. |
| [crates/squad-tui/src/help/mcp.rs:9](crates/squad-tui/src/help/mcp.rs:9) | Check that the allowed project file exists and is readable, or supply its text as the subject. Retry with the corrected path. |
| [crates/squad-tui/src/help/mcp.rs:12](crates/squad-tui/src/help/mcp.rs:12) | Expected a regular UTF-8 file of at most 1048576 bytes. |
| [crates/squad-tui/src/help/mcp.rs:13](crates/squad-tui/src/help/mcp.rs:13) | Supply exactly one nonempty subject or one regular UTF-8 project file, at most 1048576 bytes. Remove the other input and split larger material into focused reviews. |
| [crates/squad-tui/src/help/mcp.rs:16](crates/squad-tui/src/help/mcp.rs:16) | File must contain UTF-8 text. |
| [crates/squad-tui/src/help/mcp.rs:17](crates/squad-tui/src/help/mcp.rs:17) | Convert the review material to UTF-8 plain text without binary data, or supply a plain-text subject. |
| [crates/squad-tui/src/help/mcp.rs:20](crates/squad-tui/src/help/mcp.rs:20) | Binary content is not review material. |
| [crates/squad-tui/src/help/mcp.rs:21](crates/squad-tui/src/help/mcp.rs:21) | Convert the review material to UTF-8 plain text without binary data, or supply a plain-text subject. |
| [crates/squad-tui/src/help/mcp.rs:24](crates/squad-tui/src/help/mcp.rs:24) | Expected 1 to 1048576 bytes of review material. |
| [crates/squad-tui/src/help/mcp.rs:25](crates/squad-tui/src/help/mcp.rs:25) | Supply exactly one nonempty subject or one regular UTF-8 project file, at most 1048576 bytes. Remove the other input and split larger material into focused reviews. |
| [crates/squad-tui/src/help/mcp.rs:28](crates/squad-tui/src/help/mcp.rs:28) | Supply exactly 1 nonempty subject or path, at most 1048576 bytes. |
| [crates/squad-tui/src/help/mcp.rs:29](crates/squad-tui/src/help/mcp.rs:29) | Supply exactly one nonempty subject or one regular UTF-8 project file, at most 1048576 bytes. Remove the other input and split larger material into focused reviews. |
| [crates/squad-tui/src/help/mcp.rs:32](crates/squad-tui/src/help/mcp.rs:32) | Working directory is unavailable. |
| [crates/squad-tui/src/help/mcp.rs:33](crates/squad-tui/src/help/mcp.rs:33) | Restart Squad from an existing readable project directory. Keep the original review material and retry from that directory. |
| [crates/squad-tui/src/help/mcp.rs:36](crates/squad-tui/src/help/mcp.rs:36) | Configuration unavailable. |
| [crates/squad-tui/src/help/mcp.rs:37](crates/squad-tui/src/help/mcp.rs:37) | Run squad doctor from the same project directory. Correct the reported configuration and restart the MCP server. |
| [crates/squad-tui/src/help/mcp.rs:40](crates/squad-tui/src/help/mcp.rs:40) | max_usd must be finite and at least 0 USD. |
| [crates/squad-tui/src/help/mcp.rs:41](crates/squad-tui/src/help/mcp.rs:41) | Set max_usd to a finite nonnegative dollar amount. Zero permits only verified free work; approve a paid amount only after reviewing its cost preview. |
| [crates/squad-tui/src/help/mcp.rs:44](crates/squad-tui/src/help/mcp.rs:44) | Nancy accepts 1 to 5 rounds; Grill accepts 1 to 10 (default 3); other modes determine their own steps. |
| [crates/squad-tui/src/help/mcp.rs:45](crates/squad-tui/src/help/mcp.rs:45) | Choose 1–5 rounds for the plan revision review or 1–10 for cross-examination. Omit rounds for modes that determine their own steps. |
| [crates/squad-tui/src/help/mcp.rs:48](crates/squad-tui/src/help/mcp.rs:48) | Invalid member nickname. |
| [crates/squad-tui/src/help/mcp.rs:49](crates/squad-tui/src/help/mcp.rs:49) | Use configured member nicknames from squad_roster. Correct spelling and remove names outside this room. |
| [crates/squad-tui/src/help/mcp.rs:52](crates/squad-tui/src/help/mcp.rs:52) | max_usd is absent (0 USD authorized); {} selected members have paid, unknown or unavailable pricing. |
| [crates/squad-tui/src/help/mcp.rs:53](crates/squad-tui/src/help/mcp.rs:53) | Keep free-only authorization and choose verified free members and judge, or explicitly approve a sufficient dollar cap after reviewing prices. |
| [crates/squad-tui/src/help/mcp.rs:56](crates/squad-tui/src/help/mcp.rs:56) | {} eligible selected members; {min} distinct configured members required. |
| [crates/squad-tui/src/help/mcp.rs:57](crates/squad-tui/src/help/mcp.rs:57) | Choose the required number of distinct configured members with usable models. Use squad_roster to check names and readiness before retrying. |
| [crates/squad-tui/src/help/mcp.rs:60](crates/squad-tui/src/help/mcp.rs:60) | max_usd is absent (0 USD authorized), but this mode's judge/fallback judge is paid or has unknown pricing. |
| [crates/squad-tui/src/help/mcp.rs:61](crates/squad-tui/src/help/mcp.rs:61) | Keep free-only authorization and choose verified free members and judge, or explicitly approve a sufficient dollar cap after reviewing prices. |
| [crates/squad-tui/src/help/mcp.rs:64](crates/squad-tui/src/help/mcp.rs:64) | Material exceeds the room input limit. |
| [crates/squad-tui/src/help/mcp.rs:65](crates/squad-tui/src/help/mcp.rs:65) | Shorten or correct the review material to fit the configured room input limit. Split larger material into focused reviews and request a fresh preview. |
| [crates/squad-tui/src/help/mcp.rs:68](crates/squad-tui/src/help/mcp.rs:68) | Cancelled before admission; 0 calls started. |
| [crates/squad-tui/src/help/mcp.rs:69](crates/squad-tui/src/help/mcp.rs:69) | No model call started. Keep the material and submit a new request only if you want another review. |
| [crates/squad-tui/src/help/mcp.rs:72](crates/squad-tui/src/help/mcp.rs:72) | Expected a preview before dispatch (0 USD authorized). |
| [crates/squad-tui/src/help/mcp.rs:73](crates/squad-tui/src/help/mcp.rs:73) | Request a fresh cost preview. Review its participants and upper bound before confirming. No work was authorized. |
| [crates/squad-tui/src/help/mcp.rs:76](crates/squad-tui/src/help/mcp.rs:76) | Bounded cost {bound:.6} USD exceeds authorized max_usd {:.6} USD, or call was cancelled. 0 provider calls started. |
| [crates/squad-tui/src/help/mcp.rs:77](crates/squad-tui/src/help/mcp.rs:77) | No model call started. Reduce the work or explicitly authorize a cap covering the shown upper bound. A cancelled call needs a new request. |
| [crates/squad-tui/src/help/mcp.rs:80](crates/squad-tui/src/help/mcp.rs:80) | Cancelled; unstarted reservations released. Already started provider calls may remain billable. |
| [crates/squad-tui/src/help/mcp.rs:81](crates/squad-tui/src/help/mcp.rs:81) | Read retained results and cost before starting again. Unstarted reservations were released; started calls may still be billed. |
| [crates/squad-tui/src/help/mcp.rs:84](crates/squad-tui/src/help/mcp.rs:84) | Could not export report. |
| [crates/squad-tui/src/help/mcp.rs:85](crates/squad-tui/src/help/mcp.rs:85) | Keep the run identifier and structured findings. Reconnect and export the retained contest after checking its stored result and export target. |
| [crates/squad-tui/src/help/mcp.rs:88](crates/squad-tui/src/help/mcp.rs:88) | Cannot create squad-mcp-reports; check directory permissions and retry. |
| [crates/squad-tui/src/help/mcp.rs:89](crates/squad-tui/src/help/mcp.rs:89) | Keep the returned findings. Check free disk space and project directory permissions, then export the retained report again. |
| [crates/squad-tui/src/help/mcp.rs:92](crates/squad-tui/src/help/mcp.rs:92) | Cannot resolve report directory. |
| [crates/squad-tui/src/help/mcp.rs:93](crates/squad-tui/src/help/mcp.rs:93) | Use a readable real report directory inside the project rather than a link outside it. Export the retained report after repairing the destination. |
| [crates/squad-tui/src/help/mcp.rs:96](crates/squad-tui/src/help/mcp.rs:96) | Report directory resolves outside working directory. |
| [crates/squad-tui/src/help/mcp.rs:97](crates/squad-tui/src/help/mcp.rs:97) | Use a readable real report directory inside the project rather than a link outside it. Export the retained report after repairing the destination. |
| [crates/squad-tui/src/help/mcp.rs:100](crates/squad-tui/src/help/mcp.rs:100) | Cannot save report; check directory permissions. |
| [crates/squad-tui/src/help/mcp.rs:101](crates/squad-tui/src/help/mcp.rs:101) | Keep the returned findings. Check free disk space and project directory permissions, then export the retained report again. |
| [crates/squad-tui/src/help/mcp.rs:104](crates/squad-tui/src/help/mcp.rs:104) | Could not finish saving report. |
| [crates/squad-tui/src/help/mcp.rs:105](crates/squad-tui/src/help/mcp.rs:105) | Keep the returned findings. Check free disk space and project directory permissions, then export the retained report again. |
| [crates/squad-tui/src/help/mcp.rs:108](crates/squad-tui/src/help/mcp.rs:108) | Cannot encode redacted result. |
| [crates/squad-tui/src/help/mcp.rs:109](crates/squad-tui/src/help/mcp.rs:109) | Keep the retained contest. Run squad doctor and retry reading the result; do not remove redaction. |
| [crates/squad-tui/src/help/mcp.rs:112](crates/squad-tui/src/help/mcp.rs:112) | MCP self-confirmation is disabled. Restart with --allow-self-confirm only after operator authorization. A human can also confirm tournament previews in the TUI. |
| [crates/squad-tui/src/help/mcp.rs:113](crates/squad-tui/src/help/mcp.rs:113) | Ask a human to confirm the preview in the terminal. Enable --allow-self-confirm only when the operator authorized this server to approve work. |
| [crates/squad-tui/src/help/mcp.rs:116](crates/squad-tui/src/help/mcp.rs:116) | The MCP room has shut down. |
| [crates/squad-tui/src/help/mcp.rs:117](crates/squad-tui/src/help/mcp.rs:117) | Restart the MCP server and reconnect the client. Reopen retained work rather than resubmitting an uncertain request. |
| [crates/squad-tui/src/help/mcp.rs:120](crates/squad-tui/src/help/mcp.rs:120) | {ALIAS_PIN_REQUIRED}: {} unpriced selector(s) in {}. Alias identity requires generation probes whose price cannot be bounded before resolution. Run squad catalog and pin these variables to explicit model IDs, then restart. 0 provider calls started. |
| [crates/squad-tui/src/help/mcp.rs:121](crates/squad-tui/src/help/mcp.rs:121) | Run squad catalog and pin the indicated model settings to explicit model identifiers. Restart the server; no provider call started. |
| [crates/squad-tui/src/help/mcp.rs:124](crates/squad-tui/src/help/mcp.rs:124) | Could not read the room roster. |
| [crates/squad-tui/src/help/mcp.rs:125](crates/squad-tui/src/help/mcp.rs:125) | Reconnect and read retained room history using its existing run identifier. Run squad doctor if stored events remain unreadable. Inspect history before resubmitting uncertain work. |
| [crates/squad-tui/src/help/mcp.rs:128](crates/squad-tui/src/help/mcp.rs:128) | Could not read questions. |
| [crates/squad-tui/src/help/mcp.rs:129](crates/squad-tui/src/help/mcp.rs:129) | Reconnect and read retained room history using its existing run identifier. Run squad doctor if stored events remain unreadable. Inspect history before resubmitting uncertain work. |
| [crates/squad-tui/src/help/mcp.rs:132](crates/squad-tui/src/help/mcp.rs:132) | request_id must be a UUID. |
| [crates/squad-tui/src/help/mcp.rs:133](crates/squad-tui/src/help/mcp.rs:133) | Supply a valid UUID for request_id. Reuse it only for the same unchanged submission. |
| [crates/squad-tui/src/help/mcp.rs:136](crates/squad-tui/src/help/mcp.rs:136) | Invalid ordinary question or participant. |
| [crates/squad-tui/src/help/mcp.rs:137](crates/squad-tui/src/help/mcp.rs:137) | Supply nonempty ordinary question text and configured recipients from squad_roster. Use dedicated contest tools for contests. |
| [crates/squad-tui/src/help/mcp.rs:140](crates/squad-tui/src/help/mcp.rs:140) | An ordinary question is required. |
| [crates/squad-tui/src/help/mcp.rs:141](crates/squad-tui/src/help/mcp.rs:141) | Supply nonempty ordinary question text and configured recipients from squad_roster. Use dedicated contest tools for contests. |
| [crates/squad-tui/src/help/mcp.rs:144](crates/squad-tui/src/help/mcp.rs:144) | Invalid ordinary question. |
| [crates/squad-tui/src/help/mcp.rs:145](crates/squad-tui/src/help/mcp.rs:145) | Supply nonempty ordinary question text and configured recipients from squad_roster. Use dedicated contest tools for contests. |
| [crates/squad-tui/src/help/mcp.rs:148](crates/squad-tui/src/help/mcp.rs:148) | The question is still in progress. |
| [crates/squad-tui/src/help/mcp.rs:149](crates/squad-tui/src/help/mcp.rs:149) | Wait and poll the existing run identifier. Confirm a pending preview in the terminal or cancel the original work. Do not submit duplicate work. |
| [crates/squad-tui/src/help/mcp.rs:152](crates/squad-tui/src/help/mcp.rs:152) | The tournament is still in progress. |
| [crates/squad-tui/src/help/mcp.rs:153](crates/squad-tui/src/help/mcp.rs:153) | Wait and poll the existing run identifier. Confirm a pending preview in the terminal or cancel the original work. Do not submit duplicate work. |
| [crates/squad-tui/src/help/mcp.rs:156](crates/squad-tui/src/help/mcp.rs:156) | Could not export the tournament. |
| [crates/squad-tui/src/help/mcp.rs:157](crates/squad-tui/src/help/mcp.rs:157) | Keep the run identifier and structured findings. Reconnect and export the retained contest after checking its stored result and export target. |
| [crates/squad-tui/src/help/mcp.rs:160](crates/squad-tui/src/help/mcp.rs:160) | Could not shut down the room. |
| [crates/squad-tui/src/help/mcp.rs:161](crates/squad-tui/src/help/mcp.rs:161) | Reconnect and inspect the session before retrying shutdown. Already accepted work may still be running. |
| [crates/squad-tui/src/help/mcp.rs:164](crates/squad-tui/src/help/mcp.rs:164) | Could not create run ID. |
| [crates/squad-tui/src/help/mcp.rs:165](crates/squad-tui/src/help/mcp.rs:165) | Retry once with a new request identifier. If it repeats, run squad doctor and retain the diagnostic. |
| [crates/squad-tui/src/help/mcp.rs:168](crates/squad-tui/src/help/mcp.rs:168) | run_id must be a Squad run ID. |
| [crates/squad-tui/src/help/mcp.rs:169](crates/squad-tui/src/help/mcp.rs:169) | Copy a Squad run identifier returned by this server. Use current room history to find retained work. |
| [crates/squad-tui/src/help/mcp.rs:172](crates/squad-tui/src/help/mcp.rs:172) | jury must be judge or peers |
| [crates/squad-tui/src/help/mcp.rs:173](crates/squad-tui/src/help/mcp.rs:173) | Set jury to judge or peers. Choose judge for the configured judge, or peers for participant voting. |
| [crates/squad-tui/src/help/mcp.rs:176](crates/squad-tui/src/help/mcp.rs:176) | A brief is required. |
| [crates/squad-tui/src/help/mcp.rs:177](crates/squad-tui/src/help/mcp.rs:177) | Supply a nonempty brief describing the question or plan to review, then request a fresh preview. |
| [crates/squad-tui/src/help/mcp.rs:180](crates/squad-tui/src/help/mcp.rs:180) | Invalid participant nickname. |
| [crates/squad-tui/src/help/mcp.rs:181](crates/squad-tui/src/help/mcp.rs:181) | Use configured member nicknames from squad_roster. Correct spelling and remove names outside this room. |
| [crates/squad-tui/src/help/mcp.rs:184](crates/squad-tui/src/help/mcp.rs:184) | Participant nicknames must be distinct. |
| [crates/squad-tui/src/help/mcp.rs:185](crates/squad-tui/src/help/mcp.rs:185) | Choose the required number of distinct configured members with usable models. Use squad_roster to check names and readiness before retrying. |
| [crates/squad-tui/src/help/mcp.rs:188](crates/squad-tui/src/help/mcp.rs:188) | Selected {} participants; at least {} {} required. Edit the participant list and retry, or cancel. |
| [crates/squad-tui/src/help/mcp.rs:189](crates/squad-tui/src/help/mcp.rs:189) | Choose the required number of distinct configured members with usable models. Use squad_roster to check names and readiness before retrying. |
| [crates/squad-tui/src/help/mcp.rs:192](crates/squad-tui/src/help/mcp.rs:192) | Invalid tournament brief. |
| [crates/squad-tui/src/help/mcp.rs:193](crates/squad-tui/src/help/mcp.rs:193) | Shorten or correct the review material to fit the configured room input limit. Split larger material into focused reviews and request a fresh preview. |
| [crates/squad-tui/src/help/mcp.rs:196](crates/squad-tui/src/help/mcp.rs:196) | Invalid tournament request. |
| [crates/squad-tui/src/help/mcp.rs:197](crates/squad-tui/src/help/mcp.rs:197) | Correct the participant list, jury choice and brief. Request a fresh preview before confirming work. |
| [crates/squad-tui/src/help/mcp.rs:200](crates/squad-tui/src/help/mcp.rs:200) | Could not read tournament history. |
| [crates/squad-tui/src/help/mcp.rs:201](crates/squad-tui/src/help/mcp.rs:201) | Reconnect and read retained room history using its existing run identifier. Run squad doctor if stored events remain unreadable. Inspect history before resubmitting uncertain work. |
| [crates/squad-tui/src/help/mcp.rs:204](crates/squad-tui/src/help/mcp.rs:204) | Unexpected tournament receipt. |
| [crates/squad-tui/src/help/mcp.rs:205](crates/squad-tui/src/help/mcp.rs:205) | Inspect room history before resubmitting. The original request may already have been accepted. |
| [crates/squad-tui/src/help/mcp.rs:208](crates/squad-tui/src/help/mcp.rs:208) | Tournament cost estimate is unavailable. |
| [crates/squad-tui/src/help/mcp.rs:209](crates/squad-tui/src/help/mcp.rs:209) | Do not confirm without a usable estimate. Choose models with published prices and request a fresh preview. |
| [crates/squad-tui/src/help/mcp.rs:212](crates/squad-tui/src/help/mcp.rs:212) | Could not read tournament activity. |
| [crates/squad-tui/src/help/mcp.rs:213](crates/squad-tui/src/help/mcp.rs:213) | Reconnect and read retained room history using its existing run identifier. Run squad doctor if stored events remain unreadable. Inspect history before resubmitting uncertain work. |
| [crates/squad-tui/src/help/mcp.rs:216](crates/squad-tui/src/help/mcp.rs:216) | Could not read question. |
| [crates/squad-tui/src/help/mcp.rs:217](crates/squad-tui/src/help/mcp.rs:217) | Reconnect and read retained room history using its existing run identifier. Run squad doctor if stored events remain unreadable. Inspect history before resubmitting uncertain work. |
| [crates/squad-tui/src/help/mcp.rs:220](crates/squad-tui/src/help/mcp.rs:220) | MCP OAuth issuer must be an HTTPS URL |
| [crates/squad-tui/src/help/mcp.rs:221](crates/squad-tui/src/help/mcp.rs:221) | Set --oauth-issuer to the provider HTTPS issuer URL and restart the MCP server. |
| [crates/squad-tui/src/help/mcp.rs:224](crates/squad-tui/src/help/mcp.rs:224) | MCP OAuth audience and owner subject are required |
| [crates/squad-tui/src/help/mcp.rs:225](crates/squad-tui/src/help/mcp.rs:225) | Configure the OAuth audience and owner subject to match the intended client and operator, then restart. |
| [crates/squad-tui/src/help/mcp.rs:228](crates/squad-tui/src/help/mcp.rs:228) | MCP OAuth discovery issuer did not match configured issuer |
| [crates/squad-tui/src/help/mcp.rs:229](crates/squad-tui/src/help/mcp.rs:229) | Use the exact issuer advertised in provider discovery. Correct configuration before reconnecting. |
| [crates/squad-tui/src/help/mcp.rs:232](crates/squad-tui/src/help/mcp.rs:232) | MCP OAuth provider has no supported RS256 or ES256 signing keys |
| [crates/squad-tui/src/help/mcp.rs:233](crates/squad-tui/src/help/mcp.rs:233) | Configure an OAuth provider publishing supported RS256 or ES256 signing keys. Refresh discovery before reconnecting. |
| [crates/squad-tui/src/help/mcp.rs:236](crates/squad-tui/src/help/mcp.rs:236) | MCP public URL must be an HTTPS /mcp URL (HTTP is allowed for loopback bearer mode) |
| [crates/squad-tui/src/help/mcp.rs:237](crates/squad-tui/src/help/mcp.rs:237) | Set --public-url to the client-facing HTTPS URL ending in /mcp. Loopback bearer mode may use HTTP. |
| [crates/squad-tui/src/help/mcp.rs:240](crates/squad-tui/src/help/mcp.rs:240) | Non-loopback HTTP requires an HTTPS --public-url and --allow-remote; use loopback, configure a TLS proxy, or stop the server |
| [crates/squad-tui/src/help/mcp.rs:241](crates/squad-tui/src/help/mcp.rs:241) | Use a loopback listener, or configure an HTTPS reverse proxy with --public-url and explicitly permit remote access with --allow-remote. |
| [crates/squad-tui/src/help/mcp.rs:244](crates/squad-tui/src/help/mcp.rs:244) | MCP HTTP must listen on loopback; --allow-remote explicitly permits other interfaces behind an HTTPS reverse proxy |
| [crates/squad-tui/src/help/mcp.rs:245](crates/squad-tui/src/help/mcp.rs:245) | Use a loopback listener, or configure an HTTPS reverse proxy with --public-url and explicitly permit remote access with --allow-remote. |
| [crates/squad-tui/src/help/mcp.rs:248](crates/squad-tui/src/help/mcp.rs:248) | loopback MCP public URL port must match the listener |
| [crates/squad-tui/src/help/mcp.rs:249](crates/squad-tui/src/help/mcp.rs:249) | Set the loopback public URL port to the actual --http listener port, then reconnect. |
| [crates/squad-tui/src/help/mcp.rs:252](crates/squad-tui/src/help/mcp.rs:252) | MCP bearer token file must be a private regular file (chmod 600) |
| [crates/squad-tui/src/help/mcp.rs:253](crates/squad-tui/src/help/mcp.rs:253) | Use a private regular token file owned by the operator with chmod 600. Do not use a symbolic link. |
| [crates/squad-tui/src/help/mcp.rs:256](crates/squad-tui/src/help/mcp.rs:256) | MCP bearer token file must contain one valid bearer token of at least 32 bytes |
| [crates/squad-tui/src/help/mcp.rs:257](crates/squad-tui/src/help/mcp.rs:257) | Create one valid bearer token of at least 32 bytes in a private token file. Use the same token in the client; never put it in a URL. |
| [crates/squad-tui/src/help/mcp.rs:260](crates/squad-tui/src/help/mcp.rs:260) | MCP protocol startup failed |
| [crates/squad-tui/src/help/mcp.rs:261](crates/squad-tui/src/help/mcp.rs:261) | Check that the MCP client uses the configured stdio or HTTP transport and compatible protocol, then reconnect. |
| [crates/squad-tui/src/help/mcp.rs:264](crates/squad-tui/src/help/mcp.rs:264) | Session already has 16 running tasks |
| [crates/squad-tui/src/help/mcp.rs:265](crates/squad-tui/src/help/mcp.rs:265) | Wait for an active task to finish or cancel one through tasks/cancel using its returned identifier. Then submit the new request. |
| [crates/squad-tui/src/help/mcp.rs:268](crates/squad-tui/src/help/mcp.rs:268) | Session task limit reached |
| [crates/squad-tui/src/help/mcp.rs:269](crates/squad-tui/src/help/mcp.rs:269) | Wait for an active task to finish or cancel one through tasks/cancel using its returned identifier. Then submit the new request. |
| [crates/squad-tui/src/help/mcp.rs:272](crates/squad-tui/src/help/mcp.rs:272) | Unknown or expired task |
| [crates/squad-tui/src/help/mcp.rs:273](crates/squad-tui/src/help/mcp.rs:273) | Use a task identifier returned in this session. Submit a new review if the result expired; polling its old identifier cannot restore it. |
| [crates/squad-tui/src/help/mcp.rs:276](crates/squad-tui/src/help/mcp.rs:276) | Cannot create private HTTP token file |
| [crates/squad-tui/src/help/mcp.rs:277](crates/squad-tui/src/help/mcp.rs:277) | Check the token directory permissions and use an unused writable file path. Keep existing token files unchanged, or pass --token-file with a valid private file. |
| [crates/squad-tui/src/help/mcp.rs:280](crates/squad-tui/src/help/mcp.rs:280) | Cannot create token directory |
| [crates/squad-tui/src/help/mcp.rs:281](crates/squad-tui/src/help/mcp.rs:281) | Choose a writable private directory or repair its permissions. You can pass --token-file with an existing private token file instead of generating one. |
| [crates/squad-tui/src/help/mcp.rs:284](crates/squad-tui/src/help/mcp.rs:284) | Cannot obtain secure randomness for HTTP token |
| [crates/squad-tui/src/help/mcp.rs:285](crates/squad-tui/src/help/mcp.rs:285) | Restore read access to /dev/urandom and retry. You can instead supply an existing securely generated private --token-file. Do not use a predictable token. |
| [crates/squad-tui/src/help/mcp.rs:288](crates/squad-tui/src/help/mcp.rs:288) | Cannot save HTTP token |
| [crates/squad-tui/src/help/mcp.rs:289](crates/squad-tui/src/help/mcp.rs:289) | Check free disk space and private directory permissions. Remove only the incomplete token file from this failed attempt, then retry with a new private file path. |
| [crates/squad-tui/src/help/mcp.rs:292](crates/squad-tui/src/help/mcp.rs:292) | HTTP requires bearer or OAuth authentication |
| [crates/squad-tui/src/help/mcp.rs:293](crates/squad-tui/src/help/mcp.rs:293) | add squad mcp --http <address> --token-file <file> (a private file, chmod 600). |
| [crates/squad-tui/src/help/mcp.rs:296](crates/squad-tui/src/help/mcp.rs:296) | HTTP token generation requires valid configuration; pass --token-file or run squad setup |
| [crates/squad-tui/src/help/mcp.rs:297](crates/squad-tui/src/help/mcp.rs:297) | Run squad setup to repair configuration, then restart squad mcp. Alternatively, pass --token-file with an existing valid private token file. |
| [crates/squad-tui/src/help/mcp.rs:300](crates/squad-tui/src/help/mcp.rs:300) | Invalid MCP listener URL |
| [crates/squad-tui/src/help/mcp.rs:301](crates/squad-tui/src/help/mcp.rs:301) | pass a valid address to squad mcp --http, for example 127.0.0.1:8790. |
| [crates/squad-tui/src/help/mcp.rs:304](crates/squad-tui/src/help/mcp.rs:304) | MCP HTTP server failed: {} |
| [crates/squad-tui/src/help/mcp.rs:305](crates/squad-tui/src/help/mcp.rs:305) | restart squad mcp --http <address>; squad doctor checks the setup it needs. |
| [crates/squad-tui/src/help/mcp.rs:308](crates/squad-tui/src/help/mcp.rs:308) | MCP OAuth discovery must advertise an HTTPS JWKS URL |
| [crates/squad-tui/src/help/mcp.rs:309](crates/squad-tui/src/help/mcp.rs:309) | Use an issuer whose discovery document gives an HTTPS signing-key address. Correct the provider configuration or --oauth-issuer, then reconnect. |
| [crates/squad-tui/src/help/mcp.rs:312](crates/squad-tui/src/help/mcp.rs:312) | MCP service task failed |
| [crates/squad-tui/src/help/mcp.rs:313](crates/squad-tui/src/help/mcp.rs:313) | restart your MCP client; squad doctor checks the setup. |
| [crates/squad-tui/src/help/mcp.rs:316](crates/squad-tui/src/help/mcp.rs:316) | MCP shutdown timed out |
| [crates/squad-tui/src/help/mcp.rs:317](crates/squad-tui/src/help/mcp.rs:317) | restart the MCP client and server; accepted work is recovered on the next open. |
| [crates/squad-tui/src/help/mcp.rs:320](crates/squad-tui/src/help/mcp.rs:320) | OAuth requires an audience |
| [crates/squad-tui/src/help/mcp.rs:321](crates/squad-tui/src/help/mcp.rs:321) | Set --oauth-audience to the audience expected in access tokens for this MCP server, then restart. |
| [crates/squad-tui/src/help/mcp.rs:324](crates/squad-tui/src/help/mcp.rs:324) | OAuth requires the allowed owner subject |
| [crates/squad-tui/src/help/mcp.rs:325](crates/squad-tui/src/help/mcp.rs:325) | Set --oauth-subject to the authorized owner account subject, then restart. Tokens from another subject are not accepted. |
| [crates/squad-tui/src/help/mcp.rs:328](crates/squad-tui/src/help/mcp.rs:328) | could not bind MCP HTTP listener: {} |
| [crates/squad-tui/src/help/mcp.rs:329](crates/squad-tui/src/help/mcp.rs:329) | pick a free loopback address, for example squad mcp --http 127.0.0.1:8790 --token-file <file>. |
| [crates/squad-tui/src/help/mcp.rs:332](crates/squad-tui/src/help/mcp.rs:332) | could not read MCP OAuth CA file |
| [crates/squad-tui/src/help/mcp.rs:333](crates/squad-tui/src/help/mcp.rs:333) | Set SSL_CERT_FILE to a readable PEM CA bundle for the private issuer, or unset it to use normal system trust. Restart the MCP server without disabling TLS verification. |
| [crates/squad-tui/src/help/mcp.rs:336](crates/squad-tui/src/help/mcp.rs:336) | invalid MCP OAuth CA file |
| [crates/squad-tui/src/help/mcp.rs:337](crates/squad-tui/src/help/mcp.rs:337) | Replace SSL_CERT_FILE with a nonempty PEM bundle containing the private issuer’s trusted CA certificates, then restart the MCP server and retry authenticated discovery. |
| [crates/squad-tui/src/help/mcp.rs:340](crates/squad-tui/src/help/mcp.rs:340) | could not create MCP OAuth discovery client |
| [crates/squad-tui/src/help/mcp.rs:341](crates/squad-tui/src/help/mcp.rs:341) | check system TLS certificates and the --oauth-issuer URL, then restart squad mcp. |
| [crates/squad-tui/src/help/mcp.rs:344](crates/squad-tui/src/help/mcp.rs:344) | could not fetch MCP OAuth provider metadata |
| [crates/squad-tui/src/help/mcp.rs:345](crates/squad-tui/src/help/mcp.rs:345) | check the issuer URL, connectivity and its discovery metadata/signing keys, then restart squad mcp. |
| [crates/squad-tui/src/help/mcp.rs:348](crates/squad-tui/src/help/mcp.rs:348) | could not fetch MCP OAuth signing keys |
| [crates/squad-tui/src/help/mcp.rs:349](crates/squad-tui/src/help/mcp.rs:349) | Check connectivity to the HTTPS signing-key address advertised by the issuer. Correct provider discovery configuration and retry. |
| [crates/squad-tui/src/help/mcp.rs:352](crates/squad-tui/src/help/mcp.rs:352) | could not fetch MCP OIDC provider metadata |
| [crates/squad-tui/src/help/mcp.rs:353](crates/squad-tui/src/help/mcp.rs:353) | check the issuer URL and connectivity to its discovery metadata, then restart squad mcp. |
| [crates/squad-tui/src/help/mcp.rs:356](crates/squad-tui/src/help/mcp.rs:356) | could not inspect MCP bearer token file |
| [crates/squad-tui/src/help/mcp.rs:357](crates/squad-tui/src/help/mcp.rs:357) | check the --token-file path exists and you can read it, then chmod 600 it. |
| [crates/squad-tui/src/help/mcp.rs:360](crates/squad-tui/src/help/mcp.rs:360) | could not open MCP bearer token file |
| [crates/squad-tui/src/help/mcp.rs:361](crates/squad-tui/src/help/mcp.rs:361) | check the --token-file path exists and you can read it, then chmod 600 it. |
| [crates/squad-tui/src/help/mcp.rs:364](crates/squad-tui/src/help/mcp.rs:364) | could not read MCP HTTP listener address: {} |
| [crates/squad-tui/src/help/mcp.rs:365](crates/squad-tui/src/help/mcp.rs:365) | pick a free loopback address, for example squad mcp --http 127.0.0.1:8790 --token-file <file>. |
| [crates/squad-tui/src/help/mcp.rs:368](crates/squad-tui/src/help/mcp.rs:368) | could not read MCP bearer token file |
| [crates/squad-tui/src/help/mcp.rs:369](crates/squad-tui/src/help/mcp.rs:369) | check the --token-file path exists and you can read it, then chmod 600 it. |
| [crates/squad-tui/src/help/mcp.rs:372](crates/squad-tui/src/help/mcp.rs:372) | could not set the MCP HTTP listener port |
| [crates/squad-tui/src/help/mcp.rs:373](crates/squad-tui/src/help/mcp.rs:373) | pick a free loopback address, for example squad mcp --http 127.0.0.1:8790 --token-file <file>. |
| [crates/squad-tui/src/help/mcp.rs:376](crates/squad-tui/src/help/mcp.rs:376) | invalid MCP OAuth provider metadata |
| [crates/squad-tui/src/help/mcp.rs:377](crates/squad-tui/src/help/mcp.rs:377) | Correct the issuer discovery document to provide valid issuer and signing-key metadata, or choose the correct --oauth-issuer. Then reconnect. |
| [crates/squad-tui/src/help/mcp.rs:380](crates/squad-tui/src/help/mcp.rs:380) | invalid MCP OAuth signing key document |
| [crates/squad-tui/src/help/mcp.rs:381](crates/squad-tui/src/help/mcp.rs:381) | The issuer returned an unreadable signing-key document. Restore a valid JSON signing-key set at its advertised address, then reconnect. |
| [crates/squad-tui/src/help/mcp.rs:384](crates/squad-tui/src/help/mcp.rs:384) | invalid MCP resource metadata URL |
| [crates/squad-tui/src/help/mcp.rs:385](crates/squad-tui/src/help/mcp.rs:385) | pass a valid https address to squad mcp --public-url. |
| [crates/squad-tui/src/help/mcp.rs:388](crates/squad-tui/src/help/mcp.rs:388) | missing MCP public URL hostname |
| [crates/squad-tui/src/help/mcp.rs:389](crates/squad-tui/src/help/mcp.rs:389) | set --public-url to an HTTPS /mcp URL with a hostname. |
| [crates/squad-tui/src/help/mcp.rs:392](crates/squad-tui/src/help/mcp.rs:392) | Model ping check failed. Run squad doctor or squad setup in a terminal. |
| [crates/squad-tui/src/help/mcp.rs:393](crates/squad-tui/src/help/mcp.rs:393) | Run squad doctor or squad setup in a terminal to inspect failed members, then choose a working roster. Keep the current session if work was already accepted. |
| [crates/squad-tui/src/help/mcp.rs:396](crates/squad-tui/src/help/mcp.rs:396) | Contest worker stopped unexpectedly |
| [crates/squad-tui/src/help/mcp.rs:397](crates/squad-tui/src/help/mcp.rs:397) | Reconnect, inspect the retained session and cost, and stop any still-running work before resubmitting. Keep the original material; do not assume the request was unsent. |

### crates/squad-tui/src/help/menus.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/menus.rs:26](crates/squad-tui/src/help/menus.rs:26) | Read the result |
| [crates/squad-tui/src/help/menus.rs:27](crates/squad-tui/src/help/menus.rs:27) | Read the full error and recovery instructions |
| [crates/squad-tui/src/help/menus.rs:28](crates/squad-tui/src/help/menus.rs:28) | Attack the plan |
| [crates/squad-tui/src/help/menus.rs:29](crates/squad-tui/src/help/menus.rs:29) | Run Negative Nancy |
| [crates/squad-tui/src/help/menus.rs:30](crates/squad-tui/src/help/menus.rs:30) | Cross-examine the plan |
| [crates/squad-tui/src/help/menus.rs:31](crates/squad-tui/src/help/menus.rs:31) | Patch the surviving findings |
| [crates/squad-tui/src/help/menus.rs:32](crates/squad-tui/src/help/menus.rs:32) | Combine the final plans |
| [crates/squad-tui/src/help/menus.rs:33](crates/squad-tui/src/help/menus.rs:33) | Write or revise the PRD |
| [crates/squad-tui/src/help/menus.rs:34](crates/squad-tui/src/help/menus.rs:34) | Run a rematch |
| [crates/squad-tui/src/help/menus.rs:35](crates/squad-tui/src/help/menus.rs:35) | Ask the champion |
| [crates/squad-tui/src/help/menus.rs:36](crates/squad-tui/src/help/menus.rs:36) | Choose different models |
| [crates/squad-tui/src/help/menus.rs:37](crates/squad-tui/src/help/menus.rs:37) | Change only the PRD judge; keep the room members and saved trees |
| [crates/squad-tui/src/help/menus.rs:38](crates/squad-tui/src/help/menus.rs:38) | Check or replace the key |
| [crates/squad-tui/src/help/menus.rs:39](crates/squad-tui/src/help/menus.rs:39) | Save the result |
| [crates/squad-tui/src/help/menus.rs:40](crates/squad-tui/src/help/menus.rs:40) | Leave the result |
| [crates/squad-tui/src/help/menus.rs:41](crates/squad-tui/src/help/menus.rs:41) | Back to result options |
| [crates/squad-tui/src/help/menus.rs:42](crates/squad-tui/src/help/menus.rs:42) | Start a new plan chain |
| [crates/squad-tui/src/help/menus.rs:43](crates/squad-tui/src/help/menus.rs:43) | Choose the plan folder |
| [crates/squad-tui/src/help/menus.rs:44](crates/squad-tui/src/help/menus.rs:44) | Edit the plan or question before retrying |
| [crates/squad-tui/src/help/menus.rs:49](crates/squad-tui/src/help/menus.rs:49) | Possible result options (only offered choices work in your menu):\n{} |

### crates/squad-tui/src/help/mod.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/mod.rs:126](crates/squad-tui/src/help/mod.rs:126) | Press f to check free models, a to approve paid checks, Esc or q to go back. |
| [crates/squad-tui/src/help/mod.rs:129](crates/squad-tui/src/help/mod.rs:129) | Paste your OpenRouter key and press Enter, open its page with o, or open Quit setup choices with Esc. |
| [crates/squad-tui/src/help/mod.rs:132](crates/squad-tui/src/help/mod.rs:132) | Select 1–12 models with Space; f selects all working free models. Enter saves, Esc and q go back. |
| [crates/squad-tui/src/help/mod.rs:135](crates/squad-tui/src/help/mod.rs:135) | Retry with r, continue without failed members with c when available, or quit with q. |
| [crates/squad-tui/src/help/mod.rs:137](crates/squad-tui/src/help/mod.rs:137) | Rerun the contest. |
| [crates/squad-tui/src/help/mod.rs:139](crates/squad-tui/src/help/mod.rs:139) | Choose a computed smaller-roster or shorter-plan option when offered; /models changes the models. Esc cancels and keeps your draft. |
| [crates/squad-tui/src/help/mod.rs:142](crates/squad-tui/src/help/mod.rs:142) | Esc keeps your draft; add the required @members, then Enter retries. /models changes the roster. |
| [crates/squad-tui/src/help/mod.rs:145](crates/squad-tui/src/help/mod.rs:145) | Esc keeps your draft; /models opens model selection. Choose available models with published input and output prices, then retry. |
| [crates/squad-tui/src/help/mod.rs:148](crates/squad-tui/src/help/mod.rs:148) | Chat works with two. Retry the scan in /models, or add credits. Draft kept for editing. |
| [crates/squad-tui/src/help/mod.rs:150](crates/squad-tui/src/help/mod.rs:150) | Send again: Up recalls it. |
| [crates/squad-tui/src/help/mod.rs:152](crates/squad-tui/src/help/mod.rs:152) | The key is wrong or revoked. Run squad doctor; check OPENROUTER_API_KEY in your selected --env-file (default .env), or environment. |
| [crates/squad-tui/src/help/mod.rs:155](crates/squad-tui/src/help/mod.rs:155) | Rate limited. Wait for the provider retry-after time, then F6, then ↑/↓ to this reply, then t to retry. |
| [crates/squad-tui/src/help/mod.rs:158](crates/squad-tui/src/help/mod.rs:158) | Temporary provider problem. F6, then ↑/↓ to this reply, then t to retry, or ask another @member. |
| [crates/squad-tui/src/help/mod.rs:161](crates/squad-tui/src/help/mod.rs:161) | The contest output was malformed. Rerun the contest command; reply retry cannot restart it. |
| [crates/squad-tui/src/help/mod.rs:164](crates/squad-tui/src/help/mod.rs:164) | Wait for accounting to settle, or press Esc to dismiss this notice. Cost unknown: pending is a held reserve, unknown counts calls without a final cost. Use /help participants for the budget terms before another run. |
| [crates/squad-tui/src/help/mod.rs:167](crates/squad-tui/src/help/mod.rs:167) | Esc closes this notice and keeps your draft. Edit the draft, then Enter retries; /models changes the roster. |
| [crates/squad-tui/src/help/mod.rs:169](crates/squad-tui/src/help/mod.rs:169) | Add @all or a member name, then press Enter. |
| [crates/squad-tui/src/help/mod.rs:170](crates/squad-tui/src/help/mod.rs:170) | Correct the input using the error details, then press Enter. |
| [crates/squad-tui/src/help/mod.rs:171](crates/squad-tui/src/help/mod.rs:171) | Write @all and a question, then press Enter. |
| [crates/squad-tui/src/help/mod.rs:173](crates/squad-tui/src/help/mod.rs:173) | Raise SQUAD_DAILY_MAX_USD in configuration and restart, or wait: the daily max resets tomorrow. |
| [crates/squad-tui/src/help/mod.rs:176](crates/squad-tui/src/help/mod.rs:176) | Use /save when partial results exist; otherwise /export <scope> inspects the contest. |
| [crates/squad-tui/src/help/mod.rs:178](crates/squad-tui/src/help/mod.rs:178) | Inspect failed work; rerun the contest. |
| [crates/squad-tui/src/help/mod.rs:179](crates/squad-tui/src/help/mod.rs:179) | Use /help to find supported commands. |
| [crates/squad-tui/src/help/mod.rs:181](crates/squad-tui/src/help/mod.rs:181) | Check model configuration with squad doctor or choose another @member. |
| [crates/squad-tui/src/help/mod.rs:186](crates/squad-tui/src/help/mod.rs:186) | press t |
| [crates/squad-tui/src/help/mod.rs:187](crates/squad-tui/src/help/mod.rs:187) | press {} |
| [crates/squad-tui/src/help/mod.rs:194](crates/squad-tui/src/help/mod.rs:194) | Models are working. /stop cancels the active work · Esc dismisses this notice · F7 shows accounting details. |
| [crates/squad-tui/src/help/mod.rs:231](crates/squad-tui/src/help/mod.rs:231) | forfeit |
| [crates/squad-tui/src/help/mod.rs:234](crates/squad-tui/src/help/mod.rs:234) | {} is out of this round; the tournament continues. |
| [crates/squad-tui/src/help/mod.rs:238](crates/squad-tui/src/help/mod.rs:238) | The tournament continues; remaining entries and votes are still running. |
| [crates/squad-tui/src/help/mod.rs:241](crates/squad-tui/src/help/mod.rs:241) | The contest continues; remaining work is still running. |
| [crates/squad-tui/src/help/mod.rs:250](crates/squad-tui/src/help/mod.rs:250) | Review results with {} or start a new contest. |
| [crates/squad-tui/src/help/mod.rs:258](crates/squad-tui/src/help/mod.rs:258) | Storage operation failed: |
| [crates/squad-tui/src/help/mod.rs:260](crates/squad-tui/src/help/mod.rs:260) | Your draft is kept. Repair storage, then press Enter again. If active work was interrupted, reopen with squad -r. |
| [crates/squad-tui/src/help/mod.rs:280](crates/squad-tui/src/help/mod.rs:280) | Next: {} · Ctrl+C exit · ? help |
| [crates/squad-tui/src/help/mod.rs:409](crates/squad-tui/src/help/mod.rs:409) | state |
| [crates/squad-tui/src/help/mod.rs:409](crates/squad-tui/src/help/mod.rs:409) | contestId |
| [crates/squad-tui/src/help/mod.rs:501](crates/squad-tui/src/help/mod.rs:501) | /help |
| [crates/squad-tui/src/help/mod.rs:516](crates/squad-tui/src/help/mod.rs:516) | {name} {} |
| [crates/squad-tui/src/help/mod.rs:518](crates/squad-tui/src/help/mod.rs:518) | /sessions: List and switch sessions |
| [crates/squad-tui/src/help/mod.rs:520](crates/squad-tui/src/help/mod.rs:520) | /theme: Preview themes · Up/Down preview · Enter keep · Esc restore |
| [crates/squad-tui/src/help/mod.rs:522](crates/squad-tui/src/help/mod.rs:522) | Export scopes: {} |
| [crates/squad-tui/src/help/mod.rs:525](crates/squad-tui/src/help/mod.rs:525) | room exports the transcript. A mode exports its latest contest; an optional contestId selects an exact result in this room. |
| [crates/squad-tui/src/help/mod.rs:532](crates/squad-tui/src/help/mod.rs:532) | {}: {} ({}–{}, default {}) · {} · applies to the next contest |
| [crates/squad-tui/src/help/mod.rs:556](crates/squad-tui/src/help/mod.rs:556) | /help |
| [crates/squad-tui/src/help/mod.rs:557](crates/squad-tui/src/help/mod.rs:557) | [topic] · Open context help |
| [crates/squad-tui/src/help/mod.rs:671](crates/squad-tui/src/help/mod.rs:671) | state |
| [crates/squad-tui/src/help/mod.rs:671](crates/squad-tui/src/help/mod.rs:671) | state |
| [crates/squad-tui/src/help/mod.rs:673](crates/squad-tui/src/help/mod.rs:673) | state |
| [crates/squad-tui/src/help/mod.rs:673](crates/squad-tui/src/help/mod.rs:673) | status |
| [crates/squad-tui/src/help/mod.rs:674](crates/squad-tui/src/help/mod.rs:674) | current phase |
| [crates/squad-tui/src/help/mod.rs:688](crates/squad-tui/src/help/mod.rs:688) | readback.report |
| [crates/squad-tui/src/help/mod.rs:703](crates/squad-tui/src/help/mod.rs:703) | Running |
| [crates/squad-tui/src/help/mod.rs:703](crates/squad-tui/src/help/mod.rs:703) | Work is progressing; /stop stops active work. |
| [crates/squad-tui/src/help/mod.rs:704](crates/squad-tui/src/help/mod.rs:704) | completeunjudged |
| [crates/squad-tui/src/help/mod.rs:705](crates/squad-tui/src/help/mod.rs:705) | Unjudged |
| [crates/squad-tui/src/help/mod.rs:705](crates/squad-tui/src/help/mod.rs:705) | Arguments finished without a ruling. |
| [crates/squad-tui/src/help/mod.rs:708](crates/squad-tui/src/help/mod.rs:708) | Complete with open items |
| [crates/squad-tui/src/help/mod.rs:709](crates/squad-tui/src/help/mod.rs:709) | Review the OPEN entries before relying on the result. |
| [crates/squad-tui/src/help/mod.rs:712](crates/squad-tui/src/help/mod.rs:712) | Complete |
| [crates/squad-tui/src/help/mod.rs:713](crates/squad-tui/src/help/mod.rs:713) | The contest finished; review or save the result. |
| [crates/squad-tui/src/help/mod.rs:716](crates/squad-tui/src/help/mod.rs:716) | Failed |
| [crates/squad-tui/src/help/mod.rs:717](crates/squad-tui/src/help/mod.rs:717) | The contest could not finish; inspect its evidence and rerun the mode example. |
| [crates/squad-tui/src/help/mod.rs:720](crates/squad-tui/src/help/mod.rs:720) | Stopped |
| [crates/squad-tui/src/help/mod.rs:721](crates/squad-tui/src/help/mod.rs:721) | Work was stopped; available partial evidence remains in the room. |
| [crates/squad-tui/src/help/mod.rs:724](crates/squad-tui/src/help/mod.rs:724) | Cancelled |
| [crates/squad-tui/src/help/mod.rs:725](crates/squad-tui/src/help/mod.rs:725) | The contest was cancelled; review retained evidence or start again. |
| [crates/squad-tui/src/help/mod.rs:731](crates/squad-tui/src/help/mod.rs:731) | Current step |
| [crates/squad-tui/src/help/mod.rs:733](crates/squad-tui/src/help/mod.rs:733) | state |
| [crates/squad-tui/src/help/mod.rs:733](crates/squad-tui/src/help/mod.rs:733) | terminalReason |
| [crates/squad-tui/src/help/mod.rs:736](crates/squad-tui/src/help/mod.rs:736) | \n{} |
| [crates/squad-tui/src/help/mod.rs:743](crates/squad-tui/src/help/mod.rs:743) | Waiting for you: Participant selection\nChoose {count} eligible @names, names only, then Enter. /stop cancels selection. |
| [crates/squad-tui/src/help/mod.rs:749](crates/squad-tui/src/help/mod.rs:749) | Waiting for you: {phase_label}\n{phase_answer}\nEnter {} · or type {} · /continue \"replacement plan\" edits the plan · /stop cancels |
| [crates/squad-tui/src/help/mod.rs:754](crates/squad-tui/src/help/mod.rs:754) | Now running: {} · {phase_label}\n{phase_answer}\nA reply usually takes seconds to a few minutes; elapsed time and provider retry deadlines appear in the room. Enter waits; F6 reads earlier replies; /stop stops work.{} |
| [crates/squad-tui/src/help/mod.rs:757](crates/squad-tui/src/help/mod.rs:757) | \nF7 details |
| [crates/squad-tui/src/help/mod.rs:764](crates/squad-tui/src/help/mod.rs:764) | completeunjudged |
| [crates/squad-tui/src/help/mod.rs:765](crates/squad-tui/src/help/mod.rs:765) | \n/judge {id}: request a ruling |
| [crates/squad-tui/src/help/mod.rs:770](crates/squad-tui/src/help/mod.rs:770) | Latest result: {} · {label}\n{explanation}{terminal_repair}\n{}{judge} |
| [crates/squad-tui/src/help/mod.rs:778](crates/squad-tui/src/help/mod.rs:778) | {notice}\n/help {}: mode reference\nSee also: /help participants · budget and pending reserves |
| [crates/squad-tui/src/help/mod.rs:786](crates/squad-tui/src/help/mod.rs:786) | Left click |
| [crates/squad-tui/src/help/mod.rs:786](crates/squad-tui/src/help/mod.rs:786) | Ctrl+L |
| [crates/squad-tui/src/help/mod.rs:786](crates/squad-tui/src/help/mod.rs:786) | Ctrl+Z |
| [crates/squad-tui/src/help/mod.rs:789](crates/squad-tui/src/help/mod.rs:789) | {}: {} |
| [crates/squad-tui/src/help/mod.rs:851](crates/squad-tui/src/help/mod.rs:851) | Status details\n |
| [crates/squad-tui/src/help/mod.rs:851](crates/squad-tui/src/help/mod.rs:851) | Saved material\n |
| [crates/squad-tui/src/help/mod.rs:869](crates/squad-tui/src/help/mod.rs:869) | Status details\n |
| [crates/squad-tui/src/help/mod.rs:870](crates/squad-tui/src/help/mod.rs:870) | Saved material\n |
| [crates/squad-tui/src/help/mod.rs:871](crates/squad-tui/src/help/mod.rs:871) | \nSession: |
| [crates/squad-tui/src/help/mod.rs:900](crates/squad-tui/src/help/mod.rs:900) | $debate |
| [crates/squad-tui/src/help/mod.rs:901](crates/squad-tui/src/help/mod.rs:901) | $grill |
| [crates/squad-tui/src/help/mod.rs:902](crates/squad-tui/src/help/mod.rs:902) | $tournament |
| [crates/squad-tui/src/help/mod.rs:903](crates/squad-tui/src/help/mod.rs:903) | $census |
| [crates/squad-tui/src/help/mod.rs:904](crates/squad-tui/src/help/mod.rs:904) | $crosscheck |
| [crates/squad-tui/src/help/mod.rs:905](crates/squad-tui/src/help/mod.rs:905) | $survey |
| [crates/squad-tui/src/help/mod.rs:906](crates/squad-tui/src/help/mod.rs:906) | $probe |
| [crates/squad-tui/src/help/mod.rs:907](crates/squad-tui/src/help/mod.rs:907) | $forge |
| [crates/squad-tui/src/help/mod.rs:908](crates/squad-tui/src/help/mod.rs:908) | $forecast |
| [crates/squad-tui/src/help/mod.rs:909](crates/squad-tui/src/help/mod.rs:909) | $decide |
| [crates/squad-tui/src/help/mod.rs:910](crates/squad-tui/src/help/mod.rs:910) | $negotiate |
| [crates/squad-tui/src/help/mod.rs:911](crates/squad-tui/src/help/mod.rs:911) | $blow_it_up |
| [crates/squad-tui/src/help/mod.rs:912](crates/squad-tui/src/help/mod.rs:912) | $negative_nancy |
| [crates/squad-tui/src/help/mod.rs:913](crates/squad-tui/src/help/mod.rs:913) | $readback |
| [crates/squad-tui/src/help/mod.rs:914](crates/squad-tui/src/help/mod.rs:914) | $debug |
| [crates/squad-tui/src/help/mod.rs:915](crates/squad-tui/src/help/mod.rs:915) | $trace |
| [crates/squad-tui/src/help/mod.rs:916](crates/squad-tui/src/help/mod.rs:916) | $rank |
| [crates/squad-tui/src/help/mod.rs:917](crates/squad-tui/src/help/mod.rs:917) | $tune |
| [crates/squad-tui/src/help/mod.rs:918](crates/squad-tui/src/help/mod.rs:918) | $bass_ackwards_prd |
| [crates/squad-tui/src/help/mod.rs:919](crates/squad-tui/src/help/mod.rs:919) | $why_it_fails |

### crates/squad-tui/src/help/recovery.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/recovery.rs:81](crates/squad-tui/src/help/recovery.rs:81) | The client and server disagree about the request format. Update both to compatible versions and reconnect. |
| [crates/squad-tui/src/help/recovery.rs:84](crates/squad-tui/src/help/recovery.rs:84) | The requested service is not ready. Run squad doctor, check the configured endpoint, then reconnect or retry when it is available. |
| [crates/squad-tui/src/help/recovery.rs:87](crates/squad-tui/src/help/recovery.rs:87) | The command is not supported here. Open /help commands, choose a listed command and edit the draft. |
| [crates/squad-tui/src/help/recovery.rs:90](crates/squad-tui/src/help/recovery.rs:90) | Add @all or a configured member name before the message. Use Tab to check recipient spelling. |
| [crates/squad-tui/src/help/recovery.rs:93](crates/squad-tui/src/help/recovery.rs:93) | Shorten the input before sending it again. Keep the full material in your own file. |
| [crates/squad-tui/src/help/recovery.rs:102](crates/squad-tui/src/help/recovery.rs:102) | The source is missing or cannot be used. Select a source reply in this room or supply the material explicitly, then retry. |
| [crates/squad-tui/src/help/recovery.rs:105](crates/squad-tui/src/help/recovery.rs:105) | The selected room or session does not exist. Open /sessions and choose an existing session, or start a new one. |
| [crates/squad-tui/src/help/recovery.rs:108](crates/squad-tui/src/help/recovery.rs:108) | The saved position is no longer valid. Reopen the session and refresh its history before retrying. |
| [crates/squad-tui/src/help/recovery.rs:111](crates/squad-tui/src/help/recovery.rs:111) | This client cannot write that event. Use a supported room command or reconnect with the intended client. |
| [crates/squad-tui/src/help/recovery.rs:114](crates/squad-tui/src/help/recovery.rs:114) | That request identifier was already used for different input. Keep the original result or send the changed input as a new request. |
| [crates/squad-tui/src/help/recovery.rs:117](crates/squad-tui/src/help/recovery.rs:117) | Check configuration with squad doctor. Correct the selected configuration or credential source and restart before retrying. |
| [crates/squad-tui/src/help/recovery.rs:120](crates/squad-tui/src/help/recovery.rs:120) | The selected model cannot run this request. Use /models to choose an available model with the required capabilities, then retry. |
| [crates/squad-tui/src/help/recovery.rs:123](crates/squad-tui/src/help/recovery.rs:123) | This member already has too much queued work. Wait for it to finish, stop active work, or choose another member. |
| [crates/squad-tui/src/help/recovery.rs:126](crates/squad-tui/src/help/recovery.rs:126) | The material exceeds a selected model’s context. Choose a computed smaller plan when offered, shorten the material, or inspect limits with /models and use the offered model-change repair. |
| [crates/squad-tui/src/help/recovery.rs:129](crates/squad-tui/src/help/recovery.rs:129) | Check model configuration with squad doctor. For a failed ordinary reply, focus it before retrying; a contest must be started again after it ends. |
| [crates/squad-tui/src/help/recovery.rs:132](crates/squad-tui/src/help/recovery.rs:132) | Wait for the provider’s retry time. Retry only the failed ordinary reply; start a failed contest again after it ends. |
| [crates/squad-tui/src/help/recovery.rs:135](crates/squad-tui/src/help/recovery.rs:135) | The replies do not share a debate topic. Start a new debate with one explicit topic. |
| [crates/squad-tui/src/help/recovery.rs:138](crates/squad-tui/src/help/recovery.rs:138) | Another contest is active. Wait for it to finish or use /stop before starting another. |
| [crates/squad-tui/src/help/recovery.rs:141](crates/squad-tui/src/help/recovery.rs:141) | The requested result is not in this room. Select an existing result here or switch to the session that owns it. |
| [crates/squad-tui/src/help/recovery.rs:144](crates/squad-tui/src/help/recovery.rs:144) | The cost preview expired or the room changed. Cancel the old preview and submit the draft again for a fresh one. |
| [crates/squad-tui/src/help/recovery.rs:147](crates/squad-tui/src/help/recovery.rs:147) | The task has already moved to another step. Read its current status before answering or continuing again. |
| [crates/squad-tui/src/help/recovery.rs:153](crates/squad-tui/src/help/recovery.rs:153) | A model returned unusable output. Let remaining work finish, inspect retained evidence, then start the contest again if needed. |
| [crates/squad-tui/src/help/recovery.rs:156](crates/squad-tui/src/help/recovery.rs:156) | More than one result matches that reference. Select the intended result and use its exact reference. |
| [crates/squad-tui/src/help/recovery.rs:159](crates/squad-tui/src/help/recovery.rs:159) | This reply cannot be regenerated from the selected attempt. Select the latest reply or send a new message. |
| [crates/squad-tui/src/help/recovery.rs:162](crates/squad-tui/src/help/recovery.rs:162) | No active work needs stopping. Return to the composer and start a new task when ready. |
| [crates/squad-tui/src/help/recovery.rs:165](crates/squad-tui/src/help/recovery.rs:165) | The reply was cancelled. Up recalls your previous message so you can send it again. |
| [crates/squad-tui/src/help/recovery.rs:168](crates/squad-tui/src/help/recovery.rs:168) | The final cost or a model price is unavailable. Read accounting details; wait for receipts, or choose models with published prices before starting new work. |
| [crates/squad-tui/src/help/recovery.rs:171](crates/squad-tui/src/help/recovery.rs:171) | The selected configuration exceeds the remaining funds. Choose a fitting option below, reduce the request, or wait for the next daily reset. Approval cannot bypass the daily limit. |
| [crates/squad-tui/src/help/recovery.rs:174](crates/squad-tui/src/help/recovery.rs:174) | Storage could not accept the change. Keep your draft, free space or repair directory permissions, then retry. Reopen the session if work was interrupted. |
| [crates/squad-tui/src/help/recovery.rs:177](crates/squad-tui/src/help/recovery.rs:177) | The operation failed inside the application. Keep your draft, inspect squad doctor and the visible diagnostic, then reopen the session before retrying. |
| [crates/squad-tui/src/help/recovery.rs:180](crates/squad-tui/src/help/recovery.rs:180) | Choose exactly the requested number of eligible member names. Read the current participant list before pressing Enter again. |
| [crates/squad-tui/src/help/recovery.rs:183](crates/squad-tui/src/help/recovery.rs:183) | Too few usable answers remain. Review which models failed, then choose available models and start the contest again. |
| [crates/squad-tui/src/help/recovery.rs:191](crates/squad-tui/src/help/recovery.rs:191) | The participant count is wrong for this mode. Keep the draft and choose the number of available members shown by the refusal. |
| [crates/squad-tui/src/help/recovery.rs:194](crates/squad-tui/src/help/recovery.rs:194) | The review assignments cannot be used. Choose available participants and start the audit again. |
| [crates/squad-tui/src/help/recovery.rs:197](crates/squad-tui/src/help/recovery.rs:197) | Supply the question and evidence to investigate, then submit the corrected draft. |
| [crates/squad-tui/src/help/recovery.rs:206](crates/squad-tui/src/help/recovery.rs:206) | complete |
| [crates/squad-tui/src/help/recovery.rs:206](crates/squad-tui/src/help/recovery.rs:206) | reported |
| [crates/squad-tui/src/help/recovery.rs:206](crates/squad-tui/src/help/recovery.rs:206) | rehearsed |
| [crates/squad-tui/src/help/recovery.rs:206](crates/squad-tui/src/help/recovery.rs:206) | ranked |
| [crates/squad-tui/src/help/recovery.rs:206](crates/squad-tui/src/help/recovery.rs:206) | converged |
| [crates/squad-tui/src/help/recovery.rs:206](crates/squad-tui/src/help/recovery.rs:206) | rounds_complete |
| [crates/squad-tui/src/help/recovery.rs:207](crates/squad-tui/src/help/recovery.rs:207) | The planned work finished. Review the result before saving it or choosing another task. |
| [crates/squad-tui/src/help/recovery.rs:209](crates/squad-tui/src/help/recovery.rs:209) | reported_unruled |
| [crates/squad-tui/src/help/recovery.rs:210](crates/squad-tui/src/help/recovery.rs:210) | Findings were retained without a ruling. Read the unruled evidence before patching or relying on the report. |
| [crates/squad-tui/src/help/recovery.rs:212](crates/squad-tui/src/help/recovery.rs:212) | daily_max_reached |
| [crates/squad-tui/src/help/recovery.rs:213](crates/squad-tui/src/help/recovery.rs:213) | The daily budget stopped this run. Keep partial evidence; wait for the next reset or change the configured limit before starting again. |
| [crates/squad-tui/src/help/recovery.rs:215](crates/squad-tui/src/help/recovery.rs:215) | cancelled |
| [crates/squad-tui/src/help/recovery.rs:215](crates/squad-tui/src/help/recovery.rs:215) | stopped |
| [crates/squad-tui/src/help/recovery.rs:216](crates/squad-tui/src/help/recovery.rs:216) | Work was stopped. Keep useful partial evidence and start again when ready. |
| [crates/squad-tui/src/help/recovery.rs:218](crates/squad-tui/src/help/recovery.rs:218) | expired |
| [crates/squad-tui/src/help/recovery.rs:218](crates/squad-tui/src/help/recovery.rs:218) | plan_expired |
| [crates/squad-tui/src/help/recovery.rs:218](crates/squad-tui/src/help/recovery.rs:218) | preflight_expired |
| [crates/squad-tui/src/help/recovery.rs:219](crates/squad-tui/src/help/recovery.rs:219) | Approval expired before this run could start. Submit the draft again to get a fresh cost preview. |
| [crates/squad-tui/src/help/recovery.rs:221](crates/squad-tui/src/help/recovery.rs:221) | judge_failed |
| [crates/squad-tui/src/help/recovery.rs:221](crates/squad-tui/src/help/recovery.rs:221) | judge_attempts_exhausted |
| [crates/squad-tui/src/help/recovery.rs:222](crates/squad-tui/src/help/recovery.rs:222) | The judge could not produce a usable result. Read retained member evidence, check model availability, then start again if you need a ruling. |
| [crates/squad-tui/src/help/recovery.rs:224](crates/squad-tui/src/help/recovery.rs:224) | insufficient_attacks |
| [crates/squad-tui/src/help/recovery.rs:225](crates/squad-tui/src/help/recovery.rs:225) | Too few usable attacks arrived. Read model failures and choose available reviewers before trying again. |
| [crates/squad-tui/src/help/recovery.rs:227](crates/squad-tui/src/help/recovery.rs:227) | no_hunts |
| [crates/squad-tui/src/help/recovery.rs:228](crates/squad-tui/src/help/recovery.rs:228) | No usable findings arrived. Check reviewer failures and the supplied plan before starting again. |
| [crates/squad-tui/src/help/recovery.rs:230](crates/squad-tui/src/help/recovery.rs:230) | no_ratings |
| [crates/squad-tui/src/help/recovery.rs:231](crates/squad-tui/src/help/recovery.rs:231) | No usable ratings arrived. Review retained findings and choose available reviewers before starting again. |
| [crates/squad-tui/src/help/recovery.rs:233](crates/squad-tui/src/help/recovery.rs:233) | no_shared_rubric |
| [crates/squad-tui/src/help/recovery.rs:234](crates/squad-tui/src/help/recovery.rs:234) | A shared scoring rubric could not be fixed. Clarify the decision criteria and start again. |
| [crates/squad-tui/src/help/recovery.rs:236](crates/squad-tui/src/help/recovery.rs:236) | insufficient_hypotheses |
| [crates/squad-tui/src/help/recovery.rs:237](crates/squad-tui/src/help/recovery.rs:237) | Too few possible causes survived. Add concrete symptoms and observations, then start the investigation again. |
| [crates/squad-tui/src/help/recovery.rs:239](crates/squad-tui/src/help/recovery.rs:239) | insufficient_forecasts |
| [crates/squad-tui/src/help/recovery.rs:240](crates/squad-tui/src/help/recovery.rs:240) | Too few usable forecasts arrived. Check model failures and make the event and deadline explicit before retrying. |
| [crates/squad-tui/src/help/recovery.rs:242](crates/squad-tui/src/help/recovery.rs:242) | not_forecastable |
| [crates/squad-tui/src/help/recovery.rs:243](crates/squad-tui/src/help/recovery.rs:243) | The question cannot be forecast as written. State an observable event and a deadline, then try again. |
| [crates/squad-tui/src/help/recovery.rs:245](crates/squad-tui/src/help/recovery.rs:245) | insufficient_ballots |
| [crates/squad-tui/src/help/recovery.rs:246](crates/squad-tui/src/help/recovery.rs:246) | Too few usable votes arrived. Review available drafts and model failures before starting again. |
| [crates/squad-tui/src/help/recovery.rs:248](crates/squad-tui/src/help/recovery.rs:248) | insufficient_drafts |
| [crates/squad-tui/src/help/recovery.rs:249](crates/squad-tui/src/help/recovery.rs:249) | Too few drafts arrived to combine. Choose available authors and start again. |
| [crates/squad-tui/src/help/recovery.rs:251](crates/squad-tui/src/help/recovery.rs:251) | empty_claims |
| [crates/squad-tui/src/help/recovery.rs:252](crates/squad-tui/src/help/recovery.rs:252) | No claims could be extracted. Supply source text that addresses your question, then start again. |
| [crates/squad-tui/src/help/recovery.rs:254](crates/squad-tui/src/help/recovery.rs:254) | insufficient_extractions |
| [crates/squad-tui/src/help/recovery.rs:255](crates/squad-tui/src/help/recovery.rs:255) | Too few source extractions were usable. Check the supplied sources and model failures before starting again. |
| [crates/squad-tui/src/help/recovery.rs:257](crates/squad-tui/src/help/recovery.rs:257) | insufficient_done |
| [crates/squad-tui/src/help/recovery.rs:257](crates/squad-tui/src/help/recovery.rs:257) | no_shared_done |
| [crates/squad-tui/src/help/recovery.rs:258](crates/squad-tui/src/help/recovery.rs:258) | The desired outcome could not be agreed. State a concrete success condition and start again. |
| [crates/squad-tui/src/help/recovery.rs:260](crates/squad-tui/src/help/recovery.rs:260) | insufficient_trees |
| [crates/squad-tui/src/help/recovery.rs:261](crates/squad-tui/src/help/recovery.rs:261) | Too few requirement plans arrived. Review model failures and choose available authors before starting again. |
| [crates/squad-tui/src/help/recovery.rs:263](crates/squad-tui/src/help/recovery.rs:263) | insufficient_comparisons |
| [crates/squad-tui/src/help/recovery.rs:264](crates/squad-tui/src/help/recovery.rs:264) | Too few item comparisons arrived. Check item separation and model failures before starting again. |
| [crates/squad-tui/src/help/recovery.rs:266](crates/squad-tui/src/help/recovery.rs:266) | insufficient_maps |
| [crates/squad-tui/src/help/recovery.rs:267](crates/squad-tui/src/help/recovery.rs:267) | Too few interest maps arrived. Make both sides and their constraints explicit before trying again. |
| [crates/squad-tui/src/help/recovery.rs:269](crates/squad-tui/src/help/recovery.rs:269) | insufficient_readings |
| [crates/squad-tui/src/help/recovery.rs:269](crates/squad-tui/src/help/recovery.rs:269) | no_readings_chosen |
| [crates/squad-tui/src/help/recovery.rs:270](crates/squad-tui/src/help/recovery.rs:270) | Too few readings were usable. Clarify the specification and choose available readers before starting again. |
| [crates/squad-tui/src/help/recovery.rs:272](crates/squad-tui/src/help/recovery.rs:272) | holdout_unavailable |
| [crates/squad-tui/src/help/recovery.rs:273](crates/squad-tui/src/help/recovery.rs:273) | Held-out evaluation could not finish. Keep the candidate prompt, but do not treat training scores as held-out evidence. |
| [crates/squad-tui/src/help/recovery.rs:275](crates/squad-tui/src/help/recovery.rs:275) | insufficient_cases |
| [crates/squad-tui/src/help/recovery.rs:276](crates/squad-tui/src/help/recovery.rs:276) | Too few evaluation cases were usable. Supply a clearer task and examples before tuning again. |
| [crates/squad-tui/src/help/recovery.rs:278](crates/squad-tui/src/help/recovery.rs:278) | failed |
| [crates/squad-tui/src/help/recovery.rs:279](crates/squad-tui/src/help/recovery.rs:279) | The run could not finish. Read its diagnostic and partial evidence before starting it again. |
| [crates/squad-tui/src/help/recovery.rs:293](crates/squad-tui/src/help/recovery.rs:293) | Why this run ended: {cause}\nReview retained evidence before starting again. Use /save when a result is available, or /export room to keep the transcript. Ctrl+C exits. |
| [crates/squad-tui/src/help/recovery.rs:305](crates/squad-tui/src/help/recovery.rs:305) | Esc |
| [crates/squad-tui/src/help/recovery.rs:306](crates/squad-tui/src/help/recovery.rs:306) | Close this notice; keep the draft |
| [crates/squad-tui/src/help/recovery.rs:314](crates/squad-tui/src/help/recovery.rs:314) | Read the repair above, then edit the draft |
| [crates/squad-tui/src/help/recovery.rs:320](crates/squad-tui/src/help/recovery.rs:320) | displayOnly |
| [crates/squad-tui/src/help/recovery.rs:328](crates/squad-tui/src/help/recovery.rs:328) | Fix the rejected key before starting again. Run squad doctor, correct the configured key, then return to this retained result. |
| [crates/squad-tui/src/help/recovery.rs:331](crates/squad-tui/src/help/recovery.rs:331) | Wait for the provider's retry-after time, then retry or choose another model. Your result and material are kept. |
| [crates/squad-tui/src/help/recovery.rs:334](crates/squad-tui/src/help/recovery.rs:334) | The provider timed out. Retry later or choose another model. Your result and material are kept. |
| [crates/squad-tui/src/help/recovery.rs:337](crates/squad-tui/src/help/recovery.rs:337) | The connection dropped. Check the connection and reconnect to the saved session, then use its offered retry or model-change choice. Your material is kept. |

### crates/squad-tui/src/help/setup.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/setup.rs:4](crates/squad-tui/src/help/setup.rs:4) | The validated key cannot be saved safely. Choose session-only or use another key. |
| [crates/squad-tui/src/help/setup.rs:5](crates/squad-tui/src/help/setup.rs:5) | The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup. |
| [crates/squad-tui/src/help/setup.rs:8](crates/squad-tui/src/help/setup.rs:8) | Cannot create a private key file. Choose another file or session-only. |
| [crates/squad-tui/src/help/setup.rs:9](crates/squad-tui/src/help/setup.rs:9) | The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup. |
| [crates/squad-tui/src/help/setup.rs:12](crates/squad-tui/src/help/setup.rs:12) | Cannot save the validated key. Choose another file or session-only. |
| [crates/squad-tui/src/help/setup.rs:13](crates/squad-tui/src/help/setup.rs:13) | The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup. |
| [crates/squad-tui/src/help/setup.rs:16](crates/squad-tui/src/help/setup.rs:16) | Cannot atomically save the validated key. Choose another file or session-only. |
| [crates/squad-tui/src/help/setup.rs:17](crates/squad-tui/src/help/setup.rs:17) | The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup. |
| [crates/squad-tui/src/help/setup.rs:20](crates/squad-tui/src/help/setup.rs:20) | Cannot read the existing settings to preserve them. Choose another file or session-only. |
| [crates/squad-tui/src/help/setup.rs:21](crates/squad-tui/src/help/setup.rs:21) | The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup. |
| [crates/squad-tui/src/help/setup.rs:24](crates/squad-tui/src/help/setup.rs:24) | Cannot read model availability choices. |
| [crates/squad-tui/src/help/setup.rs:25](crates/squad-tui/src/help/setup.rs:25) | Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. The key is only in memory. Enter explicitly saves it and exits, p opens paid consent without saving, and Esc or q exits without saving. |
| [crates/squad-tui/src/help/setup.rs:28](crates/squad-tui/src/help/setup.rs:28) | Cannot draw model availability choices. |
| [crates/squad-tui/src/help/setup.rs:29](crates/squad-tui/src/help/setup.rs:29) | Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. The key is only in memory. Enter explicitly saves it and exits, p opens paid consent without saving, and Esc or q exits without saving. |
| [crates/squad-tui/src/help/setup.rs:32](crates/squad-tui/src/help/setup.rs:32) | The parent path is not a directory. Choose another file or continue session-only. |
| [crates/squad-tui/src/help/setup.rs:33](crates/squad-tui/src/help/setup.rs:33) | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. |
| [crates/squad-tui/src/help/setup.rs:36](crates/squad-tui/src/help/setup.rs:36) | The settings file is read-only. Choose another file or continue session-only. |
| [crates/squad-tui/src/help/setup.rs:37](crates/squad-tui/src/help/setup.rs:37) | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. |
| [crates/squad-tui/src/help/setup.rs:40](crates/squad-tui/src/help/setup.rs:40) | This input file cannot store private settings. Choose another file or continue session-only. |
| [crates/squad-tui/src/help/setup.rs:41](crates/squad-tui/src/help/setup.rs:41) | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. |
| [crates/squad-tui/src/help/setup.rs:44](crates/squad-tui/src/help/setup.rs:44) | The settings directory is read-only. Choose another file or continue session-only. |
| [crates/squad-tui/src/help/setup.rs:45](crates/squad-tui/src/help/setup.rs:45) | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. |
| [crates/squad-tui/src/help/setup.rs:48](crates/squad-tui/src/help/setup.rs:48) | Choose a regular settings file, or continue session-only. |
| [crates/squad-tui/src/help/setup.rs:49](crates/squad-tui/src/help/setup.rs:49) | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. |
| [crates/squad-tui/src/help/setup.rs:52](crates/squad-tui/src/help/setup.rs:52) | Cannot draw judge recovery choices. |
| [crates/squad-tui/src/help/setup.rs:53](crates/squad-tui/src/help/setup.rs:53) | Use a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. |
| [crates/squad-tui/src/help/setup.rs:56](crates/squad-tui/src/help/setup.rs:56) | Cannot draw exhausted member recovery. |
| [crates/squad-tui/src/help/setup.rs:57](crates/squad-tui/src/help/setup.rs:57) | Use a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. |
| [crates/squad-tui/src/help/setup.rs:60](crates/squad-tui/src/help/setup.rs:60) | Cannot draw judge selection. |
| [crates/squad-tui/src/help/setup.rs:61](crates/squad-tui/src/help/setup.rs:61) | Use a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. |
| [crates/squad-tui/src/help/setup.rs:64](crates/squad-tui/src/help/setup.rs:64) | Cannot read exhausted recovery input. |
| [crates/squad-tui/src/help/setup.rs:65](crates/squad-tui/src/help/setup.rs:65) | Check terminal input in a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. |
| [crates/squad-tui/src/help/setup.rs:68](crates/squad-tui/src/help/setup.rs:68) | Cannot read judge selection. |
| [crates/squad-tui/src/help/setup.rs:69](crates/squad-tui/src/help/setup.rs:69) | Check terminal input in a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. |
| [crates/squad-tui/src/help/setup.rs:72](crates/squad-tui/src/help/setup.rs:72) | Cannot read judge recovery choices. |
| [crates/squad-tui/src/help/setup.rs:73](crates/squad-tui/src/help/setup.rs:73) | Check terminal input in a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room. |
| [crates/squad-tui/src/help/setup.rs:76](crates/squad-tui/src/help/setup.rs:76) | Judge repair requires an active room. |
| [crates/squad-tui/src/help/setup.rs:77](crates/squad-tui/src/help/setup.rs:77) | Resume an active saved room with squad -r <session-id>, then choose Change the judge from its failed PRD. The existing members and saved trees are kept; Esc or q returns without changing the judge. |
| [crates/squad-tui/src/help/setup.rs:80](crates/squad-tui/src/help/setup.rs:80) | Cannot draw setup choices. |
| [crates/squad-tui/src/help/setup.rs:81](crates/squad-tui/src/help/setup.rs:81) | Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. Nothing is saved until you explicitly choose to save. Continue setup is the safe default when the choices can be displayed. |
| [crates/squad-tui/src/help/setup.rs:84](crates/squad-tui/src/help/setup.rs:84) | Cannot read setup choices. |
| [crates/squad-tui/src/help/setup.rs:85](crates/squad-tui/src/help/setup.rs:85) | Check terminal input and restart squad setup. Nothing is saved until you explicitly choose to save. Enter or Esc keeps editing when the choices can accept input; q explicitly quits setup. |
| [crates/squad-tui/src/help/setup.rs:88](crates/squad-tui/src/help/setup.rs:88) | Cannot create configuration directory. |
| [crates/squad-tui/src/help/setup.rs:89](crates/squad-tui/src/help/setup.rs:89) | Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. |
| [crates/squad-tui/src/help/setup.rs:92](crates/squad-tui/src/help/setup.rs:92) | Cannot create private configuration. |
| [crates/squad-tui/src/help/setup.rs:93](crates/squad-tui/src/help/setup.rs:93) | Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. |
| [crates/squad-tui/src/help/setup.rs:96](crates/squad-tui/src/help/setup.rs:96) | Cannot draw catalog update. |
| [crates/squad-tui/src/help/setup.rs:97](crates/squad-tui/src/help/setup.rs:97) | Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. |
| [crates/squad-tui/src/help/setup.rs:100](crates/squad-tui/src/help/setup.rs:100) | Cannot draw model picker. |
| [crates/squad-tui/src/help/setup.rs:101](crates/squad-tui/src/help/setup.rs:101) | Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. |
| [crates/squad-tui/src/help/setup.rs:104](crates/squad-tui/src/help/setup.rs:104) | Cannot draw setup scan. |
| [crates/squad-tui/src/help/setup.rs:105](crates/squad-tui/src/help/setup.rs:105) | Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. |
| [crates/squad-tui/src/help/setup.rs:108](crates/squad-tui/src/help/setup.rs:108) | Cannot draw setup. |
| [crates/squad-tui/src/help/setup.rs:109](crates/squad-tui/src/help/setup.rs:109) | Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. |
| [crates/squad-tui/src/help/setup.rs:112](crates/squad-tui/src/help/setup.rs:112) | Cannot prepare existing settings privately. |
| [crates/squad-tui/src/help/setup.rs:113](crates/squad-tui/src/help/setup.rs:113) | Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. |
| [crates/squad-tui/src/help/setup.rs:116](crates/squad-tui/src/help/setup.rs:116) | Cannot read catalog input. |
| [crates/squad-tui/src/help/setup.rs:117](crates/squad-tui/src/help/setup.rs:117) | Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. |
| [crates/squad-tui/src/help/setup.rs:120](crates/squad-tui/src/help/setup.rs:120) | Cannot read configuration file. |
| [crates/squad-tui/src/help/setup.rs:121](crates/squad-tui/src/help/setup.rs:121) | Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. |
| [crates/squad-tui/src/help/setup.rs:124](crates/squad-tui/src/help/setup.rs:124) | Cannot read existing settings; choose a new --env-file for setup. |
| [crates/squad-tui/src/help/setup.rs:125](crates/squad-tui/src/help/setup.rs:125) | Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. |
| [crates/squad-tui/src/help/setup.rs:128](crates/squad-tui/src/help/setup.rs:128) | Cannot read picker input. |
| [crates/squad-tui/src/help/setup.rs:129](crates/squad-tui/src/help/setup.rs:129) | Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. |
| [crates/squad-tui/src/help/setup.rs:132](crates/squad-tui/src/help/setup.rs:132) | Cannot read price-check input. |
| [crates/squad-tui/src/help/setup.rs:133](crates/squad-tui/src/help/setup.rs:133) | Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. |
| [crates/squad-tui/src/help/setup.rs:136](crates/squad-tui/src/help/setup.rs:136) | Cannot read scan input. |
| [crates/squad-tui/src/help/setup.rs:137](crates/squad-tui/src/help/setup.rs:137) | Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. |
| [crates/squad-tui/src/help/setup.rs:140](crates/squad-tui/src/help/setup.rs:140) | Cannot read setup input. |
| [crates/squad-tui/src/help/setup.rs:141](crates/squad-tui/src/help/setup.rs:141) | Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. |
| [crates/squad-tui/src/help/setup.rs:144](crates/squad-tui/src/help/setup.rs:144) | Cannot replace configuration. |
| [crates/squad-tui/src/help/setup.rs:145](crates/squad-tui/src/help/setup.rs:145) | Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. |
| [crates/squad-tui/src/help/setup.rs:148](crates/squad-tui/src/help/setup.rs:148) | Cannot save configuration. |
| [crates/squad-tui/src/help/setup.rs:149](crates/squad-tui/src/help/setup.rs:149) | Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. |
| [crates/squad-tui/src/help/setup.rs:152](crates/squad-tui/src/help/setup.rs:152) | Cannot start setup screen. |
| [crates/squad-tui/src/help/setup.rs:153](crates/squad-tui/src/help/setup.rs:153) | Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. |
| [crates/squad-tui/src/help/setup.rs:156](crates/squad-tui/src/help/setup.rs:156) | Cannot start setup terminal. |
| [crates/squad-tui/src/help/setup.rs:157](crates/squad-tui/src/help/setup.rs:157) | Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later. |
| [crates/squad-tui/src/help/setup.rs:160](crates/squad-tui/src/help/setup.rs:160) | Could not reach OpenRouter; check connectivity and retry. |
| [crates/squad-tui/src/help/setup.rs:161](crates/squad-tui/src/help/setup.rs:161) | Open Quit setup choices with Esc, check connectivity and system TLS with squad doctor --online, then restart setup. This check has not saved a new key; existing settings are kept. |
| [crates/squad-tui/src/help/setup.rs:164](crates/squad-tui/src/help/setup.rs:164) | Existing settings need repair. Run squad setup --env-file with a new writable file path. |
| [crates/squad-tui/src/help/setup.rs:165](crates/squad-tui/src/help/setup.rs:165) | Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. |
| [crates/squad-tui/src/help/setup.rs:168](crates/squad-tui/src/help/setup.rs:168) | HTTP client unavailable. |
| [crates/squad-tui/src/help/setup.rs:169](crates/squad-tui/src/help/setup.rs:169) | Open Quit setup choices with Esc, check connectivity and system TLS with squad doctor --online, then restart setup. This check has not saved a new key; existing settings are kept. |
| [crates/squad-tui/src/help/setup.rs:172](crates/squad-tui/src/help/setup.rs:172) | Invalid candidate nick. |
| [crates/squad-tui/src/help/setup.rs:173](crates/squad-tui/src/help/setup.rs:173) | The catalog contains an invalid member name. Refresh with squad catalog and restart setup using valid catalog entries. Nothing was saved. |
| [crates/squad-tui/src/help/setup.rs:176](crates/squad-tui/src/help/setup.rs:176) | Invalid configuration path. |
| [crates/squad-tui/src/help/setup.rs:177](crates/squad-tui/src/help/setup.rs:177) | Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. |
| [crates/squad-tui/src/help/setup.rs:180](crates/squad-tui/src/help/setup.rs:180) | Invalid key format. |
| [crates/squad-tui/src/help/setup.rs:181](crates/squad-tui/src/help/setup.rs:181) | Paste a valid key without spaces, then press Enter. This check has not saved a new key; existing settings are kept. Esc opens Quit setup choices; Continue setup is selected. |
| [crates/squad-tui/src/help/setup.rs:184](crates/squad-tui/src/help/setup.rs:184) | Invalid key response; retry. |
| [crates/squad-tui/src/help/setup.rs:185](crates/squad-tui/src/help/setup.rs:185) | The provider did not return a usable key check. Press Enter to check again after the provider recovers, or open Quit setup choices with Esc. |
| [crates/squad-tui/src/help/setup.rs:188](crates/squad-tui/src/help/setup.rs:188) | Invalid provider URL. |
| [crates/squad-tui/src/help/setup.rs:189](crates/squad-tui/src/help/setup.rs:189) | Open Quit setup choices with Esc and correct OPENROUTER_BASE_URL to an HTTP or HTTPS endpoint without a username or password. Restart setup after correcting the endpoint. |
| [crates/squad-tui/src/help/setup.rs:192](crates/squad-tui/src/help/setup.rs:192) | Key rejected; create or paste another key. |
| [crates/squad-tui/src/help/setup.rs:193](crates/squad-tui/src/help/setup.rs:193) | Paste a valid key without spaces, then press Enter. This check has not saved a new key; existing settings are kept. Esc opens Quit setup choices; Continue setup is selected. |
| [crates/squad-tui/src/help/setup.rs:196](crates/squad-tui/src/help/setup.rs:196) | No free models available; retry catalog update. |
| [crates/squad-tui/src/help/setup.rs:197](crates/squad-tui/src/help/setup.rs:197) | Run squad doctor --online to check catalog access, then restart squad setup. Choose available free models or explicitly approve a paid scan when offered. |
| [crates/squad-tui/src/help/setup.rs:200](crates/squad-tui/src/help/setup.rs:200) | Paste a key without whitespace. |
| [crates/squad-tui/src/help/setup.rs:201](crates/squad-tui/src/help/setup.rs:201) | Paste a valid key without spaces, then press Enter. This check has not saved a new key; existing settings are kept. Esc opens Quit setup choices; Continue setup is selected. |
| [crates/squad-tui/src/help/setup.rs:204](crates/squad-tui/src/help/setup.rs:204) | Provider error; try again. |
| [crates/squad-tui/src/help/setup.rs:205](crates/squad-tui/src/help/setup.rs:205) | The provider did not return a usable key check. Press Enter to check again after the provider recovers, or open Quit setup choices with Esc. |
| [crates/squad-tui/src/help/setup.rs:208](crates/squad-tui/src/help/setup.rs:208) | Rate limited; wait and try again. |
| [crates/squad-tui/src/help/setup.rs:209](crates/squad-tui/src/help/setup.rs:209) | Wait for the provider retry time before pressing Enter again. Esc exits without saving; retrying immediately may hit the same limit. |
| [crates/squad-tui/src/help/setup.rs:212](crates/squad-tui/src/help/setup.rs:212) | Setup destination must be a regular configuration file; choose --env-file with a writable file path. |
| [crates/squad-tui/src/help/setup.rs:213](crates/squad-tui/src/help/setup.rs:213) | Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry. |

### crates/squad-tui/src/help/states.rs

| Source | Collected text/template |
|---|---|
| [crates/squad-tui/src/help/states.rs:26](crates/squad-tui/src/help/states.rs:26) | phase serialization |
| [crates/squad-tui/src/help/states.rs:27](crates/squad-tui/src/help/states.rs:27) | phase string |
| [crates/squad-tui/src/help/states.rs:371](crates/squad-tui/src/help/states.rs:371) | Preflight |
| [crates/squad-tui/src/help/states.rs:371](crates/squad-tui/src/help/states.rs:371) | Preparing |
| [crates/squad-tui/src/help/states.rs:371](crates/squad-tui/src/help/states.rs:371) | AwaitingConfirmation |
| [crates/squad-tui/src/help/states.rs:372](crates/squad-tui/src/help/states.rs:372) | Review the participants and cost. Cancel is the default; y approves when confirmation is required. |
| [crates/squad-tui/src/help/states.rs:374](crates/squad-tui/src/help/states.rs:374) | WaitingForParticipants |
| [crates/squad-tui/src/help/states.rs:374](crates/squad-tui/src/help/states.rs:374) | WaitingForDebaters |
| [crates/squad-tui/src/help/states.rs:374](crates/squad-tui/src/help/states.rs:374) | WaitingForEntrants |
| [crates/squad-tui/src/help/states.rs:374](crates/squad-tui/src/help/states.rs:374) | AwaitingPick |
| [crates/squad-tui/src/help/states.rs:375](crates/squad-tui/src/help/states.rs:375) | Choose the eligible member names and press Enter. Use /stop to cancel this selection. |
| [crates/squad-tui/src/help/states.rs:377](crates/squad-tui/src/help/states.rs:377) | WaitingForPlan |
| [crates/squad-tui/src/help/states.rs:378](crates/squad-tui/src/help/states.rs:378) | Read the findings. /continue keeps this plan; /continue \"replacement plan\" revises it. /stop cancels. |
| [crates/squad-tui/src/help/states.rs:380](crates/squad-tui/src/help/states.rs:380) | AwaitingHuman |
| [crates/squad-tui/src/help/states.rs:380](crates/squad-tui/src/help/states.rs:380) | WaitingForHuman |
| [crates/squad-tui/src/help/states.rs:380](crates/squad-tui/src/help/states.rs:380) | HumanReview |
| [crates/squad-tui/src/help/states.rs:381](crates/squad-tui/src/help/states.rs:381) | Read the pending question and answer with /answer. Use /continue only after checking what skipping this answer means. |
| [crates/squad-tui/src/help/states.rs:383](crates/squad-tui/src/help/states.rs:383) | Complete |
| [crates/squad-tui/src/help/states.rs:383](crates/squad-tui/src/help/states.rs:383) | Completed |
| [crates/squad-tui/src/help/states.rs:384](crates/squad-tui/src/help/states.rs:384) | Review the result. Save useful evidence with /save, or start another task. |
| [crates/squad-tui/src/help/states.rs:386](crates/squad-tui/src/help/states.rs:386) | CompleteUnjudged |
| [crates/squad-tui/src/help/states.rs:387](crates/squad-tui/src/help/states.rs:387) | Arguments are ready without a ruling. Review them or request a judge with the contest identifier. |
| [crates/squad-tui/src/help/states.rs:389](crates/squad-tui/src/help/states.rs:389) | Failed |
| [crates/squad-tui/src/help/states.rs:390](crates/squad-tui/src/help/states.rs:390) | The contest could not finish. Inspect the failure and retained evidence before starting it again. |
| [crates/squad-tui/src/help/states.rs:392](crates/squad-tui/src/help/states.rs:392) | Stopped |
| [crates/squad-tui/src/help/states.rs:392](crates/squad-tui/src/help/states.rs:392) | Cancelled |
| [crates/squad-tui/src/help/states.rs:392](crates/squad-tui/src/help/states.rs:392) | Expired |
| [crates/squad-tui/src/help/states.rs:392](crates/squad-tui/src/help/states.rs:392) | Rejected |
| [crates/squad-tui/src/help/states.rs:393](crates/squad-tui/src/help/states.rs:393) | The contest has ended. Review partial evidence or start again; no further answer is required. |
| [crates/squad-tui/src/help/states.rs:395](crates/squad-tui/src/help/states.rs:395) | Attacking |
| [crates/squad-tui/src/help/states.rs:396](crates/squad-tui/src/help/states.rs:396) | Models are finding reasons the plan could fail. Read progress or use /stop to end this run. |
| [crates/squad-tui/src/help/states.rs:398](crates/squad-tui/src/help/states.rs:398) | Revising |
| [crates/squad-tui/src/help/states.rs:398](crates/squad-tui/src/help/states.rs:398) | Rewriting |
| [crates/squad-tui/src/help/states.rs:399](crates/squad-tui/src/help/states.rs:399) | The plan is being revised from the findings. Wait for the revised version or use /stop. |
| [crates/squad-tui/src/help/states.rs:401](crates/squad-tui/src/help/states.rs:401) | Judging |
| [crates/squad-tui/src/help/states.rs:401](crates/squad-tui/src/help/states.rs:401) | FinalJudging |
| [crates/squad-tui/src/help/states.rs:401](crates/squad-tui/src/help/states.rs:401) | Ruling |
| [crates/squad-tui/src/help/states.rs:402](crates/squad-tui/src/help/states.rs:402) | The judge is reviewing the evidence. Wait for the ruling or use /stop. |
| [crates/squad-tui/src/help/states.rs:404](crates/squad-tui/src/help/states.rs:404) | Voting |
| [crates/squad-tui/src/help/states.rs:404](crates/squad-tui/src/help/states.rs:404) | Votes are being collected. Review received votes in details or use /stop. |
| [crates/squad-tui/src/help/states.rs:405](crates/squad-tui/src/help/states.rs:405) | Reporting |
| [crates/squad-tui/src/help/states.rs:405](crates/squad-tui/src/help/states.rs:405) | The final report is being prepared. Wait for the result or use /stop. |
| [crates/squad-tui/src/help/states.rs:406](crates/squad-tui/src/help/states.rs:406) | RoundRunning |
| [crates/squad-tui/src/help/states.rs:406](crates/squad-tui/src/help/states.rs:406) | Debaters are writing this round. Read their replies or use /stop. |
| [crates/squad-tui/src/help/states.rs:407](crates/squad-tui/src/help/states.rs:407) | RoundCommitting |
| [crates/squad-tui/src/help/states.rs:408](crates/squad-tui/src/help/states.rs:408) | This round is being recorded before the next begins. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:410](crates/squad-tui/src/help/states.rs:410) | Stopping |
| [crates/squad-tui/src/help/states.rs:411](crates/squad-tui/src/help/states.rs:411) | Stopping is in progress. Wait for the final status; partial evidence stays in the room. |
| [crates/squad-tui/src/help/states.rs:413](crates/squad-tui/src/help/states.rs:413) | Questioning |
| [crates/squad-tui/src/help/states.rs:413](crates/squad-tui/src/help/states.rs:413) | Reviewers are preparing questions about the plan. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:414](crates/squad-tui/src/help/states.rs:414) | Answering |
| [crates/squad-tui/src/help/states.rs:414](crates/squad-tui/src/help/states.rs:414) | Models are writing answers. Read replies as they arrive or use /stop. |
| [crates/squad-tui/src/help/states.rs:415](crates/squad-tui/src/help/states.rs:415) | Rebuilding |
| [crates/squad-tui/src/help/states.rs:416](crates/squad-tui/src/help/states.rs:416) | The author is rebuilding the plan from questions and answers. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:418](crates/squad-tui/src/help/states.rs:418) | Eliminating |
| [crates/squad-tui/src/help/states.rs:419](crates/squad-tui/src/help/states.rs:419) | The weakest entries or explanations are being removed. Review the surviving evidence or use /stop. |
| [crates/squad-tui/src/help/states.rs:421](crates/squad-tui/src/help/states.rs:421) | Hunting |
| [crates/squad-tui/src/help/states.rs:421](crates/squad-tui/src/help/states.rs:421) | Models are looking for independent findings in the plan. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:422](crates/squad-tui/src/help/states.rs:422) | Merging |
| [crates/squad-tui/src/help/states.rs:423](crates/squad-tui/src/help/states.rs:423) | Overlapping findings are being combined. Wait for the combined evidence or use /stop. |
| [crates/squad-tui/src/help/states.rs:425](crates/squad-tui/src/help/states.rs:425) | Rating |
| [crates/squad-tui/src/help/states.rs:425](crates/squad-tui/src/help/states.rs:425) | Models are rating the findings. Wait for the ratings or use /stop. |
| [crates/squad-tui/src/help/states.rs:426](crates/squad-tui/src/help/states.rs:426) | Finalizing |
| [crates/squad-tui/src/help/states.rs:426](crates/squad-tui/src/help/states.rs:426) | The result is being finalized. Wait for the next review or use /stop. |
| [crates/squad-tui/src/help/states.rs:427](crates/squad-tui/src/help/states.rs:427) | Extracting |
| [crates/squad-tui/src/help/states.rs:427](crates/squad-tui/src/help/states.rs:427) | Claims are being extracted from the supplied material. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:428](crates/squad-tui/src/help/states.rs:428) | Inventorying |
| [crates/squad-tui/src/help/states.rs:428](crates/squad-tui/src/help/states.rs:428) | Evidence is being inventoried before review. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:429](crates/squad-tui/src/help/states.rs:429) | BuildingGrid |
| [crates/squad-tui/src/help/states.rs:429](crates/squad-tui/src/help/states.rs:429) | The claim review grid is being built. Wait for reviews or use /stop. |
| [crates/squad-tui/src/help/states.rs:430](crates/squad-tui/src/help/states.rs:430) | Reviewing |
| [crates/squad-tui/src/help/states.rs:431](crates/squad-tui/src/help/states.rs:431) | Models are reviewing the proposed result. Wait for their findings or use /stop. |
| [crates/squad-tui/src/help/states.rs:433](crates/squad-tui/src/help/states.rs:433) | Auditing |
| [crates/squad-tui/src/help/states.rs:433](crates/squad-tui/src/help/states.rs:433) | The evidence is being audited for gaps. Wait for the ruling or use /stop. |
| [crates/squad-tui/src/help/states.rs:434](crates/squad-tui/src/help/states.rs:434) | Collecting |
| [crates/squad-tui/src/help/states.rs:434](crates/squad-tui/src/help/states.rs:434) | Independent answers are being collected. Read replies or use /stop. |
| [crates/squad-tui/src/help/states.rs:435](crates/squad-tui/src/help/states.rs:435) | Selecting |
| [crates/squad-tui/src/help/states.rs:436](crates/squad-tui/src/help/states.rs:436) | The next claims or tests are being selected. Wait for the next step or use /stop. |
| [crates/squad-tui/src/help/states.rs:438](crates/squad-tui/src/help/states.rs:438) | Revoting |
| [crates/squad-tui/src/help/states.rs:439](crates/squad-tui/src/help/states.rs:439) | Models are voting again on selected claims. Wait for the final votes or use /stop. |
| [crates/squad-tui/src/help/states.rs:441](crates/squad-tui/src/help/states.rs:441) | Proposing |
| [crates/squad-tui/src/help/states.rs:441](crates/squad-tui/src/help/states.rs:441) | Models are proposing explanations. Wait for predictions or use /stop. |
| [crates/squad-tui/src/help/states.rs:442](crates/squad-tui/src/help/states.rs:442) | Predicting |
| [crates/squad-tui/src/help/states.rs:443](crates/squad-tui/src/help/states.rs:443) | Models are predicting what each explanation would imply. Wait for the report or use /stop. |
| [crates/squad-tui/src/help/states.rs:445](crates/squad-tui/src/help/states.rs:445) | Drafting |
| [crates/squad-tui/src/help/states.rs:445](crates/squad-tui/src/help/states.rs:445) | Independent drafts are being written. Wait to compare them or use /stop. |
| [crates/squad-tui/src/help/states.rs:446](crates/squad-tui/src/help/states.rs:446) | Ranking |
| [crates/squad-tui/src/help/states.rs:446](crates/squad-tui/src/help/states.rs:446) | Drafts are being ranked before combination. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:447](crates/squad-tui/src/help/states.rs:447) | Fusing |
| [crates/squad-tui/src/help/states.rs:448](crates/squad-tui/src/help/states.rs:448) | The strongest parts of the drafts are being combined. Wait for the artifact or use /stop. |
| [crates/squad-tui/src/help/states.rs:450](crates/squad-tui/src/help/states.rs:450) | Framing |
| [crates/squad-tui/src/help/states.rs:450](crates/squad-tui/src/help/states.rs:450) | The future event and deadline are being made precise. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:451](crates/squad-tui/src/help/states.rs:451) | Forecasting |
| [crates/squad-tui/src/help/states.rs:452](crates/squad-tui/src/help/states.rs:452) | Models are estimating probabilities independently. Wait for revisions or use /stop. |
| [crates/squad-tui/src/help/states.rs:454](crates/squad-tui/src/help/states.rs:454) | Aggregating |
| [crates/squad-tui/src/help/states.rs:455](crates/squad-tui/src/help/states.rs:455) | Independent scores are being combined. Wait for explanations or use /stop. |
| [crates/squad-tui/src/help/states.rs:457](crates/squad-tui/src/help/states.rs:457) | Explaining |
| [crates/squad-tui/src/help/states.rs:458](crates/squad-tui/src/help/states.rs:458) | Models are explaining the combined result. Wait for the report or use /stop. |
| [crates/squad-tui/src/help/states.rs:460](crates/squad-tui/src/help/states.rs:460) | ProposingOptions |
| [crates/squad-tui/src/help/states.rs:461](crates/squad-tui/src/help/states.rs:461) | Possible choices are being proposed. Wait for the shortlist or use /stop. |
| [crates/squad-tui/src/help/states.rs:463](crates/squad-tui/src/help/states.rs:463) | Shortlisting |
| [crates/squad-tui/src/help/states.rs:463](crates/squad-tui/src/help/states.rs:463) | The options are being narrowed. Wait for criteria or use /stop. |
| [crates/squad-tui/src/help/states.rs:464](crates/squad-tui/src/help/states.rs:464) | ProposingCriteria |
| [crates/squad-tui/src/help/states.rs:465](crates/squad-tui/src/help/states.rs:465) | Models are proposing the scoring criteria. Wait for the rubric or use /stop. |
| [crates/squad-tui/src/help/states.rs:467](crates/squad-tui/src/help/states.rs:467) | Freezing |
| [crates/squad-tui/src/help/states.rs:467](crates/squad-tui/src/help/states.rs:467) | The evaluation rules are being fixed before scoring. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:468](crates/squad-tui/src/help/states.rs:468) | Scoring |
| [crates/squad-tui/src/help/states.rs:468](crates/squad-tui/src/help/states.rs:468) | Models are scoring against the fixed criteria. Wait for scores or use /stop. |
| [crates/squad-tui/src/help/states.rs:469](crates/squad-tui/src/help/states.rs:469) | Computing |
| [crates/squad-tui/src/help/states.rs:469](crates/squad-tui/src/help/states.rs:469) | The final decision scores are being computed. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:470](crates/squad-tui/src/help/states.rs:470) | Mapping |
| [crates/squad-tui/src/help/states.rs:471](crates/squad-tui/src/help/states.rs:471) | Models are mapping each side’s interests. Wait for private briefs or use /stop. |
| [crates/squad-tui/src/help/states.rs:473](crates/squad-tui/src/help/states.rs:473) | Briefing |
| [crates/squad-tui/src/help/states.rs:474](crates/squad-tui/src/help/states.rs:474) | Private negotiation roles are being prepared. Wait for packages or use /stop. |
| [crates/squad-tui/src/help/states.rs:476](crates/squad-tui/src/help/states.rs:476) | Packaging |
| [crates/squad-tui/src/help/states.rs:476](crates/squad-tui/src/help/states.rs:476) | Possible offers are being packaged. Wait for the rehearsal or use /stop. |
| [crates/squad-tui/src/help/states.rs:477](crates/squad-tui/src/help/states.rs:477) | Rehearsing |
| [crates/squad-tui/src/help/states.rs:477](crates/squad-tui/src/help/states.rs:477) | Models are rehearsing negotiations. Wait for the playbook or use /stop. |
| [crates/squad-tui/src/help/states.rs:478](crates/squad-tui/src/help/states.rs:478) | WritingPlaybook |
| [crates/squad-tui/src/help/states.rs:479](crates/squad-tui/src/help/states.rs:479) | The negotiation playbook is being written. Wait for the report or use /stop. |
| [crates/squad-tui/src/help/states.rs:481](crates/squad-tui/src/help/states.rs:481) | Challenging |
| [crates/squad-tui/src/help/states.rs:482](crates/squad-tui/src/help/states.rs:482) | Models are challenging attacks to see which survive. Wait for rulings or use /stop. |
| [crates/squad-tui/src/help/states.rs:484](crates/squad-tui/src/help/states.rs:484) | Interpreting |
| [crates/squad-tui/src/help/states.rs:485](crates/squad-tui/src/help/states.rs:485) | Models are reading the specification independently. Wait for ambiguities or use /stop. |
| [crates/squad-tui/src/help/states.rs:487](crates/squad-tui/src/help/states.rs:487) | Diffing |
| [crates/squad-tui/src/help/states.rs:488](crates/squad-tui/src/help/states.rs:488) | Differences between readings are being identified. Wait for your review prompt or use /stop. |
| [crates/squad-tui/src/help/states.rs:490](crates/squad-tui/src/help/states.rs:490) | Hypothesizing |
| [crates/squad-tui/src/help/states.rs:491](crates/squad-tui/src/help/states.rs:491) | Models are proposing possible causes. Wait for test proposals or use /stop. |
| [crates/squad-tui/src/help/states.rs:493](crates/squad-tui/src/help/states.rs:493) | ProposingTests |
| [crates/squad-tui/src/help/states.rs:494](crates/squad-tui/src/help/states.rs:494) | Models are proposing tests you can run. Wait for the chosen test or use /stop. |
| [crates/squad-tui/src/help/states.rs:496](crates/squad-tui/src/help/states.rs:496) | Verifying |
| [crates/squad-tui/src/help/states.rs:497](crates/squad-tui/src/help/states.rs:497) | Claims are being checked against source quotations. Wait for evidence or use /stop. |
| [crates/squad-tui/src/help/states.rs:499](crates/squad-tui/src/help/states.rs:499) | Assembling |
| [crates/squad-tui/src/help/states.rs:499](crates/squad-tui/src/help/states.rs:499) | Verified claims are being assembled into the answer. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:500](crates/squad-tui/src/help/states.rs:500) | Comparing |
| [crates/squad-tui/src/help/states.rs:500](crates/squad-tui/src/help/states.rs:500) | Items are being compared in pairs. Wait for the order or use /stop. |
| [crates/squad-tui/src/help/states.rs:501](crates/squad-tui/src/help/states.rs:501) | BuildingCases |
| [crates/squad-tui/src/help/states.rs:502](crates/squad-tui/src/help/states.rs:502) | Test cases are being built for the prompt. Wait for evaluation or use /stop. |
| [crates/squad-tui/src/help/states.rs:504](crates/squad-tui/src/help/states.rs:504) | Executing |
| [crates/squad-tui/src/help/states.rs:505](crates/squad-tui/src/help/states.rs:505) | The prompt is running against training cases. Wait for scores or use /stop. |
| [crates/squad-tui/src/help/states.rs:507](crates/squad-tui/src/help/states.rs:507) | Mutating |
| [crates/squad-tui/src/help/states.rs:508](crates/squad-tui/src/help/states.rs:508) | Candidate prompt improvements are being proposed. Wait for evaluation or use /stop. |
| [crates/squad-tui/src/help/states.rs:510](crates/squad-tui/src/help/states.rs:510) | HoldoutExecuting |
| [crates/squad-tui/src/help/states.rs:511](crates/squad-tui/src/help/states.rs:511) | The retained prompt is running against held-out cases. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:513](crates/squad-tui/src/help/states.rs:513) | HoldoutScoring |
| [crates/squad-tui/src/help/states.rs:514](crates/squad-tui/src/help/states.rs:514) | Held-out results are being scored. Wait for the final report or use /stop. |
| [crates/squad-tui/src/help/states.rs:516](crates/squad-tui/src/help/states.rs:516) | DefiningDone |
| [crates/squad-tui/src/help/states.rs:517](crates/squad-tui/src/help/states.rs:517) | Models are defining the desired outcome. Wait for the agreed target or use /stop. |
| [crates/squad-tui/src/help/states.rs:519](crates/squad-tui/src/help/states.rs:519) | FreezingDone |
| [crates/squad-tui/src/help/states.rs:519](crates/squad-tui/src/help/states.rs:519) | The desired outcome is being fixed before planning. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:520](crates/squad-tui/src/help/states.rs:520) | BuildingTrees |
| [crates/squad-tui/src/help/states.rs:521](crates/squad-tui/src/help/states.rs:521) | Models are working backward from the outcome to requirements. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:523](crates/squad-tui/src/help/states.rs:523) | MustHaves |
| [crates/squad-tui/src/help/states.rs:524](crates/squad-tui/src/help/states.rs:524) | Essential requirements are being separated from optional work. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:526](crates/squad-tui/src/help/states.rs:526) | Applying |
| [crates/squad-tui/src/help/states.rs:527](crates/squad-tui/src/help/states.rs:527) | Your review notes are being applied. Wait for the revised requirements or use /stop. |
| [crates/squad-tui/src/help/states.rs:529](crates/squad-tui/src/help/states.rs:529) | Checking |
| [crates/squad-tui/src/help/states.rs:529](crates/squad-tui/src/help/states.rs:529) | The requirements are being checked for consistency. Wait or use /stop. |
| [crates/squad-tui/src/help/states.rs:530](crates/squad-tui/src/help/states.rs:530) | Saving |
| [crates/squad-tui/src/help/states.rs:531](crates/squad-tui/src/help/states.rs:531) | The document is being saved. Wait for its destination; inspect any write error before retrying. |
| [crates/squad-tui/src/help/states.rs:554](crates/squad-tui/src/help/states.rs:554) | Collecting answers |
| [crates/squad-tui/src/help/states.rs:554](crates/squad-tui/src/help/states.rs:554) | Members are answering before selection. Wait for eligible names or use /stop. |
| [crates/squad-tui/src/help/states.rs:555](crates/squad-tui/src/help/states.rs:555) | Choose participants |
| [crates/squad-tui/src/help/states.rs:555](crates/squad-tui/src/help/states.rs:555) | Choose exactly the requested number of eligible member names and press Enter. Use /stop to cancel selection. |
| [crates/squad-tui/src/help/states.rs:556](crates/squad-tui/src/help/states.rs:556) | Selection failed |
| [crates/squad-tui/src/help/states.rs:556](crates/squad-tui/src/help/states.rs:556) | Too few usable answers remain. Review failed members and start the task again with available models. |
| [crates/squad-tui/src/help/states.rs:557](crates/squad-tui/src/help/states.rs:557) | Selection stopped |
| [crates/squad-tui/src/help/states.rs:557](crates/squad-tui/src/help/states.rs:557) | Selection has ended. Review retained answers or start another task. |
| [crates/squad-tui/src/help/states.rs:567](crates/squad-tui/src/help/states.rs:567) | Choose exactly {} eligible member name(s). Type only the @names, then Enter. /stop cancels selection; Ctrl+C exits. |
| [crates/squad-tui/src/help/states.rs:571](crates/squad-tui/src/help/states.rs:571) | No eligible names were supplied. Use /stop, inspect model failures and start again with working models. |
| [crates/squad-tui/src/help/states.rs:574](crates/squad-tui/src/help/states.rs:574) | Eligible now: {} |
| [crates/squad-tui/src/help/states.rs:578](crates/squad-tui/src/help/states.rs:578) | @{name} |
| [crates/squad-tui/src/help/states.rs:590](crates/squad-tui/src/help/states.rs:590) | {}: {} Ctrl+C exits. |
| [crates/squad-tui/src/help/states.rs:592](crates/squad-tui/src/help/states.rs:592) | {} of {} addressed members have supplied answers. The room will name eligible participants when selection opens. |
| [crates/squad-tui/src/help/states.rs:602](crates/squad-tui/src/help/states.rs:602) | Correct this before choosing again: {} |

### crates/squad-cli/src/wizard/scan_plan.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-cli/src/wizard/scan_plan.rs:117](crates/squad-cli/src/wizard/scan_plan.rs:117) | Paid option only: at most ${bound:.2} for {} paid models ({} model-role checks). Includes one ping and up to two ballot/readiness requests per role, with fees. {} unavailable or unpriced roles skipped; no generation calls for them. Daily budget: ${budget:.2}; its limit can stop checks early. |

### crates/squad-cli/src/wizard/unavailable.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-cli/src/wizard/unavailable.rs:78](crates/squad-cli/src/wizard/unavailable.rs:78) | ↑/↓ choose · Enter selected action · s save and try later · p paid consent · Esc/q quit · F1/? help |

### crates/squad-cli/src/wizard.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-cli/src/wizard.rs:249](crates/squad-cli/src/wizard.rs:249) | ↑/↓ choose · Enter selects · Esc / n continue · q Quit setup · F1 help |
| [crates/squad-cli/src/wizard.rs:278](crates/squad-cli/src/wizard.rs:278) | Selected: {}. Close help, then Enter chooses this row; Esc or n keeps editing. q discards unsaved setup. Help never chooses either option. |

### crates/squad-tui/src/actions.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/actions.rs:310](crates/squad-tui/src/actions.rs:310) | Could not write the file. Check the destination and available disk space. |

### crates/squad-tui/src/app.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/app.rs:44](crates/squad-tui/src/app.rs:44) | Esc stop |
| [crates/squad-tui/src/app.rs:45](crates/squad-tui/src/app.rs:45) | Esc restore draft |
| [crates/squad-tui/src/app.rs:47](crates/squad-tui/src/app.rs:47) | Esc close |
| [crates/squad-tui/src/app.rs:395](crates/squad-tui/src/app.rs:395) | {error} · Falling back to {}. /theme chooses another; Esc returns. |
| [crates/squad-tui/src/app.rs:780](crates/squad-tui/src/app.rs:780) | {message}\nTry: {} · Tab uses this name |
| [crates/squad-tui/src/app.rs:822](crates/squad-tui/src/app.rs:822) | Review this guided request and its frozen limits · Enter/y confirms (selected) · Esc/n cancels |
| [crates/squad-tui/src/app.rs:824](crates/squad-tui/src/app.rs:824) | Review the changed frozen stage plan · Enter/y confirms (selected) · Esc/n cancels |
| [crates/squad-tui/src/app.rs:915](crates/squad-tui/src/app.rs:915) | Run this step · Enter starts paid work |
| [crates/squad-tui/src/app.rs:940](crates/squad-tui/src/app.rs:940) | Enter back to result · Y approve · Esc back · F1 help |
| [crates/squad-tui/src/app.rs:942](crates/squad-tui/src/app.rs:942) | Enter run · q/Esc Back · F1 help · Ctrl+C exit |
| [crates/squad-tui/src/app.rs:1016](crates/squad-tui/src/app.rs:1016) | Cost preview cancelled. Your request is kept · Enter reviews it again · Esc keeps editing · Ctrl+C opens quit. |
| [crates/squad-tui/src/app.rs:1101](crates/squad-tui/src/app.rs:1101) | Actions · Enter {} ({} selected) · Esc Close{} |
| [crates/squad-tui/src/app.rs:1116](crates/squad-tui/src/app.rs:1116) | {} · Enter / F1 Help · PgUp/PgDn Page · ↑/↓ Move · F6 Compose |
| [crates/squad-tui/src/app.rs:1124](crates/squad-tui/src/app.rs:1124) | {} {}{} · {} · ↑/↓ Move · Space Select · Enter Actions |
| [crates/squad-tui/src/app.rs:1126](crates/squad-tui/src/app.rs:1126) | [x] |
| [crates/squad-tui/src/app.rs:1141](crates/squad-tui/src/app.rs:1141) | @{nick} · streaming{} · Enter Actions · ↑/↓ Move · F6 Compose |
| [crates/squad-tui/src/app.rs:1244](crates/squad-tui/src/app.rs:1244) | Reply is streaming · x Stop · F6 Compose · quote after it finishes |
| [crates/squad-tui/src/app.rs:1349](crates/squad-tui/src/app.rs:1349) | Saved material\n{}\n\n{}{session}\n\n{}\n\nEsc: return to room · Ctrl+C: cancel / quit |
| [crates/squad-tui/src/app.rs:1651](crates/squad-tui/src/app.rs:1651) | ▶ [Enter: keep running] · Esc again within 2 s: stop contest · Ctrl+C: cancel work |
| [crates/squad-tui/src/app.rs:1687](crates/squad-tui/src/app.rs:1687) | [x] |
| [crates/squad-tui/src/app.rs:1766](crates/squad-tui/src/app.rs:1766) | Trace [{id}] · F9 next claim |
| [crates/squad-tui/src/app.rs:2600](crates/squad-tui/src/app.rs:2600) | Status details\n{identity}{}\n{}\nEsc: close · Ctrl+C: cancel / quit |
| [crates/squad-tui/src/app.rs:2610](crates/squad-tui/src/app.rs:2610) | {}\nSession: {id}\nEsc: return to room · Ctrl+C: cancel / quit |

### crates/squad-tui/src/clipboard.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/clipboard.rs:31](crates/squad-tui/src/clipboard.rs:31) | Copy not confirmed. Use /export to save the content. |

### crates/squad-tui/src/composed.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/composed.rs:404](crates/squad-tui/src/composed.rs:404) | Structured reply received · F7 shows the full reply. |
| [crates/squad-tui/src/composed.rs:406](crates/squad-tui/src/composed.rs:406) | Preparing a structured reply · F7 details. |
| [crates/squad-tui/src/composed.rs:1318](crates/squad-tui/src/composed.rs:1318) | F7 details: export this earlier result |
| [crates/squad-tui/src/composed.rs:1331](crates/squad-tui/src/composed.rs:1331) | F7 Expand scores |
| [crates/squad-tui/src/composed.rs:1332](crates/squad-tui/src/composed.rs:1332) | F7 Collapse details |
| [crates/squad-tui/src/composed.rs:1401](crates/squad-tui/src/composed.rs:1401) | {}\nGrid: {count} cells collapsed · F5 Expand cells |
| [crates/squad-tui/src/composed.rs:1493](crates/squad-tui/src/composed.rs:1493) | Call details · F7 closes |

### crates/squad-tui/src/followup_recovery.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/followup_recovery.rs:396](crates/squad-tui/src/followup_recovery.rs:396) | {}Enter: review the edited PRD goal · Esc: choices · Ctrl+C: exit. Full source plan and findings remain saved. |
| [crates/squad-tui/src/followup_recovery.rs:441](crates/squad-tui/src/followup_recovery.rs:441) | ↓ Enter · q/Esc back · Ctrl+C quit · F1 help · $/@ prompt |

### crates/squad-tui/src/free_quota.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/free_quota.rs:96](crates/squad-tui/src/free_quota.rs:96) | > Enter: cancel active work; keep this room open\n[q] Cancel active work; keep this room open · Ctrl+C cancels |
| [crates/squad-tui/src/free_quota.rs:98](crates/squad-tui/src/free_quota.rs:98) | > Enter: wait and resume this saved session later (exit now)\n[q] Quit; keep the saved session · Ctrl+C quits when idle |
| [crates/squad-tui/src/free_quota.rs:101](crates/squad-tui/src/free_quota.rs:101) | \n[c] Approve the exact displayed paid quote |
| [crates/squad-tui/src/free_quota.rs:105](crates/squad-tui/src/free_quota.rs:105) | {}\n\n{}\n[p] Review paid switching{}\n[Esc] Stay here; keep session and quote\n[F1 / ?] Quota help\n\n{}\n{} |

### crates/squad-tui/src/guided.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/guided.rs:15](crates/squad-tui/src/guided.rs:15) | [p]lan  [b]reak  [c]hat  ·  Type $ to choose a mode |
| [crates/squad-tui/src/guided.rs:92](crates/squad-tui/src/guided.rs:92) | Cannot read menu preferences. Ctrl+G retries saving; Ctrl+C exits. |
| [crates/squad-tui/src/guided.rs:105](crates/squad-tui/src/guided.rs:105) | Cannot read menu preferences. Ctrl+G retries saving; Ctrl+C exits. |
| [crates/squad-tui/src/guided.rs:249](crates/squad-tui/src/guided.rs:249) | Menu preference was not saved. Ctrl+G retries; Ctrl+C exits. |
| [crates/squad-tui/src/guided.rs:265](crates/squad-tui/src/guided.rs:265) | Guided menus on · Ctrl+G switches to expert |
| [crates/squad-tui/src/guided.rs:267](crates/squad-tui/src/guided.rs:267) | Expert mode on · Ctrl+G restores guidance |
| [crates/squad-tui/src/guided.rs:384](crates/squad-tui/src/guided.rs:384) | Your material is kept. Choose a mode or edit it; Esc goes back · Ctrl+C exits. |
| [crates/squad-tui/src/guided.rs:519](crates/squad-tui/src/guided.rs:519) | Enter a question or plan; Esc goes back. |
| [crates/squad-tui/src/guided.rs:522](crates/squad-tui/src/guided.rs:522) | {message} Edit the path or paste text; Esc goes back. |
| [crates/squad-tui/src/guided.rs:573](crates/squad-tui/src/guided.rs:573) | Use all, listed numbers or names; Esc goes back. |
| [crates/squad-tui/src/guided.rs:584](crates/squad-tui/src/guided.rs:584) | {} Choose other participants; Esc edits material; $ opens commands. |
| [crates/squad-tui/src/guided.rs:667](crates/squad-tui/src/guided.rs:667) | Enter the question or goal, paste a plan, or file:<path>. |
| [crates/squad-tui/src/guided.rs:729](crates/squad-tui/src/guided.rs:729) | Start here · Ctrl+G: expert/guided |
| [crates/squad-tui/src/guided.rs:748](crates/squad-tui/src/guided.rs:748) | Type below · Ctrl+J newline · > Enter next · Esc back · Ctrl+C exits |
| [crates/squad-tui/src/guided.rs:759](crates/squad-tui/src/guided.rs:759) | > Enter: choose a roster with at least four models · Esc back |
| [crates/squad-tui/src/guided.rs:761](crates/squad-tui/src/guided.rs:761) | > Enter: everyone (all) · or type model numbers below |
| [crates/squad-tui/src/guided.rs:779](crates/squad-tui/src/guided.rs:779) | Enter starts via normal cost approval · Esc back · Ctrl+C exits |
| [crates/squad-tui/src/guided.rs:872](crates/squad-tui/src/guided.rs:872) | Enter chooses · Esc opens plain chat · q quits · Ctrl+C exits |
| [crates/squad-tui/src/guided.rs:880](crates/squad-tui/src/guided.rs:880) | Menus become one-line shortcuts; Ctrl+G brings guidance back |
| [crates/squad-tui/src/guided.rs:892](crates/squad-tui/src/guided.rs:892) | Enter chooses · Esc keeps guidance · Ctrl+C exits |
| [crates/squad-tui/src/guided.rs:913](crates/squad-tui/src/guided.rs:913) | 0/[q] Back · Esc back · Enter chooses · Ctrl+C exits |
| [crates/squad-tui/src/guided.rs:922](crates/squad-tui/src/guided.rs:922) | Menus become one-line shortcuts. Ctrl+G brings guidance back. |
| [crates/squad-tui/src/guided.rs:943](crates/squad-tui/src/guided.rs:943) | ↑/↓ Enter · Esc chat · q/Ctrl+C quit · F1/? help · $/@ normal prompt |
| [crates/squad-tui/src/guided.rs:945](crates/squad-tui/src/guided.rs:945) | ↑/↓ Enter · 0/[q] Back · Esc · Ctrl+C quit · F1/? help · $/@ normal prompt |
| [crates/squad-tui/src/guided.rs:947](crates/squad-tui/src/guided.rs:947) | ↑/↓ Enter · Esc back · Ctrl+C quit · F1/? help · $/@ normal prompt |

### crates/squad-tui/src/guided_chain_review.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/guided_chain_review.rs:172](crates/squad-tui/src/guided_chain_review.rs:172) | {}{details}\n1/f Choose free models ($0); explicitly replace the chosen roster\n2/c Choose cheaper paid models\n3/t Keep chosen models (selected); approve this tournament, then quote each later stage\n4/q/Esc Cancel and keep the brief |
| [crates/squad-tui/src/guided_chain_review.rs:237](crates/squad-tui/src/guided_chain_review.rs:237) | ↑/↓ |
| [crates/squad-tui/src/guided_chain_review.rs:238](crates/squad-tui/src/guided_chain_review.rs:238) | Enter |
| [crates/squad-tui/src/guided_chain_review.rs:239](crates/squad-tui/src/guided_chain_review.rs:239) | Esc/q |
| [crates/squad-tui/src/guided_chain_review.rs:240](crates/squad-tui/src/guided_chain_review.rs:240) | F1 |
| [crates/squad-tui/src/guided_chain_review.rs:269](crates/squad-tui/src/guided_chain_review.rs:269) | Future stages could not be priced; keeping your models and quoting each stage. F1 shows the reason. |
| [crates/squad-tui/src/guided_chain_review.rs:293](crates/squad-tui/src/guided_chain_review.rs:293) | 4/q Cancel · keep the brief |
| [crates/squad-tui/src/guided_chain_review.rs:329](crates/squad-tui/src/guided_chain_review.rs:329) | Future maximum inputs may need a summary or different model; actual source is checked before each stage. F1: details. |

### crates/squad-tui/src/markdown.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/markdown.rs:804](crates/squad-tui/src/markdown.rs:804) | .repeat(cells.saturating_sub(value.width()));<br>                let numeric = index > 0<br>                    && value<br>                        .to_string()<br>                        .trim()<br>                        .trim_end_matches('%')<br>                        .parse::<f64>()<br>                        .is_ok();<br>                if numeric {<br>                    spans.push(Span::raw(padding.clone()));<br>                }<br>                spans.extend(if index == 0 {<br>                    bold_cell(value)<br>                } else {<br>                    value.spans.clone()<br>                });<br>                if !numeric {<br>                    spans.push(Span::raw(padding));<br>                }<br>            }<br>            wrap_lines_policy(&[Line::from(spans)], width, false)<br>        })<br>        .collect()<br>}<br><br>fn render_events(<br>    events: &[Event<'_>],<br>    event_styles: &[Style],<br>    offset: usize,<br>    fence: &mut FenceHighlighter,<br>) -> Vec<Line<'static>> {<br>    let mut lines = Vec::new();<br>    let mut spans = Vec::new();<br>    let mut styles = vec![Style::default()];<br>    let mut lists: Vec<Option<u64>> = Vec::new();<br>    let mut quote_depth = 0;<br>    let mut cell = 0;<br>    let mut table_head = false;<br>    let flush = \|lines: &mut Vec<Line<'static>>, spans: &mut Vec<Span<'static>>\| {<br>        if !spans.is_empty() {<br>            lines.push(Line::from(std::mem::take(spans)));<br>        }<br>    };<br>    let mut events = events.iter().enumerate();<br>    while let Some((index, event)) = events.next() {<br>        if let Event::Start(Tag::CodeBlock(kind)) = event {<br>            flush(&mut lines, &mut spans);<br>            let language = match kind {<br>                CodeBlockKind::Fenced(info) => info.as_ref(),<br>                _ =>  |

### crates/squad-tui/src/now_what.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/now_what.rs:55](crates/squad-tui/src/now_what.rs:55) | ↓ |
| [crates/squad-tui/src/now_what.rs:1076](crates/squad-tui/src/now_what.rs:1076) | No eligible judge/model is available. Choose working models before retrying. |
| [crates/squad-tui/src/now_what.rs:1318](crates/squad-tui/src/now_what.rs:1318) | No shared completion criteria. Enter: Retry; m: models; q: room. |
| [crates/squad-tui/src/now_what.rs:1574](crates/squad-tui/src/now_what.rs:1574) | Open scrollable error details; Esc returns to these choices. |
| [crates/squad-tui/src/now_what.rs:1778](crates/squad-tui/src/now_what.rs:1778) | ↓ Enter · Tab more · [q]/Esc · Ctrl+C quit · F1 · $/@ normal prompt; result kept |
| [crates/squad-tui/src/now_what.rs:2054](crates/squad-tui/src/now_what.rs:2054) | Edit the request below · Enter send · Esc choices · Ctrl+C quit. Saved work is kept. |
| [crates/squad-tui/src/now_what.rs:2068](crates/squad-tui/src/now_what.rs:2068) | Full error\n\n{error}\n\nEsc: back to this result · ↑/↓: scroll |
| [crates/squad-tui/src/now_what.rs:2126](crates/squad-tui/src/now_what.rs:2126) | > Wait: returning to start when the room is idle · $ prompt · Ctrl+C exit |
| [crates/squad-tui/src/now_what.rs:2139](crates/squad-tui/src/now_what.rs:2139) | Saving result… wait for the saved files · Esc: back to the room · $ prompt |
| [crates/squad-tui/src/now_what.rs:2145](crates/squad-tui/src/now_what.rs:2145) | Repair the OpenRouter key\nThe provider rejected the configured key. Your draft and result are kept.\n1. Run squad doctor in another terminal using the same --env-file and environment.\n2. Correct the configured OPENROUTER_API_KEY, then restart Squad with -r to resume.\n3. Check models before retrying.\nEsc: back to this result (selected) · Ctrl+C: cancel work / quit if idle |
| [crates/squad-tui/src/now_what.rs:2197](crates/squad-tui/src/now_what.rs:2197) | Save this result first: [s] retry saving · [q] back to the room |
| [crates/squad-tui/src/now_what.rs:2421](crates/squad-tui/src/now_what.rs:2421) | Run this step · Enter starts paid work |
| [crates/squad-tui/src/now_what.rs:2429](crates/squad-tui/src/now_what.rs:2429) | Enter choose · y run · q/Esc result · F1 help · Ctrl+C exit |
| [crates/squad-tui/src/now_what.rs:2441](crates/squad-tui/src/now_what.rs:2441) | Calculating price · q/Esc: back to the result · Ctrl+C: cancel work / quit if idle |

### crates/squad-tui/src/palette.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/palette.rs:76](crates/squad-tui/src/palette.rs:76) | Complete a contest first; Esc closes the palette |
| [crates/squad-tui/src/palette.rs:173](crates/squad-tui/src/palette.rs:173) | Esc |
| [crates/squad-tui/src/palette.rs:173](crates/squad-tui/src/palette.rs:173) | Ctrl+R |
| [crates/squad-tui/src/palette.rs:191](crates/squad-tui/src/palette.rs:191) | Use Ctrl+J for a newline |
| [crates/squad-tui/src/palette.rs:265](crates/squad-tui/src/palette.rs:265) | F1 |

### crates/squad-tui/src/pause.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/pause.rs:59](crates/squad-tui/src/pause.rs:59) | > [Enter] {} · or type {} · /stop cancels |

### crates/squad-tui/src/plan_chain.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/plan_chain.rs:41](crates/squad-tui/src/plan_chain.rs:41) | Missing saved {}. Restore {} and retry; Esc: leave; start a new plan from a file. |
| [crates/squad-tui/src/plan_chain.rs:44](crates/squad-tui/src/plan_chain.rs:44) | Saved {} changed. Restore {} and retry, or Esc: leave and start a new plan from the edited file. |
| [crates/squad-tui/src/plan_chain.rs:416](crates/squad-tui/src/plan_chain.rs:416) | ↓ Enter · q/Esc room · Ctrl+C quit · F1 help |
| [crates/squad-tui/src/plan_chain.rs:462](crates/squad-tui/src/plan_chain.rs:462) | Folder: {} · [f] fresh chain · [q]/Esc leave |
| [crates/squad-tui/src/plan_chain.rs:532](crates/squad-tui/src/plan_chain.rs:532) | Chain not saved. [s] retry saving · Esc: prompt · Ctrl+C: exit |
| [crates/squad-tui/src/plan_chain.rs:566](crates/squad-tui/src/plan_chain.rs:566) | That follow-up was not started. Choose it again, or [q] leave. |
| [crates/squad-tui/src/plan_chain.rs:574](crates/squad-tui/src/plan_chain.rs:574) | [s] retry saving |
| [crates/squad-tui/src/plan_chain.rs:574](crates/squad-tui/src/plan_chain.rs:574) | [Enter] retry |
| [crates/squad-tui/src/plan_chain.rs:592](crates/squad-tui/src/plan_chain.rs:592) | [s] retry saving |
| [crates/squad-tui/src/plan_chain.rs:592](crates/squad-tui/src/plan_chain.rs:592) | [Enter] retry |

### crates/squad-tui/src/readiness_admission.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/readiness_admission.rs:228](crates/squad-tui/src/readiness_admission.rs:228) | Choose ready replacements in /models, then start the contest again. Enter opens the picker; Esc leaves it. |
| [crates/squad-tui/src/readiness_admission.rs:303](crates/squad-tui/src/readiness_admission.rs:303) | ↑/↓ |
| [crates/squad-tui/src/readiness_admission.rs:304](crates/squad-tui/src/readiness_admission.rs:304) | Enter |
| [crates/squad-tui/src/readiness_admission.rs:305](crates/squad-tui/src/readiness_admission.rs:305) | Esc/q |
| [crates/squad-tui/src/readiness_admission.rs:306](crates/squad-tui/src/readiness_admission.rs:306) | F1/? |
| [crates/squad-tui/src/readiness_admission.rs:307](crates/squad-tui/src/readiness_admission.rs:307) | Ctrl+C |

### crates/squad-tui/src/recovery.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/recovery.rs:86](crates/squad-tui/src/recovery.rs:86) | Material is too long for this command. Choose Edit or Cancel; Ctrl+C exits. |
| [crates/squad-tui/src/recovery.rs:318](crates/squad-tui/src/recovery.rs:318) | Edit a fresh brief below. The saved result is kept; Enter reviews the edited request. |
| [crates/squad-tui/src/recovery.rs:406](crates/squad-tui/src/recovery.rs:406) | esc |
| [crates/squad-tui/src/recovery.rs:407](crates/squad-tui/src/recovery.rs:407) | enter |
| [crates/squad-tui/src/recovery.rs:648](crates/squad-tui/src/recovery.rs:648) | ↑/↓ Enter · Tab more · PgUp/PgDn read · F1 help · Esc cancel · Ctrl+C exit |
| [crates/squad-tui/src/recovery.rs:650](crates/squad-tui/src/recovery.rs:650) | ↑/↓ move · Enter choose · PgUp/PgDn read · F1 help · Esc cancel · Ctrl+C exit |

### crates/squad-tui/src/room_adapter.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/room_adapter.rs:398](crates/squad-tui/src/room_adapter.rs:398) | Draft restored after model selection. Enter reviews its estimate; Esc keeps editing. |
| [crates/squad-tui/src/room_adapter.rs:565](crates/squad-tui/src/room_adapter.rs:565) | Could not switch sessions: {message}. Current room and draft kept. /sessions tries another; Esc closes. |

### crates/squad-tui/src/screens.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/screens.rs:28](crates/squad-tui/src/screens.rs:28) | Room main is already open in another squad process (pid {pid}).\n\nNext: Close the other process before reopening. Ctrl+C / q: Exit · ? help |
| [crates/squad-tui/src/screens.rs:50](crates/squad-tui/src/screens.rs:50) | Enter keep · y quit · Resize |
| [crates/squad-tui/src/screens.rs:57](crates/squad-tui/src/screens.rs:57) | > Enter/Esc: Keep editing |
| [crates/squad-tui/src/screens.rs:61](crates/squad-tui/src/screens.rs:61) | F1 / ?: Help |
| [crates/squad-tui/src/screens.rs:70](crates/squad-tui/src/screens.rs:70) | Ctrl+C exit |
| [crates/squad-tui/src/screens.rs:72](crates/squad-tui/src/screens.rs:72) | Ctrl+C: {action} |
| [crates/squad-tui/src/screens.rs:79](crates/squad-tui/src/screens.rs:79) | Terminal too small: needs {MIN_WIDTH}×{MIN_HEIGHT}, has {}×{}. Resize to continue, or Ctrl+C to quit. |
| [crates/squad-tui/src/screens.rs:81](crates/squad-tui/src/screens.rs:81) | Ctrl+C to quit |
| [crates/squad-tui/src/screens.rs:81](crates/squad-tui/src/screens.rs:81) | Ctrl+C to quit |
| [crates/squad-tui/src/screens.rs:81](crates/squad-tui/src/screens.rs:81) | Ctrl+C: {action} |
| [crates/squad-tui/src/screens.rs:92](crates/squad-tui/src/screens.rs:92) | > Ctrl+C: {action} |

### crates/squad-tui/src/search.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/search.rs:157](crates/squad-tui/src/search.rs:157) | No matches · edit the search or Esc |
| [crates/squad-tui/src/search.rs:165](crates/squad-tui/src/search.rs:165) | No matches for \"{shown}\" · edit or Esc |

### crates/squad-tui/src/session.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/session.rs:237](crates/squad-tui/src/session.rs:237) | Waiting for your plan · /continue keeps this plan · /continue \"replacement plan\" revises it · /stop cancels |
| [crates/squad-tui/src/session.rs:778](crates/squad-tui/src/session.rs:778) | {} failed: {}. F7 details. |
| [crates/squad-tui/src/session.rs:920](crates/squad-tui/src/session.rs:920) | /continue keeps this plan · /continue \"replacement plan\" revises it · /stop cancels |
| [crates/squad-tui/src/session.rs:952](crates/squad-tui/src/session.rs:952) | Choose {} @names from the answers above; Enter sends, Esc cancels. |
| [crates/squad-tui/src/session.rs:1030](crates/squad-tui/src/session.rs:1030) | F6, then ↑/↓ to this reply, then t |
| [crates/squad-tui/src/session.rs:1049](crates/squad-tui/src/session.rs:1049) | From Input: F6, then ↑/↓ to this reply, then t |
| [crates/squad-tui/src/session.rs:1762](crates/squad-tui/src/session.rs:1762) | No decision from this call: {}. F7 opens call details. |
| [crates/squad-tui/src/session.rs:2981](crates/squad-tui/src/session.rs:2981) | Make the contract executable. Typed requests enter one validated parser; a bounded scheduler prioritizes keyboard input. Keep provisional tokens separate from final outcomes.\n\n- Preserve rejected drafts\n- Deduplicate by message and attempt\n- Measure latency during twelve simultaneous streams |
| [crates/squad-tui/src/session.rs:3833](crates/squad-tui/src/session.rs:3833) | Voting: {count} · this vote {}:{:02}{limit} · /stop cancels |
| [crates/squad-tui/src/session.rs:3848](crates/squad-tui/src/session.rs:3848) | {actor}: this attempt {}:{:02}{limit} · ▶ Wait · /stop cancels |

### crates/squad-tui/src/session_picker.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/session_picker.rs:26](crates/squad-tui/src/session_picker.rs:26) | Session delete is unavailable here. |
| [crates/squad-tui/src/session_picker.rs:134](crates/squad-tui/src/session_picker.rs:134) | Name cannot be empty. Enter a name or Esc to cancel. |
| [crates/squad-tui/src/session_picker.rs:268](crates/squad-tui/src/session_picker.rs:268) | Cannot delete the currently open session. Switch to another session first. |
| [crates/squad-tui/src/session_picker.rs:304](crates/squad-tui/src/session_picker.rs:304) | Finish or /stop active work and cancel pending plans before switching. Esc returns to the room. |
| [crates/squad-tui/src/session_picker.rs:330](crates/squad-tui/src/session_picker.rs:330) | Sessions · Esc / q close |
| [crates/squad-tui/src/session_picker.rs:331](crates/squad-tui/src/session_picker.rs:331) | ↑/↓ choose · Enter switch · r rename · d delete · F1 help · Ctrl+C exit |
| [crates/squad-tui/src/session_picker.rs:335](crates/squad-tui/src/session_picker.rs:335) | Enter saves · Esc cancels · Ctrl+U clears · F1 help · Ctrl+C exit |
| [crates/squad-tui/src/session_picker.rs:338](crates/squad-tui/src/session_picker.rs:338) | Delete session |
| [crates/squad-tui/src/session_picker.rs:339](crates/squad-tui/src/session_picker.rs:339) | ↑/↓ choose · Enter confirms · Esc keeps · F1 help · Ctrl+C exit |
| [crates/squad-tui/src/session_picker.rs:357](crates/squad-tui/src/session_picker.rs:357) | Rename session\n\n{before}│{after}\n\nEnter saves · Esc cancels · Ctrl+U clears\n{} |
| [crates/squad-tui/src/session_picker.rs:377](crates/squad-tui/src/session_picker.rs:377) | Delete session: {name}\nID: {id}\n\n{files}\n\n |
| [crates/squad-tui/src/session_picker.rs:380](crates/squad-tui/src/session_picker.rs:380) | Delete conversation; keep files |
| [crates/squad-tui/src/session_picker.rs:381](crates/squad-tui/src/session_picker.rs:381) | Delete conversation and session files |
| [crates/squad-tui/src/session_picker.rs:391](crates/squad-tui/src/session_picker.rs:391) | \n↑/↓ choose · Enter confirms · Esc keeps\nDaily spend is retained.\n |
| [crates/squad-tui/src/session_picker.rs:414](crates/squad-tui/src/session_picker.rs:414) | No saved sessions.<br>> [Enter] Start work in this room · Esc back |

### crates/squad-tui/src/startup.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/startup.rs:119](crates/squad-tui/src/startup.rs:119) | Setup scan: wait for the results, or Ctrl+C to quit. Esc/q outside help also quits setup. |
| [crates/squad-tui/src/startup.rs:121](crates/squad-tui/src/startup.rs:121) | Opening the room: wait for the checks, or Ctrl+C to quit. |
| [crates/squad-tui/src/startup.rs:204](crates/squad-tui/src/startup.rs:204) | {notice}\nEnter to continue · Ctrl+C to quit |
| [crates/squad-tui/src/startup.rs:211](crates/squad-tui/src/startup.rs:211) | Esc |
| [crates/squad-tui/src/startup.rs:213](crates/squad-tui/src/startup.rs:213) | Ctrl+C |

### crates/squad-tui/src/terminal.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/terminal.rs:29](crates/squad-tui/src/terminal.rs:29) | Suspend is unavailable · use Ctrl+C to quit |

### crates/squad-tui/src/theme/picker.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/theme/picker.rs:66](crates/squad-tui/src/theme/picker.rs:66) | ↑/↓ preview · Enter keep · Esc restore previous · F1 help · Ctrl+C exit |
| [crates/squad-tui/src/theme/picker.rs:113](crates/squad-tui/src/theme/picker.rs:113) | ↑/↓ preview · Enter keep · Esc restore previous · F1 help · Ctrl+C exit |
| [crates/squad-tui/src/theme/picker.rs:171](crates/squad-tui/src/theme/picker.rs:171) | Theme {name} kept for this room; preference could not be saved. /theme retries; Esc returns. |
| [crates/squad-tui/src/theme/picker.rs:177](crates/squad-tui/src/theme/picker.rs:177) | {error} · Using {}. ↑/↓ chooses another; Esc restores. |
| [crates/squad-tui/src/theme/picker.rs:195](crates/squad-tui/src/theme/picker.rs:195) | {error} · Using {}. ↑/↓ chooses another; Esc restores. |

### crates/squad-tui/src/typeahead.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/typeahead.rs:83](crates/squad-tui/src/typeahead.rs:83) | Preview colour themes · Enter keeps, Esc restores |
| [crates/squad-tui/src/typeahead.rs:164](crates/squad-tui/src/typeahead.rs:164) | F6 focuses messages; r regenerates the selected reply |
| [crates/squad-tui/src/typeahead.rs:165](crates/squad-tui/src/typeahead.rs:165) | Ctrl+F searches the transcript |
| [crates/squad-tui/src/typeahead.rs:166](crates/squad-tui/src/typeahead.rs:166) | F6 focuses messages; x stops the selected model |
| [crates/squad-tui/src/typeahead.rs:167](crates/squad-tui/src/typeahead.rs:167) | F6 focuses messages; t retries the selected reply |
| [crates/squad-tui/src/typeahead.rs:168](crates/squad-tui/src/typeahead.rs:168) | Ctrl+J inserts a newline; Up/Down recalls history |
| [crates/squad-tui/src/typeahead.rs:169](crates/squad-tui/src/typeahead.rs:169) | Tab opens suggestions; ↑/↓ choose; Enter accepts; Esc dismisses |

### crates/squad-tui/src/ui.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/ui.rs:163](crates/squad-tui/src/ui.rs:163) | ↓ {} new · back to live · End |
| [crates/squad-tui/src/ui.rs:233](crates/squad-tui/src/ui.rs:233) |  · +{} notices · F7 |
| [crates/squad-tui/src/ui.rs:235](crates/squad-tui/src/ui.rs:235) |  · F7 details |
| [crates/squad-tui/src/ui.rs:242](crates/squad-tui/src/ui.rs:242) | Cost unknown · Esc dismiss · F7: reserves and pending calls |
| [crates/squad-tui/src/ui.rs:880](crates/squad-tui/src/ui.rs:880) | Ctrl+C quit |
| [crates/squad-tui/src/ui.rs:880](crates/squad-tui/src/ui.rs:880) | Ctrl+C stop |
| [crates/squad-tui/src/ui.rs:947](crates/squad-tui/src/ui.rs:947) | ↑/↓ choose · {} |
| [crates/squad-tui/src/ui.rs:947](crates/squad-tui/src/ui.rs:947) | F8 |
| [crates/squad-tui/src/ui.rs:1071](crates/squad-tui/src/ui.rs:1071) | ↑/↓ PgUp/PgDn Home/End scroll · F7/Esc/q close |
| [crates/squad-tui/src/ui.rs:1073](crates/squad-tui/src/ui.rs:1073) | Model ping · Esc Close · ? Help |
| [crates/squad-tui/src/ui.rs:1075](crates/squad-tui/src/ui.rs:1075) | Esc / q close |
| [crates/squad-tui/src/ui.rs:1082](crates/squad-tui/src/ui.rs:1082) | Save Markdown export\n\nEnter a destination path below. Existing files are preserved.\nEnter Save · Esc Cancel\n{} |
| [crates/squad-tui/src/ui.rs:1329](crates/squad-tui/src/ui.rs:1329) | PgUp/Dn Home/End{toggle} · Esc: {back} · Enter/q: room · F1 |
| [crates/squad-tui/src/ui.rs:1410](crates/squad-tui/src/ui.rs:1410) | Unsaved text will be lost.\n\n▶ [Enter / Esc / n] Keep editing\n  [y] Discard and quit · F1 / ? Help |

### crates/squad-tui/src/widgets/bass_ackwards_prd.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/bass_ackwards_prd.rs:110](crates/squad-tui/src/widgets/bass_ackwards_prd.rs:110) | /answer your-note, or /continue to save |

### crates/squad-tui/src/widgets/case.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/case.rs:210](crates/squad-tui/src/widgets/case.rs:210) | Judging ended without an accepted ruling · F7 details |

### crates/squad-tui/src/widgets/census.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/census.rs:77](crates/squad-tui/src/widgets/census.rs:77) | /continue keeps this plan; /continue \"replacement plan\" patches it. /stop releases the contest claim.\n |

### crates/squad-tui/src/widgets/contest_status.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/contest_status.rs:203](crates/squad-tui/src/widgets/contest_status.rs:203) | Run it again: Enter for Retry in the result menu · m: change models · q: back to room. |
| [crates/squad-tui/src/widgets/contest_status.rs:208](crates/squad-tui/src/widgets/contest_status.rs:208) | Run it again: Enter for Retry in the result menu · m: change models · q: back to room. |
| [crates/squad-tui/src/widgets/contest_status.rs:213](crates/squad-tui/src/widgets/contest_status.rs:213) | Run it again: Enter for Retry in the result menu · m: change models · q: back to room. |
| [crates/squad-tui/src/widgets/contest_status.rs:254](crates/squad-tui/src/widgets/contest_status.rs:254) | Draft kept for editing.\n\n▶ Enter: send the edited draft as chat.\n\nModels: type {}, press Enter, then r to retry.\n\nCredits: open openrouter.ai/credits.\n\nEsc: dismiss · Ctrl+C: quit |

### crates/squad-tui/src/widgets/debug.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/debug.rs:13](crates/squad-tui/src/widgets/debug.rs:13) | Diagnostics · Esc / q / F12 close |

### crates/squad-tui/src/widgets/help.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/help.rs:178](crates/squad-tui/src/widgets/help.rs:178) | No matching action. Edit the filter or Esc to return. |
| [crates/squad-tui/src/widgets/help.rs:193](crates/squad-tui/src/widgets/help.rs:193) | Find a command or topic without leaving your current task.\nFilter: {}\n{}\nClose help to keep filtering or choosing. Enter runs or inserts the selected action as labelled. Esc closes the palette; no action runs by opening help. |
| [crates/squad-tui/src/widgets/help.rs:212](crates/squad-tui/src/widgets/help.rs:212) | Enter material for {}.\n{}\nCtrl+J: insert a newline, or paste multiple lines.\n{}\nEnter: review participants next. Esc: return to mode selection with your material kept. Close help first to edit; opening help never submits.\nIf the format is refused, keep the draft and correct the named missing section. |
| [crates/squad-tui/src/widgets/help.rs:232](crates/squad-tui/src/widgets/help.rs:232) | Choose participants for {}.\nAvailable: {}\nCurrent choice: {}\nEnter: use these participants and review normal cost approval. Esc: return to the material. Close help first; this page never starts work. |
| [crates/squad-tui/src/widgets/help.rs:266](crates/squad-tui/src/widgets/help.rs:266) | Review {} before starting.\nMembers: {}\nExpected cost: ${:.4}; upper bound: ${:.4}; remaining daily budget: ${:.4}.\nBack to edit the request is preselected: Enter / Esc / n / q goes back; y approves. |
| [crates/squad-tui/src/widgets/help.rs:276](crates/squad-tui/src/widgets/help.rs:276) | Choose how to continue this contest. Opening help does not send it. Close help to use the options; Ctrl+C cancels work; idle Ctrl+C quits. |
| [crates/squad-tui/src/widgets/help.rs:301](crates/squad-tui/src/widgets/help.rs:301) | Enter /  |
| [crates/squad-tui/src/widgets/help.rs:317](crates/squad-tui/src/widgets/help.rs:317) | Approve the next step: {}. {}; q/Esc goes back; Ctrl+C cancels work; idle Ctrl+C quits. |
| [crates/squad-tui/src/widgets/help.rs:325](crates/squad-tui/src/widgets/help.rs:325) | Enter goes back to the result; Y approves above your limit |
| [crates/squad-tui/src/widgets/help.rs:327](crates/squad-tui/src/widgets/help.rs:327) | Enter chooses the highlighted option |
| [crates/squad-tui/src/widgets/help.rs:331](crates/squad-tui/src/widgets/help.rs:331) | Choose your next step. Enter chooses the highlighted option; Esc leaves the result; Ctrl+C cancels work; idle Ctrl+C quits. |
| [crates/squad-tui/src/widgets/help.rs:385](crates/squad-tui/src/widgets/help.rs:385) | Enter /  |
| [crates/squad-tui/src/widgets/help.rs:408](crates/squad-tui/src/widgets/help.rs:408) | Back to edit the request is preselected: Enter / Esc / n / q goes back; y approves. |
| [crates/squad-tui/src/widgets/help.rs:408](crates/squad-tui/src/widgets/help.rs:408) | Confirm is preselected for this repaired roster: Enter / y approves the displayed plan and cost; Esc / n / q cancels. |
| [crates/squad-tui/src/widgets/help.rs:411](crates/squad-tui/src/widgets/help.rs:411) | Stop armed: a second Esc within two seconds stops active work. F1 opens this explanation without cancelling the arm; the original deadline still applies. Close help to return to the room. |
| [crates/squad-tui/src/widgets/help.rs:415](crates/squad-tui/src/widgets/help.rs:415) | Press Tab to use the unused filename, then Enter to write. |
| [crates/squad-tui/src/widgets/help.rs:417](crates/squad-tui/src/widgets/help.rs:417) | Edit the destination to a new filename in a writable directory, then Enter to write. |
| [crates/squad-tui/src/widgets/help.rs:474](crates/squad-tui/src/widgets/help.rs:474) | Choose a repair: Up/Down changes the highlighted option; Enter chooses it. Esc cancels and keeps the draft. |
| [crates/squad-tui/src/widgets/help.rs:479](crates/squad-tui/src/widgets/help.rs:479) | Enter /  |
| [crates/squad-tui/src/widgets/help.rs:504](crates/squad-tui/src/widgets/help.rs:504) | Provider calls have time and silence limits. F7 opens per-member call details; Esc closes help. |
| [crates/squad-tui/src/widgets/help.rs:569](crates/squad-tui/src/widgets/help.rs:569) | /continue advances this review; at final review it saves the PRD. /answer adds your constraints first. |
| [crates/squad-tui/src/widgets/help.rs:573](crates/squad-tui/src/widgets/help.rs:573) | /stop stops this contest · {} exits the room |
| [crates/squad-tui/src/widgets/help.rs:749](crates/squad-tui/src/widgets/help.rs:749) | Paste blocked in help. Typing and search are disabled while entering a private key. F1 or Esc closes help; then type or paste into the masked key field. Use arrows, Tab and Enter to browse help topics. |
| [crates/squad-tui/src/widgets/help.rs:751](crates/squad-tui/src/widgets/help.rs:751) | Paste blocked in help. Close help with F1 or Esc, then paste into the masked key field. Backspace clears this warning and starts a new help search. |
| [crates/squad-tui/src/widgets/help.rs:905](crates/squad-tui/src/widgets/help.rs:905) | Help · Esc / F1 close |
| [crates/squad-tui/src/widgets/help.rs:907](crates/squad-tui/src/widgets/help.rs:907) | Help · Esc / q / ? / F1 close |
| [crates/squad-tui/src/widgets/help.rs:911](crates/squad-tui/src/widgets/help.rs:911) |  PgUp/PgDn scroll · Tab topics · ↑/↓ select · Enter open topic · g globals  |
| [crates/squad-tui/src/widgets/help.rs:913](crates/squad-tui/src/widgets/help.rs:913) |  Type to search · Backspace edit · Tab reader  |
| [crates/squad-tui/src/widgets/help.rs:915](crates/squad-tui/src/widgets/help.rs:915) |  Type to search · Backspace edit · Enter open topic · Tab reader  |
| [crates/squad-tui/src/widgets/help.rs:917](crates/squad-tui/src/widgets/help.rs:917) |  Backspace edit · / search · Tab reader · g globals  |
| [crates/squad-tui/src/widgets/help.rs:919](crates/squad-tui/src/widgets/help.rs:919) |  / search · Up/Down select · Enter open topic · Tab reader · g globals  |
| [crates/squad-tui/src/widgets/help.rs:921](crates/squad-tui/src/widgets/help.rs:921) |  PgUp/PgDn scroll · Tab index · / search · g topic  |
| [crates/squad-tui/src/widgets/help.rs:923](crates/squad-tui/src/widgets/help.rs:923) |  Enter insert example · Backspace back · PgUp/PgDn · Tab index · / search  |
| [crates/squad-tui/src/widgets/help.rs:925](crates/squad-tui/src/widgets/help.rs:925) |  Backspace back · PgUp/PgDn scroll · Tab index · / search · g globals  |
| [crates/squad-tui/src/widgets/help.rs:971](crates/squad-tui/src/widgets/help.rs:971) | Enter |
| [crates/squad-tui/src/widgets/help.rs:972](crates/squad-tui/src/widgets/help.rs:972) | Ctrl+J |
| [crates/squad-tui/src/widgets/help.rs:973](crates/squad-tui/src/widgets/help.rs:973) | Esc |
| [crates/squad-tui/src/widgets/help.rs:974](crates/squad-tui/src/widgets/help.rs:974) | F1 |
| [crates/squad-tui/src/widgets/help.rs:984](crates/squad-tui/src/widgets/help.rs:984) | Command-prompt examples below include the mode command. In this guided step, enter only the material described above. |
| [crates/squad-tui/src/widgets/help.rs:1007](crates/squad-tui/src/widgets/help.rs:1007) | Ctrl+L |
| [crates/squad-tui/src/widgets/help.rs:1007](crates/squad-tui/src/widgets/help.rs:1007) | Ctrl+Z |
| [crates/squad-tui/src/widgets/help.rs:1007](crates/squad-tui/src/widgets/help.rs:1007) | Tab |
| [crates/squad-tui/src/widgets/help.rs:1037](crates/squad-tui/src/widgets/help.rs:1037) | Close help, then Esc returns to the menu. These actions belong to that menu; their keys do not run them in the reader. |
| [crates/squad-tui/src/widgets/help.rs:1045](crates/squad-tui/src/widgets/help.rs:1045) | Tab expands or folds More actions. |
| [crates/squad-tui/src/widgets/help.rs:1130](crates/squad-tui/src/widgets/help.rs:1130) | PgDn more |
| [crates/squad-tui/src/widgets/help.rs:1136](crates/squad-tui/src/widgets/help.rs:1136) | Topics: {} · Tab index · key input stays private |
| [crates/squad-tui/src/widgets/help.rs:1138](crates/squad-tui/src/widgets/help.rs:1138) | Topics: {} · / search · Tab index |
| [crates/squad-tui/src/widgets/help.rs:1145](crates/squad-tui/src/widgets/help.rs:1145) | What can I do here? · Tab reader · {}/{}{} |
| [crates/squad-tui/src/widgets/help.rs:1173](crates/squad-tui/src/widgets/help.rs:1173) | > [Enter] Clear search · Backspace to edit |

### crates/squad-tui/src/widgets/human_step.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/human_step.rs:24](crates/squad-tui/src/widgets/human_step.rs:24) | > [Enter] Continue with /continue · /stop cancels |
| [crates/squad-tui/src/widgets/human_step.rs:26](crates/squad-tui/src/widgets/human_step.rs:26) | /answer your-note, then /continue to save |

### crates/squad-tui/src/widgets/input.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/input.rs:425](crates/squad-tui/src/widgets/input.rs:425) | history 2/2 · Down newer · Esc restore draft |

### crates/squad-tui/src/widgets/menu.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/menu.rs:66](crates/squad-tui/src/widgets/menu.rs:66) | ↑/↓ j/k · number/letter · Enter choose · Esc leave |
| [crates/squad-tui/src/widgets/menu.rs:372](crates/squad-tui/src/widgets/menu.rs:372) | {}More actions · Enter expands · Tab folds |
| [crates/squad-tui/src/widgets/menu.rs:668](crates/squad-tui/src/widgets/menu.rs:668) | > [Enter] Continue   [Esc] Back   $/@ prompt · F1 help |

### crates/squad-tui/src/widgets/negative_nancy.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/negative_nancy.rs:17](crates/squad-tui/src/widgets/negative_nancy.rs:17) | Next: > /save keep · /export negative_nancy evidence · Ctrl+C when idle: leave |
| [crates/squad-tui/src/widgets/negative_nancy.rs:19](crates/squad-tui/src/widgets/negative_nancy.rs:19) | Next: > wait for replies · /stop end run · Ctrl+C cancel work; Ctrl+C when idle: leave |

### crates/squad-tui/src/widgets/palette.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/palette.rs:82](crates/squad-tui/src/widgets/palette.rs:82) | No matches · try an action or key · Ctrl+U clears |
| [crates/squad-tui/src/widgets/palette.rs:87](crates/squad-tui/src/widgets/palette.rs:87) | > [Enter] Clear search |

### crates/squad-tui/src/widgets/pick.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/pick.rs:27](crates/squad-tui/src/widgets/pick.rs:27) | Type only two eligible @names · Esc to cancel |
| [crates/squad-tui/src/widgets/pick.rs:28](crates/squad-tui/src/widgets/pick.rs:28) | Type only one eligible @name · Esc to cancel |
| [crates/squad-tui/src/widgets/pick.rs:127](crates/squad-tui/src/widgets/pick.rs:127) | > [Enter] Use {} · or type names · Esc to cancel |

### crates/squad-tui/src/widgets/preflight.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/preflight.rs:347](crates/squad-tui/src/widgets/preflight.rs:347) | ▶ [Enter: Back to edit the request] · Y Confirm · Esc/n/q Back |
| [crates/squad-tui/src/widgets/preflight.rs:599](crates/squad-tui/src/widgets/preflight.rs:599) | ▶ [Enter/Y Confirm] · [N Cancel] · Esc cancels; review the cost above |

### crates/squad-tui/src/widgets/probe.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/probe.rs:215](crates/squad-tui/src/widgets/probe.rs:215) | Prediction matrix · F7 to expand |
| [crates/squad-tui/src/widgets/probe.rs:217](crates/squad-tui/src/widgets/probe.rs:217) | Prediction matrix · F7 to collapse |

### crates/squad-tui/src/widgets/tournament/progress.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/tournament/progress.rs:83](crates/squad-tui/src/widgets/tournament/progress.rs:83) | Peer vote · {received}/{expected} ballots received · {status} · F7 details |

### crates/squad-tui/src/widgets/tournament.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/tournament.rs:210](crates/squad-tui/src/widgets/tournament.rs:210) | Provider diagnostics · F7 show/hide details |

### crates/squad-tui/src/widgets/verdict.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/widgets/verdict.rs:281](crates/squad-tui/src/widgets/verdict.rs:281) | F7 Collapse details · Follow up with @judge |
| [crates/squad-tui/src/widgets/verdict.rs:283](crates/squad-tui/src/widgets/verdict.rs:283) | F7 Expand scores & reasons · Follow up with @judge |

### crates/squad-tui/src/wizard.rs

| Source | Collected hint/template |
|---|---|
| [crates/squad-tui/src/wizard.rs:190](crates/squad-tui/src/wizard.rs:190) | Alt+o |
| [crates/squad-tui/src/wizard.rs:191](crates/squad-tui/src/wizard.rs:191) | Enter |
| [crates/squad-tui/src/wizard.rs:192](crates/squad-tui/src/wizard.rs:192) | Esc |
| [crates/squad-tui/src/wizard.rs:193](crates/squad-tui/src/wizard.rs:193) | F1 |
| [crates/squad-tui/src/wizard.rs:236](crates/squad-tui/src/wizard.rs:236) | > [Enter] Check this key |
| [crates/squad-tui/src/wizard.rs:293](crates/squad-tui/src/wizard.rs:293) | Enter/f |
| [crates/squad-tui/src/wizard.rs:297](crates/squad-tui/src/wizard.rs:297) | Enter/a |
| [crates/squad-tui/src/wizard.rs:300](crates/squad-tui/src/wizard.rs:300) | Esc |
| [crates/squad-tui/src/wizard.rs:316](crates/squad-tui/src/wizard.rs:316) | > Free scan: $0.00 (Enter/f Check free models) (no charge) |
| [crates/squad-tui/src/wizard.rs:329](crates/squad-tui/src/wizard.rs:329) | > Enter/a   |
| [crates/squad-tui/src/wizard.rs:350](crates/squad-tui/src/wizard.rs:350) | This saved room uses paid models. Enter includes them; f switches to free-only. |
| [crates/squad-tui/src/wizard.rs:494](crates/squad-tui/src/wizard.rs:494) | {earlier_evidence}{} preset has {} {qualification} models; three are needed. 1 Cheap · 2 Mid-price · 3 Premium · f Free · e Expert · r Rescan · Esc Back. No other class was substituted. |
| [crates/squad-tui/src/wizard.rs:516](crates/squad-tui/src/wizard.rs:516) | {earlier_evidence}{}: three distinct {qualification} selected by relative price rank. Presets overlap when the pool is small. 1 Cheapest three · 2 Middle three · 3 Highest three · f Free; Space customises. |
| [crates/squad-tui/src/wizard.rs:582](crates/squad-tui/src/wizard.rs:582) | Relative paid presets among {qualification} models: 1 Cheap selects the cheapest three, 2 Mid-price (default) the centered three, 3 Premium the highest-priced three. Presets overlap when the pool is small. Prices include fees for a 500+500-token reply. f Free; Space customises. |
| [crates/squad-tui/src/wizard.rs:591](crates/squad-tui/src/wizard.rs:591) | Enter will {action} (preselected). r retries; k changes the key; f scans free models; b goes back. ↑/↓ choose. Nothing is saved. |
| [crates/squad-tui/src/wizard.rs:598](crates/squad-tui/src/wizard.rs:598) | Too few ready models. Enter will {default} (preselected). u uses ready models when any exist; s includes shaky models; a returns to the key; e opens the expert picker. Esc or q exits. |
| [crates/squad-tui/src/wizard.rs:870](crates/squad-tui/src/wizard.rs:870) | Expert model list on: all readiness levels are visible. Ctrl+G changes room guidance after saving. |
| [crates/squad-tui/src/wizard.rs:986](crates/squad-tui/src/wizard.rs:986) | No model answered yet, so there is nothing to save. Press r to try again, or Esc to change your key. |
| [crates/squad-tui/src/wizard.rs:991](crates/squad-tui/src/wizard.rs:991) | Selected {count}; choose 1–{MAX_MEMBERS}. Space ticks one; f ticks all free answers. |
| [crates/squad-tui/src/wizard.rs:1022](crates/squad-tui/src/wizard.rs:1022) | Enter |
| [crates/squad-tui/src/wizard.rs:1026](crates/squad-tui/src/wizard.rs:1026) | Esc/q |
| [crates/squad-tui/src/wizard.rs:1037](crates/squad-tui/src/wizard.rs:1037) | > Enter/u Use the ones that are ready (default) |
| [crates/squad-tui/src/wizard.rs:1042](crates/squad-tui/src/wizard.rs:1042) | > Enter/s Include shaky ones (default); may fumble contests |
| [crates/squad-tui/src/wizard.rs:1047](crates/squad-tui/src/wizard.rs:1047) | > Enter/a Add a key for paid models (default) |
| [crates/squad-tui/src/wizard.rs:1052](crates/squad-tui/src/wizard.rs:1052) |   Esc/q  Back |
| [crates/squad-tui/src/wizard.rs:1064](crates/squad-tui/src/wizard.rs:1064) | Choose models · {} proven · ↑/↓ Move · e Expert{} |
| [crates/squad-tui/src/wizard.rs:1074](crates/squad-tui/src/wizard.rs:1074) |  · F1 Help |
| [crates/squad-tui/src/wizard.rs:1075](crates/squad-tui/src/wizard.rs:1075) | Space |
| [crates/squad-tui/src/wizard.rs:1077](crates/squad-tui/src/wizard.rs:1077) | Enter |
| [crates/squad-tui/src/wizard.rs:1081](crates/squad-tui/src/wizard.rs:1081) | Esc |
| [crates/squad-tui/src/wizard.rs:1147](crates/squad-tui/src/wizard.rs:1147) | > Space Tick a paid model · r Retry the check · q Back |
| [crates/squad-tui/src/wizard.rs:1158](crates/squad-tui/src/wizard.rs:1158) | Paid models answered. Space ticks one (costs money). |
| [crates/squad-tui/src/wizard.rs:1169](crates/squad-tui/src/wizard.rs:1169) | or press Enter to continue with one. |
| [crates/squad-tui/src/wizard.rs:1303](crates/squad-tui/src/wizard.rs:1303) |  {} more models below ↓ |
| [crates/squad-tui/src/wizard.rs:1307](crates/squad-tui/src/wizard.rs:1307) |  {rows_first} more models above ↑ |
| [crates/squad-tui/src/wizard.rs:1558](crates/squad-tui/src/wizard.rs:1558) | Enter |
| [crates/squad-tui/src/wizard.rs:1559](crates/squad-tui/src/wizard.rs:1559) | ↑/↓ |
| [crates/squad-tui/src/wizard.rs:1561](crates/squad-tui/src/wizard.rs:1561) | Esc |
| [crates/squad-tui/src/wizard.rs:1567](crates/squad-tui/src/wizard.rs:1567) | [r] Retry scan |
| [crates/squad-tui/src/wizard.rs:1568](crates/squad-tui/src/wizard.rs:1568) | [k] Change key |
| [crates/squad-tui/src/wizard.rs:1569](crates/squad-tui/src/wizard.rs:1569) | [f] Use free models ($0) |
| [crates/squad-tui/src/wizard.rs:1570](crates/squad-tui/src/wizard.rs:1570) | [b] Back |
| [crates/squad-tui/src/wizard.rs:1614](crates/squad-tui/src/wizard.rs:1614) | Press r to fetch the list again. If it keeps happening, press Esc to check your key. |
| [crates/squad-tui/src/wizard.rs:1705](crates/squad-tui/src/wizard.rs:1705) | Press r to check again so each price is confirmed. If it keeps happening, press Esc to check your key. |
| [crates/squad-tui/src/wizard.rs:1707](crates/squad-tui/src/wizard.rs:1707) | OpenRouter would not let this key use them. Press Esc to paste a different key, or check yours at openrouter.ai/keys. |
| [crates/squad-tui/src/wizard.rs:1711](crates/squad-tui/src/wizard.rs:1711) | The model list may be out of date, or OpenRouter is having trouble. Press r to try again in a minute; if it keeps happening, press Esc to check your key. |
| [crates/squad-tui/src/wizard.rs:1713](crates/squad-tui/src/wizard.rs:1713) | Press r to try again. If it keeps happening, press Esc to check your key. |

## Review status

Every production screen/footer owner found in the TUI/interactive setup code and its F1 route was read, including disabled/absent routes and all 19 mode mappings. Findings are source-based; terminal rendering was not executed. Unused stored help/renderers are identified separately. No repository changes were made.
