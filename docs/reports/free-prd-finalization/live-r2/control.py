import json,socket,sys,pathlib
p=pathlib.Path('/home/shoemoney/.cache/squad-free-prd-live-r2.sock')
c=socket.socket(socket.AF_UNIX);c.connect(str(p))
command={'op':sys.argv[1] if len(sys.argv)>1 else 'status'}
if command['op']=='send':command['text']=sys.argv[2]
if command['op']=='checkpoint':command['label']=sys.argv[2]
c.sendall(json.dumps(command).encode());data=b''
while True:
 chunk=c.recv(1048576)
 if not chunk:break
 data+=chunk
value=json.loads(data)
if isinstance(value,dict) and 'screen' in value: print('Free requests:',value['requests']);print(value['screen'])
else: print(value)
