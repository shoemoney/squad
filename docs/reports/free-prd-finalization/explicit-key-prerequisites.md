# Q08 explicit-key prerequisite check

Implements rank 7 from `review/v1.0.0-readthroughs` (`0f872e02e01f`), on the PRD branch based on `a3f9112f07ac`. No live/provider request or paid work was performed.

The old check recognized positional `task N` references and declared deliverable phrases, but missed stable keys/local IDs. It now resolves exact references in task preconditions and explicit before/after/requires/needs/depends-on/blocked-by clauses. Named missing keys identify the referring task and field; known task aliases resolve to the canonical key and reuse the existing direct-edge check. Existing milestone/phase references check presence only: they do not imply edges to all contained tasks. Unknown, ambiguous or unresolved explicit references are never guessed or auto-edited. Identifier boundaries preserve `K3_extra`, `x-K3` and `K3.json` as whole identifiers, not `K3`.

Example diagnostic:

> Dependency review required: K19.precondition names K3, but K19.dependsOn lacks K3. Add K3, inspect the retained plan, or stop; levels are provisional.

An absent key instead names the missing key and asks the person to add the referenced section or correct the reference, inspect the retained plan, or stop. These findings already flow through `quality_findings` → bounded `QualitySubmit` repair and the saved PRD dependency diagnostics; retry/spend bounds and rendering need no new mechanism. No semantic paraphrase inference or new graph engine was added.

## Evidence and verification

The exact paid Q08 K3/K24 and K11/K27 capture is unavailable here. Tests use **labelled synthetic key-reference variants of the retained captured task-tracker document**, not a claimed reproduction of that paid output. The original fixture is unchanged on disk.

Before implementation, both new tests fail specifically because the located missing-edge/unknown-key diagnostic is absent (`/tmp/prd-explicit-keys-red.log`). After implementation:

- `quality_regressions`: **9 passed**, including the two new captured-variant tests; seven existing quality checks retain their behavior.
- Final focused new tests: **2 passed**, covering stable keys, local aliases, bare/list prerequisites, reverse “before” direction, edge correction, unknown keys, non-key prose and token boundaries. They assert the first quality finding names the field/key and gives a correction/stop action.
- `bass_ackwards_prd_workflows captured_`: **7 passed**, including the existing captured quality repair/exhaustion and immutable finalizer guards.
- `cargo fmt --check -p squad-core` and `cargo clippy -p squad-core --all-targets -- -D warnings`: **passed**.

Logs: `/tmp/prd-explicit-keys-{red,green,final-tests,workflows,fmt,clippy}.log`. Every Cargo command used the shared build lock, `CARGO_BUILD_JOBS=16` and nice 10. Credential-prefix scan of these outputs: **0**. New external requests: **0**; the earlier live total remains 83/130 free requests and $0.

## Independent-review correction

The original implementation in `129626c87e19` was too broad: it treated optional key mentions as prerequisites and reversed negated “before” clauses. The follow-up recognizes only closed affirmative prerequisite/readiness declarations, abstaining on negation, alternatives, conditional or incidental prose. Bare natural-language local aliases require explicit key/task/section or quoted notation. “Complete before K3” retains its affirmative direction; “Do not start before K3” preserves the document's existing correct edge without inventing one. Passing captured-document variants cover both review counterexamples and optional, conditional, incidental and alias wording. The earlier nine-test result did not establish these properties.
