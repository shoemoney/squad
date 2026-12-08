"""Supplied-binary quota and first-run decisions; no native test substitution."""
import datetime
import http.client
import json
import re
import sqlite3
import time
from decimal import Decimal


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


def start_quota_contest(r, cap="200", paid_reply=False):
    isolated(r)
    # Concrete free aliases with priced counterparts in the same catalog.
    r.env = {k:v for k,v in r.env.items() if not k.startswith('SQUAD_MODEL_')}
    r.env.update(SQUAD_MODEL_MEMBER0='fixture/member0:free',
                 SQUAD_MODEL_MEMBER1='fixture/member1:free',
                 SQUAD_MODEL_MEMBER2='fixture/member2:free',
                 SQUAD_JUDGE_MODEL='fixture/judge:free', SQUAD_JUDGE_FALLBACKS='',
                 SQUAD_DAILY_MAX_USD=cap)
    if paid_reply:
        r.env['SQUAD_MODEL_MEMBER3'] = 'fixture/member3'
    r.launch()
    r.wait('wizard.start')
    r.send('c', label='chat')
    if paid_reply:
        r.command('@member3 Hold this paid fixture reply open')
        visible(r, 'PAID_REPLY_STARTED')
    r.command('@member0 @member1 @member2 $decide Select service\n--\nBuild\nBuy')


def start_quota_pause(r):
    start_quota_contest(r)
    text = visible(r, 'Account free quota exhausted', 'completed work is saved', 'Resets',
                   'squad -r', '> Enter: wait', '[q] Quit')
    refusal = provider(r)
    reset = refusal['reset_ms']
    local = datetime.datetime.fromtimestamp(reset/1000).astimezone()
    assert local.strftime('%Y-%m-%d %H:%M:%S') in text
    assert local.strftime('%z')[:3]+':'+local.strftime('%z')[3:] in text
    assert sum(status == 429 for _,status in refusal['requests']) == 1
    assert all(model.endswith(':free') for model,_ in refusal['requests'])
    return refusal


def quota_lifecycle(r):
    refusal = start_quota_pause(r)
    reset = refusal['reset_ms']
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
    r.send('p', label='try-review-before-a-job-is-held')
    visible(r, 'Paid review is available for eligible held contests')
    assert not query(r, QUOTES)
    unpaid(r, refusal)
    r.send('Escape', label='stay-on-temporary-pause')
    visible(r, 'Account free quota exhausted', '> Enter: wait')
    unpaid(r, refusal)
    r.send('Enter', label='default-wait-without-paid-approval')
    exited(r)
    unpaid(r, refusal)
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
    (r.out/'quota-proof.json').write_text(json.dumps(dict(reset_ms=reset, accepted_work=accepted, before=refusal, after=after, price_class='free', spent_micros=0), indent=2))


APPROVALS = """
    SELECT json_extract(payload,'$.text') FROM events
    WHERE json_extract(payload,'$.code')='FREE_QUOTA_PAID_APPROVED'
"""
QUOTES = """
    SELECT map_json FROM contest_private_maps
    WHERE scope_key LIKE 'quota.paid.quote:%' ORDER BY rowid
"""


def unpaid(r, refusal):
    assert provider(r)['requests'] == refusal['requests'], 'Provider work started before paid approval'
    assert not query(r, APPROVALS), 'Paid approval was recorded without consent'
    assert all(not json.loads(row[0])['used'] for row in query(r, QUOTES))


def start_held_contest(r, cap="200"):
    start_quota_contest(r, cap)
    visible(r, 'Free work saved and held', 'Work saved and waiting', '[p] Request a paid quote')
    refusal = provider(r)
    assert sum(status == 429 for _, status in refusal['requests']) == 3, refusal
    assert all(model.endswith(':free') for model, _ in refusal['requests']), refusal
    return refusal


ROSTER = 'SELECT nick,resolved_slug,pricing_json FROM models ORDER BY nick'


def review_quote(r, refusal):
    roster = query(r, ROSTER)
    assert all(slug.endswith(':free') for _, slug, _ in roster)
    before = query(r, QUOTES)
    r.send('p', label='review-paid-without-approval')
    text = visible(r, 'Paid continuation quote', 'Press c to accept', '[c] Run this contest at its displayed quote')
    r.wait(lambda _: len(query(r, QUOTES)) > len(before))
    new_quotes = [json.loads(row[0]) for row in query(r, QUOTES) if row not in before]
    assert len(new_quotes) == 1, new_quotes
    quote = new_quotes[0]
    amount = re.search(r'up to \$(\d+\.\d+)', text)
    assert amount, text
    shown_micros = Decimal(amount[1]) * 1_000_000
    quantum = 10 ** (6 - len(amount[1].split('.')[1]))
    assert 0 < quote['amountMicros'] <= shown_micros < quote['amountMicros'] + quantum, quote
    for model in quote['mapping'].values():
        assert model in text, text
    unpaid(r, refusal)
    assert query(r, ROSTER) == roster
    return quote, amount[1]



