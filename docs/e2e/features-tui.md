# Terminal UI end-to-end inventory

## Open release requirements

- Session rename and delete have no interactive implementation in `session_picker.rs`.
- GAP means no asserted executable journey is currently mapped. It is a release failure, never a pass.
- A test mapping names an executable assertion, not evidence that the current candidate passed it. See runner `results.json` for execution status.
- Existing PTY help/chain coverage: `crates/squad-cli/tests/pty.rs:2336`, `:2529`, `:2592`; `crates/squad-cli/tests/support/guided_pty.rs:134`, `:330`, `:426`. These run in the workspace gate; they do not prove an arbitrary supplied binary.

457 feature rows; 118 mapped to candidate journeys; 339 GAP rows.

Run `scripts/e2e/run-tui.sh BINARY`; `--fast` selects smoke journeys. Full mode journeys are long (both 80x24 and 120x36). The fixture executable must be next to BINARY at `examples/mock_openrouter`. Evidence lives outside Git; every feature receives PASS, FAIL, GAP or NOT_RUN in JSON. Full release mode exits nonzero with GAP/NOT_RUN.

Staleness: `cargo test -p squad-tui --test e2e_inventory` checks this table against code and the source lock. The lock deliberately also flags changed handlers, unregistered keys, and new Rust modules. Review changes, then run `python3 scripts/e2e/tui_inventory.py --write`.

