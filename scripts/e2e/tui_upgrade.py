"""Exercise the durable migration notice in the supplied candidate's PTY."""
import base64
from contextlib import closing
import http.client
import json
from pathlib import Path
import re
import sqlite3

from tui_quota_setup import exited, screen, visible

ROOT = Path(__file__).resolve().parents[2]
TITLE = 'Saved data upgraded'


def no_dispatch(r):
    with closing(http.client.HTTPConnection('127.0.0.1', r.fixture.port, timeout=5)) as request:
        request.request('GET', '/fixture/traffic')
        response = request.getresponse()
        assert response.status == 200
        assert json.load(response)['chat'] == []


def body(text):
    return [row[1:-1].strip() for row in text.splitlines() if row.startswith('│')]


def upgrade_notice(r):
    r.launch()
    r.wait('wizard.start')
    r.send('C-c', label='close-empty-room')
    exited(r)
    database = next((r.state_dir/'data/sessions').glob('*/squad.db'))
    # Replace the empty fixture room with the historical schema. The candidate
    # itself runs migration 28 and creates the recovery copy and pending record.
    with closing(sqlite3.connect(database)) as db:
        session_schema, = db.execute("SELECT sql FROM sqlite_schema WHERE name='session_meta'").fetchone()
        session_meta = db.execute('SELECT * FROM session_meta').fetchone()
    database.unlink()
    for suffix in ("-wal", "-shm"):
        database.with_name(database.name + suffix).unlink(missing_ok=True)
    with sqlite3.connect(database) as db:
        for migration in sorted((ROOT/'crates/squad-store/migrations').glob('*.sql')):
            if int(migration.name[:4]) <= 27:
                db.executescript(migration.read_text())
        db.execute("INSERT INTO room_meta VALUES ('main',27,1,1,1,NULL)")
        db.execute(session_schema)
        db.execute('INSERT INTO session_meta VALUES (' + ','.join('?' for _ in session_meta) + ')',
                   session_meta)
        db.execute('PRAGMA user_version=27')
    r.env['SSH_TTY'] = '/dev/pts/fixture'  # deterministic OSC 52 fallback
    r.launch(resume=True, startup_text=TITLE)
    text = visible(r, TITLE, 'version 27 to 28', '> selected 1. Continue (recommended)')
    with sqlite3.connect(database) as db:
        (raw_path,) = db.execute('SELECT recovery_path FROM upgrade_notice_pending').fetchone()
    recovery = Path(raw_path.decode())
    assert recovery.is_file()
    with sqlite3.connect(recovery) as db:
        assert db.execute('PRAGMA user_version').fetchone() == (27,)
    assert str(recovery) in ''.join(body(text)), text
    no_dispatch(r)

    r.send('Down', label='select-rollback')
    visible(r, '> selected 2. Show how to go back')
    r.send('Enter', label='open-rollback')
    visible(r, '1. Close every Squad process', 'Back to choices')
    r.tm('resize-window', '-t', 'review', '-x', str(r.w), '-y', '12')
    visible(r, 'Home: top')
    lines = body(screen(r))[:8]
    for _ in range(40):
        old = body(screen(r))[:8]
        r.send('Down', label='read-next-rollback-line')
        new = body(screen(r))[:8]
        if new == old:
            break
        assert new[:-1] == old[1:], (old, new)
        lines.append(new[-1])
    rendered = ' '.join(' '.join(lines).split())
    expected = re.search(r'^1\. Close every Squad process.*?restored session\.',
                         (ROOT/'docs/data-compatibility.md').read_text(), re.M | re.S)
    assert expected and ' '.join(expected[0].split()) in rendered, rendered
    r.send('Home', label='rollback-top')
    visible(r, '1. Close every Squad process')
    r.send('Escape', label='return-to-upgrade-choices')
    visible(r, '> selected 2. Show how to go back')
    r.tm('resize-window', '-t', 'review', '-x', str(r.w), '-y', str(r.h))
    r.wait(lambda _: screen(r).splitlines()[-1].startswith('└')
           and len(screen(r).splitlines()) == r.h)
    r.send('Down', label='select-copy')
    visible(r, '> selected 3. Copy the recovery path')
    r.send('Enter', label='copy-recovery-path')
    visible(r, 'Copy requested; clipboard delivery is not confirmed.')
    payload = base64.b64encode(raw_path).decode()
    r.wait(lambda _: any('52;c;'+payload in cast.read_text() for cast in r.out.glob('segment-*.cast')), 5)
    with sqlite3.connect(database) as db:
        assert db.execute('SELECT count(*) FROM upgrade_notice_pending').fetchone() == (1,)
    no_dispatch(r)
    r.send('Escape', label='leave-with-notice-pending')
    exited(r)
    r.launch(resume=True, startup_text=TITLE)
    visible(r, TITLE, '> selected 1. Continue (recommended)')
    r.send('Enter', label='acknowledge-upgrade')
    visible(r, 'SQUAD /')
    with sqlite3.connect(database) as db:
        assert db.execute('SELECT count(*) FROM upgrade_notice_pending').fetchone() == (0,)
    no_dispatch(r)
    r.send('C-c', label='exit-upgraded-room')
    exited(r)
    r.launch(resume=True)
    assert TITLE not in screen(r)
    no_dispatch(r)
