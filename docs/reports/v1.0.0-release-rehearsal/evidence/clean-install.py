#!/usr/bin/env python3
"""Run as a disposable unprivileged user, with only factory environment."""
import errno,fcntl,json,os,pty,select,struct,subprocess,termios,time
from pathlib import Path
base=['squad','--env-file','/dev/null','--no-ping','--no-catalog-update']
def run(cmd,expected=0):
    p=subprocess.run(cmd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print('$', ' '.join(cmd), '\n'+p.stdout, 'exit=',p.returncode,flush=True)
    if p.returncode!=expected: raise RuntimeError('unexpected exit')
    return p.stdout
run(['bash','/input/install.sh','--version','v1.0.0'])
version=run(['squad','--version'])
assert version.startswith('squad 1.0.0 '),version
run(['squad','--help'])
run(base+['modes'])
# A controlling terminal is required by the setup UI.
pid,fd=pty.fork()
if pid==0:
    fcntl.ioctl(0,termios.TIOCSWINSZ,struct.pack('HHHH',36,120,0,0))
    os.execvp(base[0],base)
os.set_blocking(fd,False)
output=bytearray(); deadline=time.monotonic()+25; sent=False; status=None
while time.monotonic()<deadline:
    ready,_,_=select.select([fd],[],[],0.2)
    if ready:
        try: output.extend(os.read(fd,65536))
        except OSError as e:
            if e.errno!=errno.EIO: raise
    if not sent and any(x in output.lower() for x in (b'setup',b'welcome',b'api key')):
        time.sleep(.5); os.write(fd,b'q'); sent=True
    done,value=os.waitpid(pid,os.WNOHANG)
    if done: status=os.waitstatus_to_exitcode(value);break
if status is None:
    os.kill(pid,9);os.waitpid(pid,0)
os.close(fd)
print('PTY transcript:',output.decode(errors='replace'),'\nPTY exit=',status,'quit sent=',sent,flush=True)
assert sent and status==0, 'setup did not quit cleanly'
run(['bash','/input/install.sh','--uninstall'])
assert not Path.home().joinpath('.local/bin/squad').exists()
# Names only: never read config/key file contents.
print('Remaining paths:',json.dumps(sorted(str(p.relative_to(Path.home())) for p in Path.home().rglob('*'))),flush=True)
