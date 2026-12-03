import sys, os, json, time, traceback, argparse
from pathlib import Path
ROOT=Path('/Users/shoemoney/.t3/worktrees/Squad/docs-ux-round-9-48ca14ae36527fe1')
sys.path[:0]=[str(ROOT/'scripts/review-kit/v2'),str(ROOT/'scripts/review-kit')]
from harness import Run
from provider import Provider
import native_guard
from modes_a import MATERIAL as A
from modes_c import MATERIAL as C
BUILD=['tournament','forge','debate','decide','forecast','bass_ackwards_prd','negotiate','rank','survey','census']
BREAK=['blow_it_up','negative_nancy','grill','debug','trace','probe','crosscheck','readback','tune']
MATERIAL={**A,**C,'rank':'impact for effort\n--\nFix data loss\nImprove search\nAdd icons'}
DEFAULT='Keep jobs in a bounded queue. Authenticate requests. Retry failed jobs and retain a daily backup.'
BIN='/Users/shoemoney/squad-targets/review9/release/squad'
OUT=Path('/tmp/squad-round9-review/manual')
COMPACT=False
def helpcheck(r,label):
    for key,name in [('F1','f1'),('?','question')]:
        before=r.state();r.send(key,label=label+'-help-'+name)
        after=r.state()
        opened=after.get('help') is not None or after.get('help_open')
        if opened:r.send('Escape',label=label+'-help-close-'+name)
        else:
            (r.out/(label+'-'+name+'-not-help.json')).write_text(json.dumps({'before':before,'after':after},indent=2))
            if key=='?':r.tm('send-keys','-t','review','BSpace')
def paste(r,text,label):
    r.tm('set-buffer',text);r.tm('paste-buffer','-p','-r','-t','review');time.sleep(.15);r.shot(label)
def new(name,size,theme,scenario='modes-a',extra=None):
    r=Run(BIN,OUT/f'{size[0]}x{size[1]}-{theme}'/name,size,extra={'SQUAD_THEME':'light' if theme=='light-matched' else theme,**(extra or {})},capture_backend='native')
    r.fixture.close();p=Provider(Path(BIN).parent/'examples/mock_openrouter',r.state_dir,scenario)
    # Keep fixture interface expected by the harness.
    p.env=p.exports;r.fixture=p;r.env.update(p.exports);r.env.update(extra or {})
    if COMPACT:
        # Keep the initial live screen visible long enough for an actual native
        # running frame and its contextual help, even with shared capture locks.
        import io,threading
        first=[None];first_lock=threading.Lock();handler=p.server.RequestHandlerClass;original_reply=handler.reply
        def reply(h):
            if h.path.endswith('/chat/completions'):
                body=h.rfile.read(int(h.headers.get('Content-Length',0)));h.rfile=io.BytesIO(body)
                if json.loads(body).get('stream'):
                    with first_lock:
                        if first[0] is None:first[0]=time.monotonic()
                    p.closing.wait(max(0,first[0]+6-time.monotonic()))
            return original_reply(h)
        handler.reply=reply
        original_shot=r.shot
        def shot(label):
            keep=label in ('start','menu','input','participants','running','result','saved-file-reader','reader-page','error','unreached-result') or label.endswith('-help-f1') or 'awaiting-answer' in label or label in ('debate-speaker-picker','grill-picker','continue-plan')
            return original_shot(label) if keep else r.state()
        r.shot=shot
    if theme=='light-matched':
        import subprocess
        original=r.launch
        def launch(*a,**kw):
            original(*a,**kw)
            target='selected tab of (first window whose id is '+str(r.window)+')'
            subprocess.run(['osascript','-e','tell application "Terminal"\nset background color of '+target+' to {58853, 59881, 61680}\nset normal text color of '+target+' to {4112, 5140, 7196}\nend tell'],check=True,timeout=15)
            time.sleep(.15)
        r.launch=launch
    return r
