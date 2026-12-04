# 📚 Offline MCP client conformance

Opt-in developer checks; `cargo test --workspace` never invokes npm or pip.
The Rust protocol matrix lives in `crates/squad-cli/tests/mcp.rs` and uses the
in-process loopback fixture. These scripts exercise the built binary using
unmodified official clients, with fresh HOME and room directories, an empty
server environment, synthetic credentials and `--env-file /dev/null`.

Install these pinned versions in a temporary directory (Node 26 and Python 3.11+
were used; the recorded run used Python 3.15). Installation needs the network;
the actual matrix uses only loopback:

```sh
clients=$(mktemp -d)
cd "$clients"
npm init -y
npm install --save-exact @modelcontextprotocol/inspector@2.17.0 \
  @modelcontextprotocol/sdk@1.32.2 ajv@8.20.0 ajv-formats@3.0.1
python3 -m venv venv
venv/bin/pip install mcp==2.3.0 jsonschema==4.26.0
cd /absolute/path/to/checkout
export CARGO_TARGET_DIR="$HOME/squad-targets/mcp" CARGO_BUILD_JOBS=8
cargo build -p squad-cli --bin squad --example mock_openrouter
"$clients/venv/bin/python" scripts/mcp-conformance/run.py \
  --target "$CARGO_TARGET_DIR" --clients "$clients" --output /tmp/mcp-matrix.json
# After all Cargo verification has finished:
rm -rf "$CARGO_TARGET_DIR" "$clients"
```

`--stack python`, `--stack typescript`, or `--stack inspector` selects one client.
The output records the matrix and real fixture results; a failed row exits 1.
No package installation occurs in `run.py`. Node runs the TypeScript SDK's
published JavaScript entrypoints directly, without a TypeScript compiler.

Inspector is invoked with `npx --no-install @modelcontextprotocol/inspector --cli`,
`--config`, `--server`, `--format json`, `--method tools/list --strict`, and
`--method tools/call --tool-name NAME --tool-args-json JSON`.
It starts a new connection for each command. Its concurrent check uses one
connection with `--load --load-concurrency 2 --load-requests 2`.

`tap.py` records unchanged stdio messages; a loopback TCP relay records HTTP response bytes. They observe Inspector progress and deliberately cut its
connection while a fixture call is running. The HTTP relay rewrites Host/Origin for its upstream address and otherwise forwards
requests and responses. Inspector cancellation remains unverified: its one-shot CLI
has no cancellation API, and a configured requestTimeout did not cancel the call.
The SDK adapters use their cancellation APIs; abrupt disconnect kills only the
test adapter process. The harness verifies no active contest, queued/running
contest work or unstarted reservation remains, then checks the work count stays
stable. Already started calls can remain charged or reserved for reconciliation.

Every direct tool receives valid input, missing material, wrong types, a material
over 1 MiB, a parent traversal and an absolute outside path. For Inspector the
oversize case uses a file: macOS cannot pass a megabyte as an argv element. HTTP
inline over-limit requests receive 413; oversized files receive a tool error.
The fixture explicitly permits its temporary project root with `--allow-path .`,
so file-size checks reach material validation. Inspector must return the exact
`MESSAGE_TOO_LARGE` code for its oversized-file case. The auxiliary eight tools
are also called, and every advertised schema is compiled.
SDK cancellation and disconnect run separately for every direct contest engine.
Inspector disconnect likewise runs each engine. Inspector cancellation has the
limitation stated above.

Primary sources read when implementing the adapters:

- 🔹 [Inspector CLI](https://github.com/modelcontextprotocol/inspector/blob/main/clients/cli/README.md)
- 🔹 [Python client documentation](https://py.sdk.modelcontextprotocol.io/client/)
- 🔹 [TypeScript client documentation](https://github.com/modelcontextprotocol/typescript-sdk/blob/v1.x/docs/client.md)

The installed clients' implementation was also inspected for cancellation,
request timeouts, output validation and task capability handling. These links
describe moving upstream branches; versions above identify the recorded run.

## 🧭 Harness map

| File / option | Purpose |
| --- | --- |
| `run.py --target DIR --clients DIR --output FILE` | Use prebuilt `debug/squad` and `debug/examples/mock_openrouter`; write matrix and fixture examples |
| `--stack python` | Official Python SDK adapter in `client.py` |
| `--stack typescript` | Official TypeScript SDK adapter in `client.mjs` |
| `--stack inspector` | Inspector CLI through its config-based interface |
| `tap.py` | Observe stdio wire traffic without changing protocol messages |

Repeat `--stack` to select several clients. Omitting it runs all client stacks over
both stdio and HTTP. `--output` is required and is rewritten after each matrix row,
so a retained partial artifact is not proof that the complete matrix passed.
Read its `failures` array and the runner exit code. CLI/UI registration commands in
[client setup](../../docs/mcp-clients.md) are mapped to these adapters; desktop and
terminal client UIs are not exercised by this harness.

```mermaid
flowchart LR
    A[Prebuilt binaries and pinned clients] --> B[Fresh isolated fixture]
    B --> C[stdio and authenticated HTTP]
    C --> D[List and validate advertised schemas]
    D --> E[Valid calls and refusals]
    E --> F[Progress, concurrency and lifecycle checks]
    F --> G[Matrix, examples and failures JSON]
```
