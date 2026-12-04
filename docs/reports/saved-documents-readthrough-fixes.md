# Saved-document readthrough corrections

The independent review examined `ccff83c08`; this follow-up starts from `d24a70e65` on `fix/v1.0.0-saved-documents`. Disk publication belongs to the store-robustness lane and is untouched here.

1. **Cost snapshots: already fixed on the current branch.** `773ef84cd` made the latest-per-attempt sum authoritative for every contest, not only peer tournaments. The exact proposed regression passes before any new production change: two system-sent $0.10 snapshots of the same work/attempt produce $0.10; a later $0.08 correction produces $0.08, even with the input events reversed. Rank's rendered Cost row is $0.0800. The existing upward-correction regression remains intact. Evidence: `/tmp/saved-review-cost.log` (`repeated_system_accounting_snapshots_count_once_and_accept_downward_corrections` passes). The older-head finding was valid; it does not reproduce at this head.

2. **Judge attribution: confirmed and fixed.** System-sent usage is now attributed through its typed `target`, not its envelope sender. The judge model is the committed usage binding. Actual member attempts remain separate from preflight participants; differing planned membership has its own Run details line, and no recorded attempt is reported as unknown instead of inferred from preflight. The regression starts with alpha/beta planned but only alpha executed, and a system-sent `vendor/actual-judge` receipt. It failed on missing judge metadata in `/tmp/saved-review-cost.log` and passes in `/tmp/saved-review-judge.log`, including the rendered Judge, Members and Planned members rows. No current catalog is consulted.
3. Completed unjudged Debate: regression prepared; correction pending.
4. Rank appendix cycle warning: regression prepared; correction pending.
