"""Disposable demo data, using the review kit's actual app/state-channel driver."""
import argparse
from contextlib import closing
import json
import os
import re
from pathlib import Path
import shlex
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts/review-kit/v2'))
from preflight import file_hash


def checkpoint(run, name):
    target = run.out / 'checkpoints' / name
    source = run.state_dir / 'data'
    shutil.copytree(source, target, ignore=shutil.ignore_patterns('*.db', '*-wal', '*-shm'))
    for db in source.rglob('*.db'):
        dest = target / db.relative_to(source)
        with closing(sqlite3.connect(f'file:{db}?mode=ro', uri=True)) as src, closing(sqlite3.connect(dest)) as dst:
            src.backup(dst)
    return target


def launcher(binary, target, env, destination, cwd):
    # Fixture exports contain only the kit's synthetic credential and loopback URL.
    settings = destination.with_suffix('.json')
    settings.write_text(json.dumps({'binary': str(binary), 'data': str(target),
        'env': {k: v for k, v in env.items() if k != 'SQUAD_REVIEW_STATE'}, 'cwd': str(cwd), 'scenario': 'chaos-chain-paid'}, indent=2))
    settings.chmod(0o600)
    command = [str(Path(getattr(sys, '_base_executable', sys.executable)).resolve()), str(Path(__file__).resolve()), '--resume', str(settings)]
    destination.write_text('#!/usr/bin/env bash\nset -euo pipefail\nexec ' + shlex.join(command) + '\n')
    destination.chmod(0o700)


def resume(settings):
    # Resume needs only the standard library, not uv's temporary capture venv.
    config = json.loads(settings.read_text())
    binary = Path(config['binary'])
    with tempfile.TemporaryDirectory(prefix='squad-demo-provider-') as temporary:
        with (Path(temporary) / 'fixture.private').open('w+') as log:
            provider = subprocess.Popen([str(binary.parent / 'examples/mock_openrouter'),
                '--scenario', config.get('scenario', 'chaos-chain-paid'), '--members', '4',
                '--delay-ms', '50', '--port', '0'], stdout=log, stderr=subprocess.DEVNULL,
                env={'PATH': os.environ['PATH']})
            try:
                deadline = time.monotonic() + 10
                while time.monotonic() < deadline:
                    log.seek(0)
                    match = re.search(r'http://127\.0\.0\.1:\d+/api/v1/', log.read())
                    if match:
                        break
                    if provider.poll() is not None:
                        raise RuntimeError('Owned fixture exited during startup')
                    time.sleep(.02)
                else:
                    raise TimeoutError('Owned fixture startup')
                env = config['env']
                if channel := os.environ.get('SQUAD_REVIEW_STATE'):
                    env['SQUAD_REVIEW_STATE'] = channel
                env['OPENROUTER_BASE_URL'] = match.group()
                return subprocess.call([str(binary), '--env-file', '/dev/null', '--data-dir', config['data'],
                    '--no-ping', '--no-catalog-update', '--theme', 'dark', '-r'], env=env, cwd=config['cwd'])
            finally:
                if provider.poll() is None:
                    provider.terminate()
                try:
                    provider.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    provider.kill()
                    provider.wait(timeout=5)


