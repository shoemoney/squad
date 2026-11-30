from drive import *
r=Room('fail-once-500');tm('kill-session','-t',r.s)
env=os.environ.copy();env['DISPLAY']=':1'
x=sp.Popen(['xterm','-title','ux5-recover-direct','-geometry','80x24','-e','bash',str(r.script)],env=env,stdout=sp.DEVNULL,stderr=(E/'direct-xterm-log.txt').open('w'));time.sleep(3)
try:
 wid=sp.check_output(['xdotool','search','--name','^ux5-recover-direct$'],env=env,text=True).splitlines()[-1];log(window=wid,direct_xterm=x.pid)
 def k(*ks):sp.run(['xdotool','key','--window',wid,*ks],env=env,check=True);log(window=wid,xdotool_keys=ks);time.sleep(.4)
 sp.run(['xdotool','type','--window',wid,'--clearmodifiers','@member0 @member1 Why test software?'],env=env,check=True);log(window=wid,xdotool_type='@member0 @member1 Why test software?');k('Return');time.sleep(6)
 def shot(n):sp.run(['import','-window',wid,str(E/('direct--'+n+'.png'))],env=env,check=True)
 shot('failed');k('F6','Up','Up');shot('selected');k('t');shot('retrying');time.sleep(4);shot('retried');k('ctrl+c')
finally:x.terminate();x.wait(timeout=5);r.close()
