"""Open this review's archived binary in an owned offline Terminal.app window."""
import argparse,sys,time,subprocess
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument('--repo',type=Path,default=Path.cwd())
p.add_argument('--binary',type=Path,default=Path.home()/'squad-review-round-11/squad')
p.add_argument('--output',type=Path,required=True)
p.add_argument('--scenario',default='happy')
p.add_argument('--theme',default='dark')
p.add_argument('--columns',type=int,default=80)
p.add_argument('--rows',type=int,default=24)
p.add_argument('--setup',action='store_true')
p.add_argument('--cost-threshold')
a=p.parse_args()
sys.path.insert(0,str(a.repo/'scripts/review-kit/v2'))
from harness import Run
import mac_capture
original=mac_capture.launch
def launch(command,columns,rows):
 window=original(command,columns,rows)
 subprocess.run(['osascript','-e',f'tell application "Terminal"\nset w to first window whose id is {window}\nset bounds of w to {{80,80,{columns*8+120},{rows*16+140}}}\nset number of columns of selected tab of w to {columns}\nset number of rows of selected tab of w to {rows}\nend tell'],check=True,capture_output=True,timeout=15)
 return window
mac_capture.launch=launch
extra={'SQUAD_THEME':a.theme}
if a.cost_threshold is not None:extra['SQUAD_DEBATE_CONFIRM_USD']=a.cost_threshold
r=Run(a.binary,a.output,(a.columns,a.rows),scenario=a.scenario,setup=a.setup,extra=extra,capture_backend='native')
r.env['SQUAD_DATA_DIR']=str(r.state_dir/'data')
try:
 r.launch();r.shot('launch')
 print('Use the newly opened Terminal window. Only synthetic loopback providers are configured.',flush=True)
 while not (r.out/'exit-code').exists():time.sleep(.25)
except KeyboardInterrupt:pass
finally:r.close()