def chain(r):
    r.launch()
    r.wait('wizard.start')
    r.shot('root')
    r.send('Enter', label='default-build')
    r.send('Enter', label='default-tournament')
    r.send(text='Design a public status page for a model-routing API', label='brief')
    r.send('Enter', label='default-participants')
    r.send('Enter', label='default-start')
    trail = []
    for step in range(6):
        deadline = time.monotonic() + 100
        recoveries = 0
        failure_since = None
        while time.monotonic() < deadline:
            state = r.state()
            identifier = state.get('id')
            if identifier == 'reader.ready':
                break
            if identifier == 'decision.ready' and state.get('outcome') and not state.get('saving'):
                if state['outcome'] == 'Failed':
                    raise RuntimeError('Fixture result failed')
                break
            if identifier == 'decision.admission' or (identifier == 'decision.ready' and state.get('outcome') is None):
                recoveries += 1
                if recoveries > 8:
                    raise RuntimeError('Admission recovery did not progress')
                r.shot('context-or-cost-summary')
                r.send('Enter', label='continue-admission')
            elif identifier == 'failure.ready':
                text = r.tm('capture-pane', '-p', '-t', 'review')
                if any(cue in text for cue in ('Shorter plans for all', 'Use an extractive summary')):
                    if recoveries >= 8:
                        raise RuntimeError('Context recovery did not progress')
                    recoveries += 1
                    r.shot('computed-context-recovery')
                    r.send('Enter', label='accept-computed-context')
                    failure_since = None
                else:
                    # Ordinary Patch can briefly have no active contest while
                    # its failed member is being replaced. Never send a retry
                    # or treat this intermediate structural state as a result.
                    if failure_since is None:
                        failure_since = time.monotonic()
                        r.shot('automatic-replacement-in-flight')
                    elif time.monotonic() - failure_since > 3:
                        r.shot('unexpected-refusal')
                        raise RuntimeError('Unexpected refusal')
            elif identifier == 'cost.confirmation':
                raise RuntimeError('Unexpected paid confirmation')
            time.sleep(.04)
        else:
            r.shot('deadline-failure')
            raise TimeoutError('Chain deadline')
        trail.append(state)
        r.shot('chain-step-' + str(step))
        if identifier == 'reader.ready':
            break
        r.send('Enter', label='default-next-' + str(step))
    if r.state().get('id') != 'reader.ready':
        raise RuntimeError('Chain did not reach reader')
    (r.out / 'chain-trail.json').write_text(json.dumps(trail, indent=2))
    db_path, = (r.state_dir / 'data').glob('sessions/*/squad.db')
    with closing(sqlite3.connect(db_path)) as db:
        failures = [json.loads(raw) for raw, in db.execute("SELECT payload FROM events WHERE kind='work.state'")
                    if json.loads(raw).get('status') == 'failed']
        notices = [json.loads(raw) for raw, in db.execute("SELECT payload FROM events WHERE kind='system.notice'")]
    dispatch = [json.loads(row) for row in (r.out / 'events.jsonl').read_text().splitlines() if json.loads(row)['kind'] == 'dispatch']
    enter_only = all(row.get('key') in (None, 'Enter') for row in dispatch)
    proof = {'failed_targets': sorted({f['target'] for f in failures}),
             'replacement_notices': [n for n in notices if n.get('code') == 'MODEL_FAILOVER' or 'replac' in str(n).lower() or 'switch' in str(n).lower()],
             'enter_only': enter_only}
    if not enter_only or not any('patching instead' in n.get('text', '') for n in proof['replacement_notices']):
        raise RuntimeError('No automatic replacement evidence')
    (r.out / 'failover-proof.json').write_text(json.dumps(proof, indent=2))
    r.send('Enter', label='default-leave-reader')


def inspect_run_details(run, label):
    run.send('d', label=label + '-open-details')
    run.wait('reader.ready')
    run.send('Home', label=label + '-details-first-page')
    text = run.tm('capture-pane', '-p', '-t', 'review')
    if 'Session:' not in text or 'native session identifier not recorded' in text:
        raise RuntimeError('Saved Run details do not identify the prepared session')
    run.send('End', label=label + '-details-last-page')
    run.send('d', label=label + '-return-to-result')


