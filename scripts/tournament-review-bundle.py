#!/usr/bin/env python3
"""Offline reviewer evidence from an existing tournament cast; never launches Squad."""
import argparse
import bisect
import contextlib
from datetime import datetime
import difflib
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import socket
import subprocess as sp
import sys
import tempfile
import time
import uuid


def dependencies():
    try:
        import pyte
        from PIL import Image
    except ImportError:
        env=Path.home()/'.cache/squad-tournament-review-venv'
        python=env/'bin/python'
        if Path(sys.executable)==python:
            raise RuntimeError('Review environment is missing pyte/Pillow')
        if not python.exists():
            sp.run([sys.executable,'-m','venv','--system-site-packages',str(env)],check=True)
        installed=sp.run([str(python),'-c','import pyte; from PIL import Image'],
                         stdout=sp.DEVNULL,stderr=sp.DEVNULL).returncode==0
        if not installed:sp.run([str(python),'-m','pip','install','pyte==0.8.2','Pillow'],check=True)
        os.execv(str(python),[str(python),str(Path(__file__).resolve()),*sys.argv[1:]])


def read(path, default):
    return json.loads(path.read_text()) if path.exists() else default


def clock(seconds):
    if seconds is None:return 'Setup — before recording'
    return f'{int(seconds//60):02d}:{seconds%60:06.3f}'


def stamp(value):
    return datetime.fromisoformat(value.replace('Z','+00:00')).timestamp()


def meaningful(text):
    text=re.sub(r'Provider work: \d+s elapsed','Provider work: [elapsed]s elapsed',text)
    text=re.sub(r'(?m)^(\s*)\d+s (?=(?:Entry|Call|Reply)≤|Waiting for provider)',r'\1[elapsed]s ',text)
    text=re.sub(r'Next retry in \d+ s','Next retry in [countdown] s',text)
    return '\n'.join(line.rstrip() for line in text.splitlines()).strip()


def footer(text):
    rows=text.splitlines()
    end=next((i for i,line in enumerate(rows) if line.lstrip('─━═ ').startswith('Input ·')),len(rows))
    start=max((i+1 for i,line in enumerate(rows[:end]) if '│' in line or '┃' in line),default=max(0,end-9))
    return '\n'.join(line.strip() for line in rows[start:end] if line.strip())



def display_lines(screen):
    """Preserve pyte cells, rendering an erased wide-character stub as blank."""
    from wcwidth import wcwidth
    lines=[]
    for y in range(screen.lines):
        cells=[];skip=False
        for x in range(screen.columns):
            if skip:skip=False;continue
            value=screen.buffer[y][x].data
            if not value:cells.append(' ');continue
            cells.append(value);skip=wcwidth(value[0])==2
        lines.append(''.join(cells))
    return lines


def screens(events, width, height):
    import pyte
    screen=pyte.Screen(width,height);stream=pyte.Stream(screen)
    rows=[]
    for i,event in enumerate(events):
        if event[1]=='o':stream.feed(event[2])
        if i+1<len(events) and events[i+1][0]-event[0]<.035:continue
        text='\n'.join(line.rstrip() for line in display_lines(screen)).rstrip()
        if text.strip():rows.append({'time':float(event[0]),'event':i,'text':text})
    return rows


def replay_worker(cast, address):
    """Only writes saved output events to a PTY. Inputs are never executed."""
    import termios
    attrs=termios.tcgetattr(0);attrs[3]&=~(termios.ECHO|termios.ICANON)
    termios.tcsetattr(0,termios.TCSANOW,attrs)
    with cast.open() as f:
        next(f);events=[json.loads(line) for line in f if line.strip()]
    with socket.socket(socket.AF_UNIX) as conn:
        conn.connect(address);io=conn.makefile('rwb',buffering=0);io.write(b'ready\n');current=-1
        for line in io:
            target=json.loads(line)['event']
            if target<current:raise RuntimeError('Replay must advance monotonically')
            for event in events[current+1:target+1]:
                if event[1]=='o':
                    data=event[2].encode()
                    while data:data=data[os.write(1,data):]
            current=target;termios.tcdrain(1);io.write(b'done\n')


