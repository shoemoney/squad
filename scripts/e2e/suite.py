#!/usr/bin/env python3
"""Process tests for an arbitrary Squad executable. Standard library only.

No user's environment or config crosses the subprocess boundary. The provider
is the repository's development-only mock_openrouter executable, bound to
loopback. No cargo invocation, installed package or network setup is required.
"""
import argparse
from contextlib import contextmanager, nullcontext
import fcntl
import json
import os
import pty
from pathlib import Path
import re
import selectors
import shlex
import signal
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time
import traceback
import urllib.request

sys.path.insert(0, str(Path(__file__).resolve().parent))
# Read local modules from pinned source, never a stale shared bytecode cache.
sys.dont_write_bytecode = True
sys.pycache_prefix = str(Path(tempfile.gettempdir()) / f'squad-e2e-source-{os.getpid()}')
from manifest import capture as capture_manifest, package_files, validate as validate_manifest
IMPORTED_PACKAGE = package_files()
import inventory
from artifact import Artifact, IdentityError, digest, load_identity
from recording_proxy import FixtureEnvironment, RecordingProxy
from observations import bus_log, completed_message, deferred_ack, doctor_check, json_error, quiet_send

# Fixed release contract: docs/cli.md at frozen base 97b1a2184 advertises all five.
# Adding a shell requires an explicit contract and its own inventory value row.
COMPLETION_SHELLS = ('bash', 'zsh', 'fish', 'powershell', 'elvish')
CASES = {}
PROVIDER_FREE_CASES = {'discovery', 'completions', 'manual', 'version_identity', 'invalid_arguments', 'themes', 'doctor_faults'}


def candidate_binary(parser, argument):
    selected = os.environ.get('SQUAD_BIN')
    if selected and not Path(selected).is_absolute():
        parser.error('SQUAD_BIN must be an absolute executable path')
    if selected and argument and Path(selected).resolve() != Path(argument).resolve():
        parser.error('SQUAD_BIN and the positional binary select different executables')
    selected = selected or argument
    if not selected or not Path(selected).is_file() or not os.access(selected, os.X_OK):
        parser.error('Supply an executable BINARY or SQUAD_BIN=/absolute/path/to/squad')
    return str(Path(selected).resolve())


def fixture_binary(binary, argument=None):
    candidates = [argument or os.environ.get('SQUAD_E2E_FIXTURE')]
    if not candidates[0]:
        candidates = [str(Path(binary).parent / 'examples/mock_openrouter')]
        if os.environ.get('CARGO_TARGET_DIR'):
            candidates.append(str(Path(os.environ['CARGO_TARGET_DIR']) / 'debug/examples/mock_openrouter'))
        candidates.append(str(inventory.ROOT / 'target/debug/examples/mock_openrouter'))
    return next((str(Path(p).resolve()) for p in candidates if p and Path(p).is_file() and os.access(p, os.X_OK)), None)


def case(name):
    def register(fn):
        CASES[name] = fn
        return fn
    return register


class Room:
    def __init__(self, binary, root, env, artifact):
        # Product working-directory paths are canonical (notably /var on macOS).
        root = root.resolve()
        self.binary, self.root = binary, root
        self.artifact = artifact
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
        self.observations = {}
        self.recorder = getattr(env, "recorder", None)

    def invoke(self, *args, code=0, env=None, stdin=None, json_output=False, timeout=120, default_data=True, default_env=True):
        self.artifact.verify(full=False)
        defaults = []
        if default_env and '--env-file' not in args:
            defaults += ['--env-file', '/dev/null']
        if default_data and '--data-dir' not in args:
            defaults += ['--data-dir', str(self.data)]
        command = [self.binary, *defaults, *map(str, args)]
        effective = dict(self.env)
        if env:
            for key, value in env.items():
                if value is None:
                    effective.pop(key, None)
                else:
                    effective[key] = value
        try:
            result = subprocess.run(command, env=effective, cwd=self.home, input=stdin,
                                    text=True, capture_output=True, timeout=timeout)
        except subprocess.TimeoutExpired as error:
            def decoded(value):
                return value.decode(errors='replace') if isinstance(value, bytes) else value or ''
            self.commands.append(dict(args=list(map(str, args)), environment=sorted((env or {}).keys()),
                                      exit=None, timedOutSeconds=timeout, binarySha256=self.artifact.identity['binarySha256'],
                                      stdout=decoded(error.stdout), stderr=decoded(error.stderr)))
            raise
        self.commands.append(dict(args=list(map(str, args)), environment=sorted((env or {}).keys()), exit=result.returncode,
                                  binarySha256=self.artifact.identity['binarySha256'], stdout=result.stdout, stderr=result.stderr))
        self.artifact.verify(full=False)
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

    def fork(self, name, env=None):
        root = self.root / name
        root.mkdir()
        child = Room(self.binary, root, self.env, self.artifact)
        child.env.update(env or {})
        child.recorder = self.recorder
        child.commands = self.commands
        child.observations = self.observations
        return child

    def traffic(self, start=0):
        assert self.recorder is not None, 'case requires an owned request recorder'
        return self.recorder.since(start)

    def chat(self, start=0, stream=None):
        return [r for r in self.traffic(start) if r['path'].endswith('/chat/completions')
                and (stream is None or (r.get('body') or {}).get('stream') is stream)]

    def db(self):
        files = list(self.data.glob('sessions/*/squad.db'))
        assert len(files) == 1, files
        return sqlite3.connect(files[0])

    def confirm(self, *args, answer, code=0, expected_prompt=b'Type delete to confirm; Enter keeps it:'):
        """A real terminal on stdin/stderr, with the normal isolated process env."""
        self.artifact.verify()
        master, slave = pty.openpty()
        command = [self.binary, '--env-file', '/dev/null', '--data-dir', str(self.data), *map(str,args)]
        process = subprocess.Popen(command, stdin=slave, stderr=slave, stdout=subprocess.PIPE,
                                   env=self.env, cwd=self.home, start_new_session=True)
        prompt = bytearray()
        deadline = time.monotonic() + 20
        selector = selectors.DefaultSelector();selector.register(master,selectors.EVENT_READ)
        try:
            if answer is not None:
                while expected_prompt not in prompt:
                    assert time.monotonic() < deadline, ('confirmation prompt missing',bytes(prompt))
                    assert process.poll() is None, ('exited before confirmation',bytes(prompt))
                    if selector.select(.1):prompt.extend(os.read(master,65536))
                os.write(master,answer.encode())
            stdout,_ = process.communicate(timeout=20)
            while selector.select(.05):
                try:
                    chunk=os.read(master,65536)
                    if not chunk:break
                    prompt.extend(chunk)
                except OSError:break
            stderr=prompt.decode(errors='replace')
            self.commands.append(dict(args=list(map(str,args)),environment=[],terminalConfirmation=True,
                                      exit=process.returncode,binarySha256=self.artifact.identity['binarySha256'],
                                      stdout=stdout.decode(),stderr=stderr))
            assert process.returncode==code,self.commands[-1]
            self.artifact.verify()
            return self.commands[-1]
        finally:
            selector.close();os.close(master);os.close(slave)
            if process.poll() is None:
                process.kill();process.wait()


@contextmanager
def fixture(path, scenario, record=False):
    process = subprocess.Popen([path, '--scenario', scenario, '--delay-ms', '1'],
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                               env={'PATH': os.defpath, 'TOKIO_WORKER_THREADS': '2'}, text=True)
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
        if record:
            with RecordingProxy(env['OPENROUTER_BASE_URL']) as recorder:
                wrapped = FixtureEnvironment(env)
                wrapped['OPENROUTER_BASE_URL'] = recorder.base
                wrapped.recorder = recorder
                yield wrapped
        else:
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
    for args in ((), ('setup',)):
        out = room.invoke(*args, code=2)
        assert not out.stdout and 'Full-screen UI unavailable' in out.stderr
    out = room.invoke('--help')
    assert 'Usage:' in out.stdout and 'Exit codes:' in out.stdout and not out.stderr
    out = room.invoke('--version')
    assert out.stdout.startswith('squad') and not out.stderr
    out = room.invoke('-h')
    assert 'Usage:' in out.stdout and not out.stderr
    out = room.invoke('-V')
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
            out = room.invoke(*args, *([] if 'help' in args else ['--help']))
            assert 'Usage:' in out.stdout and not out.stderr, (args, out)
            if 'help' not in args:
                out = room.invoke(*args, '--version')
                assert out.stdout.startswith('squad') and not out.stderr


@case('completions')
def completions(room):
    help_text = room.invoke('completions', '--help').stdout
    advertised = re.search(r'possible values: ([^\]]+)', help_text)
    assert advertised, help_text
    advertised_shells = set(re.split(r'[,\s]+', advertised[1].strip()))
    assert advertised_shells == set(COMPLETION_SHELLS), ('promised completion shells changed', COMPLETION_SHELLS, advertised_shells)
    for shell in COMPLETION_SHELLS:
        out = room.invoke('completions', shell, env={'OPENROUTER_API_KEY': None})
        assert 'squad' in out.stdout and len(out.stdout) > 100 and not out.stderr
        assert all(token in out.stdout for token in ('sessions','rename','delete','with-files')),shell
    rows = room.invoke('completions', 'bash', '--json', json_output=True)
    assert rows[0]['command'] == 'completions' and 'squad' in rows[0]['text']
    assert not room.data.exists()


@case('manual')
def manual(room):
    out = room.invoke('man', env={'OPENROUTER_API_KEY': None})
    assert '.TH' in out.stdout and 'squad' in out.stdout and not out.stderr
    assert 'sessions' in out.stdout and 'completions' in out.stdout
    assert all(token in out.stdout.replace(r'\-', '-') for token in ('rename','delete','squad-sessions'))
    records = room.invoke('--json', 'man', json_output=True)
    assert records[0]['command'] == 'man' and '.TH' in records[0]['text']
    out = room.invoke('--quiet', 'man')
    assert not out.stdout and not out.stderr
    room.invoke('man', 'unexpected', code=2)
    assert not room.data.exists(), 'manual generation allocated session data'


@case('version_identity')
def version_identity(room):
    out = room.invoke('--version')
    assert re.fullmatch(r'squad \S+ \(commit (?:[0-9a-f]{40}|unknown); built [^;]+; target [^)]+\)\n', out.stdout), out.stdout
    assert not out.stderr
    embedded = room.invoke('--version', env={
        'SQUAD_BUILD_COMMIT': 'runtime-spoof', 'SQUAD_BUILD_DATE': 'runtime-spoof',
        'SQUAD_BUILD_TARGET': 'runtime-spoof'})
    assert embedded.stdout == out.stdout and not embedded.stderr
    records = room.invoke('--json', '--version', json_output=True)
    assert records[0]['type'] == 'version' and out.stdout.strip() in records[0]['text']
    assert not room.data.exists()


