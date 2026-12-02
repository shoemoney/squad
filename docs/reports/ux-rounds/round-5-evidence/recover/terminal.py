from drive import *
r=Room('fail-once-500',size=(80,24));s=r.s
tm('set-option','-g','status','off')
env=os.environ.copy();env['DISPLAY']=':1'
x=sp.Popen(['xterm','-title','ux5-recover-owned-window','-geometry','80x24','-e','tmux','-L',SOCK,'attach-session','-t',s],env=env,stdout=sp.DEVNULL,stderr=(E/'xterm-log.txt').open('w'))
time.sleep(3)
try:
 wid=sp.check_output(['xdotool','search','--name','^ux5-recover-owned-window$'],env=env,text=True).splitlines()[-1];log(window=wid,xterm_pid=x.pid)
 # Directed X events on the specific owned window, no global focus changes.
 def xkeys(*keys):
  sp.run(['xdotool','key','--window',wid,*keys],env=env,check=True);log(window=wid,xdotool_keys=keys);time.sleep(.5)
 sp.run(['xdotool','type','--window',wid,'--clearmodifiers','@member0 @member1 Why test software?'],env=env,check=True);log(window=wid,xdotool_type='@member0 @member1 Why test software?');xkeys('Return');time.sleep(7)
 cap(s,'terminal--failed');sp.run(['import','-window',wid,str(E/'terminal--failed.png')],env=env,check=True)
 key(s,'F6','Up','Up');time.sleep(.4);cap(s,'terminal--selected');key(s,'t');time.sleep(.2);cap(s,'terminal--retrying');time.sleep(5);cap(s,'terminal--retried');sp.run(['import','-window',wid,str(E/'terminal--retried.png')],env=env,check=True)
finally:
 x.terminate();x.wait(timeout=5);r.close()
