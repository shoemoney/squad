# Advice display mitigations

Branch: `fix/v1.0.0-saved-documents`.

These changes implement ranks 1, 2, 3, 5, 8 and the display half of rank 4 from the free-pass mitigations review. They add app-owned qualifications; they do not correct model answers, change prompts, add protocol/database schemas, or infer substantive truth from wording.

| Rank | Change | Offline regression |
|---|---|---|
| 1 | Grill labels original source proposals separately from the selected final plan. Each plan and answer carries an untested-procedure warning, including safety and backup/restore limitations. Earlier source plans remain readable. | Saved fixture summary, sources and final plan; actual Grill widget at 80×24 and 120×36. |
| 2 | Debug puts original limits and an unrun, unchecked model-procedure warning before RUN THE TEST. Recorded procedure and later model narrative are separate. | Typed report fixture, saved summary and human-action checkpoint; Debug widget and wrapped checkpoint at both sizes. |
| 3 | Survey places recorded voter, first/second ballot, choice, reason and change evidence beside each claim interpretation. It labels narrative attribution unverified. | Fixture deliberately attributes dissent incorrectly; accepted dissent/reason and wrong prose both survive in saved output and both screen sizes. |
| 5 | Negotiate labels our-side limits as potentially inferred and compliance as unverified, asks readers to confirm BATNAs/concessions, and repeats original limits beside offers. | Wrong accepted 30-day offer is preserved beside the original 15-day limit; saved summary and live report at both sizes. |
| 8 | Crosscheck describes coverage as model inference, without verified guarantees about durability or deployment. Saved reports retain an explicit source-plan section and the final cited coverage ledger. | A same-host backup plan survives the saved projection; saved summary and actual Crosscheck widget at both sizes. |
| 4 display | Shared saved builders and composed answer/result cards show actual committed model slugs, pricing tier and recorded model-review status before advice. Human CLI reports show the same qualification with unknown for unretained pricing. Nancy/PRD native saves use the shared metadata. | Accepted-model fixture, exact-slug paid/free pricing, stale/mismatched metadata yielding unknown, actual composed transcript at both sizes, and human CLI ordering. |

Model identity comes from explicit protocol generation fields or accepted usage records, including take-over bindings. No authored text or arbitrary artifact body is searched for model metadata. Pricing uses retained resolution metadata for the exact accepted slug only when it predates the response; newer catalog/roster data is not treated as historical pricing. A zero bill and a nickname do not identify a free model. Peer/model review is distinguished from independent verification, which remains unknown.

Warnings in ranks 1/2/3/5/8 are part of the saved outcome summary. The provenance line sits immediately above that summary; compact outcome extraction skips that separate app-owned line and retains the mode-specific warning. Recorded source text remains in fenced or quoted blocks unchanged.

Failing-first logs: `/tmp/advice-rank1-before.log`, `/tmp/advice-rank2-before.log`, `/tmp/advice-rank3-valid-before.log`, `/tmp/advice-rank5-before.log`, `/tmp/advice-rank8-before.log`, `/tmp/advice-rank4-before.log`. Each fails on an assertion for the missing qualification/evidence, before its production fix. Green focused tests: `/tmp/advice-all-after.log`; CLI: `/tmp/advice-rank4-cli.log`.

Final workspace validation and reviewed snapshot updates are recorded below after the gate completes.
