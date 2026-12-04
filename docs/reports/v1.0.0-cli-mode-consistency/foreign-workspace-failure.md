# Inherited workspace assertion outside the CLI lane

At `29a44c699`, `cargo test --workspace -- --test-threads=4` stopped after 224 passing tests and one failure: `cancelled_during_thinking_ack_never_polls_the_executor`, `crates/squad-agents/tests/agents_worker.rs:329`.

The no-executor-call assertion passed. `crates/squad-agents/src/agents/mod.rs:530–544`, inherited from the requested `7f43930d4` merge, deliberately settles abandoned pre-HTTP attempts with `Usage { input_tokens: 0, output_tokens: 0, cost_usd: Some(0.0) }`. The final test assertion still expects `usage.is_none()` and contradicts that positive zero-cost evidence.

Exact test-side change for the squad-agents owner: retain the empty executions, exactly-one-account, Cancelled outcome and missing provider_request_id checks, then replace only line 329 with:

```rust
let usage = accounts[0].usage.as_ref().expect("unstarted attempt has known zero usage");
assert_eq!(usage.input_tokens, 0);
assert_eq!(usage.output_tokens, 0);
assert_eq!(usage.cost_usd, Some(0.0));
```

No squad-agents source or test edit was made by the CLI owner. Evidence: `workspace-tests-red.log.gz`. This failure prevents claiming a green full workspace run; remaining packages are checked separately.

unverified
