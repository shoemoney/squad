from drive import *
for sig in [signal.SIGINT,signal.SIGTERM,signal.SIGKILL]:
 r=Room('slow',delay=4000);s=r.s;tag='signal-'+sig.name
 enter(s,'@member0 @member1 Why test software?');time.sleep(4.5);cap(s,tag+'--before')
 pid=r.pid();log(signal=sig.name,pid=pid,root=str(r.root));os.kill(pid,sig);time.sleep(2);cap(s,tag+'--exit')
 tm('kill-session','-t',s);r.launch(resume=True);time.sleep(12);cap(s,tag+'--resumed');enter(s,'@member0 hello after restart');time.sleep(12);cap(s,tag+'--next-request');r.close()
r=Room('slow',size=(140,42),delay=1500);s=r.s
enter(s,'@all $survey Why test software?');time.sleep(2);cap(s,'survey--progress')
for w,h in [(20,5),(180,60),(40,10),(80,24),(140,42)]*6:tm('resize-window','-t',s,'-x',str(w),'-y',str(h));log(session=s,resize=[w,h])
time.sleep(12);cap(s,'survey--after-resize');key(s,'F1');time.sleep(.4);cap(s,'survey--help');key(s,'Escape');time.sleep(.3)
# An independent process against exactly the first room's data, still fixture-only.
other='second';tm('new-session','-d','-s',other,'-x','80','-y','24','bash '+str(r.script));time.sleep(3);cap(other,'second-instance--locked');tm('kill-session','-t',other)
payload='huge paste '+('x'*200000);tm('load-buffer','-',input=payload);log(session=s,paste_generator="'huge paste '+('x'*200000)",bytes=len(payload));tm('paste-buffer','-p','-r','-t',s);time.sleep(3);cap(s,'paste--composing');key(s,'Enter');time.sleep(4);cap(s,'paste--submitted');key(s,'C-u');enter(s,'@member0 small next message');time.sleep(5);cap(s,'paste--next');r.close()
# Fresh non-writable data directory: ordinary owner process, no elevated app.
r=Room('happy');s=r.s;key(s,'C-c');time.sleep(2);tm('kill-session','-t',s)
for p in (r.root/'data').rglob('*'):
 if p.is_file():p.chmod(0o400)
(r.root/'data').chmod(0o500);log(readonly=str(r.root/'data'));r.launch(resume=True);cap(s,'readonly--startup')
(r.root/'data').chmod(0o700)
for p in (r.root/'data').rglob('*'):
 if p.is_file():p.chmod(0o600)
tm('kill-session','-t',s);r.launch(resume=True);cap(s,'readonly--recovered');r.close()
