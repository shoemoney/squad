"""Slice D: terminal-mode failures and real recovery through the room controls."""
import json
import re
import sqlite3
import time
from tui import BUILD, BREAK, MATERIAL, cost_key


def settle(r, timeout=80):
    deadline=time.monotonic()+timeout
    while time.monotonic()<deadline:
        state=r.state()
        if state.get('id')=='decision.ready' and not state.get('saving'):
            return state
        text=r.tm('capture-pane','-p','-t','review')
        if state.get('id')=='cost.confirmation':
            key=cost_key(text)
            if key and not state.get('awaiting_ack'):r.send(key,label='approve-fixture-cost')
        elif state.get('id')=='decision.admission' and not state.get('awaiting_ack'):
            if '[Y] Run this step' in text and 'at most $' in text:
                r.send('Y', label='approve-visible-recovery-ceiling')
            elif '> 1. [y] Run this step' in text and 'quote at start' in text:
                r.send('y', label='continue-to-recovery-quote')
            elif 'Enter Use selected' in text:
                r.send('Enter', label='admit-recovery')
        elif not state.get('awaiting_ack') and (state.get('pending_human') or state.get('pending_pick') or 'census · waiting for you' in text.lower()) and '[Enter]' in text:
            r.send('Enter',label='human-pause-default')
        time.sleep(.06)
    raise TimeoutError('Recovery did not settle: '+json.dumps(r.state()))


def mode_failure(r, mode):
    r.launch();r.wait('wizard.start')
    r.send('p' if mode in BUILD else 'b',label='mode-door');r.wait('wizard.modes')
    for _ in range((BUILD if mode in BUILD else BREAK).index(mode)):
        r.send('Down',label='select-mode')
    r.send('Enter',label='open-mode');r.wait('wizard.input')
    assert r.state()['mode']=='$'+mode
    r.tm('set-buffer',MATERIAL[mode]);r.tm('paste-buffer','-p','-r','-t','review')
    r.send('Enter',label='submit-material');r.wait('wizard.participants')
    r.send('Enter',label='start-failing-provider')
    # Tournament exhausts its entry and judge replay attempts before failing.
    deadline=time.monotonic()+(120 if mode=='tournament' else 40)
    while time.monotonic()<deadline:
        s=r.state();text=r.tm('capture-pane','-p','-t','review')
        if s.get('id')=='cost.confirmation' and not s.get('awaiting_ack'):
            key=cost_key(text)
            if key:r.send(key,label='admit-before-provider-failure')
        if s.get('id')=='decision.ready' and not s.get('saving') and (s.get('outcome') or '').startswith('Failed') and any(word in text.lower() for word in ('rate','429','failed','limit')):
            break
        if '[Enter]' in text and ('CHOOSE' in text or 'waiting for you' in text):
            r.send('Enter',label='choose-default-participants')
        time.sleep(.05)
    else:raise AssertionError('Injected rate failure was not exposed for '+mode)
    text=r.tm('capture-pane','-p','-t','review')
    assert any(word in text.lower() for word in ('rate','429','failed','limit')), text
    if mode in ('debug','trace','census'):
        assert r.state().get('action')=='Rematch',r.state()
        assert 'Retry with' in text and 'Back to the room' in text,text
    r.shot('visible-mode-failure')
    assert r.state().get('id')=='decision.ready' and (r.state().get('outcome') or '').startswith('Failed'),r.state()
    settle(r)
    r.fixture.restart('happy')
    r.send('r',label='retry-mode-with-healthy-provider')
    until=time.monotonic()+10
    while time.monotonic()<until:
        current=r.state()
        if current.get('id') in ('contest.running','decision.admission','cost.confirmation') or current.get('recovery_menu') or current.get('readiness_pending') or 'This request needs attention' in r.tm('capture-pane','-p','-t','review'):break
        time.sleep(.04)
    else:
        text=r.tm('capture-pane','-p','-t','review')
        if mode in ('debug','trace','census') and 'Wait for the saved result' in text and any(p.stat().st_size for p in r.results.glob('*.md')):
            raise AssertionError('TUI-D-001: saved partial '+mode+' report still has unavailable Retry')
        raise AssertionError('Retry neither dispatched nor exposed a repair route: '+mode)
    if r.state().get('recovery_menu') or r.state().get('readiness_pending') or 'This request needs attention' in r.tm('capture-pane','-p','-t','review'):
        r.shot('visible-repair-route')
        r.send('Escape',label='follow-repair-edit-draft')
        r.send('Escape',label='leave-failed-result')
        if r.state().get('id')=='wizard.start':r.send('c',label='repair-composer')
        r.send('C-u',label='clear-repaired-draft')
        r.tm('set-buffer','@all $'+mode+' '+MATERIAL[mode]);r.tm('paste-buffer','-p','-r','-t','review')
        r.send('Enter',label='resubmit-repaired-mode')
    result=settle(r)
    assert (result.get('outcome') or '').startswith('Complete'), result
    files=[p for p in r.results.glob('*.md') if p.stat().st_size]
    assert files, 'Recovery did not save a report'
    r.send('v',label='read-recovered-report');r.wait('reader.ready')
    r.send('End',label='recovered-reader-end')
    r.wait(lambda s:'End of document' in r.tm('capture-pane','-p','-t','review'),8)
    assert 'End of document' in r.tm('capture-pane','-p','-t','review')
    database=next((r.state_dir/'data').glob('sessions/*/squad.db'))
    with sqlite3.connect(database) as db:
        assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)
        assert db.execute('SELECT count(*) FROM contests WHERE kind=?',(mode,)).fetchone()[0]>=1
        if mode in ('debug','trace','census'):
            kind={'debug':'debug.setup','trace':'trace.setup','census':'census.setup'}[mode]
            setups=[json.loads(p) for (p,) in db.execute('SELECT payload FROM events WHERE kind=? ORDER BY rowid',(kind,))]
            assert len(setups)==2,(kind,len(setups))
            if mode=='census':
                assert setups[0]['plan']['text']==setups[1]['plan']['text']
                assert setups[0]['passes']==setups[1]['passes']
            else:
                fields=('brief','limits','rounds') if mode=='debug' else ('question','sources')
                for field in fields:assert setups[0]['settings'].get(field)==setups[1]['settings'].get(field),(mode,field)
    r.send('Escape',label='leave-recovery-reader')


def palette_actions(r):
    r.launch();r.wait('wizard.start');r.send('c',label='composer')
    def choose(query):
        r.send('C-p',label='palette-open');r.wait('palette')
        r.send(text=query,label='palette-filter');r.send('Enter',label='palette-action')
    choose('$forge')
    r.wait(lambda s:s.get('input_length')==len('@all $forge '))
    assert '$forge' in r.tm('capture-pane','-p','-t','review')
    r.send('C-u',label='clear-inserted-command')
    choose('/set')
    assert 'ROUNDS' in r.tm('capture-pane','-p','-t','review')
    r.send('Escape',label='close-settings')
    choose('Models');r.wait('models.details')
    assert 'member0' in r.tm('capture-pane','-p','-t','review')
    r.send('Escape',label='close-model-details')
    choose('/help');r.wait(lambda s:(s.get('help') or {}).get('topic')=='commands')
    assert 'What can I do here?' in r.tm('capture-pane','-p','-t','review')
    r.send('Escape',label='close-command-help')
    choose('Sessions')
    assert 'Sessions' in r.tm('capture-pane','-p','-t','review')
    r.send('Escape',label='close-sessions')