def finish(r,mode,timeout=90):
    end=time.monotonic()+timeout;handled=set()
    while time.monotonic()<end:
        s=r.state();t=r.tm('capture-pane','-p','-t','review')
        if s.get('id') in ('decision.ready','failure.ready') and not s.get('saving'):
            r.shot('result');return s
        if s.get('id')=='decision.admission':r.send('Enter',label='approve-followup')
        elif s.get('id')=='cost.confirmation':r.send('y',label='approve-cost')
        elif 'CHOOSE YOUR DEBATE BROS' in t and 'debate' not in handled:
            import re
            handled.add('debate');r.shot('debate-speaker-picker');helpcheck(r,'debate-speaker-picker')
            names=re.search(r'Select: (.+?) · names only',t).group(1)
            r.command(names)
        elif mode=='debug' and '/answer O1' in t and 'debug' not in handled:
            handled.add('debug');r.shot('debug-awaiting-answer');helpcheck(r,'debug-awaiting-answer');r.command('/answer O1 resolver returned no address')
        elif mode=='readback' and 'waiting for you' in t and 'readback' not in handled:
            handled.add('readback');r.shot('readback-awaiting-answer');helpcheck(r,'readback-awaiting-answer');r.command('1a 2a 3a')
        elif '/continue keeps this plan' in t and 'continue' not in handled:
            handled.add('continue');r.shot('continue-plan');helpcheck(r,'continue-plan');r.command('/continue')
        elif 'Choose 1 @names' in t and 'grill' not in handled:
            import re
            handled.add('grill');r.shot('grill-picker');helpcheck(r,'grill-picker')
            pick=re.search(r'▸ (@[A-Za-z0-9_]+) · answered · eligible',t)
            if pick:r.command(pick[1])
        time.sleep(.05)
    r.shot('unreached-result');raise TimeoutError(str(r.state()))
def modecase(mode,size,theme):
    r=new(mode,size,theme);row={'mode':mode,'size':size,'theme':theme,'reached':[]}
    try:
        r.fixture.review_kind=mode;r.launch();r.wait('wizard.start');r.shot('start');row['reached'].append('start')
        if mode=='tournament':helpcheck(r,'start')
        if mode in BREAK:r.tm('send-keys','-t','review','Down')
        r.send('Enter',label='menu');r.wait('wizard.modes');row['reached'].append('menu');helpcheck(r,'menu')
        for _ in range((BREAK if mode in BREAK else BUILD).index(mode)):r.tm('send-keys','-t','review','Down')
        r.send('Enter',label='input');r.wait('wizard.input');row['reached'].append('input');helpcheck(r,'input')
        paste(r,MATERIAL.get(mode,DEFAULT),'material');r.send('Enter',label='participants');r.wait('wizard.participants');row['reached'].append('participants');helpcheck(r,'participants')
        r.send('Enter',label='running');row['reached'].append('running');helpcheck(r,'running')
        s=finish(r,mode);row['result']=s;row['reached'].append('result');helpcheck(r,'result')
        r.send('v',label='saved-file-reader')
        if r.state().get('id')=='reader.ready':
            row['reached'].append('reader');helpcheck(r,'reader');r.send('NPage',label='reader-page');r.send('Enter',label='reader-back')
        else:row['reader_error']=r.state()
        row['files']=[{'name':p.name,'bytes':p.stat().st_size} for p in r.results.glob('*.md')]
        for p in r.results.glob('*.md'):
            dest=r.out/'saved';dest.mkdir(exist_ok=True);(dest/p.name).write_bytes(p.read_bytes())
    except Exception as e:row['error']=str(e);r.shot('error')
    finally:
        (r.out/'review.json').write_text(json.dumps(row,indent=2));r.close()
    print(json.dumps(row),flush=True)
    return row
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('--modes',nargs='*',default=BUILD+BREAK);p.add_argument('--themes',nargs='*',default=['dark','light']);p.add_argument('--sizes',nargs='*',default=['80x24','120x36']);p.add_argument('--output');p.add_argument('--compact-captures',action='store_true');a=p.parse_args()
    if a.output:OUT=Path(a.output)
    COMPACT=a.compact_captures
    for size in a.sizes:
        for theme in a.themes:
            for mode in a.modes:modecase(mode,tuple(map(int,size.split('x'))),theme)
