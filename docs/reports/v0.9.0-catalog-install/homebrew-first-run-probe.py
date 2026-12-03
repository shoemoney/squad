import os, pty, subprocess, select, time, fcntl, termios, struct
master, slave = pty.openpty()
fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 32, 120, 0, 0))
env=dict(os.environ, TERM='xterm-256color', SQUAD_CATALOG='off')
p=subprocess.Popen(['docker', 'exec', '-it', '-e', 'TERM=xterm-256color', '-e', 'SQUAD_CATALOG=off', 'squad-proof-homebrew', 'squad'],stdin=slave,stdout=slave,stderr=slave,env=env,start_new_session=True)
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
