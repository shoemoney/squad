import fcntl, contextlib, time, subprocess
import mac_capture
@contextlib.contextmanager
def lock():
    with open('/tmp/squad-round9-review/native-capture.lock','w') as f:
        fcntl.flock(f,fcntl.LOCK_EX)
        yield
original_launch,original_close,original_capture=mac_capture.launch,mac_capture.close,mac_capture.capture
def launch(*a,**kw):
    with lock():return original_launch(*a,**kw)
def close(*a,**kw):
    with lock():return original_close(*a,**kw)
def capture(window,path):
    with lock():
        subprocess.run(['osascript','-e','tell application "Terminal"\nset index of (first window whose id is '+str(window)+') to 1\nactivate\nend tell'],check=True,timeout=15)
        time.sleep(.30)
        return original_capture(window,path)
mac_capture.launch,mac_capture.close,mac_capture.capture=launch,close,capture
