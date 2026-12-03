import io,json,threading,time
from pathlib import Path
import special as s
from manual import helpcheck,finish,DEFAULT
s.OUT=Path('/tmp/squad-round9-review/advanced-help')
def cost(r):
    r.env['SQUAD_DEBATE_CONFIRM_USD']='0.000001';s.start(r);s.begin(r);r.wait('cost.confirmation');r.shot('cost-confirmation');helpcheck(r,'cost-confirmation');r.send('y',label='approve-cost');finish(r,'tournament');return r.state()
def quit_draft(r):
    s.start(r);r.send('c',label='chat');r.send(text='Keep this unsent synthetic draft',label='unsent-draft');r.send('C-c',label='quit-confirmation');r.shot('quit-state');helpcheck(r,'quit-state');r.send('Enter',label='quit-default');r.shot('after-default');return {'state':r.state(),'exited':(r.out/'exit-code').exists()}
def setup_quit(r):
    r.launch();r.wait('setup.key');r.send('Escape',label='setup-quit');r.shot('setup-quit-options');helpcheck(r,'setup-quit');r.send('Enter',label='continue-setup-default');r.shot('continued-setup');return r.state()
def patch(r):
    s.catalog(r,True);s.start(r);s.begin(r);finish(r,'tournament');r.send('Enter',label='blow-admission')
    if r.state().get('id')=='decision.admission':r.send('Enter',label='approve-blow')
    finish(r,'blow_it_up')
    gate=threading.Event();owner=r.fixture;handler=owner.server.RequestHandlerClass;original=handler.reply
    def reply(h):
        if h.path.endswith('/chat/completions'):
            body=h.rfile.read(int(h.headers.get('Content-Length',0)));h.rfile=io.BytesIO(body)
            if json.loads(body).get('stream'):
                while not gate.is_set() and not owner.closing.wait(.02):pass
        return original(h)
    handler.reply=reply
    try:
        r.send('Enter',label='patch-admission');r.shot('patch-preview');helpcheck(r,'patch-preview')
        if r.state().get('id')=='decision.admission':r.send('Enter',label='approve-patch')
        r.shot('patch-running');helpcheck(r,'patch-running');gate.set();finish(r,'patch');r.shot('patch-result');helpcheck(r,'patch-result');r.send('v',label='patch-reader');helpcheck(r,'patch-reader');return r.state()
    finally:gate.set()
for size in [(80,24),(120,36)]:
    for theme in ['dark','light-matched']:
        s.run_case('cost-help',size,theme,cost)
        s.run_case('quit-draft-help',size,theme,quit_draft)
        s.run_case('setup-quit-help',size,theme,setup_quit,setup=True)
        s.run_case('patch-help',size,theme,patch)
(s.OUT/'done').write_text('done\n')
