//! Cause-specific repairs for MCP diagnostics. Reading help never retries a request.
pub const REPAIRS: &[(&str, &str)] = &[
    (
        "Worst-case cost {bound:.6} USD exceeds the {threshold:.6} USD confirmation threshold. 0 provider calls started.",
        "Direct review tools decline before dispatch, so no preview appears in the TUI. Use verified free members or reduce the review scope, or restart the MCP server with --allow-self-confirm. Only squad_ask and tournament start leave a preview to confirm in the TUI; that preview applies your confirmation limit.",
    ),
    (
        "Retry without confirm to get the exact quote and receipt.",
        "Request a fresh quote without confirmation. Review its exact maximum, then confirm with the receipt from that quote.",
    ),
    (
        "Path is not safe review material. Set --allow-path DIR to an explicit project root, or supply subject text.",
        "Choose text input or a non-secret UTF-8 file inside an explicit --allow-path project directory. Keep private files outside review material.",
    ),
    (
        "File cannot be read.",
        "Check that the allowed project file exists and is readable, or supply its text as the subject. Retry with the corrected path.",
    ),
    (
        "Expected a regular UTF-8 file of at most 1048576 bytes.",
        "Supply exactly one nonempty subject or one regular UTF-8 project file, at most 1048576 bytes. Remove the other input and split larger material into focused reviews.",
    ),
    (
        "File must contain UTF-8 text.",
        "Convert the review material to UTF-8 plain text without binary data, or supply a plain-text subject.",
    ),
    (
        "Binary content is not review material.",
        "Convert the review material to UTF-8 plain text without binary data, or supply a plain-text subject.",
    ),
    (
        "Expected 1 to 1048576 bytes of review material.",
        "Supply exactly one nonempty subject or one regular UTF-8 project file, at most 1048576 bytes. Remove the other input and split larger material into focused reviews.",
    ),
    (
        "Supply exactly 1 nonempty subject or path, at most 1048576 bytes.",
        "Supply exactly one nonempty subject or one regular UTF-8 project file, at most 1048576 bytes. Remove the other input and split larger material into focused reviews.",
    ),
    (
        "Working directory is unavailable.",
        "Restart Squad from an existing readable project directory. Keep the original review material and retry from that directory.",
    ),
    (
        "Configuration unavailable.",
        "Run squad doctor from the same project directory. Correct the reported configuration and restart the MCP server.",
    ),
    (
        "max_usd must be nonnegative and within the supported range.",
        "Set a smaller nonnegative max_usd in dollars after reviewing the cost preview. Zero authorizes verified free work only.",
    ),
    (
        "max_usd must be finite and at least 0 USD.",
        "Set max_usd to a finite nonnegative dollar amount. Zero permits only verified free work; approve a paid amount only after reviewing its cost preview.",
    ),
    (
        "Nancy accepts 1 to 5 rounds; Grill accepts 1 to 10 (default 3); other modes determine their own steps.",
        "Choose 1–5 rounds for the plan revision review or 1–10 for cross-examination. Omit rounds for modes that determine their own steps.",
    ),
    (
        "Invalid member nickname.",
        "Use configured member nicknames from squad_roster. Correct spelling and remove names outside this room.",
    ),
    (
        "max_usd is absent (0 USD authorized); {} selected members have paid, unknown or unavailable pricing.",
        "Keep free-only authorization and choose verified free members and judge, or explicitly approve a sufficient dollar cap after reviewing prices.",
    ),
    (
        "{} eligible selected members; {min} distinct configured members required.",
        "Choose the required number of distinct configured members with usable models. Use squad_roster to check names and readiness before retrying.",
    ),
    (
        "max_usd is absent (0 USD authorized), but this mode's judge/fallback judge is paid or has unknown pricing.",
        "Keep free-only authorization and choose verified free members and judge, or explicitly approve a sufficient dollar cap after reviewing prices.",
    ),
    (
        "Material exceeds the room input limit.",
        "Shorten or correct the review material to fit the configured room input limit. Split larger material into focused reviews and request a fresh preview.",
    ),
    (
        "Cancelled before admission; 0 calls started.",
        "No model call started. Keep the material and submit a new request only if you want another review.",
    ),
    (
        "Expected a preview before dispatch (0 USD authorized).",
        "Request a fresh cost preview. Review its participants and upper bound before confirming. No work was authorized.",
    ),
    (
        "Bounded cost {bound:.6} USD exceeds authorized max_usd {:.6} USD, or call was cancelled. 0 provider calls started.",
        "No model call started. Reduce the work or explicitly authorize a cap covering the shown upper bound. A cancelled call needs a new request.",
    ),
    (
        "Cancelled; unstarted reservations released. Already started provider calls may remain billable.",
        "Read retained results and cost before starting again. Unstarted reservations were released; started calls may still be billed.",
    ),
    (
        "Could not export report.",
        "Keep the run identifier and structured findings. Reconnect and export the retained contest after checking its stored result and export target.",
    ),
    (
        "Cannot create squad-mcp-reports; check directory permissions and retry.",
        "Keep the returned findings. Check free disk space and project directory permissions, then export the retained report again.",
    ),
    (
        "Cannot resolve report directory.",
        "Use a readable real report directory inside the project rather than a link outside it. Export the retained report after repairing the destination.",
    ),
    (
        "Report directory resolves outside working directory.",
        "Use a readable real report directory inside the project rather than a link outside it. Export the retained report after repairing the destination.",
    ),
    (
        "Cannot save report; check directory permissions.",
        "Keep the returned findings. Check free disk space and project directory permissions, then export the retained report again.",
    ),
    (
        "Could not finish saving report.",
        "Keep the returned findings. Check free disk space and project directory permissions, then export the retained report again.",
    ),
    (
        "Cannot encode redacted result.",
        "Keep the retained contest. Run squad doctor and retry reading the result; do not remove redaction.",
    ),
    (
        "MCP self-confirmation is disabled. Restart with --allow-self-confirm only after operator authorization. A human can also confirm tournament previews in the TUI.",
        "Ask a human to confirm the preview in the terminal. Enable --allow-self-confirm only when the operator authorized this server to approve work.",
    ),
    (
        "The MCP room has shut down.",
        "Restart the MCP server and reconnect the client. Reopen retained work rather than resubmitting an uncertain request.",
    ),
    (
        "{ALIAS_PIN_REQUIRED}: {} unpriced selector(s) in {}. Alias identity requires generation probes whose price cannot be bounded before resolution. Run squad catalog and pin these variables to explicit model IDs, then restart. 0 provider calls started.",
        "Run squad catalog and pin the indicated model settings to explicit model identifiers. Restart the server; no provider call started.",
    ),
    (
        "Could not read the room roster.",
        "Reconnect and read retained room history using its existing run identifier. Run squad doctor if stored events remain unreadable. Inspect history before resubmitting uncertain work.",
    ),
    (
        "Could not read questions.",
        "Reconnect and read retained room history using its existing run identifier. Run squad doctor if stored events remain unreadable. Inspect history before resubmitting uncertain work.",
    ),
    (
        "request_id must be a UUID.",
        "Supply a valid UUID for request_id. Reuse it only for the same unchanged submission.",
    ),
    (
        "Invalid ordinary question or participant.",
        "Supply nonempty ordinary question text and configured recipients from squad_roster. Use dedicated contest tools for contests.",
    ),
    (
        "An ordinary question is required.",
        "Supply nonempty ordinary question text and configured recipients from squad_roster. Use dedicated contest tools for contests.",
    ),
    (
        "Invalid ordinary question.",
        "Supply nonempty ordinary question text and configured recipients from squad_roster. Use dedicated contest tools for contests.",
    ),
    (
        "The question is still in progress.",
        "Wait and poll the existing run identifier. Confirm a pending preview in the terminal or cancel the original work. Do not submit duplicate work.",
    ),
    (
        "The tournament is still in progress.",
        "Wait and poll the existing run identifier. Confirm a pending preview in the terminal or cancel the original work. Do not submit duplicate work.",
    ),
    (
        "Could not export the tournament.",
        "Keep the run identifier and structured findings. Reconnect and export the retained contest after checking its stored result and export target.",
    ),
    (
        "Could not shut down the room.",
        "Reconnect and inspect the session before retrying shutdown. Already accepted work may still be running.",
    ),
    (
        "Could not create run ID.",
        "Retry once with a new request identifier. If it repeats, run squad doctor and retain the diagnostic.",
    ),
    (
        "run_id must be a Squad run ID.",
        "Copy a Squad run identifier returned by this server. Use current room history to find retained work.",
    ),
    (
        "jury must be judge or peers",
        "Set jury to judge or peers. Choose judge for the configured judge, or peers for participant voting.",
    ),
    (
        "A brief is required.",
        "Supply a nonempty brief describing the question or plan to review, then request a fresh preview.",
    ),
    (
        "Invalid participant nickname.",
        "Use configured member nicknames from squad_roster. Correct spelling and remove names outside this room.",
    ),
    (
        "Participant nicknames must be distinct.",
        "Choose the required number of distinct configured members with usable models. Use squad_roster to check names and readiness before retrying.",
    ),
    (
        "Selected {} participants; at least {} {} required. Edit the participant list and retry, or cancel.",
        "Choose the required number of distinct configured members with usable models. Use squad_roster to check names and readiness before retrying.",
    ),
    (
        "Invalid tournament brief.",
        "Shorten or correct the review material to fit the configured room input limit. Split larger material into focused reviews and request a fresh preview.",
    ),
    (
        "Invalid tournament request.",
        "Correct the participant list, jury choice and brief. Request a fresh preview before confirming work.",
    ),
    (
        "Could not read tournament history.",
        "Reconnect and read retained room history using its existing run identifier. Run squad doctor if stored events remain unreadable. Inspect history before resubmitting uncertain work.",
    ),
    (
        "Unexpected tournament receipt.",
        "Inspect room history before resubmitting. The original request may already have been accepted.",
    ),
    (
        "Tournament cost estimate is unavailable.",
        "Do not confirm without a usable estimate. Choose models with published prices and request a fresh preview.",
    ),
    (
        "Could not read tournament activity.",
        "Reconnect and read retained room history using its existing run identifier. Run squad doctor if stored events remain unreadable. Inspect history before resubmitting uncertain work.",
    ),
    (
        "Could not read question.",
        "Reconnect and read retained room history using its existing run identifier. Run squad doctor if stored events remain unreadable. Inspect history before resubmitting uncertain work.",
    ),
    (
        "MCP OAuth issuer must be an HTTPS URL",
        "Set --oauth-issuer to the provider HTTPS issuer URL and restart the MCP server.",
    ),
    (
        "MCP OAuth audience and owner subject are required",
        "Configure the OAuth audience and owner subject to match the intended client and operator, then restart.",
    ),
    (
        "MCP OAuth discovery issuer did not match configured issuer",
        "Use the exact issuer advertised in provider discovery. Correct configuration before reconnecting.",
    ),
    (
        "MCP OAuth provider has no supported RS256 or ES256 signing keys",
        "Configure an OAuth provider publishing supported RS256 or ES256 signing keys. Refresh discovery before reconnecting.",
    ),
    (
        "MCP public URL must be an HTTPS /mcp URL (HTTP is allowed for loopback bearer mode)",
        "Set --public-url to the client-facing HTTPS URL ending in /mcp. Loopback bearer mode may use HTTP.",
    ),
    (
        "Non-loopback HTTP requires an HTTPS --public-url and --allow-remote; use loopback, configure a TLS proxy, or stop the server",
        "Use a loopback listener, or configure an HTTPS reverse proxy with --public-url and explicitly permit remote access with --allow-remote.",
    ),
    (
        "MCP HTTP must listen on loopback; --allow-remote explicitly permits other interfaces behind an HTTPS reverse proxy",
        "Use a loopback listener, or configure an HTTPS reverse proxy with --public-url and explicitly permit remote access with --allow-remote.",
    ),
    (
        "loopback MCP public URL port must match the listener",
        "Set the loopback public URL port to the actual --http listener port, then reconnect.",
    ),
    (
        "MCP bearer token file must be a private regular file (chmod 600)",
        "Use a private regular token file owned by the operator with chmod 600. Do not use a symbolic link.",
    ),
    (
        "MCP bearer token file must contain one valid bearer token of at least 32 bytes",
        "Create one valid bearer token of at least 32 bytes in a private token file. Use the same token in the client; never put it in a URL.",
    ),
    (
        "MCP protocol startup failed",
        "Check that the MCP client uses the configured stdio or HTTP transport and compatible protocol, then reconnect.",
    ),
    (
        "Session already has 16 running tasks",
        "Wait for an active task to finish or cancel one through tasks/cancel using its returned identifier. Then submit the new request.",
    ),
    (
        "Session task limit reached",
        "Wait for an active task to finish or cancel one through tasks/cancel using its returned identifier. Then submit the new request.",
    ),
    (
        "Unknown or expired task",
        "Use a task identifier returned in this session. Submit a new review if the result expired; polling its old identifier cannot restore it.",
    ),
    (
        "Cannot create private HTTP token file",
        "Check the token directory permissions and use an unused writable file path. Keep existing token files unchanged, or pass --token-file with a valid private file.",
    ),
    (
        "Cannot create token directory",
        "Choose a writable private directory or repair its permissions. You can pass --token-file with an existing private token file instead of generating one.",
    ),
    (
        "Cannot obtain secure randomness for HTTP token",
        "Restore read access to /dev/urandom and retry. You can instead supply an existing securely generated private --token-file. Do not use a predictable token.",
    ),
    (
        "Cannot save HTTP token",
        "Check free disk space and private directory permissions. Remove only the incomplete token file from this failed attempt, then retry with a new private file path.",
    ),
    (
        "HTTP requires bearer or OAuth authentication",
        "add squad mcp --http <address> --token-file <file> (a private file, chmod 600).",
    ),
    (
        "HTTP token generation requires valid configuration; pass --token-file or run squad setup",
        "Run squad setup to repair configuration, then restart squad mcp. Alternatively, pass --token-file with an existing valid private token file.",
    ),
    (
        "Invalid MCP listener URL",
        "pass a valid address to squad mcp --http, for example 127.0.0.1:8790.",
    ),
    (
        "MCP HTTP server failed: {}",
        "restart squad mcp --http <address>; squad doctor checks the setup it needs.",
    ),
    (
        "MCP OAuth discovery must advertise an HTTPS JWKS URL",
        "Use an issuer whose discovery document gives an HTTPS signing-key address. Correct the provider configuration or --oauth-issuer, then reconnect.",
    ),
    (
        "MCP service task failed",
        "restart your MCP client; squad doctor checks the setup.",
    ),
    (
        "MCP shutdown timed out",
        "restart the MCP client and server; accepted work is recovered on the next open.",
    ),
    (
        "OAuth requires an audience",
        "Set --oauth-audience to the audience expected in access tokens for this MCP server, then restart.",
    ),
    (
        "OAuth requires the allowed owner subject",
        "Set --oauth-subject to the authorized owner account subject, then restart. Tokens from another subject are not accepted.",
    ),
    (
        "could not bind MCP HTTP listener: {}",
        "pick a free loopback address, for example squad mcp --http 127.0.0.1:8790 --token-file <file>.",
    ),
    (
        "could not read MCP OAuth CA file",
        "Set SSL_CERT_FILE to a readable PEM CA bundle for the private issuer, or unset it to use normal system trust. Restart the MCP server without disabling TLS verification.",
    ),
    (
        "invalid MCP OAuth CA file",
        "Replace SSL_CERT_FILE with a nonempty PEM bundle containing the private issuer’s trusted CA certificates, then restart the MCP server and retry authenticated discovery.",
    ),
    (
        "could not create MCP OAuth discovery client",
        "check system TLS certificates and the --oauth-issuer URL, then restart squad mcp.",
    ),
    (
        "could not fetch MCP OAuth provider metadata",
        "check the issuer URL, connectivity and its discovery metadata/signing keys, then restart squad mcp.",
    ),
    (
        "could not fetch MCP OAuth signing keys",
        "Check connectivity to the HTTPS signing-key address advertised by the issuer. Correct provider discovery configuration and retry.",
    ),
    (
        "could not fetch MCP OIDC provider metadata",
        "check the issuer URL and connectivity to its discovery metadata, then restart squad mcp.",
    ),
    (
        "could not inspect MCP bearer token file",
        "check the --token-file path exists and you can read it, then chmod 600 it.",
    ),
    (
        "could not open MCP bearer token file",
        "check the --token-file path exists and you can read it, then chmod 600 it.",
    ),
    (
        "could not read MCP HTTP listener address: {}",
        "pick a free loopback address, for example squad mcp --http 127.0.0.1:8790 --token-file <file>.",
    ),
    (
        "could not read MCP bearer token file",
        "check the --token-file path exists and you can read it, then chmod 600 it.",
    ),
    (
        "could not set the MCP HTTP listener port",
        "pick a free loopback address, for example squad mcp --http 127.0.0.1:8790 --token-file <file>.",
    ),
    (
        "invalid MCP OAuth provider metadata",
        "Correct the issuer discovery document to provide valid issuer and signing-key metadata, or choose the correct --oauth-issuer. Then reconnect.",
    ),
    (
        "invalid MCP OAuth signing key document",
        "The issuer returned an unreadable signing-key document. Restore a valid JSON signing-key set at its advertised address, then reconnect.",
    ),
    (
        "invalid MCP resource metadata URL",
        "pass a valid https address to squad mcp --public-url.",
    ),
    (
        "missing MCP public URL hostname",
        "set --public-url to an HTTPS /mcp URL with a hostname.",
    ),
    (
        "Model ping check failed. Run squad doctor or squad setup in a terminal.",
        "Run squad doctor or squad setup in a terminal to inspect failed members, then choose a working roster. Keep the current session if work was already accepted.",
    ),
    (
        "Contest worker stopped unexpectedly",
        "Reconnect, inspect the retained session and cost, and stop any still-running work before resubmitting. Keep the original material; do not assume the request was unsent.",
    ),
];
/// Match the literal parts of a format template in order.
pub fn repair(cause: &str) -> Option<&'static str> {
    REPAIRS
        .iter()
        .find(|(template, _)| {
            let mut remaining = cause;
            template
                .split(['{', '}'])
                .enumerate()
                .filter(|(i, part)| i % 2 == 0 && !part.is_empty())
                .all(|(_, part)| {
                    if let Some(index) = remaining.find(part) {
                        remaining = &remaining[index + part.len()..];
                        true
                    } else {
                        false
                    }
                })
        })
        .map(|(_, repair)| *repair)
}