def small_roster_recovery(r, mode):
    r.env={k:v for k,v in r.env.items() if not k.startswith('SQUAD_MODEL_')}
    r.env.update({f'SQUAD_MODEL_MEMBER{i}':f'fixture/member{i}' for i in range(3)})
    r.env['COLORFGBG']='15;0'
    # A private writable settings target is required when the picker saves.
    # Keep the synthetic fixture credential already present in this run.
    r.setup=True
    (r.home/'review.settings').touch(mode=0o600)
    r.launch();r.wait('wizard.start')
    r.send('p' if mode in BUILD else 'b',label='small-roster-door');r.wait('wizard.modes')
    for _ in range((BUILD if mode in BUILD else BREAK).index(mode)):r.send('Down',label='small-roster-mode')
    r.send('Enter',label='small-roster-material');r.wait('wizard.input')
    material=MATERIAL[mode]
    r.tm('set-buffer',material);r.tm('paste-buffer','-p','-r','-t','review')
    r.send('Enter',label='small-roster-participants');r.wait('wizard.participants')
    marker='four participating models'
    r.wait(lambda s:marker in r.tm('capture-pane','-p','-t','review'),8)
    r.send('F1',label='small-roster-help');r.wait(lambda s:(s.get('help') or {}).get('topic')=='guided-participants')
    r.send('Escape',label='small-roster-help-back');r.wait(lambda s:not s.get('help') and marker in r.tm('capture-pane','-p','-t','review'))
    r.send('Escape',label='small-roster-edit-back');r.wait('wizard.input')
    assert r.state()['input_length']==len(material)
    assert material.splitlines()[0][:40] in r.tm('capture-pane','-p','-t','review')
    r.send('Enter',label='small-roster-reopen');r.wait('wizard.participants')
    r.send('Enter',label='small-roster-select-models')
    # The existing room key is already populated and validated automatically.
    # Do not type into the key screen while that validation is in progress.
    scan = r.wait(lambda s:s.get('id') in ('setup.consent','setup.scan','setup.picker'),40)
    if scan['id']=='setup.consent':
        def paid_scan_drawn(_):
            pane=r.tm('capture-pane','-p','-t','review')
            return 'Approve this exact paid scan' in pane and 'Exact scan maximum:' in pane
        r.wait(paid_scan_drawn)
        r.send('a',label='small-roster-scan-all')
    r.wait('setup.picker',45)
    if sum(r.state().get('checked',[]))<4:r.send('f',label='small-roster-working-free')
    assert sum(r.state().get('checked',[]))>=4,r.state()
    r.send('Enter',label='small-roster-save-models')
    r.wait(lambda s:s.get('id')=='wizard.input'
           and s.get('mode')=='$'+mode and s.get('input_length')==len(material)
           and material.splitlines()[0][:40] in r.tm('capture-pane','-p','-t','review'),40)
    assert (r.home/'review.settings').is_file()
    assert (r.home/'review.settings').stat().st_mode & 0o077==0
    r.send('Enter',label='repaired-roster-participants')
    r.wait(lambda s:s.get('id')=='wizard.participants'
           and 'Who takes part in' in r.tm('capture-pane','-p','-t','review'))
    assert marker not in r.tm('capture-pane','-p','-t','review')
    r.send('Enter',label='repaired-roster-start')
    result=settle(r)
    assert (result.get('outcome') or '').startswith('Complete'),result
    assert any(p.stat().st_size for p in r.results.glob('*.md'))
    r.send('v',label='small-roster-reader');r.wait('reader.ready');r.send('End',label='small-roster-reader-end')
    r.wait(lambda s:'End of document' in r.tm('capture-pane','-p','-t','review'),8)
    assert 'End of document' in r.tm('capture-pane','-p','-t','review')
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    with sqlite3.connect(database) as db:
        assert db.execute('SELECT count(*) FROM contests WHERE kind=? AND active=0',(mode,)).fetchone()[0]>=1
        assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)


def stop_confirmation(r):
    r.launch();r.wait('wizard.start');r.send('c',label='stop-composer')
    r.command('@all $tournament Design a bounded offline queue')
    def running(s):
        if s.get('id')=='cost.confirmation' and not s.get('awaiting_ack'):
            key=cost_key(r.tm('capture-pane','-p','-t','review'))
            if key:r.send(key,label='admit-before-stop')
        return s.get('id')=='contest.running' and not s.get('awaiting_ack')
    r.wait(running,30)
    r.send('Escape',label='arm-stop-confirmation')
    r.wait(lambda s:s.get('stop_confirmation'))
    assert 'Esc again' in r.tm('capture-pane','-p','-t','review')
    r.send('Enter',label='keep-contest-running')
    r.wait(lambda s:not s.get('stop_confirmation') and s.get('id')=='contest.running')
    r.send('Escape',label='rearm-stop-confirmation')
    r.send('F1',label='stop-confirmation-help');r.wait(lambda s:(s.get('help') or {}).get('topic')=='confirm')
    assert r.state()['help']['origin']=='confirm'
    r.send('Escape',label='stop-confirmation-help-close')
    # The confirmation expires after two seconds; explicitly arm again if help
    # rendering consumed that interval, then confirm within the live window.
    if not r.state().get('stop_confirmation'):r.send('Escape',label='rearm-after-help')
    r.send('Escape',label='confirm-contest-stop')
    result=settle(r)
    assert (result.get('outcome') or '').startswith('Stopped'),result
    assert any(word in r.tm('capture-pane','-p','-t','review').lower() for word in ('stopped','cancelled'))
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    with sqlite3.connect(database) as db:
        events=[json.loads(p) for (p,) in db.execute("SELECT payload FROM events WHERE kind='work.state'")]
        assert any(e.get('status')=='cancelled' for e in events),events
    r.fixture.restart('happy')
    r.send('Escape',label='leave-stopped-result')
    if r.state().get('id')=='wizard.start':r.send('c',label='stopped-recovery-composer')
    r.command('@all $tournament Design a bounded offline queue')
    result=settle(r)
    assert (result.get('outcome') or '').startswith('Complete'),result
    assert any(p.stat().st_size for p in r.results.glob('*.md'))
    r.send('v',label='read-after-stop');r.wait('reader.ready');r.send('End',label='stopped-recovery-reader-end')
    r.wait(lambda s:'End of document' in r.tm('capture-pane','-p','-t','review'),8)
    assert 'End of document' in r.tm('capture-pane','-p','-t','review')
    with sqlite3.connect(database) as db:assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)


def overlays(r):
    r.launch();r.wait('wizard.start');r.send('c',label='composer')
    r.send('F12',label='diagnostics-open')
    before=r.tm('capture-pane','-p','-t','review')
    r.send('F1',label='diagnostic-help')
    r.wait(lambda s:(s.get('help') or {}).get('topic')=='debug-panel')
    r.send('Escape',label='diagnostic-help-close');r.send('F12',label='diagnostics-close')
    assert r.tm('capture-pane','-p','-t','review')!=before
    r.send('Tab',label='completion-open')
    assert 'Suggestions' in r.tm('capture-pane','-p','-t','review') or '@all' in r.tm('capture-pane','-p','-t','review')
    r.send('Escape',label='completion-close')
    r.command('@member0 A synthetic searchable reply')
    dbpath=next((r.state_dir/'data').glob('sessions/*/squad.db'))
    end=time.monotonic()+10
    while time.monotonic()<end:
        with sqlite3.connect(dbpath) as db:
            if db.execute("SELECT count(*) FROM events WHERE kind='message.final'").fetchone()[0]:break
        time.sleep(.03)
    else:raise AssertionError('Search fixture never completed')
    r.send('C-f',label='search-open');r.send(text='synthetic',label='search-query')
    assert 'Find:' in r.tm('capture-pane','-p','-t','review')
    r.send('Escape',label='search-close')
    assert 'Find:' not in r.tm('capture-pane','-p','-t','review')


def chain_resumes(r):
    r.launch();r.wait('wizard.start')
    r.send('Enter',label='build');r.send('Enter',label='tournament')
    r.send(text='Design a bounded offline queue',label='chain-material')
    r.send('Enter',label='participants');r.send('Enter',label='start-chain')
    for stage in ('tournament','attack','patch'):
        result=settle(r)
        assert (result.get('outcome') or '').startswith('Complete'), result
        saved=[p for p in r.results.glob('*.md') if p.stat().st_size]
        assert saved,'Stage did not save: '+stage
        before=result.get('action')
        r.quit();r.launch(resume=True);r.wait('decision.ready')
        until=time.monotonic()+10
        while time.monotonic()<until:
            text=r.tm('capture-pane','-p','-t','review')
            if 'Saved' in text or 'saved' in text:break
            time.sleep(.04)
        else:raise AssertionError('Resumed stage never rendered its saved result: '+stage)
        assert r.state().get('action')==before, (stage,before,r.state())
        r.shot('resumed-'+stage)
        if stage!='patch':
            r.send('Enter',label='next-after-'+stage)
            if r.state().get('id')=='decision.admission':r.send('Enter',label='confirm-next')
    r.send('v',label='read-resumed-patch');r.wait('reader.ready')
    r.send('End',label='resumed-patch-end')
    r.wait(lambda s:'End of document' in r.tm('capture-pane','-p','-t','review'),8)
    assert 'End of document' in r.tm('capture-pane','-p','-t','review')
    r.send('Escape',label='reader-close')


def select_action(r, action):
    key={'Ask':'a','Forge':'f','Grill':'g'}[action]
    if '['+key+']' not in r.tm('capture-pane','-p','-t','review'):
        r.send('Tab',label='expand-result-actions')
    assert '['+key+']' in r.tm('capture-pane','-p','-t','review'), 'Missing action '+action
    r.send(key,label='choose-'+action)


def result_followup(r, action):
    from provider import Provider
    r.fixture.close()
    r.fixture=Provider(r.binary.parent/'examples/mock_openrouter',r.state_dir,'modes-a')
    r.env={key:value for key,value in r.env.items() if not key.startswith('SQUAD_MODEL_')}
    r.env.update(r.fixture.exports)
    r.launch();r.wait('wizard.start');result=r.contest()
    assert (result.get('outcome') or '').startswith('Complete'),result
    initial={p.name:p.read_bytes() for p in r.results.glob('*.md')}
    select_action(r,action)
    r.wait('decision.admission')
    r.send('Escape',label='back-from-followup');r.wait('decision.ready')
    assert all((r.results/name).read_bytes()==body for name,body in initial.items())
    select_action(r,action);r.wait('decision.admission')
    r.send('Enter',label='admit-followup');result=settle(r)
    assert (result.get('outcome') or '').startswith('Complete'),result
    assert len(list(r.results.glob('*.md')))>len(initial),'Followup did not save a new artifact'
    r.send('q',label='leave-result')
    r.wait(lambda s:s.get('id') in ('wizard.start','wizard.expert_offer','room.ready'))
    assert not (r.out/'exit-code').exists(),'Leave unexpectedly quit the application'


