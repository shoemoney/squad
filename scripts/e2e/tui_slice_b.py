"""Slice B: press the n–z contextual hint keys in owned offline PTYs.

The JSON mapping is deliberately separate from the generated shared inventory.
Every case runs at both release geometries. Captures and durable evidence stay
in the caller's output directory, never in the repository.
"""
import json
from pathlib import Path
import re
import sqlite3
import time

import journeys
from harness import Run, cost_key

HERE = Path(__file__).resolve().parent
MAPPING = HERE / 'tui_slice_b.json'


def screen(r):
    return r.tm('capture-pane', '-p', '-t', 'review')


def visible(r, predicate, timeout=8):
    def matches(_):
        text = screen(r)
        return predicate(text) if callable(predicate) else predicate in text
    r.wait(matches, timeout)
    return screen(r)


def help_key(r, topic=None, key='F1'):
    r.send(key, label='context-help')
    r.wait(lambda s: bool(s.get('help')) or s.get('help_open'))
    if topic:
        assert r.state()['help']['origin'] == topic, r.state()
    visible(r, 'What can I do here?')
    r.send('Escape', label='return-from-help')
    r.wait(lambda s: not s.get('help') and not s.get('help_open'))


def chat(r):
    journeys.ready(r)
    r.send('c', label='chat')
    r.wait('room.ready')


def db(r):
    return sqlite3.connect(next((r.state_dir/'data').glob('sessions/*/squad.db')))


def count(r, kind):
    with db(r) as conn:
        return conn.execute('SELECT count(*) FROM events WHERE kind=?', (kind,)).fetchone()[0]


def durable(r, kind, minimum=1):
    r.wait(lambda _: count(r, kind) >= minimum, 30)


def typeahead(r):
    chat(r)
    r.send(text='/', label='completion-prefix')
    visible(r, '/set')
    before = r.tm('capture-pane', '-p', '-e', '-t', 'review')
    r.send('Down', label='completion-next')
    r.wait(lambda _: r.tm('capture-pane', '-p', '-e', '-t', 'review') != before)
    selected = r.tm('capture-pane', '-p', '-e', '-t', 'review')
    r.send('Up', label='completion-previous')
    r.wait(lambda _: r.tm('capture-pane', '-p', '-e', '-t', 'review') != selected)
    r.send('Tab', label='complete-selected')
    r.wait(lambda s: s.get('input_length', 0) > 1)
    assert r.state()['input_length'] > 1
    r.send('C-u', label='clear-completion')
    r.send(text='/th', label='theme-prefix')
    visible(r, '/theme')
    r.send('Down', label='select-before-enter')
    r.send('Up', label='restore-before-enter')
    r.send('Enter', label='enter-accepts-completion')
    r.wait(lambda s: s.get('input_length', 0) > 3)
    assert r.state()['id'] == 'room.ready', 'Completion submitted a command'
    r.send('C-u', label='clear-before-escape')
    r.send(text='/th', label='prefix-before-escape')
    visible(r, '/theme')
    r.send('Escape', label='dismiss-completions')
    r.send('F1', label='verify-completion-dismissed')
    r.wait(lambda s: bool(s.get('help')))
    assert r.state()['help']['origin'] == 'composer', r.state()
    r.send('Escape', label='close-composer-help')
    assert r.state()['input_length'] == 3
    r.send('C-u', label='clear-draft')


def participants(r):
    chat(r)
    r.send('F8', label='open-model-details')
    r.wait('models.details')
    visible(r, 'member0')
    before = screen(r)
    r.send('Down', label='next-member')
    visible(r, lambda t: t != before and 'member1' in t)
    after = screen(r)
    r.send('Up', label='previous-member')
    visible(r, lambda t: t != after and 'member0' in t)
    r.send('F8', label='close-model-details')
    r.wait('room.ready')
    visible(r, lambda t: 'Model details' not in t)


def quit_cancel(r):
    chat(r)
    r.send(text='retained draft', label='unsaved-draft')
    for key in ('n', 'Escape'):
        r.send('C-c', label='quit-choices')
        r.wait('quit.confirmation')
        visible(r, 'Keep editing')
        r.send(key, label='retain-draft')
        r.wait('room.ready')
        assert r.state()['input_length'] == len('retained draft')
        visible(r, 'retained draft')
    r.send('C-u', label='clear-retained-draft')
    r.command('/who'); r.wait('details.status'); r.send('Escape', label='dismiss-who')


