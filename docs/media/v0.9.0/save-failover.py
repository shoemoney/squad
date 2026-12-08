#!/usr/bin/python3
"""Keep only offline fixture failover notices from this capture's private database."""
import json,sqlite3,sys
from pathlib import Path
rows=[]
for p in Path(sys.argv[1]).rglob('*.db'):
 db=sqlite3.connect(f'file:{p}?mode=ro',uri=True)
 if not db.execute("SELECT 1 FROM sqlite_master WHERE name='events'").fetchone():continue
 for (payload,) in db.execute("SELECT payload FROM events WHERE payload LIKE '%MODEL_FAILOVER%'"):
  value=json.loads(payload)
  if value.get('code')=='MODEL_FAILOVER':rows.append(value)
assert rows,'No model failover occurred'
Path(sys.argv[2]).write_text(json.dumps(rows,indent=2)+'\n')