@case('sessions')
def sessions(room):
    out = room.invoke('sessions', env={'OPENROUTER_API_KEY': None})
    assert 'No sessions yet' in out.stdout and not out.stderr
    records = room.invoke('sessions', '--json', json_output=True)
    assert records == [{'schemaVersion': 1, 'type': 'sessions', 'sessions': []}]
    assert room.invoke('sessions','list','--json',json_output=True)==records
    assert not room.data.exists(), 'listing empty sessions allocated data'
    room.invoke('send', '@member0 session inventory proof', '--json', json_output=True)
    records = room.invoke('--json', 'sessions', json_output=True)
    saved = records[0]['sessions']
    assert len(saved) == 1 and saved[0]['messages'] >= 2 and not saved[0]['damaged'], saved
    entry = saved[0]
    assert room.invoke('sessions','list','--json',json_output=True)[0]['sessions'][0]['id']==entry['id']
    assert entry['id'].startswith(entry['shortId']) and len(entry['shortId']) >= 8
    assert entry['firstPrompt'] == '@member0 session inventory proof'
    assert Path(entry['storePath']).is_file() and entry['lastOpened']
    out = room.invoke('sessions')
    assert 'session inventory proof' in out.stdout and '2 messages' in out.stdout and not out.stderr
    assert 'squad sessions --json for selection identifiers' in out.stdout
    room.invoke('-r', entry['shortId'], 'send', '@member0 resumed listed session', '--json', json_output=True)
    updated = room.invoke('sessions', '--json', json_output=True)[0]['sessions']
    assert len(updated) == 1 and updated[0]['id'] == entry['id'] and updated[0]['messages'] > entry['messages']
    room.invoke('sessions', 'unexpected', code=2)
    out = room.invoke('--quiet', 'sessions')
    assert not out.stdout and not out.stderr
    Path(entry['storePath']).unlink()
    damaged = room.invoke('sessions', '--json', json_output=True)[0]['sessions']
    assert len(damaged) == 1 and damaged[0]['id'] == entry['id'] and damaged[0]['damaged'] is True
    diagnostic = damaged[0]['diagnostic']
    assert entry['id'] in diagnostic
    assert entry['storePath'] not in diagnostic, 'derived paths are private diagnostics; storePath remains a separate owned record'
    assert 'Restore (recommended):' in diagnostic and 'Start fresh:' in diagnostic
    out = room.invoke('sessions')
    assert entry['id'] in out.stderr and 'Fix: restore' in out.stderr
    out = room.invoke('--quiet', 'sessions')
    assert not out.stdout and not out.stderr


def clone_session(room, source_id):
    """Fixture preparation: copy a binary-created room with a forced prefix collision."""
    target_id=next(source_id[:-1]+format(n,'x') for n in range(16)
                   if not (room.data/'sessions'/(source_id[:-1]+format(n,'x'))).exists())
    target=room.data/'sessions'/target_id
    shutil.copytree(room.data/'sessions'/source_id,target)
    db=sqlite3.connect(target/'squad.db')
    try:
        db.execute('UPDATE session_meta SET id=?',(target_id,));db.commit()
    finally:db.close()
    return target_id


@case('session_recovery')
def session_recovery(room):
    room.invoke('send', '@member0 keep this recovery fixture', '--json', json_output=True)
    entry = room.invoke('sessions', '--json', json_output=True)[0]['sessions'][0]
    session = entry['id']
    store = Path(entry['storePath'])
    receipt = store.parent / '.deleted'
    saved = store.parent / 'keep.md'
    saved.write_text('saved recovery fixture')
    pending = f'squad-delete-pending-v1:{session}\n'
    receipt.write_text(pending)

    for args in (('sessions', 'recover', '--help'), ('sessions', 'help', 'recover'),
                 ('help', 'sessions', 'recover')):
        assert '--action' in room.invoke(*args).stdout
    assert 'squad' in room.invoke('sessions', 'recover', '--version').stdout

    room.invoke('sessions', 'recover', entry['shortId'], '--action', 'later')
    assert receipt.read_text() == pending and store.is_file() and saved.is_file()
    room.invoke('sessions', 'recover', session, '--action', 'restore')
    assert not receipt.exists() and store.is_file()
    with sqlite3.connect(store) as db:
        assert db.execute("SELECT count(*) FROM events WHERE payload LIKE '%keep this recovery fixture%'").fetchone()[0] > 0

    receipt.write_text(pending)
    room.invoke('sessions', 'recover', session, '--action', 'finish', '--with-files')
    assert not store.exists() and not saved.exists()
    assert (room.data / 'deleted-sessions' / session / 'ledger.db').is_file()


@case('session_rename')
def session_rename(room):
    room.invoke('send','@member0 immutable rename history','--json',json_output=True)
    first=room.invoke('sessions','list','--json',json_output=True)[0]['sessions'][0]
    session_id=first['id'];path=Path(first['storePath'])
    db=sqlite3.connect(path)
    before=db.execute('SELECT id,payload FROM events ORDER BY seq').fetchall()
    attempts=db.execute('SELECT COUNT(*) FROM attempts').fetchone()[0]
    before_spend=db.execute('SELECT * FROM spend_daily ORDER BY day').fetchall();db.close()
    room.env.pop('OPENROUTER_API_KEY',None)
    room.env['OPENROUTER_BASE_URL']='http://127.0.0.1:9'
    prefix=room.invoke('sessions','rename',first['shortId'],'Prefix selector','--json',json_output=True)
    assert prefix[0]['message']==f"Renamed session {first['shortId']} to Prefix selector."
    other=clone_session(room,session_id)
    # A real saved conversation from the previous schema must migrate on rename.
    db=sqlite3.connect(path)
    assert db.execute('PRAGMA user_version').fetchone()[0] == 28
    # Reverse every schema-28 addition, not just its first column. The published
    # v26 rename control proves migration independently of this populated fixture.
    assert db.execute(
        "SELECT COUNT(*) FROM admission_starts WHERE state NOT IN ('settled','abandoned')"
    ).fetchone()[0] == 0
    for table in ('admission_starts', 'admission_approvals', 'admission_jobs',
                  'admission_runs', 'retired_billing_evidence', 'upgrade_notice_pending'):
        db.execute('DROP TABLE '+table)
    db.executescript("""ALTER TABLE attempts DROP COLUMN settled_cost_micros;
        DROP INDEX tournament_work_slot;
        CREATE UNIQUE INDEX tournament_work_slot ON work(contest_id,round,replay,target)
            WHERE kind='reply' AND round IS NOT NULL AND debate_id IS NULL;
        DROP TABLE session_lifecycle; PRAGMA user_version=26;""")
    assert 'settled_cost_micros' not in {row[1] for row in db.execute('PRAGMA table_info(attempts)')}
    db.close()
    rows=room.invoke('sessions','rename',session_id.upper(),'  Project notes λ  ','--json',json_output=True)
    assert rows==[dict(schemaVersion=1,type='session.updated',message=f'Renamed session {session_id.upper()} to Project notes λ.')],rows
    for command in [('sessions',),('sessions','list')]:
        listed=room.invoke(*command,'--json',json_output=True)[0]['sessions']
        assert len(listed)==2 and next(s for s in listed if s['id']==session_id)['name']=='Project notes λ'
    out=room.invoke('sessions','rename',session_id,'Quiet title','--quiet')
    assert not out.stdout and not out.stderr
    maximum='界'*256
    room.invoke('sessions','rename',session_id,maximum,'--json',json_output=True)
    for invalid in ('','   ','line\nbreak','界'*257):
        error=room.invoke('sessions','rename',session_id,invalid,'--json',code=2,json_output=True)
        assert '1 to 256' in json_error(error,'INVALID_COMMAND')['error']['message']
    for selector,reason in [('', 'No session id supplied'),('does-not-exist','No such session'),
                            (session_id[:3],'at least 8'),(session_id[:8],'Ambiguous')]:
        error=room.invoke('sessions','rename',selector,'Refused','--json',code=4,json_output=True)
        assert reason in json_error(error,'SESSION_NOT_FOUND')['error']['message']
    room.invoke('sessions','rename',session_id,code=2)
    db=sqlite3.connect(path)
    assert db.execute('SELECT id,payload FROM events ORDER BY seq').fetchall()==before
    assert db.execute('SELECT COUNT(*) FROM attempts').fetchone()[0]==attempts
    assert db.execute('SELECT * FROM spend_daily ORDER BY day').fetchall()==before_spend
    assert db.execute('SELECT name FROM session_lifecycle').fetchone()[0]==maximum
    assert db.execute('PRAGMA user_version').fetchone()[0]==28
    assert 'settled_cost_micros' in {row[1] for row in db.execute('PRAGMA table_info(attempts)')}
    db.close()
    other_db=sqlite3.connect(room.data/'sessions'/other/'squad.db')
    assert other_db.execute('SELECT name FROM session_lifecycle').fetchone()[0]=='Prefix selector'
    other_db.close()