def exit_surface(r, kind):
    chat(r)
    if kind == 'theme':
        r.command('/theme'); r.wait('theme.picker'); visible(r, 'Theme')
    elif kind == 'small':
        r.tm('resize-window', '-t', 'review', '-x', '79', '-y', '23')
        r.wait('terminal.small'); visible(r, '80')
    else:
        r.command('@all $tournament Design a synthetic bounded queue')
        s = r.settled(); assert s.get('outcome', '').startswith('Complete'), s
        r.send('v', label='read-result'); r.wait('reader.ready')
        visible(r, 'SOURCE_')
        assert any(p.stat().st_size for p in r.results.glob('*.md'))
    r.send('C-c', label='exit-from-'+kind)
    r.wait(lambda _: (r.out/'exit-code').exists())
    assert (r.out/'exit-code').read_text() == '0'


def scan(r, choice):
    r.launch(); r.wait('setup.key')
    r.send(text='fixture-key', label='synthetic-credential')
    r.send('Enter', label='validate-synthetic-credential'); r.wait('setup.consent')
    visible(r, 'paid')
    help_key(r, 'scan-approval', '?')
    for key in ('Escape', 'q'):
        r.send(key, label='back-to-key')
        r.wait('setup.key')
        assert not (r.home/'review.settings').exists(), 'Back saved settings'
        r.send('Enter', label='revalidate-retained-key'); r.wait('setup.consent')
    r.send(choice, label='approved-scan' if choice == 'a' else 'free-scan')
    r.wait('setup.picker', 40)
    visible(r, 'FREE')
    with sqlite3.connect(r.state_dir/'data/model-ping.db') as conn:
        models = [v[0] for v in conn.execute('SELECT model FROM model_ping')]
    assert models, 'Scan persisted no model checks'
    paid = [m for m in models if not m.endswith(':free') and m != 'openrouter/free']
    assert bool(paid) == (choice == 'a'), models
    (r.out/'scan-proof.json').write_text(json.dumps({'choice': choice, 'models': models}, indent=2))


def paging(r, mode):
    r.env['COLORFGBG'] = '15;0'
    chat(r)
    # A durable ordinary message supplies scrollable history without changing
    # the mode's bounded input grammar (Rank item counts, Trace quote limits).
    from tui import MATERIAL
    context = '\n'.join(f'SLICE-B-{i:03d}: bounded queue acceptance condition.' for i in range(90))
    r.tm('set-buffer', '@member0 '+context)
    r.tm('paste-buffer', '-p', '-r', '-t', 'review')
    r.wait(lambda s: s.get('input_length', 0) > 3000)
    r.send('Enter', label='seed-scrollable-history')
    durable(r, 'message.final')
    material = MATERIAL[mode]
    if mode == 'trace':
        material = ('SLICE-B-TWO-CLAIMS: What are the retention periods?\n--\n'
                    'Records are retained for thirty days. Backups are retained for seven days.')
    r.tm('set-buffer', '@all $'+mode+' '+material)
    r.tm('paste-buffer', '-p', '-r', '-t', 'review')
    r.wait(lambda s: s.get('input_length', 0) > 10)
    r.send('Enter', label='start-'+mode)
    def done(s):
        if s.get('id') == 'cost.confirmation':
            control=cost_key(r.tm('capture-pane','-p','-t','review'))
            if control and not s.get('awaiting_ack'):r.tm('send-keys','-t','review',control)
        text = screen(r)
        if mode == 'readback' and '[Enter]' in text and s.get('id') == 'contest.running':
            r.tm('send-keys', '-t', 'review', 'Enter')
        return s.get('id') == 'decision.ready' and not s.get('saving')
    r.wait(done, 60)
    assert r.state().get('outcome', '').startswith('Complete'), r.state()
    assert any(p.stat().st_size for p in r.results.glob('*.md'))
    r.send('Escape', label='leave-result-menu')
    if r.state().get('focus_input', True):
        r.send('F6', label='focus-transcript')
    focus_topic(r, mode)
    r.send('End', label='live-before-mode-page')
    before = screen(r)
    r.send('PPage', label='mode-page-up')
    up = visible(r, lambda t: t != before)
    r.send('NPage', label='mode-page-down')
    visible(r, lambda t: t != up)
    # Keep a durable integrity receipt along with rendered before/after frames.
    with db(r) as conn:
        assert conn.execute('PRAGMA integrity_check').fetchone() == ('ok',)
    if mode in ('probe', 'survey'):
        focus_topic(r, mode+'report')
        r.send('PPage', label='make-room-for-report-page-down')
        up = screen(r); r.send('NPage', label='report-page-down')
        visible(r, lambda t: t != up)
    if mode == 'probe':
        # Reports is a reference topic for these same shared transcript controls,
        # not a second report viewer. Exercise search on the actual report card.
        r.send('C-f', label='search-report-transcript')
        r.send(text='SLICE-B-', label='report-search-term')
        visible(r, lambda t: bool(re.search(r'Find:.*[0-9]+/[0-9]+', t)))
        r.send('Escape', label='close-report-search')
    if mode == 'trace':
        r.send('F9', label='select-trace-claim')
        visible(r, 'Trace [C1]')
        focus_topic(r, 'traceclaim')
        before = screen(r)
        r.send('F9', label='next-trace-claim')
        visible(r, 'Trace [C2]')
        assert screen(r) != before
        r.send('F9', label='trace-claim-wrap')
        visible(r, 'Trace [C1]')


