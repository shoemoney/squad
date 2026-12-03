#!/usr/bin/env python3
"""Process tests for an arbitrary Squad executable. Standard library only.

No user's environment or config crosses the subprocess boundary. The provider
is the repository's development-only mock_openrouter executable, bound to
loopback. No cargo invocation, installed package or network setup is required.
"""
import argparse
from contextlib import contextmanager
import json
import os
from pathlib import Path
import selectors
import shlex
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time
import traceback

sys.path.insert(0, str(Path(__file__).resolve().parent))
import inventory

CASES = {}


def case(name):
    def register(fn):
        CASES[name] = fn
        return fn
    return register


class Room:
    def __init__(self, binary, root, env):
        self.binary, self.root = binary, root
        self.data = root / 'data'
        self.home = root / 'home'
        self.home.mkdir()
        self.env = dict(env, HOME=str(self.home), PATH=os.defpath, TERM='xterm-256color',
                        SQUAD_CATALOG='off', SQUAD_PING='off', NO_COLOR='1')
        # Any unexpected external HTTP attempt fails locally, including repo
        # catalog requests that do not use OPENROUTER_BASE_URL.
        self.env.update(HTTP_PROXY='http://127.0.0.1:9', HTTPS_PROXY='http://127.0.0.1:9',
                        ALL_PROXY='http://127.0.0.1:9', NO_PROXY='127.0.0.1,localhost')
        self.commands = []

    def invoke(self, *args, code=0, env=None, stdin=None, json_output=False, timeout=120):
        command = [self.binary, '--env-file', '/dev/null', '--data-dir', str(self.data), *map(str, args)]
        effective = dict(self.env)
        if env:
            for key, value in env.items():
                if value is None:
                    effective.pop(key, None)
                else:
                    effective[key] = value
        result = subprocess.run(command, env=effective, cwd=self.home, input=stdin,
                                text=True, capture_output=True, timeout=timeout)
        self.commands.append(dict(args=list(map(str, args)), exit=result.returncode,
                                  stdout=result.stdout, stderr=result.stderr))
        if code is not None:
            assert result.returncode == code, self.commands[-1]
        assert 'fixture-key' not in result.stdout + result.stderr, 'credential exposed'
        if json_output:
            assert not result.stderr, self.commands[-1]
            records = [json.loads(line) for line in result.stdout.splitlines()]
            assert records, self.commands[-1]
            assert all(r.get('schemaVersion') == 1 for r in records), records
            return records
        return result

    def db(self):
        files = list(self.data.glob('sessions/*/squad.db'))
        assert len(files) == 1, files
        return sqlite3.connect(files[0])


@contextmanager
def fixture(path, scenario):
    process = subprocess.Popen([path, '--scenario', scenario, '--delay-ms', '1'],
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                               env={'PATH': os.defpath}, text=True)
    try:
        env = {}
        # Read bytes through os.read: TextIO buffering could otherwise hide
        # already-buffered lines from select(). No shell evaluation of exports.
        selector = selectors.DefaultSelector()
        selector.register(process.stdout, selectors.EVENT_READ)
        content = b''
        deadline = time.monotonic() + 15
        while b'export SQUAD_DEBATE_CONFIRM_USD=100\n' not in content:
            assert time.monotonic() < deadline, 'fixture startup timed out'
            assert process.poll() is None, 'fixture exited during startup'
            if selector.select(.1):
                chunk = os.read(process.stdout.fileno(), 65536)
                assert chunk, 'fixture stdout closed'
                content += chunk
        selector.close()
        for line in content.decode().splitlines():
            if line.startswith('export '):
                key, value = line[7:].split('=', 1)
                env[key] = shlex.split(value)[0]
        assert env['OPENROUTER_BASE_URL'].startswith('http://127.0.0.1:'), 'non-loopback fixture'
        yield env
    finally:
        if process.poll() is None:
            process.send_signal(signal.SIGINT)
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
        process.stdout.close()
        process.stderr.close()


