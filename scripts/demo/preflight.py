"""Recording checks. Offline unless --live explicitly authorizes two tiny requests."""
import argparse
from contextlib import closing
from datetime import datetime
import json
import hashlib
import math
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import urllib.request

API = 'https://openrouter.ai/api/v1/'


def file_hash(path):
    digest = hashlib.sha256()
    with path.open('rb') as source:
        for block in iter(lambda: source.read(1024 * 1024), b''):
            digest.update(block)
    return digest.hexdigest()


def request(path, key, payload=None):
    data = None if payload is None else json.dumps(payload).encode()
    req = urllib.request.Request(API + path, data=data, headers={
        'Authorization': 'Bearer ' + key, 'Content-Type': 'application/json'})
    with urllib.request.urlopen(req, timeout=25) as response:
        return json.load(response)


def live_catalog(key):
    return {m['id']: m for m in request('models', key)['data']}


def free_model(model):
    return model.endswith(':free') and '/' in model


def selected_free_roster(environ):
    models = [environ.get('DEMO_FREE_MODEL' + suffix, '') for suffix in ('', '_2', '_3')]
    judge = environ.get('DEMO_FREE_JUDGE', '')
    if len(set([*models, judge])) != 4 or not all(free_model(model) for model in [*models, judge]):
        raise ValueError('Export three distinct :free IDs as DEMO_FREE_MODEL, DEMO_FREE_MODEL_2, DEMO_FREE_MODEL_3 and a fourth as DEMO_FREE_JUDGE')
    return models, judge


def quote(model):
    prices = model['pricing']
    # Bound deliberately far above the tiny ASCII input, including chat overhead.
    # max_tokens bounds completion; refuse additional nonzero pricing components.
    for name, value in prices.items():
        amount = float(value)
        if not math.isfinite(amount) or amount < 0:
            raise ValueError('Invalid price')
        if name not in ('prompt', 'completion', 'request') and amount:
            raise ValueError('Unsupported billable component')
    return 8192 * float(prices['prompt']) + 16 * float(prices['completion']) + float(prices.get('request', 0))


def live_checks(key, free, paid, report):
    if not key or not free_model(free) or not paid or free_model(paid) or paid == 'openrouter/free':
        report(False, 'model probes', 'Export DEMO_FREE_MODEL=:free ID and DEMO_PAID_MODEL=paid ID, plus the key, off camera')
        return
    try:
        catalog = live_catalog(key)
        chosen = [catalog[free], catalog[paid]]
        bounds = [quote(m) for m in chosen]
        if bounds[0] != 0 or bounds[1] <= 0 or sum(bounds) >= .049:
            raise ValueError('Price ceiling refused')
        report(True, 'probe ceiling', 'Two requests, 16 output tokens each; conservative catalog bound under $0.049')
    except Exception:
        report(False, 'probe ceiling', 'Catalog unavailable or pricing unsafe; choose a cheaper paid model; no completion requests sent')
        return
    for label, model in [('free model', free), ('paid model', paid)]:
        try:
            reply = request('chat/completions', key, {'model': model, 'messages': [
                {'role': 'user', 'content': 'Reply only OK.'}], 'max_tokens': 16,
                'reasoning': {'enabled': False}, 'provider': {'require_parameters': True},
                'usage': {'include': True}})
            choice = reply['choices'][0]['message']
            cost = reply.get('usage', {}).get('cost')
            ok = bool(choice.get('content')) and cost is not None and 0 <= float(cost) < .05
            report(ok, label, ('answered; reported cost $' + format(float(cost), '.6f')) if ok else
                   'No text or no trustworthy usage cost; choose another model and rerun off camera')
        except Exception:
            report(False, label, 'Unavailable/timeout; choose another model and rerun off camera; do not retry on camera')


def remaining(data, limit):
    if not math.isfinite(limit) or limit <= 0:
        raise ValueError('Daily limit must be positive')
    path = data / 'squad.db'
    # Select the exact session ledger; never treat a multi-session root as an empty ledger.
    if (data / 'sessions').exists() or not data.is_dir():
        raise ValueError('Pass the selected session directory containing squad.db')
    if not path.is_file():
        raise ValueError('Selected session ledger does not exist')
    with closing(sqlite3.connect(f'file:{path}?mode=ro', uri=True)) as db:
        day = datetime.now().strftime('%Y-%m-%d')
        prefix = 'DAILY_LIMIT_OVERRIDE:' + day + ':'
        override = db.execute("SELECT json_extract(payload,'$.code') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code') LIKE ? ORDER BY seq DESC LIMIT 1", [prefix + '%']).fetchone()
        if override and override[0].startswith(prefix):
            try:
                micros = int(override[0][len(prefix):])
                if micros >= 0:
                    limit = micros / 1e6
            except ValueError:
                pass
        row = db.execute('SELECT spent_micros,reserved_micros,unknown_calls FROM spend_daily WHERE day=?',
                         [day]).fetchone() or (0, 0, 0)
    if any(value < 0 for value in row):
        raise ValueError('Invalid accounting')
    spent, reserved, unknown = row
    return limit - (spent + reserved) / 1e6, spent / 1e6, reserved / 1e6, unknown


