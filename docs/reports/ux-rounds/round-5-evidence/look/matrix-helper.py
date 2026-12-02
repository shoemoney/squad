from review import *
def send(name,*keys):tm('send-keys','-t',name,*keys);time.sleep(.25)
def literal(name,text):tm('send-keys','-t',name,'-l',text)
for theme in ['dark','light','mono','16']:
 for w,h in [(80,24),(100,30),(140,42)]:
  name=f'q-{theme}{w}';wid=start(name,theme,w,h);time.sleep(1)
  cap(name,wid,'empty');send(name,'F1');cap(name,wid,'help');send(name,'Escape');send(name,'C-p');cap(name,wid,'palette');send(name,'Escape')
  literal(name,'@all hello');send(name,'Enter');time.sleep(1);cap(name,wid,'replies')
  if w==80:
   send(name,'F6');send(name,'F2');cap(name,wid,'models');send(name,'Escape');send(name,'F12');cap(name,wid,'diagnostics');send(name,'Escape')
  close(name,wid)
