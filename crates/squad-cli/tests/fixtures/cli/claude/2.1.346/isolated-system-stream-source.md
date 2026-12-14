Native system replay fixture: all events of r3/isolated.jsonl, in order, with the native ui_invalidate event from benign.jsonl prepended at its observed pre-init position. This is a composed replay, not a claim that one captured invocation emitted both. No native field names or non-identifying values were changed; IDs, timestamps and private paths are sanitized. Every event remains present.

`/data/cache/cli-seats/evidence-p4/r3/isolated.jsonl` SHA-256 `b07ad6c73e7deabaf309d94e75520f705efa291e225d5f5e1be7cd0e747c841c`.

`/data/cache/cli-seats/evidence-p4/benign.jsonl` SHA-256 `82ce245330fc56ae93c6f8c700be23fcd2a50031ab5f9bea2d202a359568bce3`.

System subtype and field inventory for all 16 native streams is retained in r8/system-subtype-survey.json. init/status/thinking_tokens/ui_invalidate are inert in isolated or benign runs. hook_started/hook_response occur only in hook-positive controls and remain refused.