| Feature ID | Behavior | Code | Candidate journey |
|---|---|---|---|
| tui-binding-0- | Canonical binding $ | crates/squad-tui/src/help/bindings.rs:72 | GAP |
| tui-binding-1- | Canonical binding @ | crates/squad-tui/src/help/bindings.rs:80 | GAP |
| tui-binding-10-ctrl-g | Canonical binding Ctrl+G | crates/squad-tui/src/help/bindings.rs:150 | GAP |
| tui-binding-11-ctrl-p | Canonical binding Ctrl+P | crates/squad-tui/src/help/bindings.rs:157 | GAP |
| tui-binding-12-ctrl-l | Canonical binding Ctrl+L | crates/squad-tui/src/help/bindings.rs:164 | GAP |
| tui-binding-13-ctrl-z | Canonical binding Ctrl+Z | crates/squad-tui/src/help/bindings.rs:171 | GAP |
| tui-binding-14-f1 | Canonical binding F1 | crates/squad-tui/src/help/bindings.rs:178 | GAP |
| tui-binding-15- | Canonical binding ? | crates/squad-tui/src/help/bindings.rs:179 | GAP |
| tui-binding-16-esc | Canonical binding Esc | crates/squad-tui/src/help/bindings.rs:180 | GAP |
| tui-binding-17-f6 | Canonical binding F6 | crates/squad-tui/src/help/bindings.rs:187 | GAP |
| tui-binding-18-f8 | Canonical binding F8 | crates/squad-tui/src/help/bindings.rs:188 | GAP |
| tui-binding-19-f7 | Canonical binding F7 | crates/squad-tui/src/help/bindings.rs:189 | GAP |
| tui-binding-2-alt-o | Canonical binding Alt+o | crates/squad-tui/src/help/bindings.rs:88 | GAP |
| tui-binding-20-f5 | Canonical binding F5 | crates/squad-tui/src/help/bindings.rs:190 | GAP |
| tui-binding-21-f9 | Canonical binding F9 | crates/squad-tui/src/help/bindings.rs:191 | GAP |
| tui-binding-22-f12 | Canonical binding F12 | crates/squad-tui/src/help/bindings.rs:192 | GAP |
| tui-binding-23-pgup | Canonical binding PgUp | crates/squad-tui/src/help/bindings.rs:193 | GAP |
| tui-binding-24-pgdn | Canonical binding PgDn | crates/squad-tui/src/help/bindings.rs:194 | GAP |
| tui-binding-25-end | Canonical binding End | crates/squad-tui/src/help/bindings.rs:195 | GAP |
| tui-binding-26-ctrl-f | Canonical binding Ctrl+F | crates/squad-tui/src/help/bindings.rs:196 | GAP |
| tui-binding-27-ctrl-y | Canonical binding Ctrl+Y | crates/squad-tui/src/help/bindings.rs:197 | GAP |
| tui-binding-28-ctrl-c | Canonical binding Ctrl+C | crates/squad-tui/src/help/bindings.rs:198 | GAP |
| tui-binding-29-up | Canonical binding Up | crates/squad-tui/src/help/bindings.rs:205 | GAP |
| tui-binding-3-e | Canonical binding e | crates/squad-tui/src/help/bindings.rs:96 | GAP |
| tui-binding-30-down | Canonical binding Down | crates/squad-tui/src/help/bindings.rs:206 | GAP |
| tui-binding-31-enter | Canonical binding Enter | crates/squad-tui/src/help/bindings.rs:207 | GAP |
| tui-binding-32- | Canonical binding / | crates/squad-tui/src/help/bindings.rs:208 | GAP |
| tui-binding-33-ctrl-u | Canonical binding Ctrl+U | crates/squad-tui/src/help/bindings.rs:209 | GAP |
| tui-binding-34-tab | Canonical binding Tab | crates/squad-tui/src/help/bindings.rs:216 | GAP |
| tui-binding-35-space | Canonical binding Space | crates/squad-tui/src/help/bindings.rs:217 | GAP |
| tui-binding-36-t | Canonical binding t | crates/squad-tui/src/help/bindings.rs:218 | GAP |
| tui-binding-37-r | Canonical binding r | crates/squad-tui/src/help/bindings.rs:219 | GAP |
| tui-binding-38-x | Canonical binding x | crates/squad-tui/src/help/bindings.rs:226 | GAP |
| tui-binding-39-y | Canonical binding y | crates/squad-tui/src/help/bindings.rs:227 | GAP |
| tui-binding-4-f | Canonical binding f | crates/squad-tui/src/help/bindings.rs:104 | GAP |
| tui-binding-40-n | Canonical binding n | crates/squad-tui/src/help/bindings.rs:228 | GAP |
| tui-binding-41-alt-up | Canonical binding Alt+Up | crates/squad-tui/src/help/bindings.rs:229 | GAP |
| tui-binding-42-alt-down | Canonical binding Alt+Down | crates/squad-tui/src/help/bindings.rs:236 | GAP |
| tui-binding-43-shift-enter | Canonical binding Shift+Enter | crates/squad-tui/src/help/bindings.rs:243 | GAP |
| tui-binding-44-ctrl-w | Canonical binding Ctrl+W | crates/squad-tui/src/help/bindings.rs:250 | GAP |
| tui-binding-45-ctrl-k | Canonical binding Ctrl+K | crates/squad-tui/src/help/bindings.rs:257 | GAP |
| tui-binding-46-ctrl-e | Canonical binding Ctrl+E | crates/squad-tui/src/help/bindings.rs:264 | GAP |
| tui-binding-47-ctrl-j | Canonical binding Ctrl+J | crates/squad-tui/src/help/bindings.rs:273 | GAP |
| tui-binding-48-alt-enter | Canonical binding Alt+Enter | crates/squad-tui/src/help/bindings.rs:281 | GAP |
| tui-binding-49-up-down | Canonical binding Up / Down | crates/squad-tui/src/help/bindings.rs:289 | GAP |
| tui-binding-5-u | Canonical binding u | crates/squad-tui/src/help/bindings.rs:112 | GAP |
| tui-binding-50-esc | Canonical binding Esc | crates/squad-tui/src/help/bindings.rs:297 | GAP |
| tui-binding-51-ctrl-a | Canonical binding Ctrl+A | crates/squad-tui/src/help/bindings.rs:305 | GAP |
| tui-binding-52-shift-left | Canonical binding Shift+Left | crates/squad-tui/src/help/bindings.rs:313 | GAP |
| tui-binding-53-shift-right | Canonical binding Shift+Right | crates/squad-tui/src/help/bindings.rs:321 | GAP |
| tui-binding-54-shift-up | Canonical binding Shift+Up | crates/squad-tui/src/help/bindings.rs:329 | GAP |
| tui-binding-55-shift-down | Canonical binding Shift+Down | crates/squad-tui/src/help/bindings.rs:337 | GAP |
| tui-binding-56-shift-home | Canonical binding Shift+Home | crates/squad-tui/src/help/bindings.rs:345 | GAP |
| tui-binding-57-shift-end | Canonical binding Shift+End | crates/squad-tui/src/help/bindings.rs:353 | GAP |
| tui-binding-58-shift-tab | Canonical binding Shift+Tab | crates/squad-tui/src/help/bindings.rs:361 | GAP |
| tui-binding-59-mouse-wheel | Canonical binding Mouse wheel | crates/squad-tui/src/help/bindings.rs:369 | GAP |
| tui-binding-6-s | Canonical binding s | crates/squad-tui/src/help/bindings.rs:120 | GAP |
| tui-binding-60-left-click | Canonical binding Left click | crates/squad-tui/src/help/bindings.rs:377 | GAP |
| tui-binding-61-ctrl-r | Canonical binding Ctrl+R | crates/squad-tui/src/help/bindings.rs:385 | GAP |
| tui-binding-62-g | Canonical binding g | crates/squad-tui/src/help/bindings.rs:393 | GAP |
| tui-binding-63-q | Canonical binding q | crates/squad-tui/src/help/bindings.rs:401 | GAP |
| tui-binding-64-q | Canonical binding q | crates/squad-tui/src/help/bindings.rs:409 | GAP |
| tui-binding-65-q | Canonical binding q | crates/squad-tui/src/help/bindings.rs:417 | GAP |
| tui-binding-66-q | Canonical binding q | crates/squad-tui/src/help/bindings.rs:425 | GAP |
| tui-binding-67-q | Canonical binding q | crates/squad-tui/src/help/bindings.rs:433 | GAP |
| tui-binding-68-q | Canonical binding q | crates/squad-tui/src/help/bindings.rs:441 | GAP |
| tui-binding-69-tab | Canonical binding Tab | crates/squad-tui/src/help/bindings.rs:449 | GAP |
| tui-binding-7-j | Canonical binding j | crates/squad-tui/src/help/bindings.rs:128 | GAP |
| tui-binding-70-left | Canonical binding Left | crates/squad-tui/src/help/bindings.rs:457 | GAP |
| tui-binding-71-right | Canonical binding Right | crates/squad-tui/src/help/bindings.rs:465 | GAP |
| tui-binding-72-home | Canonical binding Home | crates/squad-tui/src/help/bindings.rs:473 | GAP |
| tui-binding-73-backspace | Canonical binding Backspace | crates/squad-tui/src/help/bindings.rs:481 | GAP |
| tui-binding-74-delete | Canonical binding Delete | crates/squad-tui/src/help/bindings.rs:489 | GAP |
| tui-binding-75-f | Canonical binding f | crates/squad-tui/src/help/bindings.rs:497 | GAP |
| tui-binding-76-a | Canonical binding a | crates/squad-tui/src/help/bindings.rs:505 | GAP |
| tui-binding-77-w | Canonical binding w | crates/squad-tui/src/help/bindings.rs:513 | GAP |
| tui-binding-78-d | Canonical binding d | crates/squad-tui/src/help/bindings.rs:521 | GAP |
| tui-binding-79-home | Canonical binding Home | crates/squad-tui/src/help/bindings.rs:529 | GAP |
| tui-binding-8-k | Canonical binding k | crates/squad-tui/src/help/bindings.rs:136 | GAP |
| tui-binding-80-g | Canonical binding g | crates/squad-tui/src/help/bindings.rs:537 | GAP |
| tui-binding-81-end | Canonical binding End | crates/squad-tui/src/help/bindings.rs:545 | GAP |
| tui-binding-82-g | Canonical binding G | crates/squad-tui/src/help/bindings.rs:553 | GAP |
| tui-binding-9-0 | Canonical binding 0 | crates/squad-tui/src/help/bindings.rs:144 | GAP |
| tui-cancel-mid-run | Cancel active work and complete retry | crates/squad-tui/src/now_what.rs:1 | GAP |
| tui-chain-free | Enter-only free chain through saved PRD and reader | crates/squad-tui/src/plan_chain.rs:1 | GAP |
| tui-chain-prd-budget | Enter-only paid chain with insufficient PRD budget recovers | crates/squad-tui/src/followup_recovery.rs:1 | GAP |
| tui-chain-small-context | Enter-only paid small-context chain recovers | crates/squad-tui/src/followup_recovery.rs:1 | GAP |
| tui-guided-expert | Ctrl+G persists expert/guided preference | crates/squad-tui/src/guided.rs:1 | navigation |
| tui-help-account-credits | Help topic account-credits opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:171 | GAP |
| tui-help-actions | Help topic actions opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:92 | GAP |
| tui-help-admission-wait | Help topic admission-wait opens and returns to origin | crates/squad-tui/src/help/content/room.rs:227 | GAP |
| tui-help-bass-ackwards-prd | Help topic bass_ackwards_prd opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:540 | GAP |
| tui-help-blow-it-up | Help topic blow_it_up opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:327 | GAP |
| tui-help-case | Help topic case opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:107 | GAP |
| tui-help-catalog-wait | Help topic catalog-wait opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:155 | GAP |
| tui-help-census | Help topic census opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:93 | GAP |
| tui-help-censusreport | Help topic censusreport opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:124 | GAP |
| tui-help-commands | Help topic commands opens and returns to origin | crates/squad-tui/src/help/content/room.rs:167 | GAP |
| tui-help-composer | Help topic composer opens and returns to origin | crates/squad-tui/src/help/content/room.rs:4 | GAP |
| tui-help-confirm | Help topic confirm opens and returns to origin | crates/squad-tui/src/help/content/room.rs:69 | GAP |
| tui-help-contest-readiness | Help topic contest-readiness opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:190 | GAP |
| tui-help-crosscheck | Help topic crosscheck opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:122 | GAP |
| tui-help-crosscheckreport | Help topic crosscheckreport opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:144 | GAP |
| tui-help-debate | Help topic debate opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:4 | GAP |
| tui-help-debug | Help topic debug opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:421 | GAP |
| tui-help-debug-panel | Help topic debug-panel opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:18 | GAP |
| tui-help-decide | Help topic decide opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:269 | GAP |
| tui-help-detail | Help topic detail opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:42 | GAP |
| tui-help-error | Help topic error opens and returns to origin | crates/squad-tui/src/help/content/errors.rs:4 | GAP |
| tui-help-exportpath | Help topic exportpath opens and returns to origin | crates/squad-tui/src/help/content/room.rs:114 | GAP |
| tui-help-followup-approval | Help topic followup-approval opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:142 | GAP |
| tui-help-forecast | Help topic forecast opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:240 | GAP |
| tui-help-forge | Help topic forge opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:211 | GAP |
| tui-help-grid | Help topic grid opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:30 | GAP |
| tui-help-grill | Help topic grill opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:33 | GAP |
| tui-help-guided-break | Help topic guided-break opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:46 | GAP |
| tui-help-guided-build | Help topic guided-build opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:27 | GAP |
| tui-help-guided-material | Help topic guided-material opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:65 | GAP |
| tui-help-guided-menus | Help topic guided-menus opens and returns to origin | crates/squad-tui/src/help/content/room.rs:200 | GAP |
| tui-help-guided-offer | Help topic guided-offer opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:99 | GAP |
| tui-help-guided-participants | Help topic guided-participants opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:82 | GAP |
| tui-help-guided-start | Help topic guided-start opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:8 | GAP |
| tui-help-humanstep | Help topic humanstep opens and returns to origin | crates/squad-tui/src/help/content/room.rs:144 | GAP |
| tui-help-key-check | Help topic key-check opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:139 | GAP |
| tui-help-missingkey | Help topic missingkey opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:17 | GAP |
| tui-help-model-scan | Help topic model-scan opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:124 | GAP |
| tui-help-models | Help topic models opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:71 | GAP |
| tui-help-negative-nancy | Help topic negative_nancy opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:356 | GAP |
| tui-help-negotiate | Help topic negotiate opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:298 | GAP |
| tui-help-palette | Help topic palette opens and returns to origin | crates/squad-tui/src/help/content/palette.rs:7 | GAP |
| tui-help-participants | Help topic participants opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:4 | GAP |
| tui-help-patch-running | Help topic patch_running opens and returns to origin | crates/squad-tui/src/help/content/room.rs:310 | GAP |
| tui-help-pick | Help topic pick opens and returns to origin | crates/squad-tui/src/help/content/room.rs:132 | GAP |
| tui-help-ping | Help topic ping opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:91 | GAP |
| tui-help-probe | Help topic probe opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:181 | GAP |
| tui-help-probereport | Help topic probereport opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:184 | GAP |
| tui-help-quit-confirm | Help topic quit-confirm opens and returns to origin | crates/squad-tui/src/help/content/room.rs:83 | GAP |
| tui-help-rank | Help topic rank opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:481 | GAP |
| tui-help-read-result | Help topic read-result opens and returns to origin | crates/squad-tui/src/help/content/room.rs:243 | GAP |
| tui-help-readback | Help topic readback opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:391 | GAP |
| tui-help-reports | Help topic reports opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:78 | GAP |
| tui-help-result-menu | Help topic result-menu opens and returns to origin | crates/squad-tui/src/help/content/guided.rs:118 | GAP |
| tui-help-retry | Help topic retry opens and returns to origin | crates/squad-tui/src/help/content/errors.rs:26 | GAP |
| tui-help-roomlocked | Help topic roomlocked opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:43 | GAP |
| tui-help-scan-approval | Help topic scan-approval opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:107 | GAP |
| tui-help-search | Help topic search opens and returns to origin | crates/squad-tui/src/help/content/room.rs:37 | GAP |
| tui-help-sessions | Help topic sessions opens and returns to origin | crates/squad-tui/src/help/content/room.rs:189 | GAP |
| tui-help-settings | Help topic settings opens and returns to origin | crates/squad-tui/src/help/content/room.rs:178 | GAP |
| tui-help-setup-key | Help topic setup-key opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:56 | GAP |
| tui-help-startup | Help topic startup opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:4 | GAP |
| tui-help-status-details | Help topic status-details opens and returns to origin | crates/squad-tui/src/help/content/room.rs:290 | GAP |
| tui-help-survey | Help topic survey opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:152 | GAP |
| tui-help-surveyreport | Help topic surveyreport opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:164 | GAP |
| tui-help-theme-picker | Help topic theme-picker opens and returns to origin | crates/squad-tui/src/help/content/room.rs:270 | GAP |
| tui-help-toosmall | Help topic toosmall opens and returns to origin | crates/squad-tui/src/help/content/startup.rs:30 | GAP |
| tui-help-tournament | Help topic tournament opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:63 | GAP |
| tui-help-trace | Help topic trace opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:451 | GAP |
| tui-help-traceclaim | Help topic traceclaim opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:54 | GAP |
| tui-help-transcript | Help topic transcript opens and returns to origin | crates/squad-tui/src/help/content/room.rs:20 | GAP |
| tui-help-tune | Help topic tune opens and returns to origin | crates/squad-tui/src/help/content/modes.rs:510 | GAP |
| tui-help-typeahead | Help topic typeahead opens and returns to origin | crates/squad-tui/src/help/content/room.rs:53 | GAP |
| tui-help-verdict | Help topic verdict opens and returns to origin | crates/squad-tui/src/help/content/panels.rs:66 | GAP |
| tui-hint-creditslink-0-enter | Enter: Back to recovery options | crates/squad-tui/src/help/content/startup.rs:170 | GAP |
| tui-hint-creditslink-1-esc | Esc: Back to recovery options | crates/squad-tui/src/help/content/startup.rs:170 | GAP |
| tui-hint-creditslink-2-q | q: Quit | crates/squad-tui/src/help/content/startup.rs:170 | GAP |
| tui-hint-creditslink-3-f1 | F1: Help | crates/squad-tui/src/help/content/startup.rs:170 | GAP |
| tui-hint-creditslink-4-ctrl-c | Ctrl+C: Exit | crates/squad-tui/src/help/content/startup.rs:170 | GAP |
| tui-hint-followupconfirm-0-up | Up: Previous choice | crates/squad-tui/src/help/content/guided.rs:141 | GAP |
| tui-hint-followupconfirm-1-down | Down: Next choice | crates/squad-tui/src/help/content/guided.rs:141 | GAP |
| tui-hint-followupconfirm-2-enter | Enter: Choose the highlighted option | crates/squad-tui/src/help/content/guided.rs:141 | GAP |
| tui-hint-followupconfirm-3-y | y: Continue to admission | crates/squad-tui/src/help/content/guided.rs:141 | GAP |
| tui-hint-followupconfirm-4-q | q: Back to the result | crates/squad-tui/src/help/content/guided.rs:141 | GAP |
| tui-hint-followupconfirm-5-esc | Esc: Back to the result | crates/squad-tui/src/help/content/guided.rs:141 | GAP |
| tui-hint-followupconfirm-6-f1 | F1: Help | crates/squad-tui/src/help/content/guided.rs:141 | GAP |
| tui-hint-followupconfirm-7-ctrl-c | Ctrl+C: Exit Squad | crates/squad-tui/src/help/content/guided.rs:141 | GAP |
| tui-hint-guidedmenus-0-enter | Enter: Choose / next / start | crates/squad-tui/src/help/content/room.rs:199 | GAP |
| tui-hint-guidedmenus-1-esc | Esc: Back / plain chat | crates/squad-tui/src/help/content/room.rs:199 | GAP |
| tui-hint-guidedmenus-2-ctrl-g | Ctrl+G: Toggle expert mode | crates/squad-tui/src/help/content/room.rs:199 | GAP |
| tui-hint-guidedmenus-3-f1 | F1: Open help | crates/squad-tui/src/help/content/room.rs:199 | GAP |
| tui-hint-guidedmenus-4- | ?: Help outside text fields | crates/squad-tui/src/help/content/room.rs:199 | GAP |
| tui-hint-guidedmenus-5-tab | Tab: Expand compact action menu | crates/squad-tui/src/help/content/room.rs:199 | GAP |
| tui-hint-guidedmenus-6-q | q: Quit root / back from submenu | crates/squad-tui/src/help/content/room.rs:199 | GAP |
| tui-hint-guidedmenus-7-ctrl-c | Ctrl+C: Cancel work; otherwise quit | crates/squad-tui/src/help/content/room.rs:199 | GAP |
| tui-hint-patchrunning-0-enter | Enter: Keep waiting | crates/squad-tui/src/help/content/room.rs:309 | GAP |
| tui-hint-patchrunning-1-esc | Esc: Press twice to stop active work | crates/squad-tui/src/help/content/room.rs:309 | GAP |
| tui-hint-patchrunning-2-f1 | F1: Help | crates/squad-tui/src/help/content/room.rs:309 | GAP |
| tui-hint-patchrunning-3-ctrl-c | Ctrl+C: Quit choices | crates/squad-tui/src/help/content/room.rs:309 | GAP |
| tui-hint-readinessgate-0-up | Up: Previous choice | crates/squad-tui/src/help/content/startup.rs:189 | GAP |
| tui-hint-readinessgate-1-down | Down: Next choice | crates/squad-tui/src/help/content/startup.rs:189 | GAP |
| tui-hint-readinessgate-2-enter | Enter: Choose the highlighted option | crates/squad-tui/src/help/content/startup.rs:189 | GAP |
| tui-hint-readinessgate-3-esc | Esc: Cancel this contest request | crates/squad-tui/src/help/content/startup.rs:189 | GAP |
| tui-hint-readinessgate-4-f1 | F1: Help | crates/squad-tui/src/help/content/startup.rs:189 | GAP |
| tui-hint-readinessgate-5-ctrl-c | Ctrl+C: Exit Squad | crates/squad-tui/src/help/content/startup.rs:189 | GAP |
| tui-hint-resultreader-0-up | Up: Read earlier lines | crates/squad-tui/src/help/content/room.rs:242 | GAP |
| tui-hint-resultreader-1-down | Down: Read later lines | crates/squad-tui/src/help/content/room.rs:242 | GAP |
| tui-hint-resultreader-10-ctrl-c | Ctrl+C: Exit Squad | crates/squad-tui/src/help/content/room.rs:242 | GAP |
| tui-hint-resultreader-2-pgup | PgUp: Read the previous page | crates/squad-tui/src/help/content/room.rs:242 | GAP |
| tui-hint-resultreader-3-pgdn | PgDn: Read the next page | crates/squad-tui/src/help/content/room.rs:242 | GAP |
| tui-hint-resultreader-4-home | Home: Start of document (also g) | crates/squad-tui/src/help/content/room.rs:242 | GAP |
| tui-hint-resultreader-5-g | g: Start of document | crates/squad-tui/src/help/content/room.rs:242 | GAP |
| tui-hint-resultreader-6-end | End: End of document (also G) | crates/squad-tui/src/help/content/room.rs:242 | GAP |
| tui-hint-resultreader-7-g | G: End of document | crates/squad-tui/src/help/content/room.rs:242 | GAP |
| tui-hint-resultreader-8-esc | Esc: Back to result options | crates/squad-tui/src/help/content/room.rs:242 | GAP |
| tui-hint-resultreader-9-f1 | F1: Help | crates/squad-tui/src/help/content/room.rs:242 | GAP |
| tui-hint-scanconsent-0-f | f: Scan free models | crates/squad-tui/src/help/content/startup.rs:106 | GAP |
| tui-hint-scanconsent-1-a | a: Approve paid checks | crates/squad-tui/src/help/content/startup.rs:106 | GAP |
| tui-hint-scanconsent-2-esc | Esc: Back to key | crates/squad-tui/src/help/content/startup.rs:106 | GAP |
| tui-hint-scanconsent-3-q | q: Back to key | crates/squad-tui/src/help/content/startup.rs:106 | GAP |
| tui-hint-scanconsent-4- | ?: Help | crates/squad-tui/src/help/content/startup.rs:106 | GAP |
| tui-hint-statusdetails-0-up | Up: Scroll up | crates/squad-tui/src/help/content/room.rs:289 | GAP |
| tui-hint-statusdetails-1-down | Down: Scroll down | crates/squad-tui/src/help/content/room.rs:289 | GAP |
| tui-hint-statusdetails-2-pgup | PgUp: Previous page | crates/squad-tui/src/help/content/room.rs:289 | GAP |
| tui-hint-statusdetails-3-pgdn | PgDn: Next page | crates/squad-tui/src/help/content/room.rs:289 | GAP |
| tui-hint-statusdetails-4-esc | Esc: Close details | crates/squad-tui/src/help/content/room.rs:289 | GAP |
| tui-hint-statusdetails-5-f1 | F1: Help | crates/squad-tui/src/help/content/room.rs:289 | GAP |
| tui-hint-themepicker-0-up | Up: Preview the previous theme | crates/squad-tui/src/help/content/room.rs:269 | GAP |
| tui-hint-themepicker-1-down | Down: Preview the next theme | crates/squad-tui/src/help/content/room.rs:269 | GAP |
| tui-hint-themepicker-2-enter | Enter: Keep the previewed theme | crates/squad-tui/src/help/content/room.rs:269 | GAP |
| tui-hint-themepicker-3-esc | Esc: Restore the previous theme | crates/squad-tui/src/help/content/room.rs:269 | GAP |
| tui-hint-themepicker-4-f1 | F1: Help | crates/squad-tui/src/help/content/room.rs:269 | GAP |
| tui-hint-themepicker-5-ctrl-c | Ctrl+C: Exit Squad | crates/squad-tui/src/help/content/room.rs:269 | GAP |
| tui-mode-alias-why-it-fails | Negative Nancy alias | crates/squad-tui/src/typeahead.rs:36 | GAP |
| tui-mode-bass_ackwards_prd-failure | bass_ackwards_prd: failure | crates/squad-tui/src/typeahead.rs:21 | GAP |
| tui-mode-bass_ackwards_prd-input | bass_ackwards_prd: input | crates/squad-tui/src/typeahead.rs:21 | mode:bass_ackwards_prd |
| tui-mode-bass_ackwards_prd-pause | bass_ackwards_prd: pause | crates/squad-tui/src/typeahead.rs:21 | GAP |
| tui-mode-bass_ackwards_prd-reader | bass_ackwards_prd: reader | crates/squad-tui/src/typeahead.rs:21 | mode:bass_ackwards_prd |
| tui-mode-bass_ackwards_prd-result | bass_ackwards_prd: result | crates/squad-tui/src/typeahead.rs:21 | mode:bass_ackwards_prd |
| tui-mode-bass_ackwards_prd-resume | bass_ackwards_prd: resume | crates/squad-tui/src/typeahead.rs:21 | mode:bass_ackwards_prd |
| tui-mode-bass_ackwards_prd-running | bass_ackwards_prd: running | crates/squad-tui/src/typeahead.rs:21 | GAP |
| tui-mode-bass_ackwards_prd-save | bass_ackwards_prd: save | crates/squad-tui/src/typeahead.rs:21 | mode:bass_ackwards_prd |
| tui-mode-blow_it_up-failure | blow_it_up: failure | crates/squad-tui/src/typeahead.rs:29 | GAP |
| tui-mode-blow_it_up-input | blow_it_up: input | crates/squad-tui/src/typeahead.rs:29 | mode:blow_it_up |
| tui-mode-blow_it_up-pause | blow_it_up: pause | crates/squad-tui/src/typeahead.rs:29 | GAP |
| tui-mode-blow_it_up-reader | blow_it_up: reader | crates/squad-tui/src/typeahead.rs:29 | mode:blow_it_up |
| tui-mode-blow_it_up-result | blow_it_up: result | crates/squad-tui/src/typeahead.rs:29 | mode:blow_it_up |
| tui-mode-blow_it_up-resume | blow_it_up: resume | crates/squad-tui/src/typeahead.rs:29 | mode:blow_it_up |
| tui-mode-blow_it_up-running | blow_it_up: running | crates/squad-tui/src/typeahead.rs:29 | GAP |
| tui-mode-blow_it_up-save | blow_it_up: save | crates/squad-tui/src/typeahead.rs:29 | mode:blow_it_up |
| tui-mode-census-failure | census: failure | crates/squad-tui/src/typeahead.rs:27 | GAP |
| tui-mode-census-input | census: input | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-census-pause | census: pause | crates/squad-tui/src/typeahead.rs:27 | GAP |
| tui-mode-census-reader | census: reader | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-census-result | census: result | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-census-resume | census: resume | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-census-running | census: running | crates/squad-tui/src/typeahead.rs:27 | GAP |
| tui-mode-census-save | census: save | crates/squad-tui/src/typeahead.rs:27 | mode:census |
| tui-mode-crosscheck-failure | crosscheck: failure | crates/squad-tui/src/typeahead.rs:44 | GAP |
| tui-mode-crosscheck-input | crosscheck: input | crates/squad-tui/src/typeahead.rs:44 | mode:crosscheck |
| tui-mode-crosscheck-pause | crosscheck: pause | crates/squad-tui/src/typeahead.rs:44 | GAP |
| tui-mode-crosscheck-reader | crosscheck: reader | crates/squad-tui/src/typeahead.rs:44 | mode:crosscheck |
| tui-mode-crosscheck-result | crosscheck: result | crates/squad-tui/src/typeahead.rs:44 | mode:crosscheck |
| tui-mode-crosscheck-resume | crosscheck: resume | crates/squad-tui/src/typeahead.rs:44 | mode:crosscheck |
| tui-mode-crosscheck-running | crosscheck: running | crates/squad-tui/src/typeahead.rs:44 | GAP |
| tui-mode-crosscheck-save | crosscheck: save | crates/squad-tui/src/typeahead.rs:44 | mode:crosscheck |
| tui-mode-debate-failure | debate: failure | crates/squad-tui/src/typeahead.rs:11 | GAP |
| tui-mode-debate-input | debate: input | crates/squad-tui/src/typeahead.rs:11 | mode:debate |
| tui-mode-debate-pause | debate: pause | crates/squad-tui/src/typeahead.rs:11 | GAP |
| tui-mode-debate-reader | debate: reader | crates/squad-tui/src/typeahead.rs:11 | mode:debate |
| tui-mode-debate-result | debate: result | crates/squad-tui/src/typeahead.rs:11 | mode:debate |
| tui-mode-debate-resume | debate: resume | crates/squad-tui/src/typeahead.rs:11 | mode:debate |
| tui-mode-debate-running | debate: running | crates/squad-tui/src/typeahead.rs:11 | GAP |
| tui-mode-debate-save | debate: save | crates/squad-tui/src/typeahead.rs:11 | mode:debate |
| tui-mode-debug-failure | debug: failure | crates/squad-tui/src/typeahead.rs:38 | GAP |
| tui-mode-debug-input | debug: input | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-debug-pause | debug: pause | crates/squad-tui/src/typeahead.rs:38 | GAP |
| tui-mode-debug-reader | debug: reader | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-debug-result | debug: result | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-debug-resume | debug: resume | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-debug-running | debug: running | crates/squad-tui/src/typeahead.rs:38 | GAP |
| tui-mode-debug-save | debug: save | crates/squad-tui/src/typeahead.rs:38 | mode:debug |
| tui-mode-decide-failure | decide: failure | crates/squad-tui/src/typeahead.rs:13 | GAP |
| tui-mode-decide-input | decide: input | crates/squad-tui/src/typeahead.rs:13 | mode:decide |
| tui-mode-decide-pause | decide: pause | crates/squad-tui/src/typeahead.rs:13 | GAP |
| tui-mode-decide-reader | decide: reader | crates/squad-tui/src/typeahead.rs:13 | mode:decide |
| tui-mode-decide-result | decide: result | crates/squad-tui/src/typeahead.rs:13 | mode:decide |
| tui-mode-decide-resume | decide: resume | crates/squad-tui/src/typeahead.rs:13 | mode:decide |
| tui-mode-decide-running | decide: running | crates/squad-tui/src/typeahead.rs:13 | GAP |
| tui-mode-decide-save | decide: save | crates/squad-tui/src/typeahead.rs:13 | mode:decide |
| tui-mode-forecast-failure | forecast: failure | crates/squad-tui/src/typeahead.rs:17 | GAP |
| tui-mode-forecast-input | forecast: input | crates/squad-tui/src/typeahead.rs:17 | mode:forecast |
| tui-mode-forecast-pause | forecast: pause | crates/squad-tui/src/typeahead.rs:17 | GAP |
| tui-mode-forecast-reader | forecast: reader | crates/squad-tui/src/typeahead.rs:17 | mode:forecast |
| tui-mode-forecast-result | forecast: result | crates/squad-tui/src/typeahead.rs:17 | mode:forecast |
| tui-mode-forecast-resume | forecast: resume | crates/squad-tui/src/typeahead.rs:17 | mode:forecast |
| tui-mode-forecast-running | forecast: running | crates/squad-tui/src/typeahead.rs:17 | GAP |
| tui-mode-forecast-save | forecast: save | crates/squad-tui/src/typeahead.rs:17 | mode:forecast |
| tui-mode-forge-failure | forge: failure | crates/squad-tui/src/typeahead.rs:10 | GAP |
| tui-mode-forge-input | forge: input | crates/squad-tui/src/typeahead.rs:10 | mode:forge |
| tui-mode-forge-pause | forge: pause | crates/squad-tui/src/typeahead.rs:10 | GAP |
| tui-mode-forge-reader | forge: reader | crates/squad-tui/src/typeahead.rs:10 | mode:forge |
| tui-mode-forge-result | forge: result | crates/squad-tui/src/typeahead.rs:10 | mode:forge |
| tui-mode-forge-resume | forge: resume | crates/squad-tui/src/typeahead.rs:10 | mode:forge |
| tui-mode-forge-running | forge: running | crates/squad-tui/src/typeahead.rs:10 | GAP |
| tui-mode-forge-save | forge: save | crates/squad-tui/src/typeahead.rs:10 | mode:forge |
| tui-mode-grill-failure | grill: failure | crates/squad-tui/src/typeahead.rs:37 | GAP |
| tui-mode-grill-input | grill: input | crates/squad-tui/src/typeahead.rs:37 | mode:grill |
| tui-mode-grill-pause | grill: pause | crates/squad-tui/src/typeahead.rs:37 | GAP |
| tui-mode-grill-reader | grill: reader | crates/squad-tui/src/typeahead.rs:37 | mode:grill |
| tui-mode-grill-result | grill: result | crates/squad-tui/src/typeahead.rs:37 | mode:grill |
| tui-mode-grill-resume | grill: resume | crates/squad-tui/src/typeahead.rs:37 | mode:grill |
| tui-mode-grill-running | grill: running | crates/squad-tui/src/typeahead.rs:37 | GAP |
| tui-mode-grill-save | grill: save | crates/squad-tui/src/typeahead.rs:37 | mode:grill |
| tui-mode-negative_nancy-failure | negative_nancy: failure | crates/squad-tui/src/typeahead.rs:33 | GAP |
| tui-mode-negative_nancy-input | negative_nancy: input | crates/squad-tui/src/typeahead.rs:33 | mode:negative_nancy |
| tui-mode-negative_nancy-pause | negative_nancy: pause | crates/squad-tui/src/typeahead.rs:33 | GAP |
| tui-mode-negative_nancy-reader | negative_nancy: reader | crates/squad-tui/src/typeahead.rs:33 | mode:negative_nancy |
| tui-mode-negative_nancy-result | negative_nancy: result | crates/squad-tui/src/typeahead.rs:33 | mode:negative_nancy |
| tui-mode-negative_nancy-resume | negative_nancy: resume | crates/squad-tui/src/typeahead.rs:33 | mode:negative_nancy |
| tui-mode-negative_nancy-running | negative_nancy: running | crates/squad-tui/src/typeahead.rs:33 | GAP |
| tui-mode-negative_nancy-save | negative_nancy: save | crates/squad-tui/src/typeahead.rs:33 | mode:negative_nancy |
| tui-mode-negotiate-failure | negotiate: failure | crates/squad-tui/src/typeahead.rs:24 | GAP |
| tui-mode-negotiate-input | negotiate: input | crates/squad-tui/src/typeahead.rs:24 | mode:negotiate |
| tui-mode-negotiate-pause | negotiate: pause | crates/squad-tui/src/typeahead.rs:24 | GAP |
| tui-mode-negotiate-reader | negotiate: reader | crates/squad-tui/src/typeahead.rs:24 | mode:negotiate |
| tui-mode-negotiate-result | negotiate: result | crates/squad-tui/src/typeahead.rs:24 | mode:negotiate |
| tui-mode-negotiate-resume | negotiate: resume | crates/squad-tui/src/typeahead.rs:24 | mode:negotiate |
| tui-mode-negotiate-running | negotiate: running | crates/squad-tui/src/typeahead.rs:24 | GAP |
| tui-mode-negotiate-save | negotiate: save | crates/squad-tui/src/typeahead.rs:24 | mode:negotiate |
| tui-mode-probe-failure | probe: failure | crates/squad-tui/src/typeahead.rs:43 | GAP |
| tui-mode-probe-input | probe: input | crates/squad-tui/src/typeahead.rs:43 | mode:probe |
| tui-mode-probe-pause | probe: pause | crates/squad-tui/src/typeahead.rs:43 | GAP |
| tui-mode-probe-reader | probe: reader | crates/squad-tui/src/typeahead.rs:43 | mode:probe |
| tui-mode-probe-result | probe: result | crates/squad-tui/src/typeahead.rs:43 | mode:probe |
| tui-mode-probe-resume | probe: resume | crates/squad-tui/src/typeahead.rs:43 | mode:probe |
| tui-mode-probe-running | probe: running | crates/squad-tui/src/typeahead.rs:43 | GAP |
| tui-mode-probe-save | probe: save | crates/squad-tui/src/typeahead.rs:43 | mode:probe |
| tui-mode-rank-failure | rank: failure | crates/squad-tui/src/typeahead.rs:25 | GAP |
| tui-mode-rank-input | rank: input | crates/squad-tui/src/typeahead.rs:25 | mode:rank |
| tui-mode-rank-pause | rank: pause | crates/squad-tui/src/typeahead.rs:25 | GAP |
| tui-mode-rank-reader | rank: reader | crates/squad-tui/src/typeahead.rs:25 | mode:rank |
| tui-mode-rank-result | rank: result | crates/squad-tui/src/typeahead.rs:25 | mode:rank |
| tui-mode-rank-resume | rank: resume | crates/squad-tui/src/typeahead.rs:25 | mode:rank |
| tui-mode-rank-running | rank: running | crates/squad-tui/src/typeahead.rs:25 | GAP |
| tui-mode-rank-save | rank: save | crates/squad-tui/src/typeahead.rs:25 | mode:rank |
| tui-mode-readback-failure | readback: failure | crates/squad-tui/src/typeahead.rs:45 | GAP |
| tui-mode-readback-input | readback: input | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-readback-pause | readback: pause | crates/squad-tui/src/typeahead.rs:45 | GAP |
| tui-mode-readback-reader | readback: reader | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-readback-result | readback: result | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-readback-resume | readback: resume | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-readback-running | readback: running | crates/squad-tui/src/typeahead.rs:45 | GAP |
| tui-mode-readback-save | readback: save | crates/squad-tui/src/typeahead.rs:45 | mode:readback |
| tui-mode-survey-failure | survey: failure | crates/squad-tui/src/typeahead.rs:26 | GAP |
| tui-mode-survey-input | survey: input | crates/squad-tui/src/typeahead.rs:26 | mode:survey |
| tui-mode-survey-pause | survey: pause | crates/squad-tui/src/typeahead.rs:26 | GAP |
| tui-mode-survey-reader | survey: reader | crates/squad-tui/src/typeahead.rs:26 | mode:survey |
| tui-mode-survey-result | survey: result | crates/squad-tui/src/typeahead.rs:26 | mode:survey |
| tui-mode-survey-resume | survey: resume | crates/squad-tui/src/typeahead.rs:26 | mode:survey |
| tui-mode-survey-running | survey: running | crates/squad-tui/src/typeahead.rs:26 | GAP |
| tui-mode-survey-save | survey: save | crates/squad-tui/src/typeahead.rs:26 | mode:survey |
| tui-mode-tournament-failure | tournament: failure | crates/squad-tui/src/typeahead.rs:9 | GAP |
| tui-mode-tournament-input | tournament: input | crates/squad-tui/src/typeahead.rs:9 | mode:tournament |
| tui-mode-tournament-pause | tournament: pause | crates/squad-tui/src/typeahead.rs:9 | GAP |
| tui-mode-tournament-reader | tournament: reader | crates/squad-tui/src/typeahead.rs:9 | mode:tournament |
| tui-mode-tournament-result | tournament: result | crates/squad-tui/src/typeahead.rs:9 | mode:tournament |
| tui-mode-tournament-resume | tournament: resume | crates/squad-tui/src/typeahead.rs:9 | mode:tournament |
| tui-mode-tournament-running | tournament: running | crates/squad-tui/src/typeahead.rs:9 | GAP |
| tui-mode-tournament-save | tournament: save | crates/squad-tui/src/typeahead.rs:9 | mode:tournament |
| tui-mode-trace-failure | trace: failure | crates/squad-tui/src/typeahead.rs:40 | GAP |
| tui-mode-trace-input | trace: input | crates/squad-tui/src/typeahead.rs:40 | mode:trace |
| tui-mode-trace-pause | trace: pause | crates/squad-tui/src/typeahead.rs:40 | GAP |
| tui-mode-trace-reader | trace: reader | crates/squad-tui/src/typeahead.rs:40 | mode:trace |
| tui-mode-trace-result | trace: result | crates/squad-tui/src/typeahead.rs:40 | mode:trace |
| tui-mode-trace-resume | trace: resume | crates/squad-tui/src/typeahead.rs:40 | mode:trace |
| tui-mode-trace-running | trace: running | crates/squad-tui/src/typeahead.rs:40 | GAP |
| tui-mode-trace-save | trace: save | crates/squad-tui/src/typeahead.rs:40 | mode:trace |
| tui-mode-tune-failure | tune: failure | crates/squad-tui/src/typeahead.rs:46 | GAP |
| tui-mode-tune-input | tune: input | crates/squad-tui/src/typeahead.rs:46 | mode:tune |
| tui-mode-tune-pause | tune: pause | crates/squad-tui/src/typeahead.rs:46 | GAP |
| tui-mode-tune-reader | tune: reader | crates/squad-tui/src/typeahead.rs:46 | mode:tune |
| tui-mode-tune-result | tune: result | crates/squad-tui/src/typeahead.rs:46 | mode:tune |
| tui-mode-tune-resume | tune: resume | crates/squad-tui/src/typeahead.rs:46 | mode:tune |
| tui-mode-tune-running | tune: running | crates/squad-tui/src/typeahead.rs:46 | GAP |
| tui-mode-tune-save | tune: save | crates/squad-tui/src/typeahead.rs:46 | mode:tune |
| tui-no-color | NO_COLOR renders without colour SGR | crates/squad-tui/src/fx/caps.rs:1 | no-color |
| tui-palette-insert | Palette effect Insert | crates/squad-tui/src/palette.rs:1 | GAP |
| tui-palette-key | Palette effect Key | crates/squad-tui/src/palette.rs:1 | GAP |
| tui-palette-local | Palette effect Local | crates/squad-tui/src/palette.rs:1 | GAP |
| tui-palette-sessions | Palette effect Sessions | crates/squad-tui/src/palette.rs:1 | GAP |
| tui-palette-theme | Palette effect Theme | crates/squad-tui/src/palette.rs:1 | GAP |
| tui-palette-topic | Palette effect Topic | crates/squad-tui/src/palette.rs:1 | GAP |
| tui-result-action-ask | Result/recovery action Ask | crates/squad-tui/src/now_what.rs:30 | GAP |
| tui-result-action-back | Result/recovery action Back | crates/squad-tui/src/now_what.rs:35 | GAP |
| tui-result-action-blowup | Result/recovery action BlowUp | crates/squad-tui/src/now_what.rs:23 | GAP |
| tui-result-action-chainfolder | Result/recovery action ChainFolder | crates/squad-tui/src/now_what.rs:39 | GAP |
| tui-result-action-checkkey | Result/recovery action CheckKey | crates/squad-tui/src/now_what.rs:32 | GAP |
| tui-result-action-errordetails | Result/recovery action ErrorDetails | crates/squad-tui/src/now_what.rs:22 | GAP |
| tui-result-action-forge | Result/recovery action Forge | crates/squad-tui/src/now_what.rs:27 | GAP |
| tui-result-action-freshchain | Result/recovery action FreshChain | crates/squad-tui/src/now_what.rs:38 | GAP |
| tui-result-action-grill | Result/recovery action Grill | crates/squad-tui/src/now_what.rs:25 | GAP |
| tui-result-action-leave | Result/recovery action Leave | crates/squad-tui/src/now_what.rs:34 | GAP |
| tui-result-action-models | Result/recovery action Models | crates/squad-tui/src/now_what.rs:31 | GAP |
| tui-result-action-nancy | Result/recovery action Nancy | crates/squad-tui/src/now_what.rs:24 | GAP |
| tui-result-action-patch | Result/recovery action Patch | crates/squad-tui/src/now_what.rs:26 | GAP |
| tui-result-action-prd | Result/recovery action Prd | crates/squad-tui/src/now_what.rs:28 | GAP |
| tui-result-action-read | Result/recovery action Read | crates/squad-tui/src/now_what.rs:21 | GAP |
| tui-result-action-rematch | Result/recovery action Rematch | crates/squad-tui/src/now_what.rs:29 | GAP |
| tui-result-action-save | Result/recovery action Save | crates/squad-tui/src/now_what.rs:33 | GAP |
| tui-result-action-usesummary | Result/recovery action UseSummary | crates/squad-tui/src/now_what.rs:37 | GAP |
| tui-result-action-withoutsmallest | Result/recovery action WithoutSmallest | crates/squad-tui/src/now_what.rs:36 | GAP |
| tui-session-delete | MISSING PRODUCT FEATURE: no TUI delete control | crates/squad-tui/src/session_picker.rs:1 | GAP |
| tui-session-list | List saved sessions | crates/squad-tui/src/session_picker.rs:1 | navigation |
| tui-session-rename | MISSING PRODUCT FEATURE: no TUI rename control | crates/squad-tui/src/session_picker.rs:1 | GAP |
| tui-session-switch | Switch sessions preserving draft | crates/squad-tui/src/session_picker.rs:1 | GAP |
| tui-size-guard | Resize below 80x24, recover to same state | crates/squad-tui/src/layout.rs:1 | navigation |
| tui-slash-accept | /accept dispatched inside app | crates/squad-protocol/src/parser/parser.rs:727 | GAP |
| tui-slash-answer | /answer dispatched inside app | crates/squad-protocol/src/parser/parser.rs:715 | GAP |
| tui-slash-clear | /clear dispatched inside app | crates/squad-protocol/src/parser/parser.rs:719 | GAP |
| tui-slash-continue | /continue dispatched inside app | crates/squad-protocol/src/parser/parser.rs:726 | GAP |
| tui-slash-export | /export dispatched inside app | crates/squad-protocol/src/parser/parser.rs:724 | GAP |
| tui-slash-help | /help dispatched inside app | crates/squad-protocol/src/parser/parser.rs:723 | GAP |
| tui-slash-judge | /judge dispatched inside app | crates/squad-protocol/src/parser/parser.rs:717 | GAP |
| tui-slash-models | /models dispatched inside app | crates/squad-protocol/src/parser/parser.rs:722 | GAP |
| tui-slash-ping | /ping dispatched inside app | crates/squad-protocol/src/parser/parser.rs:721 | GAP |
| tui-slash-regen | /regen dispatched inside app | crates/squad-protocol/src/parser/parser.rs:718 | GAP |
| tui-slash-save | /save dispatched inside app | crates/squad-protocol/src/parser/parser.rs:725 | GAP |
| tui-slash-sessions | /sessions dispatched inside app | crates/squad-tui/src/typeahead.rs:77 | GAP |
| tui-slash-set | /set dispatched inside app | crates/squad-protocol/src/parser/parser.rs:714 | GAP |
| tui-slash-stop | /stop dispatched inside app | crates/squad-protocol/src/parser/parser.rs:716 | GAP |
| tui-slash-theme | /theme dispatched inside app | crates/squad-tui/src/typeahead.rs:78 | GAP |
| tui-slash-who | /who dispatched inside app | crates/squad-protocol/src/parser/parser.rs:720 | GAP |
| tui-state-contest-running | contest.running | crates/squad-tui/src/review_state.rs:61 | GAP |
| tui-state-cost-confirmation | cost.confirmation | crates/squad-tui/src/review_state.rs:59 | GAP |
| tui-state-decision-admission | decision.admission | crates/squad-tui/src/review_state.rs:58 | GAP |
| tui-state-decision-ready | decision.ready | crates/squad-tui/src/review_state.rs:60 | GAP |
| tui-state-details-status | details.status | crates/squad-tui/src/review_state.rs:47 | GAP |
| tui-state-failure-ready | failure.ready | crates/squad-tui/src/review_state.rs:62 | GAP |
| tui-state-models-details | models.details | crates/squad-tui/src/review_state.rs:49 | GAP |
| tui-state-quit-confirmation | quit.confirmation | crates/squad-tui/src/review_state.rs:67 | GAP |
| tui-state-reader-ready | reader.ready | crates/squad-tui/src/review_state.rs:57 | GAP |
| tui-state-room-ready | room.ready | crates/squad-tui/src/review_state.rs:63 | GAP |
| tui-state-terminal-small | terminal.small | crates/squad-tui/src/review_state.rs:41 | GAP |
| tui-state-theme-picker | theme.picker | crates/squad-tui/src/review_state.rs:45 | GAP |
| tui-state-wizard-expert-offer | wizard.expert_offer | crates/squad-tui/src/review_state.rs:56 | GAP |
| tui-state-wizard-input | wizard.input | crates/squad-tui/src/review_state.rs:54 | GAP |
| tui-state-wizard-modes | wizard.modes | crates/squad-tui/src/review_state.rs:53 | GAP |
| tui-state-wizard-participants | wizard.participants | crates/squad-tui/src/review_state.rs:194 | GAP |
| tui-state-wizard-start | wizard.start | crates/squad-tui/src/review_state.rs:52 | GAP |
| tui-theme-catppuccin-latte | Apply catppuccin-latte and render screen | crates/squad-tui/src/theme/builtins.rs:15 | themes |
| tui-theme-catppuccin-mocha | Apply catppuccin-mocha and render screen | crates/squad-tui/src/theme/builtins.rs:14 | themes |
| tui-theme-dark | Apply dark and render screen | crates/squad-tui/src/theme/builtins.rs:18 | themes |
| tui-theme-dracula | Apply dracula and render screen | crates/squad-tui/src/theme/builtins.rs:2 | themes |
| tui-theme-everforest-dark | Apply everforest-dark and render screen | crates/squad-tui/src/theme/builtins.rs:10 | themes |
| tui-theme-github-dark | Apply github-dark and render screen | crates/squad-tui/src/theme/builtins.rs:12 | themes |
| tui-theme-github-light | Apply github-light and render screen | crates/squad-tui/src/theme/builtins.rs:13 | themes |
| tui-theme-gruvbox-dark | Apply gruvbox-dark and render screen | crates/squad-tui/src/theme/builtins.rs:3 | themes |
| tui-theme-gruvbox-light | Apply gruvbox-light and render screen | crates/squad-tui/src/theme/builtins.rs:4 | themes |
| tui-theme-kanagawa | Apply kanagawa and render screen | crates/squad-tui/src/theme/builtins.rs:11 | themes |
| tui-theme-light | Apply light and render screen | crates/squad-tui/src/theme/builtins.rs:18 | themes |
| tui-theme-mono | Apply mono and render screen | crates/squad-tui/src/theme/builtins.rs:18 | themes |
| tui-theme-monokai | Apply monokai and render screen | crates/squad-tui/src/theme/builtins.rs:17 | themes |
| tui-theme-nord | Apply nord and render screen | crates/squad-tui/src/theme/builtins.rs:5 | themes |
| tui-theme-one-dark | Apply one-dark and render screen | crates/squad-tui/src/theme/builtins.rs:16 | themes |
| tui-theme-rose-pine | Apply rose-pine and render screen | crates/squad-tui/src/theme/builtins.rs:9 | themes |
| tui-theme-solarized-dark | Apply solarized-dark and render screen | crates/squad-tui/src/theme/builtins.rs:6 | themes |
| tui-theme-solarized-light | Apply solarized-light and render screen | crates/squad-tui/src/theme/builtins.rs:7 | themes |
| tui-theme-tokyo-night | Apply tokyo-night and render screen | crates/squad-tui/src/theme/builtins.rs:8 | themes |
