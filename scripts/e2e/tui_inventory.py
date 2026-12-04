"""Code-derived TUI inventory and deliberately conservative staleness gate.

Regenerate after reviewing a source change: python3 scripts/e2e/tui_inventory.py
--write. The source lock covers every TUI module, including newly added files;
changing a handler without revisiting its inventory cannot silently pass CI.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re

ROOT=Path(__file__).resolve().parents[2]
DOC=ROOT/'docs/e2e/features-tui.md'
LOCK=ROOT/'docs/e2e/tui-source-lock.json'

def source(path): return (ROOT/path).read_text()
def slug(value):
    result=re.sub(r'[^a-z0-9]+','-',value.lower()).strip('-')
    return result or '-'.join(f'u{ord(char):04x}' for char in value)
def inventory():
    rows={}
    def add(identifier, description, path, offset=0, test='GAP'):
        identifier='tui-'+identifier
        line=source(path)[:offset].count('\n')+1
        rows[identifier]=dict(id=identifier,feature=description,source=f'{path}:{line}',test=test)
    add('setup-key-destination','Key setup shows its exact home-relative or absolute destination before any save','crates/squad-cli/src/wizard.rs',source('crates/squad-cli/src/wizard.rs').index('let mut key_destination'),'slice-d:setup-key-destination')
    add('help-key-reference-unique','Context help and key reference contain no duplicate key/action rows; panel and transcript q keep their real actions','crates/squad-tui/src/widgets/help.rs',source('crates/squad-tui/src/widgets/help.rs').index('if state.globals'),'slice-d:key-reference-unique')
    add('cost-cap-single-statement','Capped follow-up states likely/uncapped/cap/partial risk once; Enter defaults Back above the confirmation limit','crates/squad-tui/src/app.rs',source('crates/squad-tui/src/app.rs').index('InternalResult::FollowupQuote { estimate, approval }'),'slice-d:capped-cost-statement')
    path='crates/squad-tui/src/typeahead.rs'; text=source(path)
    modes=[]
    for match in re.finditer(r'"\$([a-z_]+)"',text.split('/// Stable sorting')[0]):
        mode=match[1]
        if mode=='why_it_fails':
            add('mode-alias-why-it-fails','Negative Nancy alias',path,match.start()); continue
        modes.append(mode)
        phases=['input','running','result','failure','reader','save','resume']
        if mode in ('debate','grill','debug','readback','census','bass_ackwards_prd'): phases.append('pause')
        for phase in phases:
            test='mode:'+mode if phase in ('input','running','result','reader','save','resume') else 'GAP'
            add('mode-'+mode+'-'+phase, f'{mode}: {phase}',path,match.start(),test)
    path='crates/squad-tui/src/guided.rs'; text=source(path)
    if 'This mode needs four participating models' in text:
        for mode in ('probe','negotiate'):
            add('mode-'+mode+'-roster-recovery',mode+': fewer than four participants; F1 help, Esc preserves material, Enter selects models, then saved result and reader end',path,text.index('&& self.session.snapshot.context.roster.len() < 4'))
    path='crates/squad-tui/src/app.rs'; text=source(path)
    if 'fn focused_navigation_card' in text:
        for identifier,description in [
            ('binding-case-header-enter-help','Enter on a focused case header opens its contextual help and returns'),
            ('binding-contest-report-enter-help','Enter on a focused generic contest report opens its help and returns'),
            ('binding-streaming-enter-stop','Enter opens Actions; Enter Stop cancels a focused in-flight member reply'),
            ('palette-case-enter-help','Palette Enter opens help for the focused case header'),
            ('palette-report-enter-help','Palette Enter opens help for the focused contest report'),
            ('palette-stream-stop','Palette x stops a focused in-flight member reply'),
            ('palette-stream-enter-stop','Palette Enter opens Actions; Enter Stop cancels a focused in-flight member reply')]:
            add(identifier,description,path,text.index('fn activate_message_action'))
    path='crates/squad-tui/src/help/mod.rs'; text=source(path)
    for panel in ('reader-palette','debug-palette','debug-quit'):
        add('overlay-'+panel+'-help',panel+': help belongs to the upper overlay and closes to the preserved underlying state',path,text.index('pub fn surface_context'))
    path='crates/squad-core/src/runtime/judge.rs'; text=source(path)
    add('mode-judge-quoted-question','Quote a source and ask @judge; recover a failed case to a real ruling',path,text.index('CaseInput::Standalone'))
    add('mode-judge-followup','Quote a ruling and ask @judge; the follow-up preserves the sealed case identity',path,text.index('CaseInput::Followup'))
    path='crates/squad-tui/src/startup.rs'; text=source(path)
    add('startup-early-input','Typing and Enter while the room opens are visibly refused; ready room starts a saved task',path,text.index('pub async fn wait'), 'slice-d:startup-early-input')
    add('recovery-invalid-model-startup','Unresolved model: contextual help, q exit, corrected private configuration and a saved result',path,text.index('pub fn render_ping_failure_themed'))
    # Session edit states have their own input handlers, outside shared bindings.
    path='crates/squad-tui/src/session_picker.rs'; text=source(path)
    test='slice-d:session-controls'
    for state,keys in [('rename',('escape','enter','home','end','left','right','backspace','delete','ctrl-u','text','paste','f1','ctrl-c')),('delete',('escape','q','up','left','down','right','tab','enter-keep','enter-conversation','enter-files','f1','ctrl-c')),('browse',('rename-r','delete-d','delete-key','current-delete-refusal','up','down','pageup','pagedown','enter','escape','q','f1','ctrl-c'))]:
        add('session-state-'+state,'Session picker '+state+' state',path,text.index('pub enum PickerEdit') if 'pub enum PickerEdit' in text else text.index('enum PickerEdit'),test)
        for key in keys:
            add('session-'+state+'-'+key,'Session '+state+': '+key,path,text.index('session_picker_event'),test)
    add('state-session-picker-empty','Empty saved-session list: help and Esc/q/Enter; private data mount restored and room remains usable',path,text.index('if picker.entries.is_empty()'))
    add('session-delete-ledger-preservation','Delete keeps daily spend while removing conversation rows',path,text.index('Session deleted.'),test)
    add('session-rename-empty-refusal','Empty rename is refused and draft retained',path,text.index('Name cannot be empty'),test)
    # Canonical state telemetry plus all help contexts: both detect additions.
    path='crates/squad-tui/src/review_state.rs'; text=source(path)
    for match in re.finditer(r'"([a-z_]+\.[a-z_]+)"',text):
        add('state-'+slug(match[1]),match[1],path,match.start())
    for pathobj in sorted((ROOT/'crates/squad-tui/src/help/content').glob('*.rs')):
        path=str(pathobj.relative_to(ROOT)); text=pathobj.read_text()
        for match in re.finditer(r'id:\s*"([^"]+)"',text):
            add('help-'+slug(match[1]),'Help topic '+match[1]+' opens and returns to origin',path,match.start())
        # Every explicitly documented key per topic, not only global bindings.
        for block in re.finditer(r'pub static (\w+): HelpTopic = HelpTopic \{(.*?)(?=\npub static|\Z)',text,re.S):
            body=block[2]; keys=body.split('keys:',1)[-1].split('commands:',1)[0]
            if 'bindings::RECOVERY_KEYS' in keys:
                for key in ('F1','Ctrl+C'):
                    add('hint-'+slug(block[1])+'-'+slug(key),block[1]+': '+key,path,block.start(), 'slice-d:overlay-quits' if block[1] in ('Commands','Settings','Sessions') else 'GAP')
            for match in re.finditer(r'bindings::Action::(\w+)',keys):
                add('hint-'+slug(block[1])+'-'+slug(match[1]),block[1]+': canonical '+match[1]+' binding',path,block.start())
            for index, key in enumerate(re.finditer(r'\(\s*"([^"]+)"\s*,\s*"([^"]+)"',keys)):
                add('hint-'+slug(block[1])+'-'+slug(key[1]),key[1]+': '+key[2],path,block.start())
    rows['tui-hint-admissionwaiting-quit']['feature']='Ctrl+C cancels the pending request and keeps the room open'
    path='crates/squad-tui/src/help/bindings.rs'; text=source(path)
    for match in re.finditer(r'b!\(\s*"([^"]+)".*?M::\w+,\s*(\w+),\s*"([^"]+)"',text,re.S):
        add('binding-global-'+slug(match[1])+'-'+slug(match[2]),match[1]+': '+match[3],path,match.start())
    for match in re.finditer(r'Binding \{(.*?)\n    \}',text,re.S):
        key=re.search(r'key:\s*"([^"]+)"',match[1]); context=re.search(r'HelpContext::(\w+)',match[1])
        action=re.search(r'action:\s*Action::(\w+)',match[1])
        if key and context and action:
            add('binding-'+slug(context[1])+'-'+slug(key[1])+'-'+slug(action[1]),context[1]+': '+key[1],path,match.start())
    for path,start,end in [('crates/squad-protocol/src/parser/parser.rs','pub const SLASH_COMMANDS','#[allow'),('crates/squad-tui/src/typeahead.rs','pub const LOCAL_COMMANDS','pub fn describe')]:
        text=source(path); offset=text.index(start); block=text[offset:].split(end)[0]
        for match in re.finditer(r'"(/\w+)"',block):
            add('slash-'+match[1][1:],match[1]+' dispatched inside app',path,offset+match.start())
    path='crates/squad-tui/src/theme/builtins.rs'; text=source(path)
    for name in ['dark','light','mono']+re.findall(r'^\s*\(\s*"([a-z0-9-]+)"',text,re.M):
        theme_path='crates/squad-tui/src/theme/data.rs' if name in ('dark','light','mono') else path
        position=source(theme_path).find('let mut names = vec!') if theme_path!=path else text.find('"'+name+'"')
        add('theme-'+name,'Apply '+name+' and render screen',theme_path,position,'themes')
    for mode in modes:
        key='tui-help-'+slug(mode)
        if key in rows: rows[key]['test']='mode:'+mode
    for key in ('guided-start','guided-participants','result-menu','read-result'):
        rows['tui-help-'+key]['test']='mode:tournament'
    path='crates/squad-tui/src/now_what.rs'; text=source(path)
    block=text.split('pub enum Action {')[1].split('}')[0]
    for name in re.findall(r'^\s*(\w+),',block,re.M):
        add('result-action-'+slug(name),'Result/recovery action '+name,path,text.index('    '+name+','))
    path='crates/squad-tui/src/palette.rs'; text=source(path)
    for match in re.finditer(r'^\s*(\w+)(?:\([^\n]+\))?,',text.split('pub enum Effect {')[-1].split('}')[0],re.M):
        add('palette-'+slug(match[1]),'Palette effect '+match[1],path,text.index('pub enum Effect'))
    for identifier,description,path,test in [
        ('session-list','List saved sessions','session_picker.rs','navigation'),
        ('session-switch','Switch sessions preserving draft','session_picker.rs','GAP'),
        ('session-rename','Rename a saved session in the picker','session_picker.rs','pty:session_picker_rename_delete_at_both_terminal_sizes'),
        ('session-delete','Confirm deletion of a saved session in the picker','session_picker.rs','pty:session_picker_rename_delete_at_both_terminal_sizes'),
        ('size-guard','Resize below 80x24, recover to same state','layout.rs','navigation'),
        ('no-color','NO_COLOR renders without colour SGR','fx/caps.rs','no-color'),
        ('guided-expert','Ctrl+G persists expert/guided preference','guided.rs','navigation'),
        ('chain-free','Enter-only free chain through saved PRD and reader','plan_chain.rs','GAP'),
        ('chain-small-context','Enter-only paid small-context chain recovers','followup_recovery.rs','GAP'),
        ('chain-prd-budget','Enter-only paid chain with insufficient PRD budget recovers','followup_recovery.rs','GAP'),
        ('cancel-mid-run','Cancel active work and complete retry','now_what.rs','GAP'),
    ]:
        full_path='crates/squad-tui/src/'+path
        anchor={'session_picker.rs':'pub fn open_sessions','layout.rs':'pub const MIN_WIDTH','fx/caps.rs':'let no_color','guided.rs':'pub fn toggle_guidance','plan_chain.rs':'pub struct PlanChain','followup_recovery.rs':'pub fn show_followup_recovery','now_what.rs':'pub enum Action'}[path]
        add(identifier,description,full_path,source(full_path).index(anchor),test)
    picker_path='crates/squad-tui/src/session_picker.rs'
    picker_text=source(picker_path)
    picker_proof='pty:session_picker_rename_delete_at_both_terminal_sizes'
    for identifier,description,anchor in [
        ('r','r opens a prefilled rename field',"KeyCode::Char('r')"),
        ('d','d opens deletion confirmation with Keep selected',"KeyCode::Char('d')"),
        ('delete','Delete opens deletion confirmation',"KeyCode::Char('d')"),
        ('rename-enter','Enter saves a nonempty name and refuses an empty name','PickerEdit::Rename'),
        ('rename-esc','Esc cancels rename and keeps the original name','PickerEdit::Rename'),
        ('rename-ctrl-u','Ctrl+U clears the rename field',"KeyCode::Char('u')"),
        ('rename-left','Left moves the rename cursor','KeyCode::Left =>'),
        ('rename-right','Right moves the rename cursor','KeyCode::Right =>'),
        ('rename-home','Home moves to the start of the name','KeyCode::Home =>'),
        ('rename-end','End moves to the end of the name','KeyCode::End =>'),
        ('rename-backspace','Backspace removes text before the cursor','KeyCode::Backspace =>'),
        ('rename-delete','Delete removes text after the cursor','KeyCode::Delete =>'),
        ('rename-paste','Bracketed paste preserves Unicode in a name','Event::Paste'),
        ('rename-printable','Printable input including q edits the name',"KeyCode::Char(c)"),
        ('rename-f1','F1 help returns to the unchanged rename field','KeyCode::F(1)'),
        ('delete-enter','Enter keeps by default or confirms the chosen deletion','PickerEdit::Delete'),
        ('delete-esc','Esc cancels deletion','PickerEdit::Delete'),
        ('delete-up','Up selects the preceding confirmation option','PickerEdit::Delete'),
        ('delete-down','Down selects the following confirmation option','PickerEdit::Delete'),
        ('delete-left','Left selects the preceding confirmation option','PickerEdit::Delete'),
        ('delete-right','Right selects the following confirmation option','PickerEdit::Delete'),
        ('delete-tab','Tab cycles confirmation options including explicit file removal','PickerEdit::Delete'),
    ]:
        add('session-key-'+identifier,description,picker_path,picker_text.index(anchor),picker_proof)
    path='scripts/review-kit/v2/journeys.py'; text=source(path)
    for name in ('setup-no-key','setup-bad-key','setup-good-key','setup-all-fail','paid-scan','malformed','save-repair','credential-repair','cost-confirmation','chaos-chain'):
        add('journey-'+name,'Offline recovery/setup journey '+name,path,text.index(" '"+name+"':"),'kit:'+name)
    for identifier,test in [('palette-theme','navigation'),('slash-sessions','navigation'),('slash-theme','themes')]:
        rows['tui-'+identifier]['test']=test
    for name in ('rate','network','cancel'):
        add('failure-'+name,'Tournament '+name+' failure → healthy retry → saved result and reader','scripts/e2e/tui.py',source('scripts/e2e/tui.py').index("self.provider.mode={"),'failure:'+name)
    existing={
        'chain-free': ('guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves','crates/squad-cli/tests/support/guided_pty.rs'),
        'chain-small-context': ('guided_pty::enter_only_paid_small_context_chaos_chain_saves_prd','crates/squad-cli/tests/support/guided_pty.rs'),
        'chain-prd-budget': ('guided_pty::resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop','crates/squad-cli/tests/support/guided_pty.rs'),
        'session-switch': ('session_switch_then_models_keeps_destination_and_scan_ledger','crates/squad-cli/tests/pty.rs'),
        'cancel-mid-run': ('keyboard_contract_interrupt_retains_completed_sibling_output','crates/squad-cli/tests/pty.rs'),
    }
    for identifier,(name,path) in existing.items():
        row=rows['tui-'+identifier];row['test']='pty:'+name
    for name in ('help_coverage_live_topics_and_origin_roundtrip','help_coverage_live_setup_topics_and_origin_roundtrip','help_coverage_live_results_and_reader_roundtrip','startup_ping_recovery_cases_at_both_sizes','wizard_free_path_and_room_picker_work_at_both_sizes','help_setup_key_and_picker_restore_exact_input_and_selection','signals_during_stream_leave_work_resumable','hangup_mid_stream_exits_leaves_the_store_sound_and_the_next_start_recovers'):
        path='crates/squad-cli/tests/pty.rs'; text=source(path)
        add('pty-'+name.replace('_','-'),'Existing real-binary PTY contract: '+name,path,text.index('async fn '+name),'pty:'+name)
    path='crates/squad-cli/src/main.rs'
    add('startup-writer-marker-refusal','Malformed writer marker refuses startup with cooked terminal and no empty session',path,source(path).index('Could not save data directory writer version'),'pty:malformed_writer_marker_does_not_leave_an_empty_startup_session')
    canonical='canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery'
    path='crates/squad-cli/tests/support/canonical_pty_audit.rs'
    add('canonical-transcript','Commands, quotes, recall, search, regeneration, export, stop and recovery',path,source(path).index('async fn canonical_flow'),'pty:'+canonical)
    for identifier in ('slash-set','slash-stop'):
        rows['tui-'+identifier]['test']='pty:'+canonical
    for identifier,mode in [('slash-save','tournament'),('slash-export','tournament'),('slash-answer','debug'),('slash-continue','readback')]:
        rows['tui-'+identifier]['test']='mode:'+mode
    chain='pty:guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves'
    for identifier in ('result-action-blowup','result-action-patch','result-action-nancy','result-action-prd','result-action-read','state-decision-admission','state-decision-ready','state-reader-ready'):
        rows['tui-'+identifier]['test']=chain
    path='crates/squad-tui/src/help/mod.rs'; text=source(path)
    declaration=re.search(r'dead_ends! \{([^}]+)\}',text)
    for name in re.findall(r'\b[A-Z]\w*',declaration[1]):
        add('recovery-'+slug(name),'Dead-end recovery '+name,path,declaration.start())
    for name,test in [('ContextRefusal','pty:guided_pty::enter_only_paid_small_context_chaos_chain_saves_prd'),('CapRefusal','pty:guided_pty::resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop'),('RateLimit','failure:rate'),('Provider','failure:network'),('InvalidOutput','kit:malformed')]:
        rows['tui-recovery-'+slug(name)]['test']=test
    path='crates/squad-tui/src/app.rs'; text=source(path)
    for name in ('palette','session_picker','completion_open','action_menu','help','export_path','stop_confirmation','transient','debug_open','search_open','participant_details','quit_confirmation','recovery_menu_view'):
        add('overlay-'+name.replace('_','-'),'Interactive overlay '+name,path,text.index('pub '+name+':'))
    for name,test in [('palette','navigation'),('session-picker','navigation'),('help','mode:tournament'),('export-path','mode:tournament')]:
        rows['tui-overlay-'+name]['test']=test
    for stage in ('tournament','attack','patch','nancy','prd'):
        add('chain-resume-'+stage,'Quit and resume guided chain at '+stage,'crates/squad-tui/src/plan_chain.rs',source('crates/squad-tui/src/plan_chain.rs').index('pub struct PlanChain'))
    rows['tui-chain-resume-nancy']['test']='pty:guided_pty::resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop'
    rows['tui-chain-resume-prd']['test']='pty:guided_pty::guided_and_expert_pty_short_prd_path_survives_quit_and_resume'
    add('reader-controls','Large saved report: arrows, PgUp/PgDn, g/G, Home/End, technical details roundtrip','scripts/e2e/tui.py',source('scripts/e2e/tui.py').index("if self.case=='reader':\n                assert"),'reader-controls')
    for identifier in ('down','up','pgdn','pgup','home','end','g','resultdetails'):
        rows['tui-hint-resultreader-'+identifier]['test']='reader-controls'
    for identifier in ('f1','esc'):
        rows['tui-hint-resultreader-'+identifier]['test']='mode:tournament'
    for identifier in ('down','up','enter','f1'):
        rows['tui-hint-themepicker-'+identifier]['test']='themes'
    rows['tui-hint-themepicker-esc']['test']='navigation'
    add('editor-controls','Composer editing, multiline input, history, focus and suspend notice','scripts/e2e/tui.py',source('scripts/e2e/tui.py').index('def editor(r):'),'editor')
    for row in rows.values():
        if row['id'] in {'tui-binding-global-'+value for value in ('alt-down-historynext','alt-up-historyprevious','ctrl-e-lineend','ctrl-k-killline','ctrl-u-clearline','ctrl-w-deleteword','ctrl-z-suspend','f6-focus')}:
            row['test']='editor'
        if row['id'] in {'tui-binding-composer-'+key+'-editor' for key in ('ctrl-j','alt-enter','up-down','ctrl-a','left','right','home','backspace','delete')}:
            row['test']='editor'
    rows['tui-help-transcript']['test']='editor'
    for row in rows.values():
        if row['id'].startswith('tui-binding-composer-') and any(token in row['id'] for token in ('shift-end','shift-home','shift-left','shift-right')):
            row['test']='editor'
    canonical_test='pty:'+canonical
    for suffix in ('ctrl-f-search','space-select','r-regenerate','end-end','y-confirm'):
        rows['tui-binding-global-'+suffix]['test']=canonical_test
    for suffix,test in [('ctrl-g-guidance','navigation'),('ctrl-p-palette','navigation'),('up-up','themes'),('down-down','themes'),('enter-enter','mode:tournament'),('esc-escape','mode:tournament'),('f1-help','mode:tournament'),('u003f-help','pty:help_coverage_live_topics_and_origin_roundtrip')]:
        rows['tui-binding-global-'+suffix]['test']=test
    root_exit='pty:guided_pty::keyboard_contract_root_exits_restore_terminal'
    setup_keys='pty:keyboard_contract_setup_root_routes_and_terminal_restoration'
    for identifier in ('binding-global-ctrl-c-quit','hint-guidedmenus-ctrl-c','hint-guidedmenus-q','hint-guidedmenus-u003f'):
        rows['tui-'+identifier]['test']=root_exit
    for identifier,test in [('hint-guidedmenus-ctrl-g','navigation'),('hint-guidedmenus-enter','mode:tournament'),('hint-guidedmenus-f1','mode:tournament'),('hint-guidedmenus-tab','pty:guided_pty::guided_and_expert_pty_short_prd_path_survives_quit_and_resume'),('hint-guidedmenus-esc','pty:guided_pty::guided_pty_back_escape_expert_and_saved_offer'),('hint-wizardkey-help',setup_keys),('hint-wizardkey-quit',setup_keys),('hint-quitconfirm-confirm',root_exit),('hint-quitconfirm-enter',root_exit),('hint-quitconfirm-help',setup_keys)]:
        rows['tui-'+identifier]['test']=test
    add('command-controls','Typed /help, /who, /set, /regen and /clear with rendered/durable effects','scripts/e2e/tui.py',source('scripts/e2e/tui.py').index('def commands(r):'),'commands')
    for name in ('help','who','regen','clear'):
        rows['tui-slash-'+name]['test']='commands'
    rows['tui-slash-models']['test']='pty:session_switch_then_models_keeps_destination_and_scan_ledger'
    rows['tui-slash-ping']['test']='commands'
    rows['tui-slash-judge']['test']='judge'
    rows['tui-slash-accept']['test']='mode:crosscheck'
    rows['tui-chain-free']['test']='kit:chaos-chain'
    # These assertions already execute in the mapped real-binary journeys.
    live='pty:help_coverage_live_topics_and_origin_roundtrip'
    names={'bass_ackwards_prd':'bassackwardsprd','blow_it_up':'blowitup','negative_nancy':'negativenancy','debug':'debugging'}
    for mode in modes:
        name=names.get(mode,mode)
        for key in ('help','escape'):
            rows['tui-hint-'+name+'-'+key]['test']=live
    state_tests={
        'contest-running':'mode:tournament','cost-confirmation':'kit:cost-confirmation',
        'details-status':'commands','quit-confirmation':root_exit,'room-ready':'navigation',
        'terminal-small':'navigation','theme-picker':'themes',
        'wizard-input':'mode:tournament','wizard-modes':'mode:tournament',
        'wizard-participants':'mode:tournament','wizard-start':'mode:tournament',
    }
    for identifier,test in state_tests.items():rows['tui-state-'+identifier]['test']=test
    setup_live='pty:help_coverage_live_setup_topics_and_origin_roundtrip'
    for identifier in ('help-setup-key','help-scan-approval','help-models','hint-modelpicker-help','hint-modelpicker-quit'):
        rows['tui-'+identifier]['test']=setup_live
    for key in ('clearline','focus','enter','help'):rows['tui-hint-composer-'+key]['test']='editor'
    for key,test in [('focus','editor'),('select',canonical_test),('regenerate',canonical_test)]:
        rows['tui-hint-transcript-'+key]['test']=test
    for key in ('search','enter','escape'):rows['tui-hint-search-'+key]['test']=canonical_test
    for identifier in ('help-ping','hint-modelcheck-help','overlay-transient'):
        rows['tui-'+identifier]['test']='commands'
    rows['tui-overlay-quit-confirmation']['test']=root_exit
    for mode in ('debug','readback','census'):rows['tui-mode-'+mode+'-pause']['test']='mode:'+mode
    for identifier,test in [('stopped','failure:cancel'),('failed','kit:malformed'),('contestfailure','kit:malformed'),('credentials','kit:credential-repair'),('scanconsent','kit:paid-scan'),('wizardkey','kit:setup-bad-key'),('modelpicker','kit:setup-all-fail')]:
        rows['tui-recovery-'+identifier]['test']=test
    path='crates/squad-cli/src/wizard.rs'; text=source(path)
    setup_tests={'setup.key':'kit:setup-good-key','setup.consent':'kit:paid-scan','setup.picker':'kit:paid-scan','setup.quit':'pty:keyboard_contract_setup_root_routes_and_terminal_restoration','setup.destination':'slice-d:setup-destination','setup.unavailable':'slice-d:setup-unavailable'}
    setup_paths=[ROOT/path]+sorted((ROOT/'crates/squad-cli/src/wizard').rglob('*.rs'))
    for setup_path in setup_paths:
        path=str(setup_path.relative_to(ROOT)); text=source(path)
        for match in re.finditer(r'"(setup\.[a-z_]+)"',text):
            add('state-'+slug(match[1]),'Setup structural step '+match[1],path,match.start(),setup_tests.get(match[1],'GAP'))
    # These rows assert the candidate executable against the recorded quota refusal.
    path='crates/squad-tui/src/free_quota.rs'
    for identifier,description in [
        ('quota-pause','Daily free quota: local reset and preselected wait'),
        ('quota-paid-quote','Paid continuation quote and spending refusal'),
        ('quota-wait-resume','Keep accepted work and resume after reset'),
        ('quota-quit','Quit a quota-paused session while keeping saved work'),
    ]:
        add(identifier,description,path,source(path).index('pub fn render'),'slice-d:quota' if identifier == 'quota-paid-quote' else 'slice-d:quota-lifecycle')
    path='crates/squad-tui/src/retired_chooser.rs'; text=source(path)
    # The CLI host and durable runtime authorization are connected. Assign only
    # journeys exercised by the real-binary startup regression; remaining rows
    # retain explicit release-binary gaps alongside their offline port tests.
    for identifier,description,test in [
        ('retirement-swap','Retired saved model: recommended same-or-cheaper replacement','saved_roster_enter_swaps_and_does_not_ask_again'),
        ('retirement-pick','Retired saved model: type-ahead models with explicit price classes','saved_roster_typeahead_can_explicitly_pick_another_price_class'),
        ('retirement-remove','Retired saved model: mode seat minimum and required judge are preserved','saved_roster_removal_requires_enough_seats_and_persists'),
        ('retirement-keep','Retired saved model: separate bounded proof consent and durable authorization','keep_requires_separate_explicit_proof_and_durable_authorization'),
        ('retirement-alias','Configured alias identifies and reviews its retired concrete target','alias_target_is_disclosed_and_replaced_in_saved_binding'),
        ('retirement-price-default','Enter cannot move a free seat to a costlier replacement','costlier_replacement_enter_never_turns_free_into_paid'),
        ('retirement-partial-exit','Several retired models: per-model progress, saved confirmations, explicit partial exit','two_retired_models_save_one_at_a_time_and_disclose_partial_exit'),
        ('retirement-proof-cancel','Esc during explicit proof settles accounting without saving Keep','escape_during_proof_finishes_accounting_without_authorizing_or_saving_keep'),
    ]:
        if identifier in ('retirement-swap','retirement-keep','retirement-alias'):
            add(identifier,description,path,text.index('pub struct RetirementChooser'),
                'pty:saved_retirement_startup_calls_the_production_chooser_before_any_model_request')
        else:
            add(identifier,description,path,text.index('pub struct RetirementChooser'))
            rows['tui-'+identifier]['gap_reason']='Host connected; no supplied-binary journey yet; offline test retired_chooser::'+test
    from tui_slices import apply_mappings
    apply_mappings(rows, ROOT/'scripts/e2e/mappings')
    return sorted(rows.values(),key=lambda r:r['id'])

def lock():
    paths=list((ROOT/'crates/squad-tui/src').rglob('*.rs'))
    paths += [ROOT/p for p in ['crates/squad-protocol/src/parser/parser.rs','crates/squad-cli/src/wizard.rs','crates/squad-cli/src/onboarding.rs','crates/squad-cli/src/models.rs','crates/squad-cli/src/cli.rs','crates/squad-cli/src/sessions.rs','crates/squad-cli/src/main.rs','crates/squad-cli/src/lib.rs'] if (ROOT/p).exists()]
    return {str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)}

def document(rows):
    gaps=sum(r['test']=='GAP' for r in rows)
    lines=['# Terminal UI end-to-end inventory','',
        '## Open release requirements','',
        '- Session rename/delete are mapped to the real-binary lifecycle PTY test. Any registered expected failure remains a release failure.',
        '- GAP means no asserted executable journey is currently mapped. It is a release failure, never a pass.',
        '- A test mapping names an executable assertion, not evidence that the current candidate passed it. See runner `results.json` for execution status.',
        '- Existing PTY help/chain coverage: `crates/squad-cli/tests/pty.rs:2336`, `:2529`, `:2592`; `crates/squad-cli/tests/support/guided_pty.rs:134`, `:330`, `:426`. These run in the workspace gate; they do not prove an arbitrary supplied binary.',
        '',f'{len(rows)} feature rows; {len(rows)-gaps} mapped to candidate journeys; {gaps} GAP rows.','',
        'Run `scripts/e2e/run-tui.sh BINARY`; `--fast` selects smoke journeys. Full mode journeys are long (both 80x24 and 120x36). The fixture executable must be next to BINARY at `examples/mock_openrouter`. Evidence lives outside Git; every feature receives PASS, FAIL, XFAIL or NOT_RUN/GAP in JSON. Full release mode exits nonzero with GAP/NOT_RUN.',
        '', 'Staleness: `cargo test -p squad-tui --test e2e_inventory` checks this table against code and the source lock. The lock deliberately also flags changed handlers, unregistered keys, and new Rust modules. Review changes, then run `python3 scripts/e2e/tui_inventory.py --write`.',
        '', '| Feature ID | Behavior | Code | Candidate journey |','|---|---|---|---|']
    for r in rows:
        r=dict(r)
        if r.get('gap_reason'):r['test']='GAP — '+r['gap_reason']
        lines.append('| '+ ' | '.join(str(r[k]).replace('|','/').replace('\n',' ') for k in ('id','feature','source','test'))+' |')
    return '\n'.join(lines)+'\n'

def self_test():
    mapped = {row['id']: row['test'] for row in inventory()}
    assert mapped['tui-binding-composer-left-click-editor'] == 'slice-d:composer-mouse'
    assert mapped['tui-binding-composer-left-click-editor'] != 'editor'
    assert mapped['tui-binding-composer-left-editor'] == 'editor'
    assert mapped['tui-binding-composer-right-editor'] == 'editor'
    # Exercise the actual --check failure path without mutating a shared source
    # tree while another owner or workspace test is reading it.
    import contextlib
    import io
    import sys
    global source
    original=source; argv=sys.argv
    changes=[
        ('crates/squad-tui/src/help/bindings.rs','pub const BINDINGS: &[Binding] = &[','\n b!("F13", KeyCode::F(13), M::NONE, Debug, "Synthetic additional key"),'),
        ('crates/squad-tui/src/review_state.rs','pub fn surface','const EXTRA: &str = "e2e.extra";\n'),
        ('crates/squad-protocol/src/parser/parser.rs','pub const SLASH_COMMANDS: &[(&str, &str)] = &[','\n ("/e2e_extra", ""),'),
        ('crates/squad-tui/src/theme/builtins.rs','pub const BUILTINS: &[(&str, bool, &str)] = &[','\n ("e2e-extra", false, "synthetic"),'),
    ]
    try:
        for path,needle,addition in changes:
            def modified(candidate,p=path,n=needle,a=addition):
                value=original(candidate)
                if candidate==p:
                    assert n in value
                    return value.replace(n,(a+n if n=='pub fn surface' else n+a),1)
                return value
            source=modified;sys.argv=[__file__,'--check']
            with contextlib.redirect_stderr(io.StringIO()),contextlib.redirect_stdout(io.StringIO()):
                try:main()
                except SystemExit as error:
                    assert error.code==1,(path,error.code)
                else:raise AssertionError('Uninventoried addition passed: '+path)
    finally:source=original;sys.argv=argv
    print('Staleness negative checks: screen, binding, slash command and theme rejected')


def main():
    parser=argparse.ArgumentParser(); parser.add_argument('--write',action='store_true');parser.add_argument('--check',action='store_true');parser.add_argument('--self-test',action='store_true');args=parser.parse_args()
    if args.self_test:self_test();return
    rows=inventory(); expected=document(rows); expected_lock=json.dumps(lock(),indent=2)+'\n'
    if args.write:
        DOC.parent.mkdir(exist_ok=True);DOC.write_text(expected);LOCK.write_text(expected_lock)
    elif not DOC.exists() or DOC.read_text()!=expected or not LOCK.exists() or LOCK.read_text()!=expected_lock:
        parser.exit(1,'TUI inventory is stale. Review interactive changes and regenerate with --write.\n')
    print(f'TUI inventory: {len(rows)} rows; {sum(r["test"]=="GAP" for r in rows)} gaps')
if __name__=='__main__': main()
