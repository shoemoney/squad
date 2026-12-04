import json,os,shutil,subprocess as sp,time,uuid
from pathlib import Path
scratch=Path.home()/'squad-build/release-verifier-mac'
archive=scratch/'source/target/distrib/squad-cli-aarch64-apple-darwin.tar.xz'
while not archive.with_suffix('.xz.sha256').exists():time.sleep(2)
work=scratch/'browser';work.mkdir();home=work/'home';home.mkdir()
copy=work/archive.name;shutil.copy2(archive,copy)
attribute='0083;'+format(int(time.time()),'x')+';Safari;'+str(uuid.uuid4()).upper()
sp.run(['/usr/bin/xattr','-w','com.apple.quarantine',attribute,str(copy)],check=True)
evidence=Path.cwd()/'docs/reports/v1.0.0-release-rehearsal-macos/evidence'
record={'quarantine':attribute,'extraction':'Archive Utility via open -a','home':str(home)}
r=sp.run(['/usr/bin/open','-a','Archive Utility',str(copy)],capture_output=True,text=True);record['open']={'exit':r.returncode,'stdout':r.stdout,'stderr':r.stderr}
binary=work/'squad-cli-aarch64-apple-darwin/squad'
for _ in range(60):
 if binary.exists():break
 time.sleep(1)
record['extracted']=binary.exists()
if binary.exists():
 record['attributes']=sp.run(['/usr/bin/xattr','-l',str(binary)],capture_output=True,text=True).stdout
 record['signature']=sp.run(['/usr/bin/codesign','-dv','--verbose=2',str(binary)],capture_output=True,text=True).stderr
 try:
  r=sp.run([str(binary),'--version'],env={'HOME':str(home),'PATH':'/usr/bin:/bin:/usr/sbin:/sbin'},cwd=home,capture_output=True,text=True,timeout=30)
  record['run']={'exit':r.returncode,'stdout':r.stdout,'stderr':r.stderr}
 except sp.TimeoutExpired:record['run']={'timeout':True}
sp.run(['/usr/sbin/screencapture','-x',str(evidence/'quarantine-screen.png')],capture_output=True)
(evidence/'quarantine-rehearsal.json').write_text(json.dumps(record,indent=2)+'\n')
