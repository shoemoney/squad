"""Supplied-binary quota and first-run decisions; no native test substitution."""
import datetime
import http.client
import json
import re
import sqlite3
import time


def isolated(r):
    for name in ('NO_COLOR', 'COLORTERM', 'SQUAD_THEME', 'COLORFGBG'):
        r.env.pop(name, None)


def screen(r):
    return r.tm('capture-pane', '-p', '-t', 'review')


def visible(r, *words, timeout=20):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        text = screen(r)
        if all(word in text for word in words):
            r.shot('visible-decision')
            return text
        time.sleep(.03)
    raise AssertionError('Missing visible decision: '+repr(words)+'\n'+screen(r))


def exited(r, code=0):
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        if (r.out/'exit-code').exists():
            assert (r.out/'exit-code').read_text() == str(code), 'Unexpected decision exit code'
            assert (r.out/'stty-before').read_text() == (r.out/'stty-after').read_text()
            return
        time.sleep(.03)
    raise AssertionError('Decision did not exit and restore terminal')


def provider(r):
    connection = http.client.HTTPConnection('127.0.0.1', r.fixture.port, timeout=5)
    connection.request('GET', '/fixture/quota')
    response = connection.getresponse()
    assert response.status == 200
    value = json.loads(response.read())
    connection.close()
    return value


def query(r, sql):
    databases = list((r.state_dir/'data').glob('sessions/*/squad.db'))
    assert len(databases) == 1, 'Quota action created or lost a session'
    with sqlite3.connect(databases[0]) as db:
        return db.execute(sql).fetchall()


def quota_lifecycle(r, cap_refusal=False):
    isolated(r)
    # Concrete free aliases with priced counterparts in the same catalog.
    r.env = {k:v for k,v in r.env.items() if not k.startswith('SQUAD_MODEL_')}
    r.env.update(SQUAD_MODEL_MEMBER0='fixture/member0:free',
                 SQUAD_MODEL_MEMBER1='fixture/member1:free',
                 SQUAD_MODEL_MEMBER2='fixture/member2:free',
                 SQUAD_JUDGE_MODEL='fixture/judge:free', SQUAD_JUDGE_FALLBACKS='',
                 SQUAD_DAILY_MAX_USD='0' if cap_refusal else '200')
    r.launch()
    r.wait('wizard.start')
    r.send('c', label='chat')
    r.command('@member0 @member1 @member2 $decide Select service\n--\nBuild\nBuy')
    text = visible(r, 'Account free quota exhausted', 'completed work is saved', 'Resets',
                   'squad -r', '> Enter: wait', '[p] Review paid', '[q] Quit')
    refusal = provider(r)
    reset = refusal['reset_ms']
    local = datetime.datetime.fromtimestamp(reset/1000).astimezone()
    assert local.strftime('%Y-%m-%d %H:%M:%S') in text
    assert local.strftime('%z')[:3]+':'+local.strftime('%z')[3:] in text
    assert sum(status == 429 for _,status in refusal['requests']) == 1
    assert all(model.endswith(':free') for model,_ in refusal['requests'])
    accepted_sql = "SELECT work_id,completed_event_seq FROM work WHERE status='completed' ORDER BY work_id"
    accepted = query(r, accepted_sql)
    assert accepted and query(r, "SELECT count(*) FROM work WHERE kind='decide.score' AND status='completed'")[0][0] == 3
    roster = query(r, 'SELECT nick,resolved_slug,pricing_json FROM models ORDER BY nick')
    assert all(json.loads(prices).get('prompt') == '0' for _,_,prices in roster)
    # q is a real exit; restart before reset must retain the pause and its work.
    r.send('q', label='quit-keep-session')
    exited(r)
    assert query(r, accepted_sql) == accepted
    r.launch(resume=True)
    visible(r, 'Account free quota exhausted', 'squad -r')
    assert query(r, accepted_sql) == accepted
    assert provider(r)['requests'] == refusal['requests'], 'Restart retried before reset'
    r.send('p', label='request-quote-only')
    quoted = visible(r, 'Paid continuation quote', 'Press c to accept', 'Enter to wait')
    amount = re.search(r'up to \$(\d+\.\d+)', quoted)
    assert amount and float(amount[1]) > 0, 'No numeric paid quote'
    assert query(r, 'SELECT nick,resolved_slug,pricing_json FROM models ORDER BY nick') == roster, 'Quote changed chosen free price class'
    assert provider(r)['requests'] == refusal['requests'], 'Reviewing quote started provider work'
    assert not query(r, "SELECT seq FROM events WHERE json_extract(payload,'$.code')='FREE_QUOTA_PAID_APPROVED'")
    if cap_refusal:
        r.send('c', label='explicit-paid-choice-refused-by-zero-cap')
        visible(r, 'Paid continuation quote', "left of today's $0.00 limit.")
        assert not query(r, "SELECT seq FROM events WHERE json_extract(payload,'$.code')='FREE_QUOTA_PAID_APPROVED'")
        assert provider(r)['requests'] == refusal['requests'], 'Cap refusal started paid work'
        assert query(r, 'SELECT nick,resolved_slug,pricing_json FROM models ORDER BY nick') == roster
        r.send('q', label='leave-refused-paid-quote')
        exited(r)
        return
    r.send('Enter', label='default-wait-without-paid-approval')
    exited(r)
    assert provider(r)['requests'] == refusal['requests'], 'Default Enter spent money'
    assert query(r, accepted_sql) == accepted
    # Let the actual wall-clock reset elapse; never edit the saved database.
    deadline = time.monotonic() + 20
    while time.time()*1000 <= reset:
        assert time.monotonic() < deadline, 'Fixture reset did not elapse'
        time.sleep(.05)
    r.launch(resume=True)
    result = r.settled()
    assert result.get('outcome', '').startswith('Complete'), result
    assert all(row in query(r, accepted_sql) for row in accepted), 'Resume repeated accepted work'
    after = provider(r)
    assert len(after['requests']) == len(refusal['requests']) + 1, 'Resume repeated calls or double charged'
    assert after['requests'][-1][1] == 200
    assert all(model.endswith(':free') for model,_ in after['requests']), 'Resume changed price class'
    assert query(r, 'SELECT nick,resolved_slug,pricing_json FROM models ORDER BY nick') == roster
    assert query(r, 'SELECT coalesce(sum(spent_micros),0),coalesce(sum(reserved_micros),0),coalesce(sum(unknown_calls),0) FROM spend_daily') == [(0,0,0)]
    assert query(r, 'PRAGMA integrity_check') == [('ok',)]
    assert list(r.results.glob('*.md')), 'Resumed work did not save a report'
    (r.out/'quota-proof.json').write_text(json.dumps(dict(reset_ms=reset, quote_usd=amount[1], accepted_work=accepted, before=refusal, after=after, price_class='free', spent_micros=0), indent=2))