def setup_key_destination(r):
    destination=r.home/'review.settings'
    for absolute in (False,True):
        if absolute:
            r.quit()
            other=r.home/'separate-home';other.mkdir()
            r.env['HOME']=str(other)
        r.launch();r.wait('setup.key')
        expected=str(destination) if absolute else '~/review.settings'
        def shown(state):
            text=r.tm('capture-pane','-p','-t','review')
            return expected in ''.join(line.strip(' │┃') for line in text.splitlines())
        r.wait(shown,8)
        text=r.tm('capture-pane','-p','-t','review')
        assert "in this session's folder" not in text,text
        assert 'Saved only when you finish setup' in text,text
        assert not destination.exists(),'Displaying the destination saved a credential'
        r.shot('absolute-key-destination' if absolute else 'home-key-destination')


def unique_key_reference(r):
    r.launch();r.wait('wizard.start');result=r.contest()
    assert (result.get('outcome') or '').startswith('Complete'),result
    saved={p.name:p.read_bytes() for p in r.results.glob('*.md')}
    def scan(global_keys):
        collected={}
        previous=None
        for _ in range(30):
            frame=''
            match=None
            def painted_page(_):
                nonlocal frame,match
                frame=r.tm('capture-pane','-p','-t','review')
                match=re.search(r'(\d+)-(\d+) of (\d+) · (PgDn more|end)',frame)
                if not match or int(match[1])==previous:
                    return False
                if previous is not None:
                    return True
                if global_keys:
                    return any(line.strip(' │┃') in ('Global keys','Room key reference')
                               for line in frame.splitlines())
                return 'What can I do here?' in frame
            r.wait(painted_page)
            first,last,total=map(int,match.group(1,2,3))
            for n,line in enumerate(frame.splitlines()[2:r.h-4]):
                text=line.strip(' │┃')
                if ': ' in text:
                    key,action=text.split(': ',1)
                    if global_keys or key=='q':collected[first-1+n]=(key,action)
            if match[4]=='end':break
            previous=first
            r.send('NPage',label='reference-page')
        else:raise AssertionError('Key reference did not reach its end')
        keys={}
        for key,action in collected.values():keys.setdefault(key,[]).append(action)
        assert all(len(actions)==1 for actions in keys.values()),keys
        return keys
    def check(label,q_action=None):
        origin=r.state().copy()
        r.send('F1',label='context-keys-'+label);r.wait(lambda state:bool(state.get('help')))
        if r.state()['help'].get('index'):r.send('Tab',label='reference-reader')
        scan(False)
        r.send('g',label='global-keys-'+label);r.wait(lambda state:state['help']['globals'])
        keys=scan(True)
        if q_action:assert keys.get('q')==[q_action],keys
        r.shot('unique-keys-'+label)
        r.send('q',label='close-reference-'+label)
        r.wait(lambda state:not state.get('help') and state.get('id')==origin['id'])
        for key in ('input_length','cursor','reader_scroll'):assert r.state().get(key)==origin.get(key),(label,key)
    check('result')
    r.send('v',label='reference-result-reader');r.wait('reader.ready');check('reader')
    r.send('Escape',label='reference-reader-back');r.wait('decision.ready')
    r.send('q',label='reference-leave-result');r.wait('wizard.start');r.send('c',label='reference-composer');check('composer')
    for key,label in [('F8','models'),('F12','debug')]:
        r.send(key,label='reference-panel-'+label);check(label,'Close panel');r.send('q',label='close-panel-'+label)
    r.command('/set');check('settings','Close panel');r.send('q',label='close-settings-reference')
    r.send('F6',label='reference-transcript');r.wait(lambda state:not state.get('focus_input'));check('transcript','Quit from transcript')
    assert all((r.results/name).read_bytes()==body for name,body in saved.items())
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    with sqlite3.connect(database) as db:assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)
    r.send('q',label='reference-quit-transcript')


def capped_cost_statement(r):
    r.launch();r.wait('wizard.start');result=r.contest()
    assert (result.get('outcome') or '').startswith('Complete'),result
    saved={p.name:p.read_bytes() for p in r.results.glob('*.md')}
    r.quit();r.env['SQUAD_DAILY_MAX_USD']='0.50';r.env['SQUAD_DEBATE_CONFIRM_USD']='0.000001'
    r.launch(resume=True);r.wait('decision.ready')
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    with sqlite3.connect(database) as db:before=db.execute('SELECT count(*) FROM work').fetchone()[0]
    r.send('b',label='review-budget-capped-attack');r.wait('decision.admission')
    r.wait(lambda state:'Uncapped maximum' in r.tm('capture-pane','-p','-t','review'),15)
    text=r.tm('capture-pane','-p','-t','review')
    assert text.count('Likely $')==1,text
    lines=[line.strip() for line in text.splitlines() if any(part in line for part in ('Likely $','hard remaining-budget cap','saved result may be partial'))]
    assert len(lines)==3,lines
    assert 'daily spending limit still applies' not in text,text
    assert 'Enter Back' in text and '[q] Back to the result' in text,text
    r.shot('single-capped-cost-statement')
    r.send('Enter',label='capped-default-back');r.wait('decision.ready')
    with sqlite3.connect(database) as db:
        assert db.execute('SELECT count(*) FROM work').fetchone()[0]==before,'Enter admitted work above the confirmation limit'
        assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)
    assert all((r.results/name).read_bytes()==body for name,body in saved.items())


def startup_early_input(r):
    from tui_slice_c import hold, launch_unobserved
    brief='EARLY_BRIEF bounded offline queue'
    r.setup=True
    (r.home/'review.settings').touch(mode=0o600)
    with hold(r,'/chat/completions') as (entered,release):
        launch_unobserved(r,('--ping',))
        assert entered.wait(10),'Room opening never reached fixture'
        r.wait(lambda s:'Opening your room' in r.tm('capture-pane','-p','-t','review'))
        r.tm('send-keys','-t','review','-l',brief)
        r.tm('send-keys','-t','review','Enter')
        time.sleep(.12);r.shot('early-input-opening-screen')
        r.wait(lambda s:'Room is still opening' in r.tm('capture-pane','-p','-t','review'),5)
        r.shot('early-input-refused')
        release.set()
        r.wait('wizard.start',40)
        assert r.state().get('input_length',0)==0,r.state()
        database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
        with sqlite3.connect(database) as db:
            assert db.execute('SELECT count(*) FROM contests').fetchone()==(0,)
            assert not any(brief in p for (p,) in db.execute("SELECT payload FROM events WHERE kind='message.user'"))
        result=r.contest()
        assert (result.get('outcome') or '').startswith('Complete'),result
        assert any(p.stat().st_size for p in r.results.glob('*.md'))


def failed_result_action(r, action):
    r.launch();r.wait('wizard.start');r.send('c',label='failure-action-composer')
    mode='bass_ackwards_prd' if action=='judge' else 'negative_nancy'
    r.command('@all $'+mode+' Design a bounded offline queue')
    failed=settle(r,120)
    assert (failed.get('outcome') or '').startswith('Failed'),failed
    before={p.name:p.read_bytes() for p in r.results.glob('*.md')}
    assert before
    r.fixture.restart('happy')
    if action=='edit':
        r.send('i',label='edit-failed-request')
        r.wait(lambda s:s.get('input_length',0)>10 and s.get('id') in ('room.ready','failure.ready'))
        text=r.tm('capture-pane','-p','-t','review')
        assert 'bounded offline queue' in text and '$negative_nancy' in text and r.state().get('focus_input'),text
        assert all((r.results/name).read_bytes()==body for name,body in before.items())
        r.send('Enter',label='submit-edited-request')
        result=settle(r)
        assert (result.get('outcome') or '').startswith('Complete'),result
        assert len(list(r.results.glob('*.md')))>len(before)
        r.send('v',label='read-edited-result');r.wait('reader.ready');r.send('End',label='edited-result-end')
        r.wait(lambda s:'End of document' in r.tm('capture-pane','-p','-t','review'))
    else:
        r.send('h',label='change-failed-judge')
        r.wait(lambda s:'judge' in r.tm('capture-pane','-p','-t','review').lower() and 'setup' in s.get('id',''),40)
        text=r.tm('capture-pane','-p','-t','review')
        assert 'judge' in text.lower() and any(w in text.lower() for w in ('choose','select','model')),text
        r.shot('judge-repair-picker')
        assert all((r.results/name).read_bytes()==body for name,body in before.items())
        r.send('Escape',label='judge-picker-back-keeps-evidence')
        r.wait('decision.ready',40)
        assert all((r.results/name).read_bytes()==body for name,body in before.items())


