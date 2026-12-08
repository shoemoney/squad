from drive import *
# Invoked ONLY under sudo unshare -m -n --propagation private, then sudo -u shoemoney.
(E/'namespace.txt').write_text(sp.check_output(['readlink','/proc/self/ns/net','/proc/self/ns/mnt'],text=True))
r=Room('happy',size=(140,42));s=r.s
key(s,'C-c');time.sleep(2);tm('kill-session','-t',s)
data=r.root/'data';backup=r.root/'backup';data.rename(backup);data.mkdir()
sp.run(['sudo','-n','mount','-t','tmpfs','-o','size=32m,mode=0700,uid='+str(os.getuid()),'tmpfs',str(data)],check=True)
import shutil
shutil.copytree(backup,data,dirs_exist_ok=True)
r.launch(resume=True,size=(140,42));enter(s,'@member0 before full disk');time.sleep(4);cap(s,'disk--before')
try:
 with (data/'owned-filler').open('wb', buffering=0) as f:
  while True:f.write(b'x'*65536)
except OSError as e:log(full_disk=str(e))
log(df=sp.check_output(['df','-h',str(data)],text=True));enter(s,'@member0 after full disk');time.sleep(4);cap(s,'disk--full');key(s,'F1');time.sleep(.3);cap(s,'disk--help');key(s,'Escape')
(data/'owned-filler').unlink();log(disk='filler removed');key(s,'Enter');time.sleep(5);cap(s,'disk--freed')
key(s,'C-c');time.sleep(2);tm('kill-session','-t',s);r.launch(resume=True,size=(140,42));cap(s,'disk--restart');r.close()
sp.run(['sudo','-n','umount',str(data)],check=True)
