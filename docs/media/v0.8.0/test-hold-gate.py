#!/usr/bin/python3
"""Exercise the actual gate with valid and invalid timeline boundaries."""
import hashlib,json,subprocess,sys,tempfile
from pathlib import Path
script=Path(__file__).with_name('hold-check.py').resolve();cases=[]
inputs=[(3.8,5,True,False,None,0),(3.7,5,True,False,None,1),(3.3,2,True,False,None,0),(3.2,2,True,False,None,1),(3.8,5,False,False,None,1),(3.4,5,True,True,None,0),(3.8,5,True,False,8,0),(3.8,5,True,False,2,1),(3.8,5,True,False,30,1)]
for sec,lines,opaque,final,sample,expected in inputs:
 with tempfile.TemporaryDirectory() as tmp:
  root=Path(tmp);(root/'clip').mkdir();z=dict(moment='test',start=0,end=sec,line_count=lines,opaque=opaque,hold_end=final)
  anchors={} if sample is None else dict(test=dict(key_moment=True,spotlight_panels=[{}],output_frame=sample))
  (root/'clip/timeline.json').write_text(json.dumps(dict(fps=10,zooms=[z],anchors=anchors)))
  result=subprocess.run([sys.executable,str(script),str(root)],capture_output=True)
  assert result.returncode==expected,(sec,lines,sample,result.stdout)
  cases.append(dict(seconds=sec,lines=lines,opaque=opaque,final=final,key_sample_frame=sample,expected_exit=expected,actual_exit=result.returncode))
for text,expected in [('b · Blow it up',0),('Champion · Now what? · TIME CUT 22.9 s',1)]:
 with tempfile.TemporaryDirectory() as tmp:
  root=Path(tmp);(root/'clip').mkdir()
  timeline=dict(source_width=1320,fps=10,output_frame_count=38,zooms=[dict(moment='test',start=0,end=3.8,line_count=5,opaque=True)],anchors={},cuts=[],badges=[dict(start=0,end=3.8,text=text)])
  (root/'clip/timeline.json').write_text(json.dumps(timeline));result=subprocess.run([sys.executable,str(script),str(root)],capture_output=True)
  assert result.returncode==expected,(text,result.stdout)
  cases.append(dict(caption=text,expected_exit=expected,actual_exit=result.returncode))
root=Path(sys.argv[1]);(root/'checks').mkdir(exist_ok=True)
(root/'checks/hold-gate-self-test.json').write_text(json.dumps({'pass':True,'script_sha256':hashlib.sha256(script.read_bytes()).hexdigest(),'cases':cases},indent=2)+'\n')
print('Hold gate: eleven positive and negative boundary cases passed')
