#!/usr/bin/env python3
"""Drive native guided choices; inputs and results remain in the private run tree."""
import contextlib
import hashlib
import json
from pathlib import Path
import re
import sqlite3
import time
import urllib.error


def run(d,args,chosen,database,submit):
    flow={'steps':[],'primary_contest_id':None,'expert_contest_id':None,'prompt_entered_through_menu':True}
    d.guided_flow=flow
    def write():d.write('guided-flow.json',flow)
    def bounds():
        d.check_retry_loop()
        data=database(d)
        spent=sum(row.get('spent_micros',0) for row in data.get('spend_daily',[]))/1e6
        if d.cap!='0' and spent>float(d.cap):raise RuntimeError('Paid tier spend passed the configured cap')
        if d.live and d.cap!='0' and time.monotonic()-getattr(d,'guided_usage_check',0)>30:
            d.guided_usage_check=time.monotonic()
            with contextlib.suppress(urllib.error.URLError):
                delta=d.usage(after=True)
                if delta.get('usage',0)>float(d.cap):raise RuntimeError('OpenRouter key usage difference passed the configured cap')
        return data
    def wait(test,timeout=None):
        start=time.monotonic();stable=0
        while True:
            data=bounds();screen=d.pane()
            if '[PROCESS EXIT' in screen:raise RuntimeError('App exited during guided flow')
            if test(screen,data):
                stable+=1
                if stable>=3:return screen,data
            else:stable=0
            if timeout is not None and time.monotonic()-start>timeout:raise RuntimeError('Guided transition did not arrive: '+str(flow.get('current_step')))
            time.sleep(.2)
    def files():return [p for p in d.state.rglob('*.md') if p.is_file()]
    copied={}
    def collect(stage):
        dest=d.out/'plans';dest.mkdir(exist_ok=True)
        for p in files():
            raw=p.read_bytes();d.check_key(raw.decode('utf-8'));digest=hashlib.sha256(raw).hexdigest();identity=str(p)
            if copied.get(identity,{}).get('sha256')==digest:continue
            stem=re.sub('[^a-zA-Z0-9._-]','_',p.name)
            prefix=re.match(r'(run-\d+)-',d.out.parent.name)[1]+'-'+d.out.name
            name=prefix+'-'+stem
            if (dest/name).exists() and (dest/name).read_bytes()!=raw:name=prefix+'-'+digest[:8]+'-'+stem
            (dest/name).write_bytes(raw)
            copied[identity]={'source':identity,'file':'plans/'+name,'sha256':digest,'stage':stage,'bytes':len(raw)}
        d.write('app-saved-files.json',list(copied.values()))
        return list(copied.values())
    def shot(name):
        d.shot(name);flow.setdefault('captures',[]).append(name);write()
    def stage_start(name):
        row={'step':name,'started_at_unix':time.time(),'start_event_seq':max((e['seq'] for e in database(d).get('events',[])),default=0),'before_context_ids':sorted({w.get('context_id') for w in database(d).get('work',[]) if w.get('context_id')}),'before_saved':{str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in files()}}
        flow['steps'].append(row);flow['current_step']=name;write();return row
    def menu_ready(row,expert=False):
        def ready(screen,data):
            new=any(row['before_saved'].get(str(p))!=hashlib.sha256(p.read_bytes()).hexdigest() for p in files())
            menu=('[q]uit' in screen or '[b]low it up' in screen) if expert else ('Now what?' in screen and 'Saved to' in screen)
            return new and menu
        screen,data=wait(ready,timeout=90)
        row.update(ended_at_unix=time.time(),end_event_seq=max((e['seq'] for e in data.get('events',[])),default=0),menu_text=screen,completed=True)
        collect(row['step']);write();return screen,data
    def choose_followup(key,name):
        screen,_=wait(lambda t,_:'Now what?' in t and 'Saved to' in t,timeout=15)
        row=stage_start(name);row['menu_before']=screen;row['retyped']=False
        if '['+key+']' not in screen:
            row.update(offered=False,completed=False,error='Requested action is absent from the native result menu');write();shot('guided-'+name+'-not-offered');return False
        row['labelled_options']=bool('Esc' in screen and ('▶' in screen or '>' in screen) and ("I'm leaving" in screen or '[q]' in screen))
        d.send(key)
        if d.cap!='0':
            screen,_=wait(lambda t,_:'Continue to admission' in t,timeout=20)
            row['price_confirmation_text']=screen;row['price_shown']=bool(re.search(r'~?\$\d',screen));shot('guided-'+name+'-price');d.send('y')
        else:row['price_shown']='free'
        # Core can independently ask for a reservation confirmation.
        last_state=None
        while True:
            data=bounds();screen=d.pane()
            if 'Y Confirm' in screen:shot('guided-'+name+'-admission');d.send('y')
            active=[c for c in data.get('contests',[]) if c.get('active')]
            if active:
                state=json.loads(active[-1]['state_json']);signature=(active[-1]['contest_id'],state.get('state'),state.get('round'),state.get('phase'))
                if signature!=last_state:
                    last_state=signature;row.setdefault('native_states',[]).append({'at_unix':time.time(),'contest_id':signature[0],'state':signature[1],'round':signature[2],'phase':signature[3]});write()
            changed=any(row['before_saved'].get(str(p))!=hashlib.sha256(p.read_bytes()).hexdigest() for p in files())
            if changed and 'Now what?' in screen and 'Saved to' in screen:break
            if '[PROCESS EXIT' in screen:raise RuntimeError('App exited during '+name)
            # A refused follow-up returns choices and the error rather than a new save.
            if time.time()-row['started_at_unix']>90 and 'Now what?' in screen and not active and (not changed or 'Saved to' not in screen):
                row.update(completed=False,error='Follow-up returned to its menu without a new saved result',menu_after=screen);write();shot('guided-'+name+'-refused');return False
            time.sleep(.2)
        menu_ready(row);shot('guided-'+name+'-result');return True
    def leave():
        shot('guided-exit-choice');d.send('q')
        def returned(t,_):return 'Switch to expert mode?' in t or 'What are you here to do?' in t or '[p]lan' in t
        screen,_=wait(returned,timeout=30)
        if 'Switch to expert mode?' in screen:
            shot('guided-expert-offer');d.send('n');wait(lambda t,_:'What are you here to do?' in t or '[p]lan' in t,timeout=30)
        shot('guided-return-to-start')
    def launch_tournament(prompt,names=None,expert=False,direct=False):
        label='expert-tournament' if expert else 'tournament';row=stage_start(label)
        if direct:
            row['input_method']='expert command after main admission refusal'
            submit(d,' '.join('@'+n for n in names)+' $tournament '+prompt+' @peers')
        else:
            wait(lambda t,_:'What are you here to do?' in t or '[p]lan' in t,timeout=40);shot(label+'-start-menu')
            d.send('p');wait(lambda t,_:'Compete to choose the best plan' in t,timeout=20);shot(label+'-build-menu')
            d.send('Enter');wait(lambda t,_:'Type below' in t,timeout=20);shot(label+'-input')
            d.send(literal=prompt+' @peers');d.send('Enter');wait(lambda t,_:'Who takes part' in t,timeout=20)
            if names:d.send(literal=' '.join(names))
            shot(label+'-participants');d.send('Enter')
        while True:
            data=bounds();screen=d.pane()
            tours=[c for c in data.get('contests',[]) if c['kind']=='tournament' and c['updated_seq']>row['start_event_seq']]
            if tours:
                cid=tours[-1]['contest_id'];row['contest_id']=cid
                if expert:flow['expert_contest_id']=cid
                else:flow['primary_contest_id']=cid;d.primary_contest_id=cid
                write()
                state=json.loads(tours[-1]['state_json'])
                if state['state'] in ('COMPLETE','FAILED','STOPPED'):break
            if 'Y Confirm' in screen:shot(label+'-admission');d.send('y')
            if not tours and 'Contest step does not fit the model context' in screen:
                row.update(completed=False,error='Native context admission refused the tournament',screen=screen);write();shot(label+'-refused');return False
            if time.time()-row['started_at_unix']>45 and not tours:
                row.update(completed=False,error='Menu tournament admission did not create a contest',screen=screen);write();shot(label+'-refused');return False
            time.sleep(.2)
        menu_ready(row,expert);shot(label+'-now-what')
        if not expert:
            primary=[v for v in collect(label) if v['stage']==label]
            if primary:
                selected=next((v for v in primary if Path(v['source']).parent==d.state/'home'),primary[0])
                d.write('report.md',(d.out/selected['file']).read_text());flow['primary_saved_file']=selected['file']
        return True
    write()
    main_ok=launch_tournament(args.prompt_file.read_text().rstrip('\n'))
    if main_ok:
        for key,name in [('b','blow-it-up'),('n','negative-nancy')]:
            if not choose_followup(key,name):
                if name=='blow-it-up':flow['steps'].append({'step':'negative-nancy','offered':False,'completed':False,'reason':'Dependent follow-up blocked by unavailable attack action'});write()
                break
        screen=d.pane()
        if 'Patch the holes' in screen:choose_followup('p','patch')
        else:flow['steps'].append({'step':'patch','offered':False,'completed':True,'reason':'No patch option in the actual menu'});write()
        leave()
    else:
        flow['main_admission_refused']=True;d.primary_contest_id='main-not-admitted';flow['primary_contest_id']='main-not-admitted'
        for name in ('blow-it-up','negative-nancy','patch'):flow['steps'].append({'step':name,'offered':False,'completed':False,'reason':'Main tournament was not admitted'})
        d.send('Escape');d.send('C-u');write()
    if d.cap=='0':
        d.send('C-g');wait(lambda t,_:'[p]lan' in t if main_ok else 'Expert mode on' in t,timeout=20);shot('expert-start-one-line')
        data=database(d);completed=[]
        for event in data.get('events',[]):
            if event['kind']=='tournament.entry':
                e=json.loads(event['payload'])
                if e['contestId']==flow['primary_contest_id'] and e['round']==1 and e['outcome']['status']=='completed':completed.append(e['entrant'])
        if not main_ok:completed=[m['nick'] for m in chosen]
        names=[m['nick'] for m in chosen if m['nick'] in completed and m['nick']!='ultra'][:3]
        names+= [n for n in completed if n not in names][:3-len(names)]
        if len(names)!=3:raise RuntimeError('Three successful free entrants unavailable for expert pass')
        flow['expert_entrants']=names;write();launch_tournament(args.expert_prompt_file.read_text().strip(),names,True,direct=not main_ok)
        d.send('q');wait(lambda t,_:'INPUT ·' in t and '[q]uit' not in t,timeout=20);shot('expert-return-prompt')
    collect('final');required={'tournament','blow-it-up','negative-nancy','patch'}|({'expert-tournament'} if d.cap=='0' else set())
    flow['completed']=required.issubset({r['step'] for r in flow['steps']}) and all(r.get('completed',False) for r in flow['steps']);flow['finished']=True;flow['ended_at_unix']=time.time();write()