@case('discovery')
def discovery(room):
    out = room.invoke('--help')
    assert 'Usage:' in out.stdout and 'Exit codes:' in out.stdout and not out.stderr
    out = room.invoke('--version')
    assert out.stdout.startswith('squad ') and not out.stderr
    out = room.invoke('modes')
    assert len(out.stdout.splitlines()) == 19 and not out.stderr
    records = room.invoke('--json', 'modes', json_output=True)
    assert records[0]['command'] == 'modes'
    out = room.invoke('--quiet', 'modes')
    assert not out.stdout and not out.stderr
    out = room.invoke('--plain')
    assert 'squad send' in out.stdout and not out.stderr
    out = room.invoke(env={'SQUAD_PLAIN': '1'})
    assert 'squad send' in out.stdout and not out.stderr
    out = room.invoke(env={'TERM': 'dumb'})
    assert 'squad send' in out.stdout
    assert not room.data.exists(), 'discovery wrote data'
    # Every current nested command's generated help, including aliases.
    surface = json.loads((inventory.HERE / 'cli-surface.json').read_text())
    for row in surface:
        if row['id'].startswith('cli.command.'):
            args = row['feature'].split()[1:]
            out = room.invoke(*args, '--help')
            assert 'Usage:' in out.stdout and not out.stderr, (args, out)


@case('invalid_arguments')
def invalid_arguments(room):
    for args in [('--unknown',), ('send',), ('send', '--quote', '0', '@all hi'),
                 ('send', '--tournament-entry-tokens', '255', '@all hi'),
                 ('send', '--tournament-entry-tokens', '8193', '@all hi'),
                 ('send', '--tournament-entry-tokens', 'nope', '@all hi'),
                 ('--expert', '--guided', 'models'), ('--ping', '--no-ping', 'models'),
                 ('--bus-log-bodies', 'models'), ('--mcp-http', 'invalid'),
                 ('run', 'plan', '--file', 'missing'), ('export', 'not-a-mode'),
                 ('export', 'rank', 'not-a-uuid'), ('--json',),
                 ('catalog', 'prove', '--free', '--cheap'),
                 ('catalog', 'prove', '--max-usd', 'nope')]:
        out = room.invoke(*args, code=2)
        assert out.stdout or out.stderr, args
    out = room.invoke('completions', 'bash', code=2)
    assert 'completions' in out.stderr


@case('doctor')
def doctor(room):
    out = room.invoke('doctor', '--env', '--setup-status')
    assert 'SQUAD_DOCTOR_STATUS=ready' in out.stdout and not out.stderr
    assert 'Credential presence: present' in out.stdout
    assert 'SQUAD_DAILY_MAX_USD' in out.stdout and 'SQUAD_ROUNDS' in out.stdout
    out = room.invoke('doctor', '--online')
    assert 'PASS' in out.stdout and not out.stderr
    records = room.invoke('--json', 'doctor', '--env', json_output=True)
    assert records[0]['command'] == 'doctor'
    out = room.invoke('doctor', '--setup-status', code=1, env={'OPENROUTER_API_KEY': None})
    assert 'SQUAD_DOCTOR_STATUS=missing_api_key' in out.stdout and not out.stderr
    out = room.invoke('doctor', code=1, env={'SQUAD_ROUNDS': 'invalid'})
    assert 'Configuration: FAIL' in out.stdout and 'SQUAD_ROUNDS' in out.stdout
    log = room.data / 'logs/squad.jsonl'
    assert log.is_file() and log.stat().st_size > 0
    assert 'fixture-key' not in log.read_text()