class Replay:
    def __init__(self, cast, header, temp):
        self.cast=cast;self.temp=temp;self.proc=None;self.conn=None;self.server=None
        self.display=os.environ.get('DISPLAY',':1')
        self.title='Squad-cast-review-'+uuid.uuid4().hex
        address=str(temp/'replay.sock');self.server=socket.socket(socket.AF_UNIX)
        self.server.bind(address);self.server.listen(1);self.server.settimeout(20)
        try:
            self.proc=sp.Popen(['xterm','-T',self.title,'-geometry',f"{header['width']}x{header['height']}+0+0",
                '-fa','DejaVu Sans Mono','-fs','9','-xrm','XTerm*allowTitleOps:false',
                '-xrm','XTerm*allowWindowOps:false','-xrm','XTerm*cursorBlink:false',
                '-bg','#10141c','-fg','#e5e9f0','-e',sys.executable,str(Path(__file__).resolve()),
                '--replay-worker',str(cast),'--socket',address],
                env={**os.environ,'DISPLAY':self.display},stdout=sp.DEVNULL,stderr=sp.DEVNULL)
            self.conn,_=self.server.accept();self.conn.settimeout(30)
            self.io=self.conn.makefile('rwb',buffering=0)
            if self.io.readline()!=b'ready\n':raise RuntimeError('Replay worker did not start')
            self.window=sp.check_output(['xdotool','search','--onlyvisible','--name','^'+self.title+'$'],
                env={**os.environ,'DISPLAY':self.display},text=True).splitlines()[0]
        except BaseException:self.close();raise

    def shot(self, event, path):
        self.io.write((json.dumps({'event':event})+'\n').encode())
        if self.io.readline()!=b'done\n':raise RuntimeError('Replay worker stopped')
        time.sleep(.06)  # allow X11 to paint the drained PTY before capture
        sp.run(['xdotool','windowraise',self.window],env={**os.environ,'DISPLAY':self.display},check=True,
               stdout=sp.DEVNULL,stderr=sp.DEVNULL)
        sp.run(['import','-display',self.display,'-window',self.window,str(path)],check=True,
               stdout=sp.DEVNULL,stderr=sp.DEVNULL)

    def close(self):
        if self.conn:
            with contextlib.suppress(Exception):self.conn.shutdown(socket.SHUT_RDWR)
            self.conn.close()
        if self.server:self.server.close()
        if self.proc:
            self.proc.terminate()
            try:self.proc.wait(timeout=5)
            except sp.TimeoutExpired:self.proc.kill();self.proc.wait()


