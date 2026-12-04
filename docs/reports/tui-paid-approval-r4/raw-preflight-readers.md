# Raw preflight readers and navigation preparation

Source inventory at `7aced4b87`, 2026-12-04. Read
`origin/review/v1.0.0-readthroughs:docs/reports/v1.0.0-readthroughs/fix-check-words.md`,
which pins `4672a994e`. This is the navigation item only: transcript Enter belongs
to wick; billing/Today, `Session::reduce`, retired chooser and accounting remain
with their assigned owners. The preparation left production unchanged. The parent then recorded 16 failing
navigation cases and 4 passing controls before applying the patch; all20 now pass.

`App::cost_review()` is the canonical UI selector. A raw vector can retain
Confirmed/Cancelled/Expired/Rejected or terminal-owner metadata while that view
has no live review. Conversely, a live second quote after a stale first row must
still block navigation. Stored/authoritative vectors must not be globally
filtered or deleted to repair presentation.

## Complete source sweep

Ran `rg -n 'preflights' crates/squad-tui/src --glob '*.rs'`, including multiline
member accesses and `pending_preflights`. Every match belongs to a row below.
Line numbers identify the inventory revision, before the prepared navigation
patch; function names distinguish semantics when later lines move.

| Source / line(s) | Function or site | Classification and disposition |
|---|---|---|
| `app.rs:252` | `App::cost_review` | **Canonical UI selector**, already fixed: iterates raw storage and returns the first live exact plan through `preflight_is_live`. Keep this one raw traversal. |
| `app.rs:847` | `App::acknowledge`, `PendingConfirmation` | **Authoritative acknowledgement assignment**: installs the just-returned exact plan. Not an arbitrary pending-review selection. Preserve the stored projection. |
| `app.rs:850` | Same branch, notice `PreflightView` | **Producer-local identity projection**: reads the sole plan just assigned at 847, for that acknowledgement's notice. It is UI text but does not select between retained records. Its invariant is the immediately preceding one-element assignment, rather than raw-list emptiness. |
| `app.rs:862`, `:864` | Same branch, pending-interrupt cancellation | **Producer-local request intent**: cancels the same freshly returned plan when an earlier interrupt is being settled; the judge-only flag controls draft restoration. Not navigation or arbitrary-list selection. |
| `guided.rs:278` | `App::open_start_menu` | **UI pending-review decision**: replace raw emptiness with `self.cost_review().is_none()`. Applied;20-case target passes. |
| `guided.rs:318` | `App::track_completed_contests`, clearing menus | **UI pending-review decision**: replace raw nonempty check with `self.cost_review().is_some()`. Applied;20-case target passes. |
| `guided.rs:343` | Same function, expert offer | **UI pending-review decision**: replace raw emptiness with `self.cost_review().is_none()`. Applied;20-case target passes. |
| `palette.rs:139` | `Palette::from_app`, Cancel availability | **UI action availability**: use `app.cost_review().is_none()`. A retained consumed record cannot advertise a usable Cancel plan action. Applied;20-case target passes. |
| `palette.rs:444` | `App::palette_insert_blocked` | **UI command gate**: use `self.cost_review().is_some()`; preserve the separate awaiting-acknowledgement condition. Applied;20-case target passes. |
| `session_picker.rs:302` | `App::session_picker_event`, Browse Enter | **UI navigation gate**: use a live-review boolean computed before mutably borrowing the picker. Preserve all other awaiting-acknowledgement, provider-wait and active-contest checks. Applied; no deletion/retired-chooser behavior changes. |
| `plan_chain.rs:548` | `App::restore_plan_chain_intent` | **UI/intent bridge, therefore a pending-review reader**: the raw existence check sets `recovery_review=true`. Use the selected `cost_review()` and retain the exact `restored_followup_review_matches` correlation check. Keep the subsequent committed-admission history scan and persistence logic unchanged. Applied in the precise pending-review intent bridge;20-case target passes. |
| `widgets/help.rs:110` | `HelpState::prompt_available` | **UI pending-review decision**: must use `app.cost_review().is_some()`; parent owns the help item. |
| `widgets/help.rs:244` | `HelpState::from_app`, exact plan details | **UI quote selection**: must use `app.cost_review()` rather than `.first()`; parent owns the help item. Otherwise F1 can describe retired A while the paid panel approves live B. |
| `room_adapter.rs:79` | `snapshot` | **Authoritative data adapter**: copies Core `state.pending_preflights` into the snapshot. Preserve the full source data; selection happens in `App`. |
| `session.rs:72` | `RoomSnapshot::preflights` | **Data declaration**, not a reader. |
| `session.rs:461`, `:463` | `Session::restore` | **Authoritative snapshot installation and scoped PRD retirement**. Preserve; reducer/storage owner. This installation is why UI readers must tolerate retained metadata. |
| `session.rs:803` | `Session::set_error`, `cap_needed` fallback | **Numeric billing/error fallback**, not UI price-pending availability. Explicitly outside this lane; do not substitute a presentation selector or change arithmetic here. |
| `session.rs:1508` | `Session::reduce`, terminal Grill state | **Protocol/data retirement**. Preserve. |
| `session.rs:2002` | `Session::reduce`, mode preflight carrier | **Protocol/data insertion**. Preserve. |
| `session.rs:2201` | `Session::reduce`, terminal Probe state | **Protocol/data retirement**. Preserve. |
| `session.rs:2375` | `Session::reduce`, PRD state advancement | **Protocol/data retirement**. Preserve. |
| `session.rs:2520` | `Session::reduce`, Tournament preflight | **Protocol/data insertion** from the typed carrier's base. Preserve. |
| `session.rs:2567`, `:2571` | `Session::reduce`, Debate/Contest preflight | **Protocol/data insertion**. Preserve. |
| `session.rs:2573`, `:2576` | `Session::reduce`, exact preflight results | **Protocol/data retirement**, by exact plan identity. Preserve. |
| `session.rs:2652` | `Session::reduce`, cleared context | **Protocol/data reset**. Preserve. |
| `session.rs:2688` | `Session::reduce`, PRD retirement trigger | **Scoped data retirement**, not UI emptiness. Preserve. |
| `session/prd_retirement.rs:250`, `:256` | `Session::retire_prd_preflights`, declaration/retain | **Scoped protocol/data cleanup**. Preserve. |
| `app/prd_retirement.rs:123` | `App::retire_prd_stage_admissions` | **Scoped data-retirement entrypoint**. The call delegates canonical PRD cleanup; it is not selecting an arbitrary first pending UI row. Preserve. |

