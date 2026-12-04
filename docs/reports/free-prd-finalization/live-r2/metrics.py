"""Compare like-for-like durable attempt counts, separately from wire POST count."""
import pathlib,json,subprocess,sqlite3,datetime,collections
ROOT=pathlib.Path(__file__).resolve().parent
old=json.loads(subprocess.check_output(['git','show','origin/test/v1.0.0-first-run-rehearsal-c1:docs/reports/first-run-rehearsal-c1/A-80x24/runtime-audit.json']))[0]['attempts']
old=[a for a in old if a['started_at']<'2026-12-04T07:33:00']
p=next((ROOT/'state/home').rglob('squad.db'));db=sqlite3.connect(f'file:{p}?mode=ro',uri=True);db.row_factory=sqlite3.Row
new=[dict(r) for r in db.execute('select a.*,w.kind from attempts a left join work w on w.work_id=a.work_id')]
def stage(a):
 k=a['kind']
 if k is None:return 'Setup/readiness'
 if k=='reply':return 'Tournament' if a['contest_id'] else 'Patch'
 if k.startswith('judge.'):return 'Tournament'
 if k.startswith('blow_it_up.'):return 'Blow it up'
 if k.startswith('negative_nancy.'):return 'Nancy'
 if k.startswith('bass_ackwards_prd.'):return 'PRD'
 return k
def dt(s):return datetime.datetime.fromisoformat(s)
def stats(rows):
 first=min(dt(a['started_at']) for a in rows);last=max(dt(a['ended_at']) for a in rows if a['ended_at'])
 return {'attempts':len(rows),'seconds':round((last-first).total_seconds(),3),'first':first.isoformat(),'last':last.isoformat()}
stages=['Setup/readiness','Tournament','Blow it up','Patch','Nancy','PRD'];comparison={}
for name in stages:comparison[name]={'old':stats([a for a in old if stage(a)==name]),'new':stats([a for a in new if stage(a)==name])}
comparison['Finalization']={'old':stats([a for a in old if a['kind']=='bass_ackwards_prd.finalize']),'new':stats([a for a in new if a['kind']=='bass_ackwards_prd.finalize'])}
result={'oldDurableAttempts':len(old),'newDurableAttempts':len(new),'newForwardedCompletionPosts':json.loads((ROOT/'request-count.json').read_text())['forwardedFreeCompletions'],'comparisons':comparison,'scope':'one observation per pin; stage intervals use durable attempt timestamps; inputs/model outputs differ; whole-journey operator pauses excluded from stage intervals; old exact wire POST count unavailable','originalFinalizationRepliesAvailable':False,'newFinalizationOutcome':'accepted first Ernie reply, finish stop; saved final PRD','quotaPauseObservedLive':False}
(ROOT/'comparison.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result,indent=2))
