# Negative nancy: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

31 failure reasons remain. Review the findings before using the revised
plan. super, ultra had excluded replies; see participation details.

## Full result

### Participation details

- super did not provide a usable reply for a required step; that reply did not contribute to the result.
- ultra did not reply before the time limit; that reply did not contribute to the result.
### Revised plan

No revised plan recorded.

### Risks the author proposes to address

- **Service Worker unsupported on file://:** SW registration fails on file:// protocol Raised by nano, super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **CSP inline script hash has no build step:** Day 3 inlines &lt;script type=module&gt; with no build tool; the literal sha256-&lt;HASH&gt; placeholder is shipped, so the browser blocks the script. Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Corruption recovery deletes all data:** R4 Corruption recovery deletes all data; plan deletes DB on upgrade error Raised by nano, super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Service Worker Unavailable on file://:** R12 Service Worker fails on file:// protocol; R7 Service Worker unavailable on file:// Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **IndexedDB Not Supported on file://:** IndexedDB disabled with no storage fallback Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Future-timestamp rejection uses manipulable local clock:** A wrong system clock makes future-timestamp validation reject valid tasks or accept forged ones, and invalidates updatedAt sort order. Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **CSP inline hash breaks on edits:** R13 CSP inline script hash has no build step; R3 CSP inline hash breaks on edits Raised by nano, super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **File System Access API Unavailable on file://:** showSaveFilePicker/openFilePicker require secure context; file:// lacks permission, causing export/import fallback failures. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **navigator.storage.estimate() unsupported in Safari:** Quota monitoring relies on estimate(); Safari lacks support, causing silent failure of 80% warning and proactive export prompt Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **File System Access API fallback unreliable on file://:** showSaveFilePicker/showOpenFilePicker require secure context; &lt;a download&gt; blob and &lt;input type=file&gt; may be blocked by browser security on file:// Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **IndexedDB keyed to exact file path:** file:// origins are path-based; opening task.html from a new folder or drive cannot access the existing IndexedDB database. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **Backup restore unreliable on file://:** File System Access API fallback unreliable on file:// Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Quota estimate unavailable on file://:** navigator.storage.estimate() unsupported in Safari Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **CSP hash requires build despite no-build claim:** Plan states 'no build' but CSP hash computed at build; minification changes hash, breaking CSP Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **&lt;dialog&gt; modal unsupported in older Safari:** Native &lt;dialog&gt; lacks support in Safari <15.4; no polyfill or fallback described Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **&lt;a download&gt; export blocked on file:// in Firefox/Safari:** File:// download via anchor click blocked by browser security; export fails silently Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **CSP Hash Mismatch:** CSP inline script hash has no build step Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Quota Estimation Unreliable on file://:** R6 storage.estimate unavailable on file://; R11 quota estimation unreliable on file:// Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Future Timestamp Rejection Manipulable Clock:** R17 future-timestamp rejection uses manipulable local clock; import may accept forged timestamps Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Merge tiebreaker undefined for equal timestamps:** When merged tasks share an ID and identical updatedAt, the plan specifies no winner, causing nondeterministic data loss. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **IndexedDB index cannot enforce id tiebreaker:** Compound index unsupported; getAll() on updatedAt index yields undefined id order for equal timestamps Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **light-dark() CSS breaks theming on old browsers:** Only Chrome 119+/Firefox 120+/Safari 17+ support; older browsers ignore, no fallback Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Complete sorts task to top, not bottom:** completion refreshes updatedAt and the by-updated index sorts descending, so completed rows sort newest-first instead of bottom. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **storage.estimate unavailable on file://:** navigator.storage.estimate() requires a secure context; file:// is not secure, so quota prompts and QuotaExceeded toasts never fire. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.

### Risks still open

