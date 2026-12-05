# Inherited MCP inventory failures

At 1746749dd, the requested shared-financial merge adds schema 28 and typed MCP output fields without their pinned MCP/data rows. The inventory gate fails for `data-migration-28`, `mcp-output-acceptedat`, `mcp-output-billingnotices`, `mcp-output-details`, `mcp-output-eventid`, and `mcp-output-text`.

Exact change for the MCP owner: add all six rows to `docs/e2e/features-mcp-data.md` with real consumer checks in the MCP/data suite, covering migration preservation and the typed output fields; retain the extraction and schema-property gates. Do not skip or dynamically waive unknown fields. Rerun `every_mcp_data_surface_has_a_feature_row` and the four failing MCP tests: `conformance_http_every_direct_tool_schema_validity_and_refusals`, `conformance_stdio_every_direct_tool_schema_validity_and_refusals`, `help_coverage_stdio_discovers_tools_without_credentials_provider_io_or_banner`, `streamable_http_requires_bearer_for_discovery_and_calls`. The latter four stop on `mcp-output-billingnotices`.

No authored MCP code, tests, or inventory change was made by the CLI owner. Raw evidence is in the remaining-workspace test log.

unverified
