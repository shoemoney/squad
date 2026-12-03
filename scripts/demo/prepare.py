"""Prepare resumable demo sessions with an installed release and Python/tmux."""
import argparse
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts/review-kit/v2'))
from preflight import file_hash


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
    import provider
    import threading
    config = json.loads(settings.read_text())
    with provider.server() as service:
        worker = threading.Thread(target=service.serve_forever, daemon=True)
        worker.start()
        try:
            env = dict(config['env'])
            env['OPENROUTER_BASE_URL'] = f'http://127.0.0.1:{service.server_port}/api/v1/'
            return subprocess.call([config['binary'], '--env-file', '/dev/null', '--data-dir', config['data'],
                '--no-ping', '--no-catalog-update', '--theme', 'dark', '-r'], env=env, cwd=config['cwd'])
        finally:
            service.shutdown()
            worker.join()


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


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--slate', choices=('catalog', 'mcp', 'install', 'preflight'), help=argparse.SUPPRESS)
    p.add_argument('--resume-live', type=Path, help='Internal live launcher settings; inherits only the key')
    p.add_argument('--resume', type=Path, help='Internal offline launcher settings')
    p.add_argument('--binary', default=os.environ.get('SQUAD_BINARY', 'squad'))
    p.add_argument('--output', help='New directory only; default is a private temporary directory')
    p.add_argument('--live', action='store_true', help='Real free models only; $0.00 catalog token/request ceiling')
    p.add_argument('--capture', action='store_true', help='Rehearse chain at both 120x36 and 100x30; native Terminal captures on macOS')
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
        p.error('Install Squad, or pass --binary /path/to/the/released/squad')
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
    else:
        if not shutil.which('tmux'):
            p.error('Missing tmux. Install tmux (macOS: brew install tmux; Linux: install tmux), then retry; no session was created')
        from release_driver import prepare
        if a.capture:
            for size in ((120, 36), (100, 30)):
                prepare(binary, out / f'chain-{size[0]}x{size[1]}', size, capture=True)
        else:
            prepare(binary, out, (120, 36))
    print('PASS prepared: ' + str(out))


if __name__ == '__main__':
    try:
        main()
    except Exception as error:
        # Provider exceptions can contain credentials/response bodies; suppress them.
        print('FAIL preparation (' + type(error).__name__ + '): inspect structural captures; use a new output directory', file=sys.stderr)
        sys.exit(1)
