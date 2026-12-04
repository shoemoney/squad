"""A line-oriented stdio client following mcp-clients.md Generic clients."""
import json,os,pathlib,subprocess,time
root=pathlib.Path("/tmp/squad-docs-root").read_text();p=pathlib.Path(root)/"mcp"
env={"HOME":str(p/"home"),"PATH":str(p/"home/.local/bin")+":/usr/bin:/bin:/usr/sbin:/sbin","TERM":"xterm-256color"}
wrapper=p/"squad-mcp.sh"
wrapper.write_text("#!/bin/sh\ncd "+str(p/"work")+" || exit 1\nexec "+str(p/"home/.local/bin/squad")+" --env-file "+str(p/"fixture.env")+" --data-dir "+str(p/"room")+" mcp --allow-path "+str(p/"work")+"\n");wrapper.chmod(0o700)
print("UTC",time.strftime("%FT%TZ",time.gmtime()),"ENV",env,"WRAPPER",wrapper.read_text(),flush=True)
start=time.monotonic()
with open(p/"stderr.log","w") as err:
 proc=subprocess.Popen([str(wrapper)],cwd=p/"work",env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err,text=True)
 def send(obj):
  print("SEND",json.dumps(obj),flush=True);proc.stdin.write(json.dumps(obj)+"\n");proc.stdin.flush()
 def recv(id):
  while True:
   line=proc.stdout.readline()
   if not line:raise RuntimeError("server closed stdout")
   print("RECV",line.strip(),flush=True);obj=json.loads(line)
   if obj.get("id")==id:return obj
 send({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"docs-newcomer","version":"1"}}});recv(1)
 send({"jsonrpc":"2.0","method":"notifications/initialized"})
 send({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}})
 result=recv(2);print("TOOLS",len(result["result"]["tools"]),flush=True)
 send({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"squad_roster","arguments":{}}});result=recv(3)
 assert not result["result"].get("isError"),result
 proc.stdin.close();proc.wait(timeout=20)
 print("EXIT",proc.returncode,"ELAPSED",time.monotonic()-start)
 print("STDERR",(p/"stderr.log").read_text())
