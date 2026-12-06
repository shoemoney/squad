#!/usr/bin/env python3
"""Cut idle waits out of a real-time VHS capture and burn a measured "TIME CUT - N s" label on a freeze frame.

usage: post.py RAW.mp4 OUT.gif [--cut START:END ...] [--trim-end SECONDS] [--width 1280] [--hold 1.6]
Every --cut removes [START,END) seconds of raw footage; the removed length (END-START) is printed on screen
for --hold seconds. Nothing is ever sped up silently. Writes OUT.gif (gifsicle -O3 --lossy=80).
"""
import argparse, json, os, subprocess, sys, tempfile

FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"
ap = argparse.ArgumentParser()
ap.add_argument("raw"); ap.add_argument("out")
ap.add_argument("--cut", action="append", default=[])
ap.add_argument("--trim-end", type=float, default=0.0)
ap.add_argument("--width", type=int, default=1280)
ap.add_argument("--hold", type=float, default=1.6)
a = ap.parse_args()

dur = float(subprocess.check_output(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", a.raw]))
end = dur - a.trim_end
cuts = sorted((float(c.split(":")[0]), float(c.split(":")[1])) for c in a.cut)
parts, labels, pos, n = [], [], 0.0, 0
for s, e in cuts:
    parts.append(f"[0:v]trim=start={pos}:end={s},setpts=PTS-STARTPTS[a{n}]"); labels.append(f"[a{n}]")
    secs = round(e - s)
    parts.append(
        f"[0:v]trim=start={max(s-0.1,0)}:end={s},setpts=PTS-STARTPTS,tpad=stop_mode=clone:stop_duration={a.hold},"
        f"drawbox=x=iw/2-330:y=ih/2-45:w=660:h=90:color=black@0.82:t=fill,"
        f"drawtext=fontfile={FONT}:text='TIME CUT - {secs} s':fontcolor=#f9e2af:fontsize=44:x=(w-text_w)/2:y=(h-text_h)/2[c{n}]")
    labels.append(f"[c{n}]"); pos = e; n += 1
parts.append(f"[0:v]trim=start={pos}:end={end},setpts=PTS-STARTPTS[a{n}]"); labels.append(f"[a{n}]")
graph = ";".join(parts) + f";{''.join(labels)}concat=n={len(labels)}:v=1:a=0,fps=10,scale={a.width}:-2:flags=lanczos,split[p][q];[p]palettegen=max_colors=96:stats_mode=diff[pal];[q][pal]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle"
tmp = a.out + ".tmp.gif"
subprocess.check_call(["ffmpeg", "-v", "error", "-y", "-i", a.raw, "-filter_complex", graph, "-loop", "0", tmp])
subprocess.check_call(["gifsicle", "-O3", "--lossy=80", "-o", a.out, tmp]); os.remove(tmp)
d2 = float(subprocess.check_output(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", a.out]) or 0)
print(json.dumps({"out": a.out, "bytes": os.path.getsize(a.out), "raw_seconds": round(dur, 1), "cuts_s": [round(e - s) for s, e in cuts], "gif_seconds": round(d2, 1)}))
