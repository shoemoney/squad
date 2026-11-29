# R3-B mutation evidence

Twenty temporary source mutations and four regressions tested before their fixes ran real tests and failed at runtime (exit 101). Mutated source files were restored in a `finally` block before continuing. The final workspace gate runs restored sources. Compiler failures were not counted.

| Mutation | Failing regression test | Exit |
|---|---|---|
| Healthy in-flight accounting | `help_coverage_healthy_accounting_and_live_completion` | 101 |
| Completed-result label | `help_coverage_healthy_accounting_and_live_completion` | 101 |
| Live context refresh | `help_coverage_healthy_accounting_and_live_completion` | 101 |
| Collapsed topic index | `help_coverage_answer_first_compact_reader_and_index` | 101 |
| Human answer order | `help_coverage_human_identifiers_follow_answer` | 101 |
| Enter index/reader routing | `help_coverage_answer_first_compact_reader_and_index` | 101 |
| Keyboard registration | `help_coverage_keyboard_audit_is_searchable_and_true` | 101 |
| Lifecycle label | `help_coverage_every_lifecycle_has_a_real_next_action` | 101 |
| OPEN-item classification | `help_coverage_open_items_and_stale_human_refresh` | 101 |
| Stale-human fence | `help_coverage_open_items_and_stale_human_refresh` | 101 |
| Exact search ranking | `help_coverage_search_ranks_exact_keys_and_commands` | 101 |
| Empty-search instruction | `help_coverage_search_ranks_exact_keys_and_commands` | 101 |
| Validation error priority | `help_coverage_current_validation_error_outranks_informational_notice` | 101 |
| Concrete human example | `help_coverage_human_examples_parse_and_metadata_is_last` | 101 |
| Error fix order | `help_coverage_error_fix_precedes_diagnostic_and_requires_retry_target` | 101 |
| Visible example after search | `help_coverage_reader_enter_uses_visible_example_after_leaving_search` | 101 |
| Queued provider work | `help_coverage_queued_provider_work_is_healthy_but_final_unknown_cost_is_not` | 101 |
| Completed call missing cost | `help_coverage_queued_provider_work_is_healthy_but_final_unknown_cost_is_not` | 101 |
| Command-query filter ownership (test before fix) | `help_coverage_command_query_edits_immediately_with_backspace` | 101 |
| Empty index Enter eligibility | `help_coverage_search_ranks_exact_keys_and_commands` | 101 |
| Retained index Backspace editing | `help_coverage_search_ranks_exact_keys_and_commands` | 101 |
| Global-key Enter ownership (test before fix) | `help_coverage_help_controls_globals_never_insert_a_hidden_example` | 101 |
| Filter-only footer controls (test before fix) | `help_coverage_help_controls_filter_footer_only_offers_working_keys` | 101 |
| Literal step text in a question (test before fix) | `help_coverage_human_examples_parse_and_metadata_is_last` | 101 |
