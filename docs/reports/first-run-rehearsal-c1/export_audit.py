"""Export selected runtime evidence without reading credential/config files."""
from pathlib import Path
import sqlite3,json,datetime
ROOT=Path(__file__).resolve().parent
SCRATCH=Path('/home/shoemoney/.t3/scratch/first-run-rehearsal-c1')
def save(p,obj):
    text=json.dumps(obj,indent=2)
    assert ('sk-'+'or-') not in text
    p.write_text(text)
for name in ['A-80x24','B-80x24']:
    reports=[]
    for p in (SCRATCH/name).rglob('squad.db'):
        db=sqlite3.connect(f'file:{p}?mode=ro',uri=True)
        db.row_factory=sqlite3.Row
        attempts=[dict(r) for r in db.execute('''select a.work_id,a.attempt,a.target,a.model,a.started_at,a.ended_at,
            a.outcome,a.reported_cost_micros,a.unresolved,a.usage_json,w.kind,w.contest_id,w.error_json
            from attempts a left join work w on w.work_id=a.work_id order by a.started_at''')]
        events=[dict(r) for r in db.execute("select seq,kind,payload,created_at from events where kind not in ('budget.state','work.state') order by seq")]
        groups={}
        for row in attempts:
            kind=row['kind'] or 'setup/readiness'
            g=groups.setdefault(kind,{'requests':0,'first':row['started_at'],'last':None,'cost_micros':0,'failed':0})
            g['requests']+=1
            g['last']=max(g['last'] or '',row['ended_at'] or '')
            g['cost_micros']+=row['reported_cost_micros'] or 0
            g['failed']+=row['outcome']=='failed'
        for g in groups.values():
            if g['last']:g['request_interval_seconds']=round((datetime.datetime.fromisoformat(g['last'])-datetime.datetime.fromisoformat(g['first'])).total_seconds(),3)
        reports.append({'database':str(p.relative_to(SCRATCH/name)),'quick_check':db.execute('pragma quick_check').fetchone()[0],
            'spend':[dict(r) for r in db.execute('select * from spend_daily')],'attempts':attempts,'groups':groups,'events':events})
        db.close()
    save(ROOT/name/'runtime-audit.json',reports)
print('selected runtime evidence exported')