def prd_review_variant(r, choice):
    r.launch();r.wait('wizard.start');r.send('c',label='review-variant-composer')
    r.command('/set PRD_HUMAN_REVIEW 1');r.send('Escape',label='review-variant-settings-back')
    r.command('@all $bass_ackwards_prd Design a bounded offline queue')
    r.wait(lambda s:s.get('pending_human'),40)
    r.wait(lambda s:all(word in r.tm('capture-pane','-p','-t','review') for word in ('/answer','/continue','/stop')))
    text=r.tm('capture-pane','-p','-t','review')
    assert '/answer' in text and '/continue' in text and '/stop' in text,text
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    if choice=='edit':
        note='Keep the supplied retention requirement'
        r.command('/answer '+note)
        r.wait(lambda s:s.get('pending_human') and not s.get('awaiting_ack'))
        with sqlite3.connect(database) as db:
            assert any(json.loads(p).get('text')==note for (p,) in db.execute("SELECT payload FROM events WHERE kind='contest.human_answered'"))
        r.command('/continue')
    else:r.command('/stop')
    result=settle(r)
    assert not result.get('awaiting_ack') and not result.get('pending_human'),result
    assert (result.get('outcome') or '').startswith('Complete' if choice=='edit' else 'Stopped'),result
    with sqlite3.connect(database) as db:
        assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)
        assert db.execute("SELECT count(*) FROM work WHERE status IN ('queued','running')").fetchone()==(0,)
        if choice=='edit':assert db.execute("SELECT count(*) FROM work WHERE kind='bass_ackwards_prd.apply'").fetchone()[0]>0
    assert any(p.stat().st_size for p in r.results.glob('*.md'))
    r.send('v',label='review-variant-reader');r.wait('reader.ready');r.send('End',label='review-variant-end')
    r.wait(lambda s:'End of document' in r.tm('capture-pane','-p','-t','review'))


def human_pause(r, mode):
    r.launch();r.wait('wizard.start');r.send('c',label='human-composer')
    if mode=='bass_ackwards_prd':
        r.command('/set PRD_HUMAN_REVIEW 1');r.send('Escape',label='human-review-setting')
    r.command('@all $'+mode+' Design a bounded offline queue')
    def pause_visible(state):
        return (state.get('pending_pick') or state.get('pending_human')) and any(
            word in r.tm('capture-pane','-p','-t','review').lower()
            for word in ('choose','waiting','review','continue')
        )
    r.wait(pause_visible, 40)
    r.shot('human-pause-visible')
    r.send('F1',label='pause-help');r.wait(lambda s:bool(s.get('help')))
    r.send('Escape',label='pause-help-close')
    r.send('Enter',label='human-default')
    try:
        result=settle(r)
    except TimeoutError as exc:
        if not r.state().get('awaiting_ack') or r.state().get('pending_human') or not any(p.stat().st_size for p in r.state_dir.rglob('*.md')):raise
        raise AssertionError('TUI-D-002: PRD human review saved its result but never released acknowledgement: '+str(exc)) from exc
    assert (result.get('outcome') or '').startswith('Complete'),result
    assert any(p.stat().st_size for p in r.results.glob('*.md'))


def alias(r):
    r.launch();r.wait('wizard.start');r.send('c',label='alias-composer')
    r.command('@all $why_it_fails Keep jobs in a bounded queue. Authenticate callers and retain daily backups.')
    result=settle(r)
    assert (result.get('outcome') or '').startswith('Complete'),result
    dbpath=next((r.state_dir/'data').glob('sessions/*/squad.db'))
    with sqlite3.connect(dbpath) as db:
        assert db.execute("SELECT count(*) FROM contests WHERE kind='negative_nancy'").fetchone()[0]==1
    assert any(p.stat().st_size for p in r.results.glob('*.md'))


def composer_mouse(r):
    r.launch();r.wait('wizard.start');r.send('c',label='mouse-composer')
    r.send(text='@member0 abcdefghij',label='mouse-draft')
    assert r.state()['cursor']==19
    r.send('F6',label='mouse-transcript-focus');assert not r.state()['focus_input']
    r.journal.emit('dispatch',key='SGR left click',column=15,row=r.h-1,before=r.state())
    r.tm('send-keys','-t','review','-l',f'\x1b[<0;15;{r.h-1}M\x1b[<0;15;{r.h-1}m')
    r.wait(lambda s:s.get('focus_input') is True
           and 'INPUT ·' in r.tm('capture-pane','-p','-t','review'))
    assert r.state()['cursor']==19
    r.shot('mouse-composer-focused')
    r.send(text='Z',label='type-in-clicked-composer')
    assert '@member0 abcdefghijZ' in r.tm('capture-pane','-p','-t','review')
    r.send('Enter',label='submit-mouse-edited-message')
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    def durable(_):
        with sqlite3.connect(database) as db:return db.execute("SELECT count(*) FROM events WHERE kind='message.final'").fetchone()[0]>0
    r.wait(durable,15)
    with sqlite3.connect(database) as db:
        bodies=[json.loads(p)['text'] for (p,) in db.execute("SELECT payload FROM events WHERE kind='user.message'")]
        assert any('abcdefghijZ' in body for body in bodies),bodies
        assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)


def overlay_help_priority(r, panel):
    r.launch();r.wait('wizard.start');result=r.contest()
    assert (result.get('outcome') or '').startswith('Complete'),result
    saved={p.name:p.read_bytes() for p in r.results.glob('*.md')}
    assert saved
    def visible(marker):r.wait(lambda s:marker in r.tm('capture-pane','-p','-t','review'),8)
    def help_is(topic, marker):
        r.send('F1',label=panel+'-help')
        r.wait(lambda s:bool(s.get('help')))
        assert r.state()['help']['topic']==topic, panel+' help is shadowed: '+str(r.state()['help'])
        visible(marker);r.shot(panel+'-visible-help')
    if panel=='reader-palette':
        r.send('v',label='priority-reader');r.wait('reader.ready')
        r.send('End',label='priority-reader-end');visible('End of document')
        before=r.tm('capture-pane','-p','-t','review');scroll=r.state()['reader_scroll']
        r.send('C-p',label='palette-over-reader');r.wait('palette')
        help_is('palette','Command palette')
        r.send('Escape',label='priority-help-back');r.wait(lambda s:not s.get('help') and s.get('id')=='palette')
        r.send('Escape',label='priority-palette-back');r.wait('reader.ready')
        r.wait(lambda s:r.tm('capture-pane','-p','-t','review')==before)
        assert r.state()['reader_scroll']==scroll
    else:
        r.send('q',label='priority-leave-result')
        r.wait(lambda s:s.get('id') in ('wizard.start','room.ready'))
        if r.state()['id']=='wizard.start':r.send('c',label='priority-debug-composer')
        draft='Preserve the overlay draft'
        r.send(text=draft,label='priority-retained-draft')
        r.send('F12',label='priority-debug');visible('draws')
        origin=r.state().copy()
        if panel=='debug-palette':
            r.send('C-p',label='palette-over-debug');r.wait('palette')
            help_is('palette','Command palette')
            r.send('Escape',label='priority-help-back');r.wait(lambda s:not s.get('help') and s.get('id')=='palette')
            r.send('Escape',label='priority-palette-back');visible('draws')
        else:
            r.send('C-c',label='quit-over-debug');r.wait('quit.confirmation')
            help_is('quit-confirm','Discard unsaved draft?')
            r.send('Escape',label='priority-help-back');r.wait(lambda s:not s.get('help') and s.get('id')=='quit.confirmation')
            r.send('Escape',label='priority-keep-draft');visible('draws')
        assert r.state()['input_length']==origin['input_length']==len(draft)
        assert r.state()['cursor']==origin['cursor']
        r.send('q',label='priority-close-debug');visible(draft)
        r.send('C-u',label='priority-clear-private-draft')
    assert all((r.results/name).read_bytes()==body for name,body in saved.items())
    for database in (r.state_dir/'data/sessions').glob('*/squad.db'):
        with sqlite3.connect(database) as db:
            assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)
            assert db.execute("SELECT count(*) FROM contests WHERE kind='tournament'").fetchone()[0]>=1
            assert db.execute("SELECT count(*) FROM work WHERE status IN ('queued','running')").fetchone()==(0,)


