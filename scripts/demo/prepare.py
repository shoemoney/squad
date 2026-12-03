"""Disposable demo data, using the review kit's actual app/state-channel driver."""
import argparse
import json
import os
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
from harness import Run
from journeys import chaos, setup_ready


def checkpoint(run, name):
    target = run.out / 'checkpoints' / name
    source = run.state_dir / 'data'
    shutil.copytree(source, target, ignore=shutil.ignore_patterns('*.db', '*-wal', '*-shm'))
    for db in source.rglob('*.db'):
        dest = target / db.relative_to(source)
        with sqlite3.connect(f'file:{db}?mode=ro', uri=True) as src, sqlite3.connect(dest) as dst:
            src.backup(dst)
    return target


def launcher(binary, target, env, destination, cwd):
    # Only the kit's clean, synthetic environment enters the offline launcher.
    keep = {k: v for k, v in env.items() if k != 'SQUAD_REVIEW_STATE'}
    command = ['env', '-i', *[f'{k}={v}' for k, v in keep.items()], str(binary),
               '--env-file', '/dev/null', '--data-dir', str(target), '--theme', 'dark',
               '--no-ping', '--no-catalog-update', '-r']
    destination.write_text('#!/usr/bin/env bash\nset -euo pipefail\ncd -- ' + shlex.quote(str(cwd)) + '\nexec ' + shlex.join(command) + '\n')
    destination.chmod(0o700)


def offline(binary, out, size):
    with_run = Run(binary, out, size, 'chaos-chain', extra={'SQUAD_THEME': 'dark'})
    r = with_run
    original_shot = r.shot
    saved = set()
    def shot(label):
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
        chaos(r)
        r.quit()
        target = checkpoint(r, 'finished')
        launcher(r.binary, target, r.env, r.out / 'resume.sh', r.results)
        # Verify actual restart of the finished session, without a provider.
        r.fixture.close()
        r.launch(resume=True)
        r.wait('decision.ready')
        r.shot('resumed-finished')
        r.send('Enter', label='open-saved-prd')
        r.wait('reader.ready')
        r.shot('saved-prd-reader')
        r.send('End', label='saved-prd-end')
        r.send('Enter', label='leave-saved-prd')
        r.send('F8', label='model-details')
        r.shot('model-details-hold')
        r.quit()
        manifest = {'kind': 'offline fixture; synthetic replies and prices',
                    'binary': str(r.binary), 'size': list(size), 'theme': 'dark',
                    'data': str(target), 'resume': str(r.out / 'resume.sh'),
                    'prd': [str(p) for p in r.results.glob('*prd*.md')],
                    'source': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()}
        (r.out / 'demo.json').write_text(json.dumps(manifest, indent=2) + '\n')
    finally:
        r.close()


def live(binary, out):
    # Free-only is a real price ceiling, unlike an estimated paid daily admission cap.
    from preflight import live_catalog, free_model
    models = [os.environ.get('DEMO_FREE_MODEL' + suffix, '') for suffix in ('', '_2', '_3')]
    if len(set(models)) != 3 or not all(free_model(m) for m in models):
        raise ValueError('Set DEMO_FREE_MODEL, DEMO_FREE_MODEL_2 and DEMO_FREE_MODEL_3 to three distinct :free IDs')
    key = os.environ.get('OPENROUTER_API_KEY', '')
    if not key:
        raise ValueError('Export OPENROUTER_API_KEY off camera')
    catalog = live_catalog(key)
    for model in models:
        pricing = catalog[model]['pricing']
        if any(float(value) != 0 for value in pricing.values()):
            raise ValueError('Live preparation requires all catalog price components to be zero')
    out.mkdir(mode=0o700)
    home = out / 'home'
    home.mkdir(mode=0o700)
    env = {'PATH': os.environ['PATH'], 'HOME': str(home), 'XDG_CONFIG_HOME': str(home / 'config'),
           'XDG_DATA_HOME': str(home / 'data'), 'OPENROUTER_API_KEY': key,
           'SQUAD_CATALOG': 'off', 'SQUAD_DAILY_MAX_USD': '0.05', 'SQUAD_THEME': 'dark',
           'SQUAD_JUDGE_MODEL': models[0], 'SQUAD_JUDGE_FALLBACKS': 'member0,member1,member2',
           **{'SQUAD_MODEL_member' + str(i): model for i, model in enumerate(models)}}
    print('LIVE: three free models only; catalog token/request price ceiling $0.00. Timeout 15 minutes.', flush=True)
    result = subprocess.run([str(binary), '--env-file', '/dev/null', '--data-dir', str(out / 'data'),
                             '--no-ping', '--no-catalog-update', 'run', 'plan',
                             'Design a bounded job queue for a model-routing API', '-o', str(out / 'routing-prd.md')],
                            env=env, cwd=out, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=900)
    if result.returncode or not (out / 'routing-prd.md').is_file():
        raise RuntimeError('Live preparation did not finish; retain isolated data for inspection; use offline preparation for recording')
    # Key is inherited only when the owner resumes; never serialize it.
    env.pop('OPENROUTER_API_KEY')
    command = ['env', *[f'{k}={v}' for k, v in env.items()], str(binary), '--env-file', '/dev/null',
               '--data-dir', str(out / 'data'), '--no-ping', '--no-catalog-update', '--theme', 'dark', '-r']
    (out / 'resume.sh').write_text('#!/usr/bin/env bash\nset -euo pipefail\ncd -- ' + shlex.quote(str(out)) + '\nexec ' + shlex.join(command) + '\n')
    (out / 'resume.sh').chmod(0o700)
    (out / 'demo.json').write_text(json.dumps({'kind': 'live free models', 'binary': str(binary),
        'data': str(out / 'data'), 'resume': str(out / 'resume.sh'), 'prd': [str(out / 'routing-prd.md')]}, indent=2))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--binary', default=os.environ.get('SQUAD_BINARY', str(Path.home() / 'squad-targets/demo/debug/squad')))
    p.add_argument('--output', help='New directory only; default is a private temporary directory')
    p.add_argument('--live', action='store_true', help='Real free models only; $0.00 catalog token/request ceiling')
    p.add_argument('--capture', action='store_true', help='Rehearse setup and chain at both 120x36 and 100x30')
    a = p.parse_args()
    binary = Path(a.binary).resolve()
    if not binary.is_file():
        p.error('Build the review-state squad binary and mock_openrouter example first')
    out = Path(a.output).resolve() if a.output else Path(tempfile.mkdtemp(prefix='squad-demo-')) / 'prepared'
    if out.exists():
        p.error('Output must be new; existing data is never overwritten')
    if a.live:
        if a.capture:
            p.error('--capture is offline only')
        live(binary, out)
    elif a.capture:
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
        offline(binary, out, (120, 36))
    print('PASS prepared: ' + str(out))


if __name__ == '__main__':
    try:
        main()
    except Exception as error:
        # Provider exceptions can contain credentials/response bodies; suppress them.
        print('FAIL preparation (' + type(error).__name__ + '): inspect structural captures; use a new output directory', file=sys.stderr)
        sys.exit(1)