- **localStorage fallback lacks transactions**. Raised by nano, super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Service Worker fails on file:// protocol:** Service Workers require secure contexts and are unavailable on file://, so any planned SW functionality will not work. Raised by nano, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **IndexedDB disabled with no storage fallback:** IndexedDB can be disabled in private browsing or on some file:// configurations, leaving no fallback storage and causing the app to lose persistence. Raised by nano, super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Power loss corrupts IndexedDB**. Raised by nano, super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **crypto.randomUUID() fails on file://**. Raised by nano, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **IndexedDB path‑dependency:** IndexedDB on file:// is origin‑keyed by the full file path; moving task.html to another folder or drive makes the previous database unreachable. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **randomUUID unavailable on file://:** crypto.randomUUID() is not supported on file://, so the ID generation fallback must be used; if all fallbacks fail, IDs cannot be created. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **IndexedDB disabled, no fallback:** IndexedDB disabled in private mode with no storage fallback (R19). Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Inline script blocked by static-host CSP:** Static hosts may serve CSP with script-src lacking 'unsafe-inline', preventing the inline script from executing at all. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **No localStorage mirror implemented:** Failure recovery promises a localStorage mirror as secondary copy, but store.js only switches modes; no mirroring code exists. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **IndexedDB origin‑keyed to full file path:** IndexedDB on file:// is origin‑keyed by the full file path. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Un-complete leaves stale completedAt:** Plan omits un-complete behavior; toggling completion off likely retains completedAt, breaking sort order. Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Tab-scoped ID counter collides across tabs:** Uniqueness check reads DB but concurrent tabs can generate identical IDs before either commits; no locking mechanism. Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Search renders at stale scroll offset:** Virtualized list renders filtered results but plan does not reset scroll position; user sees empty space. Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **File System Access API blocked on file://:** File System Access API prompts are blocked on file://, preventing direct file writes. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **&lt;a download&gt; blocked on file://:** &lt;a download&gt; blob clicks are blocked on file:// in Firefox and Safari (R29). Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Secure-context file picker lacks fallback:** Import/export on secure contexts rely solely on showSaveFilePicker/showOpenFilePicker; denial or iframe policy blocks them with no paste alternative. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Clipboard write unavailable on file://:** navigator.clipboard.writeText needs a secure context and user gesture; file:// often denies it, so the one-click copy fallback cannot work. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **ID fallback collides after reload:** Date.now() plus reset counter and Math.random() can repeat an existing ID after page reload, breaking the uniqueness check. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Search misses virtualized off-screen tasks:** Virtualized DOM discards off-screen rows, but the plan states search runs against visible data, so off-screen matches are missed. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Power loss corrupts localStorage mirror:** Plan relies on localStorage mirror for recovery; synchronous writes are not atomic — power loss mid-write corrupts fallback data. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **1000 tasks exceed localStorage 5 MB cap:** 1000 tasks × 5000-char notes ≈ 50 MB JSON; plan warns 5 MB cap but accepts 1000-task target; QuotaExceededError inevitable. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **localStorage 5 MB cap exceeded:** 1000 tasks exceed localStorage 5 MB cap Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **No cross-tab sync for localStorage fallback:** Plan uses localStorage mirror but lacks storage event listener; changes in one tab (add/edit/complete) not reflected in other open tabs until reload. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Merge ignores field-level conflicts:** Import merge compares only updatedAt; if local and remote have same updatedAt but different title/notes/completed, local wins silently without user visibility. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **localStorage exposed to XSS via same-origin scripts:** Banner warns not to store secrets but localStorage is readable by any script on file:// origin; no encryption or integrity check on mirror data. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **1000-task performance targets unrealistic for vanilla DOM:** Virtualized rendering of 1000 tasks may exceed the 150 ms window on low‑end devices, risking missed performance targets. Raised by nano, super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **1000-task target exceeds localStorage cap:** 1000 tasks × 5000-char notes = ~5MB plus IDs/timestamps; localStorage's ~5MB cap is exceeded, breaking AT-11 in fallback mode. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Blob URL leak on repeated exports:** exportJSON creates blob URLs via URL.createObjectURL for &lt;a download&gt; but never calls revokeObjectURL; repeated exports leak memory in long sessions. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Timestamp sane range undefined:** Plan validates timestamps as finite numbers in 'sane range' but never defines the range; year 9999 or negative epochs pass validation and break sorting. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Debounced search race condition:** 150ms debounce with no request cancellation; rapid keystrokes queue multiple filter renders that can complete out of order, showing stale results. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.

## Supporting evidence

## Target snapshot

Negative Nancy: using the saved plan and original question

Saved plan · Enter or F7 to view
Original question: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.
Saved plan:

## Run details

### How this was produced

- **Members:** nano, super, ultra
- **Cost:** $0.00
- **Date:** 2026-12-05
- **Session:** 01a245d9-fd91-7638-af55-82e6e3a65c2e

- **Contest ID:** `01a245e2-8e28-73bd-a6be-4ea8d2f38607`
- **Complete transcript and evidence:** in the original room, run `/export negative_nancy 01a245e2-8e28-73bd-a6be-4ea8d2f38607`.



### Verbatim source


```json
{"schemaVersion":1,"exportedAt":1735689600000,"tasks":[/*Task[]*/]}
```


### Verbatim source


````markdown
Saved follow-up: {"mode":"negative_nancy","question":"01a245da-cad7-74be-9658-ae4310adbf8d","plan":"01a245e0-72a6-752e-9364-e6049e313119","finalEntries":[],"findings":[],"participants":["super","ultra","nano"],"leader":"ultra","summary":false}
````
