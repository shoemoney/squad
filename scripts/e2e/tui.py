"""Release journeys: candidate executable, real PTY, isolated offline review kit.

No account configuration is loaded. A failed assertion retains the PTY frames,
state journal, fixture request metadata and private database for diagnosis.
"""
import argparse
import hashlib
import json
import os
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
from harness import Run
import journeys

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
    def help_roundtrip(self):
        before = self.observe().copy()
        self.send('F1', label='help-open')
        self.wait(lambda s,t: bool(s.get('help')), 'help-visible', 5)
        assert self.previous.strip(), 'Help screen is blank'
        self.send('Escape', label='help-close')
        self.wait(lambda s,t: s.get('help') is None, 'help-closed', 5)
        for key in ('id', 'selected', 'input_length', 'cursor', 'reader_scroll'):
            assert self.state.get(key) == before.get(key), f'Help changed {key}'

    def finish(self):
        deadline = time.monotonic() + 70
        last_continue = 0
        while time.monotonic() < deadline:
            s = self.observe(); text = self.capture('working')
            if s.get('id') in ('decision.ready', 'failure.ready') and not s.get('saving'):
                return s
            if s.get('id') == 'cost.confirmation':
                self.send('y', label='cost-approval')
            elif s.get('id') == 'decision.admission':
                self.send('Enter', label='followup-admit')
            elif time.monotonic() - last_continue > 1 and '> [Enter]' in text:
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
            self.send('Enter', label='start')
            s = self.finish()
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
            self.send('NPage', label='reader-end-clamp')
            assert self.observe().get('reader_scroll') == end_scroll, 'End did not reach final reader page'
            assert self.capture('reader-end-proof') == end_text, 'Reader still moved after End'
            self.send('Home', label='reader-home')
            assert self.observe().get('reader_scroll') == 0, 'Home did not reach first reader page'
            self.send('Escape', label='reader-close')
            self.send('Escape', label='result-close')
            self.command('/save ' + str(self.out/'results/explicit-save.md'))
            self.wait(lambda s,t:(self.out/'results/explicit-save.md').exists(), 'explicit-save', 5)
            self.send('Escape', label='save-dismiss')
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
            self.tm('kill-server'); self.provider.close(); self.journal.close()
            (self.out/'provider.log').unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('--output', type=Path)
    parser.add_argument('--fast', action='store_true', help='Only tournament at 80x24 and navigation; omitted rows remain NOT_RUN')
    parser.add_argument('--modes', nargs='+', choices=MODES)
    args = parser.parse_args()
    binary = args.binary.resolve()
    provider = binary.parent/'examples/mock_openrouter'
    if not binary.is_file() or not provider.is_file():
        parser.error('Build squad with review-state and example mock_openrouter beside it')
    subprocess.run([sys.executable, str(Path(__file__).with_name('tui_inventory.py')), '--check'], check=True)
    out = (args.output or Path('/tmp')/('squad-e2e-tui-'+time.strftime('%Y%m%d-%H%M%S'))).resolve()
    out.mkdir(parents=True, exist_ok=False)
    manifest = dict(binary=str(binary), binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(), provider_sha256=hashlib.sha256(provider.read_bytes()).hexdigest(), source=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(), fast=args.fast)
    (out/'manifest.json').write_text(json.dumps(manifest,indent=2))
    rows=[]; started=time.monotonic()
    def execute(name, ids, fn):
        begin=time.monotonic()
        try:
            if begin-started > 19*60: raise TimeoutError('19 minute suite launch budget exhausted')
            fn(); status='PASS'; error=None
        except Exception as exc:
            status='FAIL'; error=str(exc)
        rows.append(dict(journey=name, feature_ids=ids, status=status,error=error,seconds=round(time.monotonic()-begin,3)))
        print(status, name, error or '', flush=True)
        (out/'journeys.json').write_text(json.dumps(rows,indent=2))
    modes = args.modes or (['tournament'] if args.fast else MODES)
    for mode in modes:
        for size in (['80x24'] if args.fast else ['80x24','120x36']):
            kit_args=SimpleNamespace(binary=str(binary),provider=str(provider),output=str(out),wait_enter=False)
            execute(mode+'-'+size, ['tui-mode-'+mode+'-'+phase for phase in ('input','result','reader','save','resume')], lambda m=mode,z=size:ModeJourney(kit_args,m,'happy',z).run_release())
    # Feature rows report missing executions as well as failures. No omitted row
    # becomes PASS just because its journey was not selected.
    import tui_inventory
    features=[]
    for feature in tui_inventory.inventory():
        evidence=[r for r in rows if feature['id'] in r['feature_ids']]
        status='GAP' if feature['test']=='GAP' else 'NOT_RUN'
        if evidence: status='PASS' if all(r['status']=='PASS' for r in evidence) else 'FAIL'
        features.append(dict(**feature,status=status,journeys=[r['journey'] for r in evidence]))
    result=dict(manifest=manifest,seconds=round(time.monotonic()-started,3),features=features,journeys=rows)
    (out/'results.json').write_text(json.dumps(result,indent=2))
    print('FEATURE ID | STATUS')
    for feature in features: print(feature['id']+' | '+feature['status'])
    print('JSON: '+str(out/'results.json'))
    return int(any(r['status']=='FAIL' for r in rows) or (not args.fast and not args.modes and any(f['status'] in ('GAP','NOT_RUN') for f in features)))

if __name__ == '__main__':
    sys.exit(main())
