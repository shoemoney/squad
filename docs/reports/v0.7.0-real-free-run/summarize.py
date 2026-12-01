#!/usr/bin/env python3
"""Derive metrics from saved evidence only; never reads credentials or networks."""
import datetime as dt
import json
from pathlib import Path

HERE=Path(__file__).resolve().parent
LIVE=HERE/'live'
def read(name):return json.loads((LIVE/name).read_text())
def room(name):return next(v for v in read(name).values() if 'attempts' in v)
def stamp(s):return dt.datetime.fromisoformat(s).timestamp()
def duration(a):return round(stamp(a['ended_at'])-stamp(a['started_at']),3) if a['ended_at'] else None
final=room('28-final-state.json')
scan=room('05-scan-state.json')
retry=room('08-retry-scan-state.json')
work={w['work_id']:w for w in final['work']}
events=final['events']
attempts=final['attempts']
cold=read('cold.timeline.json')
loading=next(r['since_launch_seconds'] for r in cold if 'Getting the model list' in r['text'])
scanning=next(r['since_launch_seconds'] for r in cold if 'Asking each model' in r['text'])
picker=next(r['since_launch_seconds'] for r in cold if 'Choose models' in r['text'])
def room_time(name):return next(r['since_launch_seconds'] for r in read(name+'.timeline.json') if 'F1 help' in r['text'] and 'SQUAD' in r['text'])
metrics={'product_commit':json.loads((HERE/'candidate.json').read_text())['product_commit'],
 'cold':{'catalog_phase_seconds':scanning-loading,'scan_including_resolution_seconds':picker-scanning,'catalog_plus_scan_seconds':picker-loading,
         'launch_to_initial_picker_seconds':picker,'note':'First observed screen transitions, 50 ms target sampling. Human key-entry and picker waits excluded from network phase. No second forced live scan for baseline.'},
 'warm':{'launch_to_room_seconds':room_time('warm'),'disabled_baseline_launch_to_room_seconds':room_time('disabled-baseline'),
         'added_seconds':room_time('warm')-room_time('disabled-baseline'),
         'new_probe_attempts':len(room('24-warm-state.json')['attempts'])-len(room('22-final-tournament-state.json')['attempts']),
         'note':'One paired resumed-session comparison. Includes catalog fallback, model metadata resolution, local cache and UI timing. Cannot isolate individual warm HTTP latencies.'},
 'scan':[{'nick':a['target'].removeprefix('ping:'),'model':a['model'],'seconds':duration(a),'result':a['outcome'],
          'usage':json.loads(a['usage_json']) if a['usage_json'] else None} for a in scan['attempts']],
 'scan_retry':[{'nick':a['target'].removeprefix('ping:'),'seconds':duration(a),'result':a['outcome']} for a in retry['attempts'][len(scan['attempts']):]],
 'requests':{'total_generation_attempts':len(attempts),'initial_scan':len(scan['attempts']),'scan_retry':len(retry['attempts'])-len(scan['attempts']),
             'maximum_starts_in_rolling_60_seconds':max(sum(stamp(a['started_at'])<=stamp(b['started_at'])<stamp(a['started_at'])+60 for b in attempts) for a in attempts)},
 'spend':final['spend_daily'],'openrouter_usage_delta':read('openrouter-usage-delta.json')['difference_usd'],
 'contests':[], 'question':[], 'failures':[]}
for a in attempts:
 w=work.get(a['work_id'])
 if w and not w['contest_id']:
  metrics['question'].append({'model':a['model'],'target':a['target'],'seconds':duration(a),'outcome':a['outcome'],'attempt':a['attempt']})
for c in final['contests']:
 rows=[a for a in attempts if a['work_id'] in work and work[a['work_id']]['contest_id']==c['contest_id']]
 states=[e for e in events if e['kind']==c['kind']+'.state' and json.loads(e['payload']).get('contestId',json.loads(e['payload']).get('debateId'))==c['contest_id']]
 start=min(stamp(a['started_at']) for a in rows)
 end=max(stamp(a['ended_at']) for a in rows)
 metrics['contests'].append({'kind':c['kind'],'contest_id':c['contest_id'],'state':json.loads(c['state_json']),
     'generation_attempts':len(rows),'seconds_first_call_to_last_call':end-start,
     'attempts':[{'model':a['model'],'kind':work[a['work_id']]['kind'],'round':work[a['work_id']]['round'],
                 'seconds':duration(a),'outcome':a['outcome'],'attempt':a['attempt'],'started_at':a['started_at']} for a in rows]})
for w in work.values():
 if w['error_json']:metrics['failures'].append({'work_id':w['work_id'],'kind':w['kind'],'target':w['target'],'round':w['round'],'error':json.loads(w['error_json'])})
metrics['judge_repairs']=len(final.get('judge_repairs',[]))
metrics['peer_rankings']=[json.loads(e['payload']) for e in events if e['kind']=='tournament.ranking']
metrics['champion']=[json.loads(e['payload']) for e in events if e['kind']=='tournament.champion']
(HERE/'metrics.json').write_text(json.dumps(metrics,indent=2)+'\n')
print(json.dumps({k:v for k,v in metrics.items() if k in ['cold','warm','requests','spend','openrouter_usage_delta','champion']},indent=2))
