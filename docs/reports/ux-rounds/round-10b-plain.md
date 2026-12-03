# Round 10b: human and machine headless output

The reviewed F9 failure filled plain and dumb-terminal output with internal event/usage JSON. The round-10 accessibility score was 7/10. The review's original before captures remain at `origin/docs/ux-round-10:docs/reports/ux-rounds/round-10-evidence/findings/F9/` (`plain-full-output.txt` and `dumb-full-output.txt`).

CLI presenters now keep event objects, provider metadata, identifiers, error codes and usage records behind `--json`, including verbose sends. Human results show named replies, public mode findings, outcome, saved paths and dollar cost. Acknowledgements and running progress use stderr. Pending human questions use readable instructions; preflight settings use named values rather than serialized JSON. Session listings use dates, titles and message counts; explicit JSON supplies selection identifiers. Catalog proof output omits the machine merge patch in human mode.

`--json` writes versioned JSON objects as JSON lines to stdout, including argument errors, help and version requests. Parse the entire stream, not only its first line. Human exports are presented without hidden audit/detail blocks; saved Markdown files and JSON export content retain their original data.

Literal reply content is preserved: a user can request JSON, UUIDs or uppercase configuration names in a model answer. Those are content, not application-generated protocol records. Actual saved paths are also preserved exactly, including user-selected names or session directories containing UUIDs. Tests distinguish these public values from protocol identifiers/codes.

The regression matrix runs every headless subcommand, all 19 modes, and the guided plan chain against a loopback provider with a cleared environment, private home/data directory and `/dev/null` env file. It checks human streams for serialized objects, protocol UUIDs and typed error/status codes, then parses all JSON stdout records. Additional real 80×24 PTY checks cover normal, explicit plain, TERM=dumb and NO_COLOR sends with stderr separated. MCP retains its independent JSON-RPC wire contract; its help is covered by the CLI matrix and its wire behavior by the existing MCP tests.

No saved-document writer in squad-core or drawing code in squad-tui was edited. No real provider was called and no service was stopped.

Verification and executed guidance examples follow below.
