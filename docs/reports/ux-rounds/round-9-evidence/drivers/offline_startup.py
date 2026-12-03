from pathlib import Path
import socket,time,json,shlex,shutil,subprocess as sp
import special as s,mac_capture
from manual import helpcheck
s.OUT=Path('/tmp/squad-round9-review/offline-startup')
def journey(r):
    with socket.socket() as sock:sock.bind(('127.0.0.1',0));port=sock.getsockname()[1]
    healthy=r.env['OPENROUTER_BASE_URL'];r.env['OPENROUTER_BASE_URL']=f'http://127.0.0.1:{port}/api/v1/'
    try:r.launch()
    except RuntimeError:
        if not (r.out/'exit-code').exists():raise
        if r.window is None:
            r.window=mac_capture.launch(shlex.join([shutil.which('tmux'),'-L',r.socket,'attach','-t','review']),r.w,r.h)
            info=mac_capture.metadata(r.window);info['window_id']=r.window;info['backend']='native Terminal.app';(r.out/'native-metadata.json').write_text(json.dumps(info,indent=2))
    r.shot('offline-startup-exit')
    (r.out/'offline-full-history.txt').write_text(r.tm('capture-pane','-p','-S','-','-t','review'))
    code=(r.out/'exit-code').read_text() if (r.out/'exit-code').exists() else None
    r.tm('copy-mode','-t','review');r.tm('send-keys','-X','-t','review','history-top');r.shot('offline-startup-history');r.tm('send-keys','-X','-t','review','cancel')
    r.env['OPENROUTER_BASE_URL']=healthy;r.launch();r.wait('wizard.start');r.shot('connection-restored');helpcheck(r,'connection-restored')
    return {'startup_exit_code':code,'recovered_state':r.state(),'endpoint':'closed loopback port; then healthy fixture'}
for size in [(80,24),(120,36)]:
    for theme in ['dark','light-matched']:s.run_case('offline-startup',size,theme,journey)
(s.OUT/'done').write_text('done\n')