def overlay_quits(r):
    for index,(action,marker,topic) in enumerate((('F8','member0','participants'),('/set','ROUNDS','settings'),('/sessions','Sessions','sessions'),('/help commands','Commands','commands'))):
        r.launch(resume=bool(index));r.wait('wizard.start');r.send('c',label='overlay-quit-composer')
        if action.startswith('/'):r.command(action)
        else:r.send(action,label='overlay-open-'+topic)
        before=r.tm('capture-pane','-p','-t','review');assert marker in before,before
        if topic=='commands':
            r.send('F1',label='commands-help-toggle');r.wait(lambda s:not s.get('help'))
            r.command('/help commands');r.wait(lambda s:(s.get('help') or {}).get('topic')=='commands')
        else:
            r.send('F1',label='overlay-help-'+topic);r.wait(lambda s:(s.get('help') or {}).get('topic')==topic)
            r.send('Escape',label='overlay-help-return-'+topic);r.wait(lambda s:not s.get('help'))
        assert r.tm('capture-pane','-p','-t','review')==before
        r.send('C-c',label='overlay-quit-'+topic);r.wait(lambda s:(r.out/'exit-code').exists(),8)
    for path in (r.state_dir/'data/sessions').glob('*/squad.db'):
        with sqlite3.connect(path) as db:assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)


def session_controls(r):
    def frame():return r.tm('capture-pane','-p','-t','review')
    def visible(text):
        r.wait(lambda _:text in frame(),8)
    def named(path):
        with sqlite3.connect(path/'squad.db') as db:return db.execute('SELECT name FROM session_lifecycle WHERE singleton=1').fetchone()[0]
    def help_back():
        before=frame();r.send('F1',label='session-edit-help');r.wait(lambda s:bool(s.get('help')))
        r.send('Escape',label='session-edit-help-close');r.wait(lambda s:not s.get('help'))
        assert frame()==before,'Help changed the session editor'
    r.launch();r.wait('wizard.start');r.contest()
    first=next((r.state_dir/'data/sessions').iterdir())
    r.quit();r.launch();r.wait('wizard.start');r.contest()
    second=next(p for p in (r.state_dir/'data/sessions').iterdir() if p!=first)
    r.quit();r.launch();r.wait('wizard.start');r.send('c',label='session-controls-composer')
    current=next(p for p in (r.state_dir/'data/sessions').iterdir() if p not in (first,second))
    saved={p.name:p.read_bytes() for p in r.results.glob('*.md')}
    ledgers={}
    for directory in (first,second):
        with sqlite3.connect(directory/'squad.db') as db:ledgers[directory.name]=db.execute('SELECT * FROM spend_daily ORDER BY day').fetchall()
    assert saved
    r.command('/sessions');visible('r rename')
    before=frame();r.send('Down',label='session-browse-down');assert frame()!=before
    r.send('Up',label='session-browse-up');assert frame()==before
    r.send('NPage',label='session-browse-page-down');assert frame()!=before
    r.send('PPage',label='session-browse-page-up');assert frame()==before
    help_back();r.send('Enter',label='session-browse-current');r.wait(lambda s:'r rename' not in frame())
    r.command('/sessions');r.send('Down',label='select-saved-session')
    original=named(second)
    r.send('r',label='rename-session');visible('Rename session');help_back()
    r.send('C-u',label='rename-clear');r.send('Enter',label='rename-empty-refusal');visible('Name cannot be empty')
    r.send(text='Cancelled name',label='rename-cancelled-name');r.send('Escape',label='rename-cancel')
    assert named(second)==original
    r.send('r',label='rename-editor');r.send('C-u',label='rename-clear-again')
    r.tm('set-buffer','Aé漢B');r.tm('paste-buffer','-p','-r','-t','review');visible('Aé漢B')
    for key,expected in [('Home','│Aé漢B'),('Right','A│é漢B'),('Delete','A│漢B'),('End','A漢B│'),('BSpace','A漢│'),('Left','A│漢')]:
        r.send(key,label='rename-'+key);visible(expected)
    r.send(text='X',label='rename-insert');visible('AX│漢')
    r.send('Right',label='rename-unicode-right');r.send(text='Y',label='rename-final-character');visible('AX漢Y│')
    r.send('Enter',label='rename-save');visible('Session renamed')
    assert named(second)=='AX漢Y'
    r.send('Delete',label='delete-key-alias');visible('Delete session: AX漢Y');help_back()
    for key,expected in [('Down','> Delete conversation; keep files'),('Left','> Keep'),('Right','> Delete conversation; keep files'),('Up','> Keep'),('Tab','> Delete conversation; keep files'),('Down','> Delete conversation and session files'),('Tab','> Keep')]:
        r.send(key,label='delete-choice-'+key);visible(expected)
    r.send('C-c',label='quit-from-delete-confirmation');r.wait(lambda s:(r.out/'exit-code').exists(),8)
    assert (second/'squad.db').exists()
    r.launch(resume=True);r.wait('wizard.start');r.send('c',label='resume-delete-composer')
    r.command('/sessions');r.send('Down',label='resume-delete-selection');r.send('d',label='resume-delete-confirmation')
    visible('Delete session: AX漢Y')
    r.send('q',label='delete-q-cancel');visible('r rename');assert (second/'squad.db').exists()
    r.send('d',label='delete-letter');r.send('Escape',label='delete-escape-cancel');visible('r rename')
    r.send('d',label='delete-keep');r.send('Enter',label='delete-default-keep');visible('r rename')
    assert (second/'squad.db').exists()
    r.send('d',label='delete-conversation');r.send('Down',label='keep-saved-files');r.send('Enter',label='confirm-conversation-delete')
    visible('Session deleted');assert not (second/'squad.db').exists()
    assert all((r.results/name).read_bytes()==body for name,body in saved.items())
    r.send('d',label='delete-other-with-files');visible('Delete session:')
    r.send('Down',label='delete-files-next');r.send('Down',label='delete-session-files');r.send('Enter',label='confirm-file-deletion')
    visible('Session deleted');assert not first.exists()
    assert (current/'squad.db').exists()
    for identifier,before in ledgers.items():
        with sqlite3.connect(r.state_dir/'data/deleted-sessions'/identifier/'ledger.db') as db:
            assert db.execute('SELECT * FROM spend_daily ORDER BY day').fetchall()==before
            assert db.execute('SELECT deleted FROM session_lifecycle').fetchone()==(1,)
            assert db.execute('SELECT count(*) FROM events').fetchone()==(0,)
    r.send('d',label='protect-current-session');visible('Cannot delete the currently open session')
    r.send('Escape',label='close-session-picker');r.command('/sessions');r.send('r',label='current-session-rename')
    r.send('C-c',label='quit-from-session-rename');r.wait(lambda s:(r.out/'exit-code').exists(),8)
    with sqlite3.connect(current/'squad.db') as db:assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)
    r.launch(resume=True);r.wait('wizard.start');r.send('c',label='resume-session-rename-composer')
    r.command('/sessions');r.send('r',label='resume-session-rename');visible('Rename session')
    r.send('Escape',label='close-resumed-rename');r.send('q',label='close-resumed-sessions')
    r.command('/sessions');r.send('C-c',label='quit-session-browse');r.wait(lambda s:(r.out/'exit-code').exists(),8)
    assert all((r.results/name).read_bytes()==body for name,body in saved.items())


def session_empty_picker(r):
    # A live current session is intentionally protected from deletion. Exercise
    # the genuine empty-list producer by temporarily removing only this run's
    # private data mount, then restore every original byte and continue the room.
    import shutil
    r.launch();r.wait('wizard.start');result=r.contest()
    assert (result.get('outcome') or '').startswith('Complete'),result
    saved={p.name:p.read_bytes() for p in r.results.glob('*.md')};assert saved
    r.send('q',label='empty-picker-leave-result')
    r.wait(lambda s:s.get('id') in ('wizard.start','room.ready'))
    if r.state()['id']=='wizard.start':r.send('c',label='empty-picker-composer')
    data=r.state_dir/'data';retained=r.state_dir/'data-retained-empty-picker'
    database=next((data/'sessions').glob('*/squad.db'))
    with sqlite3.connect(database) as db:
        original_events=db.execute('SELECT count(*) FROM events').fetchone()[0]
    data.rename(retained);data.mkdir();(data/'empty-picker-fixture-owner').write_text('private fixture')
    try:
        def visible(marker):r.wait(lambda s:marker in r.tm('capture-pane','-p','-t','review'),12)
        for close in ('Escape','q','Enter'):
            r.command('/sessions');visible('No saved sessions.')
            assert 'Start work in this room' in r.tm('capture-pane','-p','-t','review')
            before=r.tm('capture-pane','-p','-t','review')
            r.send('F1',label='empty-picker-help');r.wait(lambda s:(s.get('help') or {}).get('topic')=='sessions')
            assert 'What can I do here?' in r.tm('capture-pane','-p','-t','review')
            r.send('Escape',label='empty-picker-help-back');r.wait(lambda s:not s.get('help'))
            assert r.tm('capture-pane','-p','-t','review')==before
            r.shot('empty-picker-'+close)
            r.send(close,label='empty-picker-close-'+close)
            r.wait(lambda s:'No saved sessions.' not in r.tm('capture-pane','-p','-t','review'))
            if r.state()['id']=='wizard.start':r.send('c',label='empty-picker-return-composer')
    finally:
        assert retained.is_dir() and (data/'empty-picker-fixture-owner').exists()
        shutil.rmtree(data);retained.rename(data)
    r.command('/sessions')
    r.wait(lambda s:'r rename' in r.tm('capture-pane','-p','-t','review') and 'No saved sessions.' not in r.tm('capture-pane','-p','-t','review'))
    r.send('Escape',label='restored-picker-close')
    with sqlite3.connect(database) as db:
        assert db.execute('SELECT count(*) FROM events').fetchone()[0]==original_events
        assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)
    r.command('@member0 The restored room remains usable')
    def answered(_):
        with sqlite3.connect(database) as db:return db.execute("SELECT count(*) FROM events WHERE kind='message.final'").fetchone()[0]>0 and db.execute('SELECT count(*) FROM events').fetchone()[0]>original_events
    r.wait(answered,20)
    r.send('End',label='restored-picker-live-reply')
    r.wait(lambda s:'SOURCE_fixture/member0' in r.tm('capture-pane','-p','-t','review'))
    assert all((r.results/name).read_bytes()==body for name,body in saved.items())


