"""Release journeys: candidate executable, real PTY, isolated offline review kit.

No account configuration is loaded. A failed assertion retains the PTY frames,
state journal, fixture request metadata and private database for diagnosis.
"""
import argparse
import contextlib
from concurrent.futures import ThreadPoolExecutor
import threading
import hashlib
import json
import os
import platform
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import time
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/review-kit/v2"))
from modes_a import Journey as KitJourney, MATERIAL as A_MATERIAL
from modes_c import MATERIAL as C_MATERIAL
from harness import Run, cost_key
import journeys
from tui_manifest import suite_manifest, verify_suite, feature_results

BUILD = ['tournament', 'forge', 'debate', 'decide', 'forecast',
         'bass_ackwards_prd', 'negotiate', 'rank', 'survey', 'census']
BREAK = ['blow_it_up', 'negative_nancy', 'grill', 'debug', 'trace', 'probe',
         'crosscheck', 'readback', 'tune']
MODES = BUILD + BREAK
MATERIAL = {**dict.fromkeys(MODES, 'Keep jobs in a bounded queue. Authenticate requests. Retry failures and retain daily backups.'),
            **A_MATERIAL, **C_MATERIAL,
            'rank': 'Impact for effort\n--\nFix data loss\nImprove search\nAdd icons'}

