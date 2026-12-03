"""Hold slave PTY open after child exits to verify line discipline restoration."""
from native_review import *
import pty, fcntl, termios, signal, select, struct

def exercise(label, action, extra_args=None, no_key=False):
    c=Native('restore-'+label,no_key=no_key)
    master,slave=pty.openpty(); fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0))
    baseline=termios.tcgetattr(slave)
    env={'PATH':os.environ['PATH'],'HOME':str(c.state/'home'),'XDG_CONFIG_HOME':str(c.state/'home/config'),'TERM':'xterm-256color','LANG':'en_US.UTF-8','SQUAD_FX':'off',**c.provider.exports}
    if no_key: env.pop('OPENROUTER_API_KEY',None)
    def control(): fcntl.ioctl(0,termios.TIOCSCTTY,0)
    command=[str(BIN),'--env-file','/dev/null','--data-dir',str(c.state/'data'),*(extra_args or [])]
    wrapper=c.state/'lifecycle.sh'
    wrapper.write_text('#!/bin/sh\nstty -g > '+shlex.quote(str(c.out/'stty-before.txt'))+'\n'+shlex.join(command)+'\nreview_rc=$?\nstty -g > '+shlex.quote(str(c.out/'stty-after.txt'))+'\nexit "$review_rc"\n')
    proc=sp.Popen(['/bin/sh',str(wrapper)],stdin=slave,stdout=slave,stderr=slave,cwd=c.state/'results',env=env,start_new_session=True,preexec_fn=control)
    output=bytearray()
    def drain(seconds):
        end=time.monotonic()+seconds
        while time.monotonic()<end:
            if select.select([master],[],[],.05)[0]: output.extend(os.read(master,65536))
            if proc.poll() is not None: break
    drain(2)
    try: raw=termios.tcgetattr(slave)
    except termios.error: raw=baseline
    if action=='SIGTERM':
        children=sp.check_output(['pgrep','-P',str(proc.pid),'-x','squad'],text=True).split()
        for child in children: os.kill(int(child),signal.SIGTERM)
    elif action=='Ctrl+C': os.write(master,b'\x03')
    elif action=='Esc': os.write(master,b'\x1b')
    elif action=='error': pass
    drain(5)
    if proc.poll() is None:
        proc.send_signal(signal.SIGTERM); drain(2)
    before=(c.out/'stty-before.txt').read_text(); after=(c.out/'stty-after.txt').read_text()
    result={'action':action,'exit_code':proc.poll(),'raw_mode_observed':not bool(raw[3]&termios.ICANON),'termios_restored_exactly':before==after,'alternate_screen_left':b'\x1b[?1049l' in output,'cursor_shown':b'\x1b[?25h' in output,'bracketed_paste_disabled':b'\x1b[?2004l' in output}
    (c.out/'restoration.json').write_text(json.dumps(result,indent=2)); (c.out/'pty-output.ansi').write_bytes(output)
    os.close(master); os.close(slave); c.close()

if __name__=='__main__':
    exercise('storage-error','error',extra_args=['--resume','not-a-session'])