@case('session_delete')
def session_delete(room):
    room.invoke('send','@member0 conversation to retire','--json',json_output=True)
    first=room.invoke('sessions','list','--json',json_output=True)[0]['sessions'][0]
    session_id=first['id'];directory=Path(first['storePath']).parent
    db=sqlite3.connect(directory/'squad.db')
    db.execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES(date('now'),12345,0,0) ON CONFLICT(day) DO UPDATE SET spent_micros=12345")
    db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.privateInput','PRIVATE-CONVERSATION-MUST-BE-SCRUBBED')")
    db.commit();spend=db.execute('SELECT * FROM spend_daily ORDER BY day').fetchall()
    attempts=db.execute('SELECT * FROM attempts ORDER BY work_id,attempt').fetchall()
    reservations=db.execute('SELECT * FROM reservations ORDER BY reservation_id').fetchall()
    evidence=db.execute("SELECT a.work_id,a.attempt,json_extract(w.scheduling_meta,'$.selectedPriceClass'),json_extract(w.scheduling_meta,'$.selectedPriceModel') FROM attempts a JOIN work w ON a.work_id=w.work_id WHERE json_extract(w.scheduling_meta,'$.selectedPriceClass') IN ('free','paid','unknown') OR json_type(w.scheduling_meta,'$.selectedPriceModel')='text' ORDER BY a.work_id,a.attempt").fetchall()
    admission_tables = (
        'admission_runs', 'admission_jobs', 'admission_approvals', 'admission_starts',
        'billing_receipt_evidence', 'billing_receipt_conflicts',
    )
    existing_tables = {row[0] for row in db.execute("SELECT name FROM sqlite_schema WHERE type='table'")}
    admission_before = {
        table: sorted(map(json.dumps, db.execute(f'SELECT * FROM "{table}"')))
        for table in admission_tables if table in existing_tables
    }
    db.close()
    assert attempts and spend and sum(row[1] for row in spend)>0
    second=clone_session(room,session_id);third=clone_session(room,session_id)
    saved={value:room.data/'sessions'/value/'keep.md' for value in (session_id,second,third)}
    for value,path in saved.items():path.write_text('owned saved file '+value)
    external=room.root/'external-export.md'
    room.invoke('-r',session_id,'export','room','-o',external)
    external_bytes=external.read_bytes();assert b'conversation to retire' in external_bytes
    room.env.pop('OPENROUTER_API_KEY',None);room.env['OPENROUTER_BASE_URL']='http://127.0.0.1:9'
    for selector,reason in [('', 'No session id supplied'),('does-not-exist','No such session'),
                            (session_id[:3],'at least 8'),(session_id[:8],'Ambiguous')]:
        error=room.invoke('sessions','delete',selector,'--yes','--json',code=4,json_output=True)
        assert reason in json_error(error,'SESSION_NOT_FOUND')['error']['message']
    for flag in ('--yes','--with-files'):
        out=room.invoke('sessions','delete',session_id,flag+'=invalid',code=2)
        assert flag in out.stderr and 'value' in out.stderr,out.stderr
    out=room.invoke('sessions','delete',session_id,code=2)
    assert 'confirmation' in out.stderr and '--yes' in out.stderr
    error=room.invoke('sessions','delete',session_id,'--json',code=2,json_output=True)
    assert '--yes' in json_error(error,'INVALID_COMMAND')['error']['message']
    denied=room.confirm('sessions','delete',session_id,'--json',answer=None,code=2)
    assert not denied['stderr'] and (directory/'squad.db').is_file()
    assert '--yes' in json_error([json.loads(line) for line in denied['stdout'].splitlines()], 'INVALID_COMMAND')['error']['message']
    with (directory/'main.lock').open('r+') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        error=room.invoke('sessions','delete',session_id,'--yes','--json',code=5,json_output=True)
        assert 'Close it before deleting' in json_error(error,'UNAVAILABLE')['error']['message']
        assert (directory/'squad.db').is_file() and not (room.data/'deleted-sessions'/session_id/'ledger.db').exists()
        fcntl.flock(lock,fcntl.LOCK_UN)
    for answer in ('\n','no\n'):
        cancelled=room.confirm('sessions','delete',third,answer=answer)
        assert not cancelled['stdout'] and third in cancelled['stderr']
        assert saved[third].is_file() and (saved[third].parent/'squad.db').is_file()
    updated=room.invoke('sessions','delete',session_id,'--yes','--json',json_output=True)
    assert updated[0]['type']=='session.updated' and 'Deleted session '+session_id in updated[0]['message']
    assert saved[session_id].read_text()=='owned saved file '+session_id
    assert not (directory/'squad.db').exists() and (directory/'.deleted').is_file()
    room.invoke('sessions','delete',second,'--yes','--with-files')
    assert not saved[second].parent.exists()
    confirmed=room.confirm('sessions','delete',third[:8],answer='delete\n')
    assert confirmed['stdout'].startswith('Deleted session reference 1.')
    assert str(room.data/'deleted-sessions'/third/'ledger.db') in confirmed['stdout']
    assert saved[third].is_file()
    for value in (session_id,second,third):
        ledger=room.data/'deleted-sessions'/value/'ledger.db'
        assert ledger.is_file() and ledger.stat().st_mode & 0o077==0
        db=sqlite3.connect(ledger)
        assert db.execute('SELECT * FROM spend_daily ORDER BY day').fetchall()==spend
        assert db.execute('SELECT deleted,name FROM session_lifecycle').fetchone()==(1,None)
        assert db.execute('SELECT * FROM attempts ORDER BY work_id,attempt').fetchall()==attempts
        assert db.execute('SELECT * FROM reservations ORDER BY reservation_id').fetchall()==reservations
        assert db.execute('SELECT work_id,attempt,selected_price_class,selected_price_model FROM retired_billing_evidence ORDER BY work_id,attempt').fetchall()==evidence
        for table, expected in admission_before.items():
            kept = sorted(map(json.dumps, db.execute(f'SELECT * FROM "{table}"')))
            assert kept == expected, table
        retained = {'session_lifecycle', 'spend_daily', 'attempts', 'reservations',
                    'retired_billing_evidence', *admission_before}
        for (table,) in db.execute("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%'").fetchall():
            rows=db.execute('SELECT * FROM "'+table.replace('\"','\"\"')+'"').fetchall()
            if table not in retained:assert not rows, (table,rows)
            assert all(marker not in json.dumps(rows) for marker in ('PRIVATE-CONVERSATION-MUST-BE-SCRUBBED','conversation to retire')),table
        db.close()
        error=room.invoke('sessions','rename',value,'Cannot resurrect','--json',code=4,json_output=True)
        json_error(error,'SESSION_NOT_FOUND')
        error=room.invoke('sessions','delete',value,'--yes','--json',code=4,json_output=True)
        json_error(error,'SESSION_NOT_FOUND')
    assert room.invoke('sessions','list','--json',json_output=True)[0]['sessions']==[]
    quiet=room.invoke('--quiet','sessions')
    assert not quiet.stdout and not quiet.stderr
    assert external.read_bytes()==external_bytes


