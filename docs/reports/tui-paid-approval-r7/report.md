# Cross-crate product regressions

Merged integrator candidateee6b33b81 as3a3faaae7, retaining adapted tests.
The newer ae7875af5 candidate and its matrix are next to merge. The remaining
R6 wording fixtures are saved in stash27e508deebd3ee6e16ac66e478144365cdb158f4.

## P1: stage price meaning

stage_bound_meaning_{80x24,120x36} both fail before the render change. One
heading now states Planned full-attempt bounds: upper limits, not charges.
Each of five rows explicitly names its first-pass bound; all-attempt values
remain under the same heading. Six-decimal values, total, scope, recommended
choice and exact-plan approval after real drawing remain checked.

The2 new tests plus guided_footer2, guided_chain_forecast5, owned_limit_scope5
and guided_safe_highlight2 pass16 tests with snapshot updating OFF. Four existing
captures change only the heading/row labels and one consumed blank row. Protected
CLI heading/first-pass-bound literals are retained. No price/guard math changed.

Logs: /tmp/paid-r7-red.log and /tmp/paid-r7-stage-green.log.

P2/P3 and full CLI/onramp/tool-server validation are pending.

unverified
