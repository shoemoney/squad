"""Native capture only. Never falls back to a renderer."""
import ctypes, json, subprocess, sys, uuid
from pathlib import Path

def permission():
    if sys.platform!="darwin": raise RuntimeError("Native macOS capture requires macOS")
    cg=ctypes.CDLL("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")
    cg.CGPreflightScreenCaptureAccess.restype=ctypes.c_bool
    if not cg.CGPreflightScreenCaptureAccess():
        raise PermissionError("Grant Screen Recording to the terminal/runner in System Settings > Privacy & Security > Screen & System Audio Recording, then restart that runner. No PNG was substituted.")

def capture(window_id, output):
    permission()
    subprocess.run(["screencapture","-x","-l",str(int(window_id)),str(output)],check=True,timeout=15)
    if not Path(output).is_file(): raise RuntimeError("Native capture produced no image")

def launch(command, columns, rows):
    # JSON strings are also AppleScript string literals for ordinary paths.
    title="Squad review kit "+uuid.uuid4().hex
    script='tell application "Terminal"\nset t to do script '+json.dumps(command)+'\nset custom title of t to '+json.dumps(title)+'\nset font name of t to "Menlo"\nset font size of t to 12\nset number of columns of t to '+str(int(columns))+'\nset number of rows of t to '+str(int(rows))+'\nset ownedTTY to tty of t\nrepeat with w in windows\nrepeat with candidate in tabs of w\nif tty of candidate is ownedTTY then return id of w\nend repeat\nend repeat\nerror "Owned Terminal window not found"\nend tell'
    try:
        return int(subprocess.check_output(["osascript","-e",script],text=True,timeout=15).strip())
    except Exception:
        # Geometry/ownership failure can occur after Terminal created the window.
        # Close only the UUID-tagged window from this launch, never a front window.
        cleanup='tell application "Terminal"\nrepeat with w in windows\nif custom title of selected tab of w is '+json.dumps(title)+' then close w saving no\nend repeat\nend tell'
        try:
            subprocess.run(["osascript","-e",cleanup],check=True,timeout=15,capture_output=True)
        except Exception as cleanup_error:
            print("Owned Terminal launch cleanup failed: "+str(cleanup_error),file=sys.stderr)
        raise

if __name__=="__main__":
    permission(); print("Native screen capture permission granted")


def metadata(window_id=None):
    target='front window' if window_id is None else '(first window whose id is '+str(int(window_id))+')'
    script='tell application "Terminal" to return {version, font name of selected tab of '+target+', font size of selected tab of '+target+', background color of selected tab of '+target+', normal text color of selected tab of '+target+'}'
    dimensions='tell application "Terminal" to return ((number of columns of selected tab of '+target+') as text) & "x" & ((number of rows of selected tab of '+target+') as text)'
    tty_script='tell application "Terminal" to return tty of selected tab of '+target
    result={"tty":subprocess.check_output(["osascript","-e",tty_script],text=True,timeout=15).strip(),"terminal":subprocess.check_output(["osascript","-e",script],text=True,timeout=15).strip(),"geometry":subprocess.check_output(["osascript","-e",dimensions],text=True,timeout=15).strip(),"platform":subprocess.check_output(["sw_vers"],text=True,timeout=15).strip(),"display":subprocess.check_output(["system_profiler","SPDisplaysDataType","-json"],text=True,timeout=15)}

    fields=[s.strip() for s in result['terminal'].split(',')]
    if len(fields)==9:
        result.update(terminal_version=fields[0],font_name=fields[1],font_size=float(fields[2]),default_background_rgb16=list(map(int,fields[3:6])),default_foreground_rgb16=list(map(int,fields[6:9])))
    class Point(ctypes.Structure): _fields_=[('x',ctypes.c_double),('y',ctypes.c_double)]
    class Size(ctypes.Structure): _fields_=[('width',ctypes.c_double),('height',ctypes.c_double)]
    class Rect(ctypes.Structure): _fields_=[('origin',Point),('size',Size)]
    cg=ctypes.CDLL('/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics')
    cg.CGMainDisplayID.restype=ctypes.c_uint32; display=cg.CGMainDisplayID()
    cg.CGDisplayBounds.argtypes=[ctypes.c_uint32];cg.CGDisplayBounds.restype=Rect
    cg.CGDisplayPixelsWide.argtypes=[ctypes.c_uint32];cg.CGDisplayPixelsWide.restype=ctypes.c_size_t
    bounds=cg.CGDisplayBounds(display); pixels=cg.CGDisplayPixelsWide(display)
    result['main_display_scale']=pixels/bounds.size.width
    return result


def close(window_id):
    subprocess.run(["osascript","-e",'tell application "Terminal" to close (first window whose id is '+str(int(window_id))+') saving no'],check=True,timeout=15)