def reopen_held_quote(r, refusal, amount):
    r.launch(resume=True)
    full_quote = 'Paid continuation quote: up to $'+amount
    r.wait(lambda _: ('Free work saved and held' in screen(r) and full_quote in screen(r))
           or 'Paid approval is disabled.' in screen(r))
    text = screen(r)
    size = (r.w, r.h)
    if 'Paid approval is disabled.' in text:
        needed = re.search(r'Window too small: needs (\d+)×(\d+)', text)
        assert needed, text
        size = (int(needed[1]), int(needed[2]))
        r.send('c', label='confirm-with-clipped-reopened-quote')
        visible(r, 'Paid quote paused', 'Paid approval is disabled')
        unpaid(r, refusal)
        r.tm('resize-window', '-t', 'review', '-x', str(size[0]), '-y', str(size[1]))
    visible(r, 'Free work saved and held', full_quote)
    unpaid(r, refusal)
    return size


def quota_help_and_approval(r):
    refusal = start_held_contest(r)
    r.send('c', label='confirm-before-any-quote')
    assert 'Paid continuation quote' not in visible(r, '[p] Request a paid quote', 'Free work saved and held')
    assert not query(r, QUOTES)
    unpaid(r, refusal)
    earlier, _ = review_quote(r, refusal)
    reviewed, amount = review_quote(r, refusal)
    assert reviewed['quoteId'] != earlier['quoteId']

    def help_open(state):
        help_state = state.get('help') or {}
        return help_state.get('topic') == help_state.get('origin') == 'free-quota'

    for close in ('Escape', 'F1'):
        r.send('F1', label='open-quota-help')
        r.wait(help_open)
        visible(r, 'What can I do here?', 'Account free quota exhausted')
        r.send('c', label='confirm-key-while-help-open')
        r.wait(help_open)
        unpaid(r, refusal)
        r.send(close, label='return-from-quota-help')
        r.wait(lambda state: not state.get('help'))
        visible(r, 'Paid continuation quote: up to $'+amount, '[c] Run this contest at its displayed quote')

    r.send('Enter', label='stay-without-approving-quote')
    visible(r, '> Enter: Stay', 'Paid continuation quote: up to $'+amount)
    unpaid(r, refusal)
    r.send('Escape', label='return-to-room-without-approving-quote')
    room = visible(r, 'Input · To squad', 'Automatic free-quota retry is held')
    assert 'Free work saved and held' not in room
    assert not (r.out/'exit-code').exists(), 'Esc exited the saved room'
    unpaid(r, refusal)
    r.send('C-c', label='quit-to-reopen-held-job')
    exited(r)
    quote_width, quote_height = reopen_held_quote(r, refusal, amount)

    r.tm('resize-window', '-t', 'review', '-x', '80', '-y', '12')
    visible(r, 'Paid quote paused', 'Paid approval is disabled')
    r.send('c', label='confirm-with-hidden-quote')
    visible(r, 'Paid quote paused', 'Paid approval is disabled')
    unpaid(r, refusal)
    r.tm('resize-window', '-t', 'review', '-x', str(quote_width), '-y', str(quote_height))
    visible(r, 'Paid continuation quote: up to $'+amount, '[c] Run this contest at its displayed quote')

    r.send('c', label='accept-exact-displayed-quote')
    outcome = r.wait(lambda state: state.get('id') == 'decision.ready' and not state.get('saving')
                     and bool(query(r, APPROVALS)), 35)
    assert outcome.get('outcome', '').startswith('Complete'), outcome
    visible(r, 'Complete')
    used_ids = [quote['quoteId'] for (raw,) in query(r, QUOTES)
                if (quote := json.loads(raw))['used']]
    assert used_ids == [reviewed['quoteId']], used_ids
    approvals = query(r, APPROVALS)
    assert len(approvals) == 1 and 'approved: up to $'+amount in approvals[0][0], approvals
    after = provider(r)['requests']
    before = refusal['requests']
    assert after[:len(before)] == before
    assert after[len(before):] == [[reviewed['mapping']['fixture/judge:free'], 200]], after
    (r.out/'paid-approval-proof.json').write_text(json.dumps(dict(
        displayed_amount_usd=amount, reviewed_quote=reviewed, used_quote_ids=used_ids,
        requests_before=before, requests_after=after), indent=2))


