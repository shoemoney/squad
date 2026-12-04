import functools,http.server,threading,tempfile,subprocess,json,hashlib,shutil,os
from pathlib import Path
out=Path('/var/tmp/squad-linux-rehearsal-evidence')
artifacts=Path('/var/tmp/squad-rehearsal-artifacts-0dd4b95f5-linux')
work=Path(tempfile.mkdtemp(prefix='squad-linux-install-'))
home=work/'home';home.mkdir()
server=http.server.ThreadingHTTPServer(('127.0.0.1',0),functools.partial(http.server.SimpleHTTPRequestHandler,directory=str(artifacts)))
threading.Thread(target=server.serve_forever,daemon=True).start()
env=dict(HOME=str(home),PATH='/usr/bin:/bin:/usr/sbin:/sbin',SQUAD_BASE_URL='http://127.0.0.1:'+str(server.server_port),OPENROUTER_BASE_URL='http://127.0.0.1:9',SQUAD_CATALOG='off',SQUAD_PING='off')
installer=Path('/var/tmp/squad-linux-rehearsal-source-0dd4b95f5/install.sh')
receipt=dict(empty_home_before=list(home.iterdir()),sandbox=str(work))
try:
 with (out/'manual-install.log').open('w') as log:
  receipt['install_exit']=subprocess.run(['/bin/bash',str(installer),'--version','v0.9.0-beta.1'],cwd=work,env=env,stdout=log,stderr=subprocess.STDOUT).returncode
 binary=home/'.local/bin/squad'
 receipt['version']=subprocess.check_output([str(binary),'--env-file','/dev/null','--version'],cwd=work,env=env,text=True).strip()
 receipt['binary_sha256']=hashlib.sha256(binary.read_bytes()).hexdigest()
 with (out/'manual-uninstall.log').open('w') as log:
  receipt['uninstall_exit']=subprocess.run(['/bin/bash',str(installer),'--uninstall'],cwd=work,env=env,stdout=log,stderr=subprocess.STDOUT).returncode
 receipt['files_after_uninstall']=[str(p.relative_to(home)) for p in home.rglob('*') if p.is_file() or p.is_symlink()]
finally:
 server.shutdown();server.server_close();shutil.rmtree(work)
 receipt['sandbox_removed']=not work.exists()
 (out/'manual-install.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps(receipt,indent=2))
