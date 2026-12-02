from drive import *
for sig in [signal.SIGINT,signal.SIGTERM,signal.SIGKILL]:
 r=Room('slow',delay=2500);s=r.s;tag='stream-'+sig.name
 enter(s,'@member0 @member1 Why test software?');time.sleep(2.59);r.p.send_signal(signal.SIGSTOP);log(provider_paused=r.p.pid);time.sleep(.2);cap(s,tag+'--before')
 pid=r.pid();os.kill(pid,sig);log(signal=sig.name,pid=pid);time.sleep(1);cap(s,tag+'--exit');r.p.send_signal(signal.SIGCONT);tm('kill-session','-t',s);r.launch(resume=True);time.sleep(6);cap(s,tag+'--resumed');enter(s,'@member0 after interruption');time.sleep(4);cap(s,tag+'--next');r.close()
