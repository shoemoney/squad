# Round-ten flow integration

Merged source `fff2f2db6`, explicitly handed off with a 3,621/0 full gate by the release coordinator. This is the source worker's receipt, not a parent reproduction. The merge retains both writer and flow changelog entries.

A parent regression reproduced blank Enter opening earlier saved-material details instead of the advertised committed pause default. Dispatch now gives a committed continuation priority, while ordinary active provider work still consumes empty Enter as Wait and idle saved-material details remain available. The regression covers Debate/Grill picks, Census plan acceptance and Readback/Debug/PRD human prompts with retained cards. Existing fresh-app cases remain.

Parent scoped checks: 287 passed, 0 failed, 0 ignored; all 54 CLI PTY tests and strict workspace all-target Clippy pass. Help, keyboard, selection, pause, active-work Wait and cancellation assertions remain. No snapshot, assertion or deadline was weakened. Final combined workspace gate/CI follow the additional release repairs.
