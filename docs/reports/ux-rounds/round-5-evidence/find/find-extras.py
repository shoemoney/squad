exec(open('/tmp/find-drive.py').read().split("if __name__")[0])
def fresh(scenario='happy',confirm='100'):

 for attempt in range(4):
  if '0:' not in run(T+['list-windows','-t','room']): break
  s.run(T+['send-keys','-t','room:0','C-c']);log(cleanup_ctrl_c=attempt);time.sleep(1)
 if '0:' in run(T+['list-windows','-t','room']): s.run(T+['kill-window','-t','room:0']);log(cleanup_kill_owned_window=True)
 log(fresh=scenario,confirm=confirm)
 s.run(T+['new-window','-t','room:0',f'scripts/offline-room.sh --run --scenario {scenario} --confirm-usd {confirm}'],check=True);s.run(T+['select-window','-t','room:0'],check=True);time.sleep(2)
def gui(*k):
 w=run(['xdotool','search','--name','^r5-find-terminal$']).splitlines()[-1];log(gui_keys=k,window=w)
 s.run(['xdotool','key','--window',w,'--clearmodifiers']+list(k),check=True);time.sleep(.3)
def size(w,h):
 win=run(['xdotool','search','--name','^r5-find-terminal$']).splitlines()[-1];log(gui_resize=[w,h],window=win)
 s.run(['xdotool','windowsize','--usehints',win,str(w),str(h)],check=True);time.sleep(.5)
if __name__=='__main__':exec(os.environ['DO'])
