"""Observable contracts with mutation checks in test_runner.py."""
import json
import re


def json_error(records, code):
    errors = [r for r in records if r.get('type') == 'error']
    assert errors and errors[-1]['error']['code'] == code, (code, errors)
    assert errors[-1]['error'].get('message'), errors[-1]
    return errors[-1]


def doctor_check(text, label, expected):
    lines = [line for line in text.splitlines() if line.startswith(label + ':')]
    assert lines and any(expected in line for line in lines), (label, expected, lines)


def completed_message(db, text, request_id=None):
    messages = [(event, json.loads(payload)) for event, payload in db.execute("SELECT id,payload FROM events WHERE kind='user.message'")
                if json.loads(payload).get('text') == text]
    assert len(messages) == 1, messages
    event, payload = messages[0]
    if request_id:
        assert event == request_id
    work = db.execute("SELECT work_id,status,error_json FROM work WHERE kind='reply' AND target='member0' AND trigger_event_id=?", (event,)).fetchall()
    assert len(work) == 1 and work[0][1:] == ('completed', None), work
    replies = [json.loads(p) for p, in db.execute("SELECT payload FROM events WHERE kind='message.final'")]
    matching = [p for p in replies if p.get('workId') == work[0][0] and p.get('triggerEventId') == event]
    assert len(matching) == 1 and matching[0].get('content') == 'SOURCE_fixture/member0', matching
    return event


def quiet_send(output, db, text):
    assert output.stdout == '' and output.stderr == '', (output.stdout, output.stderr)
    return completed_message(db, text)


def deferred_ack(records, db, text):
    assert len(records) == 1 and records[0].get('type') == 'ack', records
    ack = records[0]
    assert ack.get('eventIds') and ack.get('cursor') and ack.get('requestId'), ack
    saved = db.execute("SELECT payload FROM events WHERE id=? AND kind='user.message'", (ack['requestId'],)).fetchone()
    assert saved and json.loads(saved[0])['text'] == text, saved
    work = db.execute("SELECT status,attempt FROM work WHERE trigger_event_id=? AND kind='reply'", (ack['requestId'],)).fetchall()
    assert work == [('queued', 0)], work
    return ack['requestId']


def bus_log(rows, request_id, body, include_bodies):
    assert rows and all(isinstance(r.get('timestamp_ms'), int) and isinstance(r.get('fields'), dict) for r in rows)
    assert any(r['kind'] == 'request' and r['fields'].get('request_id') == request_id for r in rows), rows
    commits = [r for r in rows if r['kind'] == 'commit']
    assert commits and any(r['fields'].get('event_id') == request_id for r in commits), commits
    assert all(r['fields'].get('seq', 0) > 0 and r['fields'].get('commit_size', 0) > 0 for r in commits)
    assert any(r['kind'] == 'mailbox' and 'executor' in r['fields'] for r in rows)
    bodies = [r for r in rows if r['kind'] == 'body']
    if include_bodies:
        assert any(r['fields'].get('text') == body for r in bodies), bodies
        assert any(r['fields'].get('text') == 'SOURCE_fixture/member0' for r in bodies), bodies
    else:
        assert not bodies and body not in json.dumps(rows), rows
