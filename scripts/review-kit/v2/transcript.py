"""Exact UTF-8 body fixture; unique fixed-size records, no user material."""
import hashlib, json, sqlite3
from contextlib import closing
from pathlib import Path

def persist(path):
    body=b"".join((f"SCROLL-{i:05d} "+("x"*50)+"\n").encode() for i in range(1024))
    assert len(body)==65536
    with closing(sqlite3.connect(path)) as db:
        db.execute("CREATE TABLE transcript_fixture(body BLOB NOT NULL CHECK(length(body)=65536))")
        db.execute("INSERT INTO transcript_fixture VALUES (?)",(body,))
        db.commit()
    return dict(bytes=len(body), sha256=hashlib.sha256(body).hexdigest(),markers=1024)

if __name__=="__main__":
    import sys
    print(json.dumps(persist(sys.argv[1])))


def squad_session(binary, data_dir, environment, cwd):
    """Seed through the real CLI, then replace canonical fixture event bodies.

    Exactly 65,536 bytes across visible user/assistant event bodies; projection
    rows are updated alongside canonical events. No private data is imported.
    """
    import subprocess
    command=[str(binary),"--env-file","/dev/null","--data-dir",str(data_dir),"send","@member0 seed"]
    completed=subprocess.run(command,env=environment,cwd=cwd,capture_output=True,text=True,timeout=20)
    if completed.returncode: raise RuntimeError("Could not seed Squad session; exit "+str(completed.returncode))
    databases=list(Path(data_dir).glob("sessions/*/squad.db"))
    assert len(databases)==1, databases
    body=b"".join((f"SCROLL-{i:05d} "+("x"*50)+"\n").encode() for i in range(1024))
    with closing(sqlite3.connect(databases[0])) as db:
        rows=list(db.execute("SELECT seq,kind,payload FROM events WHERE kind IN ('user.message','message.final') ORDER BY seq"))
        assert len(rows)==2, [(r[0],r[1]) for r in rows]
        for (seq,kind,raw),text in zip(rows,[body[:64].decode(),body[64:].decode()]):
            payload=json.loads(raw)
            if kind=='user.message': payload.update(body=text,text='@member0 '+text)
            else: payload['content']=text
            db.execute("UPDATE events SET payload=? WHERE seq=?",(json.dumps(payload),seq))
            db.execute("UPDATE history SET content=? WHERE event_seq=?",(text,seq))
        db.commit()
        count=sum(len((json.loads(raw)['body'] if kind=='user.message' else json.loads(raw)['content']).encode()) for kind,raw in db.execute("SELECT kind,payload FROM events WHERE kind IN ('user.message','message.final')"))
        assert count==65536,count
        assert db.execute('PRAGMA integrity_check').fetchone()[0]=='ok'
    return dict(session=databases[0].parent.name,visible_source_bytes=count,markers=1024,sha256=hashlib.sha256(body).hexdigest())
