E2E-MCP-006 — owner: TUI help integration. Trigger: this branch’s new private-CA diagnostics. This is not an inherited lifecycle failure and is not a flaky deadline. The full gate retains the unmodified failing test checked_in_audit_covers_the_runtime_help_inventory in squad-tui/help_coverage. The source-derived audit now accepts exactly the two new causes, and docs/help/mcp.md documents their repairs, but the compiled help::mcp::repair lookup has no entries for them. The failure is at crates/squad-tui/tests/help_coverage.rs:2153, missing MCP cause repair: mcp/oauth/006ed8e62ac4328e.

The user assigned TUI source files to a sibling, so this branch does not edit crates/squad-tui/src/help/mcp.rs. Apply these exact entries to its REPAIRS table beside the other OAuth entries:

```rust
    (
        "could not read MCP OAuth CA file",
        "Set SSL_CERT_FILE to a readable PEM CA bundle for the private issuer, or unset it to use normal system trust. Restart the MCP server without disabling TLS verification.",
    ),
    (
        "invalid MCP OAuth CA file",
        "Replace SSL_CERT_FILE with a nonempty PEM bundle containing the private issuer’s trusted CA certificates, then restart the MCP server and retry authenticated discovery.",
    ),
```

Both messages are real process-tested refusal branches: missing file; malformed/empty certificate bundle. The source contracts are mcp/oauth/f66506fa482bfeab (read failure, one site) and mcp/oauth/006ed8e62ac4328e (invalid bundle, two sites). Do not remove the contracts, soften the lookup assertion or mark the test ignored. Review the affected TUI inventory/source lock in the sibling’s workflow rather than approving unrelated source changes.

Validate the runtime lookup using cargo test -p squad-tui --test help_coverage checked_in_audit_covers_the_runtime_help_inventory -- --exact, then python3 docs/help/audit.py --check and the applicable TUI inventory guard. Existing recorded base-2475 isolation passes because that base has neither new CA-file diagnostic; it does not absolve this branch’s integration requirement. The full native gate remains FAIL until this repair lands.