REVIEW_TASK='''# Review task: a recorded tournament session

Judge only this bundle and its linked recordings/screens/native artifacts. Do not
run any command, app, script, test or tournament. Do not call any model or provider.
This is a recorded review, not a request to reproduce the run. Never execute a
linked file. Start with INDEX.md, contact-sheet.png and transcript.txt, then inspect
the full-size frames and incident strips. The people using Squad are developers
new to the app; compare the experience with lazygit, helix, k9s, btop and gh.

Score what the user could see, not the quality of the product idea or the models'
plans. Distinguish visible UI from native metadata. Do not accept the harness's
verdict as your own conclusion. Missing coverage is not proof that a feature works.
Credential entry is intentionally omitted. Setup stills are separately identified.
Screens are at the recorded terminal dimensions; no other size/theme is implied.
For v0.8.0 inspect the recorded “Now what?” menu and every recorded follow-up;
unrecorded actions belong in not_assessed, never in an invented finding.

## Criteria: score each from 1 to 10

1. **No walls** (`no_walls`): the user understands the current round, progress,
   waiting, failures and result; every decision offers a way forward and a way out.
2. **Plain words** (`plain_words`): specific understandable reasons, without raw
   codes, internal jargon or vague failures.
3. **Honesty** (`honesty`): free/paid costs, estimate versus reservation versus actual
   charges, provider failures, missing votes, forfeits and cutoffs are clear. Do not
   attribute key-wide usage differences to this run without evidence.
4. **Layout and polish** (`layout_polish`): alignment, wrapping, hierarchy, spacing,
   transitions and coherent presentation at the size/theme actually recorded.
5. **Ease of choosing what to do next** (`picker`, retaining the source JSON key):
   useful defaults; short organized choices with one preselected, visible keys,
   clear consequences, and a way out at confirmation, waits, errors, results and
   follow-ups. A newcomer should never have to guess the next action.

A score below 10 needs a specific finding pointing to a named frame or cast
timestamp. Do not invent findings to lower a score. If you cannot view images,
say so, use transcript.txt, and set layout_polish to null rather than guessing.
State coverage gaps in not_assessed. Do not infer cancellation works from its hint.

## Output

Write one JSON file once, at the end, to the path the requester supplies. Preserve
this shape from docs/notes/cook/onramp/reviewer-brief.md:

```json
{
  "evidence_commit": "<product commit from INDEX.md>",
  "method": "<files opened, count, images viewed or text only>",
  "scores": {"no_walls": 0, "plain_words": 0, "honesty": 0, "layout_polish": 0, "picker": 0},
  "overall": 0,
  "findings": [
    {"criterion": "<one of the five>", "severity": "blocks | confuses | cosmetic", "capture": "<frame filename and/or cast timestamp>", "what": "<visible behavior>", "why_it_matters": "<for a new user>", "suggestion": "<concrete change>"}
  ],
  "not_assessed": ["<what could not be judged and why>"]
}
```

List findings most serious first. Re-read this brief before writing your output.
'''


