"""Offline state-driven smoke journey with explicit segmented PTY recording."""
import argparse, json, os, shlex, subprocess, sys, tempfile, time
from pathlib import Path
from core import Journal, States, Segments
from mac_capture import launch, capture, permission, metadata, close
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from provider import Provider

def run(args):
    if args.native: permission()
    window=None
    out=Path(args.output).resolve(); out.mkdir(parents=True,exist_ok=False)
    journal=Journal(out/"events.jsonl"); provider=Provider(Path(args.provider).resolve(),out,"happy")
    socket="kit2-"+str(os.getpid())
    def tm(*argv): return subprocess.check_output(["tmux","-L",socket,*argv],text=True)
    try:
        home=out/"home"; home.mkdir()
        env={"PATH":os.environ["PATH"],"HOME":str(home),"TERM":"xterm-256color", "SQUAD_FX":"off", "SQUAD_REVIEW_STATE":str(out/"state.jsonl"),**provider.exports}
        if args.egress_library:
            env.update(DYLD_INSERT_LIBRARIES=str(Path(args.egress_library).resolve()), KIT2_EGRESS_LOG=str(out/"egress.jsonl"),KIT2_ALLOWED_DESTINATIONS=f"127.0.0.1:{provider.server.server_port}")
        command=["env","-i",*[f"{k}={v}" for k,v in env.items()],str(Path(args.binary).resolve()),"--env-file","/dev/null","--data-dir",str(out/"data")]
        tm("new-session","-d","-s","review","-x",str(args.columns),"-y",str(args.rows),"sleep 86400")
        tm("set-option","-g","status","off")
        segments=Segments(journal,out,tm,args.columns,args.rows)
        tm("respawn-pane","-k","-t","review",shlex.join(command))
        segments.attach("review",Path(__file__).resolve().parents[1]/"record.py",sys.executable)
        states=States(out/"state.jsonl"); state=states.wait("wizard.start",30)
        geometry=tm("display-message","-p","-t","review","#{pane_width}x#{pane_height}").strip()
        if geometry!=f"{args.columns}x{args.rows}": raise RuntimeError("Geometry mismatch: "+geometry)
        journal.emit("state-reached",state=state,geometry=geometry)
        (out/"start.txt").write_text(tm("capture-pane","-p","-t","review"))
        if args.native:
            window=launch(shlex.join(["tmux","-L",socket,"attach","-t","review"]),args.columns,args.rows)
            info=metadata(window)
            deadline=time.monotonic()+8
            while info['tty'] not in tm('list-clients','-F','#{client_tty}').splitlines():
                if time.monotonic()>deadline: raise RuntimeError('Owned Terminal tab did not attach to private tmux')
                time.sleep(.05)
            observed=tm("display-message","-p","-t","review","#{pane_width}x#{pane_height}").strip()
            if observed!=geometry: raise RuntimeError("Native terminal changed geometry: "+observed)
            if info["geometry"]!=geometry: raise RuntimeError("Native window geometry mismatch: "+info["geometry"])
            (out/"native-metadata.json").write_text(json.dumps(info,indent=2))
            capture(window,out/"start.png")
            journal.emit("native-capture",window=window,geometry=geometry)
        journal.emit("dispatch",control="interrupt")
        tm("send-keys","-t","review","C-c")
        if args.egress_library:
            from egress import validate
            records=[json.loads(l) for l in (out/"egress.jsonl").read_text().splitlines()]
            validate(records,{("127.0.0.1",provider.server.server_port)})
    finally:
        if window is not None: close(window)
        subprocess.run(["tmux","-L",socket,"kill-server"],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        provider.close(); journal.close()
        # Fixture exports are not review artifacts.
        (out/"provider.log").unlink(missing_ok=True)

if __name__=="__main__":
    p=argparse.ArgumentParser(); p.add_argument("--binary",required=True); p.add_argument("--provider",required=True); p.add_argument("--output",required=True); p.add_argument("--native",action="store_true"); p.add_argument("--egress-library"); p.add_argument("--columns",type=int,default=80); p.add_argument("--rows",type=int,default=24)
    run(p.parse_args())
