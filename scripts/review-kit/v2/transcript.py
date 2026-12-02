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