class ModeJourney(KitJourney):
    """Reuse kit PTY, fixture adapter, structural observations and cast recorder."""
    def __init__(self,*args):
        super().__init__(*args)
        self.socket+='-'+str(time.monotonic_ns())
        if self.case=='reader':self.provider.scenario='large-32k'

    def tm(self, *args):
        return super().tm(*('sleep 86400' if arg == 'sleep infinity' else arg for arg in args))

    def help_roundtrip(self):
        before = self.observe().copy()
        self.send('F1', label='help-open')
        self.wait(lambda s,t: bool(s.get('help')), 'help-visible', 5)
        assert self.previous.strip(), 'Help screen is blank'
        self.send('Escape', label='help-close')
        self.wait(lambda s,t: s.get('help') is None, 'help-closed', 5)
        for key in ('id', 'selected', 'input_length', 'cursor', 'reader_scroll'):
            assert self.state.get(key) == before.get(key), f'Help changed {key}'

    def drive_visible_cost(self, state, text):
        if state.get('id')=='cost.confirmation' and not state.get('awaiting_ack'):
            key=cost_key(text)
            if key:self.send(key,label='cost-approval')

    def finish(self):
        deadline = time.monotonic() + 70
        last_continue = 0
        ready_key=None; ready_since=None
        while time.monotonic() < deadline:
            s = self.observe(); text = self.capture('working')
            if s.get('id') in ('decision.ready', 'failure.ready') and not s.get('saving'):
                key=(s.get('id'),s.get('outcome'),s.get('action'))
                if key!=ready_key:ready_key=key;ready_since=time.monotonic()
                elif time.monotonic()-ready_since>=.3:return s
            else:ready_key=None;ready_since=None
            if s.get('id') == 'cost.confirmation':
                self.drive_visible_cost(s,text)
            elif s.get('id') == 'decision.admission' and not s.get('awaiting_ack'):
                if '[Y] Run this step' in text and 'at most $' in text:
                    self.send('Y', label='approve-visible-followup-ceiling')
                elif '[Enter] Run this step' in text:
                    self.send('Enter', label='followup-admit')
            elif self.mode=='debug' and '/answer O1' in text and time.monotonic()-last_continue>1:
                self.command('/answer O1 resolver returned no address');last_continue=time.monotonic()
            elif self.mode in ('readback','census') and '[Enter]' in text and time.monotonic()-last_continue>1:
                self.command('/continue');last_continue=time.monotonic()
            elif time.monotonic() - last_continue > 1 and '[Enter]' in text:
                self.send('Enter', label='human-default'); last_continue = time.monotonic()
            time.sleep(.08)
        raise TimeoutError('Mode did not finish: ' + json.dumps(self.state))

    def run_release(self):
        try:
            self.launch()
            self.wait(lambda s,t:s.get('id') == 'wizard.start', 'start', 15)
            self.help_roundtrip()
            self.send('p' if self.mode in BUILD else 'b', label='door')
            self.wait(lambda s,t:s.get('id') == 'wizard.modes', 'menu', 5)
            modes = BUILD if self.mode in BUILD else BREAK
            for _ in range(modes.index(self.mode)):
                self.send('Down', label='mode-select')
            self.send('Enter', label='mode-open')
            self.wait(lambda s,t:s.get('id') == 'wizard.input' and s.get('mode') == '$'+self.mode, 'input', 5)
            self.help_roundtrip()
            self.tm('set-buffer', MATERIAL[self.mode]); self.tm('paste-buffer', '-p', '-r', '-t', 'review')
            self.send('Enter', label='material-submit')
            self.wait(lambda s,t:s.get('id') == 'wizard.participants', 'participants', 5)
            self.help_roundtrip()
            self.provider.mode={'rate':'429','network':'dropped','cancel':'cancelled'}.get(self.case,'happy')
            self.send('Enter', label='start')
            if self.case=='cancel':
                def streaming(s,t):
                    self.drive_visible_cost(s,t)
                    return s.get('id')=='contest.running' and any(request.get('stream') and request.get('mode')=='cancelled' for request in self.provider.requests)
                self.wait(streaming,'running-before-cancel',15)
                self.send('C-c',label='cancel-work')
                if self.observe().get('surface')=='cancellation':self.send('Enter',label='confirm-cancel')
            if self.case in ('rate','network'):
                def failed(s,t):
                    self.drive_visible_cost(s,t)
                    return bool(s.get('error'))
                self.wait(failed, 'provider-failure-visible', 25)
                statuses={request.get('status') for request in self.provider.requests}
                expected=429 if self.case=='rate' else 'connection-dropped'
                assert expected in statuses, 'Fixture did not inject the requested failure class'
                self.capture('failure-class-proof',True)
            s = self.finish()
            if self.case in ('rate','network','cancel'):
                assert s.get('error') or s.get('outcome','').startswith(('Failed','Stopped')), 'Fault did not produce a recoverable failure'
                self.help_roundtrip()
                self.provider.mode='happy'
                if self.case=='network':
                    before=sum(bool(request.get('stream')) for request in self.provider.requests)
                    assert 'Provider outcome unknown' in self.previous, self.previous
                    self.send('r',label='unavailable-unknown-retry')
                    assert sum(bool(request.get('stream')) for request in self.provider.requests)==before
                    self.send('i',label='edit-fresh-request')
                    self.wait(lambda s,t: s.get('focus_input') and '$tournament' in t, 'fresh-draft', 5)
                    self.send('Enter',label='request-fresh-quote')
                    self.wait(lambda s,t:s.get('id')=='cost.confirmation', 'fresh-cost-review', 10)
                    assert sum(bool(request.get('stream')) for request in self.provider.requests)==before
                else:
                    self.send('r',label='retry-healthy-provider')
                s=self.finish()
            trail=[json.loads(line)['state'] for line in (self.out/'state.jsonl').read_text().splitlines()]
            assert any(state.get('id')=='contest.running' for state in trail), 'No running screen was observed'
            assert s.get('outcome', '').startswith('Complete'), 'Expected completed result: '+json.dumps(s)
            self.help_roundtrip()
            files = [p for p in (self.out/'results').glob('*.md') if p.stat().st_size]
            assert files, 'Completed mode did not save a result file'
            assert all(p.read_text().startswith('# ') for p in files), 'Saved report has no title'
            self.send('v', label='reader')
            self.wait(lambda s,t:s.get('id') == 'reader.ready', 'reader-open', 5)
            self.help_roundtrip()
            # End then PgDn must be stationary; Home must restore the first page.
            self.send('End', label='reader-end')
            end_scroll = self.observe().get('reader_scroll')
            end_text = self.capture('reader-last-page', True)
            assert 'End of document' in end_text, 'Reader did not render its end marker'
            assert any(p.name in end_text for p in files), 'Reader did not identify the saved report'
            self.send('NPage', label='reader-end-clamp')
            assert self.observe().get('reader_scroll') == end_scroll, 'End did not reach final reader page'
            assert self.capture('reader-end-proof') == end_text, 'Reader still moved after End'
            self.send('Home', label='reader-home')
            assert self.observe().get('reader_scroll') == 0, 'Home did not reach first reader page'
            if self.case=='reader':
                assert end_scroll>0, 'Large fixture did not require scrolling'
                self.send('Down',label='reader-down');assert self.observe()['reader_scroll']==1
                self.send('Up',label='reader-up');assert self.observe()['reader_scroll']==0
                self.send('NPage',label='reader-page-down');assert self.observe()['reader_scroll']>0
                self.send('PPage',label='reader-page-up');assert self.observe()['reader_scroll']==0
                self.send('G',label='reader-G');assert self.observe()['reader_scroll']==end_scroll
                self.send('g',label='reader-g');assert self.observe()['reader_scroll']==0
                before=self.capture('reader-before-details',True)
                self.send('d',label='reader-technical-details')
                self.wait(lambda s,t:'Technical details ·' in t,'reader-details-proof',8)
                assert self.capture('reader-details-proof')!=before, 'Technical details did not open'
                self.send('d',label='reader-details-close')
                self.wait(lambda s,t:t==before,'reader-details-restored',8)
                assert self.capture('reader-details-restored')==before, 'Technical details did not restore the document'
            self.send('Escape', label='reader-close')
            self.send('Escape', label='result-close')
            if self.mode=='crosscheck':
                database=next((self.out/'data').glob('sessions/*/squad.db'))
                with sqlite3.connect(database) as db:
                    cell=db.execute("SELECT cell_id FROM crosscheck_cells WHERE status='gap' ORDER BY cell_id LIMIT 1").fetchone()
                assert cell, 'Fixture produced no acceptance candidate'
                self.command('/accept '+cell[0]+' -- Accepted for this synthetic offline test')
                def accepted():
                    with sqlite3.connect(database) as db:
                        return db.execute("SELECT status,acceptance_event_seq FROM crosscheck_cells WHERE cell_id=?",cell).fetchone()
                self.wait(lambda s,t:accepted()[0]=='accepted' and accepted()[1] is not None,'accept-durable',10)
                self.capture('accepted-cell-proof',True)
            self.command('/save ' + str(self.out/'results/explicit-save.md'))
            self.wait(lambda s,t:(self.out/'results/explicit-save.md').exists(), 'explicit-save', 5)
            self.send('Escape', label='save-dismiss')
            self.command('/export '+self.mode)
            self.send('Enter', label='export-path')
            self.wait(lambda s,t:(self.out/'results/squad-export.md').exists(), 'export-file', 5)
            assert (self.out/'results/squad-export.md').stat().st_size > 0, 'Export is empty'
            self.send('Escape', label='export-dismiss')
            self.send('C-c', label='quit')
            self.wait(lambda s,t:s.get('quit') is True, 'quit', 5)
            self.launch(True)
            self.wait(lambda s,t:s.get('id') in ('room.ready','decision.ready','wizard.start') and not s.get('quit'), 'resume', 15)
            databases = list((self.out/'data').glob('sessions/*/squad.db'))
            assert len(databases) == 1, 'Expected one persisted session'
            with sqlite3.connect(databases[0]) as db:
                assert db.execute('PRAGMA integrity_check').fetchone() == ('ok',)
                count = db.execute('SELECT count(*) FROM events').fetchone()[0]
                assert count > 0, 'Session has no durable events'
            proof = dict(mode=self.mode, geometry=[self.cols,self.rows], files=[dict(name=p.name,bytes=p.stat().st_size,sha256=hashlib.sha256(p.read_bytes()).hexdigest()) for p in files], events=count, reader_end=end_scroll)
            (self.out/'proof.json').write_text(json.dumps(proof,indent=2))
            return proof
        finally:
            with contextlib.suppress(subprocess.CalledProcessError):
                self.tm('kill-server')
            self.provider.close(); self.journal.close()
            (self.out/'provider.log').unlink(missing_ok=True)


