# Widget help follow-ups after the second pass

The second pass owns the original handoffs except the theme picker, result reader and saved-file writers (polish-e), and the room header/expert strip (polish-d). The table records implementation evidence separately from the remaining excluded work. It is not a zero-gap claim.

| Original handoff | Current status / evidence | Remaining text and position |
|---|---|---|
| Guided/event-loop restoration | Implemented. F1 keeps the guided step, selected option, material, result menu and pending confirmation. Help closes to the retained state. `help_coverage` and `now_what` exercise this. | None for the owned help route. |
| Result menus | Implemented menu restoration and contextual result-menu help. Existing default/exit checks cover nineteen modes and both menu forms. The reader widget remains excluded, but its retained-state F1 route now opens dedicated reading help. | None for the help route; a test retains scroll 37 across F1. |
| Theme picker | **Still excluded; integration F1 currently takes the picker, restores the old theme and opens Commands.** A registry/reference entry cannot preserve that discarded state. | In `theme/picker.rs`, keep the picker and preview on F1, open `HelpState::from_app(self, HelpContext::ThemePicker)`, and restore selection/scroll on close. In `App::handle`, let an open help reader receive keys before theme dispatch (`theme_picker.is_some() && help.is_none()`). Under the palette list: `↑/↓: Preview · Enter: Keep · Esc: Restore · F1: Help · Ctrl+C: Exit`. |
| CLI setup key | Implemented masked-buffer preservation, full help search/index, and key-validation waiting/result help. Physical PTY tests verify both sizes and delayed rejection without saving or exposing the synthetic key. | None. |
| Setup model picker | Implemented highlighted-model/readiness/failure help; preserve checked models, selection and scroll. Physical PTY test proves help cannot rescan. | None for the owned route. |
| Setup validation/scan failures | Implemented cause-specific key/setup repairs, full scan/recovery help and catalog/price wait help. Completion waits for help to close. Paid-scan consent keeps its default while browsing. | None for the owned route. |
| Too-small fallback | Implemented visible resize/exit fallback, including one-row terminals and help opened below minimum size. | None. |
| Result/detail reasons | Implemented exhaustive detail status explanations, actual selected claim/presence/report status routing and dynamic terminal cause recovery. Includes reason-code and rebuttal-status fields. Reader implementation remains excluded; the help adapter recognizes reading separately from its action menu. | None for the owned help adapter. |
| MCP errors | Implemented cause-specific diagnostic repairs, structured recovery defaults, task rejection options and canonical project-root handling. The same repair is tested through the serialized result. | None for the audited constructor families. |

The room header/expert strip and saved-file writers are not changed by this pass. Integration must supply their own fixes. Final merge/gate receipts will be recorded in `verification.md`.

The remaining route is now an audited `surface/ThemePicker` contract. `help_coverage::checked_in_audit_covers_the_runtime_help_inventory` intentionally fails with `Commands != ThemePicker` on the current excluded implementation. Do not waive or ignore it. The dedicated topic is implemented and searchable; the owner must preserve the picker and use that topic. The test also requires returning to the retained picker after closing help.
