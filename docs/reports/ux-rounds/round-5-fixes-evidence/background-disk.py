from drive import *
import shutil, urllib.request
r=Room('stream-barrier');s=r.s
key(s,'C-c');time.sleep(1);tm('kill-session','-t',s)
data=r.root/'data';backup=r.root/'backup';data.rename(backup);data.mkdir()
sp.run(['sudo','-n','mount','-t','tmpfs','-o','size=32m,mode=0700,uid='+str(os.getuid()),'tmpfs',str(data)],check=True)
try:
 shutil.copytree(backup,data,dirs_exist_ok=True);r.launch(resume=True);s=r.s
 enter(s,'@member0 background write interruption')
 for _ in range(100):
  if 'FIRST_TOKEN' in tm('capture-pane','-p','-t',s):break
  time.sleep(.1)
 else:raise AssertionError('no first token')
 cap(s,'after-background-disk-before-full')
 try:
  with (data/'owned-filler').open('wb',buffering=0) as f:
   while True:f.write(b'x'*65536)
 except OSError as e:log(background_full_disk=str(e))
 urllib.request.urlopen(r.env['OPENROUTER_BASE_URL'].replace('api/v1/','fixture/release')).read()
 time.sleep(3);cap(s,'after-background-disk-full');key(s,'F1');time.sleep(.2);cap(s,'after-background-disk-help');key(s,'Escape')
 (data/'owned-filler').unlink();key(s,'C-c');time.sleep(2);tm('kill-session','-t',s);r.launch(resume=True);time.sleep(4);cap(s,'after-background-disk-reopened')
 enter(s,'@member0 after repaired background write');time.sleep(3);cap(s,'after-background-disk-next')
finally:
 r.close();sp.run(['sudo','-n','umount',str(data)],check=True)
