# 🔎 Parser boundary

The public entry points are exported by [`mod.rs`](mod.rs). `parse(raw, &SubmissionMeta, &ParseContext)` parses human input using supplied room and record snapshots. Parsing performs no provider calls or storage writes.

## 🧭 Input to admission

```mermaid
flowchart LR
    Input[Raw input and submission metadata] --> Parse[parse with supplied context]
    Parse --> AST[ParsedInput or parser error]
    AST --> Validate[validate_context with authoritative snapshot]
    Validate --> Request[Request conversion]
    Request --> Router[Core admission and commit]
```

| Source | Purpose |
|---|---|
| [`context.rs`](context.rs) | Public parsing context, authoritative validation and reference binding |
| [`parser.rs`](parser.rs), [`lexer.rs`](lexer.rs) | Grammar and lexical handling |
| [`types.rs`](types.rs) | AST, variable updates and export scopes |
| [`validate_context.rs`](validate_context.rs) | Source and pick eligibility |
| [`../requests.rs`](../requests.rs) | `Request::from_parsed` and `Request::from_parsed_with_context` |

## 🔐 Authority stays with the router

- 🧾 The parser returns staged variable updates and typed actions. It does not commit configuration or advance contests.
- 🔄 Revalidate mutable references with authoritative context before admission.
- 🎛️ Mode availability delegates to `ContestKind::is_built()` through the parser's mode gate.
- 🧪 [`parser_tests.rs`](parser_tests.rs), [`controls_tests.rs`](controls_tests.rs) and [`validate_context_tests.rs`](validate_context_tests.rs) pin grammar and context behavior.

See the [protocol contract](../../CONTRACT.md) and [CLI guide](../../../../docs/cli.md) for callers and user-facing commands.
