# Phase 4 model catalog handoff

Branch: `feat/model-catalog`, based on `integration/v0.6.0`. The final head and
uninterrupted workspace gate result are reported with delivery, after committing
these files. This branch introduces no new interactive screens and does not edit
the startup screen, picker, roster definitions or per-model note field owned by
the other worker.

| Plan item | Result | Evidence |
| --- | --- | --- |
| 4.1 | Met at the discovery seam; picker wiring belongs to integration | `free_is_exact_for_both_prices_and_not_a_slug_convention`; `merge_keeps_new_models_and_endpoint_order_after_ranked_hints`; no key accepted by the module |
| 4.2 | Met | Root `catalog.json`, `catalog.schema.json`; `test_builtin_metadata_matches_root`; seed contains all requested opinions/hides |
| 4.3 | Met | `hostile_hints_cannot_promote_paid_models_rebind_ids_or_change_accounting`; `size_entry_note_and_schema_limits_are_enforced`; unknown fields discarded, future schema falls back |
| 4.4 | Met | `merge_keeps_new_models_and_endpoint_order_after_ranked_hints`; hostile fixture hides and stale entries excluded, new models have no note |
| 4.5 | Met | `cache_refresh_expiry_and_delta_are_offline_and_deterministic`; `bad_json_http_failure_new_schema_and_oversize_preserve_last_good`; `timeout_is_bounded_and_uses_builtin_without_error`; `corrupt_cache_unwritable_path_and_independent_source_fallback_do_not_fail` |
| 4.6 | Changed to the requested integration boundary | `UPDATING` and `Status` expose the exact startup text/count/delta/fallback seam; CLI prints it. The actual startup screen is deliberately left for its owner. Delta and fallback tests cover status values; screen-size/theme checks belong to integration |
| 4.7 | Met | `disable_beats_refresh_with_zero_fetches_even_without_cache`; CLI `catalog_needs_no_key_or_session_and_all_three_switches_disable_updates`; `doctor_online_off_switch_makes_no_catalog_requests`; `config_switch_process_override_and_doctor_disclosure`; `help_explains_refresh_and_privacy_without_prompting`; `explicit_missing_config_uses_the_existing_configuration_exit_code`; loopback transport verifies generic headers and no user data |
| 4.8 | Met locally; hosted schedule activates after landing | Five Python offline tests, including `test_pr_writer_duplicate_no_change_and_change_paths`, run real local git with fake HTTP/GitHub/push transports. ShellCheck passes. Live dry-run diff saved beside this report |

## Integration API

Call `squad_agents::catalog::load(&LoadOptions)` with the **root** data directory,
`enabled = effective.catalog_enabled() && !cli.no_catalog_update`, and optional
`refresh = true`. Print `squad_agents::catalog::UPDATING` while waiting and use
`loaded.status.to_string()` for the result. `loaded.candidates` is already ordered
and excludes hidden, vanished, paid and non-tool models. Fields are `model_id`,
`free`, `note`, `order`, `hidden`, `recommended_judge`. They are suggestions for
selection, never an instruction to replace a roster or budget.

`Status`: `Updated { count, new, gone }`, `Unchanged { count }`,
`Fallback { count, built_in, reason }`, `Disabled { count }`.
For offline callers/tests, `load_with(&options, &fetcher, epoch_seconds)` injects
transport and clock. `parse_catalog` / `merge` are pure helpers. No credentials,
accounting, core runtime or store handles cross this API.

## Dry run and corrections to the brief

The only live endpoint GET returned **472** models rather than the brief's 473;
13 had zero prompt/completion prices, 11 also supported tools, and 9 remain after
hides. Raw `main/catalog.json` returned **404** because it is not published yet.
The workflow dry run adds only:

```diff
+    "nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free": {
+      "note": ""
+    },
+    "google/gemma-4-26b-a4b-it:free": {
+      "note": ""
+    }
```

No vanished entries. The full patch is [model-catalog-dry-run.diff](model-catalog-dry-run.diff).
The checked-in fixture is the endpoint response projected onto ID, pricing and
supported parameters, with no provider calls made by tests. The existing workflow
uses floating `actions/checkout@v4`; the new workflow pins its action to a full SHA
as requested. This host is dev3, so the gate runs here with 12 jobs, after waiting
for other compilation work to clear.

## Existing files changed

- `CHANGELOG.md`
- `Cargo.lock`
- `README.md`
- `crates/squad-agents/Cargo.toml`
- `crates/squad-agents/src/lib.rs`
- `crates/squad-cli/src/args.rs`
- `crates/squad-cli/src/doctor.rs`
- `crates/squad-cli/src/lib.rs`
- `crates/squad-cli/src/main.rs`
- `crates/squad-protocol/src/config.rs`

## New files

- `.github/workflows/model-catalog.yml`
- `catalog.json`, `catalog.schema.json`
- `crates/squad-agents/src/catalog/mod.rs`
- `crates/squad-agents/src/catalog/builtin-catalog.json`
- `crates/squad-agents/src/catalog/builtin-models.json`
- `crates/squad-agents/tests/catalog.rs`
- `crates/squad-agents/tests/fixtures/catalog/models.json`
- `crates/squad-agents/tests/fixtures/catalog/hostile.json`
- `crates/squad-cli/src/catalog.rs`, `crates/squad-cli/tests/catalog.rs`
- `scripts/propose-model-catalog.sh`
- `scripts/update-model-catalog.py`, `scripts/test-model-catalog.py`
- `scripts/fixtures/catalog/seed.json`
- `scripts/fixtures/catalog/live-2026-11-30.json`
- `docs/model-catalog.md`
- `docs/reports/model-catalog-dry-run.diff`
- `docs/reports/model-catalog-handoff.md`

Durable wiki knowledge was also recorded in `/data/wiki` and pushed independently
(`docs: record Squad model catalog integration contract`), after a clean wiki lint.
