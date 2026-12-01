#!/usr/bin/env python3
"""Turn the raw VHS take of docs/demo/first-run.tape into the published clips.

    first-run-encode.py RAW.mp4 OUT_DIR

Writes OUT_DIR/full/first-run.{mp4,gif}, OUT_DIR/first-run.gif (the README cut) and the six
key-frame PNGs OUT_DIR/full/first-run-beats/0N-*.png, one per beat of the story.

The terminal frame is never touched. A caption band is added *below* it (1200x844 instead of
1200x760), so nothing the app draws is covered. Caption times are found by reading the app's own
text off sampled frames with tesseract (the key screen, the model check, the picker, the room, the
debate rounds, the verdict), so a re-recording with different timing gets its captions in the right
place. The same pass checks the frames for text that must never be on screen (the recording
account's name or home directory, this machine's hostname, key material) and stops if it finds any.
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
# Catppuccin Mocha, the theme of the terminal above the band (same palette as the peer clip).
BG, RULE, TEXT, SUB = "0x11111b", "0x45475a", "0xcdd6f4", "0xa6adc8"
BLUE, YELLOW, RED, GREEN = "0x89b4fa", "0xf9e2af", "0xf38ba8", "0xa6e3a1"
# Disclosure in the band, right-aligned: what is real and what is canned, per part of the story.
NOTES = [("real install.sh, release served locally", 0), ("offline fixture · synthetic replies", 1)]
# The recording account and this machine are looked up at run time, so nothing personal is written
# into the repository. The README's install command names the public repository owner, which is the
# account name too, so any line that is that command (typed or echoed) is dropped before the check. /home/you is the empty home the
# recording runs in (docs/demo/record-first-run.sh); any other home path is a leak.
README_LINE = r"curl -fsSL|githubusercontent|install\.sh|shoemoney/s"
FORBIDDEN = [
    r"/home/(?!you\b)", r"fixture-key", r"sk-or-v1-\w{4}", r"Bearer",
    r"\b" + re.escape(getpass.getuser()) + r"\b", r"\b" + re.escape(socket.gethostname()) + r"\b",
]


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
        return list(pool.map(ocr, names))  # index i is time i / SAMPLE_FPS


def first(texts, pattern, start=0, count=1):
    for i in range(start, len(texts)):
        if len(re.findall(pattern, texts[i])) >= count:
            return i
    raise SystemExit(f"never saw /{pattern}/ x{count} after sample {start}; the take or the OCR changed")


def check_clean(texts):
    for i, text in enumerate(texts):
        text = "\n".join(line for line in text.splitlines() if not re.search(README_LINE, line))
        for pattern in FORBIDDEN:
            if re.search(pattern, text):
                raise SystemExit(f"forbidden text /{pattern}/ on screen at {i / SAMPLE_FPS:.2f}s:\n{text}")


def beats(texts, total):
    """Sample index of each caption boundary, read off the app's own text."""
    s = {}
    s["installed"] = first(texts, r"Installed squad")
    s["done"] = first(texts, r"To remove it later", s["installed"])
    s["key"] = first(texts, r"paste it here|Your OpenRouter key", s["done"])
    s["check"] = first(texts, r"Checking which models|Asking each model", s["key"])
    s["answers"] = first(texts, r"answered", s["check"], 5)
    s["picker"] = first(texts, r"Choose models", s["check"] + 4)
    s["room"] = first(texts, r"SQUAD . FREE|no spend . request", s["picker"])
    s["debate"] = first(texts, r"ultra vs gemma", s["room"])
    s["round1"] = first(texts, r"Round 1 / 1|Round 1 of 1|Closing", s["debate"])
    s["judging"] = first(texts, r"Judging|Winner", s["round1"])
    s["verdict"] = first(texts, r"VERDICT", s["judging"])
    return s


def caption_plan(texts, total):
    s = beats(texts, total)
    t = lambda k: s[k] / SAMPLE_FPS
    return [
        (0, t("key"), BLUE, "Install: paste the README's one line",
         "One binary in ~/.local/bin, checksum verified. No sudo."),
        (t("key"), t("check"), BLUE, "Run squad. No config file, no docs",
         "One OpenRouter key (free to create), masked as you paste."),
        (t("check"), t("picker"), YELLOW, "It fetches the model list, then checks each model answers",
         "Free models need no credit."),
        (t("picker"), t("room"), GREEN, "Free models are already ticked, each with a short note",
         "Press Enter."),
        (t("room"), t("debate"), GREEN, "You are in the room. Free models, no spend",
         "Now set two of them against each other with $debate."),
        (t("debate"), t("verdict"), YELLOW, "Two free models argue it out, a judge scores it",
         "An opening, then a rebuttal. Replies stream as they are written."),
        (t("verdict"), total, GREEN, "Verdict: @ultra, 7.40 to 6.75",
         "Nothing to configure: one pasted key, free models."),
    ]


