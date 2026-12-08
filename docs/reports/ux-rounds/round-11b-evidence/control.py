import os,sys,json,subprocess as sp,time,shlex,re
from pathlib import Path
ROOT=Path(__file__).parent
REPO=Path("/Users/shoemoney/.t3/worktrees/Squad/docs-ux-round-11b-a4b1c14b8018e83a")
sys.path.insert(0,str(REPO/"scripts/review-kit/v2"))
import mac_capture
SOCKET="squad-round-11b"
def tm(*a):return sp.check_output(["/opt/homebrew/bin/tmux","-L",SOCKET,*a],text=True)
def state():return json.loads((ROOT/"active.json").read_text())
def save(d):(ROOT/"active.json").write_text(json.dumps(d,indent=2))
def capture(label):
 d=state();out=Path(d["path"]);time.sleep(.4)
 mac_capture.capture(d["window"],out/(label+".png"))
 (out/(label+".txt")).write_text(tm("capture-pane","-p","-t",d["name"]))
 print(out/(label+".png"));print((out/(label+".txt")).read_text())
def close():
 d=state()
 sp.run(["/opt/homebrew/bin/tmux","-L",SOCKET,"send-keys","-t",d["name"],"C-c"],capture_output=True);time.sleep(.4)
 mac_capture.close(d["window"])
 sp.run(["/opt/homebrew/bin/tmux","-L",SOCKET,"kill-session","-t",d["name"]],capture_output=True)
 (ROOT/"active.json").unlink()
a=sys.argv[1:]
if a[0]=="new":
 name=a[1];w=int(a[2]);h=int(a[3]);theme=a[4];kind=a[5] if len(a)>5 else "fixture"
 out=ROOT/name;out.mkdir();home=out/"home";home.mkdir();cwd=out/"cwd";cwd.mkdir()
 binary=ROOT/"squad"
 env={"HOME":str(home),"PATH":"/opt/homebrew/bin:/usr/bin:/bin","TERM":"xterm-256color","LANG":"en_US.UTF-8","SQUAD_FX":"off"}
 if theme!="default":env["SQUAD_THEME"]=theme
 if theme=="no-color":env.pop("SQUAD_THEME");env["NO_COLOR"]="1"
 exports={k:shlex.split(v)[0] for k,v in re.findall(r"^export (\w+)=(.*)$",(ROOT/(kind.split(":",1)[1]+"-provider.txt" if kind.startswith("case:") else "wizard-provider.txt" if kind=="setup" else "provider.txt")).read_text(),re.M)} if (ROOT/"provider.txt").exists() else {}
 if kind=="fixture" or kind in ("plain",) or kind.startswith(("resume:","newstore:","case:")):env.update(exports)
 else:env['OPENROUTER_BASE_URL']=exports.get('OPENROUTER_BASE_URL','http://127.0.0.1:9/api/v1/')
 if (ROOT/(name+"-extra.json")).exists():env.update(json.loads((ROOT/(name+"-extra.json")).read_text()))
 args=[str(binary)]
 if kind=="setup" or name.startswith("setup-"):
  args=[str(binary),"setup"];env.pop("OPENROUTER_API_KEY",None)
 if kind.startswith("newstore:"):args += ["--data-dir",str(ROOT/kind.split(":",1)[1]/"home/Library/Application Support/squad")]
 if kind.startswith("resume:"):args += ["--data-dir",str(ROOT/kind.split(":",1)[1]/"home/Library/Application Support/squad"),"-r"]
 if (ROOT/(name+"-args.json")).exists():args+=json.loads((ROOT/(name+"-args.json")).read_text())
 if kind=="plain":args.append("--plain")
 command=shlex.join(["env","-i",*[k+"="+v for k,v in env.items()],*args])
 if kind=="plain":command=shlex.join(["/opt/homebrew/bin/python3",str(ROOT/"hold.py"),command])
 (out/"launch.json").write_text(json.dumps({"env":env,"args":args,"cwd":str(cwd)},indent=2))
 tm("new-session","-d","-s",name,"-x",str(w),"-y",str(h),"-c",str(cwd),command)
 tm("set-option","-g","status","off")
 window=mac_capture.launch(shlex.join(["/opt/homebrew/bin/tmux","-L",SOCKET,"attach","-t",name]),w,h)
 save({"name":name,"window":window,"path":str(out)})
 (out/"native.json").write_text(json.dumps(mac_capture.metadata(window),indent=2));time.sleep(1);capture("01-start")
elif a[0]=="cap":capture(a[1])
elif a[0]=="keys":
 tm("send-keys","-t",state()["name"],*a[1:]);time.sleep(.4)
elif a[0]=="text":
 tm("send-keys","-t",state()["name"],"-l",a[1]);time.sleep(.2)
elif a[0]=="paste":
 tm("set-buffer","--",a[1]);tm("paste-buffer","-p","-r","-t",state()["name"]);time.sleep(.3)
elif a[0]=="resize":
 d=state();script='tell application "Terminal"\nset t to selected tab of (first window whose id is '+str(d['window'])+')\nset number of columns of t to '+a[1]+'\nset number of rows of t to '+a[2]+'\nend tell';sp.run(['osascript','-e',script],check=True);time.sleep(.5)
elif a[0]=="close":close()
elif a[0]=="batch":
 for action in json.loads(Path(a[1]).read_text()):
  if action[0]=="wait":time.sleep(float(action[1]));continue
  if action[0]=="cap":capture(action[1]);continue
  if action[0]=="text":tm("send-keys","-t",state()["name"],"-l",action[1])
  elif action[0]=="keys":tm("send-keys","-t",state()["name"],*action[1:])
  elif action[0]=="paste":tm("set-buffer","--",action[1]);tm("paste-buffer","-p","-r","-t",state()["name"])
  time.sleep(.3)

