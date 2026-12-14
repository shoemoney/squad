#!/usr/bin/env python3
"""Deterministic exports; raw evidence stays outside git."""
import json,hashlib,subprocess,datetime as dt,statistics,collections
from pathlib import Path
E=None;R=Path(__file__).resolve().parents[2];D=None;MEASURE=None
def read(p):return json.loads(p.read_text())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest() if p.exists() else None
def timestamp(s):return dt.datetime.fromisoformat(s)
def single_arm_record(pair,arm,mode,a):
 s=a['summary'];folder=Path(s['folder']);run=read(folder/'run.json');turns=run.get('turns',[])
 measured=json.loads(subprocess.check_output([str(MEASURE),str(folder),mode],text=True))
 nicks=[m['nick'] for m in s.get('roster',[])] or ['gemini','gpt'];writers=[m for m in measured if any(m['file'].endswith('-'+n+'.prd.md') for n in nicks)];v2=[m for m in measured if '-ultimate-v2' in m['file']];v1=[m for m in measured if '-ultimate' in m['file'] and '-ultimate-v2' not in m['file']]
 final=v2[-1] if v2 else v1[-1] if v1 else None
 stages=collections.defaultdict(int)
 for stage in run.get('stages',[]):
  key='writers' if stage['stage'].startswith('writer:') else 'attacks' if stage['stage'].startswith('attack:') else 'ruling' if stage['stage']=='blow' else stage['stage']
  stages[key]+=stage['micros']
 assert sum(stages.values())==s['actualMicros'],(pair,arm,'stage total')
 assert s['startedAt'],(pair,arm,'missing start')
 pack_calls=[t['endedAt'] for t in turns if t.get('pack') and t.get('dispatched')];calls=[t['endedAt'] for t in turns if t.get('dispatched')]
 failures=[{k:t[k] for k in ['model','seat','outcome','dispatched','endedAt','framing'] if k in t} for t in turns if t.get('outcome')!='complete']
 guards=[x for x in s.get('events',[]) if x.get('keptV1')]
 repair_model_calls=sum(t.get('model')=='~anthropic/claude-haiku-latest' and t.get('dispatched',False) for t in turns)
 # Haiku is an ordinary writer/attacker in the five-member A roster too.
 ordinary_haiku_roles=0
 if arm=='A' and s.get('roster'):
  indices={i for i,m in enumerate(s['roster']) if m['model']=='~anthropic/claude-haiku-latest'}
  ordinary_haiku_roles=sum(stage['stage'] in {f'writer:{i}' for i in indices}|{f'attack:{i}' for i in indices} for stage in run.get('stages',[]))
 repair_model_calls=max(0,repair_model_calls-ordinary_haiku_roles)

 fields=['model','servedModel','seat','outcome','costMicros','promptTokens','completionTokens','cacheReadTokens','cacheWriteTokens','dispatched','pack','endedAt','framing']
 return {'label':'OpenRouter' if arm=='A' else 'mixed: Muse writers and attackers; Squad Leader and ruling on OpenRouter' if s.get('routing')=='mixed' else 'Muse writers, attackers and leader','startedAt':s['startedAt'],'coordinatorStartedAt':a['startedAt'],'endedAt':s['endedAt'],'lastPackCallEndedAt':max(pack_calls) if pack_calls else None,'lastCallEndedAt':max(calls) if calls else None,'pipelineComplete':s['success'],'finalV2Saved':bool(v2),'effectiveFinalVersion':'v2' if v2 else 'v1 retained' if v1 else None,'actualMicros':s['actualMicros'],'maxUsd':s.get('maxUsd',8),'stageMicros':dict(stages),'stageUsd':{k:round(v/1e6,6) for k,v in stages.items()},'cliCalls':run.get('cliCalls',0),'openrouterCalls':sum(t.get('dispatched',False) for t in turns if not t.get('seat')),'seatFallbacks':run.get('seatFallbacks',0),'failures':failures,'v2GuardRejections':guards,'repairs':{'writerRetryCommands':sum('writerRepair' in x for x in s.get('events',[])),'blowReruns':max(0,sum(x.get('quote')=='Blow' for x in s.get('events',[]))-1),'combineReruns':max(0,sum(x.get('quote')=='Combine' for x in s.get('events',[]))-1),'openrouterRepairOrFallbackModelCalls':repair_model_calls},'writerRepairEvents':[x for x in s.get('events',[]) if 'writerRepair' in x],'resumedAttempts':len(a.get('priorAttempts',[])),'wordCounts':{m['file']:m['words'] for m in measured},'sectionChecks':measured,'primarySectionChecks':writers+([final] if final else []),'turns':[{k:t[k] for k in fields if k in t} for t in turns],'actualIdeaSha256':sha(folder/'idea.txt'),'packSha256':sha(folder/'code-pack.md'),'unknownCostStages':[x['stage'] for x in run.get('stages',[]) if x.get('unknown')],'stopReason':s.get('reason') or 'completed'}
