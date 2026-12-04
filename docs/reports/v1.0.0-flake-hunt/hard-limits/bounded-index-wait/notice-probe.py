import argparse,fcntl,json,os,queue,signal,subprocess,tempfile,threading,time
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--expect-notice',action='store_true');p.add_argument('--output',type=Path,required=True);a=p.parse_args();binary=Path.home()/'squad-targets/flakes/debug/squad'
with tempfile.TemporaryDirectory(prefix='index-notice-',dir=Path.home()/'squad-targets/flakes-tools') as temporary:
 root=Path(temporary);lock=(root/'sessions.lock').open('w');lock.write(str(os.getpid()));lock.flush();fcntl.flock(lock,fcntl.LOCK_EX)
 env=dict(PATH=os.environ['PATH'],HOME=str(root),OPENROUTER_API_KEY='fixture-key',OPENROUTER_BASE_URL='http://127.0.0.1:9',SQUAD_PING='off',TERM='dumb')
 start=time.monotonic();lines=queue.Queue();observed=[]
 with tempfile.TemporaryFile() as stdout:
  child=subprocess.Popen([str(binary),'--env-file','/dev/null','--data-dir',str(root),'send','--no-wait','@all fixture'],env=env,cwd=root,stdin=subprocess.DEVNULL,stdout=stdout,stderr=subprocess.PIPE,text=True,start_new_session=True)
  def read():
   for line in child.stderr:lines.put(line)
  reader=threading.Thread(target=read,daemon=True);reader.start();notice=None
  try:
   end=start+6
   while time.monotonic()<end:
    try:line=lines.get(timeout=max(.001,end-time.monotonic()))
    except queue.Empty:break
    observed.append(line)
    if 'session index' in line and 'Ctrl+C' in line:notice=line;break
  finally:
   child.send_signal(signal.SIGINT)
   try:code=child.wait(timeout=3)
   except subprocess.TimeoutExpired:child.kill();code=child.wait();raise AssertionError('Cancellation did not terminate the owned waiting process')
   reader.join(timeout=1)
  receipt=dict(notice_seen=notice is not None,notice=notice,elapsed_to_cancel_s=time.monotonic()-start,exit_code=code,cancel_signal='SIGINT',stdout_consumed=False,stderr=observed,expected_notice=a.expect_notice)
  a.output.parent.mkdir(parents=True,exist_ok=True);a.output.write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt,indent=2));assert bool(notice)==a.expect_notice;assert code in (-signal.SIGINT,130)