def quota_exit(r, key):
    refusal = start_held_contest(r)
    _, amount = review_quote(r, refusal)
    before = query(r, QUOTES)
    accepted_sql = "SELECT work_id,completed_event_seq FROM work WHERE status='completed' ORDER BY work_id"
    accepted = query(r, accepted_sql)
    assert accepted, 'Quota pause should have completed scores to preserve'

    r.send(key, label='exit-without-paid-approval')
    exited(r)
    unpaid(r, refusal)
    assert query(r, QUOTES) == before
    assert query(r, accepted_sql) == accepted
    reopen_held_quote(r, refusal, amount)
    assert query(r, accepted_sql) == accepted
    r.send('C-c', label='finish-reopened-held-session')
    exited(r)
    unpaid(r, refusal)


def quota_cap_refusal(r, cap='0'):
    refusal = start_held_contest(r, cap)
    roster = query(r, ROSTER)
    quote, amount = review_quote(r, refusal)
    if Decimal(cap) > 0:
        assert quote['unitMicros'] <= Decimal(cap)*1_000_000 < quote['amountMicros']
    r.send('c', label='refuse-full-quote-over-cap')
    visible(r, 'Free work saved and held', f'${Decimal(cap):.2f} is left of this session limit')
    assert '[c] Run this contest' not in screen(r)
    assert query(r, ROSTER) == roster
    unpaid(r, refusal)
    r.send('q', label='leave-refused-paid-quote')
    exited(r)
    unpaid(r, refusal)


def quota_paid_unknown(r):
    refusal = start_held_contest(r)
    review_quote(r, refusal)
    r.send('c', label='approve-before-ambiguous-provider-failure')
    visible(r, 'Provider outcome unknown', 'billable', timeout=35)
    assert len(query(r, APPROVALS)) == 1
    expected = refusal['requests'] + [['fixture/judge', 200]]
    assert provider(r)['requests'] == expected
    r.send('C-c', label='quit-after-unknown-outcome')
    exited(r)
    r.launch(resume=True)
    visible(r, 'Provider outcome unknown', 'billable')
    deadline = time.monotonic() + 3
    while time.monotonic() < deadline:
        assert provider(r)['requests'] == expected, 'Ambiguous paid request was resent'
        time.sleep(.1)


def quota_held_active_cancel(r, key, temporary=False):
    start_quota_contest(r, paid_reply=True)
    title = 'Account free quota exhausted' if temporary else 'Free work saved and held'
    visible(r, title)
    r.wait(lambda _: any(marker in screen(r).lower() for marker in
                         ('cancel active work', 'enter/q: cancel work')), 10)
    active = query(r, "SELECT work_id FROM work WHERE target='member3' AND status='running'")
    assert len(active) == 1, active
    before = provider(r)['requests']
    assert sum(model == 'fixture/member3' for model, _ in before) == 1
    assert sum(status == 429 for _, status in before) == (1 if temporary else 3)
    if key in ('transcript-q', '/models'):
        r.send('Escape', label='back-from-held-panel')
        r.wait(lambda _: title not in screen(r))
        assert query(r, "SELECT work_id FROM work WHERE target='member3' AND status='running'") == active
        if key == 'transcript-q':
            r.send('F6', label='focus-transcript')
            r.wait(lambda state: not state['focus_input'])
            r.send('q', label='quit-from-transcript')
        else:
            r.command('/models')
    else:
        r.send(key, label='cancel-paid-reply-from-quota-panel')
    r.wait(lambda _: active[0] in query(r, "SELECT work_id FROM work WHERE status='cancelled'"))
    if temporary:
        visible(r, title, 'Cost unknown', 'billable')
    else:
        visible(r, 'Cost unknown', 'billable')
    cancelled = query(r, "SELECT json_extract(payload,'$.workId'),json_extract(payload,'$.usage') "
                         "FROM events WHERE kind='usage.record' AND json_extract(payload,'$.outcome')='cancelled'")
    assert (active[0][0], None) in cancelled, cancelled
    assert not (r.out/'exit-code').exists()
    assert provider(r)['requests'] == before
    assert not query(r, APPROVALS)
    if key == '/models':
        r.send('C-u', label='clear-retained-model-command')
    r.send('C-c', label='quit-after-cancellation')
    exited(r)
    assert provider(r)['requests'] == before


def paid_exit_roster(r):
    isolated(r)
    r.env = {k: v for k, v in r.env.items() if not k.startswith('SQUAD_MODEL_')}
    r.env.update(SQUAD_MODEL_MEMBER0='fixture/member0:free',
                 SQUAD_MODEL_MEMBER3='fixture/member3',
                 SQUAD_DAILY_MAX_USD='200')


