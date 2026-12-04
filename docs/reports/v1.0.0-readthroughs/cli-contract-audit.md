# Independent CLI contract audit

Snapshot: `fix/v1.0.0-cli-contract-reconcile` **481ca05eda64ff42c5bd5c861fd147ee9747f8d1**. Frozen base: `97b1a2184f59c3f4ae465ca673e078fb6024e694`. Verifier branch: `5e82730f55ad7ab48d8a1a5c4c271a76d1ca6fff`. Fetched once; subsequent worker commits are outside this audit.

Read-only source/evidence audit on the ARM board. No build, cargo command, test execution, provider call, repository edit, or push. This requested Markdown report is the only authored file. “Verified” below means every touched row has an audited disposition, not that I reproduced runtime results.

## Result and scope

Of the original 100 failed rows: **92 PRODUCT CHANGED, RIGHTLY; 8 TEST CHANGED, WRONGLY; 0 TEST CHANGED, RIGHTLY; 0 PRODUCT CHANGED, BUT; 0 NOT YET TOUCHED/unresolved**. All 100 have been reached, including inherited fixes. The requested base-to-head range directly changes shared cases covering 38 original IDs (22 environment, 6 theme, 2 sessions, 8 completions); 62 original IDs already have product fixes in the frozen base. They are explicitly labelled inherited below, not claimed as this worker’s new fixes.

The report’s committed before artifact marks all 100 original IDs PASS on the frozen base; its after artifact also marks all 100 PASS. Full artifacts report 378 PASS / 7 FAIL / 2 NOT_APPLICABLE before and 385 PASS / 0 FAIL / 2 NOT_APPLICABLE after, with 47 process cases. These are worker-produced records, inspected as evidence. The after binary embeds `06b3324b5731a384b5c5d28a34bfdf20eff7c276`, not the fetched documentation-only head; its product/test source is unchanged by the later report commit. This is not independent release acceptance.

Supplemental touched rows outside the original 100: **7 TEST CHANGED, RIGHTLY** (filesystem aliases) and **1 PRODUCT CHANGED, RIGHTLY**, with a correct observer repair (receipt). Thus the 108 explicitly dispositioned rows total **93 product rightly, 7 test rightly, 8 test wrongly, 0 BUT, 0 outstanding**. The six restored FreeQuota inventory/palette entries concern TUI delegation, not CLI behavior; no TUI implementation changed.

