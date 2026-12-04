#!/usr/bin/env python3
"""Drive supplied shipping binary in a PTY; no provider command or personal HOME."""
import argparse,fcntl,hashlib,json,os,pty,select,struct,subprocess,tempfile,termios,time
from pathlib import Path

def observe(binary,enabled):
    prompt='DISTINCTIVE_PRIVATE_PROMPT_7fb61b'
    key='sk-fake-journal-secret-9371abc'
    with tempfile.TemporaryDirectory(prefix='squad-journal-privacy-') as d:
        home=Path(d);journal=home/'journal.jsonl'
        env=dict(HOME=d,PATH='/usr/bin:/bin:/usr/sbin:/sbin',TERM='xterm-256color',SQUAD_PING='off',SQUAD_CATALOG='off',OPENROUTER_API_KEY=key,OPENROUTER_BASE_URL='http://127.0.0.1:9/api/v1/')
        if enabled:
            env['SQUAD_REVIEW_STATE']=str(journal)
            env['SQUAD_REVIEW_FRAMES']=str(home/'frames.jsonl')
        env['SQUAD_REVIEW_FAULT']='after-init'
        env['SQUAD_REVIEW_MCP_ADMISSION_ERROR']='1'
        master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0))
        p=subprocess.Popen([str(binary),'--env-file','/dev/null','--data-dir',str(home/'room'),'--no-ping','--no-catalog-update'],cwd=home,env=env,stdin=slave,stdout=slave,stderr=slave,start_new_session=True)
        os.close(slave)
        try:
            until=time.monotonic()+8;sent=False;typed=False
            while time.monotonic()<until and p.poll() is None:
                if select.select([master],[],[],.1)[0]:
                    try:os.read(master,65536)
                    except OSError:break
                if not sent and time.monotonic()>until-7:
                    os.write(master,b'c');time.sleep(.2);os.write(master,(prompt+' '+key).encode());sent=True
                if journal.exists():
                    records=[json.loads(line) for line in journal.read_text().splitlines()]
                    typed=any(r['state'].get('input_length',0)>=len(prompt) for r in records)
                    if typed:break
            assert sent and p.poll() is None,'default diagnostic activated a fault or session exited before input'
            if enabled:
                assert journal.exists() and typed,'journal did not observe typed session input'
                data=journal.read_bytes()+(home/'frames.jsonl').read_bytes()
                for secret in (prompt,key):
                    for index in range(len(secret)-5):
                        assert secret[index:index+6].encode() not in data,'journal leaked a six-character private substring'
                assert journal.stat().st_mode & 0o077 == 0,'journal not private'
            else:assert not journal.exists(),'unset diagnostic created journal'
            return dict(enabled=enabled,typed_observed=typed,journal_created=journal.exists(),sensitive_matches=0)
        finally:
            if p.poll() is None:p.terminate()
            try:p.wait(timeout=5)
            except subprocess.TimeoutExpired:p.kill();p.wait()
            os.close(master)

if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('binary',type=Path);args=parser.parse_args()
    binary_bytes=args.binary.read_bytes()
    assert b'SQUAD_REVIEW_FAULT' not in binary_bytes and b'SQUAD_REVIEW_MCP_ADMISSION_ERROR' not in binary_bytes,'shipping binary contains development fault hooks'
    print(json.dumps(dict(binary_sha256=hashlib.sha256(args.binary.read_bytes()).hexdigest(),observations=[observe(args.binary.resolve(),True),observe(args.binary.resolve(),False)]),indent=2))
