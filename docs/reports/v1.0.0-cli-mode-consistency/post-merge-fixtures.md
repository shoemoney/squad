# CLI fixture reconciliation after shared financial merge

Candidate 29a44c699: complete CLI suite before fixture corrections: 369 PASS, 24 FAIL, 2 platform N/A across 55 cases. These 24 rows were test-side assumptions incompatible with documented schema-28 billing retention and bounded-call admission. No inventory row was removed. The five corrected cases pass all 24 affected rows. All 12 affected real source mutations were killed; source was restored byte-for-byte and rebuilt. Evidence: `post-merge-mutations.json.gz` and `post-merge-fixtures-green.json.gz`. Complete-suite verification follows.

| Row | Side | Fix | Commit |
| --- | --- | --- | --- |
| `cli.arg.squad.sessions.delete.id` | test | Require conversation scrubbing and exact retained attempts, reservations, selected-price evidence and spend | fixture reconciliation group |
| `cli.arg.squad.sessions.delete.with_files` | test | Require conversation scrubbing and exact retained attempts, reservations, selected-price evidence and spend | fixture reconciliation group |
| `cli.arg.squad.sessions.delete.yes` | test | Require conversation scrubbing and exact retained attempts, reservations, selected-price evidence and spend | fixture reconciliation group |
| `cli.arg.squad.sessions.rename.id` | test | Construct actual format-26 schema; require migration to 28 with events, attempts and spend preserved | fixture reconciliation group |
| `cli.arg.squad.sessions.rename.name` | test | Construct actual format-26 schema; require migration to 28 with events, attempts and spend preserved | fixture reconciliation group |
| `cli.command.squad.sessions.delete` | test | Require conversation scrubbing and exact retained attempts, reservations, selected-price evidence and spend | fixture reconciliation group |
| `cli.command.squad.sessions.rename` | test | Construct actual format-26 schema; require migration to 28 with events, attempts and spend preserved | fixture reconciliation group |
| `cli.exit.7` | test | Supply plausible relative quota reset and assert its exact returned timestamp | fixture reconciliation group |
| `cli.quota.pause-resume` | test | Supply plausible relative quota reset and assert its exact returned timestamp | fixture reconciliation group |
| `cli.sessions.delete-confirmation` | test | Require conversation scrubbing and exact retained attempts, reservations, selected-price evidence and spend | fixture reconciliation group |
| `cli.sessions.delete-refusals` | test | Require conversation scrubbing and exact retained attempts, reservations, selected-price evidence and spend | fixture reconciliation group |
| `cli.sessions.delete-retention` | test | Require conversation scrubbing and exact retained attempts, reservations, selected-price evidence and spend | fixture reconciliation group |
| `cli.sessions.rename-validation` | test | Construct actual format-26 schema; require migration to 28 with events, attempts and spend preserved | fixture reconciliation group |
| `env.SQUAD_ALIAS_CACHE_TTL_SECONDS` | test | Price the synthetic alias before probing; retain TTL/reprobe consumer assertions | fixture reconciliation group |
| `env.SQUAD_FINAL_TURN_WORDS` | test | Use zero-price and zero-receipt fixture; retain every original option value and request assertion | fixture reconciliation group |
| `env.SQUAD_JUDGE_MODEL` | test | Use zero-price and zero-receipt fixture; retain every original option value and request assertion | fixture reconciliation group |
| `env.SQUAD_JUDGE_REASONING_EFFORT` | test | Use zero-price and zero-receipt fixture; retain every original option value and request assertion | fixture reconciliation group |
| `env.SQUAD_PERSONA_<NICK>` | test | Use zero-price and zero-receipt fixture; retain every original option value and request assertion | fixture reconciliation group |
| `env.SQUAD_PLAN_WORDS` | test | Use zero-price and zero-receipt fixture; retain every original option value and request assertion | fixture reconciliation group |
| `env.SQUAD_REASONING_EFFORT` | test | Use zero-price and zero-receipt fixture; retain every original option value and request assertion | fixture reconciliation group |
| `env.SQUAD_REASONING_EFFORT_<NICK>` | test | Use zero-price and zero-receipt fixture; retain every original option value and request assertion | fixture reconciliation group |
| `env.SQUAD_ROOM_WORDS` | test | Use zero-price and zero-receipt fixture; retain every original option value and request assertion | fixture reconciliation group |
| `env.SQUAD_TURN_WORDS` | test | Use zero-price and zero-receipt fixture; retain every original option value and request assertion | fixture reconciliation group |
| `env.SQUAD_USER_NAME` | test | Use zero-price and zero-receipt fixture; retain every original option value and request assertion | fixture reconciliation group |

Original complete-run evidence: `post-merge-cli-red.json.gz`. This is additional fixture maintenance; the original 100-row reconciliation remains 92 product and 8 corrected completion expectations.

unverified