def help_return(r):
    before=r.state().copy(); r.send('F1',label='help-open')
    r.wait(lambda s:bool(s.get('help')) or s.get('help_open'))
    r.send('Escape',label='help-close')
    r.wait(lambda s:not s.get('help') and not s.get('help_open'))
    for key in ('id','selected','cursor','input_length','theme_selected','palette_selected'):
        assert r.state().get(key)==before.get(key), 'Help did not restore '+key

def navigation(r):
    journeys.ready(r); help_return(r)
    r.send('C-g',label='expert'); r.send('Escape',label='room')
    preferences=list(r.state_dir.rglob('menu-preferences.json'))
    assert len(preferences)==1 and json.loads(preferences[0].read_text())['guided'] is False
    r.send('C-g',label='guided')
    assert json.loads(preferences[0].read_text())['guided'] is True
    r.send('c',label='chat'); r.wait('room.ready')
    r.command('/sessions'); assert 'Sessions' in r.tm('capture-pane','-p','-t','review')
    help_return(r); r.send('Escape',label='sessions-close')
    r.send('C-p',label='palette'); r.wait('palette'); help_return(r)
    r.send(text='Themes',label='palette-filter'); r.send('Enter',label='palette-theme');r.wait('theme.picker')
    help_return(r);r.send('Escape',label='theme-cancel');r.wait('room.ready')
    r.tm('resize-window','-t','review','-x','79','-y','23');r.wait('terminal.small')
    assert '80' in r.tm('capture-pane','-p','-t','review'), 'Size guard did not render minimum width'
    r.tm('resize-window','-t','review','-x',str(r.w),'-y',str(r.h));r.wait('room.ready')
    r.shot('size-recovered')