def offline(binary, out, size, scenario='chaos-chain-paid'):
    from harness import Run
    with_run = Run(binary, out, size, scenario, extra={'SQUAD_THEME': 'dark'})
    r = with_run
    r.env.pop('SQUAD_MODEL_PERPLEXITY', None)
    r.env['SQUAD_DEBATE_CONFIRM_USD'] = '1000'
    original_shot = r.shot
    saved = set()
    def shot(label):
        time.sleep(.2)
        result = original_shot(label)
        if label.startswith('chain-step-') and result.get('id') == 'decision.ready':
            action = result.get('action')
            if action not in saved:
                saved.add(action)
                target = checkpoint(r, str(action))
                launcher(r.binary, target, r.env, r.out / ('resume-' + str(action) + '.sh'), r.results)
        return result
    r.shot = shot
    try:
        chain(r)
        r.quit()
        target = checkpoint(r, 'finished')
        launcher(r.binary, target, r.env, r.out / 'resume.sh', r.results)
        # Startup still requires loopback metadata; never promise disconnected resume.
        r.fixture.close()
        actual_binary = r.binary
        r.binary = r.out / 'resume.sh'
        try:
            r.launch(resume=True)
        finally:
            r.binary = actual_binary
        r.wait(lambda s: s.get('id') in ('decision.ready', 'wizard.expert_offer', 'wizard.start', 'room.ready'))
        if r.state().get('id') == 'wizard.expert_offer':
            r.send('n', label='keep-guidance')
        r.shot('resumed-finished')
        r.send('Enter', label='open-saved-prd')
        r.wait('reader.ready')
        r.shot('saved-prd-reader')
        r.send('End', label='saved-prd-end')
        inspect_run_details(r, 'saved-prd')
        r.send('Enter', label='leave-saved-prd')
        r.send('F8', label='model-details')
        r.shot('model-details-hold')
        r.send('Escape', label='close-model-details')
        r.send('F7', label='open-call-details')
        r.shot('daily-and-run-cost')
        r.send('Escape', label='close-status')
        r.quit()
        for action in sorted(saved):
            r.binary = r.out / ('resume-' + action + '.sh')
            try:
                r.launch(resume=True)
            finally:
                r.binary = actual_binary
            r.wait(lambda s: s.get('id') == 'decision.ready' and not s.get('saving'))
            if r.state().get('action') != action:
                raise RuntimeError('Checkpoint did not restore its expected action')
            r.shot('checkpoint-' + action)
            if action == 'Nancy':
                r.send('F7', label='member-failover-details')
                r.wait('details.status')
                for page in range(8):
                    if 'patching instead' in r.tm('capture-pane', '-p', '-t', 'review'):
                        break
                    r.send('NPage', label='member-failover-page-' + str(page))
                else:
                    raise RuntimeError('Automatic Patch replacement is not readable in details')
                r.shot('member-failover-details-hold')
                r.send('Escape', label='close-failover-details')
            if action == 'BlowUp':
                r.send('v', label='read-tournament')
                r.wait('reader.ready')
                inspect_run_details(r, 'tournament-price')
                r.send('Escape', label='leave-tournament-reader')
            r.quit()
        manifest = {'kind': 'offline fixture; synthetic replies and prices',
                    'binary': str(r.binary), 'binary_sha256': file_hash(r.binary), 'size': list(size), 'theme': 'dark',
                    'data': str(target), 'resume': str(r.out / 'resume.sh'),
                    'prd': [str(p) for p in r.results.glob('*prd*.md')],
                    'source': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()}
        (r.out / 'demo.json').write_text(json.dumps(manifest, indent=2) + '\n')
        for mode in ('catalog', 'mcp', 'install', 'preflight'):
            command = ['env', '-i', *[f'{k}={v}' for k, v in r.env.items()], sys.executable,
                       str(Path(__file__).resolve()), '--binary', str(r.binary), '--slate', mode, '--output', str(r.out)]
            r.tm('respawn-pane', '-k', '-t', 'review', '-c', str(r.results), shlex.join(command))
            expected = {'catalog': 'proven models listed', 'mcp': 'Usage:', 'install': 'install.sh | bash', 'preflight': 'PASS [ready]'}[mode]
            deadline = time.monotonic() + 10
            while expected not in r.tm('capture-pane', '-p', '-t', 'review'):
                if time.monotonic() > deadline:
                    r.shot('shell-' + mode + '-failed')
                    raise RuntimeError('Closing screen did not appear')
                time.sleep(.05)
            r.shot('shell-' + mode)
    finally:
        r.close()


def live(binary, out):
    # Free-only is a real price ceiling, unlike an estimated paid daily admission cap.
    from preflight import live_catalog, selected_free_roster, quote
    models, judge = selected_free_roster(os.environ)
    key = os.environ.get('OPENROUTER_API_KEY', '')
    if not key:
        raise ValueError('Export OPENROUTER_API_KEY off camera')
    catalog = live_catalog(key)
    for model in [*models, judge]:
        if quote(catalog[model]) != 0:
            raise ValueError('Live preparation requires all catalog price components to be zero')
    out.mkdir(mode=0o700, parents=True)
    home = out / 'home'
    home.mkdir(mode=0o700)
    env = {'PATH': os.environ['PATH'], 'HOME': str(home), 'XDG_CONFIG_HOME': str(home / 'config'),
           'XDG_DATA_HOME': str(home / 'data'), 'OPENROUTER_API_KEY': key,
           'SQUAD_CATALOG': 'off', 'SQUAD_DAILY_MAX_USD': '0.05', 'SQUAD_THEME': 'dark',
           'SQUAD_JUDGE_MODEL': judge, 'SQUAD_JUDGE_FALLBACKS': 'member0,member1,member2',
           **{'SQUAD_MODEL_MEMBER' + str(i): model for i, model in enumerate(models)}}
    print('LIVE: three free members and a distinct free judge; catalog token/request price ceiling $0.00. Timeout 15 minutes.', flush=True)
    result = subprocess.run([str(binary), '--env-file', '/dev/null', '--data-dir', str(out / 'data'),
                             '--no-ping', '--no-catalog-update', 'run', 'plan',
                             'Design a bounded job queue for a model-routing API', '-o', str(out / 'routing-prd.md')],
                            env=env, cwd=out, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=900)
    if result.returncode or not (out / 'routing-prd.md').is_file():
        raise RuntimeError('Live preparation did not finish; retain isolated data for inspection; use offline preparation for recording')
    # Key is inherited only when the owner resumes; never serialize it.
    env.pop('OPENROUTER_API_KEY')
    settings = out / 'live-resume.json'
    settings.write_text(json.dumps({'env': env, 'binary': str(binary), 'data': str(out / 'data'), 'cwd': str(out)}, indent=2))
    settings.chmod(0o600)
    command = [str(Path(getattr(sys, '_base_executable', sys.executable)).resolve()), str(Path(__file__).resolve()), '--resume-live', str(settings)]
    (out / 'resume.sh').write_text('#!/usr/bin/env bash\nset -euo pipefail\nexec ' + shlex.join(command) + '\n')
    (out / 'resume.sh').chmod(0o700)
    (out / 'demo.json').write_text(json.dumps({'kind': 'live free models', 'binary': str(binary),
        'data': str(out / 'data'), 'resume': str(out / 'resume.sh'), 'prd': [str(out / 'routing-prd.md')]}, indent=2))


