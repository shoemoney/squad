from journeys import *
import termios

def finish(c):
    c.send('Enter',label='enter-first-step'); c.send('Enter',label='enter-second-step')

def cancel(c):
    c.send('c',label='chat'); c.provider.mode='cancelled'
    c.command('@all $tournament Design a synthetic bounded offline queue')
    c.wait(lambda t:'ANSWERING' in t,20); c.shot('running')
    c.tm('resize-window','-t','review','-x','100','-y','30'); c.shot('resized-working')
    c.send('F7',label='working-details'); c.help('working-details'); c.send('Escape',label='details-close')
    c.send('Escape',label='cancel-first'); c.send('Escape',label='cancel-second')
    c.wait(decision_ready,15); c.shot('cancelled-decision'); c.help('cancelled','F1')
    c.send('C-c',label='quit')

def large(c):
    c.send('c',label='chat'); c.tournament(); c.verify_large_result()
    c.send('v',label='read-large'); c.help('large-reader'); c.send('Escape',label='close-reader-help')
    # Restore result by resume is not assumed: inspect genuine key acknowledgements.
    samples=[]
    c.send('Escape',label='close-overlay'); c.send('C-u',label='clear')
    for i in range(25):
        start=time.monotonic(); c.tm('send-keys','-t','review','-l','Z')
        c.wait(lambda t: any(line.startswith('> ') and 'Z' in line for line in t.splitlines()),3)
        samples.append((time.monotonic()-start)*1000); c.tm('send-keys','-t','review','BSpace')
        c.wait(lambda t: any(line.startswith('> ') and 'Z' not in line for line in t.splitlines()),3)
    c.shot('typing-acknowledged')
    scroll=[]
    c.send('F6',label='transcript-focus')
    for i in range(25):
        before=c.pane(); start=time.monotonic(); c.tm('send-keys','-t','review','PPage')
        try: c.wait(lambda t:t!=before,.5); scroll.append((time.monotonic()-start)*1000)
        except RuntimeError: break
    (c.out/'latency.json').write_text(json.dumps({'typing_ms':samples,'scroll_changed_ms':scroll,'method':'tmux dispatch to captured acknowledgement, 50ms polling; not physical input latency','fixture_saved_report':json.loads((c.out/'large-result-proof.json').read_text())},indent=2))
    c.shot('scrolled'); c.send('C-c',label='quit')

def quitcheck(c,kind,key):
    if kind=='mode-menu': c.send('p',label='menu')
    elif kind=='text': c.send('p',label='menu'); c.send('a',label='material'); c.send(text='Synthetic unsaved draft',label='draft')
    elif kind=='palette': c.send('C-p',label='palette')
    elif kind=='help': c.send('F1',label='help')
    elif kind=='models': c.send('c',label='chat'); c.send('F8',label='models')
    elif kind=='theme': c.send('c',label='chat'); c.command('/theme')
    elif kind in ('result','reader'):
        c.send('c',label='chat'); c.tournament()
        if kind=='reader': c.send('v',label='reader')
    elif kind=='running':
        c.send('c',label='chat'); c.provider.mode='cancelled'; c.command('@all $tournament Design a synthetic bounded offline queue'); c.wait(lambda t:'ANSWERING' in t,10)
    c.shot('before-exit')
    tty=c.tm('display-message','-p','-t','review','#{pane_tty}').strip()
    c.send(key,label='exit-'+key)
    fd=os.open(tty,os.O_RDONLY|os.O_NOCTTY)
    flags=termios.tcgetattr(fd); os.close(fd)
    state={'kind':kind,'key':key,'pane_dead':c.tm('display-message','-p','-t','review','#{pane_dead}').strip(),'canonical':bool(flags[3]&termios.ICANON),'signals':bool(flags[3]&termios.ISIG),'echo':bool(flags[3]&termios.ECHO)}
    (c.out/'exit.json').write_text(json.dumps(state,indent=2))
    if state['pane_dead']=='0': c.send('C-c',label='cleanup-exit')

