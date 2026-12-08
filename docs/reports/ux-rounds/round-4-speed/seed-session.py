"""Extend a completed disposable offline profile session to 500 displayed messages."""
import json, sqlite3, sys, uuid
from pathlib import Path
root = Path(sys.argv[1])
path = next(root.glob('sessions/*/squad.db'))
db = sqlite3.connect(path)
db.row_factory = sqlite3.Row
row = dict(db.execute("SELECT * FROM events WHERE kind='user.message' LIMIT 1").fetchone())
db.execute("DELETE FROM events WHERE json_extract(payload,'$.body') LIKE 'Historical message %'")
count = db.execute("SELECT COUNT(*) FROM events WHERE kind IN ('user.message','message.final')").fetchone()[0]
seq = db.execute('SELECT max(seq) FROM events').fetchone()[0]
for n in range(500-count):
    seq += 1
    event = str(uuid.UUID(int=(uuid.uuid4().int & ~(15 << 76)) | (7 << 76)))
    row.update(seq=seq, id=event, correlation_id=event, causation_id=None,
               commit_start_seq=seq, commit_index=0, commit_size=1)
    payload = json.loads(row['payload'])
    payload.update(messageId=event, body=f'Historical message {n}: **evidence** and 世界. '*20)
    payload['text'] = payload['body']
    row['payload'] = json.dumps(payload)
    db.execute('INSERT INTO events ('+','.join(row)+') VALUES ('+','.join('?' for _ in row)+')', list(row.values()))
db.execute('UPDATE room_meta SET next_event_seq=?', (seq+1,))
db.commit()
displayed = db.execute("SELECT COUNT(*) FROM events WHERE kind IN ('user.message','message.final')").fetchone()[0]
integrity = db.execute('PRAGMA integrity_check').fetchone()[0]
assert displayed == 500, displayed
assert integrity == 'ok', integrity
print('displayed_messages', displayed)
print('integrity', integrity)
db.close()
