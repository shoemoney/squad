"""Offline seed, CPU sampling and profiles; no inherited provider configuration."""
import os, pathlib, shlex, subprocess, sys, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "scripts"))
from ux_probe_cleanup import reap
binary, fixture, root, mode = sys.argv[1:5]
root = pathlib.Path(root).resolve()
root.mkdir(parents=True, exist_ok=True)
width, height = os.environ.get('UX_SPEED_VIEWPORT', '140x42').split('x')
server = os.environ.get('UX_SPEED_SERVER', 'r5speed')
def tmux(*args, **kwargs):
    return subprocess.run(['tmux', '-L', server, *args], check=True, **kwargs)
provider = subprocess.Popen([fixture, '--scenario', 'happy'], stdout=subprocess.PIPE, text=True)
env = {'PATH': os.environ['PATH'], 'HOME': str(root), 'TERM': 'xterm-256color'}
try:
    for line in provider.stdout:
        if line.startswith('export '):
            key, value = line[7:].strip().split('=', 1)
            env[key] = shlex.split(value)[0]
            if key == 'SQUAD_DEBATE_CONFIRM_USD': break
    if 'UX_SPEED_FX' in os.environ: env['SQUAD_FX'] = os.environ['UX_SPEED_FX']
    print('presentation_fx=' + env.get('SQUAD_FX', 'default'), flush=True)
    command = ['env', '-i', *[f'{k}={v}' for k,v in env.items()], os.path.abspath(binary), '--env-file', '/dev/null', '--data-dir', str(root/'data')]
    if mode != 'seed': command.append('-r')
    tmux('new-session', '-d', '-s', 'room', '-x', width, '-y', height, shlex.join(command))
    time.sleep(3)
    pane = int(tmux('display-message', '-p', '-t', 'room', '#{pane_pid}', capture_output=True, text=True).stdout)
    rows = subprocess.check_output(['ps', '-eo', 'pid,ppid,comm'], text=True).splitlines()[1:]
    parents = {}; names = {}
    for row in rows:
        pid, ppid, name = row.split(None, 2); parents[int(pid)] = int(ppid); names[int(pid)] = name
    pids = {pane}
    for _ in range(5): pids.update(pid for pid, ppid in parents.items() if ppid in pids)
    squad = next(pid for pid in pids if names.get(pid) in ('squad', 'before', 'after'))
    print(f'pid={squad} viewport={width}x{height} mode={mode}', flush=True)
    def send(*keys): tmux('send-keys', '-t', 'room', *keys)
    if mode == 'seed':
        send('-l', '@all Write an answer with evidence.'); send('Enter'); time.sleep(3)
    elif mode == 'idle':
        time.sleep(float(os.environ.get('UX_SPEED_SETTLE_SECONDS', '0')))
        # Terminal output bytes provide a direct check for idle repaints.
        output = root / f'idle-{width}.bytes'
        tmux('pipe-pane', '-t', 'room', 'cat > '+shlex.quote(str(output)))
        subprocess.run(['pidstat', '-u', '-p', str(squad), '1', '30'], check=True)
        tmux('pipe-pane', '-t', 'room')
        print('idle_terminal_bytes=', output.stat().st_size, flush=True)
    elif mode == 'typing':
        ready_started = time.monotonic()
        while True:
            frame = tmux('capture-pane', '-p', '-t', 'room', capture_output=True, text=True).stdout
            if 'Historical message' in frame and 'INPUT ·' in frame: break
            if time.monotonic() - ready_started > 10: raise RuntimeError('editor not ready: ' + frame)
            time.sleep(.001)
        print(f'editor_ready_wait_ms={(time.monotonic()-ready_started)*1000:.3f}', flush=True)
        samples = []
        for n in range(100):
            marker = f'key{n:03}'
            started = time.monotonic()
            send('-l', marker)
            while marker not in tmux('capture-pane', '-p', '-t', 'room', capture_output=True, text=True).stdout:
                if time.monotonic() - started > 2: raise RuntimeError(f'typing {marker} not visible: ' + tmux('capture-pane', '-p', '-t', 'room', capture_output=True, text=True).stdout)
                time.sleep(.001)
            samples.append((time.monotonic() - started) * 1000)
            send(*(['BSpace'] * len(marker)))
            # Wait for the preparation edit, so edits cannot coalesce with the measured key.
            while marker in tmux('capture-pane', '-p', '-t', 'room', capture_output=True, text=True).stdout:
                if time.monotonic() - started > 2: raise RuntimeError('erase not visible')
                time.sleep(.001)
        samples.sort()
        print(f'typing samples=100 p99_upper_bound_ms={samples[98]:.3f} max_ms={samples[-1]:.3f}', flush=True)
    elif mode == 'profile':
        perf = subprocess.Popen(['sudo', '-n', 'perf', 'record', '-F', '499', '--call-graph', 'dwarf,8192', '-p', str(squad), '-o', str(root/'real.data'), '--', 'sleep', '20'])
        for n in range(80):
            if os.environ.get('UX_SPEED_PROFILE_KIND') == 'resize':
                tmux('resize-window', '-t', 'room', '-x', str(int(width) + n % 2), '-y', height)
                time.sleep(.2)
            else:
                send('C-f'); send('-l', 'evidence'); time.sleep(.1); send('Escape'); send('PPage'); time.sleep(.1); send('End')
        perf.wait()
finally:
    subprocess.run(['tmux', '-L', server, 'send-keys', '-t', 'room', 'C-c'], stderr=subprocess.DEVNULL)
    time.sleep(.3)
    subprocess.run(['tmux', '-L', server, 'kill-session', '-t', 'room'], stderr=subprocess.DEVNULL)
    reap(binary, root)
    provider.terminate(); provider.wait()