def quota_quit_before_running(r):
    paid_exit_roster(r)
    r.launch()
    r.wait('wizard.start')
    r.send('c', label='chat')
    r.send(text='@member3 Cancel this paid submission immediately', label='compose-paid-work')
    before = provider(r)['requests']
    r.tm('send-keys', '-t', 'review', 'Enter', 'F6', 'q')
    visible(r, 'Cancelling work')
    r.wait(lambda state: state.get('awaiting_ack') is False
           and query(r, "SELECT status FROM work WHERE target='member3'") == [('cancelled',)])
    assert not (r.out/'exit-code').exists()
    after = provider(r)['requests']
    assert after == before or after == before + [['fixture/member3', 200]], after
    r.send('C-c', label='quit-after-immediate-cancellation')
    exited(r)
    assert provider(r)['requests'] == after


def paid_exit_unknown(r):
    return query(r, """
        SELECT w.status, json_extract(e.payload,'$.outcome'),
               json_extract(e.payload,'$.providerMetadata.resultUnknown')
        FROM work w JOIN events e ON json_extract(e.payload,'$.workId')=w.work_id
        WHERE w.target='member3' AND e.kind='usage.record'
          AND json_extract(e.payload,'$.outcome')='cancelled'
    """)


def quota_interrupted_paid_exit(r, method):
    import fcntl
    import os
    import pty
    import signal
    import struct
    import subprocess
    import termios

    paid_exit_roster(r)
    master, slave = pty.openpty()
    try:
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', r.h, r.w, 0, 0))
        command = [str(r.binary), '--env-file', '/dev/null', '--data-dir',
                   str(r.state_dir/'data'), '--no-ping']
        child = subprocess.Popen(command, stdin=slave, stdout=slave, stderr=slave,
                                 cwd=r.results, env=r.env, start_new_session=True)
    finally:
        os.close(slave)
    try:
        os.set_blocking(master, False)
        raw = bytearray()

        def received(marker):
            try:
                raw.extend(os.read(master, 65536))
            except BlockingIOError:
                pass
            return marker in raw

        r.wait('wizard.start')
        os.write(master, b'c')
        r.wait(lambda state: state.get('focus_input'))
        os.write(master, b'@member3 Disconnect during this paid reply\r')
        r.wait(lambda _: received(b'PAID_REPLY_STARTED'))
        before = provider(r)['requests']
        assert before == [['fixture/member3', 200]], before
        if method == 'sigterm':
            child.send_signal(signal.SIGTERM)
            assert child.wait(timeout=6) == 143
        else:
            os.close(master)
            master = None
            assert child.wait(timeout=6) == 129
        assert paid_exit_unknown(r) == [('cancelled', 'cancelled', 1)], paid_exit_unknown(r)
        r.launch(resume=True)
        text = visible(r, 'Cost unknown')
        if 'billable' not in text:
            r.send('F7', label='read-full-possible-charge-notice')
            visible(r, 'Cost unknown', 'billable')
            r.send('Escape', label='close-notices')
        time.sleep(1)
        assert provider(r)['requests'] == before
        assert paid_exit_unknown(r) == [('cancelled', 'cancelled', 1)]
        r.send('C-c', label='quit-reopened-room-without-resending')
        exited(r)
        assert provider(r)['requests'] == before
    finally:
        if master is not None:
            os.close(master)
        if child.poll() is None:
            child.kill()
            child.wait()


def quota_active_cancel(r, key):
    start_quota_contest(r)
    r.wait(lambda _: any(marker in screen(r).lower() for marker in
                         ('cancel active work', 'enter/q: cancel work')), 10)
    visible(r, 'Account free quota exhausted')
    r.shot('quota-pause-with-active-work')
    active = query(r, "SELECT work_id FROM work WHERE status='running' AND target='member0'")
    assert len(active) == 1, active
    before = provider(r)['requests']
    r.send(key, label='cancel-active-work-without-exiting')
    r.wait(lambda _: active[0] in query(r, "SELECT work_id FROM work WHERE status='cancelled'"))
    visible(r, 'Account free quota exhausted', 'Ctrl+C quit', timeout=10)
    assert not (r.out/'exit-code').exists()
    assert all(model.endswith(':free') for model, _ in provider(r)['requests'])
    assert not query(r, APPROVALS)
    assert any(model == 'fixture/member0:free' for model, _ in before)
    r.send('C-c', label='exit-after-active-cancellation')
    exited(r)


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
