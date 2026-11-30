#!/usr/bin/env python3
"""Turn the raw VHS take of docs/demo/peer-tournament.tape into the published clips.

    peer-tournament-encode.py RAW.mp4 OUT_DIR

Writes OUT_DIR/full/tournament-peers.{mp4,gif} and OUT_DIR/tournament-peers.gif (the README cut).

The terminal frame is never touched. A caption band is added *below* it (the clip is 1200x844
instead of 1200x760), so nothing the room draws is covered. Caption times are found by reading the
room's own text off sampled frames with tesseract (round headings, the judging cards, the verdict
and the report pages), so a re-recording with different timing gets its captions in the right place.
The same pass checks the frames for text that must never be on screen (home paths, the account
name, hostnames, key material) and stops if it finds any.
"""
import concurrent.futures as cf
import getpass
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile

SAMPLE_FPS = 4
BAND = 84
WIDTH, HEIGHT = 1200, 760
FONT_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
# Catppuccin Mocha, the theme of the terminal above the band.
BG, RULE, TEXT, SUB = "0x11111b", "0x45475a", "0xcdd6f4", "0xa6adc8"
BLUE, YELLOW, RED, GREEN = "0x89b4fa", "0xf9e2af", "0xf38ba8", "0xa6e3a1"
# The recording account, its home directory and this machine's hostname are looked up at run time,
# so nothing personal is written into the repository.
FORBIDDEN = [
    r"/home/", r"\.env\b", r"fixture-key", r"sk-or", r"Bearer",
    re.escape(getpass.getuser()), re.escape(socket.gethostname()),
]
PAGE_HOLD = 3.5  # seconds per report page in the tape
LAST_HOLD = 4.5
MIN_ELIMINATION = 2.8


def run(*cmd, **kw):
    return subprocess.run(cmd, check=True, **kw)


def duration(path):
    out = subprocess.check_output(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", path], text=True
    )
    return float(out)


def sample_and_read(raw, work):
    frames = os.path.join(work, "frames")
    os.makedirs(frames)
    run("ffmpeg", "-v", "error", "-i", raw, "-vf", f"fps={SAMPLE_FPS}", os.path.join(frames, "f%05d.png"))
    names = sorted(os.listdir(frames))

    def ocr(name):
        out = subprocess.run(
            ["tesseract", os.path.join(frames, name), "-", "--psm", "6"],
            capture_output=True, text=True, env={**os.environ, "OMP_THREAD_LIMIT": "1"},
        ).stdout
        return re.sub(r"[ \t]+", " ", out)

    with cf.ThreadPoolExecutor(max_workers=4) as pool:
        texts = list(pool.map(ocr, names))
    return texts  # index i is time i / SAMPLE_FPS


def first(texts, pattern, start=0):
    for i in range(start, len(texts)):
        if re.search(pattern, texts[i]):
            return i
    raise SystemExit(f"never saw /{pattern}/ after sample {start}; the take or the OCR changed")


def first_out(texts, count, start):
    """First sample whose roster shows `count` eliminated members (the dim `out` after W0 L0)."""
    for i in range(start, len(texts)):
        if len(re.findall(r"L[O0] out", texts[i])) >= count:
            return i
    raise SystemExit(f"never saw {count} members marked out after sample {start}")


def caption_plan(texts, total):
    t = lambda i: i / SAMPLE_FPS
    a1 = first(texts, r"ROUND\s*1\b")
    v1 = first(texts, r"Tournament\W+round 1", a1)
    e1 = first_out(texts, 1, v1)
    v2 = first(texts, r"Tournament\W+round 2", e1)
    e2 = first_out(texts, 2, v2)
    v3 = first(texts, r"Tournament\W+round 3", e2)
    e3 = first_out(texts, 3, v3)
    v4 = first(texts, r"Tournament\W+round 4", e3)
    done = first(texts, r"Complete", v4)
    p2 = first(texts, r"score\s*2\.0", done)
    pages = [t(p2) + PAGE_HOLD * k for k in range(4)]
    plan = [
        (0, t(a1), BLUE, "Five AI models, one terminal room", "Start a peer-voted tournament:  @all $tournament <brief> @peers"),
        (t(a1), t(v1), BLUE, "Round 1 · five models each write an entry", "Same brief for everyone. Nobody sees anyone else's work."),
        (t(v1), t(e1), YELLOW, "Now every model scores and critiques every other entry", "Never its own. Labels shuffled, so nobody knows whose is whose."),
        (t(e1), t(v2), RED, "@muse scored lowest and is out", "The four survivors rewrite their entries from the critiques."),
        (t(v2), t(e2), YELLOW, "Round 2 · all five models vote again", "Eliminated models still vote. Score 1 to 10, plus a critique."),
        (t(e2), t(v3), RED, "@grok scored lowest and is out", "Three survivors rewrite from the critiques."),
        (t(v3), t(e3), YELLOW, "Round 3 · five votes again", "The lowest score goes, however good the rest look."),
        (t(e3), t(v4), RED, "@gemini is out · final: @claude vs @fable", "Both rewrite one last time."),
        (t(v4), t(done), YELLOW, "Final · five models vote", "The higher average score wins."),
        (t(done), t(p2), GREEN, "Winner: @fable", "Final placements: @fable, @claude, @gemini, @grok, @muse"),
        (t(p2), pages[1], RED, "Round 1 scores: @muse lowest, 2.0, out", "Each score averages four ballots; every voter wrote a critique."),
        (pages[1], pages[2], RED, "Round 2 scores: @grok lowest, 4.0, out", "@claude 9 · @fable 8 · @gemini 7 · @grok 4"),
        (pages[2], pages[3], RED, "Round 3 scores: @gemini lowest, 6.0, out", "@fable 9 · @claude 8 · @gemini 6 · @fable's rewrite added a side-by-side diff"),
        (pages[3], total, GREEN, "Final: @fable 9.0 beats @claude 8.0", "@fable kept improving from the critiques; @claude stalled in round 3."),
    ]
    return hold_eliminations(plan)


