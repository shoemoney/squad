# Codex 0.177.3 classification fixtures

`logged-out.txt` is the combined output of `codex login status` (exit 1) from
the shared prover with a **literally empty private CODEX_HOME**. No login was
copied and no real login directory was changed. The prover checks emptiness
before spawning and removes the private home after process-group cleanup.

`quota.synthetic.txt` is **synthetic stderr**, not a captured quota failure.
Its wording is present at byte offset 6,827,189 in the pinned Linux x86_64
standalone executable, SHA-256
`09896056e5ecc23fa753f5bc300cdde6bf0226f5d09aa2fe9f3e7271bfc72d5e`.
It tests the quota classifier; it does not establish a real quota event schema.

This version is unadmitted: `apply_patch` is not a recognized feature switch,
and disabling the removed `apply_patch_freeform` feature still exposed the
patch tool in the real proof. Read-only sandbox rejection prevented writes;
that is insufficient for the plan's tool-removal requirement.
