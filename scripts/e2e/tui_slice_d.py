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
        if s.get('error') or s.get('outcome','').startswith('Failed'):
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
    result=settle(r)
    assert result.get('outcome','').startswith('Complete'), result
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


def register(add):
    for mode in BUILD+BREAK:
        add('failure-'+mode,lambda r,m=mode:mode_failure(r,m),scenario='rate-429')