@case('configuration')
def configuration(room):
    config = room.root / 'synthetic-config'
    config.write_text('SQUAD_ROUNDS=2\nSQUAD_DAILY_MAX_USD=0.5\nSQUAD_USER_NAME=FromFile\n')
    # Last explicit flag wins, with environment values overriding file entries.
    out = room.invoke('--env-file', config, 'doctor', '--env', env={'SQUAD_ROUNDS': None})
    assert 'rounds: 2;' in out.stdout and 'daily max USD: 200' in out.stdout
    out = room.invoke('--env-file', config, 'doctor', '--env', env={'SQUAD_ROUNDS': '3'})
    assert 'rounds: 3;' in out.stdout
    alt = room.root / 'flag-data'
    out = room.invoke('--data-dir', alt, 'models', env={'SQUAD_DATA_DIR': str(room.root / 'env-data')})
    assert alt.is_dir() and not (room.root / 'env-data').exists()
    for name, value in [('SQUAD_ROUNDS', '0'), ('SQUAD_DAILY_MAX_USD', '-1'),
                        ('SQUAD_DEBATE_CONFIRM_USD', 'NaN'), ('SQUAD_PLAN_WORDS', 'nope'),
                        ('SQUAD_GRILL_ROUNDS', '0'), ('SQUAD_USER_NAME', ''),
                        ('SQUAD_REASONING_EFFORT_MEMBER0', 'invalid')]:
        out = room.invoke('models', code=3, env={name: value})
        assert name in out.stderr and not out.stdout, (name, out)
    out = room.invoke('models', '--env-file', room.root / 'absent', code=3)
    assert out.stderr and not out.stdout
    out = room.invoke('--json', 'models', code=3, env={'OPENROUTER_API_KEY': None}, json_output=True)
    assert out[-1]['type'] == 'error'


@case('models_catalog')
def models_catalog(room):
    for flags in [(), ('--expert',), ('--guided',), ('--no-ping',), ('--skip-ping',),
                  ('--no-catalog-update',), ('--theme', 'dracula')]:
        out = room.invoke(*flags, 'models')
        assert 'member0' in out.stdout and 'fixture/member0' in out.stdout and not out.stderr
    records = room.invoke('models', '--json', json_output=True)
    assert records[0]['command'] == 'models'
    out = room.invoke('catalog', '--refresh')
    assert out.stdout and not out.stderr
    out = room.invoke('--json', 'catalog', json_output=True)
    assert out[0]['command'] == 'catalog'


@case('themes')
def themes(room):
    out = room.invoke('theme', 'list')
    assert 'dracula' in out.stdout and not out.stderr
    out = room.invoke('theme', 'new', 'e2e-theme', '--from', 'dracula')
    assert out.stdout and not out.stderr
    files = list(room.data.rglob('e2e-theme.toml')) + list(room.home.rglob('e2e-theme.toml'))
    assert len(files) == 1, files
    text = files[0].read_text()
    assert 'dracula' in text
    out = room.invoke('theme', 'new', 'e2e-theme', code=2)
    assert out.stderr
    assert files[0].read_text() == text, 'existing theme overwritten'
    room.invoke('theme', 'new', '../escape', code=2)
    room.invoke('theme', 'new', 'other', '--from', 'absent', code=2)


