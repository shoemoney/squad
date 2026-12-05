"""Catch short PRD phases too; only invokes displayed F1 Help and Esc close."""
from pathlib import Path
import re,socket,json,time,subprocess
root=Path(__file__).resolve().parent
seen=set()
while not (root/'phase-help-stop').exists() and not (root/'live-finished.json').exists():
    try:text=subprocess.check_output(['tmux','-L','squad-first-run-main','capture-pane','-p','-t','run'],text=True,stderr=subprocess.DEVNULL)
    except subprocess.CalledProcessError:break
    match=re.search(r'\n\s*CONTEST\n\s*BASS ACKWARDS\n\s*([a-z ]+)\n',text)
    if match and match[1] not in seen:
        phase=match[1].strip();seen.add(phase)
        conn=socket.socket(socket.AF_UNIX)
        try:
            conn.connect('/home/shoemoney/.t3/scratch/first-run-main/control.sock')
            conn.sendall(json.dumps({'op':'help_pair','label':'prd-recovery-phase-'+phase.replace(' ','-')}).encode())
            data=b''
            while True:
                chunk=conn.recv(65536)
                if not chunk:break
                data+=chunk
            with (root/'phase-help.jsonl').open('a') as f:f.write(json.dumps({'phase':phase,'help_result':json.loads(data)})+'\n')
        finally:conn.close()
    time.sleep(.2)
