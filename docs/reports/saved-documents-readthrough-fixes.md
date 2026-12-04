# Saved-document readthrough corrections

The independent review examined `ccff83c08`; this follow-up starts from `d24a70e65` on `fix/v1.0.0-saved-documents`. Disk publication belongs to the store-robustness lane and is untouched here.

1. **Cost snapshots: already fixed on the current branch.** `773ef84cd` made the latest-per-attempt sum authoritative for every contest, not only peer tournaments. The exact proposed regression passes before any new production change: two system-sent $0.10 snapshots of the same work/attempt produce $0.10; a later $0.08 correction produces $0.08, even with the input events reversed. Rank's rendered Cost row is $0.0800. The existing upward-correction regression remains intact. Evidence: `/tmp/saved-review-cost.log` (`repeated_system_accounting_snapshots_count_once_and_accept_downward_corrections` passes). The older-head finding was valid; it does not reproduce at this head.

2. Judge attribution: regression prepared; correction pending.
3. Completed unjudged Debate: regression prepared; correction pending.
4. Rank appendix cycle warning: regression prepared; correction pending.