if __name__=='__main__':
    task=sys.argv[1]
    if task=='cancel':
        for size in ['80x24','120x36']: run('cancel-verified-'+size,cancel,size=size)
    elif task=='large':
        for size in ['80x24','120x36']:
            for scenario in ['large-32k','large-74k']: run('extra-'+scenario+'-'+size,matrix,size=size,scenario=scenario)
        run('speed-64k',large,scenario='large-64k')
    elif task=='quit':
        for kind in ['root','mode-menu','text','palette','help','models','theme','result','reader','running']:
            for key in ['q','Escape','C-c']: run('exit-'+kind+'-'+key,lambda c,k=kind,key=key:quitcheck(c,k,key))
    elif task=='dumb':
        run('term-dumb',lambda c:(c.shot('dumb-root'),c.send('c',label='chat'),c.help('dumb'),c.send('C-c',label='quit')),extra={'TERM':'dumb','NO_COLOR':'1'})
    elif task=='final':
        for size in ['80x24','120x36']:
            def stop(c):
                c.send('c',label='chat'); c.provider.mode='cancelled'; c.command('@all $tournament Design a synthetic bounded offline queue')
                c.wait(lambda t:'ANSWERING' in t,10); c.shot('working')
                c.tm('resize-window','-t','review','-x','79','-y','23'); c.shot('small-while-working')
                w,h=c.args.size.split('x'); c.tm('resize-window','-t','review','-x',w,'-y',h); c.shot('working-restored')
                c.send('Escape',label='cancel'); c.wait(decision_ready,10); c.shot('cancelled-menu'); c.send('F1',label='cancelled-help'); c.send('C-c',label='quit')
            run('cancel-final-'+size,stop,size=size)
        for scenario in ['auth-401','rate-429','timeout-504','context-refused','save-failed']:
            def options(c,scenario=scenario):
                c.send('c',label='chat')
                if scenario in ('auth-401','rate-429','timeout-504'): c.provider.mode={'auth-401':'401','rate-429':'429','timeout-504':'504'}[scenario]
                if scenario=='save-failed': (c.state/'results').chmod(0o500)
                c.tournament(); c.shot('decision')
                for i in range(11): c.send('Down',label='option-'+str(i))
                c.send('F1',label='decision-help'); c.send('C-c',label='quit')
            run('options-'+scenario,options,scenario=scenario)
        run('large-default-chain',chain,scenario='large-64k')
    elif task=='plain':
        c=Native('plain-cli')
        try:
            env={'PATH':os.environ['PATH'],'HOME':str(c.state/'home'),'TERM':'dumb',**c.provider.exports}
            rows=[]
            for label,args in [('valid',['send','@all hello']),('invalid',['send','/definitely_invalid']),('missing-export',['export','--session','not-a-session'])]:
                result=sp.run([str(BIN),'--env-file','/dev/null','--data-dir',str(c.state/'data'),*args],env=env,cwd=c.state/'results',capture_output=True,text=True,timeout=30)
                (c.out/(label+'.txt')).write_text(result.stdout+result.stderr); rows.append({'case':label,'exit':result.returncode,'ansi_escape_present':'\x1b' in result.stdout+result.stderr})
            (c.out/'exit-codes.json').write_text(json.dumps(rows,indent=2))
        finally: c.close()
    elif task=='stop':
        for size in ['80x24','120x36']:
            def stop(c):
                c.send('c',label='chat'); c.provider.mode='cancelled'; c.command('@all $tournament Design a synthetic bounded offline queue')
                c.wait(lambda t:'ANSWERING' in t,10); c.shot('working'); c.send('Escape',label='keep-running-default'); c.send('Escape',label='confirm-stop')
                c.wait(decision_ready,10); c.shot('cancelled-menu'); c.help('cancelled'); c.send('C-c',label='quit')
            run('stop-final-'+size,stop,size=size)
