# 📚 Free model catalog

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

## 📚 Contest readiness and proof

The additive `proof_version: 1` extension keeps `schema_version: 1`: older clients
ignore proof fields, while new clients accept catalogs without them. A model can carry
`proven: {"ballot": true, "attack": true, "ruling": true, "revise": true,
"checked": "2026-12-02", "squad_version": "1.0.0"}`. Only four passes plus a valid date earn the proven label. `squad_version` is optional release provenance.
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

## 📚 Commands and privacy

- 🔹 `squad catalog`: show candidates and status, without credentials or a session.
- 🔹 `squad catalog --refresh`: ignore the caches for both sources.
- 🔹 `squad --no-catalog-update catalog`: inspect local copies only.
- 🔹 `squad doctor`: include local catalog status; this inspection never refreshes it.

Both sources have a cache TTL of 86,400 seconds under `<data-dir>/catalog/` using the
existing data-dir/config precedence. Each GET runs concurrently with a three-second
total deadline and a two-second connection timeout. A failed, timed-out, oversized,
malformed or unsupported fetch uses that source's last good copy, then the compiled
snapshot. Failed hint downloads are suppressed for six hours unless `--refresh` bypasses the failure cache. Cache write failures never prevent discovery. Status distinguishes downloads, unchanged sources, disabled updates and fallback
with its reason. The CLI also prints the count of proven candidates. New/gone counts compare offered IDs
with the previous saved selection from live OpenRouter data; first discovery has no
baseline and reports zero new/gone. Disabling or falling back to stale model data does
not overwrite that baseline.

Neither GET sends a key, user identifier or request body. The user agent is
`squad-catalog`, and redirects are not followed. The models request adds
`HTTP-Referer` with the package repository URL and `X-OpenRouter-Title: Squad`.
The repository-hints request sends no application attribution headers.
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

## 📚 Integration seam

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

| `Status` variant | Fields |
| --- | --- |
| `Updated` | `models_fetched`, `notes_fetched`, `count`, `new`, `gone` |
| `NotesFallback` | `count`, `built_in`, `reason` |
| `Unchanged` | `count` |
| `Fallback` | `count`, `built_in`, `reason`, `unreadable` |
| `Disabled` | `count` |

`load_with(options, fetcher, now_epoch_seconds)` and the `Fetcher` trait provide an
offline transport/clock seam. `parse_catalog(bytes)` and `merge(model_bytes, hints)`
are pure validation/merge helpers. No function takes credentials, roster or budget
capabilities. This is a discovery catalog; the existing alias resolver is separate.

## 📚 Maintenance workflow

`.github/workflows/model-catalog.yml` runs daily at 09:23 UTC and via manual dispatch.
It tests the comparison, fetches the public endpoint once, and runs
`scripts/update-model-catalog.py`. Automation is additive: every existing entry,
note, order, hide and proof field is preserved, including paid/non-tool models.
New free tool-capable models receive `Needs a note: newly discovered free
tool-capable model.` Reviewers must supply a useful opinion before merging.
Exact IDs missing upstream are listed in a separate **Proposed removals: review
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
in [`scripts/fixtures/catalog/live-2026-11-30.json`](../scripts/fixtures/catalog/live-2026-11-30.json), from the public 2026-11-30 response. It has 472 models, 13 with zero prompt/completion
prices, 11 supporting tools, and 9 offered after hides. The live dry run adds
`nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free` and
`google/gemma-4-26b-a4b-it:free`, each flagged Needs a note; the two hidden Lyria IDs remain curated even though
they are no longer eligible. These counts describe the saved fixture, not today’s endpoint.
The raw catalog returned HTTP 404 before this branch landed, exercising the expected
need for fallback. The initial brief's 473 model count had already drifted to 472.

The exact dry-run patch is saved in [the report](reports/model-catalog-dry-run.diff).

## 📚 Offline acceptance endpoints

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

## 🔄 Catalog update flow

```mermaid
flowchart TD
    A[Startup or catalog command] --> B{Updates enabled?}
    B -->|Yes| C[Fetch public models and repository hints concurrently]
    B -->|No| D[Read validated local cache or built-in snapshot]
    C --> E{Each source valid?}
    E -->|Yes| F[Save source cache]
    E -->|No| D
    F --> G[Merge exact IDs, eligibility, hints and proof]
    D --> G
    G --> H[Show discovery candidates; preserve configured roster]
```

| Cache file under `<data-dir>/catalog/` | Purpose |
| --- | --- |
| `models.json` | Last good model-source cache envelope |
| `hints.json` | Last good repository-hint cache envelope |
| `hints-failed.json` | Hint fetch failure timestamp |
| `previous.json` | Previous successful offered-ID baseline |

## 📐 Repository hint and cache formats

| Field | Type and default | Meaning |
| --- | --- | --- |
| `schema_version` | Integer, required; supported value `1` | Repository catalog format |
| `proof_version` | Integer, defaults to `1` | Unsupported versions hide proof only |
| `models` | Object keyed by exact model ID | Per-model hints |
| `note` | String, defaults empty | Sanitized display note |
| `order` | Optional unsigned integer | Lower ranks sort first |
| `hidden` | Boolean, defaults false | Exclude from discovery |
| `recommended_judge` | Boolean, defaults false | Display a judge suggestion |
| `proven` | Optional object | `ballot`, `attack`, `ruling`, `revise`, `checked`, optional `squad_version` |

Source cache envelopes contain `fetched_at` (epoch seconds) and `body` (the source
JSON serialized as a string). `hints-failed.json` contains an epoch-seconds timestamp.
`previous.json` holds the previous offered model-ID array. These are cache formats,
not user configuration. The JSON Schema at the top describes the curated source.