def offline_member_recovery(r):
    # The earlier probe incorrectly expected an unresolved model to enter the
    # room. Assert the actual startup refusal and its documented quit/repair path.
    r.env['COLORFGBG']='15;0'
    r.env['SQUAD_MODEL_MEMBER0']='fixture/not-in-catalog'
    from tui_slice_c import launch_unobserved, rendered_help
    launch_unobserved(r)
    r.wait(lambda s:'Model check needs attention' in r.tm('capture-pane','-p','-t','review'),40)
    rendered_help(r,'Model check')
    for database in (r.state_dir/'data/sessions').glob('*/squad.db'):
        with sqlite3.connect(database) as db:assert db.execute('SELECT count(*) FROM work').fetchone()==(0,)
    r.tm('send-keys','-t','review','q');r.wait(lambda s:(r.out/'exit-code').exists(),8)
    assert (r.out/'exit-code').read_text()=='0'
    r.env['SQUAD_MODEL_MEMBER0']='fixture/member0'
    r.launch();r.wait('wizard.start');result=r.contest()
    assert (result.get('outcome') or '').startswith('Complete'),result
    assert any(p.stat().st_size for p in r.results.glob('*.md'))
    r.send('v',label='startup-repaired-reader');r.wait('reader.ready');r.send('End',label='startup-repaired-reader-end')
    r.wait(lambda s:'End of document' in r.tm('capture-pane','-p','-t','review'),8)
    assert 'End of document' in r.tm('capture-pane','-p','-t','review')
    for database in (r.state_dir/'data/sessions').glob('*/squad.db'):
        with sqlite3.connect(database) as db:assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)


def quote_source(r, event):
    if r.state().get('focus_input'):r.send('F6',label='focus-quote-source')
    for direction in ('Up','Down'):
        for _ in range(24):
            if r.state().get('message_focus')==event:break
            r.send(direction,label='seek-quote-source')
        if r.state().get('message_focus')==event:break
    assert r.state().get('message_focus')==event,'The original source cannot receive transcript focus'
    r.send('Space',label='select-quote-source');r.send('Enter',label='source-actions')
    r.wait(lambda s:s.get('action_menu'))
    r.send('Enter',label='attach-quote-source');r.wait(lambda s:s.get('focus_input') and not s.get('action_menu'))
    r.wait(lambda s:any(marker in r.tm('capture-pane','-p','-t','review') for marker in ('Quoted 1','1 quoted reply')),8)


def dismiss_error(r):
    for _ in range(5):
        if not r.state().get('error'):return
        r.send('Escape',label='dismiss-case-error')
    assert not r.state().get('error'),r.state()


def case_recovery(r, kind):
    r.env['COLORFGBG']='15;0'
    r.launch();r.wait('wizard.start');r.send('c',label='case-composer')
    r.command('@member1 Synthetic source to judge')
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    def count(event):
        with sqlite3.connect(database) as db:return db.execute('SELECT count(*) FROM events WHERE kind=?',(event,)).fetchone()[0]
    if kind=='key':r.wait(lambda s:s.get('error') and not s.get('awaiting_ack'),20)
    else:r.wait(lambda s:count('message.final')>0,20)
    with sqlite3.connect(database) as db:
        source=db.execute('SELECT id FROM events WHERE kind=? ORDER BY seq LIMIT 1',('user.message' if kind=='key' else 'message.final',)).fetchone()[0]
    dismiss_error(r);quote_source(r,source)
    if kind=='provider':r.fixture.restart('server-500')
    question='Is this source consistent?'
    r.command('@judge '+question)
    def failed_case(state):
        with sqlite3.connect(database) as db:
            failed=[json.loads(p) for (p,) in db.execute("SELECT payload FROM events WHERE kind='work.state'") if json.loads(p).get('caseId') and json.loads(p).get('status')=='failed']
            active=db.execute("SELECT count(*) FROM work WHERE case_id IS NOT NULL AND status IN ('queued','running')").fetchone()[0]
        return failed and active==0 and state.get('error') and not state.get('awaiting_ack')
    r.wait(failed_case,60)
    assert count('case.opened')>=1
    r.send('F1',label='failed-case-recovery-help');r.wait(lambda s:(s.get('help') or {}).get('topic')=='error')
    marker='Send again: Up recalls it.' if kind=='key' else 'Check model configuration'
    assert marker in r.tm('capture-pane','-p','-t','review')
    r.shot('live-recovery-'+kind)
    r.send('Escape',label='failed-case-help-return');dismiss_error(r)
    if kind=='key':
        if not r.state().get('focus_input'):r.send('F6',label='recall-case-composer')
        r.send('Up',label='recall-failed-judge-question')
        assert question in r.tm('capture-pane','-p','-t','review') and r.state()['input_length']>0
        r.quit();r.env['OPENROUTER_API_KEY']='repaired-fixture-credential'
        r.launch(resume=True);r.wait(lambda s:s.get('id') in ('wizard.start','room.ready','failure.ready','decision.ready'))
        if r.state()['id']=='wizard.start':r.send('c',label='repaired-case-composer')
        dismiss_error(r)
    else:
        r.fixture.restart('happy')
        before=count('message.final');r.command('@member2 A recovered request')
        r.wait(lambda s:count('message.final')>before,20)
        r.send('End',label='recovered-member-live')
        r.wait(lambda s:'SOURCE_fixture/member2' in r.tm('capture-pane','-p','-t','review'),8)
    r.send('C-u',label='clear-recovered-case-draft');quote_source(r,source)
    r.command('@judge '+question)
    r.wait(lambda s:count('case.ruling')>=1,30);r.send('End',label='healthy-ruling-live')
    r.wait(lambda s:'STANDALONE_RULING' in r.tm('capture-pane','-p','-t','review'),8)
    with sqlite3.connect(database) as db:
        ruling=db.execute("SELECT id FROM events WHERE kind='case.ruling' ORDER BY seq DESC LIMIT 1").fetchone()[0]
        opened=count('case.opened')
    quote_source(r,ruling);r.command('@judge What uncertainty remains?')
    r.wait(lambda s:count('case.ruling')>=2,30);r.send('End',label='followup-ruling-live')
    r.wait(lambda s:'FOLLOWUP_RULING' in r.tm('capture-pane','-p','-t','review'),8)
    with sqlite3.connect(database) as db:
        rulings=[json.loads(p) for (p,) in db.execute("SELECT payload FROM events WHERE kind='case.ruling' ORDER BY seq")]
        assert rulings[-1]['caseId']==rulings[-2]['caseId']
        assert count('case.opened')==opened,'Follow-up opened a different case'
    dismiss_error(r);r.command('@all $tournament Design a bounded offline queue')
    result=settle(r)
    assert (result.get('outcome') or '').startswith('Complete') and not result.get('save_failed'),result
    assert any(p.stat().st_size for p in r.results.glob('*.md'))
    r.send('v',label='case-recovery-report');r.wait('reader.ready');r.send('End',label='case-recovery-reader-end')
    r.wait(lambda s:'End of document' in r.tm('capture-pane','-p','-t','review'),8)
    assert 'End of document' in r.tm('capture-pane','-p','-t','review')
    with sqlite3.connect(database) as db:assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)


