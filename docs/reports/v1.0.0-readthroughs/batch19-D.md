# Batch 19 independent review — slice D

Reviewed frozen head `97b1a218` using `origin/main...origin/wip/batch-19-frozen`. Read only: no builds, Cargo, product execution, model-provider calls, source edits, or pushes. The scenarios below are established by source inspection, not claimed runtime reproductions.

Findings: **Part 1: 3 certain. Part 2: 5 certain.** No likely/possible findings included.

## Part 1 — CLI

### D1. Quota exhaustion bypasses the JSON error channel and quiet handling; exit 7 is undocumented

**Location:** `crates/squad-cli/src/send.rs:419–422`; contract: `crates/squad-cli/src/args.rs:11,15–23`.

**Wrong:** A recognized daily-free-quota error writes a human sentence directly to stderr and returns before emitting the error event on stdout. This runs regardless of `output.json` and `output.quiet`. The new return code 7 is absent from the parser's published exit-code list (which ends at 6 and 130).

**Concrete example:** `squad send '@member0 hello' --json` receives a provider 429 with `error.metadata.limit_source = openrouter_free_tier_daily` and a valid `quota_reset_ms`. It can emit an acknowledgement and earlier events, then only human text on stderr, with no JSON error record explaining its unsuccessful exit. `--quiet` also cannot suppress this human sentence. Automation following the documented exit categories has no definition for 7.

**Certainty:** certain.

**Smallest fix:** Emit a structured quota error/event on stdout in JSON mode; route the human message through the ordinary output policy. Preserve reset/resume information. Either document 7 as the quota-paused exit everywhere or use the existing documented category consistently. Test JSON, quiet, and text variants against the same quota fixture.

### D2. Theme filesystem failures are now reported as usage errors

**Location:** `crates/squad-cli/src/main.rs:254–258`; producer: `crates/squad-tui/src/theme/data.rs:373–384`.

**Wrong:** The new blanket mapping assigns `INVALID_COMMAND` to every `starter()` error. That function returns both validation errors and real filesystem failures. A valid command failing to create/write its theme therefore exits 2 and gets usage-oriented recovery guidance. Previously these strings fell through the generic error mapping; this patch changes their meaning along with the intended invalid-name cases.

**Concrete example:** Run `squad theme new release-theme --from dracula` with `XDG_CONFIG_HOME` pointing to an existing regular file, or with the config directory unwritable. `create_dir_all` fails; the CLI nevertheless reports `INVALID_COMMAND` / exit 2. The invocation is valid; the failure is storage, documented as exit 4.

**Certainty:** certain.

**Smallest fix:** Distinguish validation from I/O errors in `starter()` (a small typed error is sufficient). Map validation to usage and filesystem failures to `DATA_DIR_NOT_WRITABLE` / exit 4, including the destination and a writable-directory remedy.

### D3. JSON progress suppression still misses writer-version and upgrade notices

**Location:** `crates/squad-cli/src/main.rs:494–498,638–641,699–702`; compare the changed notice guard at `main.rs:646`.

**Wrong:** These human notice branches check quiet but not JSON. The function now suppresses several adjacent human messages for JSON, but these remaining branches still print prose on stderr for successful machine-readable commands. This is a remaining defect in the changed function, rather than a newly introduced branch.

**Concrete example:** Put a valid `writer-version.json` with a version newer than this binary in an otherwise usable data root, then run `squad --data-dir ROOT sessions --json`. The sessions envelope succeeds, accompanied by a human downgrade advisory on stderr. The equivalent JSON send path also prints the writer notice; the first legacy-default-roster send can print the Perplexity upgrade notice.

**Certainty:** certain.

**Smallest fix:** Apply the same `!cli.quiet && !cli.json` guard to these human notices, or expose them as structured JSON notices. Add a successful JSON case with a newer writer marker; fresh temporary roots cannot expose this branch.

## Part 2 — test inventory and runner

All five findings below are **undeclared coverage gaps**, beyond the 17 GAP rows listed in `docs/e2e/features-tui.md`. They do not imply that the product currently ignores the named inputs; they show that the claimed proof can pass if it does.

### D4. New CLI quota behavior and exit 7 are absent from the inventory

**Location:** `scripts/e2e/inventory.py:231–238` (explicit exit rows); `scripts/e2e/coverage.json:277–284` (exit mappings); product branch `crates/squad-cli/src/send.rs:419`.

**Wrong:** Explicit exit inventory covers 0–6 and 130, but not 7. Neither `suite.py` nor its coverage mapping contains a quota scenario. The four quota journey gaps declared by `tui_inventory.py:289` are explicitly TUI journeys and do not cover JSON send/error-channel behavior. This omission also lets D1 escape the claimed exit/output coverage.

**Concrete example:** The frozen inventory can report its CLI exit/output rows PASS without ever receiving the daily-free-quota 429 or observing exit 7. The new branch can change its output or exit code without changing any assigned CLI result.

**Certainty:** certain.

**Smallest fix:** Add a `cli.exit.7` row and a CLI quota-output/resume-contract row, initially GAP if necessary; map them only after an offline quota case checks the actual process code and both channels. This is additional to the three already-known missing quota key bindings.

### D5. Quote, verbose, and tournament-token rows have no assertion on their effects

**Location:** `scripts/e2e/coverage.json:111–113`; `scripts/e2e/suite.py:624–626,635,698–702,727–736`.

**Wrong / concrete examples:**

