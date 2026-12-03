# Non-screen source audit candidates

From the repository root, run:

```sh
CARGO_TARGET_DIR="$HOME/squad-targets/no-panics" CARGO_BUILD_JOBS=8 cargo run --offline --quiet --manifest-path scripts/no-panics-audit/Cargo.toml -- "$PWD" > /tmp/no-panics-source.json
```

Run this sequentially with other Cargo work. It is an isolated tooling workspace and adds no product dependency. The assigned target directory must be removed after the task's last build.

The scanner parses owned Rust sources, including conditional platform branches and binary sources, while excluding test functions/modules, the TUI, CLI wizard/output drawing module, and vendored banner renderer. Each candidate includes its file, function/impl, expression span, kind, and whether an index is mutated. It inventories arithmetic, casts, indexing, selected bounds/time methods, fallible-looking unwrap/expect calls, and explicit panic/assert/todo/unreachable macros.

This is a candidate inventory, not a proof of reachability or safety. It deliberately includes total JSON reads, widening casts, map insert/remove operations and floating-point expressions. It does not expand procedural/declarative macros; unparsed macro bodies are recorded as opaque candidates requiring source review. Parsing failures are listed in the output and must be resolved before calling an inventory complete. Mixed CLI functions can include screen lifecycle calls; those remain outside implementation ownership.

Review classifications and source invariants belong in the accompanying audit report. The production guard is the non-test crate lint policy, checked by the workspace Clippy gate.

Mutable receivers (including `_mut` methods) are recorded separately from reads. Macro-token fallback parsing is conservative: a generic closing token sequence may be recorded as shift arithmetic. Reviewers must classify such false positives explicitly rather than treating candidate counts as a vulnerability total. Final source hashes and per-site proofs are retained in the source inventory.