def focus_topic(r, wanted):
    if r.state().get('focus_input', False):
        r.send('F6', label='focus-before-topic')
    for _ in range(24):
        r.send('F1', label='inspect-focused-topic')
        r.wait(lambda s: bool(s.get('help')))
        topic = r.state()['help']['origin']
        visible(r, 'What can I do here?')
        r.send('Escape', label='return-to-focused-card')
        if topic == wanted:
            return
        r.send('Up', label='find-'+wanted)
    raise AssertionError('Cannot focus '+wanted+'; last topic '+topic)


def search(r):
    chat(r)
    r.command('@member0 SLICE-B-SEARCH SLICE-B-SEARCH SLICE-B-SEARCH')
    durable(r, 'message.final')
    r.send('C-f', label='search-reports')
    r.wait(lambda s: s.get('surface') == 'search')
    r.send(text='SLICE-B-SEARCH', label='literal-query')
    visible(r, '1/3')
    r.send('Down', label='next-match'); visible(r, '2/3')
    r.send('Up', label='previous-match'); visible(r, '1/3')
    r.send('Escape', label='close-search')




def verdict(r):
    r.env['COLORFGBG'] = '15;0'
    chat(r)
    r.command('@member0 @member1 $debate Should a small team use SQLite? @judge')
    result = r.settled()
    assert result.get('outcome', '').startswith('Complete'), result
    durable(r, 'verdict')
    r.send('Escape', label='leave-debate-menu')
    if r.state()['id'] == 'wizard.start':
        r.send('Escape', label='debate-room')
    if r.state()['focus_input']:
        r.send('F6', label='focus-verdict')
    focus_topic(r, 'verdict')
    before = screen(r)
    r.send('F7', label='expand-verdict')
    visible(r, lambda t: t != before)
    expanded = screen(r)
    r.send('F7', label='collapse-verdict')
    visible(r, lambda t: t != expanded)

