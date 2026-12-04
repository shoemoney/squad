# Free model catalog

OpenRouter's public `https://openrouter.ai/api/v1/models` endpoint decides which
models exist, support `tools`, and have every advertised price component
exactly zero, including prompt, completion and any per-request fee. No suffix or repo hint can override that decision. A vanished,
non-tool or paid model disappears from discovery. This catalog does not modify
an existing roster or any budget; configured models still use normal resolution
and accounting.

Squad fetches `https://raw.githubusercontent.com/shoemoney/squad/main/catalog.json`
for a short note, optional display order, recommended judge, hide flag and recorded
contest proof, keyed by exact OpenRouter ID. The JSON Schema is
[`catalog.schema.json`](../catalog.schema.json); the current schema version is 1.
Unknown fields are ignored at runtime. Unsupported versions fall back to the last
good hints or built-in hints. New eligible models need no repo entry: they appear
without a note. Hidden models are excluded. Ranked hints come first, followed by
OpenRouter's order. Equal ranks preserve endpoint order. Judge hints are suggestions,
not changes to a configured judge.

## Contest readiness and proof

The additive `proof_version: 1` extension keeps `schema_version: 1`: older clients
ignore proof fields, while new clients accept catalogs without them. A model can carry
`proven: {"ballot": true, "attack": true, "ruling": true, "revise": true,
"checked": "2026-12-02"}`. Only four passes plus a valid date earn the proven label.
An unsupported proof version hides proof without discarding ordinary catalog hints.

Startup checks a tiny two-entry ballot against the real tournament schema. Strict
JSON with the exact labels, integer scores and one-line critiques is ready; JSON
extraction or a successful single repair is shaky; unusable output is not ready.
Explicit Retry scan bypasses cached ping and readiness results; paid scans require
renewed approval. Results share `model-ping.db`, scoped by endpoint, credential digest, concrete model
and catalog/probe version, with a timestamp and seven-day expiry. Paid readiness
requests run only in an approved scan; ordinary startup reuses existing paid results.
Models and doctor inspect this cache without sending generations.

`squad catalog prove --free` checks the four contracts against the configured provider.
`squad catalog prove --cheap --max-usd 0.25` includes free models and paid models whose
input plus output prices total at most $2 per million tokens. Explicit IDs also work:
`squad catalog prove vendor/model --max-usd 0.05`. Paid requests require a finite,
nonnegative budget. The command reserves and records each call in the normal local
accounting store, respects the daily limit, stops on uncertain paid accounting,
prints a table and emits an RFC 7396 JSON merge patch; it does not modify the catalog.
Review the patch before applying it to both the root and packaged fallback catalog.

The picker preselects up to the default seven proven or ready models (explicit selection
can still reach twelve), warns that shaky models may fumble
contests but are fine for chat, and folds not-ready models behind expert mode. With
fewer than three ready models it offers ready-only, shaky, paid-key and exit paths;
when none are ready, the useful available recovery is preselected. Contest admission
names not-ready members and defaults to swapping them for ready members. If no
replacement is in the roster, it opens model selection. Chat stays available.

## Commands and privacy

- `squad catalog`: show candidates and status, without credentials or a session.
- `squad catalog --refresh`: ignore the caches for both sources.
- `squad --no-catalog-update catalog`: inspect local copies only.
- `squad doctor`: include local catalog status; this inspection never refreshes it.

Both sources are cached for 86,400 seconds under `<data-dir>/catalog/` using the
existing data-dir/config precedence. Each GET runs concurrently with a three-second
total deadline and a two-second connection timeout. A failed, timed-out, oversized,
malformed or unsupported fetch uses that source's last good copy, then the compiled
snapshot. Cache write failures never prevent discovery. Status reports updated counts,
unchanged, disabled, or fallback with its reason. New/gone counts compare offered IDs
with the previous saved selection from live OpenRouter data; first discovery has no
baseline and reports zero new/gone. Disabling or falling back to stale model data does
not overwrite that baseline.

No key, user identifier, request body, app headers or other user data is sent in
either GET; the user agent is `squad-catalog`, and redirects are not followed.
Set `SQUAD_CATALOG=off` in the selected config file (`--env-file` also works) or
process environment, or pass `--no-catalog-update`. Process settings override file
settings; the CLI off flag wins over both and over `--refresh`. `off`, `0`, and
`false` disable updates. Local caches/built-ins remain usable. The unrelated
credential check in `doctor --online` still runs; its models reachability check is
skipped when catalog updates are disabled.

Repo hints are limited to 256 KiB, 512 entries and 120 displayed note characters.
OpenRouter responses are limited to 8 MiB and 10,000 entries. Terminal escapes,
control strings and bidi overrides are stripped from notes, and invalid IDs are
excluded. Last-good data is validated again on every read. Compiled snapshots are
release-time fallbacks and can be stale: the normal startup ping should check the
selected models before use.

## Integration seam

