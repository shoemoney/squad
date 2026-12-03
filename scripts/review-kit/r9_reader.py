"""Capture the saved-reader matrix using only the offline review fixture."""
import argparse
import json
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "scripts/review-kit/v2"), str(ROOT / "scripts/review-kit")]
from harness import Run
from provider import Provider

MODES = ["tournament", "forge", "debate", "decide", "forecast", "bass_ackwards_prd",
         "negotiate", "rank", "survey", "census"]


def capture(binary, output, size, theme, mode):
    run = Run(binary, output, size, extra={"SQUAD_THEME": theme}, capture_backend="native")
    try:
        run.fixture.close()
        fixture = Provider(binary.parent / "examples/mock_openrouter", run.state_dir, "modes-a")
        fixture.env = fixture.exports
        fixture.review_kind = mode
        run.fixture = fixture
        run.env.update(fixture.exports)
        run.launch()
        run.wait("wizard.start")
        if theme == "light":
            target = "selected tab of (first window whose id is " + str(run.window) + ")"
            subprocess.run(["osascript", "-e", 'tell application "Terminal"\n'
                            + "set background color of " + target + " to {58853,59881,61680}\n"
                            + "set normal text color of " + target + " to {4112,5140,7196}\n"
                            + "set bold text color of " + target + " to {4112,5140,7196}\nend tell"], check=True)
        run.send("Enter", label="build-menu")
        run.wait("wizard.modes")
        for _ in range(MODES.index(mode)):
            run.tm("send-keys", "-t", "review", "Down")
        run.send("Enter", label="mode-input")
        run.wait("wizard.input")
        material = ("impact for effort\n--\nFix data loss\nImprove search\nAdd icons" if mode == "rank"
                    else "Write a launch plan for a public status page with outage alerts.")
        run.tm("set-buffer", material)
        run.tm("paste-buffer", "-p", "-r", "-t", "review")
        time.sleep(.15)
        run.send("Enter", label="participants")
        run.wait("wizard.participants")
        run.send("Enter", label="start-work")
        run.settled()
        run.send("v", label="reader-start")
        run.wait("reader.ready")
        run.send("End", label="reader-end")
        end = run.state()["reader_scroll"]
        run.send("NPage", label="page-down-at-end")
        assert run.state()["reader_scroll"] == end
        end_text = run.tm("capture-pane", "-p", "-t", "review")
        assert "End of document" in end_text
        assert "F1" in end_text.splitlines()[-1]
        run.send("g", label="reader-g")
        assert run.state()["reader_scroll"] == 0
        run.send("G", label="reader-G")
        assert run.state()["reader_scroll"] == end
        run.send("Home", label="reader-home")
        assert run.state()["reader_scroll"] == 0
        run.send("F1", label="reader-help")
        help_text = run.tm("capture-pane", "-p", "-t", "review")
        assert "Home" in help_text and "End" in help_text
        run.send("Escape", label="close-help")
        for _ in range(12):
            before = run.state()["reader_scroll"]
            run.send("NPage", label="reader-page")
            if run.state()["reader_scroll"] == before:
                break
        run.restore()
        (run.out / "assertions.json").write_text(json.dumps({
            "end_scroll": end, "page_down_at_end_stable": True,
            "home_end_g_G": True, "offline": True,
        }, indent=2))
    finally:
        run.close()
        shutil.rmtree(run.state_dir, ignore_errors=True)
        for cast in run.out.glob("segment-*"):
            cast.unlink()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    for mode in ["tournament", "forge", "rank", "bass_ackwards_prd"]:
        for size in [(80, 24), (120, 36)]:
            for theme in ["dark", "light"]:
                capture(args.binary.resolve(), args.output.resolve() / f"{size[0]}x{size[1]}-{theme}" / mode,
                        size, theme, mode)