Existing native drawing, paid key dispatch, Escape, interrupt, read-only guards,
guided price-review creation/retirement and review telemetry already use the
canonical selector. There are no other raw `preflights` occurrences in this
source sweep. A second sweep after applying the prepared patch should leave only
the canonical selector, the fresh producer-local acknowledgement sites and the
classified data/accounting sites; the subsequent help checkpoint removes its two readers.

One **test-only** reader also warrants alignment:
`tests/contest_completion_runtime.rs:206` decides whether an active runtime has
an intervening price decision before exercising panel keys. The prepared patch
uses `interactive.cost_review().is_none()` so consumed metadata cannot silently
skip that existing key-coverage check. This does not change the provider fixture,
completion predicate, protocol reducer or runtime engine.

## Prepared regression coverage

New `tests/live_review_navigation.rs` has separate 80×24 and 120×36 cases for:

- opening Start and retaining an existing Start after retired automatic-confirmed metadata;
- showing the expert offer and keeping its existing safe default/Back behavior;
- actual palette inventory insertion and unavailable Cancel for a consumed plan;
- requesting a session switch while preserving the existing picker safety checks;
- a genuine live second review after a retired head, which still blocks navigation and retains Cancel;
- restored follow-up intent, distinguishing a consumed admission from a selected live exact quote;
- the quota controller journey below.

The fixture uses real committed automatic-confirmation metadata and the reviewed
stale snapshot shape. It never assigns a paid-disclosure receipt or bypasses
`App::cost_review`. Positive live controls should already pass before the fix;
red cases should fail because the current navigation readers use raw metadata.
The parent must record the actual baseline rather than infer red from source.

## Quota journey scope

The journey uses the existing `support/quota_fixture.rs` provider-quota error,
immutable scripted commits, `Session::restore/reduce`, and real guided/palette/
session-picker dispatch. It covers pause → recommended wait/exit → actual quota
reset turnover → saved snapshot restore → scripted completion retaining the old
confirmed row → a fresh guided request → palette insertion → a switch request.
It does not rewrite an old error's reset timestamp, approve paid switching,
contact a provider, open another store, or claim the Core scheduler resumed work.

`protocol::free_quota::now()` calls `chrono::Utc::now()` directly. Pausing Tokio
time cannot expire that production clock. The two controller cases therefore
use one bounded approximately one-second reset interval each. This is a test
clock limitation, not an invented injection API. A true Core scheduler/provider
resume and destination-store opening remain outside this controller proof.

## Patch and validation boundary

Prepared `/tmp/live-review-navigation.patch` changes only the six navigation
predicates, the precise restored-intent decision, and the existing runtime test's
UI wait guard. `git apply --check` passes against the inventory revision. The source patch remained unapplied until the actual red run; it and the
changelog are now committed in87a1f7b76.

Parent validation: baseline16failed/4passed, implementation20passed.
Cargo used the user-authorized private slot b, nice15/jobs6, debug0 target
/data/cache/targets/blind-c-paid-r4, CI-compile and load guards.
Both help readers were removed in d40c4b460. A post-patch sweep finds no raw
preflight reads in guided.rs, palette.rs, session_picker.rs, plan_chain.rs or
widgets/help.rs. The classified canonical/data/accounting sites remain.

verified
