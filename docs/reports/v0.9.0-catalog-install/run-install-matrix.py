import subprocess, pathlib, sys, time
out=pathlib.Path.cwd()/'docs/reports/v0.9.0-catalog-install'
smoke=r'''import os, pty, subprocess, select, time, fcntl, termios, struct
master, slave = pty.openpty()
fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 32, 120, 0, 0))
env=dict(os.environ, TERM='xterm-256color', SQUAD_CATALOG='off')
p=subprocess.Popen(['squad'],stdin=slave,stdout=slave,stderr=slave,env=env,start_new_session=True)
os.close(slave)
data=b''
end=time.monotonic()+12
try:
 while time.monotonic()<end:
  if select.select([master],[],[],0.2)[0]:
   try: data+=os.read(master,65536)
   except OSError: break
  if b'key' in data.lower() and (b'OpenRouter' in data or b'OPENROUTER' in data):
   time.sleep(.5)
   while select.select([master],[],[],0)[0]: data+=os.read(master,65536)
   break
finally:
 p.terminate()
 try: p.wait(timeout=3)
 except subprocess.TimeoutExpired: p.kill(); p.wait()
 os.close(master)
print(data.decode(errors='replace'))
assert b'key' in data.lower() and b'OpenRouter' in data, 'key prompt not observed'
print('PASS: first-run key screen observed; no key entered; network disconnected.')
'''
(out/'first-run-probe.py').write_text(smoke)
failures=[]
for image in ['debian:stable-slim','ubuntu:24.04','fedora:latest']:
 for method in (sys.argv[1:] or ['archive','installer']):
  name='squad-proof-'+image.split(':')[0]+'-'+method
  logfile=out/(name+'.log')
  with logfile.open('w') as log:
   def run(args, check=True):
    log.write('$ '+' '.join(args)+'\n'); log.flush()
    result=subprocess.run(args,stdout=log,stderr=subprocess.STDOUT)
    log.write(f'[exit {result.returncode}]\n');log.flush()
    if check and result.returncode: raise RuntimeError(str(args))
   try:
    run(['docker','run','-d','--name',name,'--cpus=1','--memory=768m',image,'sleep','infinity'])
    run(['docker','exec',name,'sh','-c','command -v curl; command -v xz; command -v rustc'],False)
    if image.startswith('fedora'):
     provision='dnf install -y curl xz tar python3 shadow-utils util-linux && useradd -m tester'
    else:
     provision='apt-get update && apt-get install -y --no-install-recommends ca-certificates curl xz-utils python3 util-linux passwd && useradd -m tester'
    run(['docker','exec',name,'sh','-c',provision])
    run(['docker','cp',str(out/'first-run-probe.py'),name+':/tmp/probe.py'])
    common='set -eux; cd /home/tester; test "$(id -u)" -ne 0; ! command -v rustc; export PATH="$HOME/.local/bin:$PATH"; '
    if method=='archive':
     cmd=common+'''curl -fSLO https://github.com/shoemoney/squad/releases/download/v0.8.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz; curl -fSLO https://github.com/shoemoney/squad/releases/download/v0.8.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz.sha256; sha256sum -c squad-cli-x86_64-unknown-linux-gnu.tar.xz.sha256; tar -xJf squad-cli-x86_64-unknown-linux-gnu.tar.xz; if install -m 0755 squad-cli-x86_64-unknown-linux-gnu/squad ~/.local/bin/squad; then echo 'Original README install succeeded'; else echo 'Original README needs mkdir -p ~/.local/bin'; fi; mkdir -p ~/.local/bin; install -m 0755 squad-cli-x86_64-unknown-linux-gnu/squad ~/.local/bin/squad'''
    else:
     cmd=common.replace('export PATH="$HOME/.local/bin:$PATH"; ', '')+'''curl -fsSLO https://raw.githubusercontent.com/shoemoney/squad/main/install.sh; sha256sum install.sh; bash install.sh --version v0.8.0'''
    run(['docker','exec','-u','tester',name,'bash','-c',cmd])
    run(['docker','network','disconnect','bridge',name])
    run(['docker','exec','-u','tester',name,'bash','-c',common+'squad --version; squad --help; python3 /tmp/probe.py'])
    print(name,'PASS',flush=True)
   except Exception as e:
    failures.append(name)
    print(name,'FAIL',e,flush=True)
   finally: run(['docker','rm','-f',name],False)

if failures:
 print("Failed install cases: "+", ".join(failures),file=sys.stderr)
raise SystemExit(1 if failures else 0)