def hold_eliminations(plan):
    """Keep each elimination caption up for MIN_ELIMINATION seconds; the next one starts after it."""
    out, carry = [], 0.0
    for a, b, color, head, sub in plan:
        a = max(a, carry)
        carry = 0.0
        if color == RED and b - a < MIN_ELIMINATION and ("is out" in head):
            b = a + MIN_ELIMINATION
            carry = b
        out.append((a, b, color, head, sub))
    return out


def write_filter(plan, work):
    parts = [f"pad={WIDTH}:{HEIGHT + BAND}:0:0:color={BG}", f"drawbox=x=0:y={HEIGHT}:w={WIDTH}:h=3:color={RULE}:t=fill"]
    for n, (a, b, color, head, sub) in enumerate(plan):
        for kind, text, font, size, col, y in (
            ("h", head, FONT_BOLD, 30, color, HEIGHT + 12),
            ("s", sub, FONT, 21, SUB, HEIGHT + 52),
        ):
            path = os.path.join(work, f"cap{n}{kind}.txt")
            with open(path, "w") as fh:
                fh.write(text)
            parts.append(
                f"drawtext=fontfile={font}:textfile={path}:fontcolor={col}:fontsize={size}:x=24:y={y}"
                f":enable='between(t,{a:.2f},{b:.2f})'"
            )
    script = os.path.join(work, "band.ffscript")
    with open(script, "w") as fh:
        fh.write(",\n".join(parts))
    return script


def check_clean(texts):
    for i, text in enumerate(texts):
        for pattern in FORBIDDEN:
            if re.search(pattern, text):
                raise SystemExit(f"forbidden text /{pattern}/ on screen at {i / SAMPLE_FPS:.2f}s:\n{text}")


def gif(src, dst, width, fps, colors, lossy):
    scale = f"scale={width}:-1:flags=lanczos," if width != WIDTH else ""
    flt = (
        f"fps={fps},{scale}split[a][b];[a]palettegen=max_colors={colors}:stats_mode=diff[p];"
        f"[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle"
    )
    run("ffmpeg", "-v", "error", "-y", "-i", src, "-filter_complex", flt, dst)
    run("gifsicle", "-O3", f"--lossy={lossy}", f"--colors={colors}", "--batch", dst)


def main():
    raw, out = sys.argv[1], sys.argv[2]
    os.makedirs(os.path.join(out, "full"), exist_ok=True)
    work = tempfile.mkdtemp(prefix="pt", dir=os.environ.get("TMPDIR") or None)
    try:
        total = duration(raw)
        texts = sample_and_read(raw, work)
        check_clean(texts)
        plan = caption_plan(texts, total)
        for a, b, _, head, _ in plan:
            print(f"{a:6.2f}-{b:6.2f}  {head}")
        script = write_filter(plan, work)
        mp4 = os.path.join(out, "full", "tournament-peers.mp4")
        run(
            "ffmpeg", "-v", "error", "-y", "-i", raw, "-filter_script:v", script,
            "-c:v", "libx264", "-preset", "slow", "-crf", "16", "-pix_fmt", "yuv420p",
            "-movflags", "+faststart", mp4,
        )
        gif(mp4, os.path.join(out, "full", "tournament-peers.gif"), WIDTH, 12, 128, 60)
        gif(mp4, os.path.join(out, "tournament-peers.gif"), 960, 8, 64, 100)
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