def arm_record(pair,arm,mode,a):
 if not a['summary'].get('folder'):
  summary=a['summary']
  return {'pipelineComplete':False,'actualMicros':summary.get('actualMicros',0),'startedAt':summary['startedAt'],'endedAt':summary['endedAt'],'stopReason':summary.get('reason'),'preflightOnly':True,'cliCalls':0,'turns':[],'failures':summary.get('events',[])}
 current=single_arm_record(pair,arm,mode,a)
 current['preflightAttempts']=[{'startedAt':s['startedAt'],'endedAt':s['endedAt'],'actualMicros':s.get('actualMicros',0),'reason':s.get('reason')} for s in a.get('priorAttempts',[]) if not s.get('folder')]
 seen={a['summary']['folder']};prior=[]
 for summary in a.get('priorAttempts',[]):
  if summary.get('folder') and summary['folder'] not in seen:
   seen.add(summary['folder'])
   prior.append(single_arm_record(pair,arm,mode,{'summary':summary,'startedAt':summary['startedAt']}))
 if not prior:return current
 attempts=prior+[json.loads(json.dumps(current))]
 assert all(r['actualIdeaSha256']==current['actualIdeaSha256'] and r['packSha256']==current['packSha256'] for r in attempts)
 current['startedAt']=min(r['startedAt'] for r in attempts)
 for field in ['actualMicros','cliCalls','openrouterCalls','seatFallbacks']:
  current[field]=sum(r[field] for r in attempts)
 for field in ['turns','failures','v2GuardRejections','writerRepairEvents','unknownCostStages']:
  current[field]=[item for r in attempts for item in r[field]]
 stages=collections.defaultdict(int)
 for r in attempts:
  for key,value in r['stageMicros'].items():stages[key]+=value
 current['stageMicros']=dict(stages)
 current['stageUsd']={key:round(value/1e6,6) for key,value in stages.items()}
 current['repairs']={key:sum(r['repairs'][key] for r in attempts) for key in current['repairs']}
 current['distinctAttempts']=len(attempts)
 current['maxUsdScope']='per attempt; cumulative spending is bounded by the round cap'
 current['attempts']=attempts
 return current

def historical_records():
 state=read(E/'benchmark-state.json');records=[];manifest={m['pair']:m for m in read(E/'task-manifest.json')}
 for r in state:
  assert set(r['arms'])=={'A','B'},'Both arms must have started before export'
  arms={a:arm_record(r['pair'],a,r['mode'],r['arms'][a]) for a in ['A','B']}
  first=r['firstArm'];second='B' if first=='A' else 'A';since=arms[first]['lastPackCallEndedAt'] or arms[first]['endedAt'];washout=(timestamp(arms[second]['startedAt'])-timestamp(since)).total_seconds()
  assert washout>3600,(r['pair'],washout)
  assert arms['A']['actualIdeaSha256']==arms['B']['actualIdeaSha256'],('idea mismatch',r['pair'])
  assert arms['A']['packSha256']==arms['B']['packSha256'],('pack mismatch',r['pair'])
  complete=all(a['pipelineComplete'] for a in arms.values());saving=round((1-arms['B']['actualMicros']/arms['A']['actualMicros'])*100,6) if complete and arms['A']['actualMicros'] else None
  quality=read(E/f"quality-pair-{r['pair']}"/'result.json')
  quality['judgeModel']='google/gemini-2.5-flash-lite'
  quality['orders']=[]
  for order in [1,2]:
   path=E/f"quality-pair-{r['pair']}"/f'order-{order}.json'
   if path.exists():
    q=read(path);receipt={k:q[k] for k in ['model','mapping','costMicros','startedAt','endedAt','failure'] if k in q}
    if 'verdict' in q:receipt['scoresAndWinners']={k:v for k,v in q['verdict'].items() if k!='reason'}
    quality['orders'].append(receipt)
  measurements=E/f"quality-pair-{r['pair']}"/'measurements.json'
  record={'schemaVersion':2,'round':2,'pair':r['pair'],'mode':'idea' if r['mode']=='plan' else r['mode'],'task':r['task'],'taskInput':manifest[r['pair']],'firstArm':first,'roster':r['roster'],'leader':'~anthropic/claude-opus-latest','openrouterMembers':['~google/gemini-neon-latest','~openai/gpt-sol-latest'],'cliVersion':'Muse Code 1.4.28 (1.4.28-R10562.1)','cliPromptTokenLimit':60000,'arms':arms,'washoutSeconds':washout,'washoutFrom':'last pack call' if arms[first]['lastPackCallEndedAt'] else 'first arm end (idea mode has no pack)','sameSavedPack':True,'sameSavedIdea':True,'comparableCompletePipeline':complete,'bothFinalArtifactsPassSections':all(x['complete'] for a in arms.values() for x in a['primarySectionChecks']),'completePipelineSavingPct':saving,'blindQuality':quality}
  old=E/'quality-superseded'/f"quality-pair-{r['pair']}"
  record['supersededJudgments']=[{k:v for k,v in read(p).items() if k in ['model','mapping','startedAt','endedAt','costMicros','usage']} for p in sorted(old.glob('order-[12].json'))]
  records.append(record)
 return records


