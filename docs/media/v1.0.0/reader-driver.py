#!/usr/bin/python3
"""Forward unchanged app output; map VHS control keys to terminal function keys."""
import fcntl,os,select,signal,struct,sys,termios,tty
size=fcntl.ioctl(0,termios.TIOCGWINSZ,b'\0'*8)
pid,master=os.forkpty()
if pid==0: os.execvp(sys.argv[1],sys.argv[1:])
fcntl.ioctl(master,termios.TIOCSWINSZ,size)
old=termios.tcgetattr(0);tty.setraw(0)
try:
 while True:
  ready,_,_=select.select([0,master],[],[],.05)
  if master in ready:
   try: data=os.read(master,65536)
   except OSError: break
   if not data: break
   os.write(1,data)
  if 0 in ready:
   data=os.read(0,4096)
   if not data: break
   # VHS has no native function-key command.
   for control,key in [(b'\x0c',b'\x1bOP'),(b'\x14',b'\x1b[18~'),(b'\x15',b'\x1b[19~'),(b'\x0f',b'\x1b[F')]:
    data=data.replace(control,key)
   os.write(master,data)
finally:
 termios.tcsetattr(0,termios.TCSADRAIN,old)
 try: os.kill(pid,signal.SIGTERM)
 except ProcessLookupError: pass
 os.close(master)
