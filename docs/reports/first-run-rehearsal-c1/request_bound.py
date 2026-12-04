"""Conservative all-provider-HTTP bound from ledger + source call limits.

Three fresh setup/opens, B restart and post-reset A resume: and one startup retry: at most 33 metadata
GETs (three key checks, three public catalogs, nine resolver catalogs * 3 tries).
An ended executable attempt missing cost can perform one immediate receipt GET
and one per five-second accounting tick. Include three boundary/shutdown slots.
Startup probes impute known zero from the frozen free catalog and need no GET.
"""
from pathlib import Path
import sqlite3,json,datetime,math,time,subprocess,sys
ROOT=Path(__file__).resolve().parent
SCRATCH=Path('/home/shoemoney/.t3/scratch/first-run-rehearsal-c1')
def stamp(s):return datetime.datetime.fromisoformat(s.replace('Z','+00:00'))
def bound():
    count=0;receipts=[]
    now=datetime.datetime.now(datetime.timezone.utc)
    for p in SCRATCH.rglob('squad.db'):
        db=sqlite3.connect(f'file:{p}?mode=ro',uri=True,timeout=.2)
        count+=db.execute('select count(*) from attempts').fetchone()[0]
        ended={};known={}
        for created,raw in db.execute("select created_at,payload from events where kind='usage.record' order by seq"):
            row=json.loads(raw);ident=(row.get('workId'),row.get('attempt'))
            usage=row.get('usage') or {}
            if row.get('endedAt') and row.get('providerRequestId') and usage.get('costUsd') is None:
                ended.setdefault(ident,stamp(row['endedAt']))
            if usage.get('costUsd') is not None:known.setdefault(ident,stamp(created))
        for ident,start in ended.items():
            finish=known.get(ident,now)
            seconds=max(0.,(finish-start).total_seconds())
            receipts.append({'work_id':ident[0],'attempt':ident[1],
                'settled':ident in known,'unknown_cost_seconds':round(seconds,3),
                'receipt_GET_upper_bound':math.ceil(seconds/5)+3})
        db.close()
    receipt_bound=sum(r['receipt_GET_upper_bound'] for r in receipts)
    return {'calculated_utc':now.isoformat(),'model_requests':count,'metadata_GET_upper_bound':33,
        'metadata_GET_normal_path':15,'receipt_GET_upper_bound':receipt_bound,
        'delayed_receipts':receipts,'all_provider_HTTP_upper_bound':count+33+receipt_bound,
        'guard_stop_upper_bound':190,'hard_cap':200}
if __name__=='__main__':
    while True:
        result=bound()
        (ROOT/'request-bound.json').write_text(json.dumps(result,indent=2))
        if '--watch' not in sys.argv:print(json.dumps(result,indent=2));break
        if result['all_provider_HTTP_upper_bound']>=190:
            subprocess.run(['tmux','-L','first-run-c1-A-80x24','send-keys','-t','run','C-c'])
            (ROOT/'request-bound-guard-stop.json').write_text(json.dumps(result,indent=2))
            break
        time.sleep(.25)
