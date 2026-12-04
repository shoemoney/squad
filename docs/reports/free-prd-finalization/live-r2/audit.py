"""Offline inspection of retained wire bodies and app databases; no network/key."""
import pathlib,json,sqlite3,datetime
ROOT=pathlib.Path(__file__).resolve().parent
requests=[json.loads(s) for s in (ROOT/'requests.jsonl').read_text().splitlines() if s]
attempts=[];repairs=[];states=[];cost=0
for p in (ROOT/'state/home').rglob('squad.db'):
 db=sqlite3.connect(f'file:{p}?mode=ro',uri=True);db.row_factory=sqlite3.Row
 attempts += [dict(r) for r in db.execute('select a.*, w.kind, w.status as work_status, w.error_json as latest_work_error from attempts a left join work w on w.work_id=a.work_id')]
 repairs += [dict(r) for r in db.execute('select * from mode_repairs')]
 states += [dict(r) for r in db.execute('select contest_id,kind,state_json from contests')]
 cost += sum(r[0] or 0 for r in db.execute('select spent_micros from spend_daily'))
 db.close()
byid={r['provider_request_id']:r for r in attempts if r['provider_request_id']}
rows=[]
for r in requests:
 stem=f"{r['number']:03}";wire=ROOT/'wire'/f'{stem}.response.bin';ids=[];usage=[];finishes=[]
 if wire.exists():
  raw=wire.read_bytes()
  try:chunks=[json.loads(raw)]
  except (ValueError,UnicodeDecodeError):
   chunks=[]
   for line in raw.decode('utf8',errors='replace').splitlines():
    if line.startswith('data: '):
     try:chunks.append(json.loads(line[6:]))
     except ValueError:pass
  for chunk in chunks:
   if chunk.get('id') and chunk['id'] not in ids:ids.append(chunk['id'])
   if chunk.get('usage'):usage.append(chunk['usage'])
   for choice in chunk.get('choices',[]):
    if choice.get('finish_reason') and choice['finish_reason'] not in finishes:finishes.append(choice['finish_reason'])
 linked=next((byid[i] for i in ids if i in byid),None)
 row=dict(r,providerIds=ids,finishReasons=finishes,usage=usage)
 if linked:
  row['attempt']=linked
  row['repairForThisReply']=[q for q in repairs if q['work_id']==linked['work_id'] and q['attempt']==linked['attempt']+1]
  if linked['kind']=='bass_ackwards_prd.finalize':
   db=sqlite3.connect(f'file:{next((ROOT/"state/home").rglob("squad.db"))}?mode=ro',uri=True)
   m=db.execute('select body from bass_ackwards_prd_records where contest_id=? and record_key=?',(linked['contest_id'],'work:'+linked['work_id'])).fetchone()
   if m: row['frozenMaterial']=json.loads(m[0])
   db.close()
 meta=ROOT/'wire'/f'{stem}.meta.json'
 if meta.exists():row['transport']=json.loads(meta.read_text())
 rows.append(row)
result={'forwardedFreeCompletions':len(requests),'durableAttempts':len(attempts),'spentMicros':cost,'states':states,'requests':rows,'modeRepairs':repairs,'errorScope':'latest_work_error is per work, not per attempt; repair records preserve specific earlier rejection diagnostics'}
(ROOT/'audit.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'forwardedFreeCompletions':len(requests),'durableAttempts':len(attempts),'spentMicros':cost,'states':[(s['kind'],json.loads(s['state_json'])['state']) for s in states],'finalize':[(r['number'],r.get('finishReasons'),r.get('attempt',{}).get('work_status')) for r in rows if r.get('attempt',{}).get('kind')=='bass_ackwards_prd.finalize']},indent=2))
