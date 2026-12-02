# MCP conformance evidence

The matrix was driven offline on 2026-12-02 against the built server, using
Inspector 2.17.0, Python mcp 2.3.0 and TypeScript SDK 1.32.2. The Node runtime
was 26.14.0, Python 3.15.2, Ajv 8.20.0 and jsonschema 4.26.0. Provider answers
and accounting are synthetic loopback fixtures, with no real provider requests.
The server exposes 13 tools, including the five direct contest tools in the brief.

Final matrix and workspace gate results are being recorded on this branch.
Inspector CLI cancellation is unverified: no cancellation API is exposed, and
requestTimeout did not interrupt the fixture call. Both SDK cancellation APIs
and Rust protocol cancellation are exercised separately.

The scripts live in [scripts/mcp-conformance](../../../scripts/mcp-conformance/README.md).
The [worked examples](../../mcp-fixture-examples.md) and [JSON excerpts](examples.json)
contain real captured fixture results, with the temporary report root normalized.
The [client configuration page](../../mcp-clients.md) cites the clients' own docs.
