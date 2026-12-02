"""Reproducible keyboard-only review tasks; never uses real credentials."""
from native_review import *
import traceback, signal

BUILD=['tournament','forge','debate','decide','forecast','bass_ackwards_prd','negotiate','rank','survey','census']
BREAK=['blow_it_up','negative_nancy','grill','debug','trace','probe','crosscheck','readback','tune']
KEYS='abcdefghilmnoprstuvwxyz'

def run(name, fn, **kw):
    c=Native(name,**kw)
    try:
        c.launch(); c.wait(lambda t:'What are you here to do?' in t,30); fn(c)
    except Exception as e:
        (c.out/'error.txt').write_text(traceback.format_exc()); c.shot('unreached')
        print(name, str(e), flush=True)
    finally: c.close()

def menus(c):
    c.shot('root')
    for door,modes in [('p',BUILD),('b',BREAK)]:
        c.send(door,label=door+'-menu')
        for i,mode in enumerate(modes):
            c.send(KEYS[i],label=mode+'-start')
            c.send('Escape',label=mode+'-back')
        c.send('Escape',label=door+'-root')
    c.send('p',label='plan'); c.send('a',label='tournament-input')
    c.send('Enter',label='empty-input'); c.send(text='Design a synthetic bounded offline queue',label='brief')
    c.send('Enter',label='participants')
    c.send('Escape',label='back-material'); c.send('Escape',label='back-modes'); c.send('Escape',label='back-root')
    c.send('c',label='chat'); c.help('composer')
    c.send('C-p',label='palette'); c.help('palette','?'); c.send('Escape',label='palette-close')
    c.send('F8',label='models'); c.help('models'); c.send('Escape',label='models-close')
    c.command('/theme'); c.help('theme'); c.send('Down',label='theme-preview'); c.send('Escape',label='theme-restore')
    c.send('C-g',label='expert'); c.help('expert'); c.send('C-g',label='guided')
    c.send('C-f',label='search'); c.help('search'); c.send(text='missing',label='search-empty'); c.send('Escape',label='search-close')
    c.send('F7',label='details'); c.help('details'); c.send('F7',label='details-close')
    c.command('/sessions'); c.help('sessions'); c.send('Escape',label='sessions-close')
    c.send(text='q',label='q-text'); c.send('C-u',label='clear-q')
    c.tm('resize-window','-t','review','-x','79','-y','23'); c.shot('below-minimum'); c.help('too-small')
    c.tm('resize-window','-t','review','-x','80','-y','24'); c.shot('minimum-restored')
    c.send('Escape',label='escape-root'); c.send('C-c',label='quit-idle')

def chain(c):
    c.send('Enter',label='build-default'); c.send('Enter',label='tournament-default')
    c.send(text='Design a synthetic bounded offline queue',label='brief')
    c.send('Enter',label='participants'); c.send('Enter',label='start-default')
    c.wait(decision_ready,60); c.shot('tournament-decision')
    for label in ['blow-it-up','patch','negative-nancy','write-prd']:
        before=c.pane(); c.send('Enter',label=label+'-enter')
        deadline=time.monotonic()+60
        while time.monotonic()<deadline:
            text=c.pane()
            if decision_ready(text): break
            if 'Continue to admission' in text or 'Confirm plan' in text:
                c.send('Enter',label=label+'-admission-enter')
            time.sleep(.1)
        else: raise RuntimeError('Enter-only chain did not reach next result')
        c.shot(label+'-decision')
    c.send('Enter',label='read-prd-default'); c.send('Enter',label='leave-reader-default'); c.send('C-c',label='quit')

def matrix(c):
    c.send('c',label='chat-door')
    scenario=c.args.scenario
    if scenario in ('happy','large-32k','large-64k','large-74k','context-refused','save-failed'):
        if scenario=='save-failed': (c.state/'results').chmod(0o500)
        c.tournament()
        if scenario.startswith('large-'): c.verify_large_result()
    else:
        c.provider.mode={'auth-401':'401','rate-429':'429','timeout-504':'504','disconnect-resume':'dropped','cancelled-contest':'cancelled'}[scenario]
        c.command('@all $tournament Design a synthetic bounded offline queue')
        if scenario=='cancelled-contest':
            c.wait(lambda t:'Working' in t or 'Writing' in t,20)
            c.shot('working'); c.help('working'); c.send('Escape',label='stop-first'); c.send('Escape',label='stop-second')
        c.wait(decision_ready,80); c.shot('failure-decision')
        if scenario=='disconnect-resume':
            pid=int(c.tm('display-message','-p','-t','review','#{pane_pid}').strip()); os.kill(pid,signal.SIGKILL)
            c.provider.mode='happy'; c.launch(resume=True); c.wait(decision_ready,30); c.shot('resumed-decision')
    c.help(scenario+'-decision','?'); c.send('F7',label='failure-details'); c.help(scenario+'-details'); c.send('Escape',label='details-dismiss')
    for i in range(6): c.send('Down',label='option-'+str(i))
    c.send('Escape',label='failure-back'); c.send('C-c',label='quit')

if __name__=='__main__':
    task=sys.argv[1]
    if task=='menus':
        for size in ['80x24','120x36']: run('navigation-complete-'+size,menus,size=size)
    elif task=='chain':
        for size in ['80x24','120x36']: run('default-chain-'+size,chain,size=size)
    elif task=='matrix':
        for size in ['80x24','120x36']:
            for scenario in ['happy','large-64k','auth-401','rate-429','timeout-504','context-refused','save-failed','disconnect-resume','cancelled-contest']:
                run(scenario+'-'+size,matrix,size=size,scenario=scenario)
    elif task=='themes':
        for theme in ['dark','light','dracula','mono']:
            run('palette-'+theme,lambda c:(c.help(theme),c.send('c',label='chat'),c.command('/theme'),c.help('picker'),c.send('Escape',label='restore')),theme=theme)
    elif task=='mode-help':
        for door,modes in [('p',BUILD),('b',BREAK)]:
            for i,mode in enumerate(modes):
                def audit(c,door=door,i=i,mode=mode):
                    c.send(door,label='mode-menu'); c.send(KEYS[i],label=mode+'-start'); c.send('?',label='question-key'); c.send('BSpace',label='question-clear'); c.help(mode); c.send('C-c',label='quit')
                run('help-'+mode,audit)
