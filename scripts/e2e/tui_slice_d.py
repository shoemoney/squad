"""Slice D: terminal-mode failures and real recovery through the room controls."""
import json
import sqlite3
import time
from tui import BUILD, BREAK, MATERIAL


def settle(r, timeout=80):
    deadline=time.monotonic()+timeout
    while time.monotonic()<deadline:
        state=r.state()
        if state.get('id')=='decision.ready' and not state.get('saving'):
            return state
        text=r.tm('capture-pane','-p','-t','review')
        if state.get('id')=='cost.confirmation':r.send('y',label='approve-fixture-cost')
        elif state.get('id')=='decision.admission':r.send('Enter',label='admit-recovery')
        elif '[Enter]' in text and ('waiting for you' in text or 'CHOOSE' in text or '/continue' in text):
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
    deadline=time.monotonic()+40
    while time.monotonic()<deadline:
        s=r.state();text=r.tm('capture-pane','-p','-t','review')
        if s.get('error') or (s.get('outcome') or '').startswith('Failed'):
            break
        if '[Enter]' in text and ('CHOOSE' in text or 'waiting for you' in text):
            r.send('Enter',label='choose-default-participants')
        time.sleep(.05)
    else:raise AssertionError('Injected rate failure was not exposed for '+mode)
    text=r.tm('capture-pane','-p','-t','review')
    assert any(word in text.lower() for word in ('rate','429','failed','limit')), text
    r.shot('visible-mode-failure')
    if r.state().get('id')=='contest.running':r.send('C-c',label='stop-failed-work')
    settle(r)
    r.fixture.restart('happy')
    r.send('r',label='retry-mode-with-healthy-provider')
    until=time.monotonic()+10
    while time.monotonic()<until:
        current=r.state()
        if current.get('id') in ('contest.running','decision.admission','cost.confirmation') or 'This request needs attention' in r.tm('capture-pane','-p','-t','review'):break
        time.sleep(.04)
    else:raise AssertionError('Retry neither dispatched nor exposed a repair route: '+mode)
    if 'This request needs attention' in r.tm('capture-pane','-p','-t','review'):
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
    assert 'End of document' in r.tm('capture-pane','-p','-t','review')
    database=next((r.state_dir/'data').glob('sessions/*/squad.db'))
    with sqlite3.connect(database) as db:
        assert db.execute('PRAGMA integrity_check').fetchone()==('ok',)
        assert db.execute('SELECT count(*) FROM contests WHERE kind=?',(mode,)).fetchone()[0]>=1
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


def register(add):
    for action in ('Ask','Forge','Grill'):
        add('result-'+action.lower(),lambda r,a=action:result_followup(r,a))
    add('chain-resumes',chain_resumes)
    add('palette-actions',palette_actions,fast=True)
    add('overlays',overlays,fast=True)
    for mode in BUILD+BREAK:
        add('failure-'+mode,lambda r,m=mode:mode_failure(r,m),scenario='rate-429')
