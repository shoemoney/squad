# Terminal UI end-to-end inventory

## Open release requirements

- Session rename/delete are mapped to the real-binary lifecycle PTY test. Any registered expected failure remains a release failure.
- GAP means no asserted executable journey is currently mapped. It is a release failure, never a pass.
- A test mapping names an executable assertion, not evidence that the current candidate passed it. See runner `results.json` for execution status.
- Existing PTY help/chain coverage: `crates/squad-cli/tests/pty.rs:2336`, `:2529`, `:2592`; `crates/squad-cli/tests/support/guided_pty.rs:134`, `:330`, `:426`. These run in the workspace gate; they do not prove an arbitrary supplied binary.

823 feature rows; 774 mapped to candidate journeys; 49 GAP rows.

Run `scripts/e2e/run-tui.sh BINARY`; `--fast` selects smoke journeys. Full mode journeys are long (both 80x24 and 120x36). The fixture executable must be next to BINARY at `examples/mock_openrouter`. Evidence lives outside Git; every feature receives PASS, FAIL, XFAIL or NOT_RUN/GAP in JSON. Full release mode exits nonzero with GAP/NOT_RUN.

Staleness: `cargo test -p squad-tui --test e2e_inventory` checks this table against code and the source lock. The lock deliberately also flags changed handlers, unregistered keys, and new Rust modules. Review changes, then run `python3 scripts/e2e/tui_inventory.py --write`.

