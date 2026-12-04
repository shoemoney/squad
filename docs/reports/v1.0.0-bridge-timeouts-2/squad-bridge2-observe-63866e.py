import json,sqlite3,subprocess,time
from pathlib import Path
root=Path('/var/tmp/squad-bridge2-evidence-63866e')
pid=int(subprocess.check_output(['systemctl','--user','show','squad-bridge2-63866e','-p','MainPID','--value']))
assert pid>0
def descendants(parent):
 try:
  for child in Path(f'/proc/{parent}/task/{parent}/children').read_text().split():
   yield child
   yield from descendants(child)
 except OSError: pass
queries={
 'work':"SELECT kind,status,attempt,json_extract(error_json,'$.code'),json_extract(error_json,'$.text'),count(*) FROM work GROUP BY 1,2,3,4,5 ORDER BY 1,2,3,4,5",
 'contests':"SELECT kind,json_extract(state_json,'$.state'),count(*) FROM contests GROUP BY 1,2",
 'plan_pool':"SELECT count(*),coalesce(sum(amount_micros),0) FROM reservations WHERE reservation_id LIKE 'plan:%'",
 'admission_starts':"SELECT state,count(*) FROM admission_starts GROUP BY state",
 'finals':"SELECT count(*) FROM events WHERE kind='message.final'",
}
last={}
while Path(f'/proc/{pid}').exists():
 for child in descendants(pid):
  proc=Path(f'/proc/{child}')
  try:
   exe=(proc/'exe').readlink()
   if '/bridge2-check/debug/deps/' not in str(exe): continue
   args=(proc/'cmdline').read_bytes().split(b'\0')
   if b'--exact' not in args:continue
   name=args[1].decode()
   paths=set()
   for fd in (proc/'fd').iterdir():
    try:
     path=fd.readlink()
     if path.name in ('squad.db','room.sqlite') and path.is_absolute():paths.add(path)
    except OSError:pass
  except (OSError,IndexError):continue
  for path in paths:
   try:
    with sqlite3.connect(path.as_uri()+'?mode=ro',uri=True,timeout=0) as db:
     state={}
     for label,query in queries.items():
      try:state[label]=db.execute(query).fetchall()
      except sqlite3.Error:pass
   except sqlite3.Error:continue
   if not state or last.get((name,path))==state:continue
   last[name,path]=state
   with (root/'observations.jsonl').open('a') as f:
    f.write(json.dumps(dict(test=name,db=str(path),at=time.time(),**state))+'\n')
 time.sleep(0.5)