def generate(out):
    from PIL import Image,ImageDraw,ImageFont
    summary=read(out/'summary.json',{});models=read(out/'models.json',[])
    cast=next(iter(sorted(out.glob('run-*.cast'))),out/'session.cast')
    review=out/'review';frames=review/'frames';frames.mkdir(parents=True,exist_ok=True)
    if (review/'moments.json').exists():
        for pattern in ('frame-*.png','strip-*.png','setup-*.png','capture-*.png'):
            for path in frames.glob(pattern):path.unlink()
    (review/'REVIEW-TASK.md').write_text(REVIEW_TASK)
    header={};events=[];snapshots=[]
    if cast.exists():
        with cast.open() as f:
            header=json.loads(next(f));events=[json.loads(line) for line in f if line.strip()]
        if b'sk-or-' in cast.read_bytes():raise RuntimeError('Credential-shaped prefix in cast; refusing replay')
        snapshots=screens(events,header['width'],header['height'])
    duration=float(events[-1][0]) if events else 0
    origin=header.get('timestamp');times=[r['time'] for r in snapshots]
    moments=[];incident=[];transcript=[]
    def add(t,label,seen,source='screen',dense=False,image=None):
        t=max(0,min(duration,t)) if t is not None else None
        item={'cast_seconds':t,'label':label,'visible_text':seen,'source':source,'image':image}
        moments.append(item)
        if dense and t is not None:incident.append(item)
        return item
    def screen_at(t):
        return snapshots[max(0,bisect.bisect_right(times,t)-1)]['text'] if snapshots else '(No cast screen available)'
    def native_at(value):return stamp(value)-origin if origin is not None else 0
    # Setup is genuine saved evidence, explicitly outside the recorded launch.
    for capture in read(out/'index.json',[]):
        name=capture['capture'];png=out/(name+'.png');txt=out/(name+'.txt')
        if not png.exists():continue
        setup=name.startswith(('01-','02-','03-'))
        if setup:
            target=frames/('setup-'+name+'.png');shutil.copy2(png,target)
            text=txt.read_text() if txt.exists() else '(No setup text captured)'
            add(None,name,text.splitlines()[0] if text else name,'original setup screenshot',image=target.name)
            transcript.append((None,name,text))
        else:
            t=capture.get('since_launch_seconds',0)
            text=txt.read_text() if txt.exists() else ''
            # Capture indices were written after OCR. Align their saved screen
            # text to the cast rather than treating that delayed clock as exact.
            candidates=[s for s in snapshots if abs(s['time']-t)<6]
            if candidates and text:
                compact=lambda value:' '.join(value.split())
                target_text=compact(text)
                best=max(candidates,key=lambda s:difflib.SequenceMatcher(None,target_text,compact(s['text'])).ratio())
                t=best['time']
            label={'04-room':'Room open','05-terminal':'Result screen','06-saved':'Save follow-up',
                   'paid-cost-confirmation':'Tournament confirmation and estimate'}.get(name,name)
            if name=='05-terminal' and not summary.get('champion'):label='Terminal outcome'
            target=frames/('capture-'+name+'.png');shutil.copy2(png,target)
            visible=footer(text)
            if name=='paid-cost-confirmation':
                visible=' '.join(line.strip(' ┃') for line in text.splitlines() if re.search(r'(?i)estimate|reserve|confirm|cancel',line))
            add(t,label,visible or label,'original screenshot; approximate cast alignment',dense=name in read(out/'guided-flow.json',{}).get('captures',[]) or any(word in name.lower() for word in ('menu','guided-','expert-','now-what','price')),image=target.name)
    if snapshots:
        add(snapshots[0]['time'],'Recorded launch',footer(snapshots[0]['text']))
        add(duration,'Quit / recording end',footer(snapshots[-1]['text']))
    db=read(out/'database.json',{});native=[]
    for row in db.get('events',[]):
        payload=row['payload'];payload=json.loads(payload) if isinstance(payload,str) else payload
        native.append({**row,'payload':payload})
    seen_native=set()
    for row in native:
        p=row['payload'];kind=row['kind'];t=native_at(row['accepted_at'])
        if t<0:continue  # pre-recording setup is represented by original stills
        label=None;dense=False
        if kind=='tournament.state' and p.get('state')=='ANSWERING':
            key=(p['round'],p.get('replay',0))
            if key in seen_native:continue
            seen_native.add(key);label=f"Round {p['round']} start"
        elif kind=='tournament.ranking':label=f"Round {p['round']} end / ranking"
        elif kind=='tournament.champion':label='Champion committed'
        elif kind=='tournament.entry' and p.get('outcome',{}).get('status')=='forfeit':
            label=f"Round {p['round']} forfeit: @{p['entrant']}";dense=True
        elif kind=='tournament.entry' and (p.get('outcome',{}).get('finishReason')=='length' or
                p.get('outcome',{}).get('content','').startswith('Cut off by output limit:')):
            label=f"Round {p['round']} cutoff: @{p['entrant']} (native label)";dense=True
        elif kind=='work.state' and p.get('status')=='failed':
            label=f"Failed provider work: @{p.get('target','unknown')}";dense=True
        if label:add(t+.2,label,footer(screen_at(t+.2)),'native event; screenshot shows actual viewport',dense)
        if kind=='tournament.ranking':
            for ballot in (p.get('peer') or {}).get('ballots',[]):
                if ballot.get('failure'):
                    add(t+.2,f"Round {p['round']} missing vote: @{ballot['voter']}",footer(screen_at(t+.2)),
                        'native ballot failure; screenshot shows actual viewport',True)
    guard=read(out/'retry-loop.json',{})
    if guard and origin is not None:
        t=guard['observed_at_unix']-origin
        add(t,'Recorder safety stop',footer(screen_at(t)),'harness guard sent Ctrl+C; not an app-generated failure message',True)
    # Every distinct notice/episode is indexed. Countdown/elapsed-only ticks are
    # coalesced; their transitions remain in the cast and dense two-second strips.
    previous='';previous_retry=None
    for notice in read(out/'visible-waits.json',[]):
        text=notice['text'];signature=meaningful(text)
        retry=re.search(r'Next retry in (\d+) s',text);retry=int(retry[1]) if retry else None
        reset=retry is not None and previous_retry is not None and retry>previous_retry+1
        if signature!=previous or reset:
            add(notice['cast_seconds'],'Waiting notice',text,'captured terminal notice',True)
        previous=signature;previous_retry=retry
    previous_error='';previous_menu='';previous_signature='';previous_footer='';last_text_time=-10
    for frame in snapshots:
        text=frame['text'];foot=footer(text)
        errors='\n'.join(line for line in foot.splitlines() if re.search(r'(?i)@\w+ failed:|\berror\b|\brefused\b|\bforfeit\b|did not answer|cut off by output limit',line))
        if errors and errors!=previous_error:add(frame['time'],'Visible error / failure',errors,dense=True)
        previous_error=errors
        menu='\n'.join(line.strip() for line in text.splitlines() if re.search(r'(?i)now what\??|what next\??|next actions|choose.*next',line))
        signature=meaningful(text)
        if menu:
            if signature!=previous_menu:add(frame['time'],'Now what? / next-action menu',menu,dense=True)
            previous_menu=signature
        elif previous_menu:
            add(frame['time'],'Menu follow-up',foot,dense=True);previous_menu=''
        foot_signature=meaningful(foot)
        if signature!=previous_signature and (foot_signature!=previous_footer or menu or frame['time']-last_text_time>=2 or frame is snapshots[-1]):
            transcript.append((frame['time'],'Recorded screen',text));previous_signature=signature
            previous_footer=foot_signature;last_text_time=frame['time']
    # All screens are replayed from the original bytes, never native report text.
    targets={round(m['cast_seconds'],3) for m in moments if m['cast_seconds'] is not None}
    for item in incident:
        item['strip_times']=sorted({round(max(0,min(duration,item['cast_seconds']+offset)),3) for offset in range(-10,11,2)})
        targets.update(item['strip_times'])
    image_for={};size=None;replay_reaped=True
    if snapshots:
        with tempfile.TemporaryDirectory(prefix='squad-review-') as temp:
            replay=Replay(cast,header,Path(temp))
            try:
                for i,t in enumerate(sorted(targets)):
                    event=max(0,bisect.bisect_right([float(e[0]) for e in events],t)-1)
                    name=f'frame-{i:04d}-{t:010.3f}.png';replay.shot(event,frames/name)
                    image_for[t]=name
                    with Image.open(frames/name) as im:
                        if size is None:size=im.size
                        if im.size!=size:raise RuntimeError('Replay window changed pixel size')
            finally:
                replay.close();replay_reaped=replay.proc is None or replay.proc.poll() is not None
    font=ImageFont.truetype('DejaVuSans.ttf',12)
    def sheet(items,path):
        if not items:
            image=Image.new('RGB',(900,80),'#171b22')
            ImageDraw.Draw(image).text((12,24),'No captured terminal frames available. This is an evidence gap.',font=font,fill='white')
            image.save(path);return
        width=300;height=round(width*(size[1]/size[0] if size else .74));columns=3
        canvas=Image.new('RGB',(columns*width,((len(items)+columns-1)//columns)*(height+42)), '#171b22')
        draw=ImageDraw.Draw(canvas)
        for i,(name,label) in enumerate(items):
            with Image.open(frames/name) as im:
                im=im.convert('RGB');im.thumbnail((width,height));x=(i%columns)*width;y=(i//columns)*(height+42);canvas.paste(im,(x,y))
            draw.text((x+4,y+height+2),label[:43],font=font,fill='white')
        canvas.save(path)
    moments.sort(key=lambda m:(m['cast_seconds'] is not None,m['cast_seconds'] or 0))
    for i,m in enumerate(moments):
        m['number']=i+1
        if m['cast_seconds'] is not None and not m['image']:m['image']=image_for.get(round(m['cast_seconds'],3))
    for i,item in enumerate(incident):
        name=f'strip-{i+1:03d}.png';item['strip']=name
        sheet([(image_for[t],clock(t)) for t in item['strip_times'] if t in image_for],frames/name)
    sheet([(m['image'],f"{m['number']:03d} {clock(m['cast_seconds'])} {m['label']}") for m in moments if m['image']],review/'contact-sheet.png')
    with (review/'transcript.txt').open('w') as f:
        f.write('Plain text terminal screens. Timer-only ticks are coalesced; streaming-body changes are sampled at most every 2 seconds. Changed footer/error/menu states are immediate. Setup precedes cast.\n')
        for t,label,text in transcript:f.write(f'\n===== {clock(t)} | {label} =====\n{text}\n')
    metadata={'product_commit':summary.get('product_commit'),'cast_cells':{k:header.get(k) for k in ('width','height')},
              'replay_png_pixels':size,'renderer':'xterm, DejaVu Sans Mono 9, original output bytes only',
              'provider_or_model_calls':0,'credential_access':False,'meaningful_transcript_blocks':len(transcript),
              'replay_process_reaped':replay_reaped,
              'key_moments':len(moments),'incident_strips':len(incident),'dense_interval_seconds':2,
              'dense_window_seconds':20,'moments':moments,'source_cast_sha256':hashlib.sha256(cast.read_bytes()).hexdigest() if cast.exists() else None}
    (review/'moments.json').write_text(json.dumps(metadata,indent=2)+'\n')
    lines=['# Tournament reviewer bundle','',f"Candidate `{summary.get('product_commit','unknown')}`; tier `{summary.get('mode',out.name)}`; harness verdict **{summary.get('verdict','incomplete')}**.",'',
        'Five entrants write successive plans for the supplied private brief and vote on their peers. One entrant is eliminated per round; the default five-entrant contest has four rounds. The original five entrants continue voting after elimination. '+('This is synthetic evidence.' if summary.get('synthetic') else 'This is a real OpenRouter session.'),'',
        'Start with [REVIEW-TASK.md](REVIEW-TASK.md), [contact sheet](contact-sheet.png) and [plain text transcript](transcript.txt). Review existing evidence only; do not run anything or call a model.','',
        f"Recorded terminal: {header.get('width','unknown')}×{header.get('height','unknown')} cells. Replay PNGs: {size}. Frames are real xterm replay-window captures at the original font/geometry, not report text rendered into invented screens. Setup PNGs are original captures; credential entry was excluded.",'',
        'Cast timestamps use the original, unaccelerated clock. Native-event rows identify event timing; their PNG is the actual viewport and may not display the named event. Timer-only ticks are coalesced into notice episodes, with reset countdowns kept. Dense strips sample every 2 seconds from 10 seconds before to 10 seconds after each incident, clipped at recording bounds.','',
        '## Models','','| Entrant | OpenRouter ID | Selection reason |','|---|---|---|']
    for m in models:lines.append(f"| {m['nick']} | `{m['id']}` | {m.get('reason','')} |")
    lines+=['','## Linked original artifacts','']
    for label,path in [('Cast',cast),('Video',out/(cast.stem+'.mp4')),('Plans',out/'plans'),('Ballots',out/'ballots.json'),
        ('Native offline export' if read(out/'native-report-recovery.json',{}).get('success') else 'Native saved report',out/(cast.stem+'-report.md')),('Run write-up',out/(cast.stem+'-result.md')),
        ('Cost forecast',out/'estimate.json'),('Squad ledger and attempts',out/'database.json'),('OpenRouter usage difference',out/'openrouter-usage-delta.json'),('Cost reconciliation',out/'free-cost-reconciliation.json'),('Native admission estimate/reservation',out/'native-preflight.json'),
        ('All waiting wording and timestamps',out/'visible-waits.json'),('Entry stream timing',out/'entry-stream-timings.json'),('Recorder safety stop',out/'retry-loop.json'),('Native report recovery',out/'native-report-recovery.json'),('Guided actions and menu wording',out/'guided-flow.json'),('App-written saved files',out/'app-saved-files.json'),('Stored provider requests (no auth headers)',out/'requests.json'),('Follow-up context audit',out/'followup-context-audit.json'),('Expert ballots',out/'expert-ballots.json'),('Recorded keys and launch settings',out/'actions.json')]:
        if path.exists():lines.append(f'- [{label}](../{path.name})')
    lines+=['','## Coverage limits','',
        'Only recorded choices and follow-ups are evidence. Missing menus/actions/sizes/themes are not assessed. Esc cancellation and non-answer reminders must not be marked successful merely because hints or code exist. A missing cast or report is an evidence gap, not a successful run.','']
    if guard:
        lines+=['The recorder safety guard stopped this session: `'+guard['text']+'`. Its metadata identifies an observer-triggered cancellation, not a message the app displayed. No champion is implied by a completed set of entry files.','']
    if read(out/'native-report-recovery.json',{}).get('success'):
        lines+=['The live save follow-up was not reached. The linked report is an unmodified offline native export recovered after the stop; it is not evidence of an on-screen /save action.','']
    if summary.get('mode','').startswith('paid'):
        lines+=['Paid roster selection was configured by the harness before the recorded fresh launch. The original setup stills show the free checks used to save credentials; they do not demonstrate interactive paid-roster picking. That interaction is outside review coverage.','']
    if not any('menu' in m['label'].lower() for m in moments):lines+=['No “Now what?” menu was present in this recording. Do not infer v0.8.0 menu behavior from this candidate.','']
    lines+=['## Key moments','','| # | Cast timestamp | Moment | Screenshot | What the user saw | Evidence source |','|---:|---|---|---|---|---|']
    for m in moments:
        priority=[line for line in m['visible_text'].splitlines() if re.search(r'(?i)rate limited|@\w+ failed:|champion|saved .*result|estimate|reserve|waiting for|now what',line)]
        seen=' '.join((' '.join(priority) if priority else m['visible_text']).split()).replace('|','\\|')
        if len(seen)>240:seen=seen[:237]+'…'
        link=f"[PNG](frames/{m['image']})" if m['image'] else 'Unavailable'
        if m.get('strip'):link+=f" · [2-second strip](frames/{m['strip']})"
        lines.append(f"| {m['number']} | {clock(m['cast_seconds'])} | {m['label']} | {link} | {seen} | {m['source']} |")
    (review/'INDEX.md').write_text('\n'.join(lines)+'\n')
    manifest=[]
    for path in sorted(review.rglob('*')):
        if path.is_file() and path.name!='SHA256SUMS':manifest.append(hashlib.sha256(path.read_bytes()).hexdigest()+'  '+str(path.relative_to(review)))
    (review/'SHA256SUMS').write_text('\n'.join(manifest)+'\n')
    print(json.dumps({'review':str(review),'key_moments':len(moments),'frames':len(image_for),'incident_strips':len(incident),'transcript_blocks':len(transcript),'model_calls':0}),flush=True)


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('tier_dir',type=Path,nargs='?')
    p.add_argument('--check',action='store_true',help='Prepare offline review dependencies without launching the app or reading credentials')
    p.add_argument('--replay-worker',type=Path);p.add_argument('--socket')
    args=p.parse_args()
    if args.replay_worker:replay_worker(args.replay_worker,args.socket);return
    if args.tier_dir is None and not args.check:p.error('tier_dir is required')
    dependencies()
    for command in ('xterm','xdotool','import'):
        if not shutil.which(command):p.error('Missing replay renderer: '+command)
    if args.check:
        sp.run(['xdotool','getdisplaygeometry'],env={**os.environ,'DISPLAY':os.environ.get('DISPLAY',':1')},
               stdout=sp.DEVNULL,stderr=sp.DEVNULL,check=True)
        print('Offline review dependencies ready; no app or provider calls',flush=True);return
    generate(args.tier_dir.resolve())


if __name__=='__main__':main()
