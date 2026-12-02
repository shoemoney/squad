"""Native capture only. Never falls back to a renderer."""
import ctypes, json, subprocess, sys
from pathlib import Path

def permission():
    if sys.platform!="darwin": raise RuntimeError("Native macOS capture requires macOS")
    cg=ctypes.CDLL("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")
    cg.CGPreflightScreenCaptureAccess.restype=ctypes.c_bool
    if not cg.CGPreflightScreenCaptureAccess():
        raise PermissionError("Grant Screen Recording to the terminal/runner in System Settings > Privacy & Security > Screen & System Audio Recording, then restart that runner. No PNG was substituted.")

def capture(window_id, output):
    permission()
    subprocess.run(["screencapture","-x","-l",str(int(window_id)),str(output)],check=True)
    if not Path(output).is_file(): raise RuntimeError("Native capture produced no image")

def launch(command, columns, rows):
    # JSON strings are also AppleScript string literals for ordinary paths.
    script='tell application "Terminal"\nset t to do script '+json.dumps(command)+'\nset number of columns of t to '+str(int(columns))+'\nset number of rows of t to '+str(int(rows))+'\nreturn id of front window\nend tell'
    return int(subprocess.check_output(["osascript","-e",script],text=True).strip())

if __name__=="__main__":
    permission(); print("Native screen capture permission granted")


def metadata():
    script='tell application "Terminal" to return {version, font name of selected tab of front window, font size of selected tab of front window, background color of selected tab of front window, normal text color of selected tab of front window}'
    return {"terminal":subprocess.check_output(["osascript","-e",script],text=True).strip(),"platform":subprocess.check_output(["sw_vers"],text=True).strip(),"display":subprocess.check_output(["system_profiler","SPDisplaysDataType","-json"],text=True)}


def close(window_id):
    subprocess.run(["osascript","-e",'tell application "Terminal" to close (first window whose id is '+str(int(window_id))+') saving no'],check=True)