def write_filter(plan, work):
    parts = [f"pad={WIDTH}:{HEIGHT + BAND}:0:0:color={BG}", f"drawbox=x=0:y={HEIGHT}:w={WIDTH}:h=3:color={RULE}:t=fill"]
    for n, (a, b, color, head, sub) in enumerate(plan):
        for kind, text, font, size, col, x, y in (
            ("h", head, FONT_BOLD, 30, color, "24", HEIGHT + 12),
            ("s", sub, FONT, 21, SUB, "24", HEIGHT + 52),
        ):
            path = os.path.join(work, f"cap{n}{kind}.txt")
            with open(path, "w") as fh:
                fh.write(text)
            parts.append(
                f"drawtext=fontfile={font}:textfile={path}:fontcolor={col}:fontsize={size}:x={x}:y={y}"
                f":enable='between(t,{a:.2f},{b:.2f})'"
            )
    for n, (text, part) in enumerate(NOTES):
        note = os.path.join(work, f"note{n}.txt")
        with open(note, "w") as fh:
            fh.write(text)
        window = f"lt(t,{plan[1][0]:.2f})" if part == 0 else f"gte(t,{plan[1][0]:.2f})"
        parts.append(
            f"drawtext=fontfile={FONT}:textfile={note}:fontcolor={SUB}:fontsize=15:x=w-tw-24:y={HEIGHT + BAND - 26}"
            f":enable='{window}'"
        )
    script = os.path.join(work, "band.ffscript")
    with open(script, "w") as fh:
        fh.write(",\n".join(parts))
    return script


def gif(src, dst, width, fps, colors, lossy):
    scale = f"scale={width}:-1:flags=lanczos," if width != WIDTH else ""
    flt = (
        f"fps={fps},{scale}split[a][b];[a]palettegen=max_colors={colors}:stats_mode=diff[p];"
        f"[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle"
    )
    run("ffmpeg", "-v", "error", "-y", "-i", src, "-filter_complex", flt, dst)
    run("gifsicle", "-O3", f"--lossy={lossy}", f"--colors={colors}", "--batch", dst)


def key_frames(mp4, texts, total, out):
    """One PNG per beat: installed, key pasted (masked), models checking, picker, room, verdict."""
    s = beats(texts, total)
    t = lambda k: s[k] / SAMPLE_FPS
    shots = [
        ("01-install-finished", t("done") + 0.4),
        ("02-key-pasted-masked", t("check") - 0.5),
        ("03-model-check-filling", t("answers") + 0.4),
        ("04-picker-free-ticked", t("picker") + 1.5),
        ("05-room-free-notice", t("room") + 1.5),
        ("06-verdict", t("verdict") + 1.0),
    ]
    os.makedirs(out, exist_ok=True)
    for name, at in shots:
        run("ffmpeg", "-v", "error", "-y", "-ss", f"{at:.2f}", "-i", mp4, "-frames:v", "1", os.path.join(out, name + ".png"))
        print(f"frame {name} at {at:.2f}s")


def main():
    raw, out = sys.argv[1], sys.argv[2]
    os.makedirs(os.path.join(out, "full"), exist_ok=True)
    work = tempfile.mkdtemp(prefix="fr", dir=os.environ.get("TMPDIR") or None)
    try:
        total = duration(raw)
        texts = sample_and_read(raw, work)
        check_clean(texts)
        plan = caption_plan(texts, total)
        for a, b, _, head, _ in plan:
            print(f"{a:6.2f}-{b:6.2f}  {head}")
        script = write_filter(plan, work)
        mp4 = os.path.join(out, "full", "first-run.mp4")
        run(
            "ffmpeg", "-v", "error", "-y", "-i", raw, "-filter_script:v", script,
            "-c:v", "libx264", "-preset", "slow", "-crf", "16", "-pix_fmt", "yuv420p",
            "-movflags", "+faststart", mp4,
        )
        gif(mp4, os.path.join(out, "full", "first-run.gif"), WIDTH, 12, 256, 40)
        gif(mp4, os.path.join(out, "first-run.gif"), 960, 10, 128, 80)
        key_frames(mp4, texts, total, os.path.join(out, "full", "first-run-beats"))
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
