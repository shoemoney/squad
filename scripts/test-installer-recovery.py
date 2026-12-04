#!/usr/bin/env python3
"""Recovery probes adapted from mediabox 9e82a14a3 failure-probes.py. Real HTTP/hash/filesystems; no product compilation."""
import hashlib,http.server,io,json,os,shlex,subprocess,tarfile,tempfile,threading
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
import sys
_evidence=tempfile.TemporaryDirectory(prefix='squad-recovery-evidence-') if len(sys.argv)<2 else None
EVIDENCE=Path(sys.argv[1] if len(sys.argv)>1 else _evidence.name); EVIDENCE.mkdir(parents=True,exist_ok=True)
ARCHIVE='squad-cli-x86_64-unknown-linux-gnu.tar.xz'
requests=[]
source=(ROOT/'install.sh').read_bytes()
cut=source[:source.rfind(b'main "$@"')]+b'main'
class Server(http.server.SimpleHTTPRequestHandler):
    def log_message(self,*args):pass
    def do_GET(self):
        requests.append(self.path)
        if self.path=='/cut/install.sh':
            self.send_response(200); self.send_header('Content-Length',str(len(source)));self.end_headers()
            self.wfile.write(cut);self.wfile.flush();self.close_connection=True;return
        super().do_GET()
with tempfile.TemporaryDirectory(prefix='squad-real-failures-') as temp:
    root=Path(temp); mirror=root/'mirror';mirror.mkdir()
    payload=b"#!/bin/bash\nprintf 'squad 1.0.0\\n'\n"
    with tarfile.open(mirror/ARCHIVE,'w:xz') as archive:
        member=tarfile.TarInfo('squad-cli-x86_64-unknown-linux-gnu/squad');member.size=len(payload);member.mode=0o755
        archive.addfile(member,io.BytesIO(payload))
    digest=hashlib.sha256((mirror/ARCHIVE).read_bytes()).hexdigest()
    sidecar=mirror/(ARCHIVE+'.sha256');sidecar.write_text(digest+'  '+ARCHIVE+'\n')
    handler=lambda *a,**k:Server(*a,directory=str(root),**k)
    server=http.server.ThreadingHTTPServer(('127.0.0.1',0),handler)
    thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
    url=f'http://127.0.0.1:{server.server_port}'
    results=[]
    def script(p,text):p.parent.mkdir(parents=True,exist_ok=True);p.write_text('#!/bin/bash\n'+text);p.chmod(0o755)
    def case(name,args=None,command=None,prepare=None,expect=1,choices=True,state=None):
        home=root/name;home.mkdir();dest=home/'bin';env=dict(HOME=str(home),PATH='/usr/bin:/bin:/usr/sbin:/sbin',SHELL='/bin/bash',SQUAD_VERSION='v1.0.0',SQUAD_BASE_URL=url+'/mirror',NO_COLOR='1',LC_ALL='C')
        context=dict(home=home,dest=dest,env=env)
        if prepare:prepare(context)
        argv=command(context) if command else ['/bin/bash',str(ROOT/'install.sh'),'--dir',str(context['dest'])]+(args or [])
        request_start=len(requests)
        p=subprocess.run(argv,cwd=home,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=45)
        kept=state(context) if state else not (context['dest']/'squad').exists()
        labels='A —' in p.stdout and 'B —' in p.stdout and p.stdout.count('(recommended)')==1
        row=dict(case=name,command=shlex.join(argv),exit=p.returncode,expected_exit=expect,state_ok=bool(kept),choices_required=choices,choices_ok=labels,requests=requests[request_start:],output=p.stdout)
        row['pass']=p.returncode==expect and bool(kept) and (not choices or labels)
        results.append(row);(EVIDENCE/(name+'.txt')).write_text('$ '+row['command']+'\n'+p.stdout+f'\nEXIT={p.returncode}\nSTATE_OK={kept}\nLABELLED_CHOICES={labels}\n')
        print(json.dumps({k:v for k,v in row.items() if k not in ('output','command')},sort_keys=True),flush=True)
        return context
    # F1: literal doc recipe, changing only the URL origin to this loopback mirror.
    text=(ROOT/'docs/install.md').read_text().split('## 📥 Manual archive',1)[1].split('## From source',1)[0]
    blocks=[part.split('```',1)[0] for part in text.split('```bash\n')[1:]]
    block=next(b for b in blocks if 'x86_64-unknown-linux-gnu' in b)
    sidecar.write_text('0'*64+'  '+ARCHIVE+'\n')
    manual=lambda c:['/bin/bash','-c',block.replace('https://github.com/shoemoney/squad/releases/download/v1.0.0',url+'/mirror')]
    case('F1-manual-checksum',command=manual,state=lambda c:not(c['home']/'.local/bin/squad').exists() and not(c['home']/'squad-cli-x86_64-unknown-linux-gnu').exists())
    sidecar.write_text(digest+'  '+ARCHIVE+'\n')
    case('F1-manual-download',command=lambda c:['/bin/bash','-c',block.replace('https://github.com/shoemoney/squad/releases/download/v1.0.0',url+'/missing')],expect=22,state=lambda c:not(c['home']/'.local/bin/squad').exists())
    def newer(c):script(c['dest']/'squad',"printf 'squad 2.0.0\\n'\n");c['before']=(c['dest']/'squad').read_bytes()
    unchanged=lambda c:(c['dest']/'squad').read_bytes()==c['before'] and sorted(p.name for p in c['dest'].iterdir())==['squad']
    def cut_command(c):
        command='curl -fsSL '+shlex.quote(url+'/cut/install.sh')+' | bash -s -- --uninstall --dir '+shlex.quote(str(c['dest']))+'; status=("${PIPESTATUS[@]}"); printf "curl_exit=%s bash_exit=%s\\n" "${status[0]}" "${status[1]}"; exit "${status[1]}"'
        return ['/bin/bash','-c',command]
    case('F9-http-cut-after-main',prepare=newer,command=cut_command,expect=2,state=unchanged)
    server.shutdown();thread.join();server.server_close()
    (EVIDENCE/'results.json').write_text(json.dumps(results,indent=2)+'\n')

    print('TOTAL',len(results),'PASS',sum(r['pass'] for r in results),'FAIL',sum(not r['pass'] for r in results))

raise SystemExit(0 if all(r['pass'] for r in results) else 1)
