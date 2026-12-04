import pathlib,socket,json,sys,subprocess,shutil
root=pathlib.Path(__file__).resolve().parent
s=socket.socket(socket.AF_UNIX);s.connect('/home/shoemoney/.cache/squad-free-prd-live-r2.sock');s.sendall(json.dumps({'op':'checkpoint','label':sys.argv[1]}).encode());raw=b''
while True:
 c=s.recv(1048576)
 if not c:break
 raw+=c
s.close();checkpoint=pathlib.Path(json.loads(raw));(checkpoint/'saved').mkdir(exist_ok=True)
for p in (root/'state/work').glob('*.md'):shutil.copyfile(p,checkpoint/'saved'/p.name)
if (root/'frames.jsonl').exists():shutil.copyfile(root/'frames.jsonl',checkpoint/'frames.jsonl')
files=[root/p for p in ['capture.py','control.py','audit.py','commit_checkpoint.py','launch.json','launches.jsonl','actions.jsonl','request-count.json','requests.jsonl','audit.json'] if (root/p).is_file()]
files+=list(checkpoint.rglob('*'))
for p in (root/'wire').glob('*.meta.json'):files+=list((root/'wire').glob(p.name[:-10]+'.*'))
files=[p for p in files if p.is_file()]
prefix=bytes([115,107,45,111,114,45]);assert sum(p.read_bytes().count(prefix) for p in files)==0
subprocess.run(['git','add','-f',*[str(p) for p in files]],check=True)
subprocess.run(['git','commit','-q','-m','test: 📼 preserve '+sys.argv[1]+' free-chain evidence','--',*[str(p) for p in files]],check=True)
subprocess.run(['git','push','origin','fix/v1.0.0-free-prd-finalization'],check=True)
print('Committed durable checkpoint',checkpoint.name)