@case('session_recover')
def session_recover(room):
    room.invoke('send', '@member0 Save an interrupted retirement fixture', '--json', json_output=True)
    session = room.invoke('sessions', '--json', json_output=True)[0]['sessions'][0]
    identifier = session['id']
    prefix = identifier[:8]
    directory = Path(session['storePath']).parent
    receipt = directory / '.deleted'
    pending = f'squad-delete-pending-v1:{identifier}\n'
    room.env.pop('OPENROUTER_API_KEY', None)
    room.env['OPENROUTER_BASE_URL'] = 'http://127.0.0.1:9'

    def mark_pending():
        fd = os.open(receipt, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        with os.fdopen(fd, 'w') as file:
            file.write(pending)

    mark_pending()
    later = room.invoke('sessions', 'recover', prefix, '--action', 'later', '--json', json_output=True)
    assert 'Left unchanged' in later[0]['message'] and receipt.read_text() == pending
    restored = room.invoke('sessions', 'recover', prefix, '--action', 'restore', '--json', json_output=True)
    assert 'Restored session' in restored[0]['message'] and not receipt.exists()
    assert (directory / 'squad.db').is_file()
    (directory / 'keep.md').write_text('session-owned file')
    mark_pending()
    finished = room.invoke('sessions', 'recover', prefix, '--action', 'finish', '--with-files',
                           '--json', json_output=True)
    assert 'Billing evidence retained' in finished[0]['message'] and not directory.exists()
    ledger = room.data / 'deleted-sessions' / identifier / 'ledger.db'
    with sqlite3.connect(ledger) as db:
        assert db.execute('SELECT deleted FROM session_lifecycle').fetchone() == (1,)
        assert db.execute('SELECT COUNT(*) FROM events').fetchone() == (0,)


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
    # Reject values on every boolean CLI flag, before configuration/provider IO.
    boolean_flags = {
        (): ('json', 'plain', 'quiet', 'expert', 'guided', 'no-ping', 'ping',
             'bus-log-bodies', 'no-catalog-update'),
        ('send',): ('yes', 'verbose', 'no-wait'),
        ('doctor',): ('env', 'online', 'setup-status'),
        ('catalog',): ('refresh',),
        ('catalog', 'prove'): ('free', 'cheap'),
    }
    for command, flags in boolean_flags.items():
        for flag in flags:
            out = room.invoke(*command, '--' + flag + '=invalid', code=2)
            assert out.stdout or out.stderr, (command, flag)
    for flag in ('--theme', '--env-file', '--data-dir', '--bus-log'):
        room.invoke(flag, code=2)
    binary_file = room.root / 'not-utf8'
    binary_file.write_bytes(bytes([255, 254]))
    room.invoke('send', '--file', binary_file, code=2)
    room.invoke('send', '--quote', 'not-a-sequence', '@all hi', code=2)
    room.invoke('send', '@all hi', '--file', binary_file, code=2)
    out = room.invoke('completions', 'unknown-shell', code=2)
    assert 'unknown-shell' not in out.stderr
    assert 'value is not accepted' in out.stderr and 'squad completions --help' in out.stderr


@case('doctor')
def doctor(room):
    out = room.invoke('doctor', '--env', '--setup-status')
    assert 'SQUAD_DOCTOR_STATUS=ready' in out.stdout and not out.stderr
    assert 'Credential presence: PASS - present' in out.stdout
    assert 'Prompt pack: PASS' in out.stdout
    if os.name == 'posix':
        assert 'Data directory mode: 0700' in out.stdout
        assert room.data.stat().st_mode & 0o777 == 0o700
    assert 'SQUAD_DAILY_MAX_USD' in out.stdout and 'SQUAD_ROUNDS' in out.stdout
    out = room.invoke('doctor', '--online', env={'SQUAD_CATALOG': 'on'})
    doctor_check(out.stdout, 'OpenRouter reachability', 'PASS')
    doctor_check(out.stdout, 'OpenRouter key validity', 'PASS')
    doctor_check(out.stdout, 'Overall', 'PASS')
    assert not out.stderr
    records = room.invoke('--json', 'doctor', '--env', json_output=True)
    assert records[0]['command'] == 'doctor'
    out = room.invoke('doctor', '--setup-status', code=1, env={'OPENROUTER_API_KEY': None})
    assert 'SQUAD_DOCTOR_STATUS=missing_api_key' in out.stdout and not out.stderr
    assert 'Credential presence: FAIL - missing' in out.stdout
    out = room.invoke('doctor', code=1, env={'SQUAD_ROUNDS': 'invalid'})
    assert 'Configuration: FAIL' in out.stdout and 'SQUAD_ROUNDS' in out.stdout
    bad_data = room.root / 'data-is-file'
    bad_data.write_text('owned fixture')
    out = room.invoke('--data-dir', bad_data, 'doctor', code=1)
    assert 'Data directory: FAIL' in out.stdout
    room.invoke('send', '@member0 seed doctor state', '--json', json_output=True)
    room.invoke('send', '/set CENSUS_PASSES 3', '--json', json_output=True)
    out = room.invoke('-r', 'doctor', '--env')
    doctor_check(out.stdout, 'Store integrity', 'ok.')
    doctor_check(out.stdout, 'Model identity', 'no recorded response-model mismatches.')
    doctor_check(out.stdout, 'Daily accounting', 'reserved $0.00; effective max $200.00; unknown-cost calls: 0')
    doctor_check(out.stdout, 'Storage', 'MiB used of 1024.0 MiB')
    doctor_check(out.stdout, 'Overall', 'PASS')
    with room.db() as db:
        version = db.execute('PRAGMA user_version').fetchone()[0]
        assert db.execute('SELECT COUNT(*) FROM attempts').fetchone()[0] > 0
    doctor_check(out.stdout, 'Database version', f'PASS - schema {version}; SQLite ')
    assert 'Cached model resolution:' in out.stdout and 'member0 (member): fixture/member0 -> fixture/member0' in out.stdout
    assert 'CENSUS_PASSES: effective 3; source persisted room value' in out.stdout
    log = room.data / 'logs/squad.jsonl'
    assert log.is_file() and log.stat().st_size > 0
    assert 'fixture-key' not in log.read_text()


@case('doctor_faults')
def doctor_faults(room):
    broken = room.root / 'broken-diagnostics'; broken.mkdir()
    (broken / 'squad.db').write_text('not a SQLite database')
    (broken / 'logs').write_text('not a directory')
    out = room.invoke('--data-dir', broken, 'doctor', code=1)
    for label in ('Diagnostics', 'Model resolution', 'Logging'):
        doctor_check(out.stdout, label, 'FAIL -')
        lines = out.stdout.splitlines()
        index = next(i for i, line in enumerate(lines) if line.startswith(label + ': FAIL'))
        assert lines[index + 1].startswith('Fix:'), (label, out.stdout)
    doctor_check(out.stdout, 'Overall', 'FAIL')
    out = room.invoke('doctor', '--online', code=1, env={'OPENROUTER_API_KEY': 'synthetic\ninvalid'})
    doctor_check(out.stdout, 'Configuration', 'FAIL - OPENROUTER_API_KEY')
    doctor_check(out.stdout, 'Online checks', 'SKIPPED - fix invalid configuration first')
    doctor_check(out.stdout, 'Overall', 'FAIL')


@case('configuration')
def configuration(room):
    config = room.root / 'synthetic-config'
    config.write_text('SQUAD_ROUNDS=2\nSQUAD_DAILY_MAX_USD=0.5\nSQUAD_USER_NAME=FromFile\nSQUAD_DATA_DIR=file-data\n')
    # Last explicit flag wins, with environment values overriding file entries.
    out = room.invoke('--env-file', config, 'doctor', '--env', env={'SQUAD_ROUNDS': None})
    assert 'rounds: 2;' in out.stdout and 'daily max USD: 200' in out.stdout
    out = room.invoke('--env-file', config, 'doctor', '--env', env={'SQUAD_ROUNDS': '3'})
    assert 'rounds: 3;' in out.stdout
    alt = room.root / 'flag-data'
    out = room.invoke('--data-dir', alt, 'doctor', env={'SQUAD_DATA_DIR': str(room.root / 'env-data')})
    assert alt.is_dir() and not (room.root / 'env-data').exists()
    process_data = room.root / 'process-data'
    room.invoke('--env-file', config, 'doctor', default_data=False, env={'SQUAD_DATA_DIR': str(process_data)})
    assert (process_data / 'logs/squad.jsonl').is_file() and not (room.root / 'file-data').exists()
    room.invoke('--env-file', config, 'doctor', default_data=False, env={'SQUAD_DATA_DIR': None})
    assert (room.root / 'file-data/logs/squad.jsonl').is_file()
    for name, value in [('SQUAD_ROUNDS', '0'), ('SQUAD_DAILY_MAX_USD', '-1'),
                        ('SQUAD_DEBATE_CONFIRM_USD', 'NaN'), ('SQUAD_PLAN_WORDS', 'nope'),
                        ('SQUAD_GRILL_ROUNDS', '0'), ('SQUAD_USER_NAME', ''),
                        ('SQUAD_REASONING_EFFORT_MEMBER0', 'invalid')]:
        out = room.invoke('models', code=3, env={name: value})
        assert name in out.stderr and not out.stdout, (name, out)
    out = room.invoke('models', '--env-file', room.root / 'absent', code=3)
    assert out.stderr and not out.stdout
    out = room.invoke('--json', 'send', '@member0 hello', code=3, env={'OPENROUTER_API_KEY': None}, json_output=True)
    assert out[-1]['type'] == 'error'
    # These files are entirely synthetic and live inside the isolated HOME.
    os_config = room.home / ('Library/Application Support/squad' if sys.platform == 'darwin' else '.config/squad')
    os_config.mkdir(parents=True, exist_ok=True)
    (os_config / '.env').write_text('SQUAD_ROUNDS=5\n')
    local_config = room.home / '.env'
    local_config.write_text('SQUAD_ROUNDS=4\n')
    out = room.invoke('doctor', '--env', default_env=False, env={'SQUAD_ROUNDS': None})
    assert 'Configuration: PASS - selected defaults and process environment' in out.stdout and 'rounds: 4;' in out.stdout
    assert str(local_config) not in out.stdout, 'derived environment path is private'
    local_config.write_text('SQUAD_ROUNDS=0\n')
    out = room.invoke('doctor', code=1, default_env=False, env={'SQUAD_ROUNDS': None})
    assert 'Working-directory environment file: selected.' in out.stdout
    assert str(local_config) not in out.stdout, 'derived environment path is private'
    local_config.unlink()
    out = room.invoke('doctor', '--env', default_env=False, env={'SQUAD_ROUNDS': None})
    assert 'Configuration: PASS - selected defaults and process environment' in out.stdout and 'rounds: 5;' in out.stdout
    assert str(os_config) not in out.stdout, 'derived environment path is private'



@case('models_catalog')
def models_catalog(room):
    room.invoke('send', '@member0 seed roster', '--json', json_output=True)
    for flags in [(), ('--expert',), ('--guided',), ('--no-ping',), ('--skip-ping',),
                  ('--no-catalog-update',), ('--theme', 'dracula')]:
        out = room.invoke(*flags, 'models')
        assert 'member0' in out.stdout and 'fixture/member0' in out.stdout and not out.stderr
    records = room.invoke('models', '--json', json_output=True)
    assert records[0]['command'] == 'models'
    out = room.invoke('catalog', '--refresh')
    assert out.stdout and 'Loading model catalog' in out.stderr
    out = room.invoke('--json', 'catalog', json_output=True)
    assert out[0]['command'] == 'catalog'


@case('themes')
def themes(room):
    out = room.invoke('theme', 'list')
    assert 'dracula' in out.stdout and 'Next' in out.stderr
    out = room.invoke('theme', 'new', 'e2e-theme', '--from', 'dracula')
    assert out.stdout and not out.stderr
    files = list(room.data.rglob('e2e-theme.toml')) + list(room.home.rglob('e2e-theme.toml'))
    assert len(files) == 1, files
    text = files[0].read_text()
    assert 'dracula' in text
    out = room.invoke('theme', 'new', 'e2e-theme', code=2)
    assert 'Review choices (recommended): squad theme list.' in out.stderr
    assert 'Try a new name:' in out.stderr and 'Keep current theme:' in out.stderr
    rows = room.invoke('theme', 'new', 'e2e-theme', '--json', code=2, json_output=True)
    assert 'Review choices (recommended):' in json_error(rows, 'INVALID_COMMAND')['error']['message']
    assert files[0].read_text() == text, 'existing theme overwritten'
    room.invoke('theme', 'new', '../escape', code=2)
    room.invoke('theme', 'new', 'other', '--from', 'absent', code=2)
    blocked = room.root / 'blocked-theme-config'
    blocked.write_text('keep this file')
    out = room.invoke('theme','new','io-proof','--from','dracula',code=4,env={'XDG_CONFIG_HOME':str(blocked)})
    assert str(blocked) in out.stderr and 'XDG_CONFIG_HOME' in out.stderr
    rows = room.invoke('theme','new','io-proof','--from','dracula','--json',code=4,env={'XDG_CONFIG_HOME':str(blocked)},json_output=True)
    assert str(blocked) in json_error(rows,'DATA_DIR_NOT_WRITABLE')['error']['message']
    assert blocked.read_text()=='keep this file'


@case('send_resume_export')
def send_resume_export(room):
    records = room.invoke('send', '@member0 hello', '--json', '--verbose', json_output=True)
    assert any(r['type'] == 'ack' for r in records)
    assert any(r['type'] == 'usage.total' for r in records)
    events = [r['event'] for r in records if r['type'] == 'event']
    sequence = [int(e['seq']) for e in events]
    assert sequence == sorted(sequence), ('verbose must stream usage in commit order', sequence)
    assert next(i for i,e in enumerate(events) if e['kind']=='usage.record') < next(i for i,e in enumerate(events) if e['kind']=='message.final')
    plain = room.invoke('send', '@member0 nonverbose comparison', '--json', json_output=True)
    ordinary = [r['event'] for r in plain if r['type']=='event']
    usage_positions = [i for i,e in enumerate(ordinary) if e['kind']=='usage.record']
    other_positions = [i for i,e in enumerate(ordinary) if e['kind']!='usage.record']
    assert usage_positions and min(usage_positions) > max(other_positions), 'nonverbose usage is deferred until completion'
    room.observations['verboseSequences'] = sequence
    room.observations['nonverboseKinds'] = [e['kind'] for e in ordinary]
    with room.db() as db:
        rows = db.execute("SELECT seq,payload FROM events WHERE kind='user.message'").fetchall()
        assert json.loads(rows[0][1])['text'] == '@member0 hello'
        seq = rows[0][0]
    out = room.invoke('sessions', '--json', json_output=True)
    # Schema structure is inspected rather than extracting an id from human text.
    session_id = next((room.data / 'sessions').iterdir()).name
    room.invoke('--resume', session_id[:8], 'send', '@member0 again', '--json', json_output=True)
    room.invoke('send', '@member1 D5-exclusive-source', '--json', json_output=True)
    with room.db() as db:
        seq, quoted_id = db.execute("SELECT seq,id FROM events WHERE kind='user.message' AND json_extract(payload,'$.text')=?", ('@member1 D5-exclusive-source',)).fetchone()
    start = len(room.traffic())
    room.invoke('-r', session_id, 'send', '@member0 quoted', '--quote', str(seq), '--json', json_output=True)
    with room.db() as db:
        payload = json.loads(db.execute("SELECT payload FROM events WHERE kind='user.message' AND json_extract(payload,'$.text')=?", ('@member0 quoted',)).fetchone()[0])
    assert payload['quote'] == [quoted_id] and payload['resolvedQuotes'][0]['eventId'] == quoted_id, payload
    wire = room.chat(start, stream=True)
    assert wire and any('D5-exclusive-source' in json.dumps(r['body']) for r in wire), wire
    room.observations['quotedPayload'] = payload
    room.observations['quotedWire'] = [r['body'] for r in wire]
    message_file = room.root / 'message.txt'
    message_file.write_text('@member0 file input')
    room.invoke('send', '--file', message_file, '--json', json_output=True)
    room.invoke('send', '-', stdin='@member0 stdin input', code=0)
    room.invoke('send', '--file', '-', stdin='@member0 file stdin input')
    room.invoke('send', '--file', room.root / 'missing', code=2)
    bus = room.root / 'bus.jsonl'
    bus_result = room.invoke('--bus-log', bus, '--bus-log-bodies', 'send', '@member0 bus', '--json', json_output=True)
    bus_rows = [json.loads(line) for line in bus.read_text().splitlines()]
    bus_ack = next(r for r in bus_result if r['type'] == 'ack')['requestId']
    bus_log(bus_rows, bus_ack, 'bus', True)
    assert bus.stat().st_mode & 0o777 == 0o600 and 'fixture-key' not in bus.read_text()
    redacted = room.root / 'bus-redacted.jsonl'
    redacted_result = room.invoke('--bus-log', redacted, 'send', '@member0 private-bus-body', '--json', json_output=True)
    redacted_ack = next(r for r in redacted_result if r['type'] == 'ack')['requestId']
    bus_log([json.loads(line) for line in redacted.read_text().splitlines()], redacted_ack, 'private-bus-body', False)
    transcript = room.root / 'transcript.md'
    room.invoke('-r', 'export', 'room', '-o', transcript)
    assert 'hello' in transcript.read_text() and 'SOURCE_fixture/member0' in transcript.read_text()
    out = room.invoke('--quiet', 'send', '@member0 quiet')
    with room.db() as db:
        quiet_send(out, db, '@member0 quiet')
    invalid = room.invoke('-r', 'does-not-exist', 'send', '@member0 hi', '--json', code=4, json_output=True)
    json_error(invalid, 'SESSION_NOT_FOUND')
    records = room.invoke('send', '@member0 deferred', '--no-wait', '--json', json_output=True)
    with room.db() as db:
        deferred = deferred_ack(records, db, '@member0 deferred')
    # One-shot submission is scoped to its new request. Earlier commit-only work
    # stays queued for an interactive restart; it must neither vanish nor run.
    room.invoke('-r', 'send', '@member0 drain', '--json', json_output=True)
    with room.db() as db:
        assert deferred_ack(records, db, '@member0 deferred') == deferred
        completed_message(db, '@member0 drain')
        assert db.execute("SELECT COUNT(*) FROM work WHERE status IN ('queued','running')").fetchone()[0] == 1
    assert len(list(room.data.glob('sessions/*/squad.db'))) == 1


MATERIAL = {
    'debate': '@member0 @member1 $debate Compare designs @judge',
    'tournament': '@all $tournament Propose a service',
    'grill': '@all $grill Build a database service',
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


def mode_run(room, mode, fallback=False, material=None):
    args = ['send', material or MATERIAL[mode], '--yes', '--json']
    if mode == 'tournament' and material is None:
        room.invoke('send', '@member0 seed resumed session', '--json', json_output=True)
        # A value-taking flag before bare --resume must not steal the message.
        args = ['send', '--tournament-entry-tokens', '256', '--resume', MATERIAL[mode], '--yes', '--json']
    records = room.invoke(*args, code=1 if mode in ('debug', 'readback') else 0, json_output=True)
    assert any(r['type'] == 'ack' for r in records), records
    if mode == 'tournament' and material is None:
        with room.db() as db:
            setup = json.loads(db.execute("SELECT payload FROM events WHERE kind='tournament.setup' ORDER BY seq DESC LIMIT 1").fetchone()[0])
        assert setup['entryTokens'] == 256, setup
        preflights = [r for r in records if r['type']=='tournament.preflight']
        if preflights:
            assert preflights[0]['settings']['entryVisibleTokens'] == 256, preflights
        room.observations['entryTokens'] = setup['entryTokens']
        room.observations['tournamentRequests'] = [r['body'] for r in room.chat(stream=True)]
        entry_requests = [r['body'] for r in room.chat(stream=True) if r['body'].get('messages') and r['body']['messages'][-1]['content'].startswith('Tournament entry task:')]
        assert entry_requests and all(r['max_tokens'] - r.get('reasoning', {}).get('max_tokens', 0) == 256 for r in entry_requests), entry_requests
        expected_models = {room.env['SQUAD_MODEL_' + nick.upper()] for nick in setup['entrants']}
        assert {r['model'] for r in entry_requests} == expected_models, entry_requests
    for _ in range(12):
        with room.db() as db:
            contest = db.execute('SELECT contest_id,active,state_json FROM contests ORDER BY rowid DESC LIMIT 1').fetchone()
        assert contest, records
        contest_id, active, raw = contest
        state = json.loads(raw)
        status = state.get('status', state.get('state'))
        if not active:
            assert room.commands[-1]['exit'] == 0
            assert status in ('COMPLETE', 'COMPLETED'), state
            break
        if mode == 'debug':
            assert status == 'AWAITING_HUMAN' and room.commands[-1]['exit'] == 1, state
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
        if fallback:
            assert failures and all(kind == 'blow_it_up.rule' for kind, _ in failures), failures
        else:
            assert not failures, failures
    result = room.root / f'{mode}.md'
    room.invoke('export', mode, contest_id, '-o', result)
    assert result.stat().st_size > 50, result.read_text()
    assert result.stat().st_mode & 0o077 == 0, 'export is not private'


for _mode in MATERIAL:
    case('mode_' + _mode)(lambda room, mode=_mode: mode_run(room, mode))


@case('runtime_environment')
def runtime_environment(room):
    room.invoke('send', '@member0 bounded runtime', '--json',
                env={'TOKIO_WORKER_THREADS': '2'}, json_output=True)
    for value in ('0', '-1', 'invalid'):
        rows = room.invoke('--json', 'catalog', '--refresh', code=3,
                           env={'TOKIO_WORKER_THREADS': value}, json_output=True)
        assert rows[-1]['error']['code'] == 'CONFIG_INVALID'
        assert 'TOKIO_WORKER_THREADS must be a positive integer' in rows[-1]['error']['message']


@case('paths')
def paths(room):
    # No --data-dir for these calls: verify actual OS-default and XDG outputs.
    base = dict(room.env)
    data_home = room.root / 'xdg-data'
    config_home = room.root / 'xdg-config'
    base.update(XDG_DATA_HOME=str(data_home), XDG_CONFIG_HOME=str(config_home))
    room.invoke('doctor', env=base, default_data=False)
    if sys.platform == 'linux':
        assert (data_home / 'squad/logs/squad.jsonl').is_file()
    room.invoke('theme', 'new', 'xdg-theme', env=base, default_data=False)
    assert list(config_home.rglob('xdg-theme.toml'))
    room.invoke('send', '@member0 runtime override', '--json', env={'TOKIO_WORKER_THREADS': '2'}, json_output=True)
    # HOME is isolated and used for the ordinary default when XDG is absent.
    room.invoke('doctor', default_data=False)
    assert list(room.home.rglob('squad.jsonl'))


@case('nancy_options')
def nancy_options(room):
    for options in ('--rounds 0', '--rounds 6', '--rounds nope', '--author absent', '--rounds', '--author'):
        rows = room.invoke('send', '@all $negative_nancy ' + options,
                           '--json', code=2, json_output=True)
        assert rows[-1]['error']['code'] == 'INVALID_COMMAND'
    room.invoke('send', '@all $negative_nancy --rounds 1 --author member0 Deploy without a rollback plan',
                '--yes', '--json', json_output=True)
    with room.db() as db:
        setup = json.loads(db.execute("SELECT payload FROM events WHERE kind='negative_nancy.setup' ORDER BY seq DESC LIMIT 1").fetchone()[0])
        assert setup['settings']['rounds'] == 1 and setup['settings']['author'] == 'member0', setup
        contest_id, active, raw = db.execute('SELECT contest_id,active,state_json FROM contests ORDER BY rowid DESC LIMIT 1').fetchone()
        assert not active and json.loads(raw)['state'] == 'COMPLETE'
    result = room.root / 'nancy-options.md'
    room.invoke('export', 'negative_nancy', contest_id, '-o', result)
    assert result.stat().st_size > 50


@case('catalog_free')
def catalog_free(room):
    rows = room.invoke('catalog', 'prove', '--free', '--json', json_output=True)
    text = rows[0]['text']
    assert rows[0]['command'] == 'catalog.prove'
    raw = text.split('RFC 7396 JSON merge patch for catalog.json:\n')[1].split('\nNext:')[0]
    models = json.loads(raw)['models']
    assert models, text
    assert all(model['proven'][key] is True for model in models.values()
               for key in ('ballot', 'attack', 'ruling', 'revise')), models


@case('catalog_proof')
def catalog_proof(room):
    semantic_cases.paid_proofs(room)
    for selector in [('--free',), ('--cheap', '--max-usd', '0.25'), ('fixture/member0', '--max-usd', '0.05')]:
        out = room.invoke('catalog', 'prove', *selector)
        assert 'MODEL  BALLOT  ATTACK  RULING  REVISE' in out.stdout and 'Proof budget' in out.stdout
        assert 'Contest proof:' in out.stderr
    for args, code in [((), 2), (('--free', '--max-usd', 'NaN'), 2),
                       (('--cheap',), 1), (('absent/model', '--max-usd', '0.01'), 1)]:
        out = room.invoke('catalog', 'prove', *args, code=code)
        assert out.stderr
        if 'NaN' in args:
            assert 'finite nonnegative' in out.stderr
    rows = room.invoke('catalog', 'prove', 'fixture/member0', '--max-usd', '0.05', '--json', json_output=True)
    assert rows[0]['command'] == 'catalog.prove' and 'BALLOT' in rows[0]['text']
    base = room.env['OPENROUTER_BASE_URL']
    overrides = {'SQUAD_CATALOG': 'on', 'SQUAD_TEST_CATALOG_MODELS_URL': base + 'models',
                 'SQUAD_TEST_CATALOG_HINTS_URL': base + 'catalog.json'}
    out = room.invoke('catalog', '--refresh', env=overrides)
    assert 'Downloaded the latest model list' in out.stdout and 'Loading model catalog' in out.stderr
    out = room.invoke('catalog', '--refresh', env=dict(overrides, SQUAD_TEST_CATALOG_MODELS_URL='invalid'))
    assert 'off' in out.stdout.lower() or 'list' in out.stdout.lower()


@case('failover')
def failover(room):
    # Five attackers and a failed original judge exercise the fixture's fallback.
    room.env.pop('SQUAD_MODEL_MEMBER5', None)
    room.env.pop('SQUAD_MODEL_PERPLEXITY', None)
    mode_run(room, 'blow_it_up', fallback=True)
    with room.db() as db:
        models = [row[0] for row in db.execute("SELECT a.model FROM attempts a JOIN work w ON w.work_id=a.work_id WHERE w.kind='blow_it_up.rule' ORDER BY a.started_at")]
        assert len(models) == 3 and models[:2] == ['fixture/judge', 'fixture/judge'] and models[2].startswith('fixture/member'), models


@case('verbs')
def verbs(room):
    for verb in ('review', 'reveal', 'vote', 'summarize'):
        rows = room.invoke('send', f'@all ${verb} test', '--json', code=1, json_output=True)
        assert rows[-1]['error']['code'] == 'COMMAND_NOT_IMPLEMENTED'
    room.invoke('send', '@all $why_it_fails Deploy without a rollback plan', '--yes', '--json', json_output=True)
    with room.db() as db:
        active, raw = db.execute('SELECT active,state_json FROM contests ORDER BY rowid DESC LIMIT 1').fetchone()
        assert not active and json.loads(raw)['state'] == 'COMPLETE'


@case('settings')
def settings(room):
    confirmation = room.invoke('doctor', '--env', env={'SQUAD_CONFIRM_USD': '0.5000009'})
    assert 'SQUAD_CONFIRM_USD: effective 0.5; source process environment' in confirmation.stdout
    room.invoke('send', '@member0 seed', '--json', json_output=True)
    seeds = {'ROUNDS': (1, 20), 'GRILL_ROUNDS': (1, 10), 'CENSUS_PASSES': (1, 5),
             'NEGOTIATE_ROUNDS': (1, 6), 'READBACK_ROUNDS': (1, 4), 'DEBUG_ROUNDS': (1, 6),
             'TUNE_GENERATIONS': (1, 6), 'PRD_HUMAN_REVIEW': (0, 1)}
    for name, (minimum, maximum) in seeds.items():
        out = room.invoke('doctor', '--env', env={'SQUAD_' + name: str(maximum)})
        assert f'SQUAD_{name}: effective {maximum};' in out.stdout
        room.invoke('doctor', code=1, env={'SQUAD_' + name: str(maximum + 1)})
        room.invoke('send', f'/set {name} {minimum}', '--json', json_output=True)
        with room.db() as db:
            assert db.execute('SELECT value FROM vars WHERE name=?', (name,)).fetchone()[0] == minimum
        room.invoke('send', f'/set {name} {maximum + 1}', '--json', code=2, json_output=True)
        # Reopen with a conflicting seed: durable /set value wins.
        room.invoke('send', '/set', '--json', env={'SQUAD_' + name: str(maximum)}, json_output=True)
        with room.db() as db:
            assert db.execute('SELECT value FROM vars WHERE name=?', (name,)).fetchone()[0] == minimum


@case('environment')
def environment(room):
    values = {'SQUAD_USER_NAME': 'Fixture User', 'SQUAD_PERSONA_MEMBER0': 'Be concise',
              'SQUAD_REASONING_EFFORT': 'low', 'SQUAD_REASONING_EFFORT_MEMBER0': 'high',
              'SQUAD_JUDGE_REASONING_EFFORT': 'medium', 'SQUAD_JUDGE_MODEL': 'fixture/judge',
              'SQUAD_JUDGE_FALLBACKS': 'member1,member0', 'SQUAD_ROOM_WORDS': '80',
              'SQUAD_TURN_WORDS': '80', 'SQUAD_FINAL_TURN_WORDS': '80', 'SQUAD_PLAN_WORDS': '80',
              'SQUAD_BANNERS': 'compact', 'SQUAD_FX': 'lite', 'SQUAD_FX_DEBUG': '1',
              'SQUAD_TIPS': 'off', 'SQUAD_LOG_LEVEL': 'debug', 'SQUAD_PING': 'off',
              'SQUAD_PING_CACHE_TTL_SECONDS': '0', 'SQUAD_PING_TIMEOUT_SECONDS': '1',
              'SQUAD_ALIAS_CACHE_TTL_SECONDS': '0'}
    out = room.invoke('doctor', '--env', env=values)
    assert 'Configuration: PASS' in out.stdout and 'SQUAD_BANNERS: effective compact' in out.stdout
    assert 'SQUAD_FX: effective lite' in out.stdout and 'SQUAD_TIPS: effective off' in out.stdout
    room.invoke('send', '@member0 configured', '--json', env=values, json_output=True)
    with room.db() as db:
        assert db.execute("SELECT COUNT(*) FROM events WHERE kind='message.final'").fetchone()[0] == 1
    for key in ('SQUAD_REASONING_EFFORT', 'SQUAD_JUDGE_REASONING_EFFORT', 'SQUAD_ROOM_WORDS',
                'SQUAD_TURN_WORDS', 'SQUAD_FINAL_TURN_WORDS', 'SQUAD_PLAN_WORDS', 'SQUAD_BANNERS',
                'SQUAD_FX', 'SQUAD_TIPS', 'SQUAD_LOG_LEVEL', 'SQUAD_PING',
                'SQUAD_PING_TIMEOUT_SECONDS', 'SQUAD_PING_CACHE_TTL_SECONDS', 'SQUAD_ALIAS_CACHE_TTL_SECONDS'):
        out = room.invoke('doctor', code=1, env={key: 'invalid'})
        assert 'Configuration: FAIL' in out.stdout
    out = room.invoke('doctor', code=1, env={'SQUAD_PROMPTS_DIR': str(room.root / 'absent-prompts')})
    doctor_check(out.stdout, 'Prompt pack', 'FAIL -')
    assert 'Embedded prompts (recommended):' in out.stdout and 'Repair override:' in out.stdout
    room.invoke('doctor', code=1, env={'SQUAD_JUDGE_FALLBACKS': 'unknown'})
    for flags in [('--ping',), ('--force-ping',), ('--no-ping',), ('--skip-ping',)]:
        room.invoke(*flags, 'send', '@member0 ping flags', '--json', json_output=True)


@case('colours')
def colours(room):
    checks = [({'NO_COLOR': '1', 'FORCE_COLOR': '3'}, 'none'),
              ({'NO_COLOR': None, 'FORCE_COLOR': '3'}, 'true colour'),
              ({'NO_COLOR': None, 'FORCE_COLOR': '2'}, '256'),
              ({'NO_COLOR': None, 'FORCE_COLOR': '1'}, '16'),
              ({'NO_COLOR': None, 'CLICOLOR': '0'}, 'none'),
              ({'NO_COLOR': None, 'CLICOLOR': '0', 'CLICOLOR_FORCE': '1'}, '256'),
              ({'NO_COLOR': None, 'COLORTERM': 'truecolor'}, 'true colour')]
    for env, expected in checks:
        out = room.invoke('doctor', env=env)
        assert 'colour: ' + expected in out.stdout, (env, out.stdout)


@case('interrupt')
def interrupt(room):
    room.artifact.verify()
    command = [room.binary, '--env-file', '/dev/null', '--data-dir', str(room.data),
               'send', '@member0 interrupt me', '--json']
    process = subprocess.Popen(command, env=room.env, cwd=room.home, text=True,
                               stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        endpoint = room.env['OPENROUTER_BASE_URL'].replace('api/v1/', 'fixture/barrier')
        deadline = time.monotonic() + 15
        while True:
            assert process.poll() is None, 'send exited before the barrier'
            with urllib.request.urlopen(endpoint, timeout=2) as response:
                reached = json.load(response)['reached']
            if reached:
                break
            assert time.monotonic() < deadline, 'provider barrier not reached'
            time.sleep(.03)
        process.send_signal(signal.SIGINT)
        stdout, stderr = process.communicate(timeout=15)
        room.commands.append(dict(args=command[1:], exit=process.returncode, stdout=stdout, stderr=stderr,
                                  binarySha256=room.artifact.identity['binarySha256']))
        room.artifact.verify()
        assert process.returncode == 130 and not stderr, room.commands[-1]
        records = [json.loads(line) for line in stdout.splitlines()]
        assert any(row['type'] == 'ack' for row in records)
        assert all(row['schemaVersion'] == 1 for row in records)
        totals = [row for row in records if row['type'] == 'usage.total']
        assert len(totals) == 1, records
        total = totals[0]
        assert total['interrupted'] is True and total['stopped'] is True, total
        assert total['chargesFinal'] is False and total['unknownCostCalls'] >= 1, total
        assert total['knownCostUsd'] >= 0 and 'export room' in total['checkCommand'], total
        with room.db() as db:
            assert db.execute("SELECT COUNT(*) FROM work WHERE status IN ('queued','running')").fetchone()[0] == 0
            stopped = db.execute("SELECT status FROM work WHERE target='member0' AND kind='reply'").fetchall()
            assert len(stopped) == 1 and stopped[0][0] == 'cancelled', stopped
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        process.stdout.close()
        process.stderr.close()

    # Exercise cancellation at an unpaid quote and preserve actual yes/Enter input.
    for label, answer, expected in [('interrupt', None, 130), ('decline', b'\n', 0),
                                    ('approve', b'yes\n', 130)]:
        pending = room.fork('approval-' + label, {'SQUAD_DEBATE_CONFIRM_USD': '0'})
        master, slave = pty.openpty()
        command = [pending.binary, '--env-file', '/dev/null', '--data-dir', str(pending.data),
                   'send', '@all $tournament Plan a durable queue service']
        process = subprocess.Popen(command, stdin=slave, stderr=slave, stdout=subprocess.PIPE,
                                   env=pending.env, cwd=pending.home, start_new_session=True)
        os.close(slave)
        selector = selectors.DefaultSelector()
        selector.register(master, selectors.EVENT_READ)
        prompt = bytearray()
        try:
            deadline = time.monotonic() + 15
            while b'Confirm plan?' not in prompt:
                assert process.poll() is None, ('exited before paid approval', bytes(prompt))
                assert time.monotonic() < deadline, ('paid approval prompt missing', bytes(prompt))
                if selector.select(.05):
                    prompt.extend(os.read(master, 65536))
            with pending.db() as db:
                assert db.execute('SELECT COUNT(*) FROM work').fetchone()[0] == 0
            if answer is not None:
                os.write(master, answer)
            if label == 'approve':
                deadline = time.monotonic() + 15
                while True:
                    with pending.db() as db:
                        leased = db.execute("SELECT COUNT(*) FROM work WHERE status='running' AND attempt>0").fetchone()[0]
                    if leased:
                        break
                    assert process.poll() is None and time.monotonic() < deadline, 'yes did not admit the quote'
                    time.sleep(.02)
            if expected == 130:
                process.send_signal(signal.SIGINT)
            try:
                stdout, _ = process.communicate(timeout=5)
            except subprocess.TimeoutExpired:
                raise AssertionError('Ctrl+C or Enter blocked behind terminal approval input')
            pending.commands.append(dict(args=command[1:], terminalApproval=label,
                                         exit=process.returncode, stdout=stdout.decode(),
                                         stderr=prompt.decode(errors='replace'),
                                         binarySha256=pending.artifact.identity['binarySha256']))
            assert process.returncode == expected, pending.commands[-1]
            if expected == 130:
                assert b'Stopped durably' in stdout and b'unknown/not-final' in stdout, pending.commands[-1]
                assert b'Charged (known): $0.000000' in stdout, pending.commands[-1]
            with pending.db() as db:
                work = db.execute('SELECT COUNT(*) FROM work').fetchone()[0]
                assert (work > 0) if label == 'approve' else (work == 0), (label, work)
                assert db.execute('SELECT COUNT(*) FROM contests WHERE active=1').fetchone()[0] == 0
            pending.artifact.verify()
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            process.stdout.close()
            selector.close()
            os.close(master)


@case('budgets')
def budgets(room):
    records = room.invoke('send', '@all $tournament Propose a service', '--yes', '--json', code=6,
                          env={'SQUAD_DAILY_MAX_USD': '0'}, json_output=True)
    json_error(records, 'DAILY_MAX_REACHED')
    with room.db() as db:
        assert db.execute('SELECT COUNT(*) FROM attempts').fetchone()[0] == 0
    records = room.invoke('send', '@all $tournament Propose a service', '--json', code=2,
                          env={'SQUAD_DEBATE_CONFIRM_USD': '0'}, json_output=True)
    assert any(r['type'] == 'tournament.preflight' and r['settings']['reservedCalls'] > 0 and r['confirmationRequired'] for r in records)
    assert 'Confirmation required' in json_error(records, 'INVALID_COMMAND')['error']['message']
    records = room.invoke('send', '@all $tournament Propose a service', '--yes', '--json', json_output=True)
    assert any(r['type'] == 'usage.total' and r['calls'] > 0 for r in records)
    with room.db() as db:
        state = db.execute("SELECT active,state_json FROM contests WHERE kind='tournament' ORDER BY rowid DESC LIMIT 1").fetchone()
        assert state and not state[0] and json.loads(state[1])['state'] == 'COMPLETE'


@case('provider_failure')
def provider_failure(room):
    records = room.invoke('send', '@member0 hello', '--json', code=5, json_output=True)
    assert 'HTTP 401' in json_error(records, 'PROVIDER_ERROR')['error']['message']
    with room.db() as db:
        errors = [json.loads(row[0]) for row in db.execute("SELECT error_json FROM work WHERE target='member0' AND status='failed'")]
        assert errors and all(e['code'] == 'PROVIDER_ERROR' and e['providerStatus'] == 401 for e in errors), errors
    out = room.invoke('doctor', '--online', code=1)
    doctor_check(out.stdout, 'OpenRouter key validity', 'FAIL')
    assert '401' in out.stdout and not out.stderr


@case('plan')
def plan(room):
    output = room.root / 'service-prd.md'
    env = {'SQUAD_DAILY_MAX_USD': '1000',
           **{f'SQUAD_MODEL_MEMBER{i}': None for i in range(3, 6)}}
    approval = ('--yes', '--max-usd', '1000', '--json')
    records = room.invoke('run', 'plan', 'Build a task service', '-o', output,
                          *approval, env=env, json_output=True, timeout=240)
    assert output.stat().st_size > 100
    assert any(r['type'] == 'plan.saved' for r in records), records[-5:]
    assert records[-1]['markdown'] == output.read_text()
    goal = room.root / 'goal.txt'
    goal.write_text('Build a task service')
    for args, stdin in [(('--file', goal), None), (('-', '--output', room.root / 'stdin-prd.md'), 'Build a task service')]:
        rows = room.invoke('run', 'plan', *args, *approval, env=env, stdin=stdin, json_output=True, timeout=240)
        saved = Path(rows[-1]['path'])
        assert rows[-1]['type'] == 'plan.saved' and saved.read_text() == rows[-1]['markdown']
    before = set(room.data.glob('sessions/*/cli-plan.json'))
    rows = room.invoke('run', 'plan', '--start-over', 'Build another task service', '--yes-paid', '--json', json_output=True, timeout=240)
    assert rows[-1]['type'] == 'plan.saved'
    assert len(set(room.data.glob('sessions/*/cli-plan.json')) - before) == 1
    assert all(path.exists() for path in before)


@case('plan_question_scope')
def plan_question_scope(room):
    child = room.fork('question-only', {'SQUAD_DEBATE_CONFIRM_USD': '0'})
    start = len(room.traffic())
    records = child.invoke('run', 'plan', 'Design a durable queue', '--yes', '--json',
                           code=2, json_output=True)
    assert any(record['type'] == 'plan.stage' for record in records)
    error = records[-1]['error']
    assert '--max-usd' in error['message'] and '--yes-paid' in error['message'], error
    assert not room.chat(start), '--yes admitted work from a whole-chain forecast'
    with child.db() as db:
        assert db.execute('SELECT COUNT(*) FROM work').fetchone()[0] == 0


@case('cost_admission')
def cost_admission(room):
    for name, args in [
            ('reply', ('send', '@member0 Give a bounded answer')),
            ('tournament', ('send', '@all $tournament Design a durable queue')),
            ('chain', ('run', 'plan', 'Design a durable queue'))]:
        child = room.fork(name, {'SQUAD_DEBATE_CONFIRM_USD': '0', 'SQUAD_PING': 'on'})
        start = len(room.traffic())
        code = 6 if name == 'chain' else 8
        records = child.invoke(*args, '--max-usd', '0', '--json', code=code, json_output=True)
        error = next(r['error'] for r in records if r['type'] == 'error')
        if name == 'chain':
            assert error['code'] in ('DAILY_MAX_REACHED', 'COST_UNKNOWN'), error
        else:
            assert error['code'] == 'COST_EXCEEDED_APPROVAL', error
            assert error['cause'] == 'approval_required' and '--max-usd' in error['message'], error
        assert not room.chat(start), 'a refused ceiling formed a generation request, including startup checks'
        with child.db() as db:
            assert db.execute('SELECT COUNT(*) FROM work').fetchone()[0] == 0
    for name, flags in [('cap', ('--max-usd', '200')), ('approval', ('--yes-paid',))]:
        child = room.fork(name, {'SQUAD_DEBATE_CONFIRM_USD': '0'})
        start = len(room.traffic())
        records = child.invoke('send', '@all $tournament Design a durable queue', *flags, '--json', json_output=True)
        assert room.chat(start), 'paid approval did not prove dispatch'
        assert any(r['type'] == 'usage.total' and r['calls'] > 0 for r in records), records[-5:]
        with child.db() as db:
            active, raw = db.execute("SELECT active,state_json FROM contests WHERE kind='tournament' ORDER BY rowid DESC LIMIT 1").fetchone()
            assert not active and json.loads(raw)['state'] == 'COMPLETE'
    refused = room.fork('no-consent', {'SQUAD_DEBATE_CONFIRM_USD': '0'})
    start = len(room.traffic())
    records = refused.invoke('run', 'plan', 'Design a durable queue', '--json', code=2, json_output=True)
    error = next(r['error'] for r in records if r['type'] == 'error')
    assert '--yes-paid' in error['message'] and '--max-usd' in error['message'], error
    assert not room.chat(start)


@case('contest_receipt')
def contest_receipt(room):
    import shlex
    for name, amount, code in (('refused', '0.000001', 8), ('approved', '200', 0)):
        child = room.fork(name, {'SQUAD_DEBATE_CONFIRM_USD': '0'})
        start = len(room.traffic())
        records = child.invoke('send', '@all $tournament Design a bounded queue',
                               '--max-usd', amount, '--yes', '--verbose', '--no-ping',
                               '--no-catalog-update', '--tournament-entry-tokens', '256',
                               '--json', code=code, json_output=True)
        with child.db() as db:
            work = db.execute('SELECT COUNT(*) FROM work').fetchone()[0]
        if code != 0:
            assert not room.chat(start) and work == 0
            saved = next(r for r in records if r['type'] == 'contest.draft.saved')
            assert Path(saved['draftPath']).read_text() == '@all $tournament Design a bounded queue'
            command = shlex.split(saved['resumeCommand'])
            assert command[command.index('--max-usd') + 1] == amount
            assert command[command.index('--tournament-entry-tokens') + 1] == '256'
            assert {'--yes', '--verbose', '--no-ping', '--no-catalog-update', '--json'} <= set(command)
            replay = child.invoke(*command[1:], code=8, json_output=True, default_data=False)
            assert replay[-1]['error']['code'] == 'COST_EXCEEDED_APPROVAL'
            with child.db() as db:
                assert db.execute('SELECT COUNT(*) FROM work').fetchone()[0] == 0
            assert not room.chat(start)
        else:
            quote = next(r for r in records if r['type'] == 'cost.quote')
            assert quote['receiptId'] and quote['maximumMicros'] > 0
            assert room.chat(start) and work
            assert any(r['type'] == 'usage.total' and r['calls'] > 0 for r in records)

    draft = "@all $tournament preserve this unique input line\n  and its spacing λ\n"
    child = room.fork('draft')
    start = len(room.traffic())
    records = child.invoke('send', '--file', '-', '--json', code=8, stdin=draft, json_output=True)
    saved = next(r for r in records if r['type'] == 'contest.draft.saved')
    path = Path(saved['draftPath'])
    assert path.read_text() == draft and path.stat().st_mode & 0o777 == 0o600
    assert records[-1]['error']['cause'] == 'approval_required'
    assert '--max-usd' not in records[-1]['error']['message']
    assert not room.chat(start)
    with child.db() as db:
        assert db.execute('SELECT COUNT(*) FROM work').fetchone()[0] == 0
    command = shlex.split(saved['resumeCommand'])
    assert command[:2] == ['squad', '--data-dir']
    assert command[command.index('--env-file') + 1] == '/dev/null'
    child.invoke(*command[1:], json_output=True, default_data=False)
    assert room.chat(start)

    cancelled = room.fork('cancelled-draft')
    start = len(room.traffic())
    result = cancelled.confirm('send', draft, answer='\r', expected_prompt=b'Choice: ')
    files = list(cancelled.data.glob('sessions/*/contest-draft-*.txt'))
    assert len(files) == 1 and files[0].read_text() == draft
    assert '--file' in result['stdout'] and '--yes' in result['stdout']
    assert 'Replay command' in result['stdout']
    assert 'Running the replay command approves and sends a fresh quote up to the stated cap.' in result['stdout']
    through_prompt = result['stdout'] + result['stderr'].split('Choice: ', 1)[0]
    assert through_prompt.count('(recommended)') == 1, through_prompt
    assert '1. Cancel (recommended)' in through_prompt
    assert not room.chat(start)
    replay_line = next(line for line in result['stdout'].splitlines() if 'Replay command: squad ' in line)
    replay = shlex.split(replay_line.split('Replay command: ', 1)[1])
    assert '--yes' in replay and '--max-usd' in replay, replay
    cancelled.invoke(*replay[1:], default_data=False)
    assert room.chat(start)

    quiet = room.fork('quiet-café', {'LC_ALL': 'C'})
    env_path = quiet.root / 'sélection.env'
    env_path.write_text('')
    start = len(room.traffic())
    result = quiet.invoke('--quiet', '--env-file', env_path, 'send', '--file', '-', code=8, stdin=draft)
    assert not result.stdout
    lines = result.stderr.splitlines()
    maximum_line = next(line for line in lines if line.startswith('Contest maximum: $'))
    recovery_line = next(line for line in lines if line.startswith('Contest draft saved.'))
    assert lines.index(maximum_line) < lines.index(recovery_line), result.stderr
    assert 'recommended' in recovery_line and any(line.startswith('Cancel:') for line in lines)
    command = shlex.split(recovery_line.split(': squad ', 1)[1])
    from decimal import Decimal
    ceiling = Decimal(command[command.index('--max-usd') + 1])
    maximum = Decimal(maximum_line.removeprefix('Contest maximum: $').removesuffix(' USD.'))
    assert int(ceiling * 1_000_000) == int(maximum * 1_000_000) > 0
    assert Path(command[command.index('--data-dir') + 1]) == quiet.data
    assert Path(command[command.index('--env-file') + 1]) == env_path
    assert '--quiet' in command and Path(command[command.index('--file') + 1]).read_text() == draft
    assert not room.chat(start)
    quiet.invoke(*command, default_data=False)
    assert room.chat(start)

    busy = room.fork('busy-draft')
    start = len(room.traffic())
    busy.invoke('send', '@member0 leave a queued request', '--no-wait', '--json', json_output=True)
    with busy.db() as db:
        before = db.execute("SELECT COUNT(*) FROM work WHERE status='queued'").fetchone()[0]
    assert before > 0
    records = busy.invoke('-r', 'send', '--file', '-', '--json', code=1,
                          stdin=draft, json_output=True)
    saved = next(r for r in records if r['type'] == 'contest.draft.saved')
    assert Path(saved['draftPath']).read_text() == draft
    assert not room.chat(start)
    with busy.db() as db:
        assert db.execute("SELECT COUNT(*) FROM work WHERE status='queued'").fetchone()[0] == before

    retired = room.fork('retired-proof')
    room.recorder.catalog_aliases['openrouter/free'] = 'fixture/member0'
    start = len(room.traffic())
    result = retired.confirm('catalog', 'prove', 'openrouter/free', answer='3\r', code=130,
                             expected_prompt=b'Choice [1]: ')
    assert result['stderr'].count('Pick a replacement (recommended') == 1
    assert 'Model proof cancelled' in result['stderr']
    assert not room.chat(start)


@case('ping_review')
def ping_review(room):
    no_wait = room.fork('no-wait', {'SQUAD_CONFIRM_USD': '200'})
    start = len(room.traffic())
    rows = no_wait.invoke('send', '/ping', '--no-wait', '--json', code=2, json_output=True)
    assert rows[-1]['error']['cause'] == 'usage'
    assert 'squad send /ping' in rows[-1]['error']['message']
    assert not room.chat(start)
    for name, args, ceiling, exit_code in (
        ('refused', ('ping',), '0', 8),
        ('approved', ('ping', '--yes'), '0', 0),
        ('below', ('send', '/ping'), '200', 0),
    ):
        child = room.fork(name, {'SQUAD_CONFIRM_USD': ceiling})
        start = len(room.traffic())
        records = child.invoke(*args, '--json', code=exit_code, json_output=True)
        posts = room.chat(start)
        reviews = [r for r in records if r['type'] == 'question.preflight']
        if name == 'refused':
            assert not posts
            assert len(reviews) == 1 and reviews[0]['quote']['upperBoundMicros'] > 0
            assert records[-1]['error']['cause'] == 'approval_required'
            assert 'squad -r ping --yes' in records[-1]['error']['message']
        else:
            assert posts and all(r['body']['stream'] is False for r in posts), posts
            assert len(posts) == len({r['body']['model'] for r in posts}), posts
            assert len(reviews) == (name == 'approved')
            assert records[-1]['result']['command'] == 'ping'


@case('question_review')
def question_review(room):
    for flag in ('--confirm-question', '--cancel-question'):
        child = room.fork(flag[2:], {'SQUAD_CONFIRM_USD': '0'})
        start = len(room.traffic())
        records = child.invoke('send', '@member0 Quote this exact question', '--json',
                               code=8, json_output=True)
        quote = next(record for record in records if record['type'] == 'question.preflight')
        assert quote['quote']['upperBoundMicros'] > 0, quote
        assert quote['receiptId'] and quote['runId'], quote
        assert records[-1]['error']['cause'] == 'approval_required', records[-1]
        assert flag in records[-1]['error']['message'], records[-1]
        assert not room.chat(start), 'review formed a provider request before approval'
        with child.db() as db:
            assert db.execute('SELECT COUNT(*) FROM work').fetchone()[0] == 0
        records = child.invoke('-r', 'send', flag, quote['runId'], '--json', json_output=True)
        if flag == '--confirm-question':
            assert room.chat(start), 'confirming this run did not dispatch'
            assert any(record['type'] == 'usage.total' and record['calls'] > 0
                       for record in records), records[-5:]
        else:
            assert any(record['type'] == 'question.cancelled'
                       and record['runId'] == quote['runId'] for record in records), records
            assert not room.chat(start), 'cancelling a review dispatched work'

    for name, answer, approved in [('number', '2\r', True), ('enter', '\r', False),
                                   ('escape', '\x1b', False)]:
        child = room.fork(name, {'SQUAD_CONFIRM_USD': '0'})
        start = len(room.traffic())
        output = child.confirm('send', '@member0 Question with a terminal review',
                               answer=answer, expected_prompt=b'Choice: ')
        assert '2. Approve this exact quote' in output['stderr']
        posts = room.chat(start)
        assert len(posts) == int(approved), (name, posts)

    for option, expected in [(','.join(map(str, range(1, 14))), 'at most 12'),
                             ('999999', 'No saved message at sequence 999999')]:
        for machine in (False, True):
            child = room.fork(f'quote-{option[:3]}-{machine}')
            flags = ['--json'] if machine else []
            result = child.invoke('send', '@member0 Quote a saved message', '--quote', option,
                                  *flags, code=2, json_output=machine)
            if machine:
                assert result[-1]['error']['cause'] == 'usage'
                message = result[-1]['error']['message']
            else:
                message = result.stderr
            assert expected in message, message


import semantic_cases
semantic_cases.install(sys.modules[__name__])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('binary', nargs='?')
    parser.add_argument('--fixture')
    parser.add_argument('--identity-file', help=argparse.SUPPRESS)
    parser.add_argument('--manifest-file', help=argparse.SUPPRESS)
    parser.add_argument('--output', default=os.environ.get('SQUAD_E2E_RESULTS', 'e2e-results.json'))
    parser.add_argument('--case', action='append', dest='selected')
    args = parser.parse_args()
    args.binary = candidate_binary(parser, args.binary)
    args.fixture = fixture_binary(args.binary, args.fixture)
    artifact = Artifact(args.binary, load_identity(args.identity_file) if args.identity_file else None)
    registry = inventory.derive()
    coverage = json.loads((inventory.HERE / 'coverage.json').read_text())
    manifest = (json.loads(Path(args.manifest_file).read_text()) if args.manifest_file else
                capture_manifest(artifact.identity, args.fixture, registry, coverage, inventory.NOT_APPLICABLE,
                                 imported_package=IMPORTED_PACKAGE))
    validate_manifest(manifest, artifact.identity, registry, coverage, inventory.NOT_APPLICABLE)
    selected_fixture = dict(path=args.fixture, sha256=digest(args.fixture)) if args.fixture else None
    assert selected_fixture == manifest['contract']['fixture'], 'selected fixture differs from the start-of-run manifest'
    output = Path(args.output).resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    manifest_path = output.with_suffix(output.suffix + '.manifest.json')
    manifest_path.write_text(json.dumps(manifest, indent=2) + '\n')
    registry = manifest['contract']['registry']
    coverage = manifest['contract']['coverage']
    exclusions = manifest['contract']['notApplicable']
    headless_hash = digest(__file__)
    args.binary = artifact.execution
    print('Candidate: ' + json.dumps(artifact.identity, sort_keys=True), flush=True)
    selected = args.selected or list(CASES)
    unknown = set(selected) - CASES.keys()
    assert not unknown, unknown
    results = {}
    identity_error = None
    for name in selected:
        start = time.monotonic()
        commands = []
        try:
            artifact.verify()
        except IdentityError as error:
            identity_error = str(error)
            results[name] = dict(status='FAIL', error=identity_error, seconds=0, commands=[])
            continue
        if not args.fixture and name not in PROVIDER_FREE_CASES:
            results[name] = dict(status='NEEDS_DEV_BUILD', reason='needs dev build of offline test support: set SQUAD_E2E_FIXTURE to mock_openrouter', seconds=0, commands=[])
            print(f'{name:32} NEEDS_DEV_BUILD', flush=True)
            continue
        with tempfile.TemporaryDirectory(prefix='squad-cli-e2e-') as root:
            scenario = {'provider_failure': 'auth-401', 'interrupt': 'stream-barrier', 'catalog_proof': 'proof-cheap', 'catalog_free': 'ping-free', 'failover': 'attack-fallback', 'network_policy': 'ping-free', 'quota_output': 'ping-free', 'environment_effects': 'patch-five-failover', 'environment_debate': 'patch-five-failover', 'environment_plan': 'patch-five-failover'}.get(name, 'happy')
            try:
                with (fixture(args.fixture, scenario, record=name in {'send_resume_export', 'mode_tournament', 'catalog_proof', 'quota_output', 'network_policy', 'environment_effects', 'environment_debate', 'environment_plan', 'judge_fallback', 'environment_cache', 'environment_log', 'cost_admission', 'question_review', 'ping_review', 'contest_receipt', 'plan_question_scope'}) if args.fixture else nullcontext({})) as env:
                    room = Room(args.binary, Path(root), env, artifact)
                    commands = room.commands
                    CASES[name](room)
                    artifact.verify()
                results[name] = dict(status='PASS')
            except Exception as error:
                if isinstance(error, IdentityError):
                    identity_error = str(error)
                results[name] = dict(status='FAIL', error=str(error) or traceback.format_exc(), traceback=traceback.format_exc())
        results[name].update(seconds=round(time.monotonic() - start, 3), commands=commands, observations=room.observations if commands else {})
        print(f'{name:32} {results[name]["status"]}', flush=True)
        if results[name]['status'] == 'FAIL':
            print(results[name]['error'][:3000], file=sys.stderr, flush=True)
    try:
        artifact.verify()
    except IdentityError as error:
        identity_error = str(error)
    try:
        validate_manifest(manifest, artifact.identity, inventory.derive(),
                          json.loads((inventory.HERE / 'coverage.json').read_text()), inventory.NOT_APPLICABLE)
    except (AssertionError, OSError, KeyError) as error:
        identity_error = str(error)
    if identity_error:
        for result in results.values():
            if result['status'] == 'PASS':
                result.update(status='FAIL', error='run invalidated: ' + identity_error)
    features = []
    for row in registry:
        test = coverage.get(row['id']) if row['area'] == 'cli' else None
        status = 'DELEGATED' if row['area'] != 'cli' else 'GAP'
        reason = exclusions.get(row['id'])
        if reason:
            status = 'NOT_APPLICABLE'
        if test:
            status = results.get(test, {}).get('status', 'NOT_RUN')
            if status == 'NEEDS_DEV_BUILD':
                reason = results[test]['reason']
        features.append(dict(row, test=test, status=status, reason=reason))
    print('\nFEATURE ID | OWNER | RESULT')
    for row in features:
        print(f'{row["id"]} | {row["area"]} | {row["status"]}')
    counts = {status: sum(row['status'] == status for row in features) for status in ('PASS', 'FAIL', 'GAP', 'NOT_RUN', 'DELEGATED', 'NOT_APPLICABLE', 'NEEDS_DEV_BUILD')}
    report = dict(artifact.identity, identity=dict(artifact.identity), scope='cli',
                  manifest=manifest, manifestPath=str(manifest_path),
                  headlessDriverSha256=headless_hash, runValid=identity_error is None,
                  binarySelector='SQUAD_BIN' if os.environ.get('SQUAD_BIN') else 'argument',
                  fixture=args.fixture, fixtureIdentity=manifest['contract']['fixture'],
                  counts=counts, tests=results, features=features, identityError=identity_error)
    output.write_text(json.dumps(report, indent=2) + '\n')
    print(f'JSON results: {output}')
    print('Feature counts: ' + json.dumps(counts, sort_keys=True))
    failed = any(r['status'] in ('FAIL', 'NEEDS_DEV_BUILD') for r in results.values())
    gaps = any(r['area'] == 'cli' and r['status'] == 'GAP' for r in features)
    artifact.close()
    return int(failed or gaps or identity_error is not None)


if __name__ == '__main__':
    sys.exit(main())
