from pathlib import Path
import os,sys
name=sys.argv[1];p=Path(Path("/tmp/squad-docs-root").read_text())/name
args=sys.argv[2:]
env=["HOME="+str(p/"home"),"PATH="+str(p/"home/.local/bin")+":/usr/bin:/bin:/usr/sbin:/sbin","TERM=xterm-256color"]
if (p/"fixture.env").exists(): env+=(p/"fixture.env").read_text().splitlines()
os.chdir(p/"work")
log="/Users/shoemoney/.t3/worktrees/Squad/review-v1.0.0-docs-newc-cce6e9a999c5b323/docs/reports/docs-newcomer-test/evidence/"+name+"-room.tty"
os.execv("/usr/bin/script",["script","-q",log,"env","-i"]+env+["/bin/sh","-c","stty cols 120 rows 36; exec squad --env-file /dev/null "+" ".join(args)])