@case('send_resume_export')
def send_resume_export(room):
    records = room.invoke('send', '@member0 hello', '--json', '--verbose', json_output=True)
    assert any(r['type'] == 'ack' for r in records)
    assert any(r['type'] == 'usage.total' for r in records)
    with room.db() as db:
        rows = db.execute("SELECT seq,payload FROM events WHERE kind='user.message'").fetchall()
        assert json.loads(rows[0][1])['text'] == '@member0 hello'
        seq = rows[0][0]
    out = room.invoke('sessions', '--json', json_output=True)
    # Schema structure is inspected rather than extracting an id from human text.
    session_id = next((room.data / 'sessions').iterdir()).name
    room.invoke('--resume', session_id[:8], 'send', '@member0 again', '--json', json_output=True)
    room.invoke('-r', session_id, 'send', '@member0 quoted', '--quote', str(seq), '--json', json_output=True)
    message_file = room.root / 'message.txt'
    message_file.write_text('@member0 file input')
    room.invoke('send', '--file', message_file, '--json', json_output=True)
    room.invoke('send', '-', stdin='@member0 stdin input', code=0)
    room.invoke('send', '--file', '-', stdin='@member0 file stdin input')
    room.invoke('send', '--file', room.root / 'missing', code=2)
    bus = room.root / 'bus.jsonl'
    room.invoke('--bus-log', bus, '--bus-log-bodies', 'send', '@member0 bus', '--json', json_output=True)
    bus_rows = [json.loads(line) for line in bus.read_text().splitlines()]
    assert bus_rows and 'fixture-key' not in bus.read_text()
    transcript = room.root / 'transcript.md'
    room.invoke('-r', 'export', 'room', '-o', transcript)
    assert '@member0 hello' in transcript.read_text()
    room.invoke('--quiet', 'send', '@member0 quiet')
    room.invoke('-r', 'does-not-exist', 'send', '@member0 hi', code=4)
    records = room.invoke('send', '@member0 deferred', '--no-wait', '--json', json_output=True)
    assert any(r['type'] == 'ack' for r in records)
    # Reopening drains accepted work durably.
    room.invoke('-r', 'send', '@member0 drain', '--json', json_output=True)
    assert len(list(room.data.glob('sessions/*/squad.db'))) == 1


MATERIAL = {
    'debate': '@member0 @member1 $debate Compare designs @judge',
    'tournament': '@all $tournament Propose a service',
    'grill': '@member0 $grill Build a database service',
    'census': '@all $census Build a database service',
    'crosscheck': '@all $crosscheck Maintain service.\n--\nKeep the service available; no extra staff.',
    'survey': '@all $survey Why test software?',
    'probe': '@all $probe Intermittent noise, fan ruled out, inspect indicator only',
    'forge': '@all $forge Write a concise announcement -- Keep it direct',
    'forecast': '@all $forecast Will the project launch by 2027-12-31?',
    'decide': '@all $decide Choose a database',
    'negotiate': '@all $negotiate Reliable delivery -- Supplier needs cash',
    'blow_it_up': '@all $blow_it_up ```All requests are accepted without authentication.``` -- access abuse',
    'negative_nancy': '@all $negative_nancy Deploy without a rollback plan',
    'readback': '@all $readback The service retains records. The operator deletes backups. The client retries requests.',
    'debug': '@all $debug DNS resolution fails',
    'bass_ackwards_prd': '@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts',
    'trace': '@all $trace Retention\n--\nRecords are retained for thirty days.',
    'rank': '@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons',
    'tune': '$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers',
}


def mode_run(room, mode):
    args = ['send', MATERIAL[mode], '--yes', '--json']
    if mode == 'tournament':
        args += ['--tournament-entry-tokens', '256']
    records = room.invoke(*args, code=None, json_output=True)
    assert any(r['type'] == 'ack' for r in records)
    for _ in range(12):
        with room.db() as db:
            contest = db.execute('SELECT id,active,state_json FROM contests ORDER BY rowid DESC LIMIT 1').fetchone()
        assert contest, records
        contest_id, active, raw = contest
        state = json.loads(raw)
        status = state.get('status', state.get('state'))
        if not active:
            assert status in ('COMPLETE', 'COMPLETED'), state
            break
        if mode == 'debug':
            command = '/answer O1 resolver returned no address'
        elif status == 'WAITING_FOR_PLAN' or mode in ('readback', 'bass_ackwards_prd'):
            command = '/continue'
        elif status == 'AWAITING_PICK':
            command = '@member0 @member1' if mode == 'debate' else '@member0'
        else:
            raise AssertionError(f'{mode}: unexpected pause {state}')
        room.invoke('-r', 'send', command, '--yes', '--json', code=None, json_output=True)
    else:
        raise AssertionError(f'{mode}: did not complete after human interventions')
    with room.db() as db:
        failures = db.execute('SELECT kind,error_json FROM work WHERE error_json IS NOT NULL').fetchall()
        assert not failures, failures
    result = room.root / f'{mode}.md'
    room.invoke('export', mode, contest_id, '-o', result)
    assert result.stat().st_size > 50, result.read_text()
    assert result.stat().st_mode & 0o077 == 0, 'export is not private'


