import os, shlex, subprocess, tempfile, time
root=tempfile.mkdtemp(prefix='r4h-profile-')
print(root, flush=True)
fixture=subprocess.Popen(['target/release/examples/mock_openrouter','--scenario','slow'],stdout=subprocess.PIPE,text=True)
env={'PATH':os.environ['PATH'],'HOME':root,'TERM':'xterm-256color'}
for line in fixture.stdout:
    if line.startswith('export '):
        key,value=line[7:].strip().split('=',1);env[key]=shlex.split(value)[0]
        if key=='SQUAD_DEBATE_CONFIRM_USD':break
cmd=['env','-i',*[f'{k}={v}' for k,v in env.items()],os.path.abspath('target/release/squad'),'--env-file','/dev/null','--data-dir',root+'/data']
subprocess.run(['tmux','-L','r4h','new-session','-d','-s','profile','-x','140','-y','42',shlex.join(cmd)],check=True)
time.sleep(3)
pane=int(subprocess.check_output(['tmux','-L','r4h','display-message','-p','-t','profile','#{pane_pid}']))
# exec may leave the process directly at the pane PID; discover only this pane's descendants.
rows=subprocess.check_output(['ps','-eo','pid,ppid,comm'],text=True).splitlines()[1:]
parents={}; names={}
for row in rows:
    pid,ppid,name=row.split(None,2);parents[int(pid)]=int(ppid);names[int(pid)]=name
pids={pane}
for _ in range(5):pids.update(pid for pid,ppid in parents.items() if ppid in pids)
squad=next(pid for pid in pids if names.get(pid)=='squad')
print('squad_pid',squad,flush=True)
profile=subprocess.Popen(['sudo','-n','perf','record','-F','199','-g','-p',str(squad),'-o','/tmp/r4h-real.data','--','sleep','20'])
subprocess.run(['tmux','-L','r4h','send-keys','-t','profile','-l','@all Write a reliable answer with evidence.'])
subprocess.run(['tmux','-L','r4h','send-keys','-t','profile','Enter'])
latencies=[]
for n in range(160):
    marker=f'key{n:03}'
    started=time.monotonic()
    subprocess.run(['tmux','-L','r4h','send-keys','-t','profile','-l',marker],check=True)
    while True:
        capture=subprocess.check_output(['tmux','-L','r4h','capture-pane','-p','-t','profile'],text=True)
        if marker in capture:
            latencies.append((time.monotonic()-started)*1000); break
        if time.monotonic()-started>2: raise RuntimeError('typing not visible')
        time.sleep(.001)
    subprocess.run(['tmux','-L','r4h','send-keys','-t','profile',*(['BSpace']*len(marker))],check=True)
    if n%10==0:subprocess.run(['tmux','-L','r4h','send-keys','-t','profile','PPage' if n%20 else 'NPage'])
    time.sleep(.12)
profile.wait()
latencies.sort()
print(f'real_tmux_key_samples={len(latencies)} p99_upper_bound_ms={latencies[158]:.3f} max_ms={latencies[-1]:.3f}',flush=True)
subprocess.run(['tmux','-L','r4h','capture-pane','-p','-t','profile'],stdout=open('/tmp/r4h-profile-screen.txt','w'))
subprocess.run(['tmux','-L','r4h','send-keys','-t','profile','C-c'])
time.sleep(.3)
subprocess.run(['tmux','-L','r4h','kill-session','-t','profile'],stderr=subprocess.DEVNULL)
fixture.terminate();fixture.wait()
