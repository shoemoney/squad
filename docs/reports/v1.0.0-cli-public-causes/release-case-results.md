# Release CLI: final case results

Checked implementation head: `fc56f1b12`. Final evidence commit changes reports only. Release build passed; artifact identity and complete run are valid. Feature rows: **390 PASS / 3 FAIL / 2 Windows-only N/A**. Every case ran; none was skipped for this verification.

| Case | Result | PASS rows | FAIL rows |
| --- | --- | ---: | ---: |
| `discovery` | PASS | 167 | 0 |
| `completions` | PASS | 8 | 0 |
| `manual` | PASS | 1 | 0 |
| `version_identity` | PASS | 3 | 0 |
| `sessions` | PASS | 2 | 0 |
| `session_rename` | PASS | 4 | 0 |
| `session_delete` | PASS | 7 | 0 |
| `invalid_arguments` | PASS | 1 | 0 |
| `doctor` | PASS | 18 | 0 |
| `doctor_faults` | PASS | 4 | 0 |
| `configuration` | PASS | 7 | 0 |
| `models_catalog` | PASS | 2 | 0 |
| `themes` | PASS | 6 | 0 |
| `send_resume_export` | PASS | 20 | 0 |
| `mode_debate` | PASS | 3 | 0 |
| `mode_tournament` | PASS | 4 | 0 |
| `mode_grill` | PASS | 3 | 0 |
| `mode_census` | PASS | 3 | 0 |
| `mode_crosscheck` | PASS | 3 | 0 |
| `mode_survey` | PASS | 3 | 0 |
| `mode_probe` | PASS | 3 | 0 |
| `mode_forge` | PASS | 3 | 0 |
| `mode_forecast` | PASS | 3 | 0 |
| `mode_decide` | PASS | 3 | 0 |
| `mode_negotiate` | PASS | 3 | 0 |
| `mode_blow_it_up` | PASS | 3 | 0 |
| `mode_negative_nancy` | PASS | 3 | 0 |
| `mode_readback` | PASS | 3 | 0 |
| `mode_debug` | PASS | 4 | 0 |
| `mode_bass_ackwards_prd` | PASS | 3 | 0 |
| `mode_trace` | PASS | 3 | 0 |
| `mode_rank` | PASS | 3 | 0 |
| `mode_tune` | PASS | 3 | 0 |
| `runtime_environment` | PASS | 1 | 0 |
| `paths` | PASS | 3 | 0 |
| `nancy_options` | PASS | 2 | 0 |
| `catalog_free` | PASS | 1 | 0 |
| `catalog_proof` | PASS | 6 | 0 |
| `failover` | PASS | 1 | 0 |
| `verbs` | PASS | 5 | 0 |
| `settings` | PASS | 16 | 0 |
| `environment` | PASS | 2 | 0 |
| `colours` | PASS | 5 | 0 |
| `interrupt` | PASS | 1 | 0 |
| `budgets` | PASS | 4 | 0 |
| `provider_failure` | PASS | 1 | 0 |
| `plan` | PASS | 7 | 0 |
| `cost_admission` | FAIL | 0 | 3 |
| `notice_channels` | PASS | 1 | 0 |
| `quota_output` | PASS | 2 | 0 |
| `network_policy` | PASS | 10 | 0 |
| `environment_cache` | PASS | 1 | 0 |
| `environment_log` | PASS | 1 | 0 |
| `environment_effects` | PASS | 10 | 0 |
| `judge_fallback` | PASS | 1 | 0 |

## Rows still red

| Row | Case | Reason |
| --- | --- | --- |
| `cli.arg.squad.run.plan.max_usd` | `cost_admission` | Waiting for the billing owner’s native admission seam; unchanged by instruction. |
| `cli.arg.squad.send.max_usd` | `cost_admission` | Waiting for the billing owner’s native admission seam; unchanged by instruction. |
| `cli.arg.squad.send.yes_paid` | `cost_admission` | Waiting for the billing owner’s native admission seam; unchanged by instruction. |

The six held admission regressions are unchanged. All eleven actionable cases formerly failing on public-cause loss pass, including session rename/delete and doctor fault injection. Full raw source-bound report and artifact manifest accompany this table.

Additional checks: 260 affected Rust tests pass, including seven typed-cause tests (four explicit private classes), the doctor/export privateAttemptResults canary, and two genuine/invalid historical-schema controls. CLI-only all-target clippy with warnings denied passes. Workspace clippy retains five protocol findings outside the CLI lane; see the recorded workspace log. Formatting passes.

unverified