def readiness(r, exit_key=False):
    # A private, valid cached negative check is the admission precondition.
    # The action under test still goes through the binary's real request path.
    import hashlib
    data = r.state_dir/'data'; data.mkdir(exist_ok=True)
    version = 'catalog-1-proof-1-ballot-1'
    provider = r.env['OPENROUTER_BASE_URL']+':'+hashlib.sha256(
        ('Bearer '+r.env['OPENROUTER_API_KEY']).encode()).hexdigest()+':'+version
    with sqlite3.connect(data/'model-ping.db') as conn:
        conn.execute('CREATE TABLE model_ping (provider TEXT, model TEXT, checked_at INTEGER, response TEXT, PRIMARY KEY(provider,model)) STRICT')
        for i in range(4):
            now = int(time.time())
            check = dict(status='not_ready', reason='Synthetic cached schema failure',
                         catalog_version=version, checked_at=now)
            conn.execute('INSERT INTO model_ping VALUES (?,?,?,?)',
                         (provider, 'fixture/member'+str(i), now, json.dumps(check)))
    chat(r)
    command = '@all $tournament Design a synthetic bounded queue'
    r.command(command)
    visible(r, 'Not ready for contests')
    help_key(r, 'contest-readiness')
    before = screen(r)
    r.send('Down', label='readiness-next'); visible(r, lambda t: t != before)
    after = screen(r)
    r.send('Up', label='readiness-previous'); visible(r, lambda t: t != after)
    r.send('Escape', label='cancel-contest-request')
    visible(r, lambda t: 'Not ready for contests' not in t)
    with db(r) as conn:
        assert conn.execute('SELECT count(*) FROM contests').fetchone()[0] == 0
    r.command(command); visible(r, 'Not ready for contests')
    if exit_key:
        r.send('C-c', label='readiness-exit')
        r.wait(lambda _: (r.out/'exit-code').exists())
    else:
        r.send('Down', label='run-anyway'); r.send('Down', label='select-cancel')
        r.send('Enter', label='choose-cancel')
        visible(r, lambda t: 'Not ready for contests' not in t)
        with db(r) as conn:
            assert conn.execute('SELECT count(*) FROM contests').fetchone()[0] == 0


def pick(r):
    chat(r)
    r.command('@all $debate Should a small team use SQLite?')
    visible(r, 'CHOOSE YOUR DEBATE BROS')
    help_key(r, 'pick')
    visible(r, 'CHOOSE YOUR DEBATE BROS')


def retry(r):
    chat(r)
    r.command('@member0 Synthetic ordinary reply that fails')
    durable(r, 'work.state')
    r.wait(lambda s: bool(s.get('error')), 35)
    r.fixture.restart('happy')
    r.command('@member1 Synthetic healthy sibling')
    durable(r, 'message.final')
    r.send('F6', label='focus-failed-replies')
    r.send('Up', label='select-latest-reply')
    before = screen(r)
    r.send('Up', label='previous-reply'); visible(r, lambda t: t != before)
    after = screen(r)
    r.send('Down', label='next-reply'); visible(r, lambda t: t != after)
    # Find the retryable failed work item using the rendered action notice.
    def retry_hint(text):
        return any(line.lstrip().startswith('[ ]') and 't Retry' in line for line in text.splitlines())
    for _ in range(8):
        if retry_hint(screen(r)):
            break
        r.send('Up', label='find-failed-reply')
    visible(r, retry_hint)
    with db(r) as conn:
        starts = conn.execute('SELECT count(*) FROM admission_starts WHERE sent_at IS NOT NULL').fetchone()
    r.send('t', label='retry-failed-reply')
    r.wait('cost.confirmation')
    visible(r, lambda t: 'Upper bound: $' in t and 'Y approves this exact quote' in t)
    with db(r) as conn:
        assert conn.execute('SELECT count(*) FROM admission_starts WHERE sent_at IS NOT NULL').fetchone() == starts
    r.send('Y', label='approve-reviewed-retry')
    durable(r, 'message.final', 2)
    with db(r) as conn:
        assert conn.execute('SELECT count(*) FROM superseded').fetchone()[0] > 0
    visible(r, 'SOURCE_fixture/member0')


def stop(r):
    chat(r)
    r.command('@member0 Synthetic reply to stop')
    visible(r, 'FIRST_TOKEN')
    r.send('F6', label='focus-running-reply')
    r.send('Up', label='select-running-reply')
    r.send('x', label='stop-focused-reply')
    assert 'Stop — only for running replies' not in screen(r), (
        'TUI-B001: Up/Down select only durable records; the streaming reply '
        'is absent, so the advertised x action cannot target it')
    def stopped(_):
        with db(r) as conn:
            return conn.execute("SELECT count(*) FROM work WHERE status='cancelled'").fetchone()[0] > 0
    r.wait(stopped, 8)
    visible(r, lambda t: 'cancel' in t.lower() or 'stopped' in t.lower())


