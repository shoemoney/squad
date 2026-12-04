#!/usr/bin/env python3
"""Drive supplied shipping binary in a PTY; no provider command or personal HOME."""
import http.server,threading
import pyte
import argparse,fcntl,hashlib,json,os,pty,select,struct,subprocess,tempfile,termios,time
from pathlib import Path

def observe(binary,enabled):
    prompt='DISTINCTIVE_PRIVATE_PROMPT_7fb61b'
    key='sk-fake-journal-secret-9371abc'
    with tempfile.TemporaryDirectory(prefix='squad-journal-privacy-') as d:
        home=Path(d);journal=home/'journal.jsonl'
        requests=[]
        class Metadata(http.server.BaseHTTPRequestHandler):
            def log_message(self,*args):pass
            def do_GET(self):
                requests.append(('GET',self.path))
                models=[dict(id=id,name='Fixture',context_length=1000000,top_provider=dict(max_completion_tokens=65536),supported_parameters=['reasoning','response_format','structured_outputs'],pricing=dict(prompt='0.000001',completion='0.000002')) for id in ('fixture/member0','fixture/member1','fixture/judge','perplexity/sonar-pro-search')]
                data=json.dumps(dict(data=models)).encode();self.send_response(200);self.send_header('Content-Length',str(len(data)));self.end_headers();self.wfile.write(data)
            def do_POST(self):
                requests.append(('POST',self.path));self.send_error(500)
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Metadata)
        threading.Thread(target=server.serve_forever,daemon=True).start()

        env=dict(HOME=d,PATH='/usr/bin:/bin:/usr/sbin:/sbin',TERM='xterm-256color',SQUAD_PING='off',SQUAD_CATALOG='off',OPENROUTER_API_KEY=key,OPENROUTER_BASE_URL='http://127.0.0.1:9/api/v1/',SQUAD_MODEL_MEMBER0='fixture/member0',SQUAD_MODEL_MEMBER1='fixture/member1',SQUAD_MODEL_PERPLEXITY='perplexity/sonar-pro-search',SQUAD_JUDGE_MODEL='fixture/judge')
        env['OPENROUTER_BASE_URL']=f'http://127.0.0.1:{server.server_port}/api/v1/'
        if enabled:
            env['SQUAD_REVIEW_STATE']=str(journal)
            env['SQUAD_REVIEW_FRAMES']=str(home/'frames.jsonl')
        env['SQUAD_REVIEW_FAULT']='after-init'
        env['SQUAD_REVIEW_MCP_ADMISSION_ERROR']='1'
        settings=home/'privacy.settings'
        settings.write_text('SQUAD_MODEL_MEMBER0=fixture/member0\nSQUAD_MODEL_MEMBER1=fixture/member1\nSQUAD_JUDGE_MODEL=fixture/judge\n')
        seed_env={k:v for k,v in env.items() if not k.startswith('SQUAD_REVIEW_')}
        seed=subprocess.Popen([str(binary),'--env-file',str(settings),'--data-dir',str(home/'room'),'mcp'],env=seed_env,cwd=home,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        def rpc(number,method,params):
            seed.stdin.write(json.dumps(dict(jsonrpc='2.0',id=number,method=method,params=params))+'\n');seed.stdin.flush()
            while True:
                line=seed.stdout.readline()
                assert line,'seed MCP exited'
                value=json.loads(line)
                if value.get('id')==number:return value
        rpc(1,'initialize',dict(protocolVersion='2025-11-25',capabilities={},clientInfo=dict(name='journal-privacy',version='1')))
        seed.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}\n');seed.stdin.flush()
        rpc(2,'tools/call',dict(name='squad_roster',arguments={}))
        seed.stdin.close();seed.wait(timeout=10);seed.stdout.close();seed.stderr.close()
        master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0))
        def terminal_owner():
            os.setsid();fcntl.ioctl(slave,termios.TIOCSCTTY,0)
        p=subprocess.Popen([str(binary),'--env-file',str(settings),'--data-dir',str(home/'room'),'-r','--no-ping','--no-catalog-update'],cwd=home,env=env,stdin=slave,stdout=slave,stderr=slave,preexec_fn=terminal_owner)
        os.close(slave)
        try:
            screen=pyte.Screen(80,24);stream=pyte.Stream(screen)
            until=time.monotonic()+8;sent=False;typed=False;terminal_output=bytearray()
            while time.monotonic()<until and p.poll() is None:
                if select.select([master],[],[],.1)[0]:
                    try:
                        chunk=os.read(master,65536);terminal_output.extend(chunk);stream.feed(chunk.decode(errors="replace"))
                    except OSError:break
                if not sent and time.monotonic()>until-7:
                    os.write(master,b'c');time.sleep(.2);os.write(master,(prompt+' '+key).encode());sent=True
                if journal.exists():
                    records=[json.loads(line) for line in journal.read_text().splitlines()]
                    typed=any(r['state'].get('input_length',0)>=len(prompt) for r in records)
                    if typed:break
            assert sent and p.poll() is None,'default diagnostic exited before input: '+repr(bytes(terminal_output[-1500:]))
            sentinels=[prompt,key,'zQ7vN2xK8mP4','yR9wL3aB6cD5','xS8kJ4fH2gV7']
            if enabled:
                def pump(duration=.3):
                    until=time.monotonic()+duration
                    while time.monotonic()<until:
                        if select.select([master],[],[],.05)[0]:
                            try:stream.feed(os.read(master,65536).decode(errors='replace'))
                            except OSError:break
                def press(data):os.write(master,data);pump()
                def visible(text):
                    until=time.monotonic()+5
                    while text.lower() not in '\n'.join(screen.display).lower() and time.monotonic()<until:pump()
                    assert text.lower() in '\n'.join(screen.display).lower(),'privacy screen not reached: '+text+'\n'+'\n'.join(screen.display)
                press(b'\x15\x10');press(sentinels[0].encode());visible(sentinels[0]);press(b'\x1b')
                press(b'\x06');press(sentinels[3].encode());visible(sentinels[3]);press(b'\x1b')
                press(b'\x15/sessions\r');visible('r rename');press(b'r');visible('Rename session')
                press(b'\x15'+sentinels[2].encode());visible(sentinels[2]);press(b'\x1b');press(b'\x1b')
                press(b'\x15/export room\r');visible('Export');press(b'\x15'+sentinels[4].encode());visible(sentinels[4]);press(b'\x1b')
                press(b'\x1bOP');visible('What can I do here?');press(b'/');press(key.encode());press(b'\x1b');press(b'\x1b')
                pump()
                assert journal.exists() and typed,'journal did not observe typed session input'
                data=journal.read_bytes()+(home/'frames.jsonl').read_bytes()
                for secret in sentinels:
                    for index in range(len(secret)-5):
                        assert secret[index:index+6].encode() not in data,'journal leaked a six-character private substring'
                assert journal.stat().st_mode & 0o077 == 0,'journal not private'
            else:assert not journal.exists(),'unset diagnostic created journal'
            assert not any(method=='POST' for method,path in requests),'privacy probe formed a generation request'
            return dict(enabled=enabled,typed_observed=typed,journal_created=journal.exists(),sensitive_matches=0)
        finally:
            os.close(master)
            if p.poll() is None:p.terminate()
            deadline=time.monotonic()+3
            while p.poll() is None and time.monotonic()<deadline:time.sleep(.02)
            if p.poll() is None:p.kill()
            deadline=time.monotonic()+3
            while p.poll() is None and time.monotonic()<deadline:time.sleep(.02)
            server.shutdown();server.server_close()
            assert p.poll() is not None,'owned privacy process did not stop'