Sources: [original 100 failures](https://github.com/shoemoney/squad/blob/5e82730f55ad7ab48d8a1a5c4c271a76d1ca6fff/docs/reports/v1.0.0-release-rehearsal-macos/cli-failures.json), [before artifact](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/reports/v1.0.0-cli-contract-reconcile/cli-before.json.gz), [after artifact](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/reports/v1.0.0-cli-contract-reconcile/cli-after.json.gz), [worker report](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/reports/v1.0.0-cli-contract-reconcile.md).

## W1: completion test changed wrongly

The old verifier binary did advertise only bash/zsh/fish, as its recorded error proves. That explains why its PowerShell invocation failed. It does **not** justify making the current release’s required set self-selected by the binary under test. The frozen base already documents all five in the generated command reference, and the reference remains unchanged at the audited head:

> `<SHELL>  Shell whose completion script will be printed [possible values: bash, elvish, fish, powershell, zsh]`

[pre-change documented five-shell contract](https://github.com/shoemoney/squad/blob/97b1a2184f59c3f4ae465ca673e078fb6024e694/docs/cli.md#L72); [current same contract](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/cli.md#L72). The generic inventory still calls this feature “Generate Bash, Zsh, Fish, PowerShell and Elvish completions”; the two value rows were explicitly weakened in inventory.py and FEATURES.md.

Before (`suite.py`, frozen base), for each of all five shells:

```python
for shell in ('bash', 'zsh', 'fish', 'powershell', 'elvish'):
    out = room.invoke('completions', shell, env={'OPENROUTER_API_KEY': None})
    assert 'squad' in out.stdout and len(out.stdout) > 100 and not out.stderr
    assert all(token in out.stdout for token in ('sessions','rename','delete','with-files')),shell
```

`Room.invoke` defaults to `code=0`. After (`suite.py`, audited head), the added alternative is:

```python
assert {'bash', 'zsh', 'fish'} <= supported, help_text
for shell in ('bash', 'zsh', 'fish', 'powershell', 'elvish'):
    if shell not in supported:
        out = room.invoke('completions', shell, code=2, env={'OPENROUTER_API_KEY': None})
        assert not out.stdout and shell in out.stderr
        assert 'possible values' in out.stderr and '--help' in out.stderr
        continue
```

[before source](https://github.com/shoemoney/squad/blob/97b1a2184f59c3f4ae465ca673e078fb6024e694/scripts/e2e/suite.py#L247); [after source](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L247). **Expected successful generation/exit 0 is now allowed to become exit 2 with no script** if help drops either shell. The new fake-three-shell test establishes that this weaker path passes; it does not establish that losing documented support is acceptable. No actual shell support was removed in this head: all five currently take the strict generation path. The finding is a regression in release verification, shared by eight rows, not eight distinct product bugs.

Recommendation: retain a fixed five-shell requirement for the current release. If historical candidate compatibility is necessary, give the specifically identified historical artifact its own explicit capability baseline and report that limitation, rather than deriving the current required contract from its own help. The packaged bash/zsh/fish completion assets described in docs/cli-offline-examples.md do not limit the documented subcommand’s five accepted values.

## Product decisions and counterfactual tests

### P1 / P2 — prompt validation and doctor

The existing config contract says an override directory must validate; doctor help promises a labelled result and fix for each problem. Invalid override previously exited 0 and the healthy check omitted Prompt pack. Validation now sets failure and the original checks require exit 1 / Prompt pack: PASS. Environment guidance additionally requires Embedded prompts (recommended) and Repair override. Those process assertions fail without the product changes.

[config contract](https://github.com/shoemoney/squad/blob/97b1a2184f59c3f4ae465ca673e078fb6024e694/docs/prd/05-foundations-room-api-and-cli.md#L297), [doctor help](https://github.com/shoemoney/squad/blob/97b1a2184f59c3f4ae465ca673e078fb6024e694/docs/cli.md#L29), [product validator](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/crates/squad-cli/src/doctor.rs#L150), [doctor test](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L501), [environment test](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L888), [recorded guidance red proof](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/reports/v1.0.0-cli-contract-reconcile/guidance-red.json.gz).

### P3 — machine progress

Catalog/proof/plan retained correct JSON stdout but leaked human progress to stderr. Existing process assertions require stderr empty via json_output=True, plus schema/version and content checks. The product gates progress on !json, with no removal of proof/output assertions. The old PRD said diagnostics go to stderr; that does not require routine progress, and its wording is now explicitly reconciled with the clean-machine contract. Human progress remains tested. Suppression does not change success/failure exits.

[machine flag help](https://github.com/shoemoney/squad/blob/97b1a2184f59c3f4ae465ca673e078fb6024e694/crates/squad-cli/src/args.rs#L15), [original machine assertion](https://github.com/shoemoney/squad/blob/97b1a2184f59c3f4ae465ca673e078fb6024e694/scripts/e2e/suite.py#L115), [catalog test](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L608), [proof test](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L823), [plan test](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L1002), [updated JSON contract](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/prd/05-foundations-room-api-and-cli.md#L796).

### P4 — Grill completion

The adapter omitted GrillState from its active/terminal status accounting and returned while the contest still said QUESTIONING. Tracking it through the shared status mapping is a product correction. The unchanged mode_grill case rejects unexpected QUESTIONING pauses and requires terminal completion and a private nonempty export; it fails without the adapter fix. No test short-circuits the work or patches its database to completion.

[adapter](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/crates/squad-cli/src/adapter.rs#L260), [process mode test](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L716).

### P5 — deletion followed by empty listing

The original failure is stderr “No sessions yet” after successful JSON listing, not a failed deletion. The inherited silent listing path fixes that. Existing json_output=True and final quiet assertions fail without it, while code-2 confirmation, code-4 missing session, code-5 busy lock, ledger retention and external export checks remain. No expected exit was loosened.

[quiet contract](https://github.com/shoemoney/squad/blob/97b1a2184f59c3f4ae465ca673e078fb6024e694/crates/squad-cli/src/args.rs#L21), [deletion test](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L394).

### P6 — damaged sessions

The original failure was quiet-mode stderr; the inherited fix is correct. This branch also moves damaged JSON recovery off stderr into an additive optional diagnostic field. That is an intentional documented output migration: CHANGELOG now names it, PRD/runner docs describe it, healthy rows omit the field, human listing still diagnoses on stderr, and listing retains exit 0. Both the e2e test and UX integration now require empty stderr and the same ID/path plus labelled recovery in JSON. Thus the stderr expectation replacement is supported by a product change and documentation, not merely acceptance of a bad actual value. The recorded json-red run fails the strengthened check on the base.

[product](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/crates/squad-cli/src/sessions.rs#L986), [process assertion](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L322), [integration assertion](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/crates/squad-cli/tests/ux_r4_cli.rs#L445), [changelog](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/CHANGELOG.md#L11), [JSON red proof](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/reports/v1.0.0-cli-contract-reconcile/json-red.json.gz).

### P7 — local settings

The product executed /set but emitted INVALID_ENVELOPE instead of its local command response in JSON. The existing settings case requires successful JSON, validates durable values, rejects out-of-range values with exit 2, then reopens with conflicting environment seeds to prove persistence. It would stop at the first /set without the fix. Expanding command.result.command from literal help to string is documented in the final PRD; it preserves the wrapper and existing help/who forms.

[product](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/crates/squad-cli/src/send.rs#L188), [settings assertions](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L868), [updated result schema](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/prd/05-foundations-room-api-and-cli.md#L806).

### P8 — runtime workers

The captured old zero-worker attempt panicked. Positive-integer validation and mapping InvalidInput to CONFIG_INVALID restore the documented configuration exit 3, while runtime construction failures still map INTERNAL_ERROR. The original test requires 2 workers to succeed and 0/-1/invalid to return exit 3 with a structured error and no stderr; it fails without validation.

[exit contract](https://github.com/shoemoney/squad/blob/97b1a2184f59c3f4ae465ca673e078fb6024e694/docs/cli.md#L7), [product validation](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/crates/squad-cli/src/async_runtime.rs#L7), [process test](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L764).

### P9 — theme errors

Duplicate/invalid theme invocation previously mapped a generic string failure to exit 1. INVALID_COMMAND now produces documented usage exit 2, with no overwrite. New guidance preserves that exit and file bytes, adds concrete labelled choices and a JSON-error assertion. The guidance red artifact and formatter red log show the stronger checks fail without the new product work. This repairs the usage contract; it does not replace the test’s expected 2 with the observed old 1.

[exit contract](https://github.com/shoemoney/squad/blob/97b1a2184f59c3f4ae465ca673e078fb6024e694/docs/cli.md#L7), [theme product](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/crates/squad-cli/src/main.rs#L254), [process test](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L623), [changelog](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/CHANGELOG.md#L11), [guidance red proof](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/reports/v1.0.0-cli-contract-reconcile/guidance-red.json.gz), [formatter red proof](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/reports/v1.0.0-cli-contract-reconcile/rich-error-red.log).

## Original 100 rows

Each row is classified independently against the shared case it actually executed. A shared case failure does not prove that every flag/environment variable mapped to it was individually broken. “Inherited” means inspected earlier product fix in the frozen base; “new” means this requested diff changes that case. Evidence keys above supply the source, contract and counterfactual assertion for each row.

| Row ID | Original failing case | Classification | Fix / provenance | Independent decision / evidence |
| --- | --- | --- | --- | --- |
| `cli.alias.squad.force-ping` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `cli.alias.squad.skip-ping` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `cli.arg.squad.catalog.prove.cheap` | `catalog_proof` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress human proof progress in JSON mode; keep exit codes, BALLOT proof, budget validation and human progress assertions. |
| `cli.arg.squad.catalog.prove.free` | `catalog_free` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress JSON stderr without weakening four proven capabilities or merge-patch assertions. |
| `cli.arg.squad.catalog.prove.max_usd` | `catalog_proof` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress human proof progress in JSON mode; keep exit codes, BALLOT proof, budget validation and human progress assertions. |
| `cli.arg.squad.catalog.prove.model_ids` | `catalog_proof` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress human proof progress in JSON mode; keep exit codes, BALLOT proof, budget validation and human progress assertions. |
| `cli.arg.squad.catalog.refresh` | `models_catalog` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress catalog-loading progress for JSON; retain human progress and models content. |
| `cli.arg.squad.completions.shell` | `completions` | TEST CHANGED, WRONGLY | `480961bf5`; Test changed here | **W1**: Five-shell generation becomes conditional on candidate help: a release regression can remove advertised shells and pass. Bash/zsh/fish remain individually required; these eight rows share the weakened aggregate case. |
| `cli.arg.squad.doctor.env` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.arg.squad.doctor.online` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.arg.squad.doctor.setup_status` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.arg.squad.export.grill.id` | `mode_grill` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P4**: Track GrillState until terminal completion; preserve real human-gate handling and saved-export proof. |
| `cli.arg.squad.force_ping` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `cli.arg.squad.no_catalog_update` | `models_catalog` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress catalog-loading progress for JSON; retain human progress and models content. |
| `cli.arg.squad.run.plan.file` | `plan` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress planning progress on JSON stderr; retain saved Markdown/result equality, file/stdin/goal variants. |
| `cli.arg.squad.run.plan.goal` | `plan` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress planning progress on JSON stderr; retain saved Markdown/result equality, file/stdin/goal variants. |
| `cli.arg.squad.run.plan.output` | `plan` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress planning progress on JSON stderr; retain saved Markdown/result equality, file/stdin/goal variants. |
| `cli.arg.squad.sessions.delete.id` | `session_delete` | PRODUCT CHANGED, RIGHTLY | `a2da79ed2`; Inherited | **P5**: Empty JSON list after deletion must have clean stderr; retain receipt/ledger, confirmation, refusal, and external-file assertions. |
| `cli.arg.squad.sessions.delete.with_files` | `session_delete` | PRODUCT CHANGED, RIGHTLY | `a2da79ed2`; Inherited | **P5**: Empty JSON list after deletion must have clean stderr; retain receipt/ledger, confirmation, refusal, and external-file assertions. |
| `cli.arg.squad.sessions.delete.yes` | `session_delete` | PRODUCT CHANGED, RIGHTLY | `a2da79ed2`; Inherited | **P5**: Empty JSON list after deletion must have clean stderr; retain receipt/ledger, confirmation, refusal, and external-file assertions. |
| `cli.arg.squad.skip_ping` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `cli.arg.squad.theme.new.from` | `themes` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; exit fix inherited | **P9**: Duplicate/invalid theme is usage exit 2, never overwrites; add labelled recovery in both human and JSON errors. |
| `cli.arg.squad.theme.new.name` | `themes` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; exit fix inherited | **P9**: Duplicate/invalid theme is usage exit 2, never overwrites; add labelled recovery in both human and JSON errors. |
| `cli.command.squad.catalog` | `models_catalog` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress catalog-loading progress for JSON; retain human progress and models content. |
| `cli.command.squad.catalog.prove` | `catalog_proof` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress human proof progress in JSON mode; keep exit codes, BALLOT proof, budget validation and human progress assertions. |
| `cli.command.squad.completions` | `completions` | TEST CHANGED, WRONGLY | `480961bf5`; Test changed here | **W1**: Five-shell generation becomes conditional on candidate help: a release regression can remove advertised shells and pass. Bash/zsh/fish remain individually required; these eight rows share the weakened aggregate case. |
| `cli.command.squad.doctor` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.command.squad.export.grill` | `mode_grill` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P4**: Track GrillState until terminal completion; preserve real human-gate handling and saved-export proof. |
| `cli.command.squad.models` | `models_catalog` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress catalog-loading progress for JSON; retain human progress and models content. |
| `cli.command.squad.run` | `plan` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress planning progress on JSON stderr; retain saved Markdown/result equality, file/stdin/goal variants. |
| `cli.command.squad.run.plan` | `plan` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress planning progress on JSON stderr; retain saved Markdown/result equality, file/stdin/goal variants. |
| `cli.command.squad.sessions` | `sessions` | PRODUCT CHANGED, RIGHTLY | `a2da79ed2 + d305b61c0`; New JSON migration; quiet fix inherited | **P6**: Quiet suppresses diagnostics; damaged JSON retains recovery in diagnostic with empty stderr and exit 0. Human stderr remains checked. |
| `cli.command.squad.sessions.delete` | `session_delete` | PRODUCT CHANGED, RIGHTLY | `a2da79ed2`; Inherited | **P5**: Empty JSON list after deletion must have clean stderr; retain receipt/ledger, confirmation, refusal, and external-file assertions. |
| `cli.command.squad.sessions.list` | `sessions` | PRODUCT CHANGED, RIGHTLY | `a2da79ed2 + d305b61c0`; New JSON migration; quiet fix inherited | **P6**: Quiet suppresses diagnostics; damaged JSON retains recovery in diagnostic with empty stderr and exit 0. Human stderr remains checked. |
| `cli.command.squad.theme` | `themes` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; exit fix inherited | **P9**: Duplicate/invalid theme is usage exit 2, never overwrites; add labelled recovery in both human and JSON errors. |
| `cli.command.squad.theme.list` | `themes` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; exit fix inherited | **P9**: Duplicate/invalid theme is usage exit 2, never overwrites; add labelled recovery in both human and JSON errors. |
| `cli.command.squad.theme.new` | `themes` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; exit fix inherited | **P9**: Duplicate/invalid theme is usage exit 2, never overwrites; add labelled recovery in both human and JSON errors. |
| `cli.completions` | `completions` | TEST CHANGED, WRONGLY | `480961bf5`; Test changed here | **W1**: Five-shell generation becomes conditional on candidate help: a release regression can remove advertised shells and pass. Bash/zsh/fish remain individually required; these eight rows share the weakened aggregate case. |
| `cli.doctor.census-passes` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.configuration` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.credential-presence` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.daily-accounting` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.data-directory` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.data-directory-mode` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.model-identity` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.openrouter-key-validity` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.openrouter-reachability` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.overall` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.prompt-pack` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `cli.doctor.storage` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.store-integrity` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.doctor.terminal-capabilities` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.file.logs` | `doctor` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P2**: Doctor omitted Prompt pack: PASS; add validation and diagnostic, retain the existing labelled checks. |
| `cli.file.theme` | `themes` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; exit fix inherited | **P9**: Duplicate/invalid theme is usage exit 2, never overwrites; add labelled recovery in both human and JSON errors. |
| `cli.sessions.delete-confirmation` | `session_delete` | PRODUCT CHANGED, RIGHTLY | `a2da79ed2`; Inherited | **P5**: Empty JSON list after deletion must have clean stderr; retain receipt/ledger, confirmation, refusal, and external-file assertions. |
| `cli.sessions.delete-refusals` | `session_delete` | PRODUCT CHANGED, RIGHTLY | `a2da79ed2`; Inherited | **P5**: Empty JSON list after deletion must have clean stderr; retain receipt/ledger, confirmation, refusal, and external-file assertions. |
| `cli.sessions.delete-retention` | `session_delete` | PRODUCT CHANGED, RIGHTLY | `a2da79ed2`; Inherited | **P5**: Empty JSON list after deletion must have clean stderr; retain receipt/ledger, confirmation, refusal, and external-file assertions. |
| `cli.value.squad.completions.shell.bash` | `completions` | TEST CHANGED, WRONGLY | `480961bf5`; Test changed here | **W1**: Five-shell generation becomes conditional on candidate help: a release regression can remove advertised shells and pass. Bash/zsh/fish remain individually required; these eight rows share the weakened aggregate case. |
| `cli.value.squad.completions.shell.elvish` | `completions` | TEST CHANGED, WRONGLY | `480961bf5`; Test changed here | **W1**: Five-shell generation becomes conditional on candidate help: a release regression can remove advertised shells and pass. Bash/zsh/fish remain individually required; these eight rows share the weakened aggregate case. |
| `cli.value.squad.completions.shell.fish` | `completions` | TEST CHANGED, WRONGLY | `480961bf5`; Test changed here | **W1**: Five-shell generation becomes conditional on candidate help: a release regression can remove advertised shells and pass. Bash/zsh/fish remain individually required; these eight rows share the weakened aggregate case. |
| `cli.value.squad.completions.shell.powershell` | `completions` | TEST CHANGED, WRONGLY | `480961bf5`; Test changed here | **W1**: Five-shell generation becomes conditional on candidate help: a release regression can remove advertised shells and pass. Bash/zsh/fish remain individually required; these eight rows share the weakened aggregate case. |
| `cli.value.squad.completions.shell.zsh` | `completions` | TEST CHANGED, WRONGLY | `480961bf5`; Test changed here | **W1**: Five-shell generation becomes conditional on candidate help: a release regression can remove advertised shells and pass. Bash/zsh/fish remain individually required; these eight rows share the weakened aggregate case. |
| `env.SQUAD_ALIAS_CACHE_TTL_SECONDS` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_CATALOG` | `catalog_proof` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress human proof progress in JSON mode; keep exit codes, BALLOT proof, budget validation and human progress assertions. |
| `env.SQUAD_CENSUS_PASSES` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `env.SQUAD_DEBUG_ROUNDS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `env.SQUAD_FINAL_TURN_WORDS` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_GRILL_ROUNDS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `env.SQUAD_JUDGE_FALLBACKS` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_JUDGE_MODEL` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_JUDGE_REASONING_EFFORT` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_LOG_LEVEL` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_NEGOTIATE_ROUNDS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `env.SQUAD_PERSONA_<NICK>` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_PING` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_PING_CACHE_TTL_SECONDS` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_PING_TIMEOUT_SECONDS` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_PLAN_WORDS` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_PRD_HUMAN_REVIEW` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `env.SQUAD_PROMPTS_DIR` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_READBACK_ROUNDS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `env.SQUAD_REASONING_EFFORT` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_REASONING_EFFORT_<NICK>` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_ROOM_WORDS` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_ROUNDS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `env.SQUAD_TEST_CATALOG_HINTS_URL` | `catalog_proof` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress human proof progress in JSON mode; keep exit codes, BALLOT proof, budget validation and human progress assertions. |
| `env.SQUAD_TEST_CATALOG_MODELS_URL` | `catalog_proof` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P3**: Suppress human proof progress in JSON mode; keep exit codes, BALLOT proof, budget validation and human progress assertions. |
| `env.SQUAD_TUNE_GENERATIONS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `env.SQUAD_TURN_WORDS` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.SQUAD_USER_NAME` | `environment` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8 + 06b3324b5`; New guidance; core fix inherited | **P1**: Missing/invalid prompt directory must fail doctor; original exit-1 assertion retained, labelled recovery strengthened. |
| `env.TOKIO_WORKER_THREADS` | `runtime_environment` | PRODUCT CHANGED, RIGHTLY | `79f8fc845`; Inherited | **P8**: Validate worker-count input before Tokio; CONFIG_INVALID exit 3 with JSON error instead of panic. |
| `mode.grill` | `mode_grill` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P4**: Track GrillState until terminal completion; preserve real human-gate handling and saved-export proof. |
| `setting.CENSUS_PASSES` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `setting.DEBUG_ROUNDS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `setting.GRILL_ROUNDS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `setting.NEGOTIATE_ROUNDS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `setting.PRD_HUMAN_REVIEW` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `setting.READBACK_ROUNDS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `setting.ROUNDS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |
| `setting.TUNE_GENERATIONS` | `settings` | PRODUCT CHANGED, RIGHTLY | `a016fe2b8`; Inherited | **P7**: Serialize local /set response as command.result instead of INVALID_ENVELOPE; preserve range/exit-2 and durable precedence assertions. |

## Supplemental touched rows

These eight were not among the original 100 failures. They explain the seven new frozen-base failures and the separately filtered receipt proof; do not add them to the original failure denominator.

| Row ID | Classification | Decision / evidence |
| --- | --- | --- |
| `cli.arg.squad.data_dir` | TEST CHANGED, RIGHTLY | **T1**: resolve temporary-root/executable aliases; preserve configuration exit 3, precedence, error paths and content SHA-256. No promised literal symlink spelling. |
| `cli.arg.squad.env_file` | TEST CHANGED, RIGHTLY | **T1**: resolve temporary-root/executable aliases; preserve configuration exit 3, precedence, error paths and content SHA-256. No promised literal symlink spelling. |
| `cli.doctor.working-directory-environment-file` | TEST CHANGED, RIGHTLY | **T1**: resolve temporary-root/executable aliases; preserve configuration exit 3, precedence, error paths and content SHA-256. No promised literal symlink spelling. |
| `cli.exit.3` | TEST CHANGED, RIGHTLY | **T1**: resolve temporary-root/executable aliases; preserve configuration exit 3, precedence, error paths and content SHA-256. No promised literal symlink spelling. |
| `cli.precedence` | TEST CHANGED, RIGHTLY | **T1**: resolve temporary-root/executable aliases; preserve configuration exit 3, precedence, error paths and content SHA-256. No promised literal symlink spelling. |
| `env.OPENROUTER_API_KEY` | TEST CHANGED, RIGHTLY | **T1**: resolve temporary-root/executable aliases; preserve configuration exit 3, precedence, error paths and content SHA-256. No promised literal symlink spelling. |
| `env.SQUAD_DATA_DIR` | TEST CHANGED, RIGHTLY | **T1**: resolve temporary-root/executable aliases; preserve configuration exit 3, precedence, error paths and content SHA-256. No promised literal symlink spelling. |
| `data-session-delete-receipt-exclusive` | PRODUCT CHANGED, RIGHTLY (also correct observer repair) | **P10/T2**: reserve exclusively before scrub; refuse preexisting pending receipts with exit 5; retain existing retired-session exit 4. New integration fails if reclaiming returns success. Read-only receipt discovery must not be treated as a creation. |

### T1 — filesystem identity

The old comparison assumed the temporary directory’s lexical name was the product’s physical working-directory name. `Room` now resolves its root, and `Artifact` resolves both executable names; full content hash verification remains. This correctly equates macOS `/var` and `/private/var` aliases without equating different files with different contents. Help promises a data directory/environment file, not preservation of an alias’s spelling in error output. Exit assertions and precedence tests are unchanged. New alias regressions and the recorded path-red log support the change.

[original path flag documentation](https://github.com/shoemoney/squad/blob/97b1a2184f59c3f4ae465ca673e078fb6024e694/crates/squad-cli/src/args.rs#L63), [Room normalization](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/suite.py#L71), [identity and digest checks](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/artifact.py#L27), [new alias regressions](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/test_runner.py#L39), [red evidence](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/reports/v1.0.0-cli-contract-reconcile/path-red.log).

### P10/T2 — deletion receipts

The observer previously stopped on a read of an earlier retired receipt and then tested that read’s flags as if it were the reservation write. Restricting observation to mutating opens is correct: writes lacking O_CREAT or O_EXCL are still observed, as are truncation and read-only creation/truncation. The new observer regression explicitly exercises unsafe creation, truncation, and exclusive creation. It does not inject safe flags. The actual reservation still uses write/create_new with O_NOFOLLOW, before data scrubbing, and the process proof checks pre-open data equality, receipt preservation, conversation/accounting preservation and exit 5. Removing its XFAIL strengthens the test.

There is a genuine product/test reversal: the old lifecycle test called delete().unwrap() after releasing the lease and required the database to disappear; the new test calls unwrap_err(), requires UNAVAILABLE, and requires unchanged pending receipt plus a live database. The product removes recover_pending_delete, and CHANGELOG plus runner docs explicitly document refusal of every existing pending receipt. Therefore this behavior change has both documentation and a test that fails without it; it is not a BUT or an unjustified expectation swap. The recorded existing-receipt red log shows the old product returned Ok and deleted the session.

[reservation and deletion](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/crates/squad-cli/src/sessions.rs#L1194), [changed integration](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/crates/squad-cli/tests/session_lifecycle.rs#L168), [observer](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/delete_receipt_interpose.c#L19), [observer regression](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/test_delete_receipt_observer.py#L12), [red integration evidence](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/reports/v1.0.0-cli-contract-reconcile/existing-receipt-red.log), [receipt process evidence](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/docs/reports/v1.0.0-cli-contract-reconcile/receipt.json), [documentation](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/scripts/e2e/README.md#L209), [changelog](https://github.com/shoemoney/squad/blob/481ca05eda64ff42c5bd5c861fd147ee9747f8d1/CHANGELOG.md#L15).

## Untouched groups and outside expectation

No original failure group remains without a reconciliation. To avoid hiding the base boundary, these are the **62 original rows untouched by the requested base-to-head diff**, all already product-fixed in the frozen base and classified as such above:

| Group | Rows | Which side should be corrected, and why |
| --- | ---: | --- |
| Doctor healthy prompt-pack inventory | 18 | Product. Doctor should actually validate the configured pack and report its result; retain the labelled PASS assertion. Implemented in a016fe2b8. |
| Catalog/proof/plan machine progress | 17 | Product. Preserve typed stdout, success/error exits and empty human stderr for the machine cases. Human progress can remain in text mode. Implemented in a016fe2b8. |
| Grill premature completion | 3 | Product. Headless waiting cannot declare completion at QUESTIONING; track GrillState and keep final/export assertions. Implemented in a016fe2b8. |
| Post-deletion empty/quiet listing | 7 | Product. Successful empty machine listing must not print a human “No sessions yet” diagnostic. Keep confirmation, retention and refusal checks. Implemented in a2da79ed2. |
| Local /set responses | 16 | Product. A successful durable setting change must return a valid local result, not INVALID_ENVELOPE. Keep range and precedence checks. Implemented in a016fe2b8. |
| Worker-count configuration | 1 | Product. Invalid environment input should get configuration exit 3 and actionable structured error, not panic. Implemented in 79f8fc845. |

These groups need no test loosening. If “not yet touched” means “still awaiting a fix,” the count is zero. The remaining action from this audit is W1: restore the current release’s strict five-shell requirement. I found no additional WRONGLY or undocumented BUT item in the inspected changes.

Final disposition: verified (every touched row classified; runtime evidence read, not rerun).