def copy(r):
    r.env['SSH_TTY']='/synthetic/e2e'
    chat(r)
    r.command('@member0 SLICE-B-COPY')
    durable(r, 'message.final')
    r.send('F6', label='focus-copy-source')
    r.send('Up', label='select-copy-source')
    r.send('C-y', label='copy-focused-reply')
    visible(r, 'Copy requested')
    import base64
    def copied(_):
        output = ''.join(json.loads(line)[2] for path in r.out.glob('segment-*.cast')
                         for line in path.read_text().splitlines()[1:])
        payloads = re.findall(r'\x1b\]52;c;([^\x07]+)\x07', output)
        return any(base64.b64decode(value).decode().strip() == 'SOURCE_fixture/member0'
                   for value in payloads)
    r.wait(copied, 5)
    (r.out/'copy-proof.json').write_text(json.dumps({'osc52_text': 'SOURCE_fixture/member0'}))


def details(r):
    chat(r)
    r.command('@all $forecast Will the public status page ship by December 31, 2027?')
    r.settled(); r.send('Escape', label='leave-result-menu')
    if r.state().get('id') == 'wizard.start':
        r.send('c', label='open-room-for-status-details')
        r.wait('room.ready')
    origin = r.state()['id']
    # Terminal-background warnings are optional. Create a deterministic notice
    # through a real harmless control before opening its status details.
    r.send('C-z', label='prepare-status-notice')
    visible(r, 'Suspend is unavailable')
    r.send('F7', label='status-details')
    r.wait('details.status')
    help_key(r, 'status-details')
    for key, delta in (('Down', 1), ('Up', -1), ('NPage', 10), ('PPage', -10)):
        before = r.state()['status_scroll']
        old = screen(r)
        r.send(key, label='details-'+key)
        after = r.state()['status_scroll']
        assert after > before if delta > 0 else after < before, 'Details did not scroll'
        visible(r, lambda t: t != old)
    r.send('Escape', label='close-status-details'); r.wait(origin)
    visible(r, lambda t: 'Status details' not in t and 'Saved material' not in t)


def startup(r):
    # Startup predates the room telemetry; synchronize on its rendered markers.
    # Attach the recorder before releasing the owned shell's input barrier.
    import shlex
    import sys
    command = ['env', '-i', *[f'{k}={v}' for k, v in r.env.items()],
               str(r.binary), '--env-file', '/dev/null', '--data-dir',
               str(r.state_dir/'data'), '--ping']
    wrapper = r.state_dir/'startup.sh'
    wrapper.write_text('#!/bin/sh\nstty -g > '+shlex.quote(str(r.out/'stty-before'))+
                       '\nread task_start\n'+shlex.join(command)+
                       '\nkit_rc=$?\nstty -g > '+shlex.quote(str(r.out/'stty-after'))+
                       '\nprintf "%s" "$kit_rc" > '+shlex.quote(str(r.out/'exit-code'))+'\n')
    wrapper.chmod(0o700)
    r.tm('respawn-pane', '-k', '-t', 'review', str(wrapper))
    r.segments.attach('review', HERE.parent/'review-kit/record.py', sys.executable)
    r.tm('send-keys', '-t', 'review', 'Enter')
    visible(r, lambda t: 'Checking' in t or 'checking' in t, 15)
    r.send('F1', label='startup-help')
    visible(r, 'What can I do here?')
    r.send('Escape', label='startup-help-return')
    visible(r, lambda t: 'What can I do here?' not in t)
    r.send('C-c', label='startup-exit')
    r.wait(lambda _: (r.out/'exit-code').exists())