def setup_privacy(binary):
    path_text='pV6nB8cX2mQ9';key_text='sk-zR7wK3hJ8fT2vY6'
    with tempfile.TemporaryDirectory(prefix='squad-setup-journal-') as d:
        home=Path(d);state=home/'state.jsonl';frames=home/'frames.jsonl'
        env=dict(HOME=d,PATH='/usr/bin:/bin:/usr/sbin:/sbin',TERM='xterm-256color',SQUAD_CATALOG='off',SQUAD_PING='off',OPENROUTER_BASE_URL='http://127.0.0.1:9/api/v1/',SQUAD_REVIEW_STATE=str(state),SQUAD_REVIEW_FRAMES=str(frames),SQUAD_REVIEW_FAULT='after-init')
        master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0))
        def owner():os.setsid();fcntl.ioctl(slave,termios.TIOCSCTTY,0)
        p=subprocess.Popen([str(binary),'--env-file',d,'--data-dir',str(home/'room'),'setup'],cwd=d,env=env,stdin=slave,stdout=slave,stderr=slave,preexec_fn=owner);os.close(slave)
        screen=pyte.Screen(80,24);stream=pyte.Stream(screen)
        def pump(duration=.25):
            end=time.monotonic()+duration
            while time.monotonic()<end:
                if select.select([master],[],[],.03)[0]:
                    try:stream.feed(os.read(master,65536).decode(errors='replace'))
                    except OSError:break
        def press(data):os.write(master,data);pump()
        def visible(text):
            end=time.monotonic()+5
            while text.lower() not in '\n'.join(screen.display).lower() and time.monotonic()<end:pump()
            assert text.lower() in '\n'.join(screen.display).lower(),'missing setup screen '+text+'\n'+'\n'.join(screen.display)
        try:
            visible('settings file');press(b'\x1b[B\r');visible('Type an absolute path')
            press(path_text.encode());visible(path_text);press(b'\x1b');press(b'\x1b[A\r')
            visible('OpenRouter');press(key_text.encode());pump()
            assert p.poll() is None,'setup activated default fault hook'
            records=[json.loads(line) for line in state.read_text().splitlines()]
            assert any(r['state']['id']=='setup.destination' for r in records)
            assert any(r['state']['id']=='setup.key' for r in records)
            assert all('input_length' not in r['state'] for r in records),'setup leaked editor/key length'
            data=state.read_bytes()+frames.read_bytes()
            for secret in (path_text,key_text):
                for i in range(len(secret)-5):assert secret[i:i+6].encode() not in data,'setup journal leaked private substring'
            return dict(screens=['setup.destination','setup.key'],sensitive_matches=0,key_length_recorded=False)
        finally:
            os.close(master)
            if p.poll() is None:p.kill()
            end=time.monotonic()+3
            while p.poll() is None and time.monotonic()<end:time.sleep(.02)
            assert p.poll() is not None,'setup privacy process did not stop'

if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('binary',type=Path);args=parser.parse_args()
    binary_bytes=args.binary.read_bytes()
    assert b'SQUAD_REVIEW_FAULT' not in binary_bytes and b'SQUAD_REVIEW_MCP_ADMISSION_ERROR' not in binary_bytes,'shipping binary contains development fault hooks'
    print(json.dumps(dict(binary_sha256=hashlib.sha256(args.binary.read_bytes()).hexdigest(),observations=[observe(args.binary.resolve(),True),observe(args.binary.resolve(),False)],setup=setup_privacy(args.binary.resolve())),indent=2))