def themes(r):
    journeys.ready(r);r.send('c',label='chat');r.wait('room.ready')
    import tui_inventory
    names={row['id'][10:] for row in tui_inventory.inventory() if row['id'].startswith('tui-theme-')}
    # Picker groups dark, light, mono and sorts alphabetically within each.
    light={'light','gruvbox-light','solarized-light','github-light','catppuccin-latte'}
    order=sorted(names-light-{'mono'})+sorted(light)+['mono']
    for name in order:
        r.command('/theme');r.wait('theme.picker')
        selected=r.state()['theme_selected']; target=order.index(name)
        attempts=0
        while selected != target:
            attempts+=1
            assert attempts<=len(order), 'Theme selection did not move toward '+name
            r.send('Down' if selected<target else 'Up',label='preview-'+name)
            selected=r.state()['theme_selected']
        help_return(r)
        r.send('Enter',label='apply-'+name);r.wait('room.ready')
        prefs=list(r.home.rglob('theme'))
        assert any(p.is_file() and p.read_text().strip()==name for p in prefs), 'Theme preference not saved: '+name
        text=r.tm('capture-pane','-p','-t','review')
        assert 'SQUAD' in text, 'Theme produced blank screen: '+name
        r.shot('render-'+name)

def judge_command(r):
    journeys.ready(r);r.send('c',label='chat')
    r.command('@member0 @member1 $debate Should a small team use SQLite?')
    result=r.settled()
    assert 'unjudged' in result.get('outcome','').lower(), 'Fixture did not establish an unjudged debate'
    r.send('Escape',label='unjudged-menu-close');r.command('/judge')
    database=next((r.state_dir/'data').glob('sessions/*/squad.db'))
    deadline=time.monotonic()+20
    while time.monotonic()<deadline:
        with sqlite3.connect(database) as db:
            count=db.execute("SELECT count(*) FROM events WHERE kind='verdict'").fetchone()[0]
        if count:break
        if r.state().get('id')=='cost.confirmation':r.send('y',label='approve-judge')
        time.sleep(.04)
    else:raise AssertionError('/judge did not persist a verdict')
    r.settled();r.shot('judged-result')


def commands(r):
    journeys.ready(r);r.send('c',label='chat');r.wait('room.ready')
    r.command('/help');r.wait(lambda s:bool(s.get('help')))
    assert 'What can I do here?' in r.tm('capture-pane','-p','-t','review')
    r.send('Escape',label='command-help-close')
    r.command('/ping');r.wait('details.status',20)
    assert 'Model ping check' in r.tm('capture-pane','-p','-t','review')
    help_return(r);r.send('Escape',label='ping-dismiss')
    r.command('/who')
    end=time.monotonic()+5
    while time.monotonic()<end:
        if 'member0, member1' in ' '.join(r.tm('capture-pane','-p','-t','review').split()):break
        time.sleep(.03)
    else:raise AssertionError('/who did not render the roster response')
    r.send('Escape',label='who-dismiss')
    dbpath=next((r.state_dir/'data').glob('sessions/*/squad.db'))
    def scalar(sql):
        with sqlite3.connect(dbpath) as db:return db.execute(sql).fetchone()[0]
    def stored(sql,expected,exact=False):
        end=time.monotonic()+10
        while time.monotonic()<end:
            value=scalar(sql)
            if value==expected if exact else value>=expected:return
            time.sleep(.03)
        raise AssertionError('Missing durable command effect: '+sql)
    original_rounds=scalar("SELECT value FROM vars WHERE name='ROUNDS'")
    target_rounds=3 if original_rounds==2 else 2
    r.command('/set ROUNDS '+str(target_rounds));stored("SELECT value FROM vars WHERE name='ROUNDS'",target_rounds,True)
    assert 'ROUNDS' in r.tm('capture-pane','-p','-t','review')
    r.send('Escape',label='settings-dismiss')
    r.command('@member0 A synthetic ordinary reply for regeneration')
    stored("SELECT count(*) FROM events WHERE kind='message.final'",1)
    r.command('/regen');stored('SELECT count(*) FROM superseded',1)
    stored("SELECT count(*) FROM events WHERE kind='message.final'",2)
    r.command('/clear');stored("SELECT count(*) FROM events WHERE kind='room.cleared'",1)
    assert scalar("SELECT value FROM vars WHERE name='ROUNDS'")==original_rounds, '/clear did not reset settings'
    r.shot('clear-durable-proof')


