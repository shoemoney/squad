import tty,termios,sys,select,time,pathlib
old=termios.tcgetattr(0);tty.setraw(0);data=b'';end=time.time()+3
try:
 while time.time()<end:
  if select.select([sys.stdin],[],[],.1)[0]:data+=sys.stdin.buffer.read1(256)
finally:termios.tcsetattr(0,termios.TCSADRAIN,old)
pathlib.Path('/tmp/find-keybytes').write_text(data.hex(' '))
