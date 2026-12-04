# Quota resume leaves an informational preflight over the completed result

Observed on frozen `4b6730e4b`, 2026-12-04, using its copied executable and the
loopback `quota-reset` fixture. No live provider or spend. This is separate from
the source's green workspace gate (4,853 top-level passes, zero failures).

Both lifecycle journeys fail at 80×24 and 120×36; both paid-cap-refusal journeys
pass. The command-line runner separately reports 47 passing cases, with known
coverage-assertion findings still assigned to the CLI owner.

Before the failure, each lifecycle journey successfully quits with q, reopens
before reset, reviews a paid quote without approving or spending, and quits with
Enter. Accepted rows and chosen free models remain unchanged. After the real
fixture reset, the resumed explanation completes and one saved Markdown file
exists. Read-only SQLite inspection finds three completed criteria, one freeze,
three completed scores, one completed explanation and its replaced quota failure.
Spent, reserved and unknown accounting totals are zero; paid-approval events zero.

The actual final terminal frames retain a Preflight box saying **Core auto-confirmed**
over the completed Decide scores. Structural state reports outcome Complete,
action Read, but id cost.confirmation. The unchanged journey's `settled()` cannot
reach decision.ready within its existing 35-second limit.

- [80×24 final terminal](final-80x24.txt)
- [120×36 final terminal](final-120x36.txt)

`App::cost_review()` returns the first snapshot preflight without distinguishing
this informational/finished case. The precise producer/lifecycle cause still
needs tracing. Relabelling telemetry or loosening the journey would conceal the
visible panel and is not a repair. The coordinator was asked to route it with
the existing preflight/paid-confirmation owner. It remains open for the final
candidate; this report does not certify full quota resume navigation.

Original raw casts, state journals, manifest and results remain on dev3 under
`/data/cache/targets/rc09/integration-logs/batch20-r3-quota-journeys/`.

unverified
