# 📚 Repair a request from an MCP client

## 📚 What can I do here?

Read the failed tool's message before submitting another request. A headless client has no F1 surface. Cancel its task through the client when it is still running. Keep returned report identifiers and saved paths so you can inspect partial evidence.

| What happened | Repair | What to do next |
|---|---|---|
| Material or file could not be read | Supply inline material or a readable regular file inside the permitted directory. Use the documented source field. | Send a corrected request. |
| A path escaped the allowed directory | Choose a file inside the project or an explicit `--allow-path` root. Reports are written by the server under `squad-mcp-reports/`. | Retry with the corrected paths. |
| Material is empty or too large | Supply the required question and plan. Shorten large material. | Review the new cost preview. |
| Participant or author is invalid | Choose configured member nicknames and enough available models for that mode. | Retry with the corrected participants. |
| A model selector needs resolution | Configure explicit catalog model identifiers as requested by the diagnostic. | Retry after correcting configuration. |
| Free-only policy refused a paid model | Choose free participants and a free judge/rewriter, or supply the tool's bounded paid authorization. | Review the total preview and daily cap. |
| Authorization or its cost bound is missing | Read the tool's input schema and provide its required authorization fields. | Send a new request with a bound you accept. |
| Daily cap reached | Wait for the next reset or change configuration and restart. | Review retained evidence before rerunning. |
| No published price or cost not settled | Select models with published prices or wait for receipts to settle. | Check accounting before another paid run. |
| Another contest is running | Wait or cancel that task through the client. | Start the next task after it ends. |
| A request identifier was reused with changed input | Keep the original result or submit the changed input with a new identifier. | Poll the correct task. |
| The task, session or report was not found | Use an identifier returned by this server and the session that owns it. | Inspect the existing result before starting another. |
| Approval expired or the state changed | Fetch a fresh preview/current task state. | Confirm or answer the current step. |
| A model timed out, disconnected or returned unusable output | Check the diagnostic and retained evidence. Fix model configuration or choose available models. | Start a failed contest again; ordinary reply retry does not restart a contest. |
| Saving failed | Repair directory access or space. Keep the returned result. | Retry saving to a valid destination. |
| HTTP listener or public URL is invalid | Use loopback, or configure the required HTTPS reverse proxy and explicit remote opt-in. | Restart the MCP server with the corrected settings. |
| Bearer credential file permissions are invalid | Use a private regular credential file with the required permissions. | Restart without exposing its contents. |
| OAuth CA file cannot be read | Set `SSL_CERT_FILE` to a readable PEM CA bundle for the private issuer, or unset it to use normal system trust. | Restart the MCP server; do not disable TLS verification. |
| OAuth CA file is invalid or empty | Replace `SSL_CERT_FILE` with a nonempty PEM bundle containing the issuer’s trusted CA certificates. | Restart, then retry authenticated discovery. |
| OAuth issuer, audience or signing keys are invalid | Correct the trusted issuer, audience and provider discovery configuration. | Reconnect the client. |

Transport startup failures and authentication rejections occur before any contest help can open. Their source sites are listed separately in the [audit](../reports/help-audit/states.md). This guide supplies repairs; it does not add new MCP tool fields or change authorization policy.

## 🔁 Request recovery flow

```mermaid
flowchart TD
    A[Tool error or partial result] --> B[Read code, fix and options]
    B --> C{Execution still active?}
    C -->|Yes| D[Cancel through the matching task or run API]
    C -->|No| E[Inspect retained evidence]
    D --> E
    E --> F[Correct material, members or configuration]
    F --> G[Choose fresh paid authorization if needed]
    G --> H[Submit corrected request]
```

| Execution kind | Inspect | Cancel |
| --- | --- | --- |
| Blocking direct review | Returned structured result and saved report | Client protocol cancellation |
| Explicit MCP task | `tasks/get` in its owning HTTP session | `tasks/cancel` |
| Durable question or tournament start | `squad_contest_status`, `squad_contest_result` | `squad_contest_cancel` |

Cancellation can retain charges for provider requests already started. A direct
paid retry needs a newly chosen `max_usd`; suggested calls omit it. Exact fields
come from `tools/list`, summarized in [the MCP reference](../mcp.md).