| Feature ID | Behavior | Code | Candidate journey |
|---|---|---|---|
| tui-binding-actions-q-escape | Actions: q | crates/squad-tui/src/help/bindings.rs:435 | slice-c:actions |
| tui-binding-case-header-enter-help | Enter on a focused case header opens its contextual help and returns | crates/squad-tui/src/app.rs:1320 | slice-c:case-card |
| tui-binding-commands-g-globals | Commands: g | crates/squad-tui/src/help/bindings.rs:403 | slice-c:help-controls |
| tui-binding-commands-tab-editor | Commands: Tab | crates/squad-tui/src/help/bindings.rs:459 | slice-c:help-controls |
| tui-binding-composer-alt-enter-editor | Composer: Alt+Enter | crates/squad-tui/src/help/bindings.rs:291 | editor |
| tui-binding-composer-backspace-editor | Composer: Backspace | crates/squad-tui/src/help/bindings.rs:491 | editor |
| tui-binding-composer-ctrl-a-editor | Composer: Ctrl+A | crates/squad-tui/src/help/bindings.rs:315 | editor |
| tui-binding-composer-ctrl-j-editor | Composer: Ctrl+J | crates/squad-tui/src/help/bindings.rs:283 | editor |
| tui-binding-composer-ctrl-r-editor | Composer: Ctrl+R | crates/squad-tui/src/help/bindings.rs:395 | slice-c:composer |
| tui-binding-composer-delete-editor | Composer: Delete | crates/squad-tui/src/help/bindings.rs:499 | editor |
| tui-binding-composer-esc-editor | Composer: Esc | crates/squad-tui/src/help/bindings.rs:307 | slice-c:composer |
| tui-binding-composer-home-editor | Composer: Home | crates/squad-tui/src/help/bindings.rs:483 | editor |
| tui-binding-composer-left-click-editor | Composer: Left click | crates/squad-tui/src/help/bindings.rs:387 | slice-d:composer-mouse |
| tui-binding-composer-left-editor | Composer: Left | crates/squad-tui/src/help/bindings.rs:467 | editor |
| tui-binding-composer-mouse-wheel-editor | Composer: Mouse wheel | crates/squad-tui/src/help/bindings.rs:379 | slice-c:transcript-controls |
| tui-binding-composer-right-editor | Composer: Right | crates/squad-tui/src/help/bindings.rs:475 | editor |
| tui-binding-composer-shift-down-editor | Composer: Shift+Down | crates/squad-tui/src/help/bindings.rs:347 | slice-c:composer |
| tui-binding-composer-shift-end-editor | Composer: Shift+End | crates/squad-tui/src/help/bindings.rs:363 | editor |
| tui-binding-composer-shift-home-editor | Composer: Shift+Home | crates/squad-tui/src/help/bindings.rs:355 | editor |
| tui-binding-composer-shift-left-editor | Composer: Shift+Left | crates/squad-tui/src/help/bindings.rs:323 | editor |
| tui-binding-composer-shift-right-editor | Composer: Shift+Right | crates/squad-tui/src/help/bindings.rs:331 | editor |
| tui-binding-composer-shift-tab-editor | Composer: Shift+Tab | crates/squad-tui/src/help/bindings.rs:371 | slice-c:composer |
| tui-binding-composer-shift-up-editor | Composer: Shift+Up | crates/squad-tui/src/help/bindings.rs:339 | slice-c:composer |
| tui-binding-composer-up-down-editor | Composer: Up / Down | crates/squad-tui/src/help/bindings.rs:299 | editor |
| tui-binding-confirm-q-cancel | Confirm: q | crates/squad-tui/src/help/bindings.rs:443 | slice-c:confirm-q |
| tui-binding-contest-report-enter-help | Enter on a focused generic contest report opens its help and returns | crates/squad-tui/src/app.rs:1320 | slice-c:report-tournament |
| tui-binding-debug-q-escape | Debug: q | crates/squad-tui/src/help/bindings.rs:419 | slice-c:room-help |
| tui-binding-freequota-b-escape | FreeQuota: b | crates/squad-tui/src/help/bindings.rs:571 | GAP |
| tui-binding-freequota-c-confirm | FreeQuota: c | crates/squad-tui/src/help/bindings.rs:587 | GAP |
| tui-binding-freequota-p-menuchoice | FreeQuota: p | crates/squad-tui/src/help/bindings.rs:579 | GAP |
| tui-binding-freequota-q-cancel | FreeQuota: q | crates/squad-tui/src/help/bindings.rs:595 | GAP |
| tui-binding-global-alt-down-historynext | Alt+Down: Recall next submitted input | crates/squad-tui/src/help/bindings.rs:248 | editor |
| tui-binding-global-alt-up-historyprevious | Alt+Up: Recall previous submitted input | crates/squad-tui/src/help/bindings.rs:241 | editor |
| tui-binding-global-ctrl-c-quit | Ctrl+C: Cancel work or pending plan; otherwise quit (draft: confirm) | crates/squad-tui/src/help/bindings.rs:204 | pty:guided_pty::keyboard_contract_root_exits_restore_terminal |
| tui-binding-global-ctrl-e-lineend | Ctrl+E: Go to end of line | crates/squad-tui/src/help/bindings.rs:276 | editor |
| tui-binding-global-ctrl-f-search | Ctrl+F: Search | crates/squad-tui/src/help/bindings.rs:202 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-binding-global-ctrl-g-guidance | Ctrl+G: Toggle expert / guided menus | crates/squad-tui/src/help/bindings.rs:150 | navigation |
| tui-binding-global-ctrl-k-killline | Ctrl+K: Delete to end of line | crates/squad-tui/src/help/bindings.rs:269 | editor |
| tui-binding-global-ctrl-l-redraw | Ctrl+L: Clear and repaint the screen | crates/squad-tui/src/help/bindings.rs:164 | slice-c:redraw |
| tui-binding-global-ctrl-p-palette | Ctrl+P: commands | crates/squad-tui/src/help/bindings.rs:157 | navigation |
| tui-binding-global-ctrl-u-clearline | Ctrl+U: Clear to line start | crates/squad-tui/src/help/bindings.rs:221 | editor |
| tui-binding-global-ctrl-w-deleteword | Ctrl+W: Delete previous word | crates/squad-tui/src/help/bindings.rs:262 | editor |
| tui-binding-global-ctrl-y-copy | Ctrl+Y: Copy | crates/squad-tui/src/help/bindings.rs:203 | slice-c:actions |
| tui-binding-global-ctrl-z-suspend | Ctrl+Z: Suspend unavailable: notice explains Ctrl+C to quit | crates/squad-tui/src/help/bindings.rs:171 | editor |
| tui-binding-global-down-down | Down: Next | crates/squad-tui/src/help/bindings.rs:212 | themes |
| tui-binding-global-end-end | End: Return live | crates/squad-tui/src/help/bindings.rs:201 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-binding-global-enter-enter | Enter: Open / submit | crates/squad-tui/src/help/bindings.rs:213 | mode:tournament |
| tui-binding-global-esc-escape | Esc: Dismiss overlays first; then Esc twice within 2s stops a contest; guided input: back | crates/squad-tui/src/help/bindings.rs:180 | mode:tournament |
| tui-binding-global-f1-help | F1: Help | crates/squad-tui/src/help/bindings.rs:178 | mode:tournament |
| tui-binding-global-f12-debug | F12: Diagnostics | crates/squad-tui/src/help/bindings.rs:198 | slice-c:room-help |
| tui-binding-global-f5-grid | F5: Grid | crates/squad-tui/src/help/bindings.rs:196 | slice-c:grid-collapse |
| tui-binding-global-f6-focus | F6: Focus | crates/squad-tui/src/help/bindings.rs:187 | editor |
| tui-binding-global-f7-detail | F7: Details | crates/squad-tui/src/help/bindings.rs:195 | slice-c:details |
| tui-binding-global-f8-participants | F8: Models: identity and usage | crates/squad-tui/src/help/bindings.rs:188 | slice-c:room-help |
| tui-binding-global-f9-trace | F9: Trace claim | crates/squad-tui/src/help/bindings.rs:197 | slice-c:report-trace |
| tui-binding-global-n-cancel | n: Cancel plan | crates/squad-tui/src/help/bindings.rs:240 | slice-c:confirm-n |
| tui-binding-global-pgdn-pagedown | PgDn: Page down | crates/squad-tui/src/help/bindings.rs:200 | slice-c:transcript-controls |
| tui-binding-global-pgup-pageup | PgUp: Page up | crates/squad-tui/src/help/bindings.rs:199 | slice-c:transcript-controls |
| tui-binding-global-r-regenerate | r: Regenerate reply | crates/squad-tui/src/help/bindings.rs:231 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-binding-global-shift-enter-searchprevious | Shift+Enter: Previous search match; newline in the composer (Kitty) | crates/squad-tui/src/help/bindings.rs:255 | slice-c:transcript-controls |
| tui-binding-global-space-select | Space: Select reply | crates/squad-tui/src/help/bindings.rs:229 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-binding-global-t-retry | t: Retry reply | crates/squad-tui/src/help/bindings.rs:230 | slice-c:retry-reply |
| tui-binding-global-tab-complete | Tab: Complete | crates/squad-tui/src/help/bindings.rs:228 | slice-c:composer |
| tui-binding-global-u002f-filter | /: Help reader: filter topics; composer: start a slash command | crates/squad-tui/src/help/bindings.rs:214 | slice-c:help-controls |
| tui-binding-global-u003f-help | ?: Help | crates/squad-tui/src/help/bindings.rs:179 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-binding-global-up-up | Up: Previous | crates/squad-tui/src/help/bindings.rs:211 | themes |
| tui-binding-global-x-stop | x: Stop reply | crates/squad-tui/src/help/bindings.rs:238 | slice-c:stop-reply |
| tui-binding-global-y-confirm | y: Confirm plan | crates/squad-tui/src/help/bindings.rs:239 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-binding-guidedmenus-0-setup | GuidedMenus: 0 | crates/squad-tui/src/help/bindings.rs:142 | slice-c:guided |
| tui-binding-guidedmenus-u0024-setup | GuidedMenus: $ | crates/squad-tui/src/help/bindings.rs:70 | slice-c:guided |
| tui-binding-guidedmenus-u0040-setup | GuidedMenus: @ | crates/squad-tui/src/help/bindings.rs:78 | slice-c:guided-member |
| tui-binding-guidedmenus-w-menuchoice | GuidedMenus: w | crates/squad-tui/src/help/bindings.rs:523 | slice-c:reader |
| tui-binding-modelpicker-e-setup | ModelPicker: e | crates/squad-tui/src/help/bindings.rs:94 | slice-c:setup-picker |
| tui-binding-modelpicker-f-setup | ModelPicker: f | crates/squad-tui/src/help/bindings.rs:102 | slice-c:setup-picker |
| tui-binding-modelpicker-j-setup | ModelPicker: j | crates/squad-tui/src/help/bindings.rs:126 | slice-c:setup-picker |
| tui-binding-modelpicker-k-setup | ModelPicker: k | crates/squad-tui/src/help/bindings.rs:134 | slice-c:setup-picker |
| tui-binding-modelpicker-s-setup | ModelPicker: s | crates/squad-tui/src/help/bindings.rs:118 | slice-c:include-shaky |
| tui-binding-modelpicker-u-setup | ModelPicker: u | crates/squad-tui/src/help/bindings.rs:110 | slice-c:use-ready |
| tui-binding-participants-q-escape | Participants: q | crates/squad-tui/src/help/bindings.rs:411 | slice-c:room-help |
| tui-binding-resultreader-d-resultdetails | ResultReader: d | crates/squad-tui/src/help/bindings.rs:531 | slice-c:reader |
| tui-binding-resultreader-end-end | ResultReader: End | crates/squad-tui/src/help/bindings.rs:555 | slice-c:reader |
| tui-binding-resultreader-g-end | ResultReader: G | crates/squad-tui/src/help/bindings.rs:563 | slice-c:reader |
| tui-binding-resultreader-g-up | ResultReader: g | crates/squad-tui/src/help/bindings.rs:547 | slice-c:reader |
| tui-binding-resultreader-home-up | ResultReader: Home | crates/squad-tui/src/help/bindings.rs:539 | slice-c:reader |
| tui-binding-scanconsent-a-confirm | ScanConsent: a | crates/squad-tui/src/help/bindings.rs:515 | slice-c:setup-picker |
| tui-binding-scanconsent-f-select | ScanConsent: f | crates/squad-tui/src/help/bindings.rs:507 | slice-c:setup-scan-free |
| tui-binding-settings-q-escape | Settings: q | crates/squad-tui/src/help/bindings.rs:427 | slice-c:room-help |
| tui-binding-streaming-enter-stop | Enter opens Actions; Enter Stop cancels a focused in-flight member reply | crates/squad-tui/src/app.rs:1320 | slice-c:stop-reply-enter |
| tui-binding-transcript-q-quit | Transcript: q | crates/squad-tui/src/help/bindings.rs:451 | slice-c:transcript-quit |
| tui-binding-wizardkey-alt-o-setup | WizardKey: Alt+o | crates/squad-tui/src/help/bindings.rs:86 | slice-c:open-key-page |
| tui-cancel-mid-run | Cancel active work and complete retry | crates/squad-tui/src/now_what.rs:20 | pty:keyboard_contract_interrupt_retains_completed_sibling_output |
| tui-canonical-transcript | Commands, quotes, recall, search, regeneration, export, stop and recovery | crates/squad-cli/tests/support/canonical_pty_audit.rs:120 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-chain-free | Enter-only free chain through saved PRD and reader | crates/squad-tui/src/plan_chain.rs:28 | kit:chaos-chain |
| tui-chain-prd-budget | Enter-only paid chain with insufficient PRD budget recovers | crates/squad-tui/src/followup_recovery.rs:423 | pty:guided_pty::resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop |
| tui-chain-resume-attack | Quit and resume guided chain at attack | crates/squad-tui/src/plan_chain.rs:28 | slice-d:chain-resumes |
| tui-chain-resume-nancy | Quit and resume guided chain at nancy | crates/squad-tui/src/plan_chain.rs:28 | pty:guided_pty::resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop |
| tui-chain-resume-patch | Quit and resume guided chain at patch | crates/squad-tui/src/plan_chain.rs:28 | slice-d:chain-resumes |
| tui-chain-resume-prd | Quit and resume guided chain at prd | crates/squad-tui/src/plan_chain.rs:28 | pty:guided_pty::guided_and_expert_pty_short_prd_path_survives_quit_and_resume |
| tui-chain-resume-tournament | Quit and resume guided chain at tournament | crates/squad-tui/src/plan_chain.rs:28 | slice-d:chain-resumes |
| tui-chain-small-context | Enter-only paid small-context chain recovers | crates/squad-tui/src/followup_recovery.rs:423 | pty:guided_pty::enter_only_paid_small_context_chaos_chain_saves_prd |
| tui-command-controls | Typed /help, /who, /set, /regen and /clear with rendered/durable effects | scripts/e2e/tui.py:277 | commands |
| tui-cost-cap-single-statement | Capped follow-up states likely/uncapped/cap/partial risk once; Enter defaults Back above the confirmation limit | crates/squad-tui/src/app.rs:891 | slice-d:capped-cost-statement |
| tui-editor-controls | Composer editing, multiline input, history, focus and suspend notice | scripts/e2e/tui.py:316 | editor |
| tui-failure-cancel | Tournament cancel failure → healthy retry → saved result and reader | scripts/e2e/tui.py:105 | failure:cancel |
| tui-failure-network | Tournament network failure → healthy retry → saved result and reader | scripts/e2e/tui.py:105 | failure:network |
| tui-failure-rate | Tournament rate failure → healthy retry → saved result and reader | scripts/e2e/tui.py:105 | failure:rate |
| tui-guided-expert | Ctrl+G persists expert/guided preference | crates/squad-tui/src/guided.rs:254 | navigation |
| tui-help-account-credits | Help topic account-credits opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:203 | slice-c:startup-credits |
| tui-help-actions | Help topic actions opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:96 | slice-c:actions |
| tui-help-admission-wait | Help topic admission-wait opens and returns to origin | crates/squad-tui/src/help/content/room.rs:247 | slice-c:admission-wait |
| tui-help-bass-ackwards-prd | Help topic bass_ackwards_prd opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:612 | mode:bass_ackwards_prd |
| tui-help-blow-it-up | Help topic blow_it_up opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:371 | mode:blow_it_up |
| tui-help-case | Help topic case opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:111 | slice-c:case-card |
| tui-help-catalog-wait | Help topic catalog-wait opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:183 | slice-c:catalog-wait |
| tui-help-census | Help topic census opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:105 | mode:census |
| tui-help-censusreport | Help topic censusreport opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:134 | slice-c:report-census |
| tui-help-chain-recovery | Help topic chain-recovery opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:178 | GAP |
| tui-help-commands | Help topic commands opens and returns to origin | crates/squad-tui/src/help/content/room.rs:183 | slice-c:help-controls |
| tui-help-composer | Help topic composer opens and returns to origin | crates/squad-tui/src/help/content/room.rs:4 | slice-c:room-help |
| tui-help-confirm | Help topic confirm opens and returns to origin | crates/squad-tui/src/help/content/room.rs:75 | slice-c:confirm-n |
| tui-help-contest-readiness | Help topic contest-readiness opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:223 | slice-c:readiness |
| tui-help-crosscheck | Help topic crosscheck opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:138 | mode:crosscheck |
| tui-help-crosscheckreport | Help topic crosscheckreport opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:160 | slice-c:report-crosscheck |
| tui-help-debate | Help topic debate opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:4 | mode:debate |
| tui-help-debate-members | Help topic debate-members opens and returns to origin | crates/squad-tui/src/help/content/debate_members.rs:4 | GAP |
| tui-help-debug | Help topic debug opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:477 | mode:debug |
| tui-help-debug-panel | Help topic debug-panel opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:22 | slice-c:room-help |
| tui-help-decide | Help topic decide opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:305 | mode:decide |
| tui-help-detail | Help topic detail opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:46 | slice-c:report-survey |
| tui-help-error | Help topic error opens and returns to origin | crates/squad-tui/src/help/content/errors.rs:4 | slice-c:error |
| tui-help-exportpath | Help topic exportpath opens and returns to origin | crates/squad-tui/src/help/content/room.rs:129 | slice-c:export |
| tui-help-followup-approval | Help topic followup-approval opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:149 | slice-c:reader |
| tui-help-forecast | Help topic forecast opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:272 | mode:forecast |
| tui-help-forge | Help topic forge opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:239 | mode:forge |
| tui-help-free-quota | Help topic free-quota opens and returns to origin | crates/squad-tui/src/help/content/room.rs:363 | GAP |
| tui-help-grid | Help topic grid opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:34 | slice-c:report-crosscheck |
| tui-help-grill | Help topic grill opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:37 | mode:grill |
| tui-help-guided-break | Help topic guided-break opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:48 | slice-c:guided |
| tui-help-guided-build | Help topic guided-build opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:28 | slice-c:guided |
| tui-help-guided-material | Help topic guided-material opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:68 | slice-d:reference-help |
| tui-help-guided-menus | Help topic guided-menus opens and returns to origin | crates/squad-tui/src/help/content/room.rs:216 | slice-d:reference-help |
| tui-help-guided-offer | Help topic guided-offer opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:104 | slice-c:guided-offer |
| tui-help-guided-participants | Help topic guided-participants opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:86 | mode:tournament |
| tui-help-guided-start | Help topic guided-start opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:8 | mode:tournament |
| tui-help-humanstep | Help topic humanstep opens and returns to origin | crates/squad-tui/src/help/content/room.rs:160 | slice-c:human-step |
| tui-help-key-check | Help topic key-check opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:163 | slice-c:setup-key-check |
| tui-help-key-reference-unique | Context help and key reference contain no duplicate key/action rows; panel and transcript q keep their real actions | crates/squad-tui/src/widgets/help.rs:935 | slice-d:key-reference-unique |
| tui-help-missingkey | Help topic missingkey opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:20 | slice-d:reference-help |
| tui-help-model-scan | Help topic model-scan opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:144 | slice-c:setup-scan-free |
| tui-help-models | Help topic models opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:81 | pty:help_coverage_live_setup_topics_and_origin_roundtrip |
| tui-help-negative-nancy | Help topic negative_nancy opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:404 | mode:negative_nancy |
| tui-help-negotiate | Help topic negotiate opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:338 | mode:negotiate |
| tui-help-palette | Help topic palette opens and returns to origin | crates/squad-tui/src/help/content/palette.rs:7 | slice-c:room-help |
| tui-help-participants | Help topic participants opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:4 | slice-c:room-help |
| tui-help-patch-running | Help topic patch_running opens and returns to origin | crates/squad-tui/src/help/content/room.rs:344 | slice-c:patch-running |
| tui-help-pick | Help topic pick opens and returns to origin | crates/squad-tui/src/help/content/room.rs:148 | slice-c:pick |
| tui-help-ping | Help topic ping opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:107 | commands |
| tui-help-probe | Help topic probe opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:205 | mode:probe |
| tui-help-probereport | Help topic probereport opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:212 | slice-c:report-probe |
| tui-help-quit-confirm | Help topic quit-confirm opens and returns to origin | crates/squad-tui/src/help/content/room.rs:95 | slice-c:room-help |
| tui-help-rank | Help topic rank opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:545 | mode:rank |
| tui-help-read-result | Help topic read-result opens and returns to origin | crates/squad-tui/src/help/content/room.rs:267 | mode:tournament |
| tui-help-readback | Help topic readback opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:443 | mode:readback |
| tui-help-reply-key | Help topic reply-key opens and returns to origin | crates/squad-tui/src/help/content/reply_key.rs:4 | GAP |
| tui-help-reports | Help topic reports opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:82 | slice-c:report-tournament |
| tui-help-result-menu | Help topic result-menu opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:124 | mode:tournament |
| tui-help-retry | Help topic retry opens and returns to origin | crates/squad-tui/src/help/content/errors.rs:30 | slice-d:reference-help |
| tui-help-roomlocked | Help topic roomlocked opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:46 | slice-d:reference-help |
| tui-help-scan-approval | Help topic scan-approval opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:124 | pty:help_coverage_live_setup_topics_and_origin_roundtrip |
| tui-help-search | Help topic search opens and returns to origin | crates/squad-tui/src/help/content/room.rs:40 | slice-c:room-help |
| tui-help-session-delete | Help topic session-delete opens and returns to origin | crates/squad-tui/src/help/content/session_edits.rs:23 | GAP |
| tui-help-session-rename | Help topic session-rename opens and returns to origin | crates/squad-tui/src/help/content/session_edits.rs:4 | GAP |
| tui-help-sessions | Help topic sessions opens and returns to origin | crates/squad-tui/src/help/content/room.rs:205 | slice-c:room-help |
| tui-help-settings | Help topic settings opens and returns to origin | crates/squad-tui/src/help/content/room.rs:194 | slice-c:room-help |
| tui-help-setup-key | Help topic setup-key opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:62 | pty:help_coverage_live_setup_topics_and_origin_roundtrip |
| tui-help-startup | Help topic startup opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:4 | slice-c:startup-credits |
| tui-help-status-details | Help topic status-details opens and returns to origin | crates/squad-tui/src/help/content/room.rs:323 | slice-c:room-help |
| tui-help-survey | Help topic survey opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:172 | mode:survey |
| tui-help-surveyreport | Help topic surveyreport opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:186 | slice-c:report-survey |
| tui-help-theme-picker | Help topic theme-picker opens and returns to origin | crates/squad-tui/src/help/content/room.rs:298 | slice-c:room-help |
| tui-help-toosmall | Help topic toosmall opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:33 | slice-c:small |
| tui-help-tournament | Help topic tournament opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:71 | mode:tournament |
| tui-help-trace | Help topic trace opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:511 | mode:trace |
| tui-help-traceclaim | Help topic traceclaim opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:58 | slice-c:report-trace |
| tui-help-transcript | Help topic transcript opens and returns to origin | crates/squad-tui/src/help/content/room.rs:23 | editor |
| tui-help-tune | Help topic tune opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:578 | mode:tune |
| tui-help-typeahead | Help topic typeahead opens and returns to origin | crates/squad-tui/src/help/content/room.rs:56 | slice-c:room-help |
| tui-help-verdict | Help topic verdict opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:70 | slice-c:verdict |
| tui-hint-actions-copy | Actions: canonical Copy binding | crates/squad-tui/src/help/content/panels.rs:95 | slice-a:controls |
| tui-hint-actions-enter | Actions: canonical Enter binding | crates/squad-tui/src/help/content/panels.rs:95 | slice-a:controls |
| tui-hint-actions-select | Actions: canonical Select binding | crates/squad-tui/src/help/content/panels.rs:95 | slice-a:controls |
| tui-hint-admissionwaiting-help | AdmissionWaiting: canonical Help binding | crates/squad-tui/src/help/content/room.rs:246 | slice-a:admission |
| tui-hint-admissionwaiting-quit | Ctrl+C cancels the pending request and keeps the room open | crates/squad-tui/src/help/content/room.rs:246 | slice-a:admission |
| tui-hint-bassackwardsprd-escape | BassAckwardsPrd: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:611 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-bassackwardsprd-help | BassAckwardsPrd: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:611 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-bassackwardsprd-pagedown | BassAckwardsPrd: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:611 | slice-a:paging-bass_ackwards_prd |
| tui-hint-bassackwardsprd-pageup | BassAckwardsPrd: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:611 | slice-a:paging-bass_ackwards_prd |
| tui-hint-blowitup-escape | BlowItUp: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:370 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-blowitup-help | BlowItUp: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:370 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-blowitup-pagedown | BlowItUp: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:370 | slice-a:paging-blow_it_up |
| tui-hint-blowitup-pageup | BlowItUp: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:370 | slice-a:paging-blow_it_up |
| tui-hint-case-help | Case: canonical Help binding | crates/squad-tui/src/help/content/panels.rs:110 | slice-a:report-debate |
| tui-hint-case-pagedown | Case: canonical PageDown binding | crates/squad-tui/src/help/content/panels.rs:110 | slice-a:report-debate |
| tui-hint-catalogwait-help | CatalogWait: canonical Help binding | crates/squad-tui/src/help/content/startup.rs:182 | slice-a:catalogwait |
| tui-hint-catalogwait-quit | CatalogWait: canonical Quit binding | crates/squad-tui/src/help/content/startup.rs:182 | slice-a:catalogwait |
| tui-hint-census-escape | Census: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:104 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-census-help | Census: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:104 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-census-pagedown | Census: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:104 | slice-a:paging-census |
| tui-hint-census-pageup | Census: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:104 | slice-a:paging-census |
| tui-hint-censusreport-help | CensusReport: canonical Help binding | crates/squad-tui/src/help/content/panels.rs:133 | slice-a:report-census |
| tui-hint-censusreport-pagedown | CensusReport: canonical PageDown binding | crates/squad-tui/src/help/content/panels.rs:133 | slice-a:report-census |
| tui-hint-commands-ctrl-c | Commands: Ctrl+C | crates/squad-tui/src/help/content/room.rs:182 | slice-d:overlay-quits |
| tui-hint-commands-f1 | Commands: F1 | crates/squad-tui/src/help/content/room.rs:182 | slice-d:overlay-quits |
| tui-hint-composer-clearline | Composer: canonical ClearLine binding | crates/squad-tui/src/help/content/room.rs:3 | editor |
| tui-hint-composer-complete | Composer: canonical Complete binding | crates/squad-tui/src/help/content/room.rs:3 | slice-a:controls |
| tui-hint-composer-enter | Composer: canonical Enter binding | crates/squad-tui/src/help/content/room.rs:3 | editor |
| tui-hint-composer-focus | Composer: canonical Focus binding | crates/squad-tui/src/help/content/room.rs:3 | editor |
| tui-hint-composer-help | Composer: canonical Help binding | crates/squad-tui/src/help/content/room.rs:3 | editor |
| tui-hint-confirm-cancel | Confirm: canonical Cancel binding | crates/squad-tui/src/help/content/room.rs:74 | slice-a:confirm |
| tui-hint-confirm-confirm | Confirm: canonical Confirm binding | crates/squad-tui/src/help/content/room.rs:74 | slice-a:confirm |
| tui-hint-confirm-escape | Confirm: canonical Escape binding | crates/squad-tui/src/help/content/room.rs:74 | slice-a:confirm |
| tui-hint-creditslink-ctrl-c | Ctrl+C: Exit | crates/squad-tui/src/help/content/startup.rs:202 | slice-a:credits |
| tui-hint-creditslink-enter | Enter: Back to recovery options | crates/squad-tui/src/help/content/startup.rs:202 | slice-a:credits |
| tui-hint-creditslink-esc | Esc: Back to recovery options | crates/squad-tui/src/help/content/startup.rs:202 | slice-a:credits |
| tui-hint-creditslink-f1 | F1: Help | crates/squad-tui/src/help/content/startup.rs:202 | slice-a:credits |
| tui-hint-creditslink-q | q: Back to recovery options | crates/squad-tui/src/help/content/startup.rs:202 | slice-a:credits |
| tui-hint-crosscheck-escape | Crosscheck: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:137 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-crosscheck-help | Crosscheck: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:137 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-crosscheck-pagedown | Crosscheck: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:137 | slice-a:paging-crosscheck |
| tui-hint-crosscheck-pageup | Crosscheck: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:137 | slice-a:paging-crosscheck |
| tui-hint-crosscheckreport-help | CrosscheckReport: canonical Help binding | crates/squad-tui/src/help/content/panels.rs:159 | slice-a:report-crosscheck |
| tui-hint-crosscheckreport-pagedown | CrosscheckReport: canonical PageDown binding | crates/squad-tui/src/help/content/panels.rs:159 | slice-a:report-crosscheck |
| tui-hint-debate-escape | Debate: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:3 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-debate-help | Debate: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:3 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-debate-pagedown | Debate: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:3 | slice-a:paging-debate |
| tui-hint-debate-pageup | Debate: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:3 | slice-a:paging-debate |
| tui-hint-debatemembers-down | Down: Next row | crates/squad-tui/src/help/content/debate_members.rs:3 | GAP |
| tui-hint-debatemembers-enter | Enter: Choose this row; review requires exactly two selected members | crates/squad-tui/src/help/content/debate_members.rs:3 | GAP |
| tui-hint-debatemembers-esc | Esc: Back; keep the original draft | crates/squad-tui/src/help/content/debate_members.rs:3 | GAP |
| tui-hint-debatemembers-f1 | F1: Help | crates/squad-tui/src/help/content/debate_members.rs:3 | GAP |
| tui-hint-debatemembers-space | Space: Check or uncheck this member | crates/squad-tui/src/help/content/debate_members.rs:3 | GAP |
| tui-hint-debatemembers-up | Up: Previous row | crates/squad-tui/src/help/content/debate_members.rs:3 | GAP |
| tui-hint-debug-debug | Debug: canonical Debug binding | crates/squad-tui/src/help/content/panels.rs:21 | slice-a:controls |
| tui-hint-debugging-escape | Debugging: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:476 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-debugging-help | Debugging: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:476 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-debugging-pagedown | Debugging: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:476 | slice-a:paging-debug |
| tui-hint-debugging-pageup | Debugging: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:476 | slice-a:paging-debug |
| tui-hint-decide-escape | Decide: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:304 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-decide-help | Decide: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:304 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-decide-pagedown | Decide: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:304 | slice-a:paging-decide |
| tui-hint-decide-pageup | Decide: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:304 | slice-a:paging-decide |
| tui-hint-detail-detail | Detail: canonical Detail binding | crates/squad-tui/src/help/content/panels.rs:45 | slice-a:detail |
| tui-hint-error-escape | Error: canonical Escape binding | crates/squad-tui/src/help/content/errors.rs:3 | slice-a:error |
| tui-hint-error-focus | Error: canonical Focus binding | crates/squad-tui/src/help/content/errors.rs:3 | slice-a:error |
| tui-hint-error-help | Error: canonical Help binding | crates/squad-tui/src/help/content/errors.rs:3 | slice-a:error |
| tui-hint-exportpath-enter | ExportPath: canonical Enter binding | crates/squad-tui/src/help/content/room.rs:128 | slice-a:controls |
| tui-hint-exportpath-escape | ExportPath: canonical Escape binding | crates/squad-tui/src/help/content/room.rs:128 | slice-a:controls |
| tui-hint-followupconfirm-ctrl-c | Ctrl+C: Cancel work or plan; otherwise quit (draft: confirm) | crates/squad-tui/src/help/content/guided.rs:148 | slice-a:followup-C-c |
| tui-hint-followupconfirm-down | Down: Next choice | crates/squad-tui/src/help/content/guided.rs:148 | slice-a:followup-Enter |
| tui-hint-followupconfirm-enter | Enter: Ready quote within limit: highlighted choice; above limit: back | crates/squad-tui/src/help/content/guided.rs:148 | slice-a:followup-Enter |
| tui-hint-followupconfirm-esc | Esc: Back to the result | crates/squad-tui/src/help/content/guided.rs:148 | slice-a:followup-Enter |
| tui-hint-followupconfirm-f1 | F1: Help | crates/squad-tui/src/help/content/guided.rs:148 | slice-a:followup-Enter |
| tui-hint-followupconfirm-q | q: Back to the result | crates/squad-tui/src/help/content/guided.rs:148 | slice-a:followup-Enter |
| tui-hint-followupconfirm-up | Up: Previous choice | crates/squad-tui/src/help/content/guided.rs:148 | slice-a:followup-Enter |
| tui-hint-followupconfirm-y | y: Run only after the price is ready | crates/squad-tui/src/help/content/guided.rs:148 | slice-a:followup-y |
| tui-hint-forecast-escape | Forecast: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:271 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-forecast-help | Forecast: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:271 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-forecast-pagedown | Forecast: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:271 | slice-a:paging-forecast |
| tui-hint-forecast-pageup | Forecast: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:271 | slice-a:paging-forecast |
| tui-hint-forge-escape | Forge: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:238 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-forge-help | Forge: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:238 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-forge-pagedown | Forge: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:238 | slice-a:paging-forge |
| tui-hint-forge-pageup | Forge: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:238 | slice-a:paging-forge |
| tui-hint-freequota-b | b: Back to the room, saved result and recovery; quota stays in force | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-c | c: Approve only the exact displayed paid quote after reading every page | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-ctrl-c | Ctrl+C: Quit when idle; cancel active work first and keep the room open | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-down | Down: Scroll the quote down | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-end | End: End of quote; skipped pages still need reading | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-enter | Enter: When idle: exit now; wait and resume the saved session later | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-esc | Esc: Close help; on the quota screen stay without quitting | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-f1 | F1: Open or close quota help | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-home | Home: Start of quote | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-p | p: Review paid switching; requests a quote without approval | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-pgdn | PgDn: Read the next quote page | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-pgup | PgUp: Read the previous quote page | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-q | q: Quit when idle; cancel active work first and keep the room open | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-freequota-up | Up: Scroll the quote up | crates/squad-tui/src/help/content/room.rs:362 | GAP |
| tui-hint-grid-grid | Grid: canonical Grid binding | crates/squad-tui/src/help/content/panels.rs:33 | slice-a:grid |
| tui-hint-grill-escape | Grill: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:36 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-grill-help | Grill: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:36 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-grill-pagedown | Grill: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:36 | slice-a:paging-grill |
| tui-hint-grill-pageup | Grill: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:36 | slice-a:paging-grill |
| tui-hint-guidedmenus-ctrl-c | Ctrl+C: Cancel work or plan; otherwise quit (draft: confirm) | crates/squad-tui/src/help/content/room.rs:215 | pty:guided_pty::keyboard_contract_root_exits_restore_terminal |
| tui-hint-guidedmenus-ctrl-g | Ctrl+G: Toggle expert mode | crates/squad-tui/src/help/content/room.rs:215 | navigation |
| tui-hint-guidedmenus-enter | Enter: Choose / next / start | crates/squad-tui/src/help/content/room.rs:215 | mode:tournament |
| tui-hint-guidedmenus-esc | Esc: Back / plain chat | crates/squad-tui/src/help/content/room.rs:215 | pty:guided_pty::guided_pty_back_escape_expert_and_saved_offer |
| tui-hint-guidedmenus-f1 | F1: Open help | crates/squad-tui/src/help/content/room.rs:215 | mode:tournament |
| tui-hint-guidedmenus-q | q: Root: quit (draft: confirm); submenu: back | crates/squad-tui/src/help/content/room.rs:215 | pty:guided_pty::keyboard_contract_root_exits_restore_terminal |
| tui-hint-guidedmenus-tab | Tab: Result action menu: expand compact options | crates/squad-tui/src/help/content/room.rs:215 | pty:guided_pty::guided_and_expert_pty_short_prd_path_survives_quit_and_resume |
| tui-hint-guidedmenus-u003f | ?: Help outside text fields | crates/squad-tui/src/help/content/room.rs:215 | pty:guided_pty::keyboard_contract_root_exits_restore_terminal |
| tui-hint-humanstep-help | HumanStep: canonical Help binding | crates/squad-tui/src/help/content/room.rs:159 | slice-a:human |
| tui-hint-keycheck-help | KeyCheck: canonical Help binding | crates/squad-tui/src/help/content/startup.rs:162 | slice-a:keycheck |
| tui-hint-keycheck-quit | KeyCheck: canonical Quit binding | crates/squad-tui/src/help/content/startup.rs:162 | slice-a:keycheck |
| tui-hint-missingkey-help | MissingKey: canonical Help binding | crates/squad-tui/src/help/content/startup.rs:19 | slice-d:reference-help |
| tui-hint-missingkey-quit | MissingKey: canonical Quit binding | crates/squad-tui/src/help/content/startup.rs:19 | slice-d:reference-help |
| tui-hint-modelcheck-help | ModelCheck: canonical Help binding | crates/squad-tui/src/help/content/startup.rs:106 | commands |
| tui-hint-modelcheck-quit | ModelCheck: canonical Quit binding | crates/squad-tui/src/help/content/startup.rs:106 | slice-a:modelcheck |
| tui-hint-modelpicker-help | ModelPicker: canonical Help binding | crates/squad-tui/src/help/content/startup.rs:80 | pty:help_coverage_live_setup_topics_and_origin_roundtrip |
| tui-hint-modelpicker-quit | ModelPicker: canonical Quit binding | crates/squad-tui/src/help/content/startup.rs:80 | pty:help_coverage_live_setup_topics_and_origin_roundtrip |
| tui-hint-modelscan-help | ModelScan: canonical Help binding | crates/squad-tui/src/help/content/startup.rs:143 | slice-a:modelscan |
| tui-hint-modelscan-quit | ModelScan: canonical Quit binding | crates/squad-tui/src/help/content/startup.rs:143 | slice-a:modelscan |
| tui-hint-negativenancy-escape | NegativeNancy: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:403 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-negativenancy-help | NegativeNancy: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:403 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-negativenancy-pagedown | NegativeNancy: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:403 | slice-b:paging-negative_nancy |
| tui-hint-negativenancy-pageup | NegativeNancy: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:403 | slice-b:paging-negative_nancy |
| tui-hint-negotiate-escape | Negotiate: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:337 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-negotiate-help | Negotiate: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:337 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-negotiate-pagedown | Negotiate: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:337 | slice-b:paging-negotiate |
| tui-hint-negotiate-pageup | Negotiate: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:337 | slice-b:paging-negotiate |
| tui-hint-palette-backspace | Backspace: Remove the last filter character | crates/squad-tui/src/help/content/palette.rs:6 | GAP |
| tui-hint-participants-down | Participants: canonical Down binding | crates/squad-tui/src/help/content/panels.rs:3 | slice-b:participants |
| tui-hint-participants-participants | Participants: canonical Participants binding | crates/squad-tui/src/help/content/panels.rs:3 | slice-b:participants |
| tui-hint-participants-up | Participants: canonical Up binding | crates/squad-tui/src/help/content/panels.rs:3 | slice-b:participants |
| tui-hint-patchrunning-ctrl-c | Ctrl+C: Cancel active work | crates/squad-tui/src/help/content/room.rs:343 | slice-b:patch-interrupt |
| tui-hint-patchrunning-enter | Enter: Empty composer: keep waiting; text: submit | crates/squad-tui/src/help/content/room.rs:343 | slice-b:patch |
| tui-hint-patchrunning-esc | Esc: Dismiss overlays first, then stop active reply | crates/squad-tui/src/help/content/room.rs:343 | slice-b:patch |
| tui-hint-patchrunning-f1 | F1: Help | crates/squad-tui/src/help/content/room.rs:343 | slice-b:patch |
| tui-hint-pick-help | Pick: canonical Help binding | crates/squad-tui/src/help/content/room.rs:147 | slice-b:pick |
| tui-hint-probe-escape | Probe: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:204 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-probe-help | Probe: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:204 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-probe-pagedown | Probe: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:204 | slice-b:paging-probe |
| tui-hint-probe-pageup | Probe: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:204 | slice-b:paging-probe |
| tui-hint-probereport-help | ProbeReport: canonical Help binding | crates/squad-tui/src/help/content/panels.rs:211 | slice-b:paging-probe |
| tui-hint-probereport-pagedown | ProbeReport: canonical PageDown binding | crates/squad-tui/src/help/content/panels.rs:211 | slice-b:paging-probe |
| tui-hint-quitconfirm-cancel | QuitConfirm: canonical Cancel binding | crates/squad-tui/src/help/content/room.rs:94 | slice-b:quit-cancel |
| tui-hint-quitconfirm-confirm | QuitConfirm: canonical Confirm binding | crates/squad-tui/src/help/content/room.rs:94 | pty:guided_pty::keyboard_contract_root_exits_restore_terminal |
| tui-hint-quitconfirm-enter | QuitConfirm: canonical Enter binding | crates/squad-tui/src/help/content/room.rs:94 | pty:guided_pty::keyboard_contract_root_exits_restore_terminal |
| tui-hint-quitconfirm-escape | QuitConfirm: canonical Escape binding | crates/squad-tui/src/help/content/room.rs:94 | slice-b:quit-cancel |
| tui-hint-quitconfirm-help | QuitConfirm: canonical Help binding | crates/squad-tui/src/help/content/room.rs:94 | pty:keyboard_contract_setup_root_routes_and_terminal_restoration |
| tui-hint-rank-escape | Rank: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:544 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-rank-help | Rank: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:544 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-rank-pagedown | Rank: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:544 | slice-b:paging-rank |
| tui-hint-rank-pageup | Rank: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:544 | slice-b:paging-rank |
| tui-hint-readback-escape | Readback: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:442 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-readback-help | Readback: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:442 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-readback-pagedown | Readback: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:442 | slice-b:paging-readback |
| tui-hint-readback-pageup | Readback: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:442 | slice-b:paging-readback |
| tui-hint-readinessgate-ctrl-c | Ctrl+C: Cancel work or plan; otherwise quit (draft: confirm) | crates/squad-tui/src/help/content/startup.rs:222 | slice-b:readiness-exit |
| tui-hint-readinessgate-down | Down: Next choice | crates/squad-tui/src/help/content/startup.rs:222 | slice-b:readiness |
| tui-hint-readinessgate-enter | Enter: Choose the highlighted option | crates/squad-tui/src/help/content/startup.rs:222 | slice-b:readiness |
| tui-hint-readinessgate-esc | Esc: Cancel this contest request | crates/squad-tui/src/help/content/startup.rs:222 | slice-b:readiness |
| tui-hint-readinessgate-f1 | F1: Help | crates/squad-tui/src/help/content/startup.rs:222 | slice-b:readiness |
| tui-hint-readinessgate-up | Up: Previous choice | crates/squad-tui/src/help/content/startup.rs:222 | slice-b:readiness |
| tui-hint-replykey-alt-o | Alt+o: Open the key page | crates/squad-tui/src/help/content/reply_key.rs:3 | GAP |
| tui-hint-replykey-backspace | Backspace: Remove a character | crates/squad-tui/src/help/content/reply_key.rs:3 | GAP |
| tui-hint-replykey-enter | Enter: Check replacement key (recommended) | crates/squad-tui/src/help/content/reply_key.rs:3 | GAP |
| tui-hint-replykey-esc | Esc: Back to the failed reply | crates/squad-tui/src/help/content/reply_key.rs:3 | GAP |
| tui-hint-replykey-f1 | F1: Help | crates/squad-tui/src/help/content/reply_key.rs:3 | GAP |
| tui-hint-reports-pagedown | Reports: canonical PageDown binding | crates/squad-tui/src/help/content/panels.rs:81 | slice-b:paging-probe |
| tui-hint-reports-pageup | Reports: canonical PageUp binding | crates/squad-tui/src/help/content/panels.rs:81 | slice-b:paging-probe |
| tui-hint-reports-search | Reports: canonical Search binding | crates/squad-tui/src/help/content/panels.rs:81 | slice-b:paging-probe |
| tui-hint-resultreader-ctrl-c | Ctrl+C: Cancel work or plan; otherwise quit (draft: confirm) | crates/squad-tui/src/help/content/room.rs:266 | slice-b:exit-reader |
| tui-hint-resultreader-down | Down: Read later lines | crates/squad-tui/src/help/content/room.rs:266 | reader-controls |
| tui-hint-resultreader-end | End: End of document (also G) | crates/squad-tui/src/help/content/room.rs:266 | reader-controls |
| tui-hint-resultreader-esc | Esc: Details: back to result; result: back to options | crates/squad-tui/src/help/content/room.rs:266 | mode:tournament |
| tui-hint-resultreader-f1 | F1: Help | crates/squad-tui/src/help/content/room.rs:266 | mode:tournament |
| tui-hint-resultreader-g | G: End of document | crates/squad-tui/src/help/content/room.rs:266 | reader-controls |
| tui-hint-resultreader-home | Home: Start of document (also g) | crates/squad-tui/src/help/content/room.rs:266 | reader-controls |
| tui-hint-resultreader-pgdn | PgDn: Read the next page | crates/squad-tui/src/help/content/room.rs:266 | reader-controls |
| tui-hint-resultreader-pgup | PgUp: Read the previous page | crates/squad-tui/src/help/content/room.rs:266 | reader-controls |
| tui-hint-resultreader-resultdetails | ResultReader: canonical ResultDetails binding | crates/squad-tui/src/help/content/room.rs:266 | reader-controls |
| tui-hint-resultreader-up | Up: Read earlier lines | crates/squad-tui/src/help/content/room.rs:266 | reader-controls |
| tui-hint-retry-down | Retry: canonical Down binding | crates/squad-tui/src/help/content/errors.rs:29 | slice-b:retry |
| tui-hint-retry-focus | Retry: canonical Focus binding | crates/squad-tui/src/help/content/errors.rs:29 | slice-b:retry |
| tui-hint-retry-retry | Retry: canonical Retry binding | crates/squad-tui/src/help/content/errors.rs:29 | slice-b:retry |
| tui-hint-retry-up | Retry: canonical Up binding | crates/squad-tui/src/help/content/errors.rs:29 | slice-b:retry |
| tui-hint-roomlocked-quit | RoomLocked: canonical Quit binding | crates/squad-tui/src/help/content/startup.rs:45 | slice-d:reference-help |
| tui-hint-scanconsent-a | a: Approve paid checks | crates/squad-tui/src/help/content/startup.rs:123 | slice-b:scan-paid |
| tui-hint-scanconsent-esc | Esc: Back to key | crates/squad-tui/src/help/content/startup.rs:123 | slice-b:scan-paid |
| tui-hint-scanconsent-f | f: Scan free models | crates/squad-tui/src/help/content/startup.rs:123 | slice-b:scan-free |
| tui-hint-scanconsent-q | q: Back to key | crates/squad-tui/src/help/content/startup.rs:123 | slice-b:scan-paid |
| tui-hint-scanconsent-u003f | ?: Help | crates/squad-tui/src/help/content/startup.rs:123 | slice-b:scan-paid |
| tui-hint-search-down | Search: canonical Down binding | crates/squad-tui/src/help/content/room.rs:39 | slice-b:search |
| tui-hint-search-enter | Search: canonical Enter binding | crates/squad-tui/src/help/content/room.rs:39 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-hint-search-escape | Search: canonical Escape binding | crates/squad-tui/src/help/content/room.rs:39 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-hint-search-search | Search: canonical Search binding | crates/squad-tui/src/help/content/room.rs:39 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-hint-search-up | Search: canonical Up binding | crates/squad-tui/src/help/content/room.rs:39 | slice-b:search |
| tui-hint-sessiondelete-down | Down: Next labelled action | crates/squad-tui/src/help/content/session_edits.rs:22 | GAP |
| tui-hint-sessiondelete-enter | Enter: Choose selected action; Keep (recommended) | crates/squad-tui/src/help/content/session_edits.rs:22 | GAP |
| tui-hint-sessiondelete-esc | Esc: Back; keep session | crates/squad-tui/src/help/content/session_edits.rs:22 | GAP |
| tui-hint-sessiondelete-up | Up: Previous labelled action | crates/squad-tui/src/help/content/session_edits.rs:22 | GAP |
| tui-hint-sessionrename-backspace | Backspace: Remove previous character | crates/squad-tui/src/help/content/session_edits.rs:3 | GAP |
| tui-hint-sessionrename-delete | Delete: Remove next character | crates/squad-tui/src/help/content/session_edits.rs:3 | GAP |
| tui-hint-sessionrename-end | End: End of name | crates/squad-tui/src/help/content/session_edits.rs:3 | GAP |
| tui-hint-sessionrename-enter | Enter: Save name (recommended) | crates/squad-tui/src/help/content/session_edits.rs:3 | GAP |
| tui-hint-sessionrename-esc | Esc: Back without renaming | crates/squad-tui/src/help/content/session_edits.rs:3 | GAP |
| tui-hint-sessionrename-home | Home: Start of name | crates/squad-tui/src/help/content/session_edits.rs:3 | GAP |
| tui-hint-sessionrename-left | Left: Move left | crates/squad-tui/src/help/content/session_edits.rs:3 | GAP |
| tui-hint-sessionrename-right | Right: Move right | crates/squad-tui/src/help/content/session_edits.rs:3 | GAP |
| tui-hint-sessions-ctrl-c | Sessions: Ctrl+C | crates/squad-tui/src/help/content/room.rs:204 | slice-d:overlay-quits |
| tui-hint-sessions-f1 | Sessions: F1 | crates/squad-tui/src/help/content/room.rs:204 | slice-d:overlay-quits |
| tui-hint-settings-ctrl-c | Settings: Ctrl+C | crates/squad-tui/src/help/content/room.rs:193 | slice-d:overlay-quits |
| tui-hint-settings-f1 | Settings: F1 | crates/squad-tui/src/help/content/room.rs:193 | slice-d:overlay-quits |
| tui-hint-startup-help | Startup: canonical Help binding | crates/squad-tui/src/help/content/startup.rs:3 | slice-b:startup |
| tui-hint-startup-quit | Startup: canonical Quit binding | crates/squad-tui/src/help/content/startup.rs:3 | slice-b:startup |
| tui-hint-statusdetails-down | Down: Scroll down | crates/squad-tui/src/help/content/room.rs:322 | slice-b:details |
| tui-hint-statusdetails-esc | Esc: Close details | crates/squad-tui/src/help/content/room.rs:322 | slice-b:details |
| tui-hint-statusdetails-f1 | F1: Help | crates/squad-tui/src/help/content/room.rs:322 | slice-b:details |
| tui-hint-statusdetails-pgdn | PgDn: Next page | crates/squad-tui/src/help/content/room.rs:322 | slice-b:details |
| tui-hint-statusdetails-pgup | PgUp: Previous page | crates/squad-tui/src/help/content/room.rs:322 | slice-b:details |
| tui-hint-statusdetails-up | Up: Scroll up | crates/squad-tui/src/help/content/room.rs:322 | slice-b:details |
| tui-hint-survey-escape | Survey: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:171 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-survey-help | Survey: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:171 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-survey-pagedown | Survey: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:171 | slice-b:paging-survey |
| tui-hint-survey-pageup | Survey: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:171 | slice-b:paging-survey |
| tui-hint-surveyreport-help | SurveyReport: canonical Help binding | crates/squad-tui/src/help/content/panels.rs:185 | slice-b:paging-survey |
| tui-hint-surveyreport-pagedown | SurveyReport: canonical PageDown binding | crates/squad-tui/src/help/content/panels.rs:185 | slice-b:paging-survey |
| tui-hint-themepicker-ctrl-c | Ctrl+C: Cancel work or plan; otherwise quit (draft: confirm) | crates/squad-tui/src/help/content/room.rs:297 | slice-b:exit-theme |
| tui-hint-themepicker-down | Down: Preview the next theme | crates/squad-tui/src/help/content/room.rs:297 | themes |
| tui-hint-themepicker-enter | Enter: Keep the previewed theme | crates/squad-tui/src/help/content/room.rs:297 | themes |
| tui-hint-themepicker-esc | Esc: Restore the previous theme (also q) | crates/squad-tui/src/help/content/room.rs:297 | navigation |
| tui-hint-themepicker-f1 | F1: Help | crates/squad-tui/src/help/content/room.rs:297 | themes |
| tui-hint-themepicker-q | q: Restore the previous theme | crates/squad-tui/src/help/content/room.rs:297 | GAP |
| tui-hint-themepicker-up | Up: Preview the previous theme | crates/squad-tui/src/help/content/room.rs:297 | themes |
| tui-hint-toosmall-quit | TooSmall: canonical Quit binding | crates/squad-tui/src/help/content/startup.rs:32 | slice-b:exit-small |
| tui-hint-tournament-escape | Tournament: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:70 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-tournament-help | Tournament: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:70 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-tournament-pagedown | Tournament: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:70 | slice-b:paging-tournament |
| tui-hint-tournament-pageup | Tournament: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:70 | slice-b:paging-tournament |
| tui-hint-trace-escape | Trace: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:510 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-trace-help | Trace: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:510 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-trace-pagedown | Trace: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:510 | slice-b:paging-trace |
| tui-hint-trace-pageup | Trace: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:510 | slice-b:paging-trace |
| tui-hint-traceclaim-trace | TraceClaim: canonical Trace binding | crates/squad-tui/src/help/content/panels.rs:57 | slice-b:paging-trace |
| tui-hint-transcript-copy | Transcript: canonical Copy binding | crates/squad-tui/src/help/content/room.rs:22 | slice-b:copy |
| tui-hint-transcript-focus | Transcript: canonical Focus binding | crates/squad-tui/src/help/content/room.rs:22 | editor |
| tui-hint-transcript-regenerate | Transcript: canonical Regenerate binding | crates/squad-tui/src/help/content/room.rs:22 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-hint-transcript-retry | Transcript: canonical Retry binding | crates/squad-tui/src/help/content/room.rs:22 | slice-b:retry |
| tui-hint-transcript-select | Transcript: canonical Select binding | crates/squad-tui/src/help/content/room.rs:22 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-hint-transcript-stop | Transcript: canonical Stop binding | crates/squad-tui/src/help/content/room.rs:22 | slice-b:stop |
| tui-hint-tune-escape | Tune: canonical Escape binding | crates/squad-tui/src/help/content/modes.rs:577 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-tune-help | Tune: canonical Help binding | crates/squad-tui/src/help/content/modes.rs:577 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-hint-tune-pagedown | Tune: canonical PageDown binding | crates/squad-tui/src/help/content/modes.rs:577 | slice-b:paging-tune |
| tui-hint-tune-pageup | Tune: canonical PageUp binding | crates/squad-tui/src/help/content/modes.rs:577 | slice-b:paging-tune |
| tui-hint-typeahead-complete | Typeahead: canonical Complete binding | crates/squad-tui/src/help/content/room.rs:55 | slice-b:typeahead |
| tui-hint-typeahead-down | Typeahead: canonical Down binding | crates/squad-tui/src/help/content/room.rs:55 | slice-b:typeahead |
| tui-hint-typeahead-enter | Typeahead: canonical Enter binding | crates/squad-tui/src/help/content/room.rs:55 | slice-b:typeahead |
| tui-hint-typeahead-escape | Typeahead: canonical Escape binding | crates/squad-tui/src/help/content/room.rs:55 | slice-b:typeahead |
| tui-hint-typeahead-up | Typeahead: canonical Up binding | crates/squad-tui/src/help/content/room.rs:55 | slice-b:typeahead |
| tui-hint-verdict-detail | Verdict: canonical Detail binding | crates/squad-tui/src/help/content/panels.rs:69 | slice-b:verdict |
| tui-hint-wizardkey-help | WizardKey: canonical Help binding | crates/squad-tui/src/help/content/startup.rs:61 | pty:keyboard_contract_setup_root_routes_and_terminal_restoration |
| tui-hint-wizardkey-quit | WizardKey: canonical Quit binding | crates/squad-tui/src/help/content/startup.rs:61 | pty:keyboard_contract_setup_root_routes_and_terminal_restoration |
| tui-journey-chaos-chain | Offline recovery/setup journey chaos-chain | scripts/review-kit/v2/journeys.py:223 | kit:chaos-chain |
| tui-journey-cost-confirmation | Offline recovery/setup journey cost-confirmation | scripts/review-kit/v2/journeys.py:221 | kit:cost-confirmation |
| tui-journey-credential-repair | Offline recovery/setup journey credential-repair | scripts/review-kit/v2/journeys.py:220 | kit:credential-repair |
| tui-journey-malformed | Offline recovery/setup journey malformed | scripts/review-kit/v2/journeys.py:216 | kit:malformed |
| tui-journey-paid-scan | Offline recovery/setup journey paid-scan | scripts/review-kit/v2/journeys.py:218 | kit:paid-scan |
| tui-journey-save-repair | Offline recovery/setup journey save-repair | scripts/review-kit/v2/journeys.py:219 | kit:save-repair |
| tui-journey-setup-all-fail | Offline recovery/setup journey setup-all-fail | scripts/review-kit/v2/journeys.py:217 | kit:setup-all-fail |
| tui-journey-setup-bad-key | Offline recovery/setup journey setup-bad-key | scripts/review-kit/v2/journeys.py:225 | kit:setup-bad-key |
| tui-journey-setup-good-key | Offline recovery/setup journey setup-good-key | scripts/review-kit/v2/journeys.py:226 | kit:setup-good-key |
| tui-journey-setup-no-key | Offline recovery/setup journey setup-no-key | scripts/review-kit/v2/journeys.py:224 | kit:setup-no-key |
| tui-mode-alias-why-it-fails | Negative Nancy alias | crates/squad-tui/src/typeahead.rs:36 | slice-d:alias |
| tui-mode-bass_ackwards_prd-failure | bass_ackwards_prd: failure | crates/squad-tui/src/typeahead.rs:21 | slice-d:failure-bass_ackwards_prd |
| tui-mode-bass_ackwards_prd-input | bass_ackwards_prd: input | crates/squad-tui/src/typeahead.rs:21 | mode:bass_ackwards_prd |
| tui-mode-bass_ackwards_prd-pause | bass_ackwards_prd: pause | crates/squad-tui/src/typeahead.rs:21 | slice-d:pause-bass_ackwards_prd |
| tui-mode-bass_ackwards_prd-reader | bass_ackwards_prd: reader | crates/squad-tui/src/typeahead.rs:21 | mode:bass_ackwards_prd |
| tui-mode-bass_ackwards_prd-result | bass_ackwards_prd: result | crates/squad-tui/src/typeahead.rs:21 | mode:bass_ackwards_prd |
| tui-mode-bass_ackwards_prd-resume | bass_ackwards_prd: resume | crates/squad-tui/src/typeahead.rs:21 | mode:bass_ackwards_prd |
| tui-mode-bass_ackwards_prd-running | bass_ackwards_prd: running | crates/squad-tui/src/typeahead.rs:21 | mode:bass_ackwards_prd |
| tui-mode-bass_ackwards_prd-save | bass_ackwards_prd: save | crates/squad-tui/src/typeahead.rs:21 | mode:bass_ackwards_prd |
| tui-mode-blow_it_up-failure | blow_it_up: failure | crates/squad-tui/src/typeahead.rs:29 | slice-d:failure-blow_it_up |
| tui-mode-blow_it_up-input | blow_it_up: input | crates/squad-tui/src/typeahead.rs:29 | mode:blow_it_up |
| tui-mode-blow_it_up-reader | blow_it_up: reader | crates/squad-tui/src/typeahead.rs:29 | mode:blow_it_up |
| tui-mode-blow_it_up-result | blow_it_up: result | crates/squad-tui/src/typeahead.rs:29 | mode:blow_it_up |
| tui-mode-blow_it_up-resume | blow_it_up: resume | crates/squad-tui/src/typeahead.rs:29 | mode:blow_it_up |
| tui-mode-blow_it_up-running | blow_it_up: running | crates/squad-tui/src/typeahead.rs:29 | mode:blow_it_up |
| tui-mode-blow_it_up-save | blow_it_up: save | crates/squad-tui/src/typeahead.rs:29 | mode:blow_it_up |
| tui-mode-census-failure | census: failure | crates/squad-tui/src/typeahead.rs:27 | slice-d:failure-census |
| tui-mode-census-input | census: input | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-census-pause | census: pause | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-census-reader | census: reader | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-census-result | census: result | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-census-resume | census: resume | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-census-running | census: running | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-census-save | census: save | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-crosscheck-failure | crosscheck: failure | crates/squad-tui/src/typeahead.rs:44 | slice-d:failure-crosscheck |
| tui-mode-crosscheck-input | crosscheck: input | crates/squad-tui/src/typeahead.rs:44 | mode:crosscheck |
| tui-mode-crosscheck-reader | crosscheck: reader | crates/squad-tui/src/typeahead.rs:44 | mode:crosscheck |
| tui-mode-crosscheck-result | crosscheck: result | crates/squad-tui/src/typeahead.rs:44 | mode:crosscheck |
| tui-mode-crosscheck-resume | crosscheck: resume | crates/squad-tui/src/typeahead.rs:44 | mode:crosscheck |
| tui-mode-crosscheck-running | crosscheck: running | crates/squad-tui/src/typeahead.rs:44 | mode:crosscheck |
| tui-mode-crosscheck-save | crosscheck: save | crates/squad-tui/src/typeahead.rs:44 | mode:crosscheck |
| tui-mode-debate-failure | debate: failure | crates/squad-tui/src/typeahead.rs:11 | slice-d:failure-debate |
| tui-mode-debate-input | debate: input | crates/squad-tui/src/typeahead.rs:11 | mode:debate |
| tui-mode-debate-pause | debate: pause | crates/squad-tui/src/typeahead.rs:11 | slice-d:pause-debate |
| tui-mode-debate-reader | debate: reader | crates/squad-tui/src/typeahead.rs:11 | mode:debate |
| tui-mode-debate-result | debate: result | crates/squad-tui/src/typeahead.rs:11 | mode:debate |
| tui-mode-debate-resume | debate: resume | crates/squad-tui/src/typeahead.rs:11 | mode:debate |
| tui-mode-debate-running | debate: running | crates/squad-tui/src/typeahead.rs:11 | mode:debate |
| tui-mode-debate-save | debate: save | crates/squad-tui/src/typeahead.rs:11 | mode:debate |
| tui-mode-debug-failure | debug: failure | crates/squad-tui/src/typeahead.rs:38 | slice-d:failure-debug |
| tui-mode-debug-input | debug: input | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-debug-pause | debug: pause | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-debug-reader | debug: reader | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-debug-result | debug: result | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-debug-resume | debug: resume | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-debug-running | debug: running | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-debug-save | debug: save | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-decide-failure | decide: failure | crates/squad-tui/src/typeahead.rs:13 | slice-d:failure-decide |
| tui-mode-decide-input | decide: input | crates/squad-tui/src/typeahead.rs:13 | mode:decide |
| tui-mode-decide-reader | decide: reader | crates/squad-tui/src/typeahead.rs:13 | mode:decide |
| tui-mode-decide-result | decide: result | crates/squad-tui/src/typeahead.rs:13 | mode:decide |
| tui-mode-decide-resume | decide: resume | crates/squad-tui/src/typeahead.rs:13 | mode:decide |
| tui-mode-decide-running | decide: running | crates/squad-tui/src/typeahead.rs:13 | mode:decide |
| tui-mode-decide-save | decide: save | crates/squad-tui/src/typeahead.rs:13 | mode:decide |
| tui-mode-forecast-failure | forecast: failure | crates/squad-tui/src/typeahead.rs:17 | slice-d:failure-forecast |
| tui-mode-forecast-input | forecast: input | crates/squad-tui/src/typeahead.rs:17 | mode:forecast |
| tui-mode-forecast-reader | forecast: reader | crates/squad-tui/src/typeahead.rs:17 | mode:forecast |
| tui-mode-forecast-result | forecast: result | crates/squad-tui/src/typeahead.rs:17 | mode:forecast |
| tui-mode-forecast-resume | forecast: resume | crates/squad-tui/src/typeahead.rs:17 | mode:forecast |
| tui-mode-forecast-running | forecast: running | crates/squad-tui/src/typeahead.rs:17 | mode:forecast |
| tui-mode-forecast-save | forecast: save | crates/squad-tui/src/typeahead.rs:17 | mode:forecast |
| tui-mode-forge-failure | forge: failure | crates/squad-tui/src/typeahead.rs:10 | slice-d:failure-forge |
| tui-mode-forge-input | forge: input | crates/squad-tui/src/typeahead.rs:10 | mode:forge |
| tui-mode-forge-reader | forge: reader | crates/squad-tui/src/typeahead.rs:10 | mode:forge |
| tui-mode-forge-result | forge: result | crates/squad-tui/src/typeahead.rs:10 | mode:forge |
| tui-mode-forge-resume | forge: resume | crates/squad-tui/src/typeahead.rs:10 | mode:forge |
| tui-mode-forge-running | forge: running | crates/squad-tui/src/typeahead.rs:10 | mode:forge |
| tui-mode-forge-save | forge: save | crates/squad-tui/src/typeahead.rs:10 | mode:forge |
| tui-mode-grill-failure | grill: failure | crates/squad-tui/src/typeahead.rs:37 | slice-d:failure-grill |
| tui-mode-grill-input | grill: input | crates/squad-tui/src/typeahead.rs:37 | mode:grill |
| tui-mode-grill-pause | grill: pause | crates/squad-tui/src/typeahead.rs:37 | slice-d:pause-grill |
| tui-mode-grill-reader | grill: reader | crates/squad-tui/src/typeahead.rs:37 | mode:grill |
| tui-mode-grill-result | grill: result | crates/squad-tui/src/typeahead.rs:37 | mode:grill |
| tui-mode-grill-resume | grill: resume | crates/squad-tui/src/typeahead.rs:37 | mode:grill |
| tui-mode-grill-running | grill: running | crates/squad-tui/src/typeahead.rs:37 | mode:grill |
| tui-mode-grill-save | grill: save | crates/squad-tui/src/typeahead.rs:37 | mode:grill |
| tui-mode-judge-followup | Quote a ruling and ask @judge; the follow-up preserves the sealed case identity | crates/squad-core/src/runtime/judge.rs:452 | slice-d:case-provider-recovery |
| tui-mode-judge-quoted-question | Quote a source and ask @judge; recover a failed case to a real ruling | crates/squad-core/src/runtime/judge.rs:484 | slice-d:case-provider-recovery |
| tui-mode-negative_nancy-failure | negative_nancy: failure | crates/squad-tui/src/typeahead.rs:33 | slice-d:failure-negative_nancy |
| tui-mode-negative_nancy-input | negative_nancy: input | crates/squad-tui/src/typeahead.rs:33 | mode:negative_nancy |
| tui-mode-negative_nancy-reader | negative_nancy: reader | crates/squad-tui/src/typeahead.rs:33 | mode:negative_nancy |
| tui-mode-negative_nancy-result | negative_nancy: result | crates/squad-tui/src/typeahead.rs:33 | mode:negative_nancy |
| tui-mode-negative_nancy-resume | negative_nancy: resume | crates/squad-tui/src/typeahead.rs:33 | mode:negative_nancy |
| tui-mode-negative_nancy-running | negative_nancy: running | crates/squad-tui/src/typeahead.rs:33 | mode:negative_nancy |
| tui-mode-negative_nancy-save | negative_nancy: save | crates/squad-tui/src/typeahead.rs:33 | mode:negative_nancy |
| tui-mode-negotiate-failure | negotiate: failure | crates/squad-tui/src/typeahead.rs:24 | slice-d:failure-negotiate |
| tui-mode-negotiate-input | negotiate: input | crates/squad-tui/src/typeahead.rs:24 | mode:negotiate |
| tui-mode-negotiate-reader | negotiate: reader | crates/squad-tui/src/typeahead.rs:24 | mode:negotiate |
| tui-mode-negotiate-result | negotiate: result | crates/squad-tui/src/typeahead.rs:24 | mode:negotiate |
| tui-mode-negotiate-resume | negotiate: resume | crates/squad-tui/src/typeahead.rs:24 | mode:negotiate |
| tui-mode-negotiate-roster-recovery | negotiate: fewer than four participants; F1 help, Esc preserves material, Enter selects models, then saved result and reader end | crates/squad-tui/src/guided.rs:530 | slice-d:small-roster-negotiate |
| tui-mode-negotiate-running | negotiate: running | crates/squad-tui/src/typeahead.rs:24 | mode:negotiate |
| tui-mode-negotiate-save | negotiate: save | crates/squad-tui/src/typeahead.rs:24 | mode:negotiate |
| tui-mode-probe-failure | probe: failure | crates/squad-tui/src/typeahead.rs:43 | slice-d:failure-probe |
| tui-mode-probe-input | probe: input | crates/squad-tui/src/typeahead.rs:43 | mode:probe |
| tui-mode-probe-reader | probe: reader | crates/squad-tui/src/typeahead.rs:43 | mode:probe |
| tui-mode-probe-result | probe: result | crates/squad-tui/src/typeahead.rs:43 | mode:probe |
| tui-mode-probe-resume | probe: resume | crates/squad-tui/src/typeahead.rs:43 | mode:probe |
| tui-mode-probe-roster-recovery | probe: fewer than four participants; F1 help, Esc preserves material, Enter selects models, then saved result and reader end | crates/squad-tui/src/guided.rs:530 | slice-d:small-roster-probe |
| tui-mode-probe-running | probe: running | crates/squad-tui/src/typeahead.rs:43 | mode:probe |
| tui-mode-probe-save | probe: save | crates/squad-tui/src/typeahead.rs:43 | mode:probe |
| tui-mode-rank-failure | rank: failure | crates/squad-tui/src/typeahead.rs:25 | slice-d:failure-rank |
| tui-mode-rank-input | rank: input | crates/squad-tui/src/typeahead.rs:25 | mode:rank |
| tui-mode-rank-reader | rank: reader | crates/squad-tui/src/typeahead.rs:25 | mode:rank |
| tui-mode-rank-result | rank: result | crates/squad-tui/src/typeahead.rs:25 | mode:rank |
| tui-mode-rank-resume | rank: resume | crates/squad-tui/src/typeahead.rs:25 | mode:rank |
| tui-mode-rank-running | rank: running | crates/squad-tui/src/typeahead.rs:25 | mode:rank |
| tui-mode-rank-save | rank: save | crates/squad-tui/src/typeahead.rs:25 | mode:rank |
| tui-mode-readback-failure | readback: failure | crates/squad-tui/src/typeahead.rs:45 | slice-d:failure-readback |
| tui-mode-readback-input | readback: input | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-readback-pause | readback: pause | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-readback-reader | readback: reader | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-readback-result | readback: result | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-readback-resume | readback: resume | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-readback-running | readback: running | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-readback-save | readback: save | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-survey-failure | survey: failure | crates/squad-tui/src/typeahead.rs:26 | slice-d:failure-survey |
| tui-mode-survey-input | survey: input | crates/squad-tui/src/typeahead.rs:26 | mode:survey |
| tui-mode-survey-reader | survey: reader | crates/squad-tui/src/typeahead.rs:26 | mode:survey |
| tui-mode-survey-result | survey: result | crates/squad-tui/src/typeahead.rs:26 | mode:survey |
| tui-mode-survey-resume | survey: resume | crates/squad-tui/src/typeahead.rs:26 | mode:survey |
| tui-mode-survey-running | survey: running | crates/squad-tui/src/typeahead.rs:26 | mode:survey |
| tui-mode-survey-save | survey: save | crates/squad-tui/src/typeahead.rs:26 | mode:survey |
| tui-mode-tournament-failure | tournament: failure | crates/squad-tui/src/typeahead.rs:9 | slice-d:failure-tournament |
| tui-mode-tournament-input | tournament: input | crates/squad-tui/src/typeahead.rs:9 | mode:tournament |
| tui-mode-tournament-reader | tournament: reader | crates/squad-tui/src/typeahead.rs:9 | mode:tournament |
| tui-mode-tournament-result | tournament: result | crates/squad-tui/src/typeahead.rs:9 | mode:tournament |
| tui-mode-tournament-resume | tournament: resume | crates/squad-tui/src/typeahead.rs:9 | mode:tournament |
| tui-mode-tournament-running | tournament: running | crates/squad-tui/src/typeahead.rs:9 | mode:tournament |
| tui-mode-tournament-save | tournament: save | crates/squad-tui/src/typeahead.rs:9 | mode:tournament |
| tui-mode-trace-failure | trace: failure | crates/squad-tui/src/typeahead.rs:40 | slice-d:failure-trace |
| tui-mode-trace-input | trace: input | crates/squad-tui/src/typeahead.rs:40 | mode:trace |
| tui-mode-trace-reader | trace: reader | crates/squad-tui/src/typeahead.rs:40 | mode:trace |
| tui-mode-trace-result | trace: result | crates/squad-tui/src/typeahead.rs:40 | mode:trace |
| tui-mode-trace-resume | trace: resume | crates/squad-tui/src/typeahead.rs:40 | mode:trace |
| tui-mode-trace-running | trace: running | crates/squad-tui/src/typeahead.rs:40 | mode:trace |
| tui-mode-trace-save | trace: save | crates/squad-tui/src/typeahead.rs:40 | mode:trace |
| tui-mode-tune-failure | tune: failure | crates/squad-tui/src/typeahead.rs:46 | slice-d:failure-tune |
| tui-mode-tune-input | tune: input | crates/squad-tui/src/typeahead.rs:46 | mode:tune |
| tui-mode-tune-reader | tune: reader | crates/squad-tui/src/typeahead.rs:46 | mode:tune |
| tui-mode-tune-result | tune: result | crates/squad-tui/src/typeahead.rs:46 | mode:tune |
| tui-mode-tune-resume | tune: resume | crates/squad-tui/src/typeahead.rs:46 | mode:tune |
| tui-mode-tune-running | tune: running | crates/squad-tui/src/typeahead.rs:46 | mode:tune |
| tui-mode-tune-save | tune: save | crates/squad-tui/src/typeahead.rs:46 | mode:tune |
| tui-no-color | NO_COLOR renders without colour SGR | crates/squad-tui/src/fx/caps.rs:88 | no-color |
| tui-overlay-action-menu | Interactive overlay action_menu | crates/squad-tui/src/app.rs:114 | slice-c:actions |
| tui-overlay-completion-open | Interactive overlay completion_open | crates/squad-tui/src/app.rs:101 | slice-d:overlays |
| tui-overlay-debug-open | Interactive overlay debug_open | crates/squad-tui/src/app.rs:142 | slice-d:overlays |
| tui-overlay-debug-palette-help | debug-palette: help belongs to the upper overlay and closes to the preserved underlying state | crates/squad-tui/src/help/mod.rs:831 | slice-d:overlay-help-debug-palette |
| tui-overlay-debug-quit-help | debug-quit: help belongs to the upper overlay and closes to the preserved underlying state | crates/squad-tui/src/help/mod.rs:831 | slice-d:overlay-help-debug-quit |
| tui-overlay-export-path | Interactive overlay export_path | crates/squad-tui/src/app.rs:124 | mode:tournament |
| tui-overlay-help | Interactive overlay help | crates/squad-tui/src/app.rs:93 | mode:tournament |
| tui-overlay-palette | Interactive overlay palette | crates/squad-tui/src/app.rs:86 | navigation |
| tui-overlay-participant-details | Interactive overlay participant_details | crates/squad-tui/src/app.rs:115 | slice-d:palette-actions |
| tui-overlay-quit-confirmation | Interactive overlay quit_confirmation | crates/squad-tui/src/app.rs:117 | pty:guided_pty::keyboard_contract_root_exits_restore_terminal |
| tui-overlay-reader-palette-help | reader-palette: help belongs to the upper overlay and closes to the preserved underlying state | crates/squad-tui/src/help/mod.rs:831 | slice-d:overlay-help-reader-palette |
| tui-overlay-recovery-menu-view | Interactive overlay recovery_menu_view | crates/squad-tui/src/app.rs:60 | slice-d:model-price |
| tui-overlay-search-open | Interactive overlay search_open | crates/squad-tui/src/app.rs:145 | slice-d:overlays |
| tui-overlay-session-picker | Interactive overlay session_picker | crates/squad-tui/src/app.rs:88 | navigation |
| tui-overlay-stop-confirmation | Interactive overlay stop_confirmation | crates/squad-tui/src/app.rs:139 | slice-d:stop-confirmation |
| tui-overlay-transient | Interactive overlay transient | crates/squad-tui/src/app.rs:141 | commands |
| tui-palette-case-enter-help | Palette Enter opens help for the focused case header | crates/squad-tui/src/app.rs:1320 | slice-c:case-card |
| tui-palette-insert | Palette effect Insert | crates/squad-tui/src/palette.rs:12 | slice-d:palette-actions |
| tui-palette-key | Palette effect Key | crates/squad-tui/src/palette.rs:12 | slice-d:palette-actions |
| tui-palette-local | Palette effect Local | crates/squad-tui/src/palette.rs:12 | slice-d:palette-actions |
| tui-palette-report-enter-help | Palette Enter opens help for the focused contest report | crates/squad-tui/src/app.rs:1320 | slice-c:report-tournament |
| tui-palette-sessions | Palette effect Sessions | crates/squad-tui/src/palette.rs:12 | slice-d:palette-actions |
| tui-palette-stream-enter-stop | Palette Enter opens Actions; Enter Stop cancels a focused in-flight member reply | crates/squad-tui/src/app.rs:1320 | slice-d:palette-stream-enter-stop |
| tui-palette-stream-stop | Palette x stops a focused in-flight member reply | crates/squad-tui/src/app.rs:1320 | slice-d:palette-stream-stop |
| tui-palette-theme | Palette effect Theme | crates/squad-tui/src/palette.rs:12 | navigation |
| tui-palette-topic | Palette effect Topic | crates/squad-tui/src/palette.rs:12 | slice-d:palette-actions |
| tui-pty-hangup-mid-stream-exits-leaves-the-store-sound-and-the-next-start-recovers | Existing real-binary PTY contract: hangup_mid_stream_exits_leaves_the_store_sound_and_the_next_start_recovers | crates/squad-cli/tests/pty.rs:780 | pty:hangup_mid_stream_exits_leaves_the_store_sound_and_the_next_start_recovers |
| tui-pty-help-coverage-live-results-and-reader-roundtrip | Existing real-binary PTY contract: help_coverage_live_results_and_reader_roundtrip | crates/squad-cli/tests/pty.rs:2866 | pty:help_coverage_live_results_and_reader_roundtrip |
| tui-pty-help-coverage-live-setup-topics-and-origin-roundtrip | Existing real-binary PTY contract: help_coverage_live_setup_topics_and_origin_roundtrip | crates/squad-cli/tests/pty.rs:2794 | pty:help_coverage_live_setup_topics_and_origin_roundtrip |
| tui-pty-help-coverage-live-topics-and-origin-roundtrip | Existing real-binary PTY contract: help_coverage_live_topics_and_origin_roundtrip | crates/squad-cli/tests/pty.rs:2601 | pty:help_coverage_live_topics_and_origin_roundtrip |
| tui-pty-help-setup-key-and-picker-restore-exact-input-and-selection | Existing real-binary PTY contract: help_setup_key_and_picker_restore_exact_input_and_selection | crates/squad-cli/tests/pty.rs:2321 | pty:help_setup_key_and_picker_restore_exact_input_and_selection |
| tui-pty-signals-during-stream-leave-work-resumable | Existing real-binary PTY contract: signals_during_stream_leave_work_resumable | crates/squad-cli/tests/pty.rs:513 | pty:signals_during_stream_leave_work_resumable |
| tui-pty-startup-ping-recovery-cases-at-both-sizes | Existing real-binary PTY contract: startup_ping_recovery_cases_at_both_sizes | crates/squad-cli/tests/pty.rs:1864 | pty:startup_ping_recovery_cases_at_both_sizes |
| tui-pty-wizard-free-path-and-room-picker-work-at-both-sizes | Existing real-binary PTY contract: wizard_free_path_and_room_picker_work_at_both_sizes | crates/squad-cli/tests/pty.rs:1458 | pty:wizard_free_path_and_room_picker_work_at_both_sizes |
| tui-quota-paid-quote | Paid continuation quote and spending refusal | crates/squad-tui/src/free_quota.rs:198 | slice-d:quota |
| tui-quota-pause | Daily free quota: local reset and preselected wait | crates/squad-tui/src/free_quota.rs:198 | slice-d:quota-lifecycle |
| tui-quota-quit | Quit a quota-paused session while keeping saved work | crates/squad-tui/src/free_quota.rs:198 | slice-d:quota-lifecycle |
| tui-quota-wait-resume | Keep accepted work and resume after reset | crates/squad-tui/src/free_quota.rs:198 | slice-d:quota-lifecycle |
| tui-reader-controls | Large saved report: arrows, PgUp/PgDn, g/G, Home/End, technical details roundtrip | scripts/e2e/tui.py:153 | reader-controls |
| tui-recovery-accounting | Dead-end recovery Accounting | crates/squad-tui/src/help/mod.rs:126 | slice-d:accounting |
| tui-recovery-cancelledreply | Dead-end recovery CancelledReply | crates/squad-tui/src/help/mod.rs:126 | slice-d:case-key-recovery |
| tui-recovery-caprefusal | Dead-end recovery CapRefusal | crates/squad-tui/src/help/mod.rs:126 | pty:guided_pty::resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop |
| tui-recovery-contestfailure | Dead-end recovery ContestFailure | crates/squad-tui/src/help/mod.rs:126 | kit:malformed |
| tui-recovery-contextrefusal | Dead-end recovery ContextRefusal | crates/squad-tui/src/help/mod.rs:126 | pty:guided_pty::enter_only_paid_small_context_chaos_chain_saves_prd |
| tui-recovery-credentials | Dead-end recovery Credentials | crates/squad-tui/src/help/mod.rs:126 | kit:credential-repair |
| tui-recovery-emptyroom | Dead-end recovery EmptyRoom | crates/squad-tui/src/help/mod.rs:126 | slice-d:input-recovery |
| tui-recovery-error | Dead-end recovery Error | crates/squad-tui/src/help/mod.rs:126 | slice-a:error |
| tui-recovery-failed | Dead-end recovery Failed | crates/squad-tui/src/help/mod.rs:126 | kit:malformed |
| tui-recovery-invalid-model-startup | Unresolved model: contextual help, q exit, corrected private configuration and a saved result | crates/squad-tui/src/startup.rs:822 | slice-d:offline-member |
| tui-recovery-invalidoutput | Dead-end recovery InvalidOutput | crates/squad-tui/src/help/mod.rs:126 | kit:malformed |
| tui-recovery-membercount | Dead-end recovery MemberCount | crates/squad-tui/src/help/mod.rs:126 | slice-d:input-recovery |
| tui-recovery-modelpicker | Dead-end recovery ModelPicker | crates/squad-tui/src/help/mod.rs:126 | kit:setup-all-fail |
| tui-recovery-modelselection | Dead-end recovery ModelSelection | crates/squad-tui/src/help/mod.rs:126 | slice-d:model-price |
| tui-recovery-nojudge | Dead-end recovery NoJudge | crates/squad-tui/src/help/mod.rs:126 | slice-d:no-judge |
| tui-recovery-offlinemember | Dead-end recovery OfflineMember | crates/squad-tui/src/help/mod.rs:126 | slice-d:case-provider-recovery |
| tui-recovery-pingfailure | Dead-end recovery PingFailure | crates/squad-tui/src/help/mod.rs:126 | slice-a:modelcheck |
| tui-recovery-provider | Dead-end recovery Provider | crates/squad-tui/src/help/mod.rs:126 | failure:network |
| tui-recovery-ratelimit | Dead-end recovery RateLimit | crates/squad-tui/src/help/mod.rs:126 | failure:rate |
| tui-recovery-recipient | Dead-end recovery Recipient | crates/squad-tui/src/help/mod.rs:126 | slice-d:input-recovery |
| tui-recovery-scanconsent | Dead-end recovery ScanConsent | crates/squad-tui/src/help/mod.rs:126 | kit:paid-scan |
| tui-recovery-stopped | Dead-end recovery Stopped | crates/squad-tui/src/help/mod.rs:126 | failure:cancel |
| tui-recovery-unknowncommand | Dead-end recovery UnknownCommand | crates/squad-tui/src/help/mod.rs:126 | slice-d:input-recovery |
| tui-recovery-validation | Dead-end recovery Validation | crates/squad-tui/src/help/mod.rs:126 | slice-d:input-recovery |
| tui-recovery-wizardkey | Dead-end recovery WizardKey | crates/squad-tui/src/help/mod.rs:126 | kit:setup-bad-key |
| tui-result-action-ask | Result/recovery action Ask | crates/squad-tui/src/now_what.rs:30 | slice-d:result-ask |
| tui-result-action-back | Result/recovery action Back | crates/squad-tui/src/now_what.rs:36 | slice-d:result-forge |
| tui-result-action-blowup | Result/recovery action BlowUp | crates/squad-tui/src/now_what.rs:23 | pty:guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves |
| tui-result-action-chainfolder | Result/recovery action ChainFolder | crates/squad-tui/src/now_what.rs:38 | slice-d:chain-corruption |
| tui-result-action-changejudge | Result/recovery action ChangeJudge | crates/squad-tui/src/now_what.rs:32 | slice-d:failed-action-judge |
| tui-result-action-checkkey | Result/recovery action CheckKey | crates/squad-tui/src/now_what.rs:33 | slice-d:error-actions |
| tui-result-action-editplan | Result/recovery action EditPlan | crates/squad-tui/src/now_what.rs:39 | slice-d:failed-action-edit |
| tui-result-action-errordetails | Result/recovery action ErrorDetails | crates/squad-tui/src/now_what.rs:22 | slice-d:error-actions |
| tui-result-action-forge | Result/recovery action Forge | crates/squad-tui/src/now_what.rs:27 | slice-d:result-forge |
| tui-result-action-freshchain | Result/recovery action FreshChain | crates/squad-tui/src/now_what.rs:37 | slice-d:chain-corruption |
| tui-result-action-grill | Result/recovery action Grill | crates/squad-tui/src/now_what.rs:25 | slice-d:result-grill |
| tui-result-action-leave | Result/recovery action Leave | crates/squad-tui/src/now_what.rs:35 | slice-d:result-forge |
| tui-result-action-models | Result/recovery action Models | crates/squad-tui/src/now_what.rs:31 | slice-d:error-actions |
| tui-result-action-nancy | Result/recovery action Nancy | crates/squad-tui/src/now_what.rs:24 | pty:guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves |
| tui-result-action-patch | Result/recovery action Patch | crates/squad-tui/src/now_what.rs:26 | pty:guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves |
| tui-result-action-prd | Result/recovery action Prd | crates/squad-tui/src/now_what.rs:28 | pty:guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves |
| tui-result-action-read | Result/recovery action Read | crates/squad-tui/src/now_what.rs:21 | pty:guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves |
| tui-result-action-rematch | Result/recovery action Rematch | crates/squad-tui/src/now_what.rs:29 | slice-d:failure-tournament |
| tui-result-action-save | Result/recovery action Save | crates/squad-tui/src/now_what.rs:34 | slice-d:save-action |
| tui-session-browse-ctrl-c | Session browse: ctrl-c | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-current-delete-refusal | Session browse: current-delete-refusal | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-delete-d | Session browse: delete-d | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-delete-key | Session browse: delete-key | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-down | Session browse: down | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-enter | Session browse: enter | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-escape | Session browse: escape | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-f1 | Session browse: f1 | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-pagedown | Session browse: pagedown | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-pageup | Session browse: pageup | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-q | Session browse: q | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-rename-r | Session browse: rename-r | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-browse-up | Session browse: up | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete | Confirm deletion of a saved session in the picker | crates/squad-tui/src/session_picker.rs:64 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-delete-ctrl-c | Session delete: ctrl-c | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete-down | Session delete: down | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete-enter-conversation | Session delete: enter-conversation | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete-enter-files | Session delete: enter-files | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete-enter-keep | Session delete: enter-keep | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete-escape | Session delete: escape | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete-f1 | Session delete: f1 | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete-ledger-preservation | Delete keeps daily spend while removing conversation rows | crates/squad-tui/src/session_picker.rs:227 | slice-d:session-controls |
| tui-session-delete-left | Session delete: left | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete-q | Session delete: q | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete-right | Session delete: right | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete-tab | Session delete: tab | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-delete-up | Session delete: up | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-key-d | d opens deletion confirmation with Keep selected | crates/squad-tui/src/session_picker.rs:266 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-delete | Delete opens deletion confirmation | crates/squad-tui/src/session_picker.rs:266 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-delete-down | Down selects the following confirmation option | crates/squad-tui/src/session_picker.rs:204 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-delete-enter | Enter keeps by default or confirms the chosen deletion | crates/squad-tui/src/session_picker.rs:204 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-delete-esc | Esc cancels deletion | crates/squad-tui/src/session_picker.rs:204 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-delete-left | Left selects the preceding confirmation option | crates/squad-tui/src/session_picker.rs:204 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-delete-right | Right selects the following confirmation option | crates/squad-tui/src/session_picker.rs:204 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-delete-tab | Tab cycles confirmation options including explicit file removal | crates/squad-tui/src/session_picker.rs:204 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-delete-up | Up selects the preceding confirmation option | crates/squad-tui/src/session_picker.rs:204 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-r | r opens a prefilled rename field | crates/squad-tui/src/session_picker.rs:254 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-backspace | Backspace removes text before the cursor | crates/squad-tui/src/session_picker.rs:173 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-ctrl-u | Ctrl+U clears the rename field | crates/squad-tui/src/session_picker.rs:188 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-delete | Delete removes text after the cursor | crates/squad-tui/src/session_picker.rs:183 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-end | End moves to the end of the name | crates/squad-tui/src/session_picker.rs:161 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-enter | Enter saves a nonempty name and refuses an empty name | crates/squad-tui/src/session_picker.rs:92 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-esc | Esc cancels rename and keeps the original name | crates/squad-tui/src/session_picker.rs:92 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-f1 | F1 help returns to the unchanged rename field | crates/squad-tui/src/session_picker.rs:117 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-home | Home moves to the start of the name | crates/squad-tui/src/session_picker.rs:160 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-left | Left moves the rename cursor | crates/squad-tui/src/session_picker.rs:162 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-paste | Bracketed paste preserves Unicode in a name | crates/squad-tui/src/session_picker.rs:89 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-printable | Printable input including q edits the name | crates/squad-tui/src/session_picker.rs:192 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-key-rename-right | Right moves the rename cursor | crates/squad-tui/src/session_picker.rs:168 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-list | List saved sessions | crates/squad-tui/src/session_picker.rs:64 | navigation |
| tui-session-rename | Rename a saved session in the picker | crates/squad-tui/src/session_picker.rs:64 | pty:session_picker_rename_delete_at_both_terminal_sizes |
| tui-session-rename-backspace | Session rename: backspace | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-ctrl-c | Session rename: ctrl-c | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-ctrl-u | Session rename: ctrl-u | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-delete | Session rename: delete | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-empty-refusal | Empty rename is refused and draft retained | crates/squad-tui/src/session_picker.rs:135 | slice-d:session-controls |
| tui-session-rename-end | Session rename: end | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-enter | Session rename: enter | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-escape | Session rename: escape | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-f1 | Session rename: f1 | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-home | Session rename: home | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-left | Session rename: left | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-paste | Session rename: paste | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-right | Session rename: right | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-rename-text | Session rename: text | crates/squad-tui/src/session_picker.rs:87 | slice-d:session-controls |
| tui-session-state-browse | Session picker browse state | crates/squad-tui/src/session_picker.rs:44 | slice-d:session-controls |
| tui-session-state-delete | Session picker delete state | crates/squad-tui/src/session_picker.rs:44 | slice-d:session-controls |
| tui-session-state-rename | Session picker rename state | crates/squad-tui/src/session_picker.rs:44 | slice-d:session-controls |
| tui-session-switch | Switch sessions preserving draft | crates/squad-tui/src/session_picker.rs:64 | pty:session_switch_then_models_keeps_destination_and_scan_ledger |
| tui-setup-key-destination | Key setup shows its exact home-relative or absolute destination before any save | crates/squad-cli/src/wizard.rs:646 | slice-d:setup-key-destination |
| tui-size-guard | Resize below 80x24, recover to same state | crates/squad-tui/src/layout.rs:4 | navigation |
| tui-slash-accept | /accept dispatched inside app | crates/squad-protocol/src/parser/parser.rs:727 | mode:crosscheck |
| tui-slash-answer | /answer dispatched inside app | crates/squad-protocol/src/parser/parser.rs:715 | mode:debug |
| tui-slash-clear | /clear dispatched inside app | crates/squad-protocol/src/parser/parser.rs:719 | commands |
| tui-slash-continue | /continue dispatched inside app | crates/squad-protocol/src/parser/parser.rs:726 | mode:readback |
| tui-slash-export | /export dispatched inside app | crates/squad-protocol/src/parser/parser.rs:724 | mode:tournament |
| tui-slash-help | /help dispatched inside app | crates/squad-protocol/src/parser/parser.rs:723 | commands |
| tui-slash-judge | /judge dispatched inside app | crates/squad-protocol/src/parser/parser.rs:717 | judge |
| tui-slash-models | /models dispatched inside app | crates/squad-protocol/src/parser/parser.rs:722 | pty:session_switch_then_models_keeps_destination_and_scan_ledger |
| tui-slash-ping | /ping dispatched inside app | crates/squad-protocol/src/parser/parser.rs:721 | commands |
| tui-slash-regen | /regen dispatched inside app | crates/squad-protocol/src/parser/parser.rs:718 | commands |
| tui-slash-save | /save dispatched inside app | crates/squad-protocol/src/parser/parser.rs:725 | mode:tournament |
| tui-slash-sessions | /sessions dispatched inside app | crates/squad-tui/src/typeahead.rs:77 | navigation |
| tui-slash-set | /set dispatched inside app | crates/squad-protocol/src/parser/parser.rs:714 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-slash-stop | /stop dispatched inside app | crates/squad-protocol/src/parser/parser.rs:716 | pty:canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery |
| tui-slash-theme | /theme dispatched inside app | crates/squad-tui/src/typeahead.rs:78 | themes |
| tui-slash-who | /who dispatched inside app | crates/squad-protocol/src/parser/parser.rs:720 | commands |
| tui-startup-early-input | Typing and Enter while the room opens are visibly refused; ready room starts a saved task | crates/squad-tui/src/startup.rs:437 | slice-d:startup-early-input |
| tui-startup-writer-marker-refusal | Malformed writer marker refuses startup with cooked terminal and no empty session | crates/squad-cli/src/main.rs:636 | pty:malformed_writer_marker_does_not_leave_an_empty_startup_session |
| tui-state-contest-running | contest.running | crates/squad-tui/src/review_state.rs:61 | mode:tournament |
| tui-state-cost-confirmation | cost.confirmation | crates/squad-tui/src/review_state.rs:59 | kit:cost-confirmation |
| tui-state-decision-admission | decision.admission | crates/squad-tui/src/review_state.rs:58 | pty:guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves |
| tui-state-decision-ready | decision.ready | crates/squad-tui/src/review_state.rs:60 | pty:guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves |
| tui-state-details-status | details.status | crates/squad-tui/src/review_state.rs:47 | commands |
| tui-state-failure-ready | failure.ready | crates/squad-tui/src/review_state.rs:62 | slice-d:input-recovery |
| tui-state-models-details | models.details | crates/squad-tui/src/review_state.rs:49 | slice-d:palette-actions |
| tui-state-quit-confirmation | quit.confirmation | crates/squad-tui/src/review_state.rs:67 | pty:guided_pty::keyboard_contract_root_exits_restore_terminal |
| tui-state-reader-ready | reader.ready | crates/squad-tui/src/review_state.rs:252 | pty:guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves |
| tui-state-room-ready | room.ready | crates/squad-tui/src/review_state.rs:63 | navigation |
| tui-state-session-picker-empty | Empty saved-session list: help and Esc/q/Enter; private data mount restored and room remains usable | crates/squad-tui/src/session_picker.rs:410 | slice-d:session-empty-picker |
| tui-state-setup-consent | Setup structural step setup.consent | crates/squad-cli/src/wizard.rs:1003 | kit:paid-scan |
| tui-state-setup-destination | Setup structural step setup.destination | crates/squad-cli/src/wizard/setup_destination.rs:276 | slice-d:setup-destination |
| tui-state-setup-key | Setup structural step setup.key | crates/squad-cli/src/wizard.rs:716 | kit:setup-good-key |
| tui-state-setup-picker | Setup structural step setup.picker | crates/squad-cli/src/wizard.rs:1520 | kit:paid-scan |
| tui-state-setup-quit | Setup structural step setup.quit | crates/squad-cli/src/wizard.rs:253 | pty:keyboard_contract_setup_root_routes_and_terminal_restoration |
| tui-state-setup-scan | Setup structural step setup.scan | crates/squad-cli/src/wizard.rs:1155 | slice-c:setup-scan-free |
| tui-state-setup-unavailable | Setup structural step setup.unavailable | crates/squad-cli/src/wizard/unavailable.rs:83 | slice-d:setup-unavailable |
| tui-state-terminal-small | terminal.small | crates/squad-tui/src/review_state.rs:41 | navigation |
| tui-state-theme-picker | theme.picker | crates/squad-tui/src/review_state.rs:45 | themes |
| tui-state-wizard-expert-offer | wizard.expert_offer | crates/squad-tui/src/review_state.rs:56 | slice-c:guided-offer |
| tui-state-wizard-input | wizard.input | crates/squad-tui/src/review_state.rs:54 | mode:tournament |
| tui-state-wizard-modes | wizard.modes | crates/squad-tui/src/review_state.rs:53 | mode:tournament |
| tui-state-wizard-participants | wizard.participants | crates/squad-tui/src/review_state.rs:309 | mode:tournament |
| tui-state-wizard-start | wizard.start | crates/squad-tui/src/review_state.rs:52 | mode:tournament |
| tui-theme-catppuccin-latte | Apply catppuccin-latte and render screen | crates/squad-tui/src/theme/builtins.rs:15 | themes |
| tui-theme-catppuccin-mocha | Apply catppuccin-mocha and render screen | crates/squad-tui/src/theme/builtins.rs:14 | themes |
| tui-theme-dark | Apply dark and render screen | crates/squad-tui/src/theme/data.rs:344 | themes |
| tui-theme-dracula | Apply dracula and render screen | crates/squad-tui/src/theme/builtins.rs:2 | themes |
| tui-theme-everforest-dark | Apply everforest-dark and render screen | crates/squad-tui/src/theme/builtins.rs:10 | themes |
| tui-theme-github-dark | Apply github-dark and render screen | crates/squad-tui/src/theme/builtins.rs:12 | themes |
| tui-theme-github-light | Apply github-light and render screen | crates/squad-tui/src/theme/builtins.rs:13 | themes |
| tui-theme-gruvbox-dark | Apply gruvbox-dark and render screen | crates/squad-tui/src/theme/builtins.rs:3 | themes |
| tui-theme-gruvbox-light | Apply gruvbox-light and render screen | crates/squad-tui/src/theme/builtins.rs:4 | themes |
| tui-theme-kanagawa | Apply kanagawa and render screen | crates/squad-tui/src/theme/builtins.rs:11 | themes |
| tui-theme-light | Apply light and render screen | crates/squad-tui/src/theme/data.rs:344 | themes |
| tui-theme-mono | Apply mono and render screen | crates/squad-tui/src/theme/data.rs:344 | themes |
| tui-theme-monokai | Apply monokai and render screen | crates/squad-tui/src/theme/builtins.rs:17 | themes |
| tui-theme-nord | Apply nord and render screen | crates/squad-tui/src/theme/builtins.rs:5 | themes |
| tui-theme-one-dark | Apply one-dark and render screen | crates/squad-tui/src/theme/builtins.rs:16 | themes |
| tui-theme-rose-pine | Apply rose-pine and render screen | crates/squad-tui/src/theme/builtins.rs:9 | themes |
| tui-theme-solarized-dark | Apply solarized-dark and render screen | crates/squad-tui/src/theme/builtins.rs:6 | themes |
| tui-theme-solarized-light | Apply solarized-light and render screen | crates/squad-tui/src/theme/builtins.rs:7 | themes |
| tui-theme-tokyo-night | Apply tokyo-night and render screen | crates/squad-tui/src/theme/builtins.rs:8 | themes |