def validate_pair(arms, first):
 second='B' if first=='A' else 'A'
 since=arms[first].get('lastPackCallEndedAt') or arms[first]['endedAt']
 washout=(timestamp(arms[second]['startedAt'])-timestamp(since)).total_seconds()
 if washout<=3600:raise ValueError('washout must be strictly over one hour')
 for field in ['actualIdeaSha256','packSha256']:
  if arms['A'][field]!=arms['B'][field]:raise ValueError('pair inputs differ: '+field)
 return washout

def records(root, legacy):
 global E
 E=legacy
 old=historical_records()
 all_records=[]
 for record in old:
  assert record['firstArm']==('A' if record['pair']%2 else 'B')
  record['schemaVersion']=3
  record['measurementRound']=2
  record['judgingRound']=3
  record['rosterOption']='small'
  record['roster']=[{'nick':n,'model':m} for n,m in zip(['gemini','gpt'],record['openrouterMembers'])]
  record['blindQuality']=read(root/f"quality-pair-{record['pair']}"/'result.json')
  record['supersededRound3Judgments']=[{k:v for k,v in receipt.items() if k in ['model','stage','mapping','costMicros','startedAt','endedAt','usage']} for path in sorted((root/f"quality-pair-{record['pair']}").glob('*-receipt.json')) if not (receipt:=read(path)).get('judgeId')]
  record['supersededCliWriterJudgments']=[read(path) for path in sorted((root/'cli-writer-bundle-superseded'/f"quality-pair-{record['pair']}").glob('writers-*-receipt.json'))]


  all_records.append(record)
 E=root
 for pair in read(root/'benchmark-state.json'):
  assert pair['firstArm']==('A' if pair['pair']%2 else 'B')
  if not all(pair['arms'].get(a,{}).get('summary',{}).get('success') for a in ['A','B']):continue
  arms={a:arm_record(pair['pair'],a,pair['mode'],pair['arms'][a]) for a in ['A','B']}
  first=pair['firstArm'];second='B' if first=='A' else 'A'
  washout=validate_pair(arms,first)
  assert all(pair['arms'][arm]['summary']['rosterOption']==pair['rosterOption'] for arm in ['A','B'])
  roster=pair['arms']['A']['summary']['roster']
  cli_seats=read(Path(pair['arms']['B']['summary']['folder'])/'run.json').get('seats',[])
  measurement=read(root/'measurement-config.json')

  assert roster==pair['arms']['B']['summary']['roster']
  quality=read(root/f"quality-pair-{pair['pair']}"/'result.json')
  all_records.append({'schemaVersion':3,'measurementRound':3,'judgingRound':3,'pair':pair['pair'],'mode':'idea' if pair['mode']=='plan' else pair['mode'],'task':pair['task'],'taskInput':{'ideaSha256':sha(root/f"task-{pair['pair']}"/'idea.txt'),'files':{p.name:sha(p) for p in sorted((root/f"task-{pair['pair']}"/'repo').glob('*')) if p.is_file()}},'firstArm':first,'rosterOption':pair['rosterOption'],'roster':roster,'leaderCapacityChoices':[event for event in pair['arms']['B']['summary'].get('events',[]) if 'leaderCapacityChoice' in event],'cliSeats':cli_seats,'cliPromptTokenLimit':measurement['musePromptCapTokens'],'leader':'~anthropic/claude-opus-latest','arms':arms,'washoutSeconds':washout,'washoutFrom':'last pack call' if arms[first]['lastPackCallEndedAt'] else 'first arm end (idea mode has no pack)','sameSavedPack':True,'sameSavedIdea':True,'comparableCompletePipeline':True,'completePipelineSavingPct':round((1-arms['B']['actualMicros']/arms['A']['actualMicros'])*100,6),'blindQuality':quality})
 return all_records


