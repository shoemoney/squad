from manual import *
import contextlib, shlex, shutil, subprocess as sp
from harness import Run
import mac_capture
from journeys import setup_ready
OUT=Path('/tmp/squad-round9-review/special')
rows=[]
def catalog(r,free=False,context=1000000):
    handler=r.fixture.server.RequestHandlerClass;original=handler.reply
    data=json.loads((ROOT/'docs/review-kit/fixtures/roster-fits.json').read_text())
    for m in data['data']:
        m['context_length']=context;m['top_provider']['max_completion_tokens']=min(context//2,65536)
        if free:m['pricing']={'prompt':'0','completion':'0'}
    payload=json.dumps(data).encode()
    def reply(h):
        if h.path.endswith('/models'):
            h.send_response(200);h.send_header('Content-Type','application/json');h.send_header('Content-Length',str(len(payload)));h.end_headers();h.wfile.write(payload)
        else:return original(h)
    handler.reply=reply
def run_case(name,size,theme,fn,scenario='modes-a',extra=None,setup=False):
    r=None;row=dict(case=name,size=size,theme=theme)
    try:
        if setup:
            r=Run(BIN,OUT/f'{size[0]}x{size[1]}-{theme}'/name,size,scenario if scenario.startswith('wizard-') else 'wizard-free',True,{'SQUAD_THEME':'light' if theme=='light-matched' else theme},capture_backend='native')
            if theme=='light-matched':
                original_launch=r.launch
                def matched_launch(*a,**kw):
                    original_launch(*a,**kw)
                    target='selected tab of (first window whose id is '+str(r.window)+')'
                    sp.run(['osascript','-e','tell application "Terminal"\nset background color of '+target+' to {58853, 59881, 61680}\nset normal text color of '+target+' to {4112, 5140, 7196}\nend tell'],check=True,timeout=15)
                r.launch=matched_launch
        else:
            # manual.new resolves its module-level output directory.
            import manual
            previous=manual.OUT;manual.OUT=OUT
            try:r=manual.new(name,size,theme,scenario,extra)
            finally:manual.OUT=previous
        row['result']=fn(r);row['completed']=True
    except Exception as e:
        row.update(completed=False,error=str(e))
        if r:
            with contextlib.suppress(Exception):r.shot('unreached')
    finally:
        if r:
            (r.out/'review.json').write_text(json.dumps(row,indent=2))
            if hasattr(r.fixture,'requests'):(r.out/'requests.json').write_text(json.dumps(r.fixture.requests,indent=2))
            r.close()
        rows.append(row);OUT.mkdir(exist_ok=True);(OUT/'results.json').write_text(json.dumps(rows,indent=2))
        print(json.dumps(row),flush=True)
def start(r):r.launch();r.wait('wizard.start');r.shot('start')
def begin(r,text=DEFAULT):
    r.send('Enter',label='build');r.send('Enter',label='input');paste(r,text,'brief');r.send('Enter',label='participants');r.send('Enter',label='start-work')
def chain(r,free):
    catalog(r,free,1000000 if free else 8192);start(r);begin(r)
    trail=[];last=None;end=time.monotonic()+90
    while time.monotonic()<end:
        s=r.state();ident=s.get('id')
        if ident=='setup.picker' and s.get('problem'):
            r.shot('model-change-no-models');r.send('Enter',label='default-cannot-advance');return {'trail':trail,'stalled':r.state(),'reason':'context refusal led to model repair; fixture catalog offered no replacement'}
        if ident=='reader.ready':
            r.shot('prd-reader');trail.append(s);r.send('Enter',label='leave-reader');r.journal.emit('enter-only-chain-completed')
            helpcheck(r,'post-chain-guidance')
            return {'trail':trail,'prd_saved':any(r.results.glob('*prd*.md'))}
        if ident in ('decision.ready','decision.admission','cost.confirmation','failure.ready') and not s.get('saving'):
            signature=(ident,s.get('action'),s.get('outcome'))
            if signature==last:
                r.shot('enter-cannot-advance');return {'trail':trail,'stalled':s}
            last=signature;trail.append(s);r.shot('chain-step');r.send('Enter',label='default-next');time.sleep(.3)
        time.sleep(.04)
    r.shot('chain-deadline');return {'trail':trail,'stalled':r.state()}
def setup(r):
    r.launch();r.wait('setup.key');r.shot('first-run');helpcheck(r,'first-run')
    r.send('Enter',label='empty-key');r.shot('missing-key');helpcheck(r,'missing-key')
    # Use the kit's synthetic credential without exposing its value to output.
    paste(r,r.fixture.env['OPENROUTER_API_KEY'],'pasted-key');helpcheck(r,'pasted-key')
    r.send('Enter',label='validate');r.wait('setup.picker',35);r.shot('picker');helpcheck(r,'picker');r.send('Enter',label='save');r.wait('wizard.start');r.shot('ready');return r.state()
def paid_setup(r):
    r.launch();r.wait('setup.key');r.shot('first-run')
    paste(r,r.fixture.env['OPENROUTER_API_KEY'],'pasted-key');r.send('Enter',label='validate');r.wait('setup.consent');r.shot('paid-consent');helpcheck(r,'paid-consent');r.send('a',label='approve-paid-scan')
    r.wait('setup.picker',35);r.shot('paid-picker');helpcheck(r,'paid-picker');r.send('Enter',label='save-paid-roster');r.wait('wizard.start');r.shot('paid-ready');return r.state()
def failure(r,kind):
    start(r)
    if kind=='member-rate':r.fixture.mode='member-429'
    if kind=='bad-format':r.fixture.mode='member-format';r.fixture.review_kind='tournament'
    if kind=='no-network':r.fixture.mode='dropped'
    if kind=='cancel':r.fixture.mode='cancelled'
    text=DEFAULT if kind!='context' else ('Review the complete plan. '+DEFAULT+'\n')*100
    begin(r,text)
    if kind=='cancel':
        r.wait('contest.running');r.shot('working');helpcheck(r,'working');r.send('C-c',label='cancel-work')
        if r.state().get('surface')=='cancellation':r.send('Enter',label='confirm-cancel')
    end=time.monotonic()+45
    while time.monotonic()<end:
        s=r.state();t=r.tm('capture-pane','-p','-t','review')
        if 'rate limited' in t.lower():r.shot('rate-backoff')
        if s.get('id') in ('decision.ready','failure.ready','decision.admission','cost.confirmation') and not s.get('saving'):break
        time.sleep(.1)
    r.shot('failure-outcome');helpcheck(r,'failure-outcome')
    if kind=='no-network':
        r.quit();r.fixture.mode='happy';r.launch(resume=True);r.shot('quit-and-resume');helpcheck(r,'resume')
        if r.state().get('id') in ('decision.ready','failure.ready'):r.send('r',label='retry-network-restored');finish(r,'tournament');r.shot('recovered')
    return r.state()
def hostile(r):
    start(r);r.send('Enter',label='build');r.send('Enter',label='input')
    text='Emoji 👩🏽‍💻 🚀 ✅; wide 日本語 中文; RTL العربية עברית\n'+('LongUnbrokenWord'*120)+'\n# Heading\n**bold** `code` {"raw":"json"}\n'+DEFAULT
    paste(r,text,'hostile-input');helpcheck(r,'hostile-input');r.send('Enter',label='participants');r.send('Enter',label='run');finish(r,'tournament');r.send('v',label='reader');helpcheck(r,'hostile-reader');r.send('NPage',label='reader-bottom')
    r.send('Escape',label='back');r.send('Escape',label='room');r.send('c',label='chat');paste(r,text,'hostile-chat-draft');helpcheck(r,'hostile-chat-draft');return r.state()
def plain(r):
    try:r.launch()
    except (RuntimeError,TimeoutError):
        if r.window is None:r.window=mac_capture.launch(shlex.join([shutil.which('tmux'),'-L',r.socket,'attach','-t','review']),r.w,r.h)
    r.shot('plain-output');return {'state':r.state(),'exit_code':(r.out/'exit-code').read_text() if (r.out/'exit-code').exists() else None}
def tiny(r):
    start(r)
    target='(first window whose id is '+str(r.window)+')'
    sp.run(['osascript','-e','tell application "Terminal"\nset number of columns of selected tab of '+target+' to 28\nset number of rows of selected tab of '+target+' to 9\nend tell'],check=True,timeout=15)
    time.sleep(.3);r.shot('tiny-root');helpcheck(r,'tiny-root');r.send('Enter',label='tiny-menu');r.send('Enter',label='tiny-input');paste(r,DEFAULT,'tiny-material');r.send('Enter',label='tiny-participants');helpcheck(r,'tiny-participants');return r.state()
if __name__=='__main__':
    for size in [(80,24),(120,36)]:
        for theme in ['dark','light']:
            run_case('setup-paste',size,theme,setup,setup=True)
            run_case('chain-free',size,theme,lambda r:chain(r,True))
            run_case('chain-paid-small',size,theme,lambda r:chain(r,False))
            for kind in ['member-rate','bad-format','context','budget','no-network','cancel']:
                run_case(kind,size,theme,lambda r,k=kind:failure(r,k),scenario='context-refused' if kind=='context' else 'modes-a',extra={'SQUAD_DAILY_MAX_USD':'0.000001'} if kind=='budget' else None)
            run_case('hostile',size,theme,hostile)
            run_case('no-color',size,theme,plain,extra={'NO_COLOR':'1'})
            run_case('term-dumb',size,theme,plain,extra={'TERM':'dumb'})
            run_case('tiny',size,theme,tiny)