Startup and setup load the catalog before constructing the picker. `LoadedCatalog`
contains filtered free candidates plus all complete proof IDs, including paid ones.
The picker uses authoritative scan pricing and cached readiness alongside this evidence.

```rust,ignore
let mut options = squad_agents::catalog::LoadOptions::new(root_data_dir);
options.enabled = effective_environment.catalog_enabled() && !cli.no_catalog_update;
options.refresh = force_refresh;
let loaded = squad_agents::catalog::load(&options).await;
// Picker candidates are already filtered and ordered.
for candidate in loaded.candidates {
    // model_id, free, note, order, hidden, recommended_judge
}
```

`Status` is `Updated { count, new, gone }`, `Unchanged { count }`,
`Fallback { count, built_in, reason }` or `Disabled { count }`.
`load_with(options, fetcher, now_epoch_seconds)` and the `Fetcher` trait provide an
offline transport/clock seam. `parse_catalog(bytes)` and `merge(model_bytes, hints)`
are pure validation/merge helpers. No function takes credentials, roster or budget
capabilities. This is a discovery catalog; the existing alias resolver is separate.

## Maintenance workflow

`.github/workflows/model-catalog.yml` runs daily at 09:23 UTC and via manual dispatch.
It tests the comparison, fetches the public endpoint once, and runs
`scripts/update-model-catalog.py`. Automation is additive: every existing entry,
note, order, hide and proof field is preserved, including paid/non-tool models.
New free tool-capable models receive `Needs a note: newly discovered free
tool-capable model.` Reviewers must supply a useful opinion before merging.
Exact IDs missing upstream are listed in a separate **Proposed removals — review
separately (NOT applied)** PR-body section. Reviewers decide whether to remove
them manually; eligibility changes alone never propose deletion of curated hints.
Runtime discovery still uses upstream pricing/tools and availability as described above.

If more than **three** curated IDs vanish, the comparison fails before writing or
pushing anything and lists every missing ID. Inspect the saved endpoint response;
only after checking each ID, a maintainer may rerun locally with `--max-missing N`
to generate a proposal. This never enables deletion. The 512-entry client limit
also fails closed. Both root and packaged fallback hints stay in sync.

An open catalog proposal suppresses duplicate work. With no additions or missing
IDs, no commit or PR is made. Missing-only proposals use an empty commit so their
PR body can be reviewed. The script pushes `automation/model-catalog`; if that
branch already exists without an open PR, it preserves it and uses
`automation/model-catalog-<run-id>-<attempt>` instead. It never force-pushes or
deletes a proposal branch. Fetch, validation and push failures still fail the job.
If PR creation fails, the job succeeds with a warning and a job summary containing
the preserved branch, compare link, proposed removals and next steps.

To permit automatic PR creation, enable **Settings → Actions → General → Workflow
permissions → Allow GitHub Actions to create and approve pull requests**. The
workflow already requests `contents: write` and `pull-requests: write`; those scopes
alone do not enable that repository setting. Otherwise use the summary's compare
link to open the PR manually, or leave the branch for later review. No repository
setting is changed by the automation.

The fallback models are an independently captured release snapshot, not generated
from the opinion catalog.

Run locally, with a **saved** endpoint response:

```sh
python3 scripts/test-model-catalog.py
python3 scripts/update-model-catalog.py --models response.json
# Optional: --write --body pr-body.md
```

The checked-in endpoint fixture retains only IDs, pricing and supported parameters
from the public 2026-11-30 response. It has 472 models, 13 with zero prompt/completion
prices, 11 supporting tools, and 9 offered after hides. The live dry run adds
`nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free` and
`google/gemma-4-26b-a4b-it:free`, each flagged Needs a note; the two hidden Lyria IDs remain curated even though
they are no longer eligible. These counts describe the saved fixture, not today’s endpoint.
The raw catalog returned HTTP 404 before this branch landed, exercising the expected
need for fallback. The initial brief's 473 model count had already drifted to 472.

The exact dry-run patch is saved in [the report](reports/model-catalog-dry-run.diff).

## Offline acceptance endpoints

For tests only, set both `SQUAD_TEST_CATALOG_MODELS_URL` and
`SQUAD_TEST_CATALOG_HINTS_URL` to explicit HTTP(S) loopback URLs. The CLI then
allows the ordinary bounded, credential-free catalog loader with a custom
provider. Both hosts must be localhost or loopback IP addresses and must not
contain credentials. Missing or invalid overrides keep custom-provider catalog
updates disabled. These variables are never saved by setup. Normal installations
continue using the public endpoints; `SQUAD_CATALOG=off` still wins.

The offline provider serves `/api/v1/models` and `/api/v1/catalog.json`.
`scripts/onramp-evidence.py` exposes separate loopback catalog routes to inject
fetch failures or an unsupported schema without disabling provider resolution.
It captures updated counts, unchanged inventory, built-in/cached fallback and
schema rejection reasons. The driver fails if any indexed case is unreached.

