#!/usr/bin/env python3
"""Offline 80x24 setup handoff and faithful cell rendering. Requires Pillow, pyte."""
import argparse, codecs, fcntl, json, os, pty, re, select, struct, subprocess, tempfile, termios, time
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import pyte

FONT = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 16)
COLORS = {"default":"#d0d0d0", "black":"#000000", "red":"#aa0000", "green":"#00aa00", "brown":"#aa5500", "blue":"#0000aa", "magenta":"#aa00aa", "cyan":"#00aaaa", "white":"#dddddd", "brightblack":"#555555", "brightred":"#ff5555", "brightgreen":"#55ff55", "brightbrown":"#ffff55", "brightblue":"#5555ff", "brightmagenta":"#ff55ff", "brightcyan":"#55ffff", "brightwhite":"#ffffff"}
def color(value, background=False):
    rgb = re.fullmatch(r"Rgb\((\d+), (\d+), (\d+)\)", value)
    if rgb: return tuple(map(int, rgb.groups()))
    if value in ("Reset", "default"): return "#1e1e2e" if background else "#cdd6f4"
    if re.fullmatch(r"[0-9a-f]{6}", value): return "#"+value
    return COLORS.get(value.lower(), "#1e1e2e" if background else "#cdd6f4")
def render(cells, path):
    im = Image.new("RGB", (80*10+24,24*21+24), "#1e1e2e")
    draw = ImageDraw.Draw(im)
    for i,c in enumerate(cells):
        x,y = 12+(i%80)*10,12+(i//80)*21
        draw.rectangle((x,y,x+9,y+20), fill=color(c["bg"], True))
        draw.text((x,y),c["text"],font=FONT,fill=color(c["fg"]))
    im.save(path)
def main():
    parser=argparse.ArgumentParser();parser.add_argument("--target",type=Path,required=True);parser.add_argument("--out",type=Path,required=True);parser.add_argument("--render-only", action="store_true");args=parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    for source in args.out.glob("*.json"):
        cells=json.loads(source.read_text())
        if isinstance(cells,list) and len(cells)==80*24: render(cells,source.with_suffix(".png"))
    if args.render_only: return
    with tempfile.TemporaryDirectory(prefix="squad-polish-e-") as tmp:
        root=Path(tmp);fixture=subprocess.Popen([str(args.target/"debug/examples/mock_openrouter"),"--scenario","wizard-free","--delay-ms","10"],stdout=subprocess.PIPE,text=True,env={"PATH":os.environ["PATH"]})
        try:
            line=fixture.stdout.readline();match=re.search(r"http://127.0.0.1:\d+/api/v1/",line);assert match,line
            env={"PATH":os.environ["PATH"],"HOME":tmp,"TERM":"xterm-256color","COLORTERM":"truecolor","SQUAD_THEME":"dark","OPENROUTER_BASE_URL":match[0],"SQUAD_MODEL_CATALOG_URL":match[0]+"offline-catalog", "SQUAD_MODEL_CATALOG_MANIFEST_URL":match[0]+"offline-manifest"}
            screen=pyte.Screen(80,24);stream=pyte.Stream(screen);decoder=codecs.getincrementaldecoder("utf-8")("replace");chunks=[];frames=[]
            pid,fd=pty.fork()
            if pid==0:
                fcntl.ioctl(1,termios.TIOCSWINSZ,struct.pack("HHHH",24,80,0,0))
                os.chdir(tmp)
                os.execve(str(args.target/"debug/squad"),["squad","--env-file",str(root/"settings.conf"),"--data-dir",str(root/"data")],env)
            os.set_blocking(fd,False)
            def receive():
                if select.select([fd],[],[],.05)[0]:
                    try: data=os.read(fd,1048576)
                    except OSError: return
                    chunks.append(data);stream.feed(decoder.decode(data));frames.append("\n".join(screen.display))
            def wait(needle,timeout=45):
                end=time.monotonic()+timeout
                while time.monotonic()<end:
                    receive()
                    if needle in "\n".join(screen.display): return
                raise AssertionError("Timed out waiting for "+needle+"\n"+"\n".join(screen.display))
            def shot(name):
                # A read can end halfway through a frame; drain the rest before capturing.
                until=time.monotonic()+.15
                while time.monotonic()<until: receive()
                cells=[{"text":screen.buffer[y][x].data,"fg":screen.buffer[y][x].fg,"bg":screen.buffer[y][x].bg} for y in range(24) for x in range(80)]
                (args.out/(name+".txt")).write_text("\n".join(screen.display)+"\n");render(cells,args.out/(name+".png"))
            try:
                wait("Your OpenRouter key");os.write(fd,b"offline-synthetic-credential\r")
                wait("Choose models");shot("wizard-before-save-80x24")
                # Advance only after the picker is ready to accept Enter.
                wait("Enter Save and open")
                start=len(chunks);os.write(fd,b"\r")
                wait("Key and members saved to")
                shot("wizard-saved-notice-80x24")
                wait("Start here")
                shot("wizard-room-handoff-80x24")
                transition=b"".join(chunks[start:]);all_bytes=b"".join(chunks)
                assert b"\x1b[?1049l" not in transition, "Setup returned to the normal screen"
                assert all_bytes.count(b"\x1b[?1049h")==1, "Setup reopened the alternate screen"
                assert any("Key and members saved to" in frame for frame in frames), "Missing in-app saved notice"
                assert b"offline-synthetic-credential" not in all_bytes, "Unmasked synthetic input"
                (args.out/"handoff.json").write_text(json.dumps({"size":"80x24","provider":"loopback wizard-free fixture","alternate_screen_entries":all_bytes.count(b"\x1b[?1049h"),"normal_screen_exits_during_handoff":transition.count(b"\x1b[?1049l"),"saved_notice_inside_app":True,"captured_frames":len(frames)},indent=2)+"\n")
                (args.out/"handoff.ansi").write_bytes(all_bytes)
            finally:
                os.write(fd,b"\x03")
                end=time.monotonic()+5
                while time.monotonic()<end:
                    receive()
                    if os.waitpid(pid,os.WNOHANG)[0]: break
                else: os.kill(pid,15);os.waitpid(pid,0)
                os.close(fd)
        finally:
            fixture.terminate();fixture.wait(timeout=5)
if __name__=="__main__":main()