def editor(r):
    journeys.ready(r);r.send('c',label='chat');r.wait('room.ready')
    def check(length,cursor):
        r.wait(lambda s:s.get('input_length')==length and s.get('cursor')==cursor,5)
        assert r.tm('capture-pane','-p','-t','review').strip(), 'Editor screen is blank'
    r.send(text='alpha beta',label='editor-text');check(10,10)
    r.send('Home',label='line-home');check(10,0)
    r.send('End',label='return-live-preserves-editor');check(10,0)
    r.send('C-e',label='line-end');check(10,10)
    r.send('Left',label='cursor-left');check(10,9)
    r.send('Right',label='cursor-right');check(10,10)
    r.send('C-w',label='delete-word');check(6,6)
    r.send(text='beta',label='restore-word');check(10,10)
    r.send('Home',label='home-before-kill')
    for _ in range(6):r.send('Right',label='position-before-word')
    check(10,6);r.send('C-k',label='kill-to-end');check(6,6)
    r.send('Home',label='home-before-line-end');r.send('C-e',label='control-line-end');check(6,6)
    r.send('C-u',label='clear-to-start');check(0,0)
    r.send(text='abc',label='delete-fixture');r.send('BSpace',label='backspace');check(2,2)
    r.send('Left',label='before-delete');r.send('DC',label='delete-forward');check(1,1)
    r.send('C-j',label='control-newline');check(2,2)
    r.send('M-Enter',label='alt-newline');check(3,3)
    r.send('C-a',label='select-all');r.send(text='X',label='replace-selection');check(1,1)
    r.send(text='abc',label='selection-fixture');check(4,4)
    r.send('Home',label='before-select-end');r.send('S-End',label='select-to-end')
    r.send(text='Y',label='replace-selected-line');check(1,1)
    r.send('S-Home',label='select-to-home');r.send(text='Z',label='replace-home-selection');check(1,1)
    r.send(text='ab',label='arrow-selection-fixture');r.send('Home',label='arrow-selection-home')
    r.send('S-Right',label='select-right');r.send(text='Q',label='replace-right-selection');check(3,1)
    r.send('C-e',label='arrow-selection-end');r.send('S-Left',label='select-left')
    r.send(text='R',label='replace-left-selection');check(3,3)
    help_return(r);r.send('C-u',label='clear-final-draft');check(0,0)
    r.send('C-z',label='suspend-notice')
    assert 'Suspend is unavailable' in r.tm('capture-pane','-p','-t','review')
    r.send('Escape',label='dismiss-suspend-notice')
    command='@member0 Remember this synthetic editor history'
    r.command(command)
    dbpath=next((r.state_dir/'data').glob('sessions/*/squad.db'))
    end=time.monotonic()+10
    while time.monotonic()<end:
        with sqlite3.connect(dbpath) as db:
            if db.execute("SELECT count(*) FROM events WHERE kind='message.final'").fetchone()[0]:break
        time.sleep(.03)
    else:raise AssertionError('Editor history submission never completed')
    r.send('M-Up',label='history-previous');check(len(command),len(command))
    assert 'synthetic editor history' in r.tm('capture-pane','-p','-t','review')
    r.send('M-Down',label='history-next');check(0,0)
    r.send('Up',label='history-up');check(len(command),len(command))
    r.send('Down',label='history-down');check(0,0)
    r.send('F6',label='focus-transcript');r.send('F1',label='transcript-help')
    r.wait(lambda s:(s.get('help') or {}).get('topic')=='transcript')
    r.send('Escape',label='close-transcript-help');r.send('F6',label='focus-composer')