def audit(out,flow,payloads,data,question):
    """Audit stored wire messages and native context IDs without model calls."""
    rows=[]
    for stage in flow.get('steps',[]):
        if stage['step'] not in ('blow-it-up','negative-nancy','patch') or 'started_at_unix' not in stage:continue
        requests=[r for r in payloads if stage['started_at_unix']<=r['received_at']<=stage.get('ended_at_unix',float('inf'))]
        observations=[]
        for request in requests:
            body=request['body'];messages=body.get('messages',[]);text='\n'.join(m.get('content','') for m in messages if isinstance(m.get('content'),str));roles=[m.get('role') for m in messages]
            # JSON-encoded bounded inputs can escape newlines/quotes. Keep both views.
            unescaped=text.replace('\\n','\n').replace('\\"','"').replace('\\\\','\\')
            structured=[]
            for message in messages:
                content=message.get('content','')
                if not isinstance(content,str):continue
                for match in re.finditer(r'\{',content):
                    try:
                        value,_=json.JSONDecoder().raw_decode(content,match.start())
                        if isinstance(value,dict) and any(k in value for k in ('target','originalQuestion','scope','challenges')):structured.append(value);break
                    except ValueError:pass
            result_present='Saved result:' in unescaped or any(bool(v.get('target')) for v in structured)
            observations.append({'result_material_present':result_present,'structured_input_keys':[list(v.keys()) for v in structured],'request_index':request['request_index'],'model':body.get('model'),'roles':roles,'original_question_present':question in text or question in unescaped,'saved_result_marker_present':'Saved result:' in unescaped,'earlier_assistant_messages_present':'assistant' in roles,'content_sha256':hashlib.sha256(text.encode()).hexdigest()})
        from datetime import datetime
        attempt_ids={a['work_id'] for a in data.get('attempts',[]) if stage['started_at_unix']<=datetime.fromisoformat(a['started_at']).timestamp()<=stage.get('ended_at_unix',float('inf'))}
        work=[{'work_id':w['work_id'],'kind':w.get('kind'),'context_id':w.get('context_id')} for w in data.get('work',[]) if w.get('context_id') and w['work_id'] in attempt_ids]
        rows.append({'step':stage['step'],'requests':observations,'native_work_contexts':work,'context_ids_reused_from_before_action':sorted({w['context_id'] for w in work}&set(stage.get('before_context_ids',[]))),'interpretation':'Inspect the stored request for full material. An assistant turn can be an in-step repair; it is not automatically earlier room history. No separate canary chat was seeded.'})
    (out/'followup-context-audit.json').write_text(json.dumps(rows,indent=2)+'\n')


