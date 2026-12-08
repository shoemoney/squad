# Guided chain engine recovery — v0.8.0 chain C

Branch: `fix/v0.8.0-chain-c`, based on `origin/integration/v0.8.0-rc1` at starting commit `b61e2dde`.
All generation verification uses loopback providers. Run 09's private prompt and generated plans were read only from retained evidence and were not copied into this repository.

## 1. Exhausted formats and cut-off Patch answers

The single-member failover hook was already called after repair exhaustion, but its error filter admitted only provider failures. It now also accepts structured-output and verdict validation failures. Existing ranked selection, failed-model exclusion, fresh work identities, immutable attempt limits, notices, events, replacement-budget ceilings and dispatch admission remain in force. The existing scoped reader already supplies the replacement model identity and catalog capabilities. PRD also needs its private validation material copied under the new work ID; without that record, an executed replacement cannot commit its result. This covers Patch, single-member ruling/revision/finalization work and judges.

Guided Patch retry names its replacement in both menu forms. The authoritative resolver also moves away from the last failed Patch member. The result collector excludes explicitly replaced work from the final status, retains the historical failure events, and follows the member that actually completed the patch.

Patch checks `finish_reason=length` before accepting its output. One repair asks for a complete answer under 3,000 tokens within the original output allowance. Exhaustion explains “the answer was cut off” rather than a format error. No token-limit increase or unquoted spend was introduced.

Historical evidence limit: Run 09's four Patch attempts account for 6,144, 6,144, 3,906 and 6,144 output tokens respectively. Their retained usage records do not contain finish reasons; the token counts alone do not prove historical truncation. The new offline length fixture supplies an explicit `length` finish reason.

## 2. Nancy's quote

The original estimate combined 31 first-pass calls (two halves × three rounds × five members, plus one revision), conservative byte-based prompt bounds, accumulated reason evidence and the largest possible revised plan. The hard reservation then assigned the dearest attack member's per-attempt share to every attack call and reserved both attempts. It was not a quote derived from the preceding attack's $0.61 actual charge; Nancy performs different work.

Attack shares are now keyed by member. Attack prompts retain prior reason IDs, titles and severities for duplicate matching, but omit prior evidence passages; the revision still receives those passages. The planner bounds the original and revised plan alternatives with their maximum rather than adding both, and retains the visible-output and supported reasoning caps actually sent. Budget recovery recomputes cheaper subsets with the same quote planner, allowing Nancy's supported one-member minimum.

On invented 4,382-word material and Run 09's five paid model prices, with $1.178257 spent under a $6 day:

| Version | Likely | At most | Remaining |
| --- | ---: | ---: | ---: |
| Five members, three rounds per half | $4.323609 | $9.460498 | $4.821743 |
| Computed smaller roster | $2.106735 | $4.648880 | $4.821743 |

The fitting option is preselected, includes its roster and maximum, and retains Back. These are synthetic-material regression quotes, not a claim that Run 09 was replayed against real providers.

## 3. Generic menu prices

Paid catalog-only ceilings now display “priced when you start”; known zero-price rooms display “free.” Saved-material confirmations continue to use the transactional admission quote, showing likely, at-most and remaining amounts. An over-budget quote explicitly says it exceeds the remaining daily limit and points to the smaller-version admission choices.

## 4. PRD consensus and filenames

When too few done groups have squad support, the deterministic freeze uses the judge's merged groups while preserving their actual support and provenance. Saved requirements explicitly label unsupported criteria “not agreed by the squad.” No consensus is fabricated.

The report and native file writer both use `<slug>-<contest>-prd.md`. Guided PRD retries use the PRD suffix, even when invoked through Rematch. Generated partial destinations include `partial` and cannot consume the finished PRD's destination.

## 5. Plain failure explanations

PRD terminal reasons explain missing criteria, missing build plans and judge failure in ordinary language. PRD format failures and provider failures use readable summaries. The original reason codes and private validation diagnostics remain in durable evidence and details. A regression renders a historical `no_shared_done` state and asserts that the main explanation contains neither its code nor “no shared done.”

## Verification

Offline chain fixtures require a champion to fail Patch twice, switch Patch members exactly once, exhaust and replace the Nancy revision author and PRD finalizer, recover unshared done groups on the first PRD contest, and read the saved `-prd.md` file. The length variant additionally checks the cut-off explanation. Existing degraded-chain, ruling-recovery and reservation tests remain enforced. Menu tests check the replacement identity in both forms and defer paid catalog prices instead of rendering dollar ceilings.

The requested full gate ran exactly once with eight jobs and the dedicated target directory:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Formatting and workspace Clippy passed. The full test sweep finished with **2,900 passed, 4 failed, 16 ignored**, across 393 test-result summaries. It preceded the final corrections described below; it is not a clean final-head release gate.

| Full-sweep failure | Disposition |
| --- | --- |
| `onramp::review_cancelled_paid_scan_releases_inflight_holds` | Timed out waiting five seconds for its first loopback scan request. The unchanged test passed in isolation in 0.15 seconds; the parallel-run cause remains unconfirmed. |
| `bass_ackwards_prd_view::view_has_house_dividers_collapsed_trees_last_look_and_saved_path` | Unchanged from starting base `b61e2dde`: expects a private path where the widget shows a filename. Newer integration commit `f01c8e2b` already strengthens this fixture to require the filename and preserve raw artifact paths. This branch leaves those rendering files untouched. |
| `negative_nancy_view::result_screen_80x24_and_140x42` | The new reason formatter lowercased an existing prose summary. Fixed the formatter to preserve prose; the original snapshots pass unchanged. |
| `plan_chains::resume_settled_patch_reopens_same_menu_default_and_reminds_user` | The added replaced-work fixture exercised the collector correction being finalized during the sweep. Final-source live/resume checks pass with the replaced failure retained in evidence. |

Final code commit **`3d8c5d63`** passes formatting, workspace Clippy with warnings denied, and **70 focused tests, zero failures/ignores**: six CLI chain cases, nine reservation cases, 39 result-menu cases, three Nancy view cases and 13 chain/resume cases. Both new chain cases now demand three executed replacements: Patch, Nancy revision and PRD finalization. The unchanged isolated onramp test adds one passing check. No snapshot or assertion was weakened to hide a failure, and the full sweep was not repeated.

Local evidence:

- [Full gate log](/tmp/chain-c-full-gate.log)
- [Final-source Clippy and 70 focused checks](/tmp/chain-c-final-focused.log)
- [Isolated onramp check](/tmp/chain-c-onramp-isolated.log)

Cleanup: the dedicated `/data/cache/targets/chain-c` directory was deleted after all builds and checks finished (145.0 GiB removed; absence confirmed). No real provider calls were made.

The engine changes are verified by offline fixtures; the one full release gate remains unverified as reported above.

unverified