def phase4_records(root):
 result=[]
 for pair in read(root/'benchmark-state.json'):
  arms={a:arm_record(pair['pair'],a,pair['mode'],item) for a,item in pair['arms'].items() if item.get('summary')}
  if not arms:continue
  if 'B' in arms:arms['B']['label']='Muse writers/attackers; Claude Opus Squad Leader/ruling'
  complete=set(arms)=={'A','B'} and all(a['pipelineComplete'] for a in arms.values())
  washout=validate_pair(arms,pair['firstArm']) if complete else None
  quality=root/f"quality-pair-{pair['pair']}"/'result.json'
  summaries=[item['summary'] for item in pair['arms'].values() if item.get('summary')]
  rosters=[s['roster'] for s in summaries]
  if any(roster!=rosters[0] for roster in rosters):raise ValueError('pair rosters differ')
  seats=[]
  if pair['arms'].get('B',{}).get('summary',{}).get('folder'):
   seats=read(Path(pair['arms']['B']['summary']['folder'])/'run.json').get('seats',[])
  extra={'roster':rosters[0],'leader':'~anthropic/claude-opus-latest','cliSeats':seats,'measurementConfig':read(root/'measurement-config.json'),'sameSavedIdea':arms['A']['actualIdeaSha256']==arms['B']['actualIdeaSha256'] if complete else None,'sameSavedPack':arms['A']['packSha256']==arms['B']['packSha256'] if complete else None,'bothFinalArtifactsPassSections':all(x['complete'] for a in arms.values() for x in a['primarySectionChecks']) if complete else None}
  result.append({**extra,'schemaVersion':4,'pair':pair['pair'],'mode':'idea' if pair['mode']=='plan' else pair['mode'],'task':pair['task'],'firstArm':pair['firstArm'],'rosterOption':pair['rosterOption'],'arms':arms,'washoutSeconds':washout,'comparableCompletePipeline':complete,'completePipelineSavingPct':round((1-arms['B']['actualMicros']/arms['A']['actualMicros'])*100,6) if complete and arms['A']['actualMicros'] else None,'blindQuality':read(quality) if quality.exists() else None})
 return result

def main():
 import argparse
 p=argparse.ArgumentParser(description='Deterministic, secret-free benchmark export from saved evidence.')
 p.add_argument('--root',type=Path,required=True)
 p.add_argument('--legacy-root',type=Path,required=True)
 p.add_argument('--output',type=Path,required=True)
 p.add_argument('--measure',type=Path,required=True)
 p.add_argument('--phase4',action='store_true',help='Export Phase 4 attempts without importing Phase 3 results')
 p.add_argument('--historical',action='store_true',help='Reproduce the original ten r2 records, including their superseded quality')
 args=p.parse_args()
 global E,MEASURE
 MEASURE=args.measure
 args.output.mkdir(parents=True,exist_ok=True)
 if args.phase4:
  result=phase4_records(args.root);prefix='p4'
 elif args.historical:
  E=args.legacy_root
  result=historical_records();prefix='r2'
 else:
  result=records(args.root,args.legacy_root);prefix='r3'
 for r in result:(args.output/f"{prefix}-pair-{r['pair']}.json").write_text(json.dumps(r,indent=2)+'\n')
 print(f'Exported {len(result)} pairs. Next: compare bytes (recommended), inspect records, or exit.')

if __name__=='__main__':main()
