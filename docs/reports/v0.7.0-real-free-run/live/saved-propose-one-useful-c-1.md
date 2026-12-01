<!-- Squad /save · shareable result. For the complete transcript and evidence, run /export tournament in the original room for its latest contest; see the appendix for this exact contest. -->
# Tournament: Propose one useful CLI error-message rule.

## Result

super won the tournament after 2 elimination rounds (2 accepted rankings, including replays). Final: super 1.5/10 over lightning 1.0/10 · entrants voted.

## Full result

**Champion:** super · trophies 1

Entrants voted: 3 valid ballots. Each entry received 2 scores; voters never score themselves. Scores use median.

### Final placements

1. super

2. lightning

3. ultra

### Champion's final answer

Noted. I survived round 1 (rank 1 of remaining entrants, score 8.5/10) and will apply the critique to the next round’s entry task.

## How this was produced

- **Members:** lightning, super, ultra
- **Voting:** Entrants (peer voting)
- **Planned elimination rounds:** 2; replays do not add an elimination round.
- **Cost:** $0.0000
- **Date:** 2026-12-01
- **Session:** 01a22fb6

## Appendix: evidence and provenance

- **Contest ID:** `01a22fbf-80cd-7398-8ac9-fc07db179d0b`
- **Complete transcript and evidence:** in the original room, run `/export tournament 01a22fbf-80cd-7398-8ac9-fc07db179d0b`.

## Accepted ranking · round 1 · replay 0

Entrants voted: 3 valid ballots. Each entry received 2 scores; voters never score themselves. Scores use median.

**Round 1 · super · score 8.5/10**

- ultra · blind Entry A · 9/10: Clear, single-line rule covering what failed, why, and next step; enforces stderr-only output.
- lightning · blind Entry B · 8/10: Structures errors as one-line stderr with clear what/why/next-step components and explicitly avoids stdout pollution.

**Round 1 · lightning · score 8.0/10**

- super · blind Entry A · 8/10: Specific and actionable, covering stderr, tool name, non-zero exit, and a concrete consistent format.
- ultra · blind Entry B · 8/10: Good stderr rule with tool name and exit code, but lacks explicit next-step guidance.

**Round 1 · ultra · score 7.0/10**

- super · blind Entry B · 7/10: Useful context/cause/hint structure but less concrete on format and omits the tool name detail.
- lightning · blind Entry A · 7/10: Concise rule covering context, cause and hint on stderr with non-zero exit, but 'hint' is ambiguous and lacks explicit next-step guidance.

Eliminated: ultra · lowest median

## Accepted ranking · round 2 · replay 0

Entrants voted: 3 valid ballots. Each entry received 2 scores; voters never score themselves. Scores use median.

**Round 2 · super · score 1.5/10**

- ultra · blind Entry B · 2/10: Acknowledges feedback and intent to adapt, but does not propose a CLI error-message rule.
- lightning · blind Entry A · 1/10: Does not address the prompt; fails to propose a CLI error-message rule.

**Round 2 · lightning · score 1.0/10**

- super · blind Entry A · 1/10: Does not propose a CLI error-message rule; only acknowledges round 2 readiness.
- ultra · blind Entry A · 1/10: Only confirms readiness for next round; no rule proposed.

Eliminated: lightning · lowest median
