# Remaining paid-screen wording and cross-crate blockers

The fix-check-tui audit pins012a3fe3. Prior rounds already corrected paid F1,
warning keys, precision and session scope on native/guided quotes. The new
instruction tightens guided highlighting: outside the confirmation limit,
Cancel alone is arrow-highlightable; other choices use explicit keys.

Two new guided_safe_highlight tests fail first at80x24/120x36. After the patch,
those2 plus guided_footer2, guided_confirmation_limit9 and guided_visibility5
pass18 tests. Inside-limit Free/Cheaper Enter now also has actual dispatch
coverage. Two snapshots change only the footer to1/2/3 Choose explicitly,
Enter Back, Esc/q Cancel and F1 Help. No price, plan identity or price class
changes through hidden/above-limit Enter.

Logs: /tmp/paid-r6-tui-red.log and /tmp/paid-r6-guided-green.log.
Remaining recovery precision, judge vocabulary and room/widget scope patches
are prepared but unapplied, pending the newly prioritised cross-crate blockers.

unverified
