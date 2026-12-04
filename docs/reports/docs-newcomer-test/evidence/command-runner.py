import os,sys,time,subprocess,pathlib,json
root=pathlib.Path("/tmp/squad-docs-root").read_text(); name=sys.argv[1]; command=sys.argv[2]
p=pathlib.Path(root)/name
p.joinpath("home").mkdir(parents=True,exist_ok=True);p.joinpath("work").mkdir(exist_ok=True)
env={"HOME":str(p/"home"),"PATH":str(p/"home/.local/bin")+":/usr/bin:/bin:/usr/sbin:/sbin","TERM":"xterm-256color"}
if name=="brew":env["PATH"]="/opt/homebrew/bin:"+env["PATH"]
start=time.time()
with open("docs/reports/docs-newcomer-test/evidence/"+name+".log","a") as f:
 f.write("\\nUTC "+time.strftime("%FT%TZ",time.gmtime())+"\\nENV "+json.dumps(env)+"\\nCWD "+str(p/"work")+"\\n$ "+command+"\\n");f.flush()
 r=subprocess.run(["/bin/bash","-c",command],cwd=p/"work",env=env,stdout=f,stderr=subprocess.STDOUT)
 f.write("\\nEXIT %s ELAPSED %.3fs\\n"%(r.returncode,time.time()-start))
print(name,r.returncode,round(time.time()-start,3))