def no_color(r):
    journeys.ready(r);r.send('c',label='chat');r.wait('room.ready')
    ansi=r.tm('capture-pane','-p','-e','-t','review')
    codes=[int(value) for sgr in re.findall(r'\x1b\[([0-9;]*)m',ansi) for value in sgr.split(';') if value]
    assert not any(code in (38,48) or 30<=code<=37 or 40<=code<=47 or 90<=code<=97 or 100<=code<=107 for code in codes), 'NO_COLOR emitted colour SGR'
    r.shot('monochrome')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path, nargs='?')
    parser.add_argument('--installed', action='store_true', help='Installed artifact: explicitly report journeys requiring unavailable review hooks')
    parser.add_argument('--provider', type=Path, help='Offline fixture executable; also SQUAD_E2E_PROVIDER')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--source-commit', help='Caller-supplied candidate revision; never inferred from the workspace')
    parser.add_argument('--workers', type=int, choices=(1,2,3,4,5,6), default=6, help='Independent owned PTY journeys; builds remain serialized')
    parser.add_argument('--fast', action='store_true', help='Run the smoke journeys at 80x24; omitted rows remain NOT_RUN')
    parser.add_argument('--wide-fast', action='store_true', help='Include 120x36 in the fast subset')
    parser.add_argument('--pty-harness', type=Path, help='Prebuilt squad-cli pty test executable; SQUAD_E2E_BINARY overrides its candidate')
    parser.add_argument('--only', nargs='+', help='Diagnostic journey-name prefixes; unselected features remain NOT_RUN')
    parser.add_argument('--modes', nargs='+', choices=MODES)
    args = parser.parse_args()
    supplied_binary=os.environ.get('SQUAD_BIN')
    args.installed=args.installed or bool(supplied_binary)
    if supplied_binary and not Path(supplied_binary).is_absolute():
        parser.error('SQUAD_BIN must be an absolute path')
    if not supplied_binary and args.binary is None:
        parser.error('Supply BINARY or SQUAD_BIN=/absolute/path/to/squad')
    binary = Path(supplied_binary or args.binary).resolve()
    provider = (args.provider or Path(os.environ.get('SQUAD_E2E_PROVIDER',binary.parent/'examples/mock_openrouter'))).resolve()
    os.environ['SQUAD_E2E_PROVIDER']=str(provider)
    if args.pty_harness is None:
        supplied=os.environ.get('SQUAD_E2E_PTY_HARNESS')
        candidates=[Path(supplied)] if supplied else [binary.parent/'e2e-pty',*binary.parent.glob('build/squad-cli/*/out/pty-*'),*binary.parent.glob('deps/pty-*')]
        candidates=sorted((p for p in candidates if p.is_file() and os.access(p,os.X_OK)),key=lambda p:p.stat().st_mtime,reverse=True)
        args.pty_harness=next((p for p in candidates if b'SQUAD_E2E_BINARY' in p.read_bytes()),None)
    if args.pty_harness is not None:
        if not args.pty_harness.is_file() or not os.access(args.pty_harness,os.X_OK):
            parser.error('The supplied PTY harness is not an executable file')
        if b'SQUAD_E2E_BINARY' not in args.pty_harness.read_bytes():
            parser.error('The PTY harness cannot select the supplied candidate: SQUAD_E2E_BINARY support is required')
    if not binary.is_file():
        parser.error('Candidate binary does not exist')
    review_capable=b'SQUAD_REVIEW_STATE' in binary.read_bytes()
    if not provider.is_file() and (review_capable or not args.installed):
        parser.error('Offline fixture missing; use --provider or SQUAD_E2E_PROVIDER')
    subprocess.run([sys.executable, str(Path(__file__).with_name('tui_inventory.py')), '--check'], check=True)
    out = (args.output or Path('/tmp')/('squad-e2e-tui-'+time.strftime('%Y%m%d-%H%M%S'))).resolve()
    out.mkdir(parents=True, exist_ok=False)
    manifest = dict(pty_harness=str(args.pty_harness) if args.pty_harness else None, pty_harness_sha256=hashlib.sha256(args.pty_harness.read_bytes()).hexdigest() if args.pty_harness else None, binary=str(binary), binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(), provider_sha256=hashlib.sha256(provider.read_bytes()).hexdigest() if provider.is_file() else None, driver_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(), inventory_sha256=hashlib.sha256((ROOT/'docs/e2e/features-tui.md').read_bytes()).hexdigest(), candidate_source=args.source_commit, workspace_revision=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(), fast=args.fast)
    # The hook name is compiled only with review-state. Absence proves these
    # structured-state journeys need a different build; never guess their state.
    if not review_capable and not args.installed:
        parser.error('Candidate has no review-state hook; use SQUAD_BIN or --installed to report required development journeys')
    manifest.update(installed=args.installed,review_state_compiled=review_capable,
        host=dict(system=platform.system(),machine=platform.machine()),
        candidate_path_source='SQUAD_BIN' if supplied_binary else 'argument',
        review_capability_detection='compiled SQUAD_REVIEW_STATE literal',
        candidate_version=subprocess.check_output([str(binary),'--version'],text=True).strip())
    manifest.update(suite_manifest())
    (out/'manifest.json').write_text(json.dumps(manifest,indent=2))
    import tui_inventory
    feature_registry=manifest['feature_registry']
    rows=[]; started=time.monotonic(); result_lock=threading.Lock()
    def execute(name, ids, fn, defect=None, *, tests=()):
        if args.only and not any(name.startswith(prefix) for prefix in args.only):return
        ids=sorted(set(ids)|{f['id'] for f in feature_registry if f['test'] in tests})
        begin=time.monotonic()
        requires_review=(not name.startswith('pty:') or name[4:] in {
            'canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery',
            'help_coverage_live_topics_and_origin_roundtrip',
            'help_coverage_live_setup_topics_and_origin_roundtrip',
            'help_coverage_live_results_and_reader_roundtrip'})
        if args.installed and not review_capable and requires_review:
            with result_lock:
                rows.append(dict(journey=name,feature_ids=ids,status='NEEDS_DEV_BUILD',
                    error='needs dev build: this journey asserts the review-state channel, absent from the installed artifact',
                    defect=None,seconds=0))
                print('NEEDS_DEV_BUILD',name,'needs dev build',flush=True)
                (out/'journeys.json').write_text(json.dumps(rows,indent=2))
            return
        try:
            if begin-started > 24*60: raise TimeoutError('24 minute suite launch budget exhausted')
            fn(); status='XPASS' if defect else 'PASS'; error=None
        except Exception as exc:
            status='XFAIL' if defect and isinstance(exc,AssertionError) else 'FAIL'; error=str(exc)
        with result_lock:
            rows.append(dict(journey=name, feature_ids=ids, status=status,error=error,defect=defect,seconds=round(time.monotonic()-begin,3)))
            print(status, name, error or '', flush=True)
            (out/'journeys.json').write_text(json.dumps(rows,indent=2))
    narrow_fast = args.fast and not args.wide_fast
    modes = args.modes or (['tournament'] if args.fast else MODES)
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        futures=[]
        for mode in modes:
            for size in (['80x24'] if narrow_fast else ['80x24','120x36']):
                kit_args=SimpleNamespace(binary=str(binary),provider=str(provider),output=str(out),wait_enter=False)
                futures.append(pool.submit(execute,mode+'-'+size, ['tui-mode-'+mode+'-'+phase for phase in ('input','running','result','reader','save','resume')]+['tui-help-'+mode.replace('_','-'),'tui-help-guided-start','tui-help-guided-participants','tui-help-result-menu','tui-help-read-result','tui-slash-save','tui-slash-export','tui-overlay-help','tui-overlay-export-path']+(['tui-slash-answer'] if mode=='debug' else [])+(['tui-slash-continue'] if mode in ('census','readback') else []), lambda m=mode,z=size:ModeJourney(kit_args,m,'happy',z).run_release(), tests=('mode:'+mode,)))
        for future in futures:future.result()
    if not args.fast:
        for size in ('80x24','120x36'):
            kit_args=SimpleNamespace(binary=str(binary),provider=str(provider),output=str(out),wait_enter=False)
            execute('reader-controls-'+size,['tui-reader-controls'],lambda z=size:ModeJourney(kit_args,'tournament','reader',z).run_release(), tests=('reader-controls',))
    if not args.fast:
        for case in ('rate','network','cancel'):
            for size in ('80x24','120x36'):
                kit_args=SimpleNamespace(binary=str(binary),provider=str(provider),output=str(out),wait_enter=False)
                execute('failure-'+case+'-'+size,['tui-failure-'+case]+(['tui-recovery-ratelimit'] if case=='rate' else ['tui-recovery-provider'] if case=='network' else []),lambda c=case,z=size:ModeJourney(kit_args,'tournament',c,z).run_release(), tests=('failure:'+case,))
    def kit_case(name,size,scenario,fn,extra=None,setup=False):
        r=None
        try:
            r=Run(binary,out/(name+'-'+str(size[0])+'x'+str(size[1])),size,scenario,setup,extra)
            fn(r)
            r.restore()
        finally:
            if r is not None:r.close()
    sizes=[(80,24)] if narrow_fast else [(80,24),(120,36)]
    import tui_inventory
    for size in sizes:
        execute('navigation-'+str(size),['tui-guided-expert','tui-session-list','tui-size-guard','tui-palette-theme','tui-slash-sessions','tui-overlay-palette','tui-overlay-session-picker'],lambda z=size:kit_case('navigation',z,'happy',navigation), tests=('navigation',))
        execute('themes-'+str(size),['tui-slash-theme'],lambda z=size:kit_case('themes',z,'happy',themes), tests=('themes',))
        execute('judge-'+str(size),['tui-slash-judge'],lambda z=size:kit_case('judge',z,'happy',judge_command), tests=('judge',))
        execute('commands-'+str(size),['tui-command-controls'],lambda z=size:kit_case('commands',z,'happy',commands), tests=('commands',))
        execute('editor-'+str(size),['tui-editor-controls'],lambda z=size:kit_case('editor',z,'happy',editor), tests=('editor',))
        execute('no-color-'+str(size),['tui-no-color'],lambda z=size:kit_case('no-color',z,'happy',no_color,{'NO_COLOR':'1'}), tests=('no-color',))
        if not args.fast:
            for name in ('setup-no-key','setup-bad-key','setup-good-key','setup-all-fail','paid-scan','malformed','save-repair','credential-repair','cost-confirmation','chaos-chain'):
                scenario,fn,extra=journeys.SCENARIOS[name]
                execute(name+'-'+str(size),['tui-journey-'+name]+(['tui-recovery-invalidoutput'] if name=='malformed' else []),lambda n=name,z=size,s=scenario,f=fn,e=extra:kit_case(n,z,s,f,e,n.startswith('setup-') or n=='paid-scan'), tests=('kit:'+name,))
    if not args.fast and any(f['test'].startswith('expected:TUI-00') for f in feature_registry):
        for action,defect in [('rename','TUI-001'),('delete','TUI-002')]:
            def session_action(r,action=action):
                journeys.ready(r);r.send('c',label='chat');r.command('/sessions')
                text=r.tm('capture-pane','-p','-t','review')
                assert action in text.lower(), 'Session picker has no '+action+' action'
            execute('session-'+action,['tui-session-'+action],lambda a=action,f=session_action:kit_case('session-'+a,(80,24),'happy',f))
    if not args.fast:
        contracts={}
        for feature in tui_inventory.inventory():
            if feature['test'].startswith('pty:'):
                contracts.setdefault(feature['test'][4:],[]).append(feature['id'])
        contract_jobs=[]
        for name,ids in contracts.items():
            def run_contract(n=name):
                if args.pty_harness is None:
                    raise RuntimeError('Prebuilt PTY test kit missing: supply --pty-harness or SQUAD_E2E_PTY_HARNESS; no candidate is substituted')
                result=subprocess.run([str(args.pty_harness.resolve()),'--exact',n,'--nocapture'],env={**os.environ,'SQUAD_E2E_BINARY':str(binary),'SQUAD_M3_CAPTURE_DIR':str(out/'pty-frames'),'SQUAD_ONRAMP_EVIDENCE':str(out/'pty-frames')},stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=100)
                (out/('pty-'+n.replace('::','-')+'.log')).write_text(result.stdout)
                assert result.returncode==0, 'Existing PTY contract failed: '+n
                assert '1 passed' in result.stdout, 'PTY harness did not execute the named test: '+n
            contract_jobs.append(('pty:'+name,ids,run_contract))
        if args.installed:
            with ThreadPoolExecutor(max_workers=args.workers) as pool:
                futures=[pool.submit(execute,name,ids,fn) for name,ids,fn in contract_jobs]
                for future in futures:future.result()
        else:
            for name,ids,fn in contract_jobs:execute(name,ids,fn)
    from tui_slices import registrations, legacy_jobs, matches_journey, journey_names, legacy_journey_name
    slice_jobs=registrations(Path(__file__).parent)
    legacy=legacy_jobs(Path(__file__).parent,kit_case,binary,out,sizes)
    available={name for _,name,_,_ in slice_jobs}|{legacy_journey_name(name) for name,_,_,_ in legacy}
    required={name for feature in feature_registry for name in journey_names(feature['test'])}
    missing=required-available
    if missing:
        raise ValueError('Mapped journeys have no registered implementation: '+', '.join(sorted(missing)))
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        futures=[]
        for owner,name,fn,options in slice_jobs:
            if args.fast and not options['fast']:continue
            for size in options['sizes']:
                if narrow_fast and size!=(80,24):continue
                ids=[f['id'] for f in feature_registry if matches_journey(f['test'],name)]
                futures.append(pool.submit(execute,name+'-'+str(size[0])+'x'+str(size[1]),ids,
                    lambda n=name,z=size,f=fn,o=options:kit_case(n.replace(':','-'),z,o['scenario'],f,o['extra'],o['setup']),options['defect']))
        for name,ids,fn,defect in legacy:
            if args.fast:continue
            ids=[*ids, *(f['id'] for f in feature_registry if matches_journey(f['test'],name))]
            futures.append(pool.submit(execute,name,ids,fn,defect))
        for future in futures:future.result()
    # Feature rows report missing executions as well as failures. No omitted row
    # becomes PASS just because its journey was not selected.
    import tui_inventory
    verify_suite(manifest, suite_manifest())
    features=feature_results(feature_registry, rows)
    from collections import Counter
    summary=dict(features=dict(Counter(f['status'] for f in features)),journeys=dict(Counter(r['status'] for r in rows)))
    result=dict(summary=summary,manifest=manifest,seconds=round(time.monotonic()-started,3),features=features,journeys=rows)
    (out/'results.json').write_text(json.dumps(result,indent=2))
    print('FEATURE ID | STATUS')
    for feature in features: print(feature['id']+' | '+feature['status'])
    print('TOTALS: '+json.dumps(summary,sort_keys=True))
    print('JSON: '+str(out/'results.json'))
    return int(any(r['status'] in ('FAIL','XPASS','XFAIL','NEEDS_DEV_BUILD') for r in rows) or (not args.fast and not args.modes and not args.only and any(f['status'] in ('GAP','NOT_RUN') for f in features)))

if __name__ == '__main__':
    sys.exit(main())
