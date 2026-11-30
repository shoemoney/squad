import os,tty,time,select
tty.setraw(0)
b=b""
end=time.time()+8
while time.time()<end:
 if select.select([0],[],[],.2)[0]:b+=os.read(0,256)
open('/home/shoemoney/.t3/worktrees/Squad/docs-ux-round-5-recover-51d2a6837197eeab/docs/reports/ux-rounds/round-5-evidence/recover/xterm-key-bytes.txt',"w").write(repr(b))
