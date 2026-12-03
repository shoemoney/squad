import special as s
from manual import *
from pathlib import Path
import socket,contextlib,json,time
s.OUT=Path('/tmp/squad-round9-review/edges')
def plain(r):
    r.env['SQUAD_PLAIN']='1'
    return s.plain(r)
def no_network(r):
    with socket.socket() as sock:sock.bind(('127.0.0.1',0));port=sock.getsockname()[1]
    r.env['OPENROUTER_BASE_URL']=f'http://127.0.0.1:{port}/api/v1/'
    s.start(r);s.begin(r);time.sleep(1);r.shot('offline-outcome');helpcheck(r,'offline-outcome')
    (r.out/'network-proof.json').write_text(json.dumps({'endpoint':'closed loopback port','external_provider_calls':False},indent=2))
    return r.state()
def unicode(r):
    s.start(r);r.send('Enter',label='build');r.send('Enter',label='input');paste(r,'Emoji 👩🏽‍💻 🚀 ✅; wide 日本語 中文; RTL العربية עברית','unicode-line')
    helpcheck(r,'unicode-line');r.tm('send-keys','-t','review','Home');r.shot('unicode-home');return r.state()
def fault_reader(r,fault):
    s.start(r);r.fixture.mode=fault;r.fixture.review_kind='tournament';s.begin(r);finish(r,'tournament',60)
    (r.out/'requests.json').write_text(json.dumps(r.fixture.requests,indent=2))
    r.send('v',label='result-reader')
    for _ in range(5):r.send('NPage',label='reader-page')
    return r.state()
if __name__=='__main__':
    for size in [(80,24),(120,36)]:
        for theme in ['dark','light-matched']:
            s.run_case('explicit-plain',size,theme,plain)
            s.run_case('offline-connection-refused',size,theme,no_network)
            s.run_case('unicode',size,theme,unicode)
    for fault in ['member-429','member-format']:
        s.run_case(fault+'-reader',(80,24),'dark',lambda r,f=fault:fault_reader(r,f))
