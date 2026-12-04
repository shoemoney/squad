# 📊 Performance measurement guide

Performance results apply to the binary, machine and workload that produced them. This page describes the current harnesses; [the release performance record](reports/v1.0.0-performance.md) retains earlier observations and their qualifications. No timing or memory figure here is a new measurement of this branch.

## 🧭 Choose the workload

```mermaid
flowchart LR
    Question[Performance question] --> Render[Render and reader benchmarks]
    Question --> Streams[Sustained stream benchmarks]
    Question --> Process[Offline process measurements]
    Render --> Evidence[Record binary, date, host, command and load]
    Streams --> Evidence
    Process --> Evidence
```

| Question | Harness | Source |
|---|---|---|
| Effects frame cost | `fx_frame` | [Benchmark](../crates/squad-tui/benches/fx_frame.rs) |
| Synthetic stream load | `twelve_streams` | [Benchmark](../crates/squad-tui/benches/twelve_streams.rs) |
| Composed transcript load | `composed_streams` | [Benchmark](../crates/squad-tui/benches/composed_streams.rs) |
| Reader operations | `v1_reader` | [Benchmark](../crates/squad-tui/benches/v1_reader.rs) |
| Render path | `render_path` | [Benchmark](../crates/squad-tui/benches/render_path.rs) |
| Startup, idle and saved sessions | `scripts/perf-v1.py` | [Offline driver](../scripts/perf-v1.py) |

## 🧪 Reproduction commands

On a development machine available for measurement, build before timing. These commands are instructions, not a receipt that they ran on this documentation revision.

```bash
cargo bench -p squad-tui --locked --bench fx_frame --bench twelve_streams --bench composed_streams --bench v1_reader --bench render_path --no-run
cargo bench -p squad-tui --locked --bench fx_frame
cargo bench -p squad-tui --locked --bench v1_reader
```

The [manual macOS workflow](../.github/workflows/mac-perf.yml) records the environment, compiles first, runs effects invariants and sustained stream gates, then uploads `mac-perf-results`. Its commands and benchmark assertions are the source for the current gate configuration.

## 🧾 Evidence required for a result

- 📅 Record the measurement date and source commit.
- 🖥️ Record machine model, OS, CPU, memory and competing load.
- 🔢 Record exact command, environment overrides, viewport and workload duration.
- 📦 Record binary path and checksum, build profile and toolchain.
- 📈 Retain raw samples, failures and tail latency alongside summaries.
- 🔌 State whether the workload uses loopback fixtures, headless rendering or a native terminal.

<details>
<summary>⏱️ Offline process driver</summary>

[`perf-v1.py`](../scripts/perf-v1.py) accepts a binary path and a new output directory. It uses the review-kit harness and its Python dependencies, writes a binary/source manifest, checks for an active `Runner.Worker`, and records host context with measurements. It refuses measurements when a CI worker is active. Follow the [original reproduction record](reports/v1.0.0-performance.md) for its environment and optional probes. Do not run timing workloads alongside CI or test workers.

</details>

Future performance work is tracked in [ROADMAP](../ROADMAP.md).
