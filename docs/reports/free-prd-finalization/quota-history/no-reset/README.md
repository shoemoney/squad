# Reset-independent PRD allowance eligibility

The collector now calls the public, canonical
`squad_protocol::free_quota::is_allowance_refusal`. Both a normal reset-bearing
refusal and a refusal with no reset control leave the current model eligible.
Genuine prior failures remain exhausted; ordinary 429s and invalid outputs still
count. There is no duplicate classifier and the earlier one-line hook is resolved.

## Base and integration order

Cherry-picking `2a118c84e5aa` did not apply cleanly: CHANGELOG, followups and the
shared quota parser conflicted. Per instruction, merge `585ce03ee7bd` carries
quota-core `1fdcab2d0d2a5fc28814ee9fc7ea42499441fd97`, including helper commit
`2a118c84e5aaef9a30099be9073882b29555b4e2`, and its spend-admission dependency
through `fda1e2d4456612c9ee947393179a35a30d7516a1`.

**Integrator order: spend-admission → quota-core → this PRD branch.** The cached
newer spend tip `1ebcd40a7` is not claimed included. Helper adoption is in
`348bb3868`, the reset/no-reset regression is in `df8037678`, and final test/base
compatibility checks are in `07126db4d0bd`.

The three merge conflicts retain both sides' requirements: Merge/Finalize
checkpoint selection plus the new classifier, upstream substitution capabilities
plus genuine PRD failure history, and both failover regression sets. Read-only
review found no concrete conflict-resolution defect. The shared quota module's
blob exactly matches quota-core: `f37b4df427da54e2a17cf7b99de959c6113da905`.

| Definition | File | Line |
| --- | --- | --- |
| Failed seat collector | `crates/squad-core/src/router/prd_seat_recovery.rs` | 103 |
| Retained Merge/Finalize lookup | `crates/squad-core/src/router/bass_ackwards_prd.rs` | 2412 |
| Canonical helper | `crates/squad-protocol/src/free_quota.rs` | 82 |

Both collectors use the same reset-independent helper on the typed saved error.

## Offline regression evidence

- `historical_prd_checkpoint_does_not_blacklist_quota_only_bindings` runs raw
  provider refusals with/without reset, empty/prior genuine history, real invalid
  output, ordinary 429 controls and accepted siblings. Restoring the old
  reset-based guard fails explicitly for `with_reset=false`: current model was
  wrongly inserted. The canonical helper passes both shapes. Logs retain red/green.
- `mixed_prd_quota_resumes_same_seat_while_real_failure_alone_replaces_and_bills_once`
  runs both provider shapes through claim/start/execute, pause and resume. The
  provider's no-reset response is retained and asserted to contain no reset.
  Core supplies its labelled one-hour fallback. The fixture advances only the two
  normalized receipt/reset timestamps equally past now, preserving their one-hour
  interval and every binding, input, output and billing field. Normal lease/claim
  then resumes the same saved quota work on the same physical model. Only the
  genuinely invalid seat substitutes a model; completed siblings do not rerun.
- Each mixed case has exactly seven loopback POSTs/seven attempts. Replaying the
  positive synthetic receipt twice changes neither known spend nor its pending
  quota hold. The known provider-reported control is 45 microdollars, counted once.
- The merged billing contract intentionally holds the quota call with no receipt
  as unknown. Its frozen shared attempt reservation is 22,080 microdollars in this
  deliberately mixed-price fake fixture. The test then invokes the existing
  five-minute lost-ID finalizer at a simulated +6 minutes: that held amount becomes
  a labelled estimate, reported cost stays NULL, and a second finalization is a
  no-op. Final synthetic ledger is 22,125 spent (45 reported + 22,080 estimated),
  zero reserved and zero unknown. No zero provider receipt is fabricated, and no
  production billing rule changed. These are fake accounting controls, not real
  account charges.

Additional passing checks: normal 28-call PRD smoke, six-phase retained-stage
recovery table, two retained-merge quota/model-failure tests, four missing-control
pause shapes, seven PRD binding-budget cases, free/paid chained substitution,
four-crate all-target clippy with warnings denied, and formatting.

The retained-input assertion includes the merged schema-wire safety bound while
still counting rendered prompt data once. Nested quota fixtures use the parent's
async-test shim so the mode-recovery harness continues compiling correctly.

All provider calls are loopback fakes. No key retrieval or new external request:
real usage stays 83/130 free requests and $0. No live rehearsal was rerun. The
credential-prefix scan covers this report tree and must remain zero.
