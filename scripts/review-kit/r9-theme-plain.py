#!/usr/bin/env python3
"""Round-nine theme evidence: owned Terminal tabs, ANSI/text only without TCC.

Run with uv run --with pyte==0.8.2 --with pillow python ... BINARY OUTPUT.
Only the kit's synthetic provider is used. No user configuration is loaded.
"""
import json
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent / "v2"))
from harness import Run
import mac_capture


class TextRun(Run):
    def shot(self, label):
        time.sleep(0.3)
        self.n += 1
        stem = f"{self.n:03d}-{label}"
        for suffix, flags in [("txt", []), ("ansi", ["-e"])]:
            (self.out / f"{stem}.{suffix}").write_text(
                self.tm("capture-pane", "-p", *flags, "-t", "review")
            )
        if self.window is not None:
            mac_capture.capture(self.window, self.out / f"{stem}.png")
        self.journal.emit("ansi-text-capture", frame=stem, state=self.state())
        return self.state()


def attach(run, light):
    try:
        mac_capture.permission()
    except PermissionError as error:
        (run.out / "terminal.json").write_text(json.dumps({
            "capture": "ANSI/text only", "native_error": str(error),
            "geometry": "80x24", "requested_profile": "light" if light else "dark",
            "profile_verified": False,
        }, indent=2))
        return
    run.window = mac_capture.launch(
        shlex.join([shutil.which("tmux"), "-L", run.socket, "attach", "-t", "review"]),
        80, 24,
    )
    fg, bg = ("{0, 0, 0}", "{65535, 65535, 65535}") if light else (
        "{65535, 65535, 65535}", "{0, 0, 0}"
    )
    # Deliberately retain a bright bold profile color in both profiles: explicit
    # theme headings must not inherit it, the review's original failure case.
    script = f'''tell application "Terminal"
set t to selected tab of (first window whose id is {run.window})
set normal text color of t to {fg}
set background color of t to {bg}
set bold text color of t to {{65535, 65535, 65535}}
end tell'''
    subprocess.run(["osascript", "-e", script], check=True, timeout=15, capture_output=True)
    time.sleep(0.3)
    info = mac_capture.metadata(run.window)
    assert info["geometry"] == "80x24", info
    info["bold_text_rgb16"] = [65535, 65535, 65535]
    info["capture"] = "native Terminal.app PNG plus ANSI/text"
    info["profile_verified"] = True
    (run.out / "terminal.json").write_text(json.dumps(info, indent=2))


def main():
    binary, output = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    output.mkdir(parents=True, exist_ok=False)
    for theme in ([] if "--plain-only" in sys.argv else ["light", "dark", "mono"]):
        for profile in ["dark", "light"]:
            run = TextRun(binary, output / f"{theme}-on-{profile}", (80, 24),
                          extra={"SQUAD_THEME": theme, "COLORFGBG": "0;15" if profile == "light" else "15;0"}, capture_backend="ansi")
            try:
                run.launch()
                attach(run, profile == "light")
                run.wait("wizard.start")
                run.shot("start")
                run.send("F1", label="help")
                run.send("Escape", label="close-help")
                run.contest()
                run.send("v", label="read-result")
                run.wait("reader.ready")
                run.shot("reader")
                run.restore()
            finally:
                run.close()
    # Plain requests exit before the state channel or configuration; capture their
    # actual PTY output with the same 80-column Terminal setup and safe environment.
    for kind, flags, extra in [("plain", ["--plain"], {}), ("dumb", [], {"TERM": "dumb"})]:
        run = TextRun(binary, output / kind, (80, 24), extra=extra, capture_backend="ansi")
        try:
            attach(run, False)
            command = ["env", "-i", "PATH=" + str(Path(shutil.which("tmux")).parent),
                       "HOME=" + str(run.home), "TERM=" + extra.get("TERM", "xterm-256color"),
                       str(binary), "--env-file", "/dev/null", *flags]
            wrapper = run.state_dir / "plain.sh"
            wrapper.write_text("#!/bin/sh\n" + shlex.join(command) + "\nsleep 5\n")
            wrapper.chmod(0o700)
            run.tm("respawn-pane", "-k", "-t", "review", str(wrapper))
            time.sleep(0.5)
            run.shot("output")
            (run.out / "output-history.txt").write_text(run.tm("capture-pane", "-p", "-S", "-", "-t", "review"))
        finally:
            run.close()


if __name__ == "__main__":
    main()
