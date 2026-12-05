"""Inspect retained database snapshots; never reads app credential files."""
from pathlib import Path
import json,sqlite3,datetime as D,hashlib,gzip,zlib,subprocess,re
root=Path(__file__).resolve().parent
final=root/'final-state'
snapshots=[];stages={};repairs=[];physical_count=0;legacy_count=0;used={}
def stamp(x):return D.datetime.fromisoformat(x.replace('Z','+00:00'))
for p in final.rglob('squad.db'):
    db=sqlite3.connect(p);db.row_factory=sqlite3.Row
    attempts=[dict(r) for r in db.execute('select a.*,w.kind from attempts a left join work w on a.work_id=w.work_id')]
    starts=[dict(r) for r in db.execute('select * from admission_starts where sent_at is not null')]
    linked={(r['generation_work_id'] or r['work_id'],r['generation_attempt'] or r['attempt']) for r in starts}
    unlinked=[r for r in attempts if (r['work_id'],r['attempt']) not in linked]
    physical_count+=len(starts);legacy_count+=len(unlinked)
    catalog={r['slug']:json.loads(r['pricing_json']) for r in db.execute('select * from catalog')}
    for a in attempts:
        used[a['model']]=catalog.get(a['model'])
        k=a.get('kind') or 'setup/readiness'
        g=stages.setdefault(k,{'logical_attempts':0,'first':a['started_at'],'last':a['ended_at'],'failed_transport':0})
        g['logical_attempts']+=1;g['first']=min(g['first'],a['started_at']);g['last']=max(g['last'] or '',a['ended_at'] or '');g['failed_transport']+=a['outcome']=='failed'
    for table in ['mode_repairs','judge_repairs']:
        repairs.append({'database':str(p.relative_to(root)),'table':table,'rows':[dict(r) for r in db.execute('select * from '+table)]})
    snapshots.append({'path':str(p.relative_to(root)),'quick_check':db.execute('pragma quick_check').fetchone()[0],
        'logical_attempts':attempts,'physical_sends':starts,'unlinked_attempts':len(unlinked),
        'spend':[dict(r) for r in db.execute('select * from spend_daily')],
        'contests':[dict(r) for r in db.execute('select contest_id,kind,active,state_json from contests')]})
    db.close()
for g in stages.values():
    if g['last']:g['request_interval_seconds']=round((stamp(g['last'])-stamp(g['first'])).total_seconds(),3)
result={'databases':snapshots,'physical_main_requests':physical_count,'legacy_main_requests':legacy_count,
    'total_main_requests':physical_count+legacy_count,'wrong_binary_requests':4,
    'total_job_model_requests':physical_count+legacy_count+4,'main_catalog_prices':used,'stages':stages}
for name,obj in [('final-audit.json',result),('retained-repairs.json',repairs)]:
    text=json.dumps(obj,indent=2);assert ('sk-'+'or-') not in text;(root/name).write_text(text)
actions=[json.loads(l) for l in (root/'actions.jsonl').read_text().splitlines()]
help=[r for r in actions if r['kind']=='help-check']
(root/'help-matrix.json').write_text(json.dumps(help,indent=2))
print(json.dumps({'main_requests':result['total_main_requests'],'job_requests':result['total_job_model_requests'],
    'help_surfaces':len(help),'help_checks':sum(len(h['results']) for h in help),'repairs':sum(len(x['rows']) for x in repairs)},indent=2))