def check_offline_tools(parser):
    if not shutil.which('tmux'):
        parser.error('Missing tmux. Install tmux (macOS: brew install tmux; Linux: install tmux), then retry')
    try:
        import pyte
        from PIL import Image
    except ImportError:
        parser.error('Missing pyte/Pillow. Use uv run --with pyte==0.8.2 --with pillow==12.3.0 scripts/demo/prepare-session.sh, or install them in a Python virtual environment')


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--slate', choices=('catalog', 'mcp', 'install', 'preflight'), help=argparse.SUPPRESS)
    p.add_argument('--resume-live', type=Path, help='Internal live launcher settings; inherits only the key')
    p.add_argument('--resume', type=Path, help='Internal offline launcher settings')
    p.add_argument('--binary', default=os.environ.get('SQUAD_BINARY', str(Path.home() / 'squad-targets/demo/debug/squad')))
    p.add_argument('--output', help='New directory only; default is a private temporary directory')
    p.add_argument('--live', action='store_true', help='Real free models only; $0.00 catalog token/request ceiling')
    p.add_argument('--capture', action='store_true', help='Rehearse setup and chain at both 120x36 and 100x30')
    a = p.parse_args()
    if a.slate:
        if a.slate == 'preflight':
            prepared = Path(a.output)
            manifest = json.loads((prepared / 'demo.json').read_text())
            leaf, = Path(manifest['data']).glob('sessions/*')
            subprocess.run([sys.executable, str(ROOT / 'scripts/demo/preflight.py'), '--binary', a.binary, '--prepared', str(prepared), '--data-dir', str(leaf)], check=True)
        elif a.slate == 'install':
            print('curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash', flush=True)
        else:
            command = [a.binary, '--env-file', '/dev/null', '--no-catalog-update']
            command += ['catalog'] if a.slate == 'catalog' else ['mcp', '--help']
            if a.slate == 'mcp':
                output = subprocess.check_output(command, text=True)
                print('\n'.join(output.splitlines()[:4]), flush=True)
            else:
                subprocess.run(command, check=True)
        input()
        return
    if a.resume_live:
        config = json.loads(a.resume_live.read_text())
        env = config['env']
        env['OPENROUTER_API_KEY'] = os.environ.get('OPENROUTER_API_KEY', '')
        sys.exit(subprocess.call([config['binary'], '--env-file', '/dev/null', '--data-dir', config['data'], '--no-ping', '--no-catalog-update', '--theme', 'dark', '-r'], env=env, cwd=config['cwd']))
    if a.resume:
        sys.exit(resume(a.resume))
    binary = Path(shutil.which(a.binary) or a.binary).resolve()
    if not binary.is_file():
        p.error('Build the review-state squad binary and mock_openrouter example first')
    out = Path(a.output).resolve() if a.output else Path(tempfile.mkdtemp(prefix='squad-demo-')) / 'prepared'
    if out.exists():
        p.error('Output must be new; existing data is never overwritten')
    if a.live:
        from preflight import selected_free_roster
        try:
            selected_free_roster(os.environ)
        except ValueError as error:
            p.error(str(error))
        if not os.environ.get('OPENROUTER_API_KEY', '').strip():
            p.error('Export OPENROUTER_API_KEY off camera; no key file is read')
        if a.capture:
            p.error('--capture is offline only')
        live(binary, out)
    elif a.capture:
        check_offline_tools(p)
        from harness import Run
        from journeys import setup_ready
        out.mkdir(mode=0o700, parents=True)
        for size in ((120, 36), (100, 30)):
            suffix = f'{size[0]}x{size[1]}'
            r = Run(binary, out / ('setup-' + suffix), size, 'wizard-free', setup=True, extra={'SQUAD_THEME': 'dark'})
            try:
                setup_ready(r)
                r.quit()
            finally:
                r.close()
            offline(binary, out / ('chain-' + suffix), size)
    else:
        check_offline_tools(p)
        offline(binary, out, (120, 36))
    print('PASS prepared: ' + str(out))


if __name__ == '__main__':
    try:
        main()
    except Exception as error:
        # Provider exceptions can contain credentials/response bodies; suppress them.
        print('FAIL preparation (' + type(error).__name__ + '): inspect structural captures; use a new output directory', file=sys.stderr)
        sys.exit(1)