def destination(r):
    isolated(r)
    # A directory is deterministically invalid even for a privileged runner.
    original = r.home/'review.settings'
    original.mkdir()
    r.launch()
    r.wait('setup.destination')
    visible(r, 'Choose where to keep setup', 'regular settings file', 'session only',
            'writable settings file', 'Exit setup')
    r.send('p', label='choose-explicit-save-file')
    visible(r, 'Choose a writable settings file', 'Enter: use this path', 'Esc: destination choices')
    chosen = r.home/'chosen.settings'
    r.send(text=str(chosen), label='type-owned-destination')
    r.send('Enter', label='accept-destination')
    r.wait('setup.key')
    visible(r, 'chosen.settings')
    assert not chosen.exists(), 'Choosing destination saved before consent'
    r.send('C-c', label='exit-before-saving')
    exited(r, 130)
    r.launch()
    r.wait('setup.destination')
    r.send('q', label='exit-destination-decision')
    exited(r)
    assert original.is_dir() and not chosen.exists()


def unavailable(r):
    isolated(r)
    def blocked_scan():
        r.launch()
        r.wait('setup.key')
        r.send(text='fixture-key', label='synthetic-credential')
        r.send('Enter', label='validate-synthetic-credential')
        # Scan approval is explicit if this account requires it.
        r.wait(lambda s:s.get('id') in ('setup.consent', 'setup.unavailable'), 35)
        if r.state().get('id') == 'setup.consent':
            r.send('Enter', label='approve-free-scan')
        r.wait('setup.unavailable', 35)
        visible(r, 'No usable models right now', 'daily', 'local',
                'Save my key and try again later', 'Choose paid models', 'Quit without saving')
        assert not (r.home/'review.settings').exists()
    blocked_scan()
    r.send('q', label='quit-unavailable-without-saving')
    exited(r)
    assert not (r.home/'review.settings').exists()
    blocked_scan()
    r.send('p', label='review-paid-consent')
    r.wait('setup.consent')
    visible(r, 'paid', '$')
    assert not (r.home/'review.settings').exists(), 'Paid consent saved without permission'
    r.send('C-c', label='decline-paid-and-exit')
    r.wait('setup.quit')
    r.send('q', label='confirm-exit-paid-consent')
    exited(r, 130)
    blocked_scan()
    r.send('Enter', label='save-key-and-try-later')
    exited(r)
    assert (r.home/'review.settings').is_file(), 'Try-later did not save to the advertised destination'