- `cli.arg.squad.send.quote`: the quoted invocation is checked only for successful versioned JSON. Its saved quote references and provider input are never inspected. Removing `meta.quote.push(record.event_id)` from `send.rs:120` still satisfies this case.
- `cli.arg.squad.send.verbose`: the only assertions are acknowledgement and `usage.total`, both present without verbose. Changing the runtime to behave as though verbose were always false still passes the mapped case.
- `cli.arg.squad.send.tournament_entry_tokens`: the mode case supplies 256 but never checks the stored setup's `entry_tokens`, preflight token ceiling, or provider request limit. Ignoring the override and using the 8192 default still passes the completion/export assertions. Invalid-value parser tests do not establish that an accepted value is honored.

**Certainty:** certain for all three.

**Smallest fix:** Assert the saved quote UUID for the quoted request; compare required verbose-only event records against a nonverbose invocation; assert `tournament.setup.entry_tokens == 256` and preferably the dispatched ceiling. Until then, declare those semantic proofs as gaps.

### D6. Ping and no-catalog-update coverage is masked by disabled defaults

**Location:** `scripts/e2e/suite.py:78–79,593–600,893–894`; mappings `scripts/e2e/coverage.json:87,96,131` and the two ping-alias mappings at its beginning.

**Wrong:** Every Room starts with `SQUAD_PING=off` and `SQUAD_CATALOG=off`. `--no-catalog-update` is exercised only on `models`, which does not need a catalog fetch. Ping variants merely require a successful send; they never observe whether startup checks happened. `catalog --refresh` in the mapped `models_catalog` case also runs with catalog updates disabled.

**Concrete example:** Remove handling of `--no-ping`, `--skip-ping`, `--ping`, `--force-ping`, or `--no-catalog-update` from `main.rs`. The mapped successful-output assertions still hold with the happy provider and disabled defaults. Conversely, extra ping requests are not detected. A refresh implementation that ignores `refresh` is not distinguished by this mapped case.

**Certainty:** certain.

**Smallest fix:** Start suppression cases with the corresponding feature enabled and assert fixture request counts/paths. For force-ping, seed a reusable successful cache and prove a fresh probe happens. Bind refresh coverage to a case that seeds a still-fresh cache and observes a replacement fetch. Retain separate syntax tests if desired.

### D7. Several environment rows borrow a reply that does not prove the configured input

**Location:** `scripts/e2e/suite.py:869–889`; corresponding `environment` mappings in `scripts/e2e/coverage.json:326–350`.

**Wrong:** The positive environment case checks banners/effects/tips in doctor text, then only counts one final direct-member message. It never observes the username, persona, per-member reasoning effort, judge choice/fallback order, word limits, cache TTL effects, or log level. The judge settings are assigned to a direct-member reply with no judging. Numeric-invalid checks prove validation for some values, but cannot prove accepted settings reach their consumer.

**Concrete example:** Stop applying `SQUAD_PERSONA_MEMBER0` to the provider prompt or `SQUAD_REASONING_EFFORT_MEMBER0` to the request; the test still has one `message.final`. Ignore `SQUAD_JUDGE_MODEL` or reverse the valid fallback order; this direct reply never calls the judge. Ignore an accepted word ceiling while keeping its validator; the constant fixture reply remains short and passes.

**Certainty:** certain.

**Smallest fix:** Observe provider request payloads for persona/reasoning/name/limits; exercise a judge and its ordered fallback; use cache and logging observations for those rows. Declare each remaining unobserved effect as GAP rather than assigning the whole environment case as proof.

### D8. Paid catalog selector and budget coverage can pass with no successful paid proof

**Location:** `scripts/e2e/suite.py:804–815`; mappings `scripts/e2e/coverage.json:5,8–9`.

**Wrong:** The paid `--cheap`, explicit model ID, and `--max-usd` invocations assert only headings, a budget label, progress prose, and process success. They do not assert selected model identities, calls made, successful paid probe results, or spend bounds. `prove_with_progress()` returns success even when all models are skipped for insufficient remaining budget, so those headings are not proof of exercised generations. The separate `catalog_free` case does assert all four proof results, but only for free selection.

**Concrete example:** Make accepted paid budgets effectively zero after parsing, leaving the printed budget header intact. Every paid model is skipped; the mapped checks still pass. Likewise, an explicit-ID selection that tests the wrong model is not rejected by these assertions. Existing NaN/missing-budget rejection tests do not catch these accepted-input defects.

**Certainty:** certain.

**Smallest fix:** Parse the paid proof patch and require exactly the intended IDs and expected four-check results; assert fixture calls and ledger costs stay within the supplied cap. Include a cap low enough to force a predictable boundary and verify the remaining models are skipped without calls.

## Scope and negative results

- Read every changed CLI function, including the entire `main::run`, `send::execute`, adapter progress/reopening logic, wizard `run_inner` and the added participant-recovery helpers, catalog proof, doctor report, session listing/navigation, plan execution, and async runtime builder.
- Sampled well over 60 inventory rows against their source and mapped assertions: all 19 mode rows and their shared completion/export journey, all 8 setting rows, all 5 shell values, global/send/session/plan/catalog/doctor argument groups, all documented exit groups, environment/path/colour/file/output groups, plus slash/key and MCP parser samples. Read all new runner modules, including acceptance, manifest, collector, artifact, observations, and seeded runner tests. No runtime coverage is claimed by this review.
- Compared Clap declarations (including MCP arguments and generated export scopes) with the frozen surface. Found no additional missing Clap command or argument row. The three omitted FreeQuota bindings are already known and are not counted again.
- The 17 documented TUI gaps are honestly marked GAP; they are not the false-positive cases above. No additional skip-as-PASS or expected-output-copied-from-actual defect was established. The database-version comparison checks consistency and is not, by itself, evidence of fabricated output.

Verification status: verified.
