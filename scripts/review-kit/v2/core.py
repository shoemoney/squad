"""Structural-state review utilities. Never inspect screen prose for transitions."""
import json, os, subprocess, threading, time
from pathlib import Path

class Journal:
    def __init__(self, path):
        self.file = open(path, "x")
        self.origin = time.monotonic_ns()
        self.lock = threading.Lock()
    def emit(self, kind, **fields):
        with self.lock:
            event = dict(t_ns=time.monotonic_ns()-self.origin, kind=kind, **fields)
            self.file.write(json.dumps(event)+"\n")
            self.file.flush()
            return event
    def close(self): self.file.close()

class States:
    def __init__(self, path): self.path, self.offset = Path(path), 0
    def wait(self, identifier, timeout=10):
        deadline = time.monotonic()+timeout
        while time.monotonic()<deadline:
            if self.path.exists():
                with self.path.open() as f:
                    f.seek(self.offset)
                    while True:
                        start=f.tell(); line=f.readline()
                        if not line.endswith("\n"): self.offset=start; break
                        row=json.loads(line); self.offset=f.tell()
                        if row["state"]["id"]==identifier: return row
            time.sleep(.01)
        raise TimeoutError("State not reached: "+identifier)

class Segments:
    """Call attach after EVERY respawn, not only after initial tmux creation."""
    def __init__(self, journal, directory, tmux, columns=80, rows=24):
        self.journal, self.directory, self.tmux = journal, Path(directory), tmux
        self.number=0
        self.columns,self.rows=columns,rows
    def attach(self, pane, recorder, python):
        import shlex
        self.number+=1
        name=f"segment-{self.number:03d}.cast"
        command=shlex.join([python,str(recorder),str(self.directory/name),str(self.journal.origin/1e9),str(self.columns),str(self.rows),str(self.directory/(name+".ready"))])
        self.tmux("pipe-pane","-O","-t",pane,command)
        self.journal.emit("segment", segment=name)
        return name

def help_contract(send, snapshot, controls, reopen):
    """Exercise controls independently; reset to the supplied origin each time.

    controls must come from the actual rendered footer/control inventory.
    They are NOT inferred from a global list. Failure rows remain failures.
    """
    rows=[]
    for control in controls:
        origin=reopen(); before=snapshot(); send(control["key"]); after=snapshot()
        changed=before!=after
        send("Escape"); restored=snapshot()==origin
        rows.append(dict(key=control["key"],before=before,after=after,
                         changed=changed,restored=restored,passed=changed and restored))
    return rows

def table(rows):
    return "| Key | Changed | Origin restored | Result |\n|---|---|---|---|\n"+"\n".join(
        f"| {r['key']} | {r['changed']} | {r['restored']} | {'pass' if r['passed'] else 'FAIL'} |" for r in rows)

def acknowledge(send, body, key, timeout=2):
    before=body(); started=time.monotonic_ns(); send(key)
    while time.monotonic_ns()-started < timeout*1e9:
        if body()!=before: return (time.monotonic_ns()-started)/1e6
        time.sleep(.001)
    raise TimeoutError("No body/cursor acknowledgement")


def visible_controls(footer):
    """Inventory the keys actually printed in a help footer, not global bindings."""
    import re
    names={"Esc":"Escape","PgUp":"PPage","PgDn":"NPage","Up":"Up","Down":"Down","Tab":"Tab","Enter":"Enter","F1":"F1","g":"g","q":"q","?":"?","/":"/","Backspace":"BSpace"}
    tokens=re.findall(r"PgUp|PgDn|Backspace|Enter|Tab|Esc|F1|Up|Down|(?<![A-Za-z])[gq](?![A-Za-z])|[?/]",footer)
    return [{"key":names[k]} for k in dict.fromkeys(tokens)]
