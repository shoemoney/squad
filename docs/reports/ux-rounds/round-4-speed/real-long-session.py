"""Real event-loop upper bounds; copies a disposable 500-message fixture root."""
import os, pathlib, shlex, shutil, subprocess, sys, tempfile, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "scripts"))
from ux_probe_cleanup import reap
binary, fixture, seed = map(os.path.abspath, sys.argv[1:4])
width, height = os.environ.get("UX_SPEED_VIEWPORT", "140x42").split("x")
print(f"viewport={width}x{height}", flush=True)
def tmux(*args, **kw):
    return subprocess.run(['tmux', '-L', 'r4h', *args], check=True, **kw)
def capture():
    return tmux('capture-pane', '-p', '-t', 'keys', capture_output=True, text=True).stdout
def send(*keys):
    tmux('send-keys', '-t', 'keys', *keys)
def wait_changed(previous):
    deadline = time.monotonic() + 2
    while time.monotonic() < deadline:
        value = capture()
        if value != previous: return value
        time.sleep(.001)
    raise RuntimeError('no changed frame within 2 seconds')
with tempfile.TemporaryDirectory(prefix='r4h-keys-') as root:
    shutil.copytree(seed, root+'/data')
    provider = subprocess.Popen([fixture, '--scenario', 'happy'], stdout=subprocess.PIPE, text=True)
    env = {'PATH': os.environ['PATH'], 'HOME': root, 'TERM': 'xterm-256color'}
    try:
        for line in provider.stdout:
            if line.startswith('export '):
                key, value = line[7:].strip().split('=', 1)
                env[key] = shlex.split(value)[0]
                if key == 'SQUAD_DEBATE_CONFIRM_USD': break
        command = ['env', '-i', *[f'{k}={v}' for k,v in env.items()], binary, '--env-file', '/dev/null', '--data-dir', root+'/data', '-r']
        tmux('new-session', '-d', '-s', 'keys', '-x', width, '-y', height, shlex.join(command))
        deadline = time.monotonic()+5
        while 'Historical message' not in capture():
            if time.monotonic()>deadline: raise RuntimeError('history unavailable')
            time.sleep(.01)
        time.sleep(.1)
        bottom_frame = capture()
        for key, prepare in [('PPage', 'End'), ('NPage', 'PPage'), ('End', 'PPage')]:
            samples=[]
            for _ in range(100):
                previous = capture()
                send(prepare)
                if prepare != 'End' or previous != bottom_frame:
                    wait_changed(previous)
                before=capture(); started=time.monotonic(); send(key); wait_changed(before)
                samples.append((time.monotonic()-started)*1000)
            samples.sort()
            print(f'real_500 key={key} samples=100 p99_upper_bound_ms={samples[98]:.3f} max_ms={samples[-1]:.3f}', flush=True)
        send('C-f'); time.sleep(.1)
        samples=[]
        for _ in range(100):
            before=capture(); started=time.monotonic(); send('-l', 'e'); wait_changed(before)
            samples.append((time.monotonic()-started)*1000)
            before=capture(); send('BSpace'); wait_changed(before)
        samples.sort()
        print(f'real_500 key=search_e samples=100 p99_upper_bound_ms={samples[98]:.3f} max_ms={samples[-1]:.3f}', flush=True)
    finally:
        subprocess.run(['tmux','-L','r4h','send-keys','-t','keys','C-c'],stderr=subprocess.DEVNULL)
        time.sleep(.2)
        subprocess.run(['tmux','-L','r4h','kill-session','-t','keys'],stderr=subprocess.DEVNULL)
        reap(binary, root)
        provider.terminate(); provider.wait()