for _mode in MATERIAL:
    case('mode_' + _mode)(lambda room, mode=_mode: mode_run(room, mode))


@case('budgets')
def budgets(room):
    records = room.invoke('send', '@all $tournament Propose a service', '--yes', '--json', code=6,
                          env={'SQUAD_DAILY_MAX_USD': '0'}, json_output=True)
    assert any(r['type'] == 'error' for r in records)
    records = room.invoke('send', '@all $tournament Propose a service', '--json', code=2,
                          env={'SQUAD_DEBATE_CONFIRM_USD': '0'}, json_output=True)
    assert any(r['type'] == 'preflight' for r in records)
    records = room.invoke('send', '@all $tournament Propose a service', '--yes', '--json', json_output=True)
    assert any(r['type'] == 'usage.total' for r in records)


@case('provider_failure')
def provider_failure(room):
    records = room.invoke('send', '@member0 hello', '--json', code=5, json_output=True)
    assert any(r['type'] == 'error' for r in records)
    with room.db() as db:
        assert db.execute('SELECT COUNT(*) FROM work WHERE error_json IS NOT NULL').fetchone()[0] > 0
    out = room.invoke('doctor', '--online', code=1)
    assert '401' in out.stdout and not out.stderr


@case('plan')
def plan(room):
    output = room.root / 'service-prd.md'
    records = room.invoke('run', 'plan', 'Build a task service', '-o', output, '--json', json_output=True, timeout=240)
    assert output.stat().st_size > 100
    assert any(r['type'] == 'command.result' for r in records), records[-5:]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('binary', type=lambda p: str(Path(p).resolve()))
    parser.add_argument('--fixture', required=True, type=lambda p: str(Path(p).resolve()))
    parser.add_argument('--output', default='e2e-results.json')
    parser.add_argument('--case', action='append', dest='selected')
    args = parser.parse_args()
    for path in (args.binary, args.fixture):
        assert os.access(path, os.X_OK), f'not executable: {path}'
    selected = args.selected or list(CASES)
    unknown = set(selected) - CASES.keys()
    assert not unknown, unknown
    results = {}
    for name in selected:
        start = time.monotonic()
        commands = []
        with tempfile.TemporaryDirectory(prefix='squad-cli-e2e-') as root:
            scenario = 'auth-401' if name == 'provider_failure' else 'happy'
            try:
                with fixture(args.fixture, scenario) as env:
                    room = Room(args.binary, Path(root), env)
                    commands = room.commands
                    CASES[name](room)
                results[name] = dict(status='PASS')
            except Exception as error:
                results[name] = dict(status='FAIL', error=str(error), traceback=traceback.format_exc())
        results[name].update(seconds=round(time.monotonic() - start, 3), commands=commands)
        print(f'{name:32} {results[name]["status"]}', flush=True)
        if results[name]['status'] == 'FAIL':
            print(results[name]['error'][:3000], file=sys.stderr, flush=True)
    coverage = json.loads((inventory.HERE / 'coverage.json').read_text())
    features = []
    for row in inventory.derive():
        test = coverage.get(row['id'])
        status = 'DELEGATED' if row['area'] != 'cli' else 'GAP'
        if test:
            status = results.get(test, {}).get('status', 'NOT_RUN')
        features.append(dict(row, test=test, status=status))
    print('\nFEATURE ID | OWNER | RESULT')
    for row in features:
        print(f'{row["id"]} | {row["area"]} | {row["status"]}')
    output = Path(args.output).resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(dict(binary=args.binary, tests=results, features=features), indent=2) + '\n')
    print(f'JSON results: {output}')
    failed = any(r['status'] == 'FAIL' for r in results.values())
    gaps = any(r['area'] == 'cli' and r['status'] == 'GAP' for r in features)
    return int(failed or gaps)


if __name__ == '__main__':
    sys.exit(main())
