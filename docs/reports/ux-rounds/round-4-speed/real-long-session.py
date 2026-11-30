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
def wait_until(predicate):
    deadline = time.monotonic() + 2
    while time.monotonic() < deadline:
        value = capture()
        if predicate(value): return value
        time.sleep(.001)
    raise RuntimeError('no acknowledged frame within 2 seconds: ' + value)
def body(value):
    return '\n'.join(line.split('│', 1)[1] for line in value.splitlines() if '│' in line)
def wait_changed(previous):
    return wait_until(lambda value: body(value) != body(previous))
def prepare_frame(key, n):
    # End may already be at the bottom. A following editor marker acknowledges
    # processing without requiring a no-op navigation to change the viewport.
    marker = f'probe{n:03}'
    send(key)
    send('-l', marker)
    wait_until(lambda value: marker in value)
    send(*(['BSpace'] * len(marker)))
    wait_until(lambda value: '> @all your question…' in value)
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
        for key, prepare in [('PPage', 'End'), ('NPage', 'PPage'), ('End', 'PPage')]:
            samples=[]
            for n in range(100):
                prepare_frame(prepare, n)
                before=capture(); started=time.monotonic(); send(key); wait_changed(before)
                samples.append((time.monotonic()-started)*1000)
            samples.sort()
            print(f'real_500 key={key} samples=100 p99_upper_bound_ms={samples[98]:.3f} max_ms={samples[-1]:.3f}', flush=True)
        send('C-f')
        wait_until(lambda value: 'No matches · edit the search or Esc' in value)
        samples=[]
        for _ in range(100):
            before=capture(); started=time.monotonic(); send('-l', 'e'); wait_until(lambda value: 'Find: e ·' in value)
            samples.append((time.monotonic()-started)*1000)
            before=capture(); send('BSpace'); wait_until(lambda value: 'No matches · edit the search or Esc' in value)
        samples.sort()
        print(f'real_500 key=search_e samples=100 p99_upper_bound_ms={samples[98]:.3f} max_ms={samples[-1]:.3f}', flush=True)
    finally:
        subprocess.run(['tmux','-L','r4h','send-keys','-t','keys','C-c'],stderr=subprocess.DEVNULL)
        time.sleep(.2)
        subprocess.run(['tmux','-L','r4h','kill-session','-t','keys'],stderr=subprocess.DEVNULL)
        reap(binary, root)
        provider.terminate(); provider.wait()