def palette_stream_stop(r, query):
    r.launch();r.wait('wizard.start');r.send('c',label='palette-stream-composer')
    r.command('@member0 Stop a selected streaming reply')
    r.wait(lambda s:'FIRST_TOKEN' in r.tm('capture-pane','-p','-t','review'),20)
    r.send('F6',label='palette-stream-focus');r.send('Up',label='palette-stream-reply')
    r.wait(lambda s:'Enter Actions' in r.tm('capture-pane','-p','-t','review'),8)
    r.send('C-p',label='stream-palette');r.wait('palette');r.send(text=query,label='stream-palette-filter')
    r.wait(lambda s:s.get('palette_filter_length')==len(query))
    entry=r.state().get('palette_entry')
    expected='Stop reply' if query=='x' else 'Open / submit'
    assert entry and entry['title']==expected and entry['key']==query,entry
    assert entry['unavailable'] is None,'Palette refuses a focused running reply: '+str(entry)
    assert expected in r.tm('capture-pane','-p','-t','review')
    r.send('Enter',label='palette-stop-stream')
    if query=='Enter':
        r.wait(lambda s:s.get('action_menu'))
        assert 'Enter Stop' in r.tm('capture-pane','-p','-t','review')
        r.send('Enter',label='actions-stop-stream')
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    def cancelled(_):
        with sqlite3.connect(database) as db:return db.execute("SELECT count(*) FROM work WHERE status='cancelled'").fetchone()[0]>0
    r.wait(cancelled,8)
    r.wait(lambda s:'cancelled' in r.tm('capture-pane','-p','-t','review').lower(),8)


def model_price_recovery(r):
    from tui_slice_c import hold
    def unknown_price(data):
        catalog=json.loads(data)
        for model in catalog['data']:
            if model['id']=='fixture/member0':model['pricing']={}
        return json.dumps(catalog).encode()
    with hold(r,'/models',catalog_transform=unknown_price) as (_,release):
        release.set()
        r.launch();r.wait('wizard.start');r.send('p',label='model-price-build');r.wait('wizard.modes')
        r.send('Down',label='model-price-forge');r.send('Enter',label='model-price-input');r.wait('wizard.input')
        r.send(text='Design a bounded offline queue',label='model-price-material')
        r.send('Enter',label='model-price-participants');r.wait('wizard.participants')
        r.send('Enter',label='model-price-submit')
        r.wait(lambda s:s.get('error') or s.get('recovery_menu'),20)
        text=r.tm('capture-pane','-p','-t','review')
        assert 'pric' in text.lower(),text
        r.send('Down',label='select-price-recovery')
        assert r.state().get('recovery_menu'),r.state()
        r.send('Escape',label='keep-price-refused-draft')
        r.send('Escape',label='leave-price-result')
        if r.state().get('id')=='wizard.start':r.send('c',label='edit-priced-recipients')
        r.command('@member1 @member2 @member3 $forge Design a bounded offline queue')
        result=settle(r)
        assert (result.get('outcome') or '').startswith('Complete'),result
        assert any(p.stat().st_size for p in r.results.glob('*.md'))


def no_judge_recovery(r):
    import journeys
    r.env['SQUAD_JUDGE_MODEL']='fixture/member0'
    journeys.no_judge(r)
    text=r.tm('capture-pane','-p','-t','review')
    assert 'selected model cannot run this request' in text.lower(), text
    database = next((r.state_dir / 'data' / 'sessions').glob('*/squad.db'))
    with sqlite3.connect(database) as db:
        code, pre_start = db.execute(
            "SELECT json_extract(payload,'$.code'), json_extract(payload,'$.recovery.details.preStart') "
            "FROM events WHERE kind='error' ORDER BY seq DESC LIMIT 1"
        ).fetchone()
        assert (code, pre_start) == ('MODEL_UNAVAILABLE', 1), (code, pre_start)
        assert db.execute("SELECT count(*) FROM admission_starts WHERE sent_at IS NOT NULL").fetchone() == (0,)
    r.shot('no-eligible-judge')
    r.quit();r.env['SQUAD_JUDGE_MODEL']='fixture/judge'
    r.env['SQUAD_MODEL_MEMBER2']='fixture/member2'
    r.launch(resume=True);r.wait(lambda s:s.get('id') in ('wizard.start','failure.ready','decision.ready','room.ready'))
    r.send('Escape',label='repair-judge-draft')
    if r.state().get('id')=='wizard.start':r.send('c',label='judge-repair-composer')
    r.command('@member0 @member1 $debate Compare bounded offline queues')
    result=settle(r)
    assert (result.get('outcome') or '').startswith('Complete'),result
    assert any(p.stat().st_size for p in r.results.glob('*.md'))


def accounting_recovery(r):
    r.env['COLORFGBG']='15;0'
    r.launch();r.wait('wizard.start');r.send('c',label='accounting-composer')
    r.command('@member0 Synthetic accounting request')
    time.sleep(1)
    r.send('C-c',label='interrupt-unreconciled-work')
    until=time.monotonic()+45
    while time.monotonic()<until:
        text=r.tm('capture-pane','-p','-t','review')
        if 'Cost unknown' in text or 'accounting to settle' in text:break
        time.sleep(.1)
    else:raise AssertionError('Accounting timeout did not expose the unknown-cost recovery notice')
    r.shot('unknown-cost-visible')
    r.send('Escape',label='dismiss-accounting-notice')
    r.fixture.restart('happy')
    r.command('@all $tournament Design a bounded offline queue')
    result=settle(r)
    assert (result.get('outcome') or '').startswith('Complete'),result
    assert any(p.stat().st_size for p in r.results.glob('*.md'))


def reference_help(r):
    r.launch();r.wait('wizard.start');r.send('c',label='reference-composer')
    for topic in ('guided-material','guided-menus','missingkey','retry','roomlocked'):
        r.command('/help '+topic)
        r.wait(lambda s:(s.get('help') or {}).get('topic')==topic)
        assert 'What can I do here?' in r.tm('capture-pane','-p','-t','review')
        r.send('Escape',label='reference-return-'+topic)
        r.wait(lambda s:not s.get('help') and s.get('id')=='room.ready')
    r.command('/help missingkey');r.wait(lambda s:bool(s.get('help')))
    r.send('F1',label='missingkey-help-toggle');r.wait(lambda s:not s.get('help'))
    for topic in ('missingkey','roomlocked'):
        r.command('/help '+topic);r.wait(lambda s:bool(s.get('help')))
        r.send('C-c',label='reference-quit-'+topic)
        r.wait(lambda s:(r.out/'exit-code').exists(),8)
        if topic=='missingkey':
            r.launch(resume=True);r.wait('wizard.start');r.send('c',label='reference-resume-composer')


def save_action(r):
    r.launch();r.wait('wizard.start');r.results.chmod(0o500)
    try:
        result=r.contest();assert result.get('save_failed'),result
    finally:r.results.chmod(0o700)
    if '[s]' not in r.tm('capture-pane','-p','-t','review'):r.send('Tab',label='expand-save-action')
    assert '[s]' in r.tm('capture-pane','-p','-t','review')
    r.send('s',label='retry-result-save')
    r.wait(lambda s:not s.get('saving') and not s.get('save_failed'),15)
    assert any(p.stat().st_size for p in r.results.glob('*.md'))
    r.send('v',label='read-repaired-save');r.wait('reader.ready')
    r.send('End',label='saved-reader-end');r.wait(lambda s:'End of document' in r.tm('capture-pane','-p','-t','review'),8);assert 'End of document' in r.tm('capture-pane','-p','-t','review')


def error_actions(r):
    r.launch();r.wait('wizard.start');r.contest()
    result=r.wait(lambda s:s.get('id')=='decision.ready' and not s.get('saving'),30)
    assert (result.get('outcome') or '').startswith('Failed'),result
    for key,marker in (('e','Full error'),('c','Repair the OpenRouter key')):
        if '['+key+']' not in r.tm('capture-pane','-p','-t','review'):r.send('Tab',label='expand-failed-actions')
        assert '['+key+']' in r.tm('capture-pane','-p','-t','review')
        r.send(key,label='failed-action-'+key);r.wait('details.status')
        assert marker in r.tm('capture-pane','-p','-t','review')
        r.send('Escape',label='return-from-error-details');r.wait('decision.ready')
    r.send('m',label='choose-model-repair')
    r.wait(lambda s:s.get('id') in ('setup.key','setup.picker'),35)
    screen=r.tm('capture-pane','-p','-t','review')
    assert 'key' in screen.lower() or 'models' in screen.lower(),screen
    database=next((r.state_dir/'data').glob('sessions/*/squad.db'))
    with sqlite3.connect(database) as db:
        assert db.execute("SELECT count(*) FROM contests WHERE kind='tournament'").fetchone()[0]>=1
    r.send('C-c',label='leave-repair-picker')
    r.wait(lambda s:s.get('id')=='setup.quit' or (r.out/'exit-code').exists(),8)
    if not (r.out/'exit-code').exists():r.send('q',label='quit-owned-repair-session')
    r.wait(lambda s:(r.out/'exit-code').exists(),8)
    r.env['OPENROUTER_API_KEY']='repaired-fixture-credential'
    r.launch(resume=True);r.wait(lambda s:s.get('id') in ('wizard.start','decision.ready','failure.ready','room.ready'))
    r.send('Escape',label='return-to-repaired-draft')
    if r.state().get('id')=='wizard.start':r.send('c',label='repaired-composer')
    r.command('@all $tournament Design a bounded offline queue')
    result=settle(r)
    assert (result.get('outcome') or '').startswith('Complete'),result
    assert any(p.stat().st_size for p in r.results.glob('*.md'))