The overrides also apply to the credential-free `squad catalog --refresh` command.
A partial or invalid override pair disables catalog networking, rather than
silently falling through to public endpoints.

## 1.0 release metadata audit

The public metadata audit is reproducible with
`python3 scripts/audit-model-catalog.py --raw /tmp/squad-catalog-NEW/raw --fetch`.
Choose a new empty directory each time, inspect the evidence, then run
`python3 scripts/audit-model-catalog.py --raw /tmp/squad-catalog-NEW/raw --write`.
Regeneration refuses captures older than 24 hours or future timestamps. It always
uses current repository hints and snapshot, never saved historical shipped files.
`catalog-baseline.json` records numeric metadata and acknowledged availability
conditions for every hint and snapshot ID, including hint-only entries. Acknowledged
conditions pass; a metadata or availability change fails. Supported parameters
are compared as a sorted set-like list to avoid ordering-only alerts.
It refreshes existing snapshot IDs only, removes unavailable rows, and sets the
schema-supported `hidden` flag on unavailable hints while retaining historical proof.
It never adds or qualifies a replacement. The daily workflow independently runs
this audit with `--fetch` and without `--write`: any new price, capability, expiry,
missing-ID or empty-provider drift fails the job and uploads its evidence, even
when an additive catalog proposal already exists. Review the artifact and use
`--write` locally after inspecting the public responses. The additive proposal
writer still preserves human opinions and its mass-disappearance guard.

The release audit found five missing hint IDs and no provider endpoints for the
free router; none is a current built-in entrant or judge. The release snapshot
now has 20 served IDs (9 free, 11 paid). See
[the complete audit](reports/v1.0.0-catalog-check/report.md) for all 38 distinct
IDs across hints and snapshot, live limits, supported parameters and prices.

Refresh refuses every listed model with missing, malformed or nonfinite pricing
before writing any output. The error names each model and offers **Skip that
model (recommended)** or **Stop without writing**. In a noninteractive shell,
`--skip-unpriced MODEL_ID` explicitly retains its last valid snapshot/baseline
(or omits an entry with no valid prior price); the audit still fails until the
provider supplies valid pricing. A matching or manually edited baseline cannot
acknowledge an unpriced paid entry. Audits also reject unpriced shipped snapshot
rows independently of live metadata; fresh valid provider prices can repair them
through regeneration.

Retirement checks also precede setup scan targets, every health/proof request,
and durable attempt admission. Old work rechecks its frozen concrete model even
when the current alias resolves elsewhere: it is refused without a provider body,
attempt charge or silent replacement. Transport-local metadata permissions cannot
bypass core retirement gates. Both configured and resolved bindings require a
committed proof receipt from the selected session's ledger, matching the current
provider, account, model, prices, limits and parameters.

Plain `send` and plan commands, terminal startup and session navigation handle
retired saved-session selections, including direct and alias selections. Choices
are labelled replacement (recommended), explicit Keep proof and cancel. A free
seat never defaults to a paid replacement. Confirmed decisions are persisted one
at a time; leaving later preserves earlier confirmations. JSON, quiet and piped
commands stop nonzero, give the same refusal choices and name `squad setup`.

Keep displays a finite total proof maximum before consent. Four existing strict
contest probes must succeed under the person's daily limit and live provider
price ceilings. Inspection, replacement, removal and cancel do not prove models.
A failed or cancelled proof never authorizes Keep. Successful receipts start
pending and become active atomically with the saved roster; editing a receipt
string into `session-roster.json` cannot grant authority. The transactionally
saved SQLite roster is authoritative after a committed choice. A receipt is
scoped to that session, account and exact model, expires with the seven-day proof
lifetime and is invalidated by metadata changes. Shared member/judge selections
use one proof. See the [durable decision and API report](reports/v1.0.0-catalog-check/durable-retirement/report.md).


### Packaged selector policy

`crates/squad-protocol/src/catalog-policy.json` is the authored source for built-in
paid defaults, free discovery candidates, the separate free judge, picker notes,
retirement replacement suggestions and model-specific search billing selectors.
The protocol build generates the Rust selectors from it. Changing a selector does
not grant qualification: the catalog tests still require retained role evidence.
The unknown-alias provisional reservation is also recorded there; it is a ledger
hold, **not** an enforceable provider price ceiling or permission to start a call.

`audit-model-catalog.py --write` writes the existing agents numeric snapshot and a
byte-identical packaged protocol copy, `src/catalog-models.json`. The agents
fallback loader and protocol fallback price-class labels consume that protocol
copy. Both copies must be regenerated together; the offline audit tests reject
mismatches. Free labels derive from every advertised price, not from the suffix
or from which default list contains the model.

An arbitrary saved ID that disappeared after this release's retirement map now
returns labelled replacement/retry/cancel guidance, including `squad setup`.
Reopening recovery preserves the saved member and judge bindings until the person
chooses a change; displaying the error never edits their roster.