def report(out):
    flow=json.loads((out/'guided-flow.json').read_text());audits=json.loads((out/'followup-context-audit.json').read_text());saved=json.loads((out/'app-saved-files.json').read_text()) if (out/'app-saved-files.json').exists() else []
    lines=['## Guided journey','', 'This run entered its task through the menu input. Follow-up choices use the saved result without retyping. Full decision screens, exact labels, prices and action times are in [guided-flow.json](guided-flow.json). [Stored requests](requests.json) omit authentication headers. [Context audit](followup-context-audit.json).','',
        '| Step | Finished | Labelled options and way out | Re-entered task | Paid price shown | Saved files |','|---|---|---|---|---|---|']
    for row in flow['steps']:
        name=row['step'];files=[r for r in saved if r['stage']==name]
        labels='see captured menu/input screens' if 'labelled_options' not in row else str(row['labelled_options'])
        lines.append(f"| {name} | {row.get('completed')} | {labels} | {'no, menu action' if row.get('retyped') is False else 'new task input' if name in ('tournament','expert-tournament') else 'not offered' if row.get('offered') is False else 'see actions'} | {row.get('price_shown','startup preview / free')} | "+', '.join(f"[{Path(r['file']).name}]({r['file']})" for r in files)+' |')
    lines+=['','### Fresh-context checks','', 'The audit records every observed request for each follow-up and its native context IDs. No earlier-chat canary was seeded. Initial requests without assistant turns and new context namespaces support isolation; in-step repairs must be distinguished from old room history. A blinded downstream challenge may omit the literal original question even when the follow-up began with it.','',
        '| Follow-up | Requests | Literal question present | Result material present | Assistant-turn requests | Prior context IDs reused |','|---|---:|---:|---:|---:|---|']
    for row in audits:
        req=row['requests'];lines.append(f"| {row['step']} | {len(req)} | {sum(r['original_question_present'] for r in req)} | {sum(r['result_material_present'] for r in req)} | {sum(r['earlier_assistant_messages_present'] for r in req)} | {row['context_ids_reused_from_before_action']} |")
    lines+=['','The exit wording is reported exactly in the saved screens: after patching it can say “I’m leaving with my patched plan”, and expert leave returns to the normal prompt. These are actual UI choices, not substituted commands. Native app files are copied byte-for-byte with their source paths and SHA256 in app-saved-files.json.','']
    p=out/'result.md';text=p.read_text();text=text.replace('## What the user saw while waiting','\n'.join(lines)+'\n## What the user saw while waiting');p.write_text(text)


def forecast(chosen,base):
    """Catalog estimate for the whole chain, including generous follow-up counts."""
    extra=[]
    for model,row in zip(chosen,base['breakdown']):
        p=row['upper_rates_usd_per_token']
        call=lambda output:40000*p['input_upper']+output*p['completion']+4096*p['internal_reasoning']+p['request']
        extra.append({'id':model['id'],'blow_up_usd':3*call(6144),'nancy_usd':7*call(8192),'patch_usd':call(12288)})
    base['tournament_only_usd']=base['usd'];base['guided_breakdown']=extra
    base['usd']+=sum(r['blow_up_usd']+r['nancy_usd']+r['patch_usd'] for r in extra)
    base['with_three_attempts_usd']=3*base['usd']
    base['guided_chain_note']='Adds 15 attack/challenge/judge calls, 35 Nancy calls (31 normal), and 5 patches (1 normal), each with 40K input and additional internal reasoning. Output allowances are recorded in the per-model breakdown. Native $5 admission and actual-spend stop remain authoritative.'
    return base