def chain_corruption(r):
    r.launch();r.wait('wizard.start');r.contest()
    r.quit()
    paths=list(r.state_dir.rglob('plan-chains.json'))
    assert len(paths)==1,paths
    path=paths[0];bad=b'{corrupt chain fixture'
    path.write_bytes(bad)
    r.launch(resume=True);r.wait(lambda s:s.get('action')=='FreshChain')
    if r.state().get('id')=='wizard.start':r.send('c',label='show-restored-chain-recovery')
    until=time.monotonic()+8
    while 'could not be loaded' not in r.tm('capture-pane','-p','-t','review') and time.monotonic()<until:time.sleep(.05)
    assert 'could not be loaded' in r.tm('capture-pane','-p','-t','review')
    r.send('o',label='chain-folder-path')
    assert 'Folder:' in r.tm('capture-pane','-p','-t','review')
    assert path.read_bytes()==bad
    r.send('f',label='preserve-and-start-fresh')
    r.wait(lambda s:'could not be loaded' not in r.tm('capture-pane','-p','-t','review'))
    assert any(p.read_bytes()==bad for p in path.parent.glob('plan-chains.json.bad-*'))
    assert json.loads(path.read_text())
    r.wait(lambda s:s.get('id')=='decision.ready' and not s.get('saving'))
    r.send('v',label='read-preserved-result');r.wait('reader.ready')
    r.send('End',label='reader-end');r.wait(lambda s:'End of document' in r.tm('capture-pane','-p','-t','review'),8);assert 'End of document' in r.tm('capture-pane','-p','-t','review')


def input_recovery(r):
    r.env['COLORFGBG']='15;0'
    r.launch();r.wait('wizard.start');r.send('c',label='composer')
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    with sqlite3.connect(database) as db:
        assert db.execute("SELECT count(*) FROM events WHERE kind='user.message'").fetchone()==(0,)
    instruction='Ask everyone: @all <question>'
    r.wait(lambda s:instruction in r.tm('capture-pane','-p','-t','review'),8)
    r.send('F1',label='empty-room-recovery-help')
    r.wait(lambda s:(s.get('help') or {}).get('topic')=='composer')
    assert 'Room composer' in r.tm('capture-pane','-p','-t','review')
    r.send('Escape',label='empty-room-recovery-return');r.wait(lambda s:not s.get('help'))
    assert instruction in r.tm('capture-pane','-p','-t','review')
    for command in ('/not_a_command','@absent hello','@all $rank only one candidate','@member0 $tournament Design a bounded queue'):
        r.command(command)
        r.wait(lambda s:s.get('error'),10)
        text=r.tm('capture-pane','-p','-t','review')
        assert any(word in text.lower() for word in ('unknown','recipient','rank','candidate','need','invalid','entrant','participant')),text
        r.send('F1',label='input-error-help');r.wait(lambda s:bool(s.get('help')))
        r.send('Escape',label='input-error-help-close')
        r.send('Escape',label='dismiss-and-repair');r.wait(lambda s:not s.get('error'))
        r.send('C-u',label='clear-invalid-draft')
    r.command('@member0 Corrected synthetic request')
    database=next((r.state_dir/'data').glob('sessions/*/squad.db'))
    until=time.monotonic()+12
    while time.monotonic()<until:
        with sqlite3.connect(database) as db:
            if db.execute("SELECT count(*) FROM events WHERE kind='message.final'").fetchone()[0]:break
        time.sleep(.05)
    else:raise AssertionError('Corrected request never produced a durable reply')
    r.send('End',label='show-corrected-reply')
    r.wait(lambda s:'SOURCE_fixture/member0' in r.tm('capture-pane','-p','-t','review'),8)
    r.shot('corrected-reply-visible')


def named_failure(fn, marker):
    def run(r):
        try:fn(r)
        except AssertionError as exc:
            if marker not in str(exc):raise RuntimeError('Unexpected assertion before '+marker+': '+str(exc)) from exc
            raise
    return run


def register(add):
    from tui_upgrade import upgrade_notice
    add('upgrade-notice', upgrade_notice)
    add('setup-key-destination',setup_key_destination,setup=True)
    add('key-reference-unique',unique_key_reference)
    add('capped-cost-statement',capped_cost_statement)
    add('startup-early-input',startup_early_input)
    for action in ('edit','judge'):
        add('failed-action-'+action,lambda r,a=action:failed_result_action(r,a),scenario='rate-429')
    for choice in ('edit','cancel'):
        add('pause-bass_ackwards_prd-'+choice,lambda r,c=choice:prd_review_variant(r,c),scenario='human-steps')
    for mode in ('probe','negotiate'):
        add('small-roster-'+mode,lambda r,m=mode:small_roster_recovery(r,m),scenario='wizard-paid')
    from tui_quota_setup import quota_lifecycle, quota_help_and_approval, quota_exit, quota_cap_refusal, quota_paid_unknown, quota_active_cancel, quota_held_active_cancel, destination, unavailable
    from tui_quota_setup import quota_quit_before_running, quota_interrupted_paid_exit
    add('quota-quit-before-running', quota_quit_before_running, scenario='quota-held-active')
    for method in ('sigterm', 'hangup'):
        add('quota-paid-exit-'+method, lambda r, m=method: quota_interrupted_paid_exit(r, m),
            scenario='quota-held-active')
    add('quota-navigation-held',quota_help_and_approval,scenario='quota-held')
    add('quota-quit-idle',lambda r:quota_exit(r,'q'),scenario='quota-held')
    add('quota-interrupt-idle',lambda r:quota_exit(r,'C-c'),scenario='quota-held')
    add('quota-navigation-temporary',quota_lifecycle,scenario='quota-reset')
    add('quota-enter-active',lambda r:quota_active_cancel(r,'Enter'),scenario='quota-active')
    add('quota-quit-transcript',lambda r:quota_held_active_cancel(r,'transcript-q'),scenario='quota-held-active')
    add('quota-models-in-flight',lambda r:quota_held_active_cancel(r,'/models'),scenario='quota-held-active')
    add('quota-temporary-cancel-charge',lambda r:quota_held_active_cancel(r,'q',temporary=True),scenario='quota-temporary-paid')
    add('quota-quit-held-active',lambda r:quota_held_active_cancel(r,'q'),scenario='quota-held-active')
    add('quota-interrupt-held-active',lambda r:quota_held_active_cancel(r,'C-c'),scenario='quota-held-active')
    add('quota-quit-active',lambda r:quota_active_cancel(r,'q'),scenario='quota-active')
    add('quota-interrupt-active',lambda r:quota_active_cancel(r,'C-c'),scenario='quota-active')
    add('quota-paid-unknown',quota_paid_unknown,scenario='quota-paid-unknown')
    add('quota-cap-refusal-positive',lambda r:quota_cap_refusal(r,'5'),scenario='quota-held')
    add('quota-cap-refusal',quota_cap_refusal,scenario='quota-held')
    add('setup-destination',destination,scenario='wizard-free',setup=True)
    add('setup-unavailable',unavailable,scenario='wizard-free-account-quota',setup=True)
    add('stop-confirmation',stop_confirmation,scenario='stream-barrier')
    add('composer-mouse',composer_mouse,fast=True)
    add('overlay-quits',overlay_quits,fast=True)
    for panel in ('reader-palette','debug-palette','debug-quit'):
        add('overlay-help-'+panel,lambda r,p=panel:overlay_help_priority(r,p))
    add('session-controls',session_controls)
    add('session-empty-picker',session_empty_picker)
    add('offline-member',offline_member_recovery)
    add('case-provider-recovery',lambda r:case_recovery(r,'provider'))
    add('case-key-recovery',lambda r:case_recovery(r,'key'),scenario='auth-401')
    add('palette-stream-stop',lambda r:palette_stream_stop(r,'x'),scenario='stream-barrier')
    add('palette-stream-enter-stop',lambda r:palette_stream_stop(r,'Enter'),scenario='stream-barrier')
    add('model-price',model_price_recovery)
    add('no-judge',no_judge_recovery)
    add('accounting',accounting_recovery,scenario='accounting-timeout')
    add('reference-help',reference_help,fast=True)
    add('save-action',save_action)
    add('error-actions',error_actions,scenario='auth-401')
    add('chain-corruption',chain_corruption)
    add('input-recovery',input_recovery,fast=True)
    add('alias',alias)
    for mode in ('debate','grill','bass_ackwards_prd'):
        fn=lambda r,m=mode:human_pause(r,m)
        add('pause-'+mode,fn,scenario='human-steps')
    for action in ('Ask','Forge','Grill'):
        add('result-'+action.lower(),lambda r,a=action:result_followup(r,a))
    add('chain-resumes',chain_resumes)
    add('palette-actions',palette_actions,fast=True)
    add('overlays',overlays,fast=True)
    for mode in BUILD+BREAK:
        fn=lambda r,m=mode:mode_failure(r,m)
        add('failure-'+mode,fn,scenario='rate-429')
