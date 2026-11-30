"""Four independent idle rooms, with full effects and default tips and 25 extra warmup seconds."""
import os, pathlib, shutil, subprocess, sys, tempfile
root = pathlib.Path(__file__).resolve().parent
artifacts = pathlib.Path(sys.argv[1]).resolve()
fixture = pathlib.Path('target/release/examples/mock_openrouter').resolve()
children = []
with tempfile.TemporaryDirectory(prefix='r5-settled-') as temporary:
    try:
        for index, (phase, size) in enumerate((p, s) for p in ['before','after'] for s in ['140x42','80x24']):
            room = pathlib.Path(temporary) / f'{phase}-{size}'
            shutil.copytree(artifacts/'room/data', room/'data')
            log = open(root/f'settled-{phase}-idle-{size}.log', 'w')
            environment = dict(os.environ, UX_SPEED_SERVER=f'r5-idle-{os.getpid()}-{index}',
                               UX_SPEED_VIEWPORT=size, UX_SPEED_SETTLE_SECONDS='25', UX_SPEED_FX='full')
            child = subprocess.Popen([sys.executable, str(root/'real-room.py'), str(artifacts/phase),
                                      str(fixture), str(room), 'idle'], env=environment, stdout=log, stderr=log)
            children.append((child, log))
        codes = [child.wait() for child, _ in children]
        print('settled_idle_exit_codes=', codes)
        if any(codes): raise SystemExit(1)
    finally:
        for child, log in children:
            if child.poll() is None: child.terminate(); child.wait()
            log.close()
