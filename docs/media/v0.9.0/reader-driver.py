#!/usr/bin/python3
"""Transparent PTY recorder helper. Ctrl+Y pages the real reader to Definition of done.
All app bytes pass through unchanged. This avoids a fixed page count when the
candidate moves ledger material into its appendix. No screens are synthesized.
"""
import codecs, fcntl, os, select, signal, struct, sys, termios, time, tty
import pyte
rows, cols, _, _ = struct.unpack('HHHH', fcntl.ioctl(0, termios.TIOCGWINSZ, b'\0'*8))
screen=pyte.Screen(cols, rows); stream=pyte.Stream(screen); decoder=codecs.getincrementaldecoder('utf-8')('replace')
pid, master=os.forkpty()
if pid==0: os.execvp(sys.argv[1],sys.argv[1:])
fcntl.ioctl(master,termios.TIOCSWINSZ,struct.pack('HHHH',rows,cols,0,0))
old=termios.tcgetattr(0); tty.setraw(0); paging=False; pages=0; next_page=0
try:
 while True:
  ready,_,_=select.select([0,master],[],[],.05)
  if master in ready:
   try: data=os.read(master,65536)
   except OSError: break
   if not data: break
   os.write(1,data); stream.feed(decoder.decode(data))
  if 0 in ready:
   data=os.read(0,4096)
   if b'\x19' in data:
    paging=True; pages=0; next_page=time.monotonic()+.2
    data=data.replace(b'\x19',b'')
   data=data.replace(b'\x0f',b'\x1b[F') # Recorder Ctrl+O emits End.
   data=data.replace(b'\x15',b'\x1b[19~') # Recorder Ctrl+U emits F8.
   data=data.replace(b'\x14',b'\x1b[18~') # Ctrl+T transparently emits F7 (VHS lacks F-keys).
   if data: os.write(master,data)
  if paging and time.monotonic()>=next_page:
   text='\n'.join(screen.display).lower()
   heading=next((i for i,line in enumerate(screen.display) if 'definition of done' in line.lower()),None)
   if (heading is not None and heading<=3 and all(mark in text for mark in ['d1','d2','d3'])) or pages>=200: paging=False
   else:
    os.write(master,b'\x1b[B'); pages+=1; next_page=time.monotonic()+.04
finally:
 termios.tcsetattr(0,termios.TCSADRAIN,old)
 try: os.kill(pid,signal.SIGTERM)
 except ProcessLookupError: pass