def prepared(path):
    manifest = json.loads((path / 'demo.json').read_text())
    binary = Path(manifest['binary'])
    if not binary.is_file():
        return False
    if manifest.get('binary_sha256') and file_hash(binary) != manifest['binary_sha256']:
        return False
    if manifest['kind'].startswith('offline') and not all((Path(__file__).parent / name).is_file() for name in ('provider.py', 'fixtures.json')):
        return False
    data = Path(manifest['data'])
    sessions = list(data.glob('sessions/*/squad.db'))
    if len(sessions) != 1 or not Path(manifest['resume']).is_file() or not manifest['prd']:
        return False
    if not all(Path(p).is_file() and Path(p).stat().st_size > 0 for p in manifest['prd']):
        return False
    with closing(sqlite3.connect(f'file:{sessions[0]}?mode=ro', uri=True)) as db:
        return db.execute('PRAGMA quick_check').fetchone()[0] == 'ok' and bool(db.execute(
            "SELECT 1 FROM contests WHERE kind='bass_ackwards_prd' AND active=0 AND json_extract(state_json,'$.state')='COMPLETE' LIMIT 1").fetchone())


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--prepared', required=True, type=Path, help='Directory containing demo.json')
    p.add_argument('--binary', default=os.environ.get('SQUAD_BINARY'))
    p.add_argument('--data-dir', type=Path, help='Exact session directory containing squad.db for the live opening')
    p.add_argument('--live', action='store_true')
    a = p.parse_args()
    try:
        manifest = json.loads((a.prepared / 'demo.json').read_text())
    except (OSError, ValueError):
        manifest = {}
    offline = manifest.get('kind', '').startswith('offline') and not a.live
    a.binary = a.binary or manifest.get('binary', 'squad')
    if a.data_dir is None and manifest.get('data'):
        leaves = list(Path(manifest['data']).glob('sessions/*/squad.db'))
        if len(leaves) == 1:
            a.data_dir = leaves[0].parent
    failures = []
    def report(ok, label, detail):
        print(('PASS' if ok else 'FAIL') + ' [' + label + '] ' + detail)
        if not ok:
            failures.append(label)
    try:
        size = os.get_terminal_size(sys.stdout.fileno())
    except OSError:
        size = os.terminal_size(manifest.get('size', (0, 0)) if offline else (0, 0))
    report(size.columns >= 100 and size.lines >= 30, 'terminal',
           f'{size.columns}x{size.lines}; prepared geometry used when stdout is not a terminal; prefer 120x36')
    report((offline and manifest.get('theme') == 'dark') or (os.environ.get('SQUAD_THEME') == 'dark' and 'NO_COLOR' not in os.environ and
           os.environ.get('TERM', '') not in ('', 'dumb')), 'theme',
           'Use export SQUAD_THEME=dark; unset NO_COLOR; use a dark xterm-256color/truecolor terminal')
    try:
        version = subprocess.check_output([a.binary, '--version'], text=True, stderr=subprocess.DEVNULL, timeout=5).strip()
        matches = not manifest.get('binary_sha256') or file_hash(Path(a.binary)) == manifest['binary_sha256']
        report(version.startswith('squad ') and matches, 'version', version + '; exact prepared binary checksum checked')
    except Exception:
        report(False, 'version', 'Set --binary to the rehearsed squad executable')
    key = os.environ.get('OPENROUTER_API_KEY', '')
    report(offline or bool(key.strip()), 'key', 'Offline fixture supplies a synthetic credential; no real key needed' if offline else
           ('Present in process environment' if key.strip() else 'Export the key off camera; no .env is read'))
    try:
        report(prepared(a.prepared), 'prepared session', 'Run prepare-session.sh with a new directory if missing or damaged')
    except Exception:
        report(False, 'prepared session', 'Run prepare-session.sh --output NEW_DIRECTORY, then pass it as --prepared')
    try:
        if a.data_dir is None:
            raise ValueError('No ledger selected')
        left, spent, reserved, unknown = remaining(a.data_dir, float(os.environ.get('SQUAD_DAILY_MAX_USD', str(manifest.get('daily_max_usd', 150)))))
        report(left > 0 and unknown == 0, 'daily limit',
               f'remaining ${left:.6f}; actual ${spent:.6f}; reserved ${reserved:.6f}; unknown calls {unknown}. '
               'Use this same --data-dir and environment for the live opening; resolve unknowns or wait for reset if blocked')
    except Exception:
        report(False, 'daily limit', 'Pass --data-dir for the live opening and export its SQUAD_DAILY_MAX_USD; inspect squad doctor off camera')
    if a.live:
        live_checks(key, os.environ.get('DEMO_FREE_MODEL', ''), os.environ.get('DEMO_PAID_MODEL', ''), report)
    else:
        print('SKIP [free/paid model probes] offline; run --live off camera for exactly two tiny completion calls, total bound under $0.05')
    print('FAIL [ready]' if failures else 'PASS [ready]')
    return bool(failures)


if __name__ == '__main__':
    sys.exit(main())