def patch(r, interrupt=False):
    chat(r)
    r.command('@all $tournament Design a synthetic bounded queue'); r.settled()
    r.send('Enter', label='attack-winning-plan'); r.settled()
    import hashlib
    saved_before = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in r.results.glob('*.md')}
    assert len(saved_before) >= 2
    r.fixture.restart('stream-barrier')
    r.send('p', label='patch-the-holes')
    state = r.wait(lambda s: s.get('patch_running') or
                   s.get('id') == 'decision.admission' and not s.get('awaiting_ack'))
    if not state.get('patch_running'):
        visible(r, lambda text: '[Y] Run this step' in text and 'at most $' in text)
        r.send('Y', label='approve-visible-patch-ceiling')
    r.wait(lambda s: s.get('patch_running', False), 20)
    help_key(r, 'patch_running')
    r.send('Enter', label='keep-waiting')
    visible(r, 'FIRST_TOKEN')
    assert not (r.out/'exit-code').exists()
    r.send('F1', label='still-patch-running'); r.wait(lambda s: bool(s.get('help')))
    assert r.state()['help']['origin'] == 'patch_running'
    r.send('Escape', label='close-patch-help')
    if interrupt:
        r.send('C-c', label='patch-interrupt')
    else:
        r.send('Escape', label='stop-patch')
    r.wait(lambda s: s.get('id') == 'decision.ready' and not s.get('saving'), 20)
    visible(r, 'Cancelled')
    with db(r) as conn:
        assert conn.execute("SELECT count(*) FROM work WHERE status='cancelled'").fetchone()[0] > 0
    assert all(hashlib.sha256((r.results/name).read_bytes()).hexdigest() == digest
               for name, digest in saved_before.items()), 'Stopping changed completed evidence'


def register(execute, binary, output, sizes):
    """One runner hook; explicit IDs also let sibling mapping formats coexist."""
    cases = {
        'typeahead': ('happy', typeahead, False),
        'participants': ('happy', participants, False),
        'quit-cancel': ('happy', quit_cancel, False),
        'scan-paid': ('wizard-paid', lambda r: scan(r, 'a'), True),
        'scan-free': ('wizard-paid', lambda r: scan(r, 'f'), True),
        'search': ('happy', search, False),
        'readiness': ('happy', readiness, False),
        'readiness-exit': ('happy', lambda r: readiness(r, True), False),
        'pick': ('happy', pick, False),
        'retry': ('server-500', retry, False),
        'copy': ('happy', copy, False),
        'stop': ('stream-barrier', stop, False),
        'details': ('happy', details, False),
        'verdict': ('happy', verdict, False),
        'startup': ('ping-timeout', startup, False),
        'patch': ('happy', patch, False),
        'patch-interrupt': ('happy', lambda r: patch(r, True), False),
    }
    for kind in ('theme', 'small', 'reader'):
        cases['exit-'+kind] = ('happy', lambda r, k=kind: exit_surface(r, k), False)
    for mode in ('negative_nancy', 'negotiate', 'probe', 'rank', 'readback', 'survey', 'tournament', 'trace', 'tune'):
        cases['paging-'+mode] = ('happy', lambda r, m=mode: paging(r, m), False)
    def owned_case(name, size, scenario, fn, setup):
        # Run's generic quit helper cancels setup's quit dialog. Choose its
        # explicit discard option and wait for the process receipt instead.
        r = Run(binary, output/(name+'-'+str(size[0])+'x'+str(size[1])), size, scenario, setup)
        try:
            fn(r)
            for attempt in range(3):
                if (r.out/'exit-code').exists():
                    break
                if r.state().get('quit'):
                    r.wait(lambda _: (r.out/'exit-code').exists(), 20)
                    break
                r.send('C-c', label='case-quit-'+str(attempt))
                if r.state().get('id') == 'setup.quit':
                    r.send('q', label='discard-synthetic-setup')
                elif r.state().get('id') == 'quit.confirmation':
                    r.send('y', label='discard-case-draft')
                if r.state().get('id') == 'contest.running':
                    r.wait(lambda s: s.get('id') != 'contest.running', 15)
            r.wait(lambda _: (r.out/'exit-code').exists(), 20)
            r.restore()
        except Exception:
            import traceback
            (r.out/'failure.txt').write_text(traceback.format_exc())
            raise
        finally:
            r.close()
    import hashlib
    (output/'slice-b-manifest.json').write_text(json.dumps({
        'module_sha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        'mapping_sha256': hashlib.sha256(MAPPING.read_bytes()).hexdigest(),
        'sizes': sizes,
    }, indent=2))
    mapping = json.loads(MAPPING.read_text())
    for size in sizes:
        for case, (scenario, fn, setup) in cases.items():
            name = 'slice-b-'+case
            ids = [key for key, value in mapping.items() if value == name]
            execute(name+'-'+str(size), ids,
                    lambda n=name, z=size, s=scenario, f=fn, u=setup: owned_case(n, z, s, f, u))
